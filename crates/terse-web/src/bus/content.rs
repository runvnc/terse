//! The content device (SPEC §content, slot 4) as a browser driver: per
//! machine, terse-core's `Content` for the state, as `terse-dev-content`
//! keeps it (a shadow of RAM, filled by READ where a request or a
//! completion needs it), and one store for every machine: the page's
//! (`crate::content`: the bundle's blobs, IndexedDB's records, the relay
//! over a WebSocket, the consent questions), which its worker reaches
//! with the same functions the single module has. Requests are taken at
//! END and completed at the machine's next BEGIN, as the page's host does
//! (or later, when the relay answers). It is also the core's host
//! services for images and programs to start (DEVICES.md 9); an image the
//! relay still has to send is answered "waiting" (`fetched::WAITING`), and
//! the core asks again in its next frame.

use std::collections::HashMap;

use terse_core::content::{ADDR, BLOCK_LEN, Content as Device4, LENGTH, SIZE};
use terse_core::machine::copy_charge;
use terse_core::machines::ProgramId;
use terse_core::system::System;
use terse_core::{Completion, ERR_UNKNOWN, Event, RAM_BASE};
use terse_proto::device::{Begin, CallIn, Device, Inputs, Mem, Reply, Session};
use terse_proto::{DeviceInfo, Open, PosEvent, Reader, SlotInfo, position, service, u32_at};

use crate::content::{Content, Opened};

/// The first byte of an image or program fetch's answer (terse-bus's
/// `services::fetched`), and the browser's fourth.
pub mod fetched {
    pub const GOT: u8 = 1;
    pub const NOT_FOUND: u8 = 2;
    pub const FAILED: u8 = 3;
    /// Not here yet: the relay is asked; ask again.
    pub const WAITING: u8 = 4;
}

/// The browser's service that starts a program alone the bundle does not
/// carry (try.html#lowbell): the request is a title (UTF-8) or, with a
/// first byte 0, an image's ID; the answer `fetched::GOT` and the image
/// once it and every blob it lists are in the page, `WAITING` while they
/// are got, `FAILED` and why once it has waited too long.
pub const START: &str = "web.start";

struct Inst {
    dev: Device4,
    asker: Opened,
    rom: Vec<u8>,
    shadow: Vec<u8>,
    completions: Vec<Completion>,
    feeds_seen: u64,
    begun: bool,
}

#[derive(Default)]
pub struct ContentDriver {
    /// The page's store, shared by every machine.
    pub content: Content,
    inst: HashMap<u32, Inst>,
    /// Images got from the relay for machines waiting to start, by tag.
    images: HashMap<u32, Result<Vec<u8>, String>>,
    /// The tags whose images are on their way.
    waiting: std::collections::HashSet<u32>,
    /// The program (or image) being got to start alone, and since when.
    loading: Option<(Vec<u8>, u32)>,
    /// The time (UTC, seconds) the page gives (0 in a reproducible run).
    pub unix_time: u32,
}

/// Guest ranges (address, length) brought into the shadow.
fn fetch(shadow: &mut [u8], mem: &mut dyn Mem, ranges: &[(u32, usize)]) {
    for &(addr, len) in ranges {
        let off = addr.wrapping_sub(RAM_BASE) as usize;
        if len == 0 || off > shadow.len() || shadow.len() - off < len {
            continue;
        }
        if let Some(b) = mem.read(addr, len) {
            shadow[off..off + len].copy_from_slice(&b);
        }
    }
}

fn snapshot(shadow: &[u8], ranges: &[(u32, usize)]) -> Vec<Vec<u8>> {
    ranges
        .iter()
        .map(|&(addr, len)| {
            let off = addr.wrapping_sub(RAM_BASE) as usize;
            if len == 0 || off > shadow.len() || shadow.len() - off < len { Vec::new() } else { shadow[off..off + len].to_vec() }
        })
        .collect()
}

fn write_back(shadow: &[u8], before: &[Vec<u8>], mem: &mut dyn Mem, ranges: &[(u32, usize)]) {
    for (&(addr, len), old) in ranges.iter().zip(before) {
        let off = addr.wrapping_sub(RAM_BASE) as usize;
        if len == 0 || off > shadow.len() || shadow.len() - off < len {
            continue;
        }
        let now = &shadow[off..off + len];
        if now != &old[..] {
            mem.write(addr, now);
        }
    }
}

impl Inst {
    /// Every guest range a completion may write.
    fn pending_ranges(&self) -> Vec<(u32, usize)> {
        let mut s = Vec::new();
        self.dev.write_state(&mut s);
        let mut v = Vec::new();
        for rec in s.chunks_exact(53) {
            if rec[0] == 0 {
                continue;
            }
            v.push((u32_at(rec, 1), BLOCK_LEN));
            let (length, addr) = (u32_at(rec, 41), u32_at(rec, 45));
            if addr != 0 && length > 0 {
                v.push((addr, length as usize));
            }
        }
        v
    }
}

