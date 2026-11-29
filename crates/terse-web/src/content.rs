//! The content device (SPEC §content) for `terse-web`:
//! - In-memory + IndexedDB-backed blobs, named records, feed identity,
//!   subscriptions, nicknames, and verified feed entries.
//! - Async WebSocket relay protocol (`net.rs`) for `GET`, `PUT`, `PUBLISH`,
//!   `SUBSCRIBE`, `UNSUBSCRIBE`, `FIND`, and live pushed `ENTRY` frames.
//! - Interactive browser consent queue for `Subscribe`, `Unsubscribe`,
//!   `Publish`, `SetProfile`, and `SetNickname`.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use terse_core::content::{FIND_MORE, MAX_RECORD, RequestKind};
use terse_core::{Completion, Machine, Outcome, Request};

use crate::net::{self, RelayMsg};

const MAX_RECORDS: usize = 256;
const MAX_TOTAL: usize = 1_048_576;
const PENDING_TIMEOUT_FRAMES: u32 = 600; // 10 seconds at 60 fps

/// Deterministic binary owner key for Device 4 named records (matches IndexedDB).
fn owner_key(machine: &Machine) -> Vec<u8> {
    match machine.identity() {
        Some(id) => {
            let mut k = Vec::with_capacity(33 + id.name.len());
            k.push(1);
            k.extend_from_slice(&id.publisher);
            k.extend_from_slice(&id.name);
            k
        }
        None => {
            let mut k = Vec::with_capacity(33);
            k.push(2);
            k.extend_from_slice(machine.image_id());
            k
        }
    }
}

fn program_title(machine: &Machine) -> String {
    match machine.identity() {
        Some(id) => String::from_utf8_lossy(&id.name).into_owned(),
        None => "A program".into(),
    }
}

enum PendingReq {
    Get { serial: u32, handle: u8, id: [u8; 32], offset: u32, length: u16, age: u32 },
    Find { serial: u32, handle: u8, scope: u8, query: Vec<u8>, length: u16, age: u32 },
    Publish { serial: u32, handle: u8, seq: u32, entry: Vec<u8>, age: u32 },
}

struct ConsentItem {
    serial: u32,
    handle: u8,
    prompt: String,
    kind: RequestKind,
    unix_time: u32,
}

#[derive(Default)]
pub struct Content {
    blobs: HashMap<[u8; 32], Vec<u8>>,
    records: HashMap<Vec<u8>, BTreeMap<Vec<u8>, Vec<u8>>>,
    identity: Option<[u8; 32]>,
    subscriptions: BTreeSet<[u8; 32]>,
    nicknames: BTreeMap<[u8; 32], String>,
    entries: BTreeMap<([u8; 32], u32), Vec<u8>>,
    arrivals: Vec<([u8; 32], u32)>,
    arrivals_seen: BTreeSet<([u8; 32], u32)>,
    find_cursors: HashMap<(u32, u8), (Vec<u8>, Vec<u8>)>, // (serial, scope) -> (query, cursor)

    pub consent_interactive: bool,
    ws_connected: bool,
    next_req: u32,
    pending: HashMap<u32, PendingReq>,
    consent_queue: VecDeque<ConsentItem>,
    ready: HashMap<u32, Vec<Completion>>,
    ws_out: VecDeque<Vec<u8>>,
    persist_out: Vec<u8>,
}

impl Content {
    /// Stores `data` in memory (bundle blobs do not persist to IndexedDB).
    pub fn put(&mut self, data: Vec<u8>) -> [u8; 32] {
        let id = *blake3::hash(&data).as_bytes();
        self.blobs.entry(id).or_insert(data);
        id
    }

    /// Stores `data` in memory and emits a persistence op for IndexedDB.
    pub fn put_persist(&mut self, data: Vec<u8>) -> [u8; 32] {
        let id = *blake3::hash(&data).as_bytes();
        if !self.blobs.contains_key(&id) {
            net::emit_put_blob(&mut self.persist_out, &data);
            self.blobs.insert(id, data);
        }
        id
    }

    pub fn get(&self, id: &[u8; 32]) -> Option<&[u8]> {
        self.blobs.get(id).map(Vec::as_slice)
    }

    pub fn feed_public_key(&self) -> Option<[u8; 32]> {
        self.identity.as_ref().map(net::public_key)
    }

