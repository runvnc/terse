//! The core's side of the browser's bus: terse-core's `Devices` over
//! drivers reached through a [`Chan`] (in the page, a SharedArrayBuffer
//! and Atomics to a Web Worker; in the tests, a thread). It is terse-bus's
//! `BusDevices` (DEVICES.md 1 to 7) on the socket transport's semantics,
//! with nothing of a system underneath: the same messages, the same call
//! tables and checks, deferred calls batched (DEVICES.md 6), properties
//! carried (7.2), and the state sections in STATE.md's order (1.7).

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use terse_core::content::{ram_range, readable};
use terse_core::devices::{CallOutcome, Devices, FrameInputs, GuestMem, Memory};
use terse_core::machines::{ProgramId, StartFailure, failure};
use terse_core::snapshot::{RestoreError, bad};
use terse_core::{ERR_UNKNOWN, Event, FrameInput, Grants, Image, Machine};
use terse_proto::{self as proto, Addr, CallEntry, DeviceInfo, Hello, LayerDecl, Open, PosEvent, Reader, Writer, access, msg, property};

/// How the core reaches one driver: a packet out (one or more messages,
/// the last a request, or messages that need no reply), a packet back.
pub trait Chan {
    fn send(&mut self, packet: &[u8]) -> Result<(), String>;
    /// The driver's next packet: a reply, or a READ.
    fn recv(&mut self) -> Result<Vec<u8>, String>;
}

/// What the core counts of a driver (shown on the page's Connections).
#[derive(Clone, Copy, Debug, Default)]
pub struct Counts {
    /// Requests sent and answered (round trips).
    pub requests: u64,
    /// Deferred calls sent in batches.
    pub batched: u64,
    /// Calls answered by the driver.
    pub calls: u64,
    pub batches: u64,
}

/// One driver, as the core keeps it.
pub struct Proc {
    chan: Box<dyn Chan>,
    pub info: DeviceInfo,
    /// The slots it was asked for.
    pub slots: Vec<u8>,
    tables: HashMap<u8, Vec<Option<CallEntry>>>,
    /// Messages that need no reply, held for the next request (DEVICES.md 4.2).
    held: Vec<u8>,
    batch: Vec<u8>,
    batch_count: u32,
    out: Vec<u8>,
    pub counts: Counts,
}

/// The drivers of a run.
pub struct Bus {
    pub procs: Vec<Proc>,
    by_slot: [Option<usize>; 256],
    pub failed: Option<String>,
    /// Deferred calls are batched (DEVICES.md 6); else each is a CALL.
    pub batching: bool,
}

/// A driver to start: its channel and the slots it is asked for.
pub struct Wanted {
    pub chan: Box<dyn Chan>,
    pub slots: Vec<u8>,
}

/// Full text (SPEC §terminal.text): no calls, no layers, no state; a
/// terminal driver may leave it out (DEVICES.md 1.1).
const FULL_TEXT: u8 = 10;

/// Guest memory a READ may be served from: ROM and RAM.
type ReadMem<'a> = Option<(&'a [u8], &'a [u8])>;

