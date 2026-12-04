//go:build quic

package main

import (
	"bufio"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"tersereader/internal/testenv"
)

// TestInteropQUIC: the reader built with QUIC (-tags quic
// -modfile=go.quic.mod) against reference relays over wss:// (NETWORK.md
// 3, "Transports"): over QUIC where the relay serves it, over the
// WebSocket over TLS where it does not (--no-quic), and a certificate
// refused over QUIC is not retried over TCP. Run with
//
//	GOFLAGS=-modfile=go.quic.mod go test -tags quic -run TestInteropQUIC .
func TestInteropQUIC(t *testing.T) {
	if testing.Short() {
		t.Skip("short")
	}
	e := &env{t: t, tmp: t.TempDir(), terse: findBin(t, "terse"), relayB: findBin(t, "terse-relay")}
	e.reader = filepath.Join(e.tmp, "tersereader")
	build := exec.Command("go", "build", "-p", "4", "-tags", "quic", "-modfile", "go.quic.mod", "-o", e.reader, ".")
	build.Env = append(os.Environ(), "CGO_ENABLED=0")
	if out, err := build.CombinedOutput(); err != nil {
		t.Fatalf("build: %v\n%s", err, out)
	}
	certs := filepath.Join(testenv.Root(), "crates", "terse-testkit", "tls")
	ca := "TERSE_RELAY_CA=" + filepath.Join(certs, "ca.pem")
	start := func(name, cert string, extra ...string) string {
		args := []string{"--listen", "127.0.0.1:0", "--store", filepath.Join(e.tmp, name),
			"--tls-cert", filepath.Join(certs, cert+".pem"), "--tls-key", filepath.Join(certs, cert+".key")}
		cmd := exec.Command(e.relayB, append(args, extra...)...)
		cmd.Env = e.isolated()
		out, err := cmd.StdoutPipe()
		if err != nil {
			t.Fatal(err)
		}
		if err := cmd.Start(); err != nil {
			t.Fatal(err)
		}
		t.Cleanup(func() { cmd.Process.Kill(); cmd.Wait() })
		line, err := bufio.NewReader(out).ReadString('\n')
		if err != nil {
			t.Fatalf("relay %s: %v", name, err)
		}
		return strings.TrimPrefix(strings.TrimSpace(line), "listening on ")
	}
	quicRelay := start("quic", "localhost")
	tcpOnly := start("tcp", "localhost", "--no-quic")
	untrusted := start("untrusted", "untrusted")

	pub := func(relay string, args ...string) {
		all := append(args, "--relay", relay, "--store", filepath.Join(e.tmp, "alice", "store"),
			"--config", filepath.Join(e.tmp, "alice", "config"))
		cmd := exec.Command(e.terse, all...)
		cmd.Env = e.isolated(ca)
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("terse %v: %v\n%s", args, err, out)
		}
	}
	pub(quicRelay, "key", "new")
	alice := e.key("alice", quicRelay)
	for _, r := range []string{quicRelay, tcpOnly} {
		pub(r, "feed", "publish", e.file("q.txt", "# Over QUIC\n\nRead over QUIC.\n"), "--title", "Over QUIC")
	}

	verbose := []string{ca, "TERSEREADER_VERBOSE=1"}
	run := func(dir string, args ...string) string {
		out, err := e.read(dir, verbose, args...)
		if err != nil {
			t.Fatalf("tersereader %v: %v\n%s", args, err, out)
		}
		return out
	}
	for _, c := range []struct{ dir, relay, want string }{
		{"q", quicRelay, "(QUIC)"},
		// The relay serves no QUIC (--no-quic): it does not answer on UDP.
		{"w", tcpOnly, "(WebSocket over TLS (TCP) (QUIC: "},
	} {
		run(c.dir, "relay", "add", c.relay)
		if list := run(c.dir, "relay", "list"); list != c.relay+"\n  not connected yet\n" {
			t.Errorf("relay list before: %q", list)
		}
		run(c.dir, "subscribe", alice)
		started := time.Now()
		out := run(c.dir, "sync", "--timeout", "20s")
		if !strings.Contains(out, "1 new in the timeline") || !strings.Contains(out, "connected to "+c.relay+" "+c.want) {
			t.Fatalf("sync from %s: want %s in:\n%s", c.relay, c.want, out)
		}
		t.Logf("%s: %v", c.want, time.Since(started))
		// relay list says what carried the last connection, and why not QUIC.
		list := run(c.dir, "relay", "list")
		if !strings.HasPrefix(list, c.relay+"\n  last connected ") || !strings.Contains(list, " over "+strings.Trim(c.want, "()")) {
			t.Errorf("relay list after: %q", list)
		}
	}

	run("u", "relay", "add", untrusted)
	run("u", "subscribe", alice)
	out, _ := e.read("u", verbose, "sync", "--timeout", "3s")
	if !strings.Contains(out, "certificate is not trusted") {
		t.Errorf("untrusted over QUIC: %s", out)
	}
}
