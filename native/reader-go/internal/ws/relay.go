package ws

import (
	"context"
	"crypto/tls"
	"errors"
	"fmt"
	"net"
	"net/url"
	"sync"
	"time"
)

// Link is a connection to a relay over one of its transports
// (NETWORK.md 3, "Transports"): the WebSocket (*Conn) or QUIC.
type Link interface {
	WriteMessage([]byte) error
	ReadMessage() ([]byte, error)
	Close() error
	// Transport says what carries it, in words.
	Transport() string
}

// Transport says what carries the WebSocket.
func (c *Conn) Transport() string {
	if _, ok := c.c.(*tls.Conn); ok {
		return "WebSocket over TLS (TCP)"
	}
	return "WebSocket (TCP, not encrypted)"
}

// quicDial opens a QUIC connection to the relay named host at addr
// (host:port) and its stream. fatal: the relay was reached and the
// attempt failed for another reason than the transport (a certificate
// that is not trusted, a refusal), so there is no fallback. It is set
// only in a build with QUIC (quic.go: go build -tags quic
// -modfile=go.quic.mod); without it a wss:// relay is reached over the
// WebSocket over TLS only.
var quicDial func(ctx context.Context, host, addr string, timeout time.Duration) (l Link, err error, fatal bool)

// HasQUIC says whether this build reaches wss:// relays over QUIC.
func HasQUIC() bool { return quicDial != nil }

// HeadStart is how long QUIC has before the WebSocket over TLS is started
// beside it (NETWORK.md 3: a short time).
const HeadStart = 300 * time.Millisecond

// UnavailableFor is how long a relay QUIC was unavailable to is reached
// over the WebSocket at once.
const UnavailableFor = 10 * time.Minute

// quicAfterTCPFailed is how much longer QUIC is waited for once the
// WebSocket attempt has failed.
const quicAfterTCPFailed = time.Second

var (
	unavailMu sync.Mutex
	unavail   = map[string]time.Time{}
)

func quicUnavailable(key string) bool {
	unavailMu.Lock()
	defer unavailMu.Unlock()
	until, ok := unavail[key]
	if ok && time.Now().After(until) {
		delete(unavail, key)
		return false
	}
	return ok
}

func markQUIC(key string, available bool) {
	unavailMu.Lock()
	defer unavailMu.Unlock()
	if available {
		delete(unavail, key)
		return
	}
	if len(unavail) > 256 {
		unavail = map[string]time.Time{}
	}
	unavail[key] = time.Now().Add(UnavailableFor)
}

// ForgetQUICUnavailable forgets every relay remembered as without QUIC
// (the network changed; tests).
func ForgetQUICUnavailable() {
	unavailMu.Lock()
	unavail = map[string]time.Time{}
	unavailMu.Unlock()
}

// DialRelay connects to a relay (NETWORK.md 3, "Transports"). ws://: the
// WebSocket. wss://: QUIC first; if it has not connected within
// HeadStart, the WebSocket over TLS is started beside it and the first
// to connect is used. QUIC failing for a reason of the transport starts
// the WebSocket at once; a certificate that is not trusted, or a refusal
// by the relay over QUIC, fails the attempt with no fallback. A relay
// QUIC was unavailable to is remembered for UnavailableFor. addr, when
// not empty, is the checked address (host:port) to connect to.
func DialRelay(rawurl, addr string, timeout time.Duration, stop <-chan struct{}) (Link, error) {
	u, err := url.Parse(rawurl)
	if err != nil {
		return nil, err
	}
	if u.Scheme != "wss" || quicDial == nil {
		return dialWS(rawurl, addr, timeout, stop)
	}
	port := u.Port()
	if port == "" {
		port = "443"
	}
	key := net.JoinHostPort(u.Hostname(), port)
	if addr == "" {
		addr = key
	}
	if quicUnavailable(key) {
		return dialWS(rawurl, addr, timeout, stop)
	}
	ctx, cancel := context.WithCancel(context.Background())
	if stop != nil {
		go func() {
			select {
			case <-stop:
				cancel()
			case <-ctx.Done():
			}
		}()
	}
	type result struct {
		link        Link
		err         error
		quic, fatal bool
	}
	ch := make(chan result, 2)
	go func() {
		l, err, fatal := quicDial(ctx, u.Hostname(), addr, timeout)
		ch <- result{l, err, true, fatal}
	}()
	pending, wsStarted := 1, false
	startWS := func() {
		wsStarted = true
		pending++
		go func() {
			c, err := DialStop(rawurl, addr, timeout, ctx.Done())
			if err != nil {
				ch <- result{nil, err, false, false}
				return
			}
			ch <- result{c, nil, false, false}
		}()
	}
	// The attempts still running end on their own; a connection one makes
	// after the other won is closed.
	finish := func(l Link, err error) (Link, error) {
		cancel()
		go func(n int) {
			for ; n > 0; n-- {
				if r := <-ch; r.link != nil {
					r.link.Close()
				}
			}
		}(pending)
		return l, err
	}
	head := time.NewTimer(HeadStart)
	defer head.Stop()
	var quicErr, wsErr error
	var giveUp <-chan time.Time
	for {
		select {
		case <-head.C:
			if !wsStarted {
				startWS()
			}
		case <-giveUp:
			return finish(nil, fmt.Errorf("%w (QUIC: no answer)", wsErr))
		case r := <-ch:
			pending--
			switch {
			case r.err == nil:
				markQUIC(key, r.quic)
				return finish(r.link, nil)
			case r.quic && r.fatal:
				return finish(nil, r.err)
			case r.quic:
				quicErr = r.err
				markQUIC(key, false)
				if wsErr != nil {
					return finish(nil, fmt.Errorf("%w (QUIC: %v)", wsErr, quicErr))
				}
				if !wsStarted {
					startWS()
				}
			default:
				wsErr = r.err
				if quicErr != nil {
					return finish(nil, fmt.Errorf("%w (QUIC: %v)", wsErr, quicErr))
				}
				giveUp = time.After(quicAfterTCPFailed)
			}
		}
	}
}

func dialWS(rawurl, addr string, timeout time.Duration, stop <-chan struct{}) (Link, error) {
	c, err := DialStop(rawurl, addr, timeout, stop)
	if err != nil {
		return nil, err
	}
	return c, nil
}

// ErrQUICMessage: a message on the QUIC stream whose length is 0 or over
// MaxMessage.
var ErrQUICMessage = errors.New("quic: a message of a length this protocol does not allow")