impl Bus {
    /// HELLO to each driver (DEVICES.md 1.1): `flags` (the core presents,
    /// late pictures, replay); a driver that answers for other slots than
    /// it was asked for, or chooses shared memory, refuses the run.
    pub fn start(drivers: Vec<Wanted>, flags: u32) -> Result<Bus, String> {
        let mut bus = Bus { procs: Vec::new(), by_slot: [None; 256], failed: None, batching: true };
        for (i, want) in drivers.into_iter().enumerate() {
            let Wanted { mut chan, slots } = want;
            let hello = Hello { flags, slots: slots.clone(), session_dir: "/".into(), bus_path: String::new(), experimental: Vec::new() };
            let mut out = Vec::new();
            hello.encode(&mut out);
            chan.send(&out)?;
            let reply = chan.recv()?;
            let m = proto::split(&reply[4..]).map_err(|e| format!("driver {i}: {e}"))?;
            if m.kind() == msg::ERROR {
                return Err(format!("driver {i}: {}", String::from_utf8_lossy(&m.body[1..])));
            }
            let (transport, info) = DeviceInfo::decode(m.body).map_err(|e| format!("driver {i}: {e}"))?;
            if transport != proto::TRANSPORT_SOCKET {
                return Err(format!("{}: chose shared memory, which the browser's bus does not offer", info.name));
            }
            let mut given: Vec<u8> = info.slots.iter().map(|s| s.slot).collect();
            given.sort_unstable();
            let mut asked = slots.clone();
            asked.sort_unstable();
            let without_text: Vec<u8> = asked.iter().copied().filter(|&s| s != FULL_TEXT).collect();
            if given != asked && given != without_text {
                return Err(format!("{}: answered for slots {given:?}, asked for {asked:?}", info.name));
            }
            let mut tables = HashMap::new();
            for s in &info.slots {
                let mut table = vec![None; 256];
                for e in &s.table {
                    table[e.function as usize] = Some(*e);
                }
                tables.insert(s.slot, table);
                bus.by_slot[s.slot as usize] = Some(i);
            }
            bus.procs.push(Proc { chan, info, slots, tables, held: Vec::new(), batch: Vec::new(), batch_count: 0, out: Vec::new(), counts: Counts::default() });
        }
        Ok(bus)
    }

    /// The driver serving `slot`.
    pub fn proc_for(&self, slot: u8) -> Option<usize> {
        self.by_slot[slot as usize]
    }

    fn fail(&mut self, p: usize, e: String) -> String {
        let e = format!("{}: {e}", self.procs[p].info.name);
        self.failed.get_or_insert(e.clone());
        e
    }

    /// Whether a driver gives device `d` in its version.
    pub fn provides(&self, d: &terse_core::DeviceReq) -> bool {
        self.by_slot[d.slot as usize].is_some_and(|p| self.procs[p].info.slots.iter().any(|s| s.slot == d.slot && s.version >= d.version))
    }

    fn request(&mut self, p: usize, to: Addr, kind: u8, f: impl FnOnce(&mut Writer), mem: ReadMem) -> Result<Vec<u8>, String> {
        if let Some(e) = &self.failed {
            return Err(e.clone());
        }
        let r = self.procs[p].send_request(to, kind, f).and_then(|_| self.procs[p].wait_reply(to, kind, mem));
        r.map_err(|e| self.fail(p, e))
    }

    /// A message with no reply: held for the next request.
    fn post(&mut self, p: usize, to: Addr, kind: u8, f: impl FnOnce(&mut Writer)) {
        let d = &mut self.procs[p];
        d.out.clear();
        d.out.append(&mut d.held);
        d.take_batch();
        let mut w = Writer::new(&mut d.out, to, kind);
        f(&mut w);
        w.finish();
        std::mem::swap(&mut d.out, &mut d.held);
    }

    /// Sends what is held and batched for every driver, so that it acts on
    /// it now (the end of a system frame: the page lays out at END).
    pub fn flush(&mut self) -> Result<(), String> {
        for p in 0..self.procs.len() {
            let d = &mut self.procs[p];
            if d.batch_count == 0 && d.held.is_empty() {
                continue;
            }
            d.out.clear();
            d.out.append(&mut d.held);
            d.take_batch();
            let out = std::mem::take(&mut d.out);
            let r = d.chan.send(&out);
            d.out = out;
            r.map_err(|e| self.fail(p, e))?;
        }
        Ok(())
    }

    /// A host service (DEVICES.md 9) of whichever driver gives it.
    pub fn service(&mut self, instance: u32, name: &str, request: &[u8]) -> Result<Vec<u8>, String> {
        let p = self.procs.iter().position(|d| d.info.services.iter().any(|s| s == name)).ok_or(format!("no driver gives the service {name}"))?;
        let reply = self.request(p, Addr::of(instance), msg::SERVICE, |w| {
            w.u8(0).str(name.as_bytes()).blob(request);
        }, None)?;
        let mut r = Reader::new(&reply);
        r.skip(1)?;
        let ok = r.u8()?;
        let message = r.string()?;
        let data = r.blob()?.to_vec();
        if ok == 1 { Ok(data) } else { Err(message) }
    }

