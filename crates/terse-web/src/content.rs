//! The content device (SPEC §content) for `terse-web`:
//! - In-memory + IndexedDB-backed blobs, named records, feed identity,
//!   subscriptions, nicknames, and verified feed entries.
//! - Async WebSocket relay protocol (`net.rs`) for `GET`, `PUT`, `PUBLISH`,
//!   `SUBSCRIBE`, `UNSUBSCRIBE`, `FIND`, and live pushed `ENTRY` frames.
//! - Interactive browser consent queue for `Subscribe`, `Unsubscribe`,
//!   `Publish`, `SetProfile`, and `SetNickname`.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use terse_core::content::{
    FIND_MORE, MAX_RECORD, MAX_SHARED_PATH, RequestKind, SHARED_LIST_RECORD,
    shared_folder_for_path, shared_folder_for_prefix, shared_prefix_matches,
};
use terse_core::devices::Devices;
use terse_core::{Completion, Machine, Outcome, ProgramId, Request};

use crate::net::{self, RelayMsg};

const MAX_RECORDS: usize = 256;
const MAX_TOTAL: usize = 1_048_576;
const PENDING_TIMEOUT_FRAMES: u32 = 600; // 10 seconds at 60 fps
/// Who asks for content: a program's identity, else its image (SPEC
/// §content.records): a machine, or what the content driver was told of
/// one at OPEN (DEVICES.md 1.2).
pub trait Asker {
    fn identity(&self) -> Option<&ProgramId>;
    fn image_id(&self) -> &[u8; 32];
}

impl<D: Devices> Asker for Machine<D> {
    fn identity(&self) -> Option<&ProgramId> {
        Machine::identity(self)
    }

    fn image_id(&self) -> &[u8; 32] {
        Machine::image_id(self)
    }
}

/// An [`Asker`] by what OPEN says of a machine.
pub struct Opened {
    pub identity: Option<ProgramId>,
    pub image_id: [u8; 32],
}

impl Asker for Opened {
    fn identity(&self) -> Option<&ProgramId> {
        self.identity.as_ref()
    }

    fn image_id(&self) -> &[u8; 32] {
        &self.image_id
    }
}

const SHARED_OWNER: &[u8] = &[3];
const GRANTS_OWNER: &[u8] = &[4];

fn is_builtin_shell(machine: &dyn Asker) -> bool {
    matches!(machine.identity(), Some(id) if id.publisher == [0; 32] && (id.name == b"desktop" || id.name == b"shell"))
}

fn shared_folder_and_write(kind: &RequestKind) -> (String, bool) {
    match kind {
        RequestKind::SharedSave { path, .. } | RequestKind::SharedDelete { path } => (shared_folder_for_path(path), true),
        RequestKind::SharedLoad { path, .. } => (shared_folder_for_path(path), false),
        RequestKind::SharedList { prefix, .. } => (shared_folder_for_prefix(prefix), false),
        _ => unreachable!(),
    }
}

fn grant_key(owner: &[u8], folder: &str) -> Vec<u8> {
    let mut k = Vec::with_capacity(owner.len() + 1 + folder.len());
    k.extend_from_slice(owner);
    k.push(0);
    k.extend_from_slice(folder.as_bytes());
    k
}

