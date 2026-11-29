//! Tersenet relay binary wire protocol (NETWORK.md), Ed25519 entry signing,
//! and IndexedDB persistence op encoding for `terse-web`.

use ed25519_dalek::{Signer, SigningKey};

pub const GET: u8 = 0x01;
pub const PUT: u8 = 0x02;
pub const PUBLISH: u8 = 0x03;
pub const SUBSCRIBE: u8 = 0x04;
pub const UNSUBSCRIBE: u8 = 0x05;
pub const FIND: u8 = 0x06;

pub const GET_REPLY: u8 = 0x81;
pub const PUT_REPLY: u8 = 0x82;
pub const PUBLISH_REPLY: u8 = 0x83;
pub const SUBSCRIBE_REPLY: u8 = 0x84;
pub const UNSUBSCRIBE_REPLY: u8 = 0x85;
pub const FIND_REPLY: u8 = 0x86;
pub const ENTRY: u8 = 0x90;

pub const STATUS_DONE: u8 = 1;
pub const STATUS_NOT_FOUND: u8 = 2;

pub const ENTRY_SIG_LEN: usize = 64;

/// Decoded relay message from a binary WebSocket frame.
#[derive(Debug, PartialEq, Eq)]
pub enum RelayMsg {
    GetReply { req: u32, status: u8, data: Vec<u8> },
    PutReply { req: u32, status: u8, id: Option<[u8; 32]> },
    StatusReply { kind: u8, req: u32, status: u8 },
    Subscribed { req: u32, highest: u32 },
    Found { req: u32, status: u8, entries: Vec<Vec<u8>>, cursor: Vec<u8> },
    Entry(Vec<u8>),
}

fn header(kind: u8, req: u32, extra: usize) -> Vec<u8> {
    let mut m = Vec::with_capacity(5 + extra);
    m.push(kind);
    m.extend_from_slice(&req.to_le_bytes());
    m
}

pub fn encode_get(req: u32, id: &[u8; 32]) -> Vec<u8> {
    let mut m = header(GET, req, 32);
    m.extend_from_slice(id);
    m
}

pub fn encode_put(req: u32, data: &[u8]) -> Vec<u8> {
    let mut m = header(PUT, req, data.len());
    m.extend_from_slice(data);
    m
}

pub fn encode_publish(req: u32, entry: &[u8]) -> Vec<u8> {
    let mut m = header(PUBLISH, req, entry.len());
    m.extend_from_slice(entry);
    m
}

pub fn encode_subscribe(req: u32, feed: &[u8; 32], after: u32) -> Vec<u8> {
    let mut m = header(SUBSCRIBE, req, 36);
    m.extend_from_slice(feed);
    m.extend_from_slice(&after.to_le_bytes());
    m
}

pub fn encode_unsubscribe(req: u32, feed: &[u8; 32]) -> Vec<u8> {
    let mut m = header(UNSUBSCRIBE, req, 32);
    m.extend_from_slice(feed);
    m
}

pub fn encode_find(req: u32, scope: u8, query: &[u8], cursor: Option<&[u8]>) -> Vec<u8> {
    let mut m = header(FIND, req, 3 + query.len() + cursor.map_or(0, <[u8]>::len));
    m.push(scope);
    m.push(query.len().min(255) as u8);
    m.extend_from_slice(&query[..query.len().min(255)]);
    if let Some(c) = cursor {
        m.push(c.len().min(255) as u8);
        m.extend_from_slice(&c[..c.len().min(255)]);
    }
    m
}

pub fn decode_reply(bytes: &[u8]) -> Option<RelayMsg> {
    let &kind = bytes.first()?;
    if kind == ENTRY {
        return Some(RelayMsg::Entry(bytes[1..].to_vec()));
    }
    if bytes.len() < 6 {
        return None;
    }
    let req = u32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
    let status = bytes[5];
    let body = &bytes[6..];
    match kind {
        GET_REPLY => Some(RelayMsg::GetReply {
            req,
            status,
            data: if status == STATUS_DONE { body.to_vec() } else { Vec::new() },
        }),
        PUT_REPLY => {
            let id = if status == STATUS_DONE && body.len() >= 32 {
                let mut a = [0u8; 32];
                a.copy_from_slice(&body[..32]);
                Some(a)
            } else {
                None
            };
            Some(RelayMsg::PutReply { req, status, id })
        }
        SUBSCRIBE_REPLY => {
            if status == STATUS_DONE && body.len() >= 4 {
                let highest = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
                Some(RelayMsg::Subscribed { req, highest })
            } else {
                Some(RelayMsg::StatusReply { kind, req, status })
            }
        }
        PUBLISH_REPLY | UNSUBSCRIBE_REPLY => Some(RelayMsg::StatusReply { kind, req, status }),
        FIND_REPLY => {
            if status != STATUS_DONE || body.is_empty() {
                return Some(RelayMsg::Found { req, status, entries: Vec::new(), cursor: Vec::new() });
            }
            let count = body[0] as usize;
            let mut at = 1usize;
            let mut entries = Vec::with_capacity(count);
            for _ in 0..count {
                if at + 2 > body.len() {
                    return None;
                }
                let len = u16::from_le_bytes([body[at], body[at + 1]]) as usize;
                at += 2;
                if at + len > body.len() {
                    return None;
                }
                entries.push(body[at..at + len].to_vec());
                at += len;
            }
            let cursor = if at < body.len() {
                let clen = body[at] as usize;
                at += 1;
                if at + clen <= body.len() { body[at..at + clen].to_vec() } else { Vec::new() }
            } else {
                Vec::new()
            };
            Some(RelayMsg::Found { req, status, entries, cursor })
        }
        _ => None,
    }
}