    /// Ensures an Ed25519 identity seed exists (using `seed` if none is loaded yet).
    pub fn ensure_identity(&mut self, seed: [u8; 32]) -> [u8; 32] {
        if let Some(s) = self.identity {
            return net::public_key(&s);
        }
        self.identity = Some(seed);
        net::emit_put_identity(&mut self.persist_out, &seed);
        net::public_key(&seed)
    }

    // ---- Hydration from IndexedDB (no persist_out emitted) -----------------

    pub fn hydrate_record(&mut self, owner: Vec<u8>, name: Vec<u8>, data: Vec<u8>) {
        self.records.entry(owner).or_default().insert(name, data);
    }

    pub fn hydrate_blob(&mut self, data: Vec<u8>) {
        self.put(data);
    }

    pub fn hydrate_identity(&mut self, seed: [u8; 32]) {
        self.identity = Some(seed);
    }

    pub fn hydrate_sub(&mut self, feed: [u8; 32]) {
        self.subscriptions.insert(feed);
    }

    pub fn hydrate_nick(&mut self, feed: [u8; 32], name: String) {
        if name.is_empty() {
            self.nicknames.remove(&feed);
        } else {
            self.nicknames.insert(feed, name);
        }
    }

    pub fn hydrate_entry(&mut self, bytes: Vec<u8>) {
        if let Ok(e) = tersenet::verify_entry(&bytes) {
            let key = (e.feed, e.seq);
            self.entries.insert(key, bytes);
            if self.arrivals_seen.insert(key) {
                self.arrivals.push(key);
            }
        }
    }

    // ---- Persistence / WebSocket / Consent drains --------------------------