/// Deterministic binary owner key for Device 4 named records (matches IndexedDB).
fn owner_key(machine: &dyn Asker) -> Vec<u8> {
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

/// The name the prompts give the program: its image's title, with the
/// name users know the two readers by beside it.
fn program_title(machine: &dyn Asker) -> String {
    match machine.identity() {
        Some(id) if id.name == b"soft-reader" => "The Reader (soft-reader)".into(),
        Some(id) if id.name == b"reader" => "The Simple reader (reader)".into(),
        Some(id) => String::from_utf8_lossy(&id.name).into_owned(),
        None => "A program".into(),
    }
}

/// The largest image (SPEC §image), the most a program download gets
/// (NETWORK 4.4).
pub const MAX_IMAGE: u32 = 262_208;

enum PendingReq {
    Get { serial: u32, handle: u8, id: [u8; 32], offset: u32, length: u16, age: u32 },
    /// A whole blob the page gets for itself: a program's image (for the
    /// machine `serial` if it waits to start, NETWORK 4.4) or a blob an
    /// image lists (SPEC §image.blobs), kept if it has `size` bytes.
    Fetch { id: [u8; 32], size: Option<u32>, start: Option<u32>, age: u32 },
    Find { serial: u32, handle: u8, scope: u8, query: Vec<u8>, length: u16, age: u32 },
    Publish { serial: u32, handle: u8, seq: u32, entry: Vec<u8>, age: u32 },
}

struct ConsentItem {
    serial: u32,
    handle: u8,
    prompt: String,
    kind: RequestKind,
    unix_time: u32,
    owner: Vec<u8>,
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
    /// The feed of each subscribe sent and not yet answered (by `req`).
    subscribing: HashMap<u32, [u8; 32]>,
    /// The highest `seq` a relay said it holds of the own feed: a key
    /// brought from elsewhere publishes after it, not over it.
    own_relay_highest: u32,
    /// Counts the new entries of followed feeds stored, and the program
    /// feed's programs and images downloaded (each machine is told
    /// feeds-updated when it has changed since its last frame).
    pub feeds_gen: u64,

    pub consent_interactive: bool,
    ws_connected: bool,
    next_req: u32,
    pending: HashMap<u32, PendingReq>,
    consent_queue: VecDeque<ConsentItem>,
    ready: HashMap<u32, Vec<Completion>>,
    ws_out: VecDeque<Vec<u8>>,
    persist_out: Vec<u8>,
    /// The page's program feed (NETWORK 4.4, "The program feed"): its
    /// programs are built-ins after those the bundle carries.
    pub program_feed: Option<[u8; 32]>,
    /// Images got for machines waiting to start: (serial, the image or
    /// why not), for the host to deliver.
    images_ready: Vec<(u32, Result<Vec<u8>, String>)>,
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
            feeds.extend(self.program_feed);
            for feed in feeds {
                self.send_subscribe(feed);
            }
            // The program feed's programs whose images the page lacks.
            self.download_programs();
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
                if let Some(PendingReq::Fetch { id, size, start, .. }) = self.pending.get(&req) {
                    let (id, size, start) = (*id, *size, *start);
                    self.pending.remove(&req);
                    let ok = status == net::STATUS_DONE && *blake3::hash(&data).as_bytes() == id && size.is_none_or(|s| s as usize == data.len());
                    if ok {
                        self.put_persist(data.clone());
                        self.fetch_listed(&data);
                        // A program's image here now: its record's local flag.
                        self.feeds_gen += 1;
                    }
                    if let Some(serial) = start {
                        self.images_ready.push((serial, if ok { Ok(data) } else { Err("not on the relay".into()) }));
                    }
                    return;
                }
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
            RelayMsg::Subscribed { req, highest } => {
                // The own feed: what this page published while no relay
                // was connected (or that the relay lost) goes to it now.
                let Some(feed) = self.subscribing.remove(&req) else { return };
                if Some(feed) == self.feed_public_key() {
                    self.own_relay_highest = self.own_relay_highest.max(highest);
                    self.republish_own(highest);
                }
            }
            RelayMsg::StatusReply { kind, req, status } => {
                if kind == net::SUBSCRIBE_REPLY {
                    self.subscribing.remove(&req);
                }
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
                let program = tersenet::verify_entry(&raw)
                    .ok()
                    .filter(|e| e.kind == 3 && Some(e.feed) == self.program_feed && e.size <= MAX_IMAGE)
                    .map(|e| (e.blob, e.size));
                self.store_verified_entry(raw);
                // NETWORK 4.4: the program feed's programs are downloaded
                // (their images, and the blobs those list), in the
                // background, so that the shell's lists can start them.
                if let Some((blob, size)) = program
                    && self.current_program_blob(&blob)
                {
                    self.fetch(blob, Some(size), None);
                }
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
                    self.send_subscribe(feed);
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
                let seq = self.highest_seq(&pk).max(self.own_relay_highest) + 1;
                let Some(entry) = net::sign_entry(&seed, seq, item.unix_time, kind, data.len() as u32, &blob, &reply_to, &title) else {
                    self.push_ready(item.serial, item.handle, Outcome::Failed);
                    return;
                };
                self.store_verified_entry(entry.clone());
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
                let seq = self.highest_seq(&pk).max(self.own_relay_highest) + 1;
                let Some(entry) = net::sign_entry(&seed, seq, item.unix_time, 2, body.len() as u32, &blob, &[0; 32], &name) else {
                    self.push_ready(item.serial, item.handle, Outcome::Failed);
                    return;
                };
                self.store_verified_entry(entry.clone());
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
                    self.push_ready(item.serial, item.handle, Outcome::Published { seq });
                }
            }
            RequestKind::SharedSave { .. }
            | RequestKind::SharedLoad { .. }
            | RequestKind::SharedDelete { .. }
            | RequestKind::SharedList { .. } => {
                let (folder, write) = shared_folder_and_write(&item.kind);
                self.add_shared_grant(&item.owner, &folder, write);
                let outcome = self.exec_shared(item.kind);
                self.push_ready(item.serial, item.handle, outcome);
            }
            _ => self.push_ready(item.serial, item.handle, Outcome::Refused),
        }
    }

    fn has_shared_grant(&self, owner: &[u8], folder: &str, write: bool) -> bool {
        let Some(grants) = self.records.get(GRANTS_OWNER) else { return false };
        let check = |f: &str| {
            grants.get(&grant_key(owner, f)).is_some_and(|v| !write || v == b"w")
        };
        check(folder) || check("")
    }

    fn add_shared_grant(&mut self, owner: &[u8], folder: &str, write: bool) {
        if self.has_shared_grant(owner, folder, write) {
            return;
        }
        let k = grant_key(owner, folder);
        let v = if write { b"w".to_vec() } else { b"r".to_vec() };
        net::emit_put_record(&mut self.persist_out, GRANTS_OWNER, &k, &v);
        self.records.entry(GRANTS_OWNER.to_vec()).or_default().insert(k, v);
    }

    fn exec_shared(&mut self, kind: RequestKind) -> Outcome {
        match kind {
            RequestKind::SharedSave { path, data } => {
                let owner = SHARED_OWNER.to_vec();
                let records = self.records.entry(owner.clone()).or_default();
                let old = records.get(&path).map_or(0, Vec::len);
                let count = records.len() + !records.contains_key(&path) as usize;
                let total = records.values().map(Vec::len).sum::<usize>() - old + data.len();
                if data.len() > MAX_RECORD || count > MAX_RECORDS || total > MAX_TOTAL {
                    return Outcome::NoRoom;
                }
                net::emit_put_record(&mut self.persist_out, &owner, &path, &data);
                records.insert(path, data);
                Outcome::Done
            }
            RequestKind::SharedLoad { path, offset, length } => {
                match self.records.get(SHARED_OWNER).and_then(|r| r.get(&path)) {
                    Some(data) => {
                        let start = (offset as usize).min(data.len());
                        let end = (start + length as usize).min(data.len());
                        Outcome::Got { size: data.len() as u32, data: data[start..end].to_vec() }
                    }
                    None => Outcome::NotFound,
                }
            }
            RequestKind::SharedDelete { path } => {
                if let Some(r) = self.records.get_mut(SHARED_OWNER) {
                    if r.remove(&path).is_some() {
                        net::emit_del_record(&mut self.persist_out, SHARED_OWNER, &path);
                    }
                }
                Outcome::Done
            }
            RequestKind::SharedList { prefix, offset, length } => {
                let empty = BTreeMap::new();
                let records = self.records.get(SHARED_OWNER).unwrap_or(&empty);
                let matched: Vec<(&Vec<u8>, &Vec<u8>)> =
                    records.iter().filter(|(p, _)| shared_prefix_matches(p, &prefix)).collect();
                let mut data = Vec::new();
                for (path, value) in matched.iter().skip(offset as usize) {
                    if data.len() + SHARED_LIST_RECORD > length as usize {
                        break;
                    }
                    let mut r = [0u8; SHARED_LIST_RECORD];
                    r[..path.len()].copy_from_slice(path);
                    r[MAX_SHARED_PATH..].copy_from_slice(&(value.len() as u32).to_le_bytes());
                    data.extend_from_slice(&r);
                }
                Outcome::Records { total: matched.len() as u32, data }
            }
            _ => unreachable!(),
        }
    }

    /// Advances pending request timeouts (call once per machine frame).
    pub fn tick(&mut self) {
        let mut expired = Vec::new();
        for (&req, p) in &mut self.pending {
            let age = match p {
                PendingReq::Get { age, .. }
                | PendingReq::Find { age, .. }
                | PendingReq::Publish { age, .. }
                | PendingReq::Fetch { age, .. } => age,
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
            PendingReq::Fetch { start: Some(serial), .. } => self.images_ready.push((serial, Err("the relay did not answer".into()))),
            PendingReq::Fetch { .. } => {}
            PendingReq::Get { serial, handle, .. } => self.push_ready(serial, handle, Outcome::NotFound),
            PendingReq::Find { serial, handle, .. } | PendingReq::Publish { serial, handle, .. } => {
                self.push_ready(serial, handle, Outcome::Failed)
            }
        }
    }

    fn push_ready(&mut self, serial: u32, handle: u8, outcome: Outcome) {
        self.ready.entry(serial).or_default().push(Completion { handle, outcome });
    }

    /// Subscribes on the relay to `feed` after the highest `seq` held.
    fn send_subscribe(&mut self, feed: [u8; 32]) {
        let after = self.highest_seq(&feed);
        let req = self.alloc_req();
        self.subscribing.insert(req, feed);
        self.ws_out.push_back(net::encode_subscribe(req, &feed, after));
    }

    /// Sends the relay the own feed's entries after `highest` (and their
    /// blobs, put first): those published while no relay was connected.
    fn republish_own(&mut self, highest: u32) {
        let Some(pk) = self.feed_public_key() else { return };
        let mine: Vec<Vec<u8>> = self.entries.range((pk, highest.saturating_add(1))..=(pk, u32::MAX)).map(|(_, e)| e.clone()).collect();
        for entry in mine {
            if let Ok(e) = tersenet::verify_entry(&entry) {
                if let Some(data) = self.blobs.get(&e.blob).cloned() {
                    let put_req = self.alloc_req();
                    self.ws_out.push_back(net::encode_put(put_req, &data));
                }
            }
            let pub_req = self.alloc_req();
            self.ws_out.push_back(net::encode_publish(pub_req, &entry));
        }
    }

    /// The display name of the own feed's profile in force, if any.
    pub fn own_name(&self) -> Option<String> {
        self.latest_profile_name(&self.feed_public_key()?)
    }

    /// The identity's secret seed (the page offers it as a backup file).
    pub fn identity_seed(&self) -> Option<[u8; 32]> {
        self.identity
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
                // Also the program feed's programs (NETWORK 4.4): the shell's lists.
                if (self.subscriptions.contains(&e.feed) && Some(e.feed) != self.feed_public_key())
                    || (e.kind == 3 && Some(e.feed) == self.program_feed)
                {
                    self.feeds_gen += 1;
                }
                net::emit_put_entry(&mut self.persist_out, &bytes);
                self.entries.insert(key, bytes);
                if self.arrivals_seen.insert(key) {
                    self.arrivals.push(key);
                }
            }
        }
    }

    /// The built-in program `name` (SPEC §machines.calls): the first of
    /// `builtins` (those the bundle carries) with that image title, else the
    /// program feed's current version of the program of that name.
    pub fn find_builtin(&self, name: &[u8], builtins: &[[u8; 32]]) -> Option<[u8; 32]> {
        let carried = builtins.iter().copied().find(|id| {
            let Some(bytes) = self.get(id) else { return false };
            let title = bytes.get(16..32).unwrap_or_default();
            let len = title.iter().position(|&b| b == 0).unwrap_or(title.len());
            title[..len] == name[..]
        });
        carried.or_else(|| self.program_feed_programs().into_iter().find(|(n, _)| n.as_bytes() == name).map(|(_, raw)| {
            tersenet::verify_entry(&raw).map(|e| e.blob).unwrap_or_default()
        }))
    }

    /// The current version of each program of `feed` (NETWORK 4.2), by
    /// name: the name and the entry.
    fn current_programs(&self, feed: &[u8; 32]) -> BTreeMap<String, Vec<u8>> {
        let mut latest = BTreeMap::new();
        for (_, raw) in self.entries.range((*feed, 0)..=(*feed, u32::MAX)) {
            if let Ok(e) = tersenet::verify_entry(raw)
                && e.kind == 3
            {
                latest.insert(e.title.to_string(), raw.clone());
            }
        }
        latest
    }

    fn program_feed_programs(&self) -> BTreeMap<String, Vec<u8>> {
        self.program_feed.map(|f| self.current_programs(&f)).unwrap_or_default()
    }

    /// Whether `blob` is the image of a current version of a program of the
    /// program feed, not held and not being fetched.
    fn current_program_blob(&self, blob: &[u8; 32]) -> bool {
        !self.blobs.contains_key(blob)
            && !self.fetching(blob)
            && self.program_feed_programs().values().any(|raw| tersenet::verify_entry(raw).is_ok_and(|e| e.blob == *blob))
    }

    fn fetching(&self, blob: &[u8; 32]) -> bool {
        self.pending.values().any(|p| matches!(p, PendingReq::Fetch { id, .. } if id == blob))
    }

    /// Gets the whole blob `id` from the relay for the page (see
    /// [`PendingReq::Fetch`]); `start`: the machine waiting for it as its
    /// image. Not connected: a waiting machine is told at once.
    fn fetch(&mut self, id: [u8; 32], size: Option<u32>, start: Option<u32>) {
        if !self.ws_connected {
            if let Some(serial) = start {
                self.images_ready.push((serial, Err("not downloaded yet, and no relay is connected".into())));
            }
            return;
        }
        let req = self.alloc_req();
        self.ws_out.push_back(net::encode_get(req, &id));
        self.pending.insert(req, PendingReq::Fetch { id, size, start, age: 0 });
    }

    /// Gets the blobs `image` lists (SPEC §image.blobs) that the page does
    /// not hold.
    pub fn fetch_listed(&mut self, image: &[u8]) {
        let Ok(parsed) = terse_core::Image::parse(image) else { return };
        for b in parsed.blob_list() {
            if !self.blobs.contains_key(&b.id) && !self.fetching(&b.id) {
                self.fetch(b.id, Some(b.size), None);
            }
        }
    }

    /// The image `id` for the machine `serial` to start with: at once if the
    /// page holds it (`Some`), else got from the relay and delivered by
    /// [`Self::take_images`] (`None`).
    pub fn want_image(&mut self, serial: u32, id: [u8; 32]) -> Option<Vec<u8>> {
        if let Some(bytes) = self.blobs.get(&id).cloned() {
            self.fetch_listed(&bytes);
            return Some(bytes);
        }
        self.fetch(id, None, Some(serial));
        None
    }

    /// Images got for machines waiting to start since the last call.
    pub fn take_images(&mut self) -> Vec<(u32, Result<Vec<u8>, String>)> {
        std::mem::take(&mut self.images_ready)
    }

    /// Downloads the program feed's current programs the page does not
    /// hold (NETWORK 4.4): on connecting, after the entries held came from
    /// the page's storage.
    pub fn download_programs(&mut self) {
        let wanted: Vec<([u8; 32], u32)> = self
            .program_feed_programs()
            .values()
            .filter_map(|raw| tersenet::verify_entry(raw).ok().map(|e| (e.blob, e.size)))
            .filter(|(b, size)| *size <= MAX_IMAGE && !self.blobs.contains_key(b) && !self.fetching(b))
            .collect();
        for (blob, size) in wanted {
            self.fetch(blob, Some(size), None);
        }
    }

    /// Whether the page holds the current version of the program feed's
    /// program `name` and every blob it lists: what a program started alone
    /// needs before it starts.
    pub fn has_program(&self, name: &[u8]) -> Option<[u8; 32]> {
        let id = self.find_builtin(name, &[])?;
        let image = self.blobs.get(&id)?;
        let parsed = terse_core::Image::parse(image).ok()?;
        parsed.blob_list().iter().all(|b| self.blobs.contains_key(&b.id)).then_some(id)
    }

    /// Answers `request` synchronously if possible, or queues an async relay/consent job.
    pub fn submit(&mut self, serial: u32, machine: &dyn Asker, request: Request, unix_time: u32) -> Option<Outcome> {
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
                let mut feeds: BTreeSet<[u8; 32]> = self.subscriptions.iter().copied().chain(self.nicknames.keys().copied()).collect();
                if let Some(pk) = self.feed_public_key() {
                    if self.latest_profile_name(&pk).is_some() {
                        feeds.insert(pk);
                    }
                }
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
                // SPEC §content.feeds: the subscribed feeds' and the program
                // feed's, by feed key then name; the program feed's flagged.
                let mut latest: BTreeMap<([u8; 32], String), Vec<u8>> = BTreeMap::new();
                for ((feed, _), raw) in &self.entries {
                    if !self.subscriptions.contains(feed) && self.program_feed != Some(*feed) {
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
                    let mut r = net::timeline_record(unsigned, local);
                    if self.program_feed == Some(e.feed) {
                        r[1] |= terse_core::content::FLAG_BUILTIN;
                    }
                    Some(r)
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
                self.consent_queue.push_back(ConsentItem {
                    serial,
                    handle,
                    prompt,
                    kind,
                    unix_time,
                    owner: owner_key(machine),
                });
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
            kind @ (RequestKind::SharedSave { .. }
            | RequestKind::SharedLoad { .. }
            | RequestKind::SharedDelete { .. }
            | RequestKind::SharedList { .. }) => {
                let owner = owner_key(machine);
                let (folder, write) = shared_folder_and_write(&kind);
                if is_builtin_shell(machine) || self.has_shared_grant(&owner, &folder, write) {
                    return Some(self.exec_shared(kind));
                }
                if !self.consent_interactive {
                    return Some(Outcome::Refused);
                }
                let prog = program_title(machine);
                let action = if write { "read and write" } else { "read" };
                let target = if folder.is_empty() {
                    "all shared folders".to_string()
                } else {
                    format!("shared folder \"{folder}/\"")
                };
                let prompt = format!("{prog} wants to {action} {target}");
                self.consent_queue.push_back(ConsentItem { serial, handle, prompt, kind, unix_time, owner });
                None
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