    /// SHUTDOWN to every driver.
    pub fn shutdown(&mut self) {
        for d in &mut self.procs {
            d.out.clear();
            d.out.append(&mut d.held);
            d.take_batch();
            let mut w = Writer::new(&mut d.out, Addr::PROCESS, msg::SHUTDOWN);
            w.finish();
            let out = std::mem::take(&mut d.out);
            let _ = d.chan.send(&out);
        }
    }

    /// Opens a machine instance on the drivers (OPEN), as terse-bus does:
    /// every device the image requires must have a driver, and so must the
    /// optional ones `grants` grants (`None`: every one a driver gives).
    /// `screen`: the machine's screen when its image hints one (the shell, or
    /// a machine alone; DEVICES.md 1.2).
    pub fn open_instance(
        this: &Rc<RefCell<Bus>>,
        instance: u32,
        image: &Image,
        grants: Option<&Grants>,
        identity: Option<&ProgramId>,
        screen: Option<(u16, u16)>,
    ) -> Result<Machine<BusDevices>, StartFailure> {
        let mut bus = this.borrow_mut();
        let grants = match grants {
            Some(g) => {
                image.check_grants_on(g, true).map_err(|d| terse_core::machines::needs_device(image, d))?;
                g.clone()
            }
            None => image.grants_on(|d| bus.provides(d), |_, _| false),
        };
        let has = image.device_set(&grants);
        let mut slot_proc = [None; 256];
        let mut procs: Vec<usize> = Vec::new();
        for d in &image.devices {
            if d.slot == 1 || d.slot == terse_core::machines::SLOT || !has.has(d.slot) {
                continue;
            }
            let Some(p) = bus.by_slot[d.slot as usize] else {
                return Err(StartFailure { reason: failure::NEEDS_DEVICE, image: Some(image.id), message: format!("no driver for device {}", d.slot) });
            };
            let version = bus.procs[p].info.slots.iter().find(|s| s.slot == d.slot).map(|s| s.version);
            if !version.is_some_and(|v| v >= d.version) {
                return Err(StartFailure {
                    reason: failure::NEEDS_DEVICE,
                    image: Some(image.id),
                    message: format!("the driver for device {} has version {version:?}, not {}", d.slot, d.version),
                });
            }
            slot_proc[d.slot as usize] = Some(p);
            if !procs.contains(&p) {
                procs.push(p);
            }
        }
        // Device 9's style lives with device 3 (SPEC §vector3d.calls).
        if has.has(terse_core::vector3::SLOT) && slot_proc[3].is_none() {
            let p = slot_proc[terse_core::vector3::SLOT as usize];
            if bus.by_slot[3] != p {
                return Err(StartFailure { reason: failure::NEEDS_DEVICE, image: Some(image.id), message: "devices 3 and 9 need one driver".into() });
            }
            slot_proc[3] = p;
        }
        procs.sort_unstable();
        let ram_len = image.ram_pages as usize * 8192;
        let mut own_tables = HashMap::new();
        for &p in &procs {
            let open = Open {
                image_id: image.id,
                rom_len: image.rom.len() as u32,
                ram_len: ram_len as u32,
                memory_path: String::new(),
                listed: image.devices.iter().filter(|d| has.has(d.slot) && bus.procs[p].slots.contains(&d.slot)).map(|d| (d.slot, d.version)).collect(),
                identity: identity.map(|i| (i.publisher, i.name.clone())),
                rom: image.rom.clone(),
                screen,
            };
            let mut m = Vec::new();
            open.encode(instance, &mut m);
            let fail = |e: String| StartFailure { reason: failure::INVALID, image: Some(image.id), message: e };
            let reply = bus
                .request(p, Addr::of(instance), msg::OPEN, |w| {
                    w.bytes(&proto::split(&m[4..]).unwrap().body[1..]);
                }, None)
                .map_err(fail)?;
            let mut r = Reader::new(&reply);
            r.skip(1).map_err(|e| fail(e.into()))?;
            if r.u8().map_err(|e| fail(e.into()))? != 1 {
                r.skip(2).map_err(|e| fail(e.into()))?;
                let why = r.string().unwrap_or_default();
                return Err(StartFailure { reason: failure::NEEDS_DEVICE, image: Some(image.id), message: format!("{}: {why}", bus.procs[p].info.name) });
            }
            r.skip(2).map_err(|e| fail(e.into()))?;
            r.string().map_err(|e| fail(e.into()))?;
            // Tables of its own for this machine, if any (DEVICES.md 1.2).
            if let Ok(n) = r.u8() {
                for _ in 0..n {
                    let (slot, m) = (r.u8().map_err(|e| fail(e.into()))?, r.u8().map_err(|e| fail(e.into()))?);
                    if !bus.procs[p].slots.contains(&slot) {
                        return Err(fail(format!("a table for slot {slot}, not one of its own")));
                    }
                    let mut table = vec![None; 256];
                    for _ in 0..m {
                        let e = CallEntry::decode(r.take(proto::ENTRY_BYTES).map_err(|e| fail(e.into()))?).map_err(fail)?;
                        table[e.function as usize] = Some(e);
                    }
                    own_tables.insert(slot, table);
                }
            }
        }
        let mut layers = procs
            .iter()
            .flat_map(|&p| {
                let d = &bus.procs[p];
                d.info.slots.iter().filter(move |s| slot_proc[s.slot as usize] == Some(p)).flat_map(move |s| s.layers.iter().enumerate().map(move |(i, l)| (l.z, s.slot, i, *l)))
            })
            .collect::<Vec<_>>();
        layers.sort_by_key(|&(z, s, i, _)| (z, s, i));
        drop(bus);
        let devices = BusDevices {
            bus: this.clone(),
            instance,
            procs,
            slot_proc,
            versions: std::array::from_fn(|s| has.version(s as u8)),
            tables: own_tables,
            layers: layers.into_iter().map(|(_, s, _, l)| (s, l)).collect(),
            list: RefCell::new(None),
            dirty: Cell::new(u64::MAX),
            got: RefCell::new(HashMap::new()),
            sent: HashMap::new(),
            audio_frame: None,
            presented: 0,
        };
        let memory = Memory::Owned { rom: image.rom.clone(), ram: vec![0; ram_len] };
        let mut m = Machine::with_devices(image, grants, memory, devices);
        if let Some(s) = screen {
            m.set_screen_size(s);
        }
        m.set_identity(identity.cloned());
        Ok(m)
    }
}