/// How long a program alone is waited for, in seconds.
const LOAD_WAIT: u32 = 30;

impl ContentDriver {
    /// A driver whose store is `content` (the bundle's blobs, IndexedDB's).
    pub fn new(content: Content) -> Self {
        ContentDriver { content, ..Default::default() }
    }

    fn answer(&mut self, tag: u32, id: Option<[u8; 32]>) -> Vec<u8> {
        if let Some(got) = self.images.remove(&tag) {
            self.waiting.remove(&tag);
            return match got {
                Ok(b) => [&[fetched::GOT][..], &b].concat(),
                Err(_) => vec![fetched::NOT_FOUND],
            };
        }
        if self.waiting.contains(&tag) {
            return vec![fetched::WAITING];
        }
        let Some(id) = id else { return vec![fetched::NOT_FOUND] };
        match self.content.want_image(tag, id) {
            Some(b) => [&[fetched::GOT][..], &b].concat(),
            None => {
                self.waiting.insert(tag);
                // Not connected: it says so at once.
                for (t, got) in self.content.take_images() {
                    self.images.insert(t, got);
                }
                if self.images.contains_key(&tag) {
                    return self.answer(tag, None);
                }
                vec![fetched::WAITING]
            }
        }
    }

    /// What `web.start` answers for `what` now.
    fn start(&mut self, what: &[u8]) -> Vec<u8> {
        let now = self.unix_time;
        if self.loading.as_ref().is_none_or(|l| l.0 != what) {
            self.loading = Some((what.to_vec(), now));
        }
        let c = &mut self.content;
        c.tick();
        let image = if let Some(id) = what.strip_prefix(&[0]).and_then(|b| <[u8; 32]>::try_from(b).ok()) {
            Some(id)
        } else {
            c.download_programs();
            c.find_builtin(what, &[])
        };
        if let Some(id) = image
            && let Some(bytes) = c.get(&id).map(<[u8]>::to_vec)
        {
            c.fetch_listed(&bytes);
            let ready = terse_core::Image::parse(&bytes).is_ok_and(|i| i.blob_list().iter().all(|b| c.get(&b.id).is_some()));
            if ready {
                self.loading = None;
                return [&[fetched::GOT][..], &bytes].concat();
            }
        }
        let since = self.loading.as_ref().map_or(now, |l| l.1);
        if now.saturating_sub(since) > LOAD_WAIT {
            self.loading = None;
            return [&[fetched::FAILED][..], b"could not get it from the relay (is it connected, and does it hold the program feed?)"].concat();
        }
        vec![fetched::WAITING]
    }
}

impl Device for ContentDriver {
    fn info(&mut self, _: &Session) -> DeviceInfo {
        DeviceInfo {
            name: "terse-web content".into(),
            native: (0, 0),
            slots: vec![SlotInfo { slot: 4, version: 0, layers: Vec::new(), table: terse_proto::tables::content() }],
            services: vec![service::FETCH_IMAGE.into(), service::FETCH_PROGRAM.into(), START.into()],
            ..Default::default()
        }
    }

    fn open(&mut self, instance: u32, open: &Open, _: &Session) -> Result<(), String> {
        let identity = open.identity.as_ref().map(|(publisher, name)| ProgramId { publisher: *publisher, name: name.clone() });
        let inst = Inst {
            dev: Device4::default(),
            asker: Opened { identity, image_id: open.image_id },
            rom: open.rom.clone(),
            shadow: vec![0; open.ram_len as usize],
            completions: Vec::new(),
            feeds_seen: 0,
            begun: false,
        };
        self.inst.insert(instance, inst);
        Ok(())
    }

    fn close(&mut self, instance: u32) {
        self.inst.remove(&instance);
        self.images.remove(&instance);
        self.waiting.remove(&instance);
    }

    fn reset(&mut self, instance: u32) {
        if let Some(i) = self.inst.get_mut(&instance) {
            i.dev = Device4::default();
            i.completions.clear();
        }
    }

