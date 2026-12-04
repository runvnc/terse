// Package nodeapi is the seam between the two halves of tersereader:
//
//   - the network node (package node, over client, store, ws, blake3):
//     relay connections, verification of entries and blobs, the local
//     store, subscriptions, automatic download and prefetch;
//   - the reader (package main, article, render): parsing and showing
//     articles, the terminal interface, the commands.
//
// The reader sees the node only through the Node interface and the plain
// data types below (strings, numbers, byte slices), so that the two could
// later run as two programs talking over a local socket. Both halves also
// use package terse, which is pure data formats (addresses, names) with
// no I/O.
package nodeapi

import (
	"encoding/hex"
	"time"
)

// Entry kinds (NETWORK.md 4.2).
const (
	KindArticle  = 1
	KindProfile  = 2
	KindProgram  = 3
	KindDocument = 4
)

// Entry is a verified feed entry the node holds.
type Entry struct {
	Feed  string // feed key, 64 hex digits
	Label string // the feed's name with the short form of its key
	Seq   uint32
	Time  uint32 // Unix seconds, as the author claims
	Kind  byte
	Size  uint32
	Blob  string // blob ID, 64 hex digits
	Title string
	Held  bool // the blob is held and its length is Size

	Arrival  uint32 // its place in arrival order, from 1 (NETWORK.md 4.4)
	Name     string // the feed's nickname or display name, or ""
	FullText bool   // the title, or the held article, needs full text (ARTICLE.md 1.1)
	Raw      []byte // the complete signed entry (NETWORK.md 4.2)

	// ReplyTo is the entry's reply-to (NETWORK.md 4.2), 64 hex digits, or
	// "" when it is all zeros. An article entry with one is a reply to
	// the article whose blob ID it is (NETWORK.md 4.10).
	ReplyTo string
}

// ReplyToHex is a reply-to field as Entry.ReplyTo holds it: "" when it
// is all zeros (or not 32 bytes), else its 64 hex digits.
func ReplyToHex(b []byte) string {
	if len(b) != 32 {
		return ""
	}
	for _, c := range b {
		if c != 0 {
			return hex.EncodeToString(b)
		}
	}
	return ""
}

// LabelOf names a feed for people: its name, if any, always with the
// short form of its key beside it (NETWORK.md 4.6).
func LabelOf(name, key string) string {
	short := key
	if len(key) >= 12 {
		short = key[:6] + "…" + key[len(key)-6:]
	}
	if name != "" {
		return name + " (" + short + ")"
	}
	return short
}

// Feed describes a feed and what the node holds of it.
type Feed struct {
	Key           string
	Address       string // the key and the hints it was subscribed with
	Label         string // name and short key (NETWORK.md 4.6)
	Name          string // nickname or display name, or ""
	Nickname      bool   // Name is the user's nickname
	Subscribed    bool
	Hints         []string // relay URLs of the address's hints
	HintRelays    []string // hinted relays the feed is followed on now
	ProfileRelays []string // relay lines of the profile in force
	Description   string   // of the profile in force
	Entries       []Entry  // increasing seq
}

// Relay is one connection.
type Relay struct {
	URL        string
	Own        bool
	Hint       bool
	Connected  bool
	Connecting bool

	// What carries the connection, or carried the last one, in words
	// ("QUIC", "WebSocket over TLS (TCP) (QUIC: <why>)", ...); "" if none
	// was made, or not known (a running node reached over its socket
	// does not say: LOCAL.md is unchanged).
	Transport   string
	Since       time.Time     // when the current connection was made
	ConnectTook time.Duration // how long making the last one took
	LastError   string
	LastErrorAt time.Time
}

// LastTransport is what carried a relay's last connection, kept across
// runs (`tersereader relay list`).
type LastTransport struct {
	Transport string
	At        time.Time
}

// Node is everything the reader asks of the network side.
type Node interface {
	// Connect starts the relay connections (idempotent). Offline
	// commands never call it; Blob calls it when it must fetch.
	Connect() error
	// Sync connects, waits until every subscription has caught up and
	// the automatic downloads are done (or the timeout), and reports
	// whether everything arrived.
	Sync(timeout time.Duration) (bool, error)
	// Changed is signalled whenever the node holds something new.
	Changed() <-chan struct{}
	// Log delivers the node's messages for people.
	Log() <-chan string

	// Timeline: article and document entries of the subscribed feeds,
	// newest first in arrival order.
	Timeline() []Entry
	// Subscriptions lists the subscribed feeds (without entries).
	Subscriptions() []Feed
	// Feed describes a feed given by address (hints kept).
	Feed(address string) (Feed, error)
	// Label names a feed: nickname or display name with the short key.
	Label(key string) string

	Subscribe(address string) (isNew bool, err error)
	Unsubscribe(key string) error
	SetNickname(key, name string) error

	// HeldBlob returns a blob from the store only.
	HeldBlob(id string) ([]byte, bool)
	// Blob returns a blob from the store or the relays, verified.
	Blob(id string) ([]byte, error)
	// ArticleTitle is the title of the first article entry stored for a
	// blob of that size; ok is false if none is held (a title may be "").
	ArticleTitle(id string, size int) (title string, ok bool)
	// ArticleEntry is the first article entry (kind 1) stored for a blob,
	// of any size; ok is false if none is held (LOCAL.md 4.3, Article).
	// It answers from what is held only, never from the network.
	ArticleEntry(id string) (Entry, bool)

	Relays() []Relay
	ConfiguredRelays() []string
	SetRelays(urls []string) error
	// LastTransports: what carried each relay's last connection, by URL,
	// kept across runs; nil when this node does not keep it.
	LastTransports() map[string]LastTransport

	Close()
}