impl Proc {
    /// Puts the batch (if any) after `out`'s contents.
    fn take_batch(&mut self) {
        if self.batch_count == 0 {
            return;
        }
        let mut w = Writer::new(&mut self.out, Addr::PROCESS, msg::BATCH);
        w.u8(0).u16(0).u32(self.batch_count);
        let mut at = 0;
        while at < self.batch.len() {
            let n = proto::u32_at(&self.batch, at) as usize;
            w.blob(&self.batch[at + 4..at + 4 + n]);
            at += 4 + n;
        }
        w.finish();
        self.counts.batches += 1;
        self.batch.clear();
        self.batch_count = 0;
    }

    /// Sends a request with what is held and batched in front of it.
    fn send_request(&mut self, to: Addr, kind: u8, f: impl FnOnce(&mut Writer)) -> Result<(), String> {
        self.out.clear();
        self.out.append(&mut self.held);
        self.take_batch();
        let mut w = Writer::new(&mut self.out, to, kind);
        f(&mut w);
        w.finish();
        self.counts.requests += 1;
        let out = std::mem::take(&mut self.out);
        let r = self.chan.send(&out);
        self.out = out;
        r
    }

    /// Waits for the reply of type `kind | REPLY` for `to`, serving READs.
    fn wait_reply(&mut self, to: Addr, kind: u8, mem: ReadMem) -> Result<Vec<u8>, String> {
        loop {
            let reply = self.chan.recv()?;
            let m = proto::split(reply.get(4..).ok_or("a short reply")?)?;
            match m.body.first() {
                Some(&t) if t == kind | msg::REPLY => {
                    if m.to.instance != to.instance {
                        return Err(format!("a reply for instance {} where {} was asked", m.to.instance, to.instance));
                    }
                    return Ok(m.body.to_vec());
                }
                Some(&msg::READ) => {
                    let mut r = Reader::new(&m.body[1..]);
                    r.skip(3)?;
                    let (addr, len) = (r.u32()?, r.u32()? as usize);
                    let mut out = Vec::new();
                    let mut w = Writer::new(&mut out, to, msg::DATA);
                    match mem.and_then(|(rom, ram)| readable(rom, ram, addr, len)) {
                        Some(b) => w.u8(1).u16(0).bytes(b),
                        None => w.u8(0).u16(0),
                    };
                    w.finish();
                    self.chan.send(&out)?;
                }
                Some(&msg::ERROR) => return Err(String::from_utf8_lossy(&m.body[1..]).into_owned()),
                other => return Err(format!("unexpected message {other:02x?} for {kind:02x}")),
            }
        }
    }
}