/// Derives the 32-byte Ed25519 public feed key from a 32-byte seed.
pub fn public_key(seed: &[u8; 32]) -> [u8; 32] {
    SigningKey::from_bytes(seed).verifying_key().to_bytes()
}

/// Builds and signs a Tersenet feed entry (NETWORK.md 4.2), returning the
/// complete signed entry bytes (verified with `tersenet::verify_entry`).
#[allow(clippy::too_many_arguments)]
pub fn sign_entry(
    seed: &[u8; 32],
    seq: u32,
    time: u32,
    kind: u8,
    size: u32,
    blob: &[u8; 32],
    reply_to: &[u8; 32],
    title: &[u8],
) -> Option<Vec<u8>> {
    if title.len() > 120 || seq == 0 || size == 0 {
        return None;
    }
    let sk = SigningKey::from_bytes(seed);
    let pk = sk.verifying_key().to_bytes();
    let mut unsigned = Vec::with_capacity(109 + title.len());
    unsigned.extend_from_slice(&pk);
    unsigned.extend_from_slice(&seq.to_le_bytes());
    unsigned.extend_from_slice(&time.to_le_bytes());
    unsigned.push(kind);
    let sz = size.to_le_bytes();
    unsigned.extend_from_slice(&sz[..3]);
    unsigned.extend_from_slice(blob);
    unsigned.extend_from_slice(reply_to);
    unsigned.push(title.len() as u8);
    unsigned.extend_from_slice(title);

    let mut msg = Vec::with_capacity(13 + unsigned.len());
    msg.extend_from_slice(b"terse-entry-0");
    msg.extend_from_slice(&unsigned);
    let sig = sk.sign(&msg).to_bytes();

    unsigned.extend_from_slice(&sig);
    if tersenet::verify_entry(&unsigned).is_ok() { Some(unsigned) } else { None }
}

// ---- IndexedDB Persistence Op Stream (WASM -> JS) --------------------------

pub const OP_PUT_RECORD: u8 = 1;
pub const OP_DEL_RECORD: u8 = 2;
pub const OP_PUT_BLOB: u8 = 3;
pub const OP_PUT_IDENTITY: u8 = 4;
pub const OP_PUT_SUB: u8 = 5;
pub const OP_DEL_SUB: u8 = 6;
pub const OP_PUT_ENTRY: u8 = 7;
pub const OP_PUT_NICK: u8 = 8;

fn push_bytes(out: &mut Vec<u8>, b: &[u8]) {
    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    out.extend_from_slice(b);
}

pub fn emit_put_record(out: &mut Vec<u8>, owner: &[u8], name: &[u8], data: &[u8]) {
    out.push(OP_PUT_RECORD);
    push_bytes(out, owner);
    push_bytes(out, name);
    push_bytes(out, data);
}

pub fn emit_del_record(out: &mut Vec<u8>, owner: &[u8], name: &[u8]) {
    out.push(OP_DEL_RECORD);
    push_bytes(out, owner);
    push_bytes(out, name);
}

pub fn emit_put_blob(out: &mut Vec<u8>, data: &[u8]) {
    out.push(OP_PUT_BLOB);
    push_bytes(out, data);
}

pub fn emit_put_identity(out: &mut Vec<u8>, seed: &[u8; 32]) {
    out.push(OP_PUT_IDENTITY);
    out.extend_from_slice(seed);
}

pub fn emit_put_sub(out: &mut Vec<u8>, feed: &[u8; 32]) {
    out.push(OP_PUT_SUB);
    out.extend_from_slice(feed);
}

pub fn emit_del_sub(out: &mut Vec<u8>, feed: &[u8; 32]) {
    out.push(OP_DEL_SUB);
    out.extend_from_slice(feed);
}

pub fn emit_put_entry(out: &mut Vec<u8>, entry: &[u8]) {
    out.push(OP_PUT_ENTRY);
    push_bytes(out, entry);
}

pub fn emit_put_nick(out: &mut Vec<u8>, feed: &[u8; 32], name: &[u8]) {
    out.push(OP_PUT_NICK);
    out.extend_from_slice(feed);
    push_bytes(out, name);
}

// ---- Content Record Helpers (SPEC §content.feeds) --------------------------

pub fn fill_records(records: impl IntoIterator<Item = Vec<u8>>, length: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for r in records {
        if out.len() + r.len() > length {
            break;
        }
        out.extend_from_slice(&r);
    }
    out
}

pub fn subscription_record(feed: &[u8; 32], highest: u32) -> Vec<u8> {
    let mut r = Vec::with_capacity(36);
    r.extend_from_slice(feed);
    r.extend_from_slice(&highest.to_le_bytes());
    r
}

pub fn name_record(feed: &[u8; 32], flags: u8, name: &[u8]) -> Vec<u8> {
    let mut r = Vec::with_capacity(34 + name.len());
    r.push((33 + name.len()) as u8);
    r.push(flags);
    r.extend_from_slice(feed);
    r.extend_from_slice(name);
    r
}

pub fn timeline_record(unsigned_entry: &[u8], local: bool) -> Vec<u8> {
    let mut r = Vec::with_capacity(2 + unsigned_entry.len());
    r.push((1 + unsigned_entry.len()) as u8);
    r.push(local as u8);
    r.extend_from_slice(unsigned_entry);
    r
}