    fn call(&mut self, instance: u32, c: &CallIn, mem: &mut dyn Mem) -> Reply {
        let Some(i) = self.inst.get_mut(&instance) else { return Reply { a0: ERR_UNKNOWN, ..Default::default() } };
        if c.function != 0 {
            return Reply { a0: ERR_UNKNOWN, a1: None, charge: 0 };
        }
        let block = c.args[0];
        let at = block.wrapping_sub(RAM_BASE) as usize;
        if c.buf.len() != BLOCK_LEN || at + BLOCK_LEN > i.shadow.len() {
            return Reply { a0: 0, a1: None, charge: 0 };
        }
        i.shadow[at..at + BLOCK_LEN].copy_from_slice(c.buf);
        let b = c.buf;
        let (length, addr, size) = (u32_at(b, LENGTH), u32_at(b, ADDR), u32_at(b, SIZE));
        let data = match b[0] {
            0x02 | 0x0E => Some((addr, size as usize)),
            0x05 | 0x07 | 0x0B | 0x0C => Some((addr, length as usize)),
            0x0A => Some((addr, size as usize)),
            _ => None,
        };
        let ranges: Vec<(u32, usize)> = data.into_iter().filter(|&(_, l)| l <= 1 << 20).collect();
        fetch(&mut i.shadow, mem, &ranges);
        if std::env::var("DBG_CONTENT").is_ok() {
            eprintln!("submit op {:02x} ranges {:?} data {:?}", b[0], ranges, ranges.first().map(|r| mem.read(r.0, r.1.min(16))));
        }
        let (handle, taken) = i.dev.submit(block, &i.rom, &mut i.shadow);
        if i.shadow[at..at + BLOCK_LEN] != *c.buf {
            mem.write(block, &i.shadow[at..at + BLOCK_LEN]);
        }
        Reply { a0: handle, a1: None, charge: copy_charge(taken) }
    }

    fn begin(&mut self, instance: u32, _: &Begin, mem: &mut dyn Mem) -> Inputs {
        let feeds_gen = self.content.feeds_gen;
        let ready = self.content.take_ready(instance);
        let Some(i) = self.inst.get_mut(&instance) else { return Inputs::default() };
        let mut out = Inputs::default();
        // SPEC §content.feeds: new entries of followed feeds since its last frame
        // (as the page's host tells each machine).
        if i.feeds_seen != feeds_gen {
            i.feeds_seen = feeds_gen;
            out.events.push(PosEvent { event: Event::feeds_updated(), position: position::AFTER_INPUT, flags: 0, index: 0 });
        }
        i.begun = true;
        let mut all = i.dev.take_orphans();
        all.append(&mut i.completions);
        all.extend(ready);
        if all.is_empty() {
            return out;
        }
        let ranges = i.pending_ranges();
        fetch(&mut i.shadow, mem, &ranges);
        let before = snapshot(&i.shadow, &ranges);
        let mut sys = System::default();
        let (_, _, delivered) = i.dev.complete(&all, &mut i.shadow, &mut sys);
        write_back(&i.shadow, &before, mem, &ranges);
        out.charge = copy_charge(delivered);
        for &e in sys.queue() {
            out.events.push(PosEvent { event: e, position: position::COMPLETION, flags: 0, index: 0 });
        }
        out
    }

    fn end(&mut self, instance: u32, _: u32, _: bool) {
        let unix_time = self.unix_time;
        let Some(i) = self.inst.get_mut(&instance) else { return };
        for request in i.dev.take_requests() {
            let handle = request.handle;
            if let Some(outcome) = self.content.submit(instance, &i.asker, request, unix_time) {
                i.completions.push(Completion { handle, outcome });
            }
        }
        // Once a system frame (the shell's, or the machine's alone, ends
        // first... last: instance 0 is the first to begin): as the page's
        // host, after the system's frame.
        if instance == 0 {
            self.content.tick();
        }
        for (tag, got) in self.content.take_images() {
            self.images.insert(tag, got);
        }
    }

    fn state(&self, instance: u32, _: u8) -> Vec<u8> {
        let mut out = Vec::new();
        if let Some(i) = self.inst.get(&instance) {
            i.dev.write_state(&mut out);
        }
        out
    }

    fn restore(&mut self, instance: u32, _: u8, bytes: &[u8]) -> Option<usize> {
        let i = self.inst.get_mut(&instance)?;
        let mut c = Device4::default();
        let mut r = terse_core::snapshot::Reader::new(bytes);
        c.restore(&mut r, i.shadow.len()).ok()?;
        let n = r.position();
        let mut again = Vec::new();
        c.write_state(&mut again);
        (again == bytes[..n]).then_some(())?;
        i.dev = c;
        Some(n)
    }

    fn service(&mut self, _: u32, name: &str, request: &[u8]) -> Result<Vec<u8>, String> {
        match name {
            service::FETCH_IMAGE => {
                let mut r = Reader::new(request);
                let (tag, id) = (r.u32()?, r.take(32)?.try_into().unwrap());
                Ok(self.answer(tag, Some(id)))
            }
            service::FETCH_PROGRAM => {
                let mut r = Reader::new(request);
                let tag = r.u32()?;
                let publisher: [u8; 32] = r.take(32)?.try_into().unwrap();
                let name = r.str()?.to_vec();
                let n = r.u8()?;
                let builtins = (0..n).map(|_| r.take(32).map(|b| b.try_into().unwrap())).collect::<Result<Vec<[u8; 32]>, _>>()?;
                let program = ProgramId { publisher, name };
                // Built-ins only: the bundle's, then the program feed's.
                let id = program.is_builtin().then(|| self.content.find_builtin(&program.name, &builtins)).flatten();
                Ok(self.answer(tag, id))
            }
            START => Ok(self.start(request)),
            _ => Err(format!("no service {name}")),
        }
    }
}