/// Copies writes (address, length, bytes) into RAM, each within `[lo, hi)`.
fn apply_writes(r: &mut Reader, ram: &mut [u8], within: Option<(u32, u32)>) -> Result<(), String> {
    let w = r.u32()?;
    for _ in 0..w {
        let addr = r.u32()?;
        let bytes = r.blob()?;
        let ok = match within {
            Some((lo, hi)) => addr >= lo && (addr as u64 + bytes.len() as u64) <= hi as u64,
            None => true,
        };
        let at = ram_range(ram.len(), addr, bytes.len()).filter(|_| ok).ok_or("a write outside its buffer")?;
        ram[at..at + bytes.len()].copy_from_slice(bytes);
    }
    Ok(())
}

/// One machine's devices on the bus.
pub struct BusDevices {
    pub bus: Rc<RefCell<Bus>>,
    pub instance: u32,
    procs: Vec<usize>,
    slot_proc: [Option<usize>; 256],
    versions: [u8; 256],
    /// Call tables its drivers gave for it alone (OPEN's reply).
    tables: HashMap<u8, Vec<Option<CallEntry>>>,
    /// Its layers bottom to top: (slot, layer).
    pub layers: Vec<(u8, LayerDecl)>,
    /// Device 9's list as last read (`vector3.list`).
    list: RefCell<Option<Vec<u8>>>,
    /// Drivers (bit per index) that may have changed what they publish.
    dirty: Cell<u64>,
    got: RefCell<HashMap<(usize, String), Vec<u8>>>,
    sent: HashMap<(usize, String), Vec<u8>>,
    audio_frame: Option<u32>,
    /// PRESENTs sent (the picture number, DEVICES.md 7).
    presented: u16,
}

impl BusDevices {
    fn touch(&self, p: usize) {
        self.dirty.set(self.dirty.get() | 1 << p);
        if self.slot_proc[terse_core::vector3::SLOT as usize] == Some(p) {
            *self.list.borrow_mut() = None;
        }
    }

    /// Whether this machine has a driver for `slot`.
    pub fn has(&self, slot: u8) -> bool {
        self.slot_proc[slot as usize].is_some()
    }

    /// A property published by a driver of this instance, read again if the
    /// driver may have changed it (DEVICES.md 7.2).
    pub fn property(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        let mut bus = self.bus.borrow_mut();
        let Some(&p) = self.procs.iter().find(|&&p| bus.procs[p].info.publishes.iter().any(|n| n == name)) else { return Ok(None) };
        let key = (p, name.to_string());
        if self.dirty.get() & 1 << p == 0
            && let Some(v) = self.got.borrow().get(&key)
        {
            return Ok(Some(v.clone()));
        }
        let names = bus.procs[p].info.publishes.clone();
        let reply = bus.request(p, Addr::of(self.instance), msg::GET, |w| {
            w.u8(0).u8(names.len() as u8);
            for n in &names {
                w.str(n.as_bytes());
            }
        }, None)?;
        let mut r = Reader::new(&reply);
        r.skip(1)?;
        let n = r.u8()?;
        let mut got = self.got.borrow_mut();
        for _ in 0..n {
            let k = r.string()?;
            got.insert((p, k), r.blob()?.to_vec());
        }
        self.dirty.set(self.dirty.get() & !(1 << p));
        Ok(got.get(&key).cloned())
    }

