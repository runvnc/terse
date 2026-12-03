//go:build !thin

package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"tersereader/internal/article"
	"tersereader/internal/blake3"
	"tersereader/internal/client"
	"tersereader/internal/local"
	"tersereader/internal/localclient"
	"tersereader/internal/localnode"
	"tersereader/internal/node"
	"tersereader/internal/nodeapi"
	"tersereader/internal/render"
	"tersereader/internal/store"
	"tersereader/internal/terse"
	"tersereader/internal/vecfile"
)

// vectorEntry is an entry of vectors/entries.txt and its blob.
func vectorEntry(t *testing.T, name string) (*terse.Entry, []byte) {
	t.Helper()
	dir, err := vecfile.Dir()
	if err != nil {
		t.Fatal(err)
	}
	recs, err := vecfile.Parse(filepath.Join(dir, "entries.txt"))
	if err != nil {
		t.Fatal(err)
	}
	for _, r := range recs {
		if r.Type == "entry" && r.Name == name {
			h, _ := r.Get("bytes")
			raw, _ := vecfile.Hex(h)
			e, err := terse.ParseEntry(raw)
			if err != nil {
				t.Fatal(err)
			}
			bh, _ := r.Get("blob-hex")
			b, _ := vecfile.Hex(bh)
			return e, b
		}
	}
	t.Fatalf("no entry %s", name)
	return nil, nil
}

// replyNode is a node (not connected) holding the given vector entries and
// their blobs, and the same node reached over a socket (as a thin reader
// reaches it).
func replyNode(t *testing.T, names ...string) (*node.Node, *localclient.Client) {
	t.Helper()
	dir := filepath.Join(t.TempDir(), "store")
	st, err := store.Open(dir)
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range names {
		e, b := vectorEntry(t, name)
		if _, err := st.AddEntry(e); err != nil {
			t.Fatal(err)
		}
		if err := st.PutBlob(blake3.Sum256(b), b); err != nil {
			t.Fatal(err)
		}
		a, err := terse.ParseAddress(e.KeyHex())
		if err != nil {
			t.Fatal(err)
		}
		if _, err := st.Subscribe(a); err != nil {
			t.Fatal(err)
		}
	}
	st.Close()
	n, err := node.Open(dir, client.DefaultOptions())
	if err != nil {
		t.Fatal(err)
	}
	sd, err := os.MkdirTemp("/tmp", "tr")
	if err != nil {
		t.Fatal(err)
	}
	sock := filepath.Join(sd, "run", "node.sock")
	ln, err := local.Listen(sock)
	if err != nil {
		t.Fatal(err)
	}
	srv := localnode.Serve(n, ln)
	cl, err := localclient.Dial(sock)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { cl.Close(); srv.Close(); n.Close(); os.RemoveAll(sd) })
	return n, cl
}

// shown is an article as `show` lays it out, without link numbers, and
// its page.
func shown(n nodeapi.Node, from *nodeapi.Entry, id string, b []byte) (string, *render.Page) {
	l := prepare(n, from, id, b)
	p := render.Render(l.doc, render.Options{Width: 80})
	return p.Text(false), p
}

func TestReplyLine(t *testing.T) {
	reply, replyBlob := vectorEntry(t, "article-reply")
	target, _ := vectorEntry(t, "article")
	if reply.ReplyTo != target.Blob {
		t.Fatal("the vector `article-reply` does not reply to `article`")
	}
	key := reply.KeyHex()
	tid := target.BlobHex()
	cases := []struct {
		what    string
		names   []string
		line    string // "": no line
		article []byte
		id      string
	}{
		{"target held", []string{"article", "profile", "article-reply"},
			"In reply to “Hello” by Alice (" + terse.ShortKey(key) + ")", replyBlob, reply.BlobHex()},
		{"target held, no profile", []string{"article", "article-reply"},
			"In reply to “Hello” by " + terse.ShortKey(key), replyBlob, reply.BlobHex()},
		{"target not held", []string{"profile", "article-reply"},
			"In reply to terse:" + terse.ShortKey(tid), replyBlob, reply.BlobHex()},
		{"not a reply", []string{"article", "profile", "article-reply"},
			"", []byte("Hello, Terse!"), tid},
	}
	for _, c := range cases {
		n, cl := replyNode(t, c.names...)
		var from *nodeapi.Entry
		for _, e := range n.Timeline() {
			if e.Blob == c.id {
				e := e
				from = &e
			}
		}
		if from == nil {
			t.Fatalf("%s: no entry in the timeline", c.what)
		}
		for _, v := range []struct {
			how  string
			n    nodeapi.Node
			from *nodeapi.Entry
		}{{"in process, from the entry", n, from}, {"in process, by blob", n, nil},
			{"over the socket, from the entry", cl, from}, {"over the socket, by blob", cl, nil}} {
			text, page := shown(v.n, v.from, c.id, c.article)
			first, _, _ := strings.Cut(text, "\n")
			if c.line == "" {
				if strings.Contains(text, "In reply to") {
					t.Errorf("%s, %s: a reply line on an article that is not a reply:\n%s", c.what, v.how, text)
				}
				continue
			}
			if first != c.line {
				t.Errorf("%s, %s: first line %q, want %q", c.what, v.how, first, c.line)
			}
			// The line is a link to the article replied to, followed as
			// any article link; the reply's own text follows unchanged.
			if len(page.Links) == 0 || page.Links[0].Kind != article.LinkArticle || page.Links[0].ID != tid {
				t.Errorf("%s, %s: the line is not a link to the article: %+v", c.what, v.how, page.Links)
			}
			if !strings.Contains(text, "A reply.") {
				t.Errorf("%s, %s: the reply's text is missing:\n%s", c.what, v.how, text)
			}
		}
	}
}

// A reply is otherwise an ordinary article: listed with its title, and
// its text and title shown as for any article.
func TestReplyIsAnArticle(t *testing.T) {
	n, _ := replyNode(t, "article", "profile", "article-reply")
	reply, b := vectorEntry(t, "article-reply")
	var titles []string
	for _, e := range n.Timeline() {
		titles = append(titles, e.Title)
		if e.Blob == reply.BlobHex() && (e.Kind != nodeapi.KindArticle || e.ReplyTo == "" || !e.Held) {
			t.Errorf("timeline entry of the reply: %+v", e)
		}
	}
	if strings.Join(titles, "|") != "Re: Hello|Hello" {
		t.Errorf("timeline titles %q", titles)
	}
	l := prepare(n, nil, reply.BlobHex(), b)
	if l.title != "Re: Hello" {
		t.Errorf("title %q", l.title)
	}
	// --tokens dumps the article itself, without the line.
	if d := article.Dump(article.Parse(l.raw)); strings.Contains(d, "In reply to") {
		t.Errorf("the dump holds the reply line:\n%s", d)
	}
}
