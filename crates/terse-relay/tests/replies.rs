//! Replies (NETWORK 4.10): the reply index of the relay, its order and
//! pages, its bound per article, the feed limits and the deny list, the
//! index built again at start, and the allowance shared with finds.

use std::path::Path;
use std::sync::Arc;

use terse_net::protocol::{self, Reply, status};
use terse_net::{BlobId, BlobStore, Entry, Identity, blob_id};
use terse_relay::deny::{self, Item};
use terse_relay::replies::MAX_REPLIES;
use terse_relay::{Answer, Connection, FINDS_PER_SECOND, Policy, Relay};

fn relay(dir: &Path, policy: Policy) -> Arc<Relay> {
    let r = Arc::new(Relay::with_policy(BlobStore::open(dir, None).unwrap(), policy).unwrap());
    r.freeze_clock();
    r
}

fn publish(r: &Relay, e: Entry, id: &Identity) -> u8 {
    r.publish(&e.sign(id).unwrap().bytes)
}

fn reply(id: &Identity, seq: u32, to: BlobId) -> Entry {
    Entry::article(id.feed_key(), seq, seq, format!("reply {seq}").as_bytes(), Some(to), &format!("r{seq}"))
}

/// Every page of the replies to `target` asked over a connection:
/// (feed's first byte, seq) of each, and the number of pages.
fn all_pages(r: &Relay, target: &BlobId) -> (Vec<(u8, u32)>, usize) {
    let mut got = Vec::new();
    let mut cursor = Vec::new();
    let mut pages = 0;
    loop {
        let (found, next) = r.replies_page(target, &cursor).expect("a page");
        assert!(found.len() <= 16);
        pages += 1;
        got.extend(found.iter().map(|b| (b[0], u32::from_le_bytes(b[32..36].try_into().unwrap()))));
        if next.is_empty() {
            return (got, pages);
        }
        cursor = next;
    }
}

fn ask(r: &Relay, conn: &Connection, m: Vec<u8>) -> Reply {
    match r.respond(conn, &m) {
        Answer::Reply(b) => protocol::decode_reply(&b).unwrap(),
        _ => panic!("no reply"),
    }
}

#[test]
fn order_pages_and_kinds() {
    let dir = tempfile::tempdir().unwrap();
    let r = relay(dir.path(), Policy::unlimited(1024));
    let (a, b) = (Identity::from_seed([1; 32]), Identity::from_seed([2; 32]));
    let target = blob_id(b"the article");
    for seq in 1..=20 {
        let who = if seq % 2 == 0 { &a } else { &b };
        assert_eq!(publish(&r, reply(who, seq, target), who), status::DONE);
    }
    // Not replies: another article's, an attachment naming it, a document.
    assert_eq!(publish(&r, reply(&a, 21, [9; 32]), &a), status::DONE);
    let mut att = reply(&a, 22, target);
    att.kind = terse_net::entry::KIND_ATTACHMENT;
    assert_eq!(publish(&r, att, &a), status::DONE);
    let mut doc = reply(&a, 23, target);
    doc.kind = terse_net::entry::KIND_DOCUMENT;
    assert_eq!(publish(&r, doc, &a), status::DONE);
    let (got, pages) = all_pages(&r, &target);
    assert_eq!(pages, 2);
    assert_eq!(got.iter().map(|g| g.1).collect::<Vec<_>>(), (1..=20).collect::<Vec<_>>(), "stored order, oldest first");
    assert_eq!(all_pages(&r, &[9; 32]).0.len(), 1);
    assert!(all_pages(&r, &[8; 32]).0.is_empty());

    // Over the wire: c 0, then the cursor; a cursor of another target, an
    // all-zero target and a cursor not made here are refused.
    let c = r.connect();
    let Reply::Found { status: 1, entries, cursor, .. } = ask(&r, &c, protocol::encode_replies(1, &target, &[])) else { panic!() };
    assert_eq!((entries.len(), cursor.len()), (16, 45));
    let wrong = ask(&r, &c, protocol::encode_replies(2, &[9; 32], &cursor));
    assert!(matches!(wrong, Reply::Found { status: 3, .. }), "{wrong:?}");
    // A reply stored after the first page comes in the next.
    assert_eq!(publish(&r, reply(&a, 30, target), &a), status::DONE);
    r.advance_clock(std::time::Duration::from_secs(2));
    let Reply::Found { status: 1, entries, cursor: end, .. } = ask(&r, &c, protocol::encode_replies(3, &target, &cursor)) else { panic!() };
    assert_eq!(entries.len(), 5);
    assert!(end.is_empty());
    assert!(matches!(ask(&r, &c, protocol::encode_replies(4, &[0; 32], &[])), Reply::Found { status: 3, .. }));
    assert!(matches!(ask(&r, &c, protocol::encode_replies(5, &target, b"abc")), Reply::Found { status: 3, .. }));
}