    /// Gives every driver of this instance that subscribes to `name` its
    /// new value (SET), if it changed.
    pub fn set_property(&mut self, name: &str, value: &[u8]) {
        let mut bus = self.bus.borrow_mut();
        for &p in &self.procs {
            if !bus.procs[p].info.subscribes.iter().any(|n| n == name) {
                continue;
            }
            let key = (p, name.to_string());
            if self.sent.get(&key).is_some_and(|v| v == value) {
                continue;
            }
            bus.post(p, Addr::of(self.instance), msg::SET, |w| {
                w.u8(0).str(name.as_bytes()).blob(value);
            });
            self.sent.insert(key, value.to_vec());
            self.dirty.set(self.dirty.get() | 1 << p);
        }
    }

    /// The properties drivers of this instance publish and others
    /// subscribe to, carried over (before PRESENT).
    pub fn carry_properties(&mut self) -> Result<(), String> {
        let wanted: Vec<String> = {
            let bus = self.bus.borrow();
            let mut v: Vec<String> = Vec::new();
            for &p in &self.procs {
                for n in &bus.procs[p].info.subscribes {
                    let published = self.procs.iter().any(|&q| q != p && bus.procs[q].info.publishes.contains(n));
                    if published && !v.contains(n) {
                        v.push(n.clone());
                    }
                }
            }
            v
        };
        for name in wanted {
            if let Some(value) = self.property(&name)? {
                self.set_property(&name, &value);
            }
        }
        Ok(())
    }

    /// Device 3's state as the vector driver publishes it (`vector.list`).
    pub fn vector(&self) -> Option<terse_core::Vector> {
        let bytes = self.property(property::LIST2).ok().flatten()?;
        let [style, persistence, outlines] = *bytes.first_chunk::<3>()?;
        let n = u32::from_le_bytes(*bytes.get(3..)?.first_chunk::<4>()?) as usize;
        let list = bytes.get(7..7 + n)?;
        let mut v = terse_core::Vector::default();
        v.set_style(style as u32);
        v.set_persistence(persistence as u32);
        v.set_fill(outlines as u32);
        if !list.is_empty() {
            v.submit(list);
        }
        Some(v)
    }

    /// PRESENT to each driver of this instance with layers (DEVICES.md 7),
    /// late (each replies at once and draws afterwards, into the page's
    /// canvases, never into anything the core reads). Returns the number
    /// of the picture asked.
    pub fn present(&mut self, picture: (u32, u32), screen: (f32, f32, f32, f32), cell: u32, late: bool) -> Result<u16, String> {
        self.carry_properties()?;
        let mut bus = self.bus.borrow_mut();
        if let Some(e) = &bus.failed {
            return Err(e.clone());
        }
        self.presented = self.presented.wrapping_add(1);
        let number = self.presented;
        let to = Addr::of(self.instance);
        let mut sent = Vec::new();
        for &p in &self.procs {
            if !self.layers.iter().any(|(s, _)| self.slot_proc[*s as usize] == Some(p)) {
                continue;
            }
            let flags = if late { proto::present_flags::LATE } else { 0 };
            bus.procs[p]
                .send_request(to, msg::PRESENT, |w| {
                    w.u8(flags).u16(number).u16(picture.0 as u16).u16(picture.1 as u16);
                    w.f32(screen.0).f32(screen.1).f32(screen.2).f32(screen.3).u16(cell as u16).u16(0);
                })
                .map_err(|e| bus.fail(p, e))?;
            sent.push(p);
        }
        for p in sent {
            bus.procs[p].wait_reply(to, msg::PRESENT, None).map_err(|e| bus.fail(p, e))?;
        }
        Ok(number)
    }

    /// The slot's state section (STATE).
    pub fn state(&mut self, slot: u8) -> Result<Vec<u8>, String> {
        let p = self.slot_proc[slot as usize].ok_or(format!("no driver for slot {slot}"))?;
        let mut bus = self.bus.borrow_mut();
        let reply = bus.request(p, Addr::new(self.instance, slot), msg::STATE, |_| {}, None)?;
        let mut r = Reader::new(&reply);
        r.skip(4)?;
        Ok(r.blob()?.to_vec())
    }

