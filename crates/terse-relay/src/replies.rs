//! The reply index (NETWORK 4.10): for each article replied to (by its
//! blob ID), the replies this relay holds, in the order it stored them,
//! at most [`MAX_REPLIES`] of them; when another arrives, the one stored
//! first leaves the index. A reply leaves it too when its entry is
//! dropped (the feed's limits, a denial).
//!
//! It is in memory only, one record per reply kept, so it grows with the
//! entries the relay keeps, never with the traffic it has seen; the relay
//! builds it at start from the entries it holds, in the order of the
//! arrival log.

use std::collections::{HashMap, VecDeque};

use terse_net::FeedKey;
use terse_net::blob::{BlobId, blob_id};

/// Replies indexed per article (NETWORK 4.10).
pub const MAX_REPLIES: usize = 1024;

/// A reply: its feed and `seq`.
pub type Reply = (FeedKey, u32);

#[derive(Debug, Default)]
pub struct ReplyIndex {
    by_target: HashMap<BlobId, VecDeque<Reply>>,
    target_of: HashMap<Reply, BlobId>,
    /// Replies that left the index because of the bound.
    displaced: u64,
}

impl ReplyIndex {
    /// Indexes a reply stored now (last in its target's order). One
    /// already indexed is left where it is.
    pub fn add(&mut self, target: BlobId, reply: Reply) {
        if self.target_of.contains_key(&reply) {
            return;
        }
        let list = self.by_target.entry(target).or_default();
        if list.len() >= MAX_REPLIES
            && let Some(first) = list.pop_front()
        {
            self.target_of.remove(&first);
            self.displaced += 1;
        }
        list.push_back(reply);
        self.target_of.insert(reply, target);
    }

    /// Takes an entry out of the index (its entry was dropped); nothing
    /// if it is not there.
    pub fn remove(&mut self, reply: &Reply) {
        let Some(target) = self.target_of.remove(reply) else { return };
        if let Some(list) = self.by_target.get_mut(&target) {
            list.retain(|r| r != reply);
            if list.is_empty() {
                self.by_target.remove(&target);
            }
        }
    }

    /// Takes every reply of `feed` out of the index (a denied feed).
    pub fn remove_feed(&mut self, feed: &FeedKey) {
        let of_feed: Vec<Reply> = self.target_of.keys().filter(|(f, _)| f == feed).copied().collect();
        for r in of_feed {
            self.remove(&r);
        }
    }

    /// The replies to `target` after `after` (`None`: from the first), in
    /// the order they were stored; `None` if `after` is not in the index
    /// for that target (the cursor cannot be continued from).
    pub fn after(&self, target: &BlobId, after: Option<Reply>) -> Option<Vec<Reply>> {
        let list = self.by_target.get(target);
        let Some(after) = after else { return Some(list.map(|l| l.iter().copied().collect()).unwrap_or_default()) };
        let list = list?;
        let at = list.iter().position(|r| *r == after)?;
        Some(list.iter().skip(at + 1).copied().collect())
    }

    /// Replies indexed, in all.
    pub fn len(&self) -> usize {
        self.target_of.len()
    }

    pub fn is_empty(&self) -> bool {
        self.target_of.is_empty()
    }

    /// Articles with replies indexed.
    pub fn targets(&self) -> usize {
        self.by_target.len()
    }

    /// Replies that left the index because of the bound, since start.
    pub fn displaced(&self) -> u64 {
        self.displaced
    }
}

/// What a Replies cursor holds (NETWORK 4.10: the relay's own): `0Ah`, 8
/// bytes of the BLAKE3 hash of `0Ah` and the target (so a cursor of
/// another target is refused), then the feed key and `seq` (4, LE) of the
/// page's last reply: 45 bytes.
pub fn encode_cursor(target: &BlobId, last: Reply) -> Vec<u8> {
    let mut c = vec![terse_net::protocol::REPLIES];
    c.extend_from_slice(&tag(target));
    c.extend_from_slice(&last.0);
    c.extend_from_slice(&last.1.to_le_bytes());
    c
}

/// The last reply a cursor names, or `None` if this relay did not make
/// it for `target`.
pub fn decode_cursor(c: &[u8], target: &BlobId) -> Option<Reply> {
    if c.len() != 45 || c[0] != terse_net::protocol::REPLIES || c[1..9] != tag(target) {
        return None;
    }
    Some((c[9..41].try_into().unwrap(), u32::from_le_bytes(c[41..45].try_into().unwrap())))
}

fn tag(target: &BlobId) -> [u8; 8] {
    blob_id(&[&[terse_net::protocol::REPLIES][..], target].concat())[..8].try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_bound_and_removal() {
        let mut ix = ReplyIndex::default();
        let (a, b) = ([1; 32], [2; 32]);
        ix.add(a, ([9; 32], 1));
        ix.add(b, ([9; 32], 2));
        ix.add(a, ([8; 32], 1));
        ix.add(a, ([9; 32], 1));
        assert_eq!(ix.after(&a, None), Some(vec![([9; 32], 1), ([8; 32], 1)]), "storage order, each once");
        assert_eq!(ix.after(&a, Some(([9; 32], 1))), Some(vec![([8; 32], 1)]));
        assert_eq!(ix.after(&a, Some(([7; 32], 1))), None, "a cursor whose reply is not indexed");
        assert_eq!(ix.after(&[3; 32], None), Some(Vec::new()));
        assert_eq!(ix.after(&[3; 32], Some(([9; 32], 1))), None);
        ix.remove(&([9; 32], 1));
        assert_eq!(ix.after(&a, None), Some(vec![([8; 32], 1)]));
        ix.remove_feed(&[9; 32]);
        assert_eq!((ix.len(), ix.targets()), (1, 1));

        // The bound: the reply stored first leaves the index.
        let mut ix = ReplyIndex::default();
        for i in 0..MAX_REPLIES as u32 + 3 {
            ix.add(a, ([5; 32], i + 1));
        }
        let all = ix.after(&a, None).unwrap();
        assert_eq!(all.len(), MAX_REPLIES);
        assert_eq!((all[0].1, all.last().unwrap().1), (4, MAX_REPLIES as u32 + 3));
        assert_eq!((ix.len(), ix.displaced()), (MAX_REPLIES, 3));
    }

    #[test]
    fn cursors() {
        let (a, b) = ([1; 32], [2; 32]);
        let c = encode_cursor(&a, ([4; 32], 7));
        assert_eq!(c.len(), 45);
        assert!(c.len() <= terse_net::protocol::MAX_FIND_CURSOR);
        assert_eq!(decode_cursor(&c, &a), Some(([4; 32], 7)));
        assert_eq!(decode_cursor(&c, &b), None, "another target's");
        assert_eq!(decode_cursor(&c[..44], &a), None);
        assert_eq!(decode_cursor(b"abc", &a), None);
    }
}