/// Replies count as finds for a connection's allowance.
#[test]
fn shares_the_find_allowance() {
    let dir = tempfile::tempdir().unwrap();
    let r = relay(dir.path(), Policy::unlimited(1024));
    let c = r.connect();
    for i in 0..FINDS_PER_SECOND as u32 {
        assert!(matches!(ask(&r, &c, protocol::encode_replies(i, &[7; 32], &[])), Reply::Found { status: 1, .. }));
    }
    let Reply::Found { status: s, .. } = ask(&r, &c, protocol::encode_find(9, protocol::SCOPE_ENTRIES, b"x", Some(&[]))) else { panic!() };
    assert!(s >= status::RETRY_FIRST, "a find after four replies requests waits: {s}");
}

/// At most MAX_REPLIES per article: the first stored leave the index, a
/// cursor at one of them is refused; the entries stay in their feeds.
#[test]
fn bounded_per_article() {
    let dir = tempfile::tempdir().unwrap();
    let r = relay(dir.path(), Policy::unlimited(4096));
    let a = Identity::from_seed([3; 32]);
    let target = blob_id(b"popular");
    let (first, _) = r.replies_page(&target, &[]).unwrap();
    assert!(first.is_empty());
    let mut early_cursor = Vec::new();
    for seq in 1..=MAX_REPLIES as u32 + 20 {
        assert_eq!(publish(&r, reply(&a, seq, target), &a), status::DONE);
        if seq == 17 {
            early_cursor = r.replies_page(&target, &[]).unwrap().1;
        }
    }
    let (got, _) = all_pages(&r, &target);
    assert_eq!(got.len(), MAX_REPLIES);
    assert_eq!((got[0].1, got.last().unwrap().1), (21, MAX_REPLIES as u32 + 20));
    assert!(r.replies_page(&target, &early_cursor).is_none(), "its last reply left the index");
    assert_eq!(r.feeds().seqs(&a.feed_key()).unwrap().len(), MAX_REPLIES + 20);
    assert_eq!(r.reply_index(), (MAX_REPLIES, 1, 20));
    assert!(r.bounds().contains(&format!("reply-index {MAX_REPLIES} replies to 1 articles; bound {MAX_REPLIES} per article")), "{}", r.bounds());
}

/// A feed's limit drops its oldest entries, and their replies with them.
#[test]
fn dropped_with_the_feed_limit() {
    let dir = tempfile::tempdir().unwrap();
    let r = relay(dir.path(), Policy::unlimited(256));
    let a = Identity::from_seed([4; 32]);
    let target = blob_id(b"article");
    for seq in 1..=260 {
        assert_eq!(publish(&r, reply(&a, seq, target), &a), status::DONE);
    }
    let (got, _) = all_pages(&r, &target);
    assert_eq!(got.len(), 256);
    assert_eq!(got[0].1, 5);
    assert_eq!(r.reply_index().0, 256, "the dropped entries left the index");
}

/// A denied feed's replies are left out at once and leave the index as
/// its entries are removed; others' stay.
#[test]
fn deny_removes_replies() {
    let dir = tempfile::tempdir().unwrap();
    let list = dir.path().join("deny");
    let r = relay(&dir.path().join("store"), Policy { deny: Some(list.clone()), ..Policy::unlimited(1024) });
    let (spam, ana) = (Identity::from_seed([5; 32]), Identity::from_seed([6; 32]));
    let target = blob_id(b"article");
    for seq in 1..=3 {
        assert_eq!(publish(&r, reply(&spam, seq, target), &spam), status::DONE);
    }
    assert_eq!(publish(&r, reply(&ana, 1, target), &ana), status::DONE);
    assert_eq!(all_pages(&r, &target).0.len(), 4);
    assert!(deny::add(&list, Item::Feed(spam.feed_key()), "spam").unwrap());
    r.reload_deny(false);
    assert_eq!(all_pages(&r, &target).0, [(ana.feed_key()[0], 1)], "left out at once");
    r.purge();
    assert_eq!(r.reply_index().0, 1, "removed with the entries");
}

/// At start the index is built again from the entries held, in the order
/// they were stored.
#[test]
fn built_again_at_start() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (Identity::from_seed([7; 32]), Identity::from_seed([8; 32]));
    let target = blob_id(b"article");
    {
        let r = relay(dir.path(), Policy::unlimited(1024));
        assert_eq!(publish(&r, reply(&b, 1, target), &b), status::DONE);
        assert_eq!(publish(&r, reply(&a, 1, target), &a), status::DONE);
        assert_eq!(publish(&r, reply(&b, 2, target), &b), status::DONE);
    }
    let r = relay(dir.path(), Policy::unlimited(1024));
    let got = all_pages(&r, &target).0;
    assert_eq!(got, [(b.feed_key()[0], 1), (a.feed_key()[0], 1), (b.feed_key()[0], 2)]);
}
