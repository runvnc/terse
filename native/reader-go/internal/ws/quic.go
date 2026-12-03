//go:build quic

// QUIC for wss:// relays (NETWORK.md 3, "Transports"), with quic-go. Built
// only with -tags quic -modfile=go.quic.mod, so the default build keeps no
// third-party dependency (it reaches wss:// relays over the WebSocket over
// TLS only).

package ws

import (
	"bufio"
	"context"
	"crypto/tls"
	"crypto/x509"
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"sync"
	"time"

	quic "github.com/quic-go/quic-go"
)

// ALPN is the relay protocol's over QUIC.
const ALPN = "terse/1"

func init() { quicDial = dialQUIC }

var (
	sessionsMu sync.Mutex
	sessions   tls.ClientSessionCache
	sessionsOf *Trust
)

// quicSessions are the TLS sessions QUIC connections may resume: a
// session is resumed, but no early data is sent. They are forgotten when
// the trust changes.
func quicSessions() tls.ClientSessionCache {
	t, _ := currentTrust()
	sessionsMu.Lock()
	defer sessionsMu.Unlock()
	if sessions == nil || sessionsOf != t {
		sessions, sessionsOf = tls.NewLRUClientSessionCache(64), t
	}
	return sessions
}

type quicLink struct {
	conn *quic.Conn
	s    *quic.Stream
	r    *bufio.Reader
	wmu  sync.Mutex
}

func (l *quicLink) Transport() string { return "QUIC" }

func (l *quicLink) WriteMessage(b []byte) error {
	l.wmu.Lock()
	defer l.wmu.Unlock()
	var head [4]byte
	binary.LittleEndian.PutUint32(head[:], uint32(len(b)))
	if _, err := l.s.Write(append(head[:], b...)); err != nil {
		return err
	}
	return nil
}

func (l *quicLink) ReadMessage() ([]byte, error) {
	var head [4]byte
	if _, err := io.ReadFull(l.r, head[:]); err != nil {
		return nil, err
	}
	n := binary.LittleEndian.Uint32(head[:])
	if n == 0 || n > MaxMessage {
		l.conn.CloseWithError(1, "a malformed message")
		return nil, ErrQUICMessage
	}
	m := make([]byte, n)
	if _, err := io.ReadFull(l.r, m); err != nil {
		return nil, err
	}
	return m, nil
}

func (l *quicLink) Close() error {
	l.s.Close()
	return l.conn.CloseWithError(0, "")
}

// certificateFailure: the certificate check refused the relay (the same
// check as over TCP: clientTLS).
func certificateFailure(err error) bool {
	var hostErr x509.HostnameError
	var authErr x509.UnknownAuthorityError
	var certErr x509.CertificateInvalidError
	var verErr *tls.CertificateVerificationError
	return errors.Is(err, ErrPinKey) || errors.Is(err, ErrPinAuthority) || errors.Is(err, ErrPinKeyAuthority) ||
		errors.As(err, &hostErr) || errors.As(err, &authErr) || errors.As(err, &certErr) || errors.As(err, &verErr)
}

// refusal says in words why the relay refused over QUIC (NETWORK.md 3),
// if it did.
func refusal(err error) (string, bool) {
	var app *quic.ApplicationError
	if errors.As(err, &app) && app.Remote {
		switch app.ErrorCode {
		case 429:
			return "too many connections from this address; try again later", true
		case 503:
			return "the relay has too many connections; try again later", true
		case 403:
			return "the relay does not accept connections from this address (its operator's policy)", true
		}
		return fmt.Sprintf("the relay closed the QUIC connection (code %d)", app.ErrorCode), true
	}
	var tr *quic.TransportError
	if errors.As(err, &tr) && tr.Remote && tr.ErrorCode == quic.ConnectionRefused {
		return "the relay has too many connections; try again later", true
	}
	return "", false
}

func dialQUIC(ctx context.Context, host, addr string, timeout time.Duration) (Link, error, bool) {
	cfg, err := clientTLS(host)
	if err != nil {
		return nil, err, true
	}
	cfg.NextProtos = []string{ALPN}
	cfg.MinVersion = tls.VersionTLS13
	cfg.ClientSessionCache = quicSessions()
	qc := &quic.Config{
		HandshakeIdleTimeout:           timeout,
		MaxIdleTimeout:                 60 * time.Second,
		KeepAlivePeriod:                15 * time.Second,
		MaxIncomingStreams:             -1,
		MaxIncomingUniStreams:          -1,
		InitialStreamReceiveWindow:     2 << 20,
		InitialConnectionReceiveWindow: 4 << 20,
	}
	ctx, cancel := context.WithTimeout(ctx, timeout)
	defer cancel()
	fail := func(err error) (Link, error, bool) {
		if certificateFailure(err) {
			return nil, tlsFailure(err), true
		}
		if words, ok := refusal(err); ok {
			return nil, errors.New(words), true
		}
		return nil, err, false
	}
	conn, err := quic.DialAddr(ctx, addr, cfg, qc)
	if err != nil {
		return fail(err)
	}
	s, err := conn.OpenStreamSync(ctx)
	if err != nil {
		conn.CloseWithError(0, "")
		return fail(err)
	}
	return &quicLink{conn: conn, s: s, r: bufio.NewReaderSize(s, 64<<10)}, nil, false
}