    /// Restores the slot's section from the start of `bytes` (RESTORE).
    pub fn restore(&mut self, slot: u8, bytes: &[u8]) -> Result<Option<usize>, String> {
        let p = self.slot_proc[slot as usize].ok_or("no such driver")?;
        self.touch(p);
        let reply = self.bus.borrow_mut().request(p, Addr::new(self.instance, slot), msg::RESTORE, |w| {
            w.u8(0).u16(0).blob(bytes);
        }, None)?;
        let mut r = Reader::new(&reply);
        r.skip(1)?;
        let ok = r.u8()? == 1;
        r.skip(2)?;
        let n = r.u32()? as usize;
        Ok(ok.then_some(n))
    }
}

impl Drop for BusDevices {
    fn drop(&mut self) {
        let Ok(mut bus) = self.bus.try_borrow_mut() else { return };
        for &p in &self.procs {
            bus.post(p, Addr::of(self.instance), msg::CLOSE, |_| {});
        }
    }
}

impl Devices for BusDevices {
    fn begin_frame(&mut self, frame: u32, input: &FrameInput, mem: GuestMem) -> Result<FrameInputs, String> {
        let (time, host) = (input.unix_time, input.events);
        if !input.completions.is_empty() {
            return Err("the bus's content driver gives the completions".into());
        }
        let to = Addr::of(self.instance);
        let mut inputs = FrameInputs::default();
        let mut bus = self.bus.borrow_mut();
        if let Some(e) = &bus.failed {
            return Err(e.clone());
        }
        // BEGIN to all, then collect: the drivers work at once.
        let mut sent = Vec::new();
        for &p in &self.procs {
            self.dirty.set(self.dirty.get() | 1 << p);
            let r = bus.procs[p].send_request(to, msg::BEGIN, |w| {
                w.u8(0).u16(0).u32(frame).u32(time).u32(host.len() as u32);
                for e in host {
                    w.bytes(&[e.kind, e.a, e.b, e.c]);
                }
                w.blob(&[]);
            });
            r.map_err(|e| bus.fail(p, e))?;
            sent.push(p);
        }
        *self.list.borrow_mut() = None;
        for p in sent {
            let reply = bus.procs[p].wait_reply(to, msg::BEGIN, Some((mem.rom, &*mem.ram))).map_err(|e| bus.fail(p, e))?;
            let mut r = Reader::new(&reply);
            r.skip(4)?;
            inputs.charge += r.u32()?;
            let e = r.u32()?;
            for _ in 0..e {
                let b = r.take(4)?;
                let event = Event { kind: b[0], a: b[1], b: b[2], c: b[3] };
                inputs.events.push(PosEvent { event, position: r.u8()?, flags: r.u8()?, index: r.u16()? });
            }
            apply_writes(&mut r, mem.ram, None).map_err(|e| bus.fail(p, e))?;
        }
        Ok(inputs)
    }