    pub fn take_persist(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.persist_out)
    }

    pub fn poll_ws_out(&mut self) -> Option<Vec<u8>> {
        self.ws_out.pop_front()
    }

    pub fn take_ready(&mut self, serial: u32) -> Vec<Completion> {
        self.ready.remove(&serial).unwrap_or_default()
    }

    pub fn consent_prompt(&self) -> Option<&str> {
        self.consent_queue.front().map(|c| c.prompt.as_str())
    }

    pub fn ws_set_connected(&mut self, connected: bool) {
        let was = self.ws_connected;
        self.ws_connected = connected;
        if connected && !was {
            // Re-subscribe all followed feeds (and own feed if any).
            let mut feeds: BTreeSet<[u8; 32]> = self.subscriptions.clone();
            if let Some(pk) = self.feed_public_key() {
                feeds.insert(pk);
            }
            for feed in feeds {
                let after = self.highest_seq(&feed);
                let req = self.alloc_req();
                self.ws_out.push_back(net::encode_subscribe(req, &feed, after));
            }
        } else if !connected && was {
            // Fail any in-flight relay requests so programs don't wait.
            let pending = std::mem::take(&mut self.pending);
            for (_, p) in pending {
                self.fail_pending(p);
            }
        }
    }

    pub fn ws_recv(&mut self, bytes: &[u8]) {
        let Some(msg) = net::decode_reply(bytes) else { return };
        match msg {
            RelayMsg::GetReply { req, status, data } => {
                let Some(PendingReq::Get { serial, handle, id, offset, length, .. }) = self.pending.remove(&req) else {
                    return;
                };
                let outcome = if status == net::STATUS_DONE && *blake3::hash(&data).as_bytes() == id {
                    let size = data.len() as u32;
                    let start = (offset as usize).min(data.len());
                    let end = (start + length as usize).min(data.len());
                    let slice = data[start..end].to_vec();
                    self.put_persist(data);
                    Outcome::Got { size, data: slice }
                } else {
                    Outcome::NotFound
                };
                self.push_ready(serial, handle, outcome);
            }
            RelayMsg::PutReply { .. } => {}
            RelayMsg::Subscribed { .. } => {}
            RelayMsg::StatusReply { kind, req, status } => {
                if kind == net::PUBLISH_REPLY {
                    if let Some(PendingReq::Publish { serial, handle, seq, entry, .. }) = self.pending.remove(&req) {
                        if status == net::STATUS_DONE {
                            self.store_verified_entry(entry);
                            self.push_ready(serial, handle, Outcome::Published { seq });
                        } else {
                            self.push_ready(serial, handle, Outcome::Failed);
                        }
                    }
                }
            }
            RelayMsg::Entry(raw) => {
                self.store_verified_entry(raw);
            }
            RelayMsg::Found { req, status, entries, cursor } => {
                let Some(PendingReq::Find { serial, handle, scope, query, length, .. }) = self.pending.remove(&req) else {
                    return;
                };
                if status != net::STATUS_DONE {
                    self.push_ready(serial, handle, Outcome::Failed);
                    return;
                }
                let mut valid = Vec::new();
                for raw in entries {
                    if let Ok(e) = tersenet::verify_entry(&raw) {
                        let local = self.blobs.contains_key(&e.blob);
                        let unsigned = &raw[..raw.len() - net::ENTRY_SIG_LEN];
                        valid.push(net::timeline_record(unsigned, local));
                    }
                }
                let has_more = !cursor.is_empty();
                if has_more {
                    self.find_cursors.insert((serial, scope), (query, cursor));
                } else {
                    self.find_cursors.remove(&(serial, scope));
                }
                let count = (valid.len() as u32) | if has_more { FIND_MORE } else { 0 };
                let data = net::fill_records(valid, length as usize);
                self.push_ready(serial, handle, Outcome::Records { total: count, data });
            }
        }
    }

    pub fn consent_reply(&mut self, allow: bool) {
        let Some(item) = self.consent_queue.pop_front() else { return };
        if !allow {
            self.push_ready(item.serial, item.handle, Outcome::Refused);
            return;
        }
        match item.kind {
            RequestKind::Subscribe { feed, .. } => {
                if !tersenet::valid_feed_key(&feed) {
                    self.push_ready(item.serial, item.handle, Outcome::Failed);
                    return;
                }
                if self.subscriptions.insert(feed) {
                    net::emit_put_sub(&mut self.persist_out, &feed);
                }
                if self.ws_connected {
                    let after = self.highest_seq(&feed);
                    let req = self.alloc_req();
                    self.ws_out.push_back(net::encode_subscribe(req, &feed, after));
                }
                self.push_ready(item.serial, item.handle, Outcome::Done);
            }
            RequestKind::Unsubscribe { feed } => {
                if self.subscriptions.remove(&feed) {
                    net::emit_del_sub(&mut self.persist_out, &feed);
                }
                if self.ws_connected {
                    let req = self.alloc_req();
                    self.ws_out.push_back(net::encode_unsubscribe(req, &feed));
                }
                self.push_ready(item.serial, item.handle, Outcome::Done);
            }
            RequestKind::SetNickname { feed, name } => {
                let text = String::from_utf8_lossy(&name).into_owned();
                if text.is_empty() {
                    self.nicknames.remove(&feed);
                } else {
                    self.nicknames.insert(feed, text);
                }
                net::emit_put_nick(&mut self.persist_out, &feed, &name);
                self.push_ready(item.serial, item.handle, Outcome::Done);
            }
            RequestKind::Publish { blob, title, kind, reply_to } => {
                let Some(seed) = self.identity else {
                    self.push_ready(item.serial, item.handle, Outcome::Failed);
                    return;
                };
                let Some(data) = self.blobs.get(&blob).cloned() else {
                    self.push_ready(item.serial, item.handle, Outcome::NotFound);
                    return;
                };
                let pk = net::public_key(&seed);
                let seq = self.highest_seq(&pk) + 1;
                let Some(entry) = net::sign_entry(&seed, seq, item.unix_time, kind, data.len() as u32, &blob, &reply_to, &title) else {
                    self.push_ready(item.serial, item.handle, Outcome::Failed);
                    return;
                };
                if self.ws_connected {
                    let put_req = self.alloc_req();
                    self.ws_out.push_back(net::encode_put(put_req, &data));
                    let pub_req = self.alloc_req();
                    self.ws_out.push_back(net::encode_publish(pub_req, &entry));
                    self.pending.insert(pub_req, PendingReq::Publish {
                        serial: item.serial,
                        handle: item.handle,
                        seq,
                        entry,
                        age: 0,
                    });
                } else {
                    self.store_verified_entry(entry);
                    self.push_ready(item.serial, item.handle, Outcome::Published { seq });
                }
            }
            RequestKind::SetProfile { name, listed } => {
                let Some(seed) = self.identity else {
                    self.push_ready(item.serial, item.handle, Outcome::Failed);
                    return;
                };
                let body = format!("listed: {}\n", if listed { "yes" } else { "no" }).into_bytes();
                let blob = self.put_persist(body.clone());
                let pk = net::public_key(&seed);
                let seq = self.highest_seq(&pk) + 1;
                let Some(entry) = net::sign_entry(&seed, seq, item.unix_time, 2, body.len() as u32, &blob, &[0; 32], &name) else {
                    self.push_ready(item.serial, item.handle, Outcome::Failed);
                    return;
                };
                if self.ws_connected {
                    let put_req = self.alloc_req();
                    self.ws_out.push_back(net::encode_put(put_req, &body));
                    let pub_req = self.alloc_req();
                    self.ws_out.push_back(net::encode_publish(pub_req, &entry));
                    self.pending.insert(pub_req, PendingReq::Publish {
                        serial: item.serial,
                        handle: item.handle,
                        seq,
                        entry,
                        age: 0,
                    });
                } else {
                    self.store_verified_entry(entry);
                    self.push_ready(item.serial, item.handle, Outcome::Published { seq });
                }
            }
            _ => self.push_ready(item.serial, item.handle, Outcome::Refused),
        }
    }

    /// Advances pending request timeouts (call once per machine frame).
    pub fn tick(&mut self) {
        let mut expired = Vec::new();
        for (&req, p) in &mut self.pending {
            let age = match p {
                PendingReq::Get { age, .. } | PendingReq::Find { age, .. } | PendingReq::Publish { age, .. } => age,
            };
            *age += 1;
            if *age >= PENDING_TIMEOUT_FRAMES {
                expired.push(req);
            }
        }
        for req in expired {
            if let Some(p) = self.pending.remove(&req) {
                self.fail_pending(p);
            }
        }
    }

    fn fail_pending(&mut self, p: PendingReq) {
        match p {
            PendingReq::Get { serial, handle, .. } => self.push_ready(serial, handle, Outcome::NotFound),
            PendingReq::Find { serial, handle, .. } | PendingReq::Publish { serial, handle, .. } => {
                self.push_ready(serial, handle, Outcome::Failed)
            }
        }
    }

    fn push_ready(&mut self, serial: u32, handle: u8, outcome: Outcome) {
        self.ready.entry(serial).or_default().push(Completion { handle, outcome });
    }

    fn alloc_req(&mut self) -> u32 {
        self.next_req = self.next_req.wrapping_add(1).max(1);
        self.next_req
    }

    fn highest_seq(&self, feed: &[u8; 32]) -> u32 {
        self.entries
            .range((*feed, 0)..=(*feed, u32::MAX))
            .next_back()
            .map_or(0, |((_, seq), _)| *seq)
    }

    fn store_verified_entry(&mut self, bytes: Vec<u8>) {
        if let Ok(e) = tersenet::verify_entry(&bytes) {
            let key = (e.feed, e.seq);
            if !self.entries.contains_key(&key) {
                net::emit_put_entry(&mut self.persist_out, &bytes);
                self.entries.insert(key, bytes);
                if self.arrivals_seen.insert(key) {
                    self.arrivals.push(key);
                }
            }
        }
    }

    /// The built-in program `name` among `builtins` (SPEC §machines.calls).
    pub fn find_builtin(&self, name: &[u8], builtins: &[[u8; 32]]) -> Option<[u8; 32]> {
        builtins.iter().copied().find(|id| {
            let Some(bytes) = self.get(id) else { return false };
            let title = bytes.get(16..32).unwrap_or_default();
            let len = title.iter().position(|&b| b == 0).unwrap_or(title.len());
            title[..len] == name[..]
        })
    }

    /// Answers `request` synchronously if possible, or queues an async relay/consent job.
    pub fn submit(&mut self, serial: u32, machine: &Machine, request: Request, unix_time: u32) -> Option<Outcome> {
        let handle = request.handle;
        match request.kind {
            RequestKind::Get { id, offset, length } => match self.get(&id) {
                Some(blob) => {
                    let start = (offset as usize).min(blob.len());
                    let end = (start + length as usize).min(blob.len());
                    Some(Outcome::Got { size: blob.len() as u32, data: blob[start..end].to_vec() })
                }
                None if self.ws_connected => {
                    let req = self.alloc_req();
                    self.ws_out.push_back(net::encode_get(req, &id));
                    self.pending.insert(req, PendingReq::Get { serial, handle, id, offset, length, age: 0 });
                    None
                }
                None => Some(Outcome::NotFound),
            },
            RequestKind::Put { data } => {
                let id = self.put_persist(data);
                Some(Outcome::Put { id })
            }
            RequestKind::Identity => match self.feed_public_key() {
                Some(key) => Some(Outcome::Identity { key }),
                None => Some(Outcome::Failed),
            },
            RequestKind::Subscriptions { offset, length } => {
                let feeds: Vec<[u8; 32]> = self.subscriptions.iter().copied().collect();
                let recs = feeds.iter().skip(offset as usize).map(|f| net::subscription_record(f, self.highest_seq(f)));
                Some(Outcome::Records { total: feeds.len() as u32, data: net::fill_records(recs, length as usize) })
            }
            RequestKind::Names { offset, length } => {
                let feeds: BTreeSet<[u8; 32]> = self.subscriptions.iter().copied().chain(self.nicknames.keys().copied()).collect();
                let recs = feeds.iter().skip(offset as usize).map(|feed| {
                    let declared = self.latest_profile_name(feed);
                    let nick = self.nicknames.get(feed);
                    let flags = (nick.is_some() as u8)
                        | ((declared.is_some() as u8) << 1)
                        | ((!self.subscriptions.contains(feed) as u8) << 2);
                    let name = nick.cloned().or(declared).unwrap_or_default();
                    net::name_record(feed, flags, name.as_bytes())
                });
                Some(Outcome::Records { total: feeds.len() as u32, data: net::fill_records(recs, length as usize) })
            }
            RequestKind::Timeline { offset, length } => {
                let mut list: Vec<([u8; 32], u32)> = self
                    .arrivals
                    .iter()
                    .rev()
                    .copied()
                    .filter(|(f, seq)| {
                        self.subscriptions.contains(f)
                            && self
                                .entries
                                .get(&(*f, *seq))
                                .and_then(|b| tersenet::verify_entry(b).ok())
                                .is_some_and(|e| e.kind == 1 || e.kind == 4)
                    })
                    .collect();
                // Include own feed articles if subscribed or not.
                if let Some(pk) = self.feed_public_key() {
                    if !self.subscriptions.contains(&pk) {
                        for &(f, seq) in self.arrivals.iter().rev() {
                            if f == pk
                                && self
                                    .entries
                                    .get(&(f, seq))
                                    .and_then(|b| tersenet::verify_entry(b).ok())
                                    .is_some_and(|e| e.kind == 1 || e.kind == 4)
                            {
                                list.push((f, seq));
                            }
                        }
                    }
                }
                let recs = list.iter().skip(offset as usize).filter_map(|key| {
                    let raw = self.entries.get(key)?;
                    let e = tersenet::verify_entry(raw).ok()?;
                    let local = self.blobs.contains_key(&e.blob);
                    let unsigned = &raw[..raw.len() - net::ENTRY_SIG_LEN];
                    Some(net::timeline_record(unsigned, local))
                });
                Some(Outcome::Records { total: list.len() as u32, data: net::fill_records(recs, length as usize) })
            }
            RequestKind::Programs { offset, length } => {
                let mut latest: BTreeMap<([u8; 32], String), Vec<u8>> = BTreeMap::new();
                for ((feed, _), raw) in &self.entries {
                    if !self.subscriptions.contains(feed) {
                        continue;
                    }
                    if let Ok(e) = tersenet::verify_entry(raw) {
                        if e.kind == 3 {
                            latest.insert((*feed, e.title.to_string()), raw.clone());
                        }
                    }
                }
                let total = latest.len() as u32;
                let recs = latest.values().skip(offset as usize).filter_map(|raw| {
                    let e = tersenet::verify_entry(raw).ok()?;
                    let local = self.blobs.contains_key(&e.blob);
                    let unsigned = &raw[..raw.len() - net::ENTRY_SIG_LEN];
                    Some(net::timeline_record(unsigned, local))
                });
                Some(Outcome::Records { total, data: net::fill_records(recs, length as usize) })
            }
            RequestKind::Find { scope, query, length } => {
                if !self.ws_connected {
                    return Some(Outcome::Failed);
                }
                let req = self.alloc_req();
                self.ws_out.push_back(net::encode_find(req, scope, &query, Some(&[])));
                self.pending.insert(req, PendingReq::Find { serial, handle, scope, query, length, age: 0 });
                None
            }
            RequestKind::FindMore { scope, length } => {
                if !self.ws_connected {
                    return Some(Outcome::Failed);
                }
                let Some((query, cursor)) = self.find_cursors.get(&(serial, scope)).cloned() else {
                    return Some(Outcome::NotFound);
                };
                let req = self.alloc_req();
                self.ws_out.push_back(net::encode_find(req, scope, &query, Some(&cursor)));
                self.pending.insert(req, PendingReq::Find { serial, handle, scope, query, length, age: 0 });
                None
            }
            // NETWORK 4.10: no Replies request from the page yet; the
            // article entry of a blob from what the page holds; no screen
            // of the host's for writing a reply.
            RequestKind::Replies { .. } => Some(Outcome::Failed),
            RequestKind::WriteReply { .. } => Some(Outcome::Refused),
            RequestKind::Article { id, length } => {
                let found = self.arrivals.iter().copied().find_map(|key| {
                    let raw = self.entries.get(&key)?;
                    let e = tersenet::verify_entry(raw).ok()?;
                    (e.kind == 1 && e.blob == id && self.subscriptions.contains(&key.0)).then(|| {
                        net::timeline_record(&raw[..raw.len() - net::ENTRY_SIG_LEN], self.blobs.contains_key(&e.blob))
                    })
                });
                Some(match found {
                    Some(r) => Outcome::Records { total: 1, data: net::fill_records([r], length as usize) },
                    None => Outcome::NotFound,
                })
            }
            kind @ (RequestKind::Subscribe { .. }
            | RequestKind::Unsubscribe { .. }
            | RequestKind::Publish { .. }
            | RequestKind::SetProfile { .. }
            | RequestKind::SetNickname { .. }) => {
                if !self.consent_interactive {
                    return Some(Outcome::Refused);
                }
                let prog = program_title(machine);
                let prompt = match &kind {
                    RequestKind::Subscribe { .. } => format!("{prog} wants to subscribe to a feed"),
                    RequestKind::Unsubscribe { .. } => format!("{prog} wants to unsubscribe from a feed"),
                    RequestKind::Publish { title, .. } => {
                        let t = String::from_utf8_lossy(title);
                        format!("{prog} wants to publish \"{t}\"")
                    }
                    RequestKind::SetProfile { name, .. } => {
                        let n = String::from_utf8_lossy(name);
                        format!("{prog} wants to set your profile name to \"{n}\"")
                    }
                    RequestKind::SetNickname { name, .. } => {
                        let n = String::from_utf8_lossy(name);
                        if n.is_empty() {
                            format!("{prog} wants to remove a feed nickname")
                        } else {
                            format!("{prog} wants to nickname a feed \"{n}\"")
                        }
                    }
                    _ => unreachable!(),
                };
                self.consent_queue.push_back(ConsentItem { serial, handle, prompt, kind, unix_time });
                None
            }
            RequestKind::Save { name, data } => {
                let owner = owner_key(machine);
                let records = self.records.entry(owner.clone()).or_default();
                let old = records.get(&name).map_or(0, Vec::len);
                let count = records.len() + !records.contains_key(&name) as usize;
                let total = records.values().map(Vec::len).sum::<usize>() - old + data.len();
                if data.len() > MAX_RECORD || count > MAX_RECORDS || total > MAX_TOTAL {
                    return Some(Outcome::NoRoom);
                }
                net::emit_put_record(&mut self.persist_out, &owner, &name, &data);
                records.insert(name, data);
                Some(Outcome::Done)
            }
            RequestKind::Load { name, offset, length } => {
                let owner = owner_key(machine);
                match self.records.get(&owner).and_then(|r| r.get(&name)) {
                    Some(data) => {
                        let start = (offset as usize).min(data.len());
                        let end = (start + length as usize).min(data.len());
                        Some(Outcome::Got { size: data.len() as u32, data: data[start..end].to_vec() })
                    }
                    None => Some(Outcome::NotFound),
                }
            }
            RequestKind::Delete { name } => {
                let owner = owner_key(machine);
                if let Some(r) = self.records.get_mut(&owner) {
                    if r.remove(&name).is_some() {
                        net::emit_del_record(&mut self.persist_out, &owner, &name);
                    }
                }
                Some(Outcome::Done)
            }
            RequestKind::Records { offset, length } => {
                let owner = owner_key(machine);
                let empty = BTreeMap::new();
                let records = self.records.get(&owner).unwrap_or(&empty);
                let mut data = Vec::new();
                for (name, value) in records.iter().skip(offset as usize) {
                    if data.len() + 36 > length as usize {
                        break;
                    }
                    let mut r = [0u8; 36];
                    r[..name.len()].copy_from_slice(name);
                    r[32..].copy_from_slice(&(value.len() as u32).to_le_bytes());
                    data.extend_from_slice(&r);
                }
                Some(Outcome::Records { total: records.len() as u32, data })
            }
        }
    }

    fn latest_profile_name(&self, feed: &[u8; 32]) -> Option<String> {
        for (_, raw) in self.entries.range((*feed, 0)..=(*feed, u32::MAX)).rev() {
            if let Ok(e) = tersenet::verify_entry(raw) {
                if e.kind == 2 {
                    return Some(e.title.to_string());
                }
            }
        }
        None
    }
}
