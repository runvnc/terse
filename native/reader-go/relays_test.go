package main

import (
	"strings"
	"testing"
	"time"

	"tersereader/internal/nodeapi"
)

// relaysNode is a node whose relays are given (the rest is not called).
type relaysNode struct {
	nodeapi.Node
	relays []nodeapi.Relay
}

func (n relaysNode) Relays() []nodeapi.Relay { return n.relays }

// TestRelaysScreen: r's screen says, for each relay, its state and what
// carries it: QUIC, or the WebSocket with why not QUIC, or that it is
// not known (a running node's connection); and the last error.
func TestRelaysScreen(t *testing.T) {
	now := time.Now()
	n := relaysNode{relays: []nodeapi.Relay{
		{URL: "wss://q.example", Own: true, Connected: true, Transport: "QUIC", Since: now.Add(-75 * time.Second), ConnectTook: 40 * time.Millisecond},
		{URL: "wss://w.example", Own: true, Connected: true, Transport: "WebSocket over TLS (TCP) (QUIC: no answer within 300 ms)", Since: now},
		{URL: "wss://down.example", Connecting: true, Transport: "QUIC", LastError: "connection lost: timeout", LastErrorAt: now.Add(-3 * time.Second)},
		{URL: "ws://127.0.0.1:7878", Own: true, Connected: true},
	}}
	u := &ui{n: n}
	s := u.relaysScreen()
	var lines []string
	for _, it := range s.items {
		lines = append(lines, it.text+" | "+it.note)
	}
	got := strings.Join(lines, "\n")
	for _, want := range []string{
		"wss://q.example | your relay · connected for 1 min 15 s, connected in 40 ms",
		"  transport  QUIC | ",
		"  transport  WebSocket over TLS (TCP) (QUIC: no answer within 300 ms) | ",
		"wss://down.example | feed relay · connecting…",
		"  transport  QUIC (the last connection) | ",
		"  last error connection lost: timeout (3.0 s ago) | ",
		"  transport  not known here (a running node's connection; LOCAL.md does not say) | ",
	} {
		if !strings.Contains(got, want) {
			t.Errorf("want %q in:\n%s", want, got)
		}
	}
	if quic := buildHasQUIC(); quic == strings.Contains(strings.Join(s.head, "\n"), "This build has no QUIC") {
		t.Errorf("head %q (QUIC in this build: %v)", s.head, quic)
	}
	for in, want := range map[string]string{
		"QUIC": "QUIC", "": "", "WebSocket over TLS (TCP) — this build has no QUIC": "WebSocket/TLS",
		"WebSocket (TCP, not encrypted)": "WebSocket",
	} {
		if got := shortTransport(in); got != want {
			t.Errorf("shortTransport(%q) = %q, want %q", in, got, want)
		}
	}
}