    fn call(&mut self, slot: u8, function: u8, args: [u32; 6], budget: i64, mem: GuestMem) -> Result<terse_core::devices::CallOutcome, String> {
        let unknown = Ok(CallOutcome { a0: ERR_UNKNOWN, a1: None, charge: 0 });
        let Some(p) = self.slot_proc[slot as usize] else { return unknown };
        self.touch(p);
        let to = Addr::new(self.instance, slot);
        let mut bus = self.bus.borrow_mut();
        let batching = bus.batching;
        let d = &mut bus.procs[p];
        let Some(e) = self.tables.get(&slot).or(d.tables.get(&slot)).and_then(|t| t[function as usize]) else { return unknown };
        if e.since > self.versions[slot as usize] {
            return unknown;
        }
        let base = e.base_extra();
        // DEVICES.md 5: the core's checks.
        let mut buf: (u32, u32) = (0, 0);
        if e.has_buffer() {
            let Some(len) = e.buffer_len(&args) else {
                return Ok(CallOutcome { a0: e.len_bad, a1: None, charge: base });
            };
            let addr = args[e.buf_addr_arg as usize];
            let rom_ok = e.access & access::ROM != 0 && e.access & access::WRITE == 0;
            let placed = len == 0 || ram_range(mem.ram.len(), addr, len as usize).is_some() || (rom_ok && readable(mem.rom, &[], addr, len as usize).is_some());
            if !placed {
                return Ok(CallOutcome { a0: e.place_bad, a1: None, charge: base });
            }
            buf = (addr, len);
        }
        if e.check_arg != proto::NO_ARG && args[e.check_arg as usize] > e.check_max {
            return Ok(CallOutcome { a0: e.place_bad, a1: None, charge: base });
        }
        let bytes: &[u8] = if e.has_buffer() && e.access & access::READ != 0 && buf.1 > 0 { readable(mem.rom, mem.ram, buf.0, buf.1 as usize).unwrap_or(&[]) } else { &[] };
        if batching && e.batchable() {
            let (a0, a1, charge) = e.batch_outcome(&args, buf.1);
            proto::encode_call(&mut d.batch, to, function, &args, budget, bytes);
            d.batch_count += 1;
            d.counts.batched += 1;
            return Ok(CallOutcome { a0, a1, charge: base + charge });
        }
        d.counts.calls += 1;
        let mut call = Vec::new();
        proto::encode_call(&mut call, to, function, &args, budget, bytes);
        let reply = bus.request(p, to, msg::CALL, |w| {
            w.bytes(&proto::split(&call[4..]).unwrap().body[1..]);
        }, Some((mem.rom, &*mem.ram)))?;
        let mut r = Reader::new(&reply);
        r.skip(1)?;
        let flags = r.u8()?;
        r.skip(2)?;
        let (a0, a1, charge) = (r.u32()?, r.u32()?, r.u32()?);
        let within = (e.has_buffer() && e.access & access::WRITE != 0).then_some((buf.0, buf.0.wrapping_add(buf.1)));
        apply_writes(&mut r, mem.ram, Some(within.unwrap_or((0, 0)))).map_err(|e| bus.fail(p, e))?;
        Ok(CallOutcome { a0, a1: (flags & 1 != 0).then_some(a1), charge: base + charge })
    }

    fn end_frame(&mut self, frame: u32, stopped: bool, _mem: GuestMem) -> Result<(), String> {
        let mut bus = self.bus.borrow_mut();
        for &p in &self.procs {
            self.dirty.set(self.dirty.get() | 1 << p);
            bus.post(p, Addr::of(self.instance), msg::END, |w| {
                w.u8(stopped as u8).u16(0).u32(frame);
            });
        }
        Ok(())
    }

    fn write_state(&mut self, slot: u8, out: &mut Vec<u8>) -> Result<(), String> {
        out.extend_from_slice(&self.state(slot)?);
        Ok(())
    }

    fn restore_state(&mut self, slot: u8, bytes: &[u8], _ram_len: usize) -> Result<usize, RestoreError> {
        match self.restore(slot, bytes) {
            Ok(Some(n)) if n <= bytes.len() => Ok(n),
            Ok(_) => Err(bad("a device refused its section")),
            Err(_) => Err(bad("a device driver failed")),
        }
    }

    fn take_audio(&mut self) -> Option<Vec<i16>> {
        self.slot_proc[terse_core::sound::SLOT as usize]?;
        let bytes = self.property(property::SOUND_FRAME).ok().flatten()?;
        let frame = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
        if self.audio_frame.replace(frame) == Some(frame) {
            return None;
        }
        Some(bytes[4..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect())
    }

    fn list3(&self) -> Cow<'_, [u8]> {
        if self.slot_proc[terse_core::vector3::SLOT as usize].is_none() {
            return Cow::Borrowed(&[]);
        }
        if let Some(l) = self.list.borrow().as_ref() {
            return Cow::Owned(l.clone());
        }
        let list = self.property(property::LIST3).ok().flatten().unwrap_or_default();
        *self.list.borrow_mut() = Some(list.clone());
        Cow::Owned(list)
    }

    fn new_machine(&self, serial: u32, image: &Image, grants: Option<&Grants>, identity: Option<&ProgramId>) -> Result<Machine<Self>, StartFailure> {
        Bus::open_instance(&self.bus, serial, image, grants, identity, None)
    }
}
