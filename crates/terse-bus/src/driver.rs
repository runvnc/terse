//! The driver's side of the bus: connects, answers HELLO, keeps each
//! machine instance's memory, and turns the core's messages into calls on
//! a [`Device`]. A Rust driver implements `Device` and calls [`serve`];
//! drivers in other languages speak DEVICES.md themselves.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use terse_core::Event;
use terse_core::content::ram_range;

use crate::proto::{self, Addr, CallEntry, DeviceInfo, Hello, Open, PosEvent, Reader, Writer, access, hello_flags, msg};
use crate::transport::{Mapping, ShmEnd, SocketEnd, Spin, UnixStream};

/// Guest memory as a driver reaches it: through the core (socket) or the
/// instance's memory file (shared memory).
pub trait Mem {
    /// The bytes `[addr, addr + len)` if they lie wholly in ROM or RAM.
    fn read(&mut self, addr: u32, len: usize) -> Option<Vec<u8>>;
    /// Writes RAM (within what the protocol allows the driver to write
    /// now).
    fn write(&mut self, addr: u32, bytes: &[u8]);
    fn ram_len(&self) -> usize;
}

/// A call as the driver gets it.
pub struct CallIn<'a> {
    pub slot: u8,
    pub function: u8,
    pub args: [u32; 6],
    pub budget: i64,
    /// The bytes of the read buffer, all of it.
    pub buf: &'a [u8],
    /// Part of a batch: no reply is sent.
    pub batched: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reply {
    pub a0: u32,
    pub a1: Option<u32>,
    pub charge: u32,
}

#[derive(Default)]
pub struct Inputs {
    pub charge: u32,
    pub events: Vec<PosEvent>,
    pub record: Vec<u8>,
}

/// BEGIN as the driver gets it.
pub struct Begin<'a> {
    pub frame: u32,
    pub time: u32,
    pub host: &'a [Event],
    pub replay: Option<&'a [u8]>,
}

/// PRESENT as the driver gets it (DEVICES.md 7).
#[derive(Clone, Copy, Debug)]
pub struct Present {
    pub picture: (u32, u32),
    pub screen: (f32, f32, f32, f32),
    /// The glyph cell width to draw the terminal with (0: the driver's
    /// native cell, scaled).
    pub cell: u32,
    /// The core takes an earlier picture (DEVICES.md 7, "Pictures drawn in
    /// the background"): a driver that draws in the background replies at
    /// once with the newest picture it has finished.
    pub late: bool,
    /// The picture's number (the core's count of PRESENTs for the
    /// instance).
    pub number: u16,
}

/// One layer's answer to PRESENT.
#[derive(Clone, Debug, Default)]
pub struct LayerOut {
    pub slot: u8,
    pub id: u8,
    pub new_file: Option<PathBuf>,
    /// The picture is in the layer's other file (no new file).
    pub swap: bool,
    pub damage: Vec<[i32; 4]>,
}

#[derive(Default)]
pub struct PresentOut {
    pub layers: Vec<LayerOut>,
    /// The number of the PRESENT whose picture the layers hold (`None`:
    /// the one asked).
    pub picture: Option<u16>,
}

/// What the HELLO said that a device may want.
pub struct Session {
    pub hello: Hello,
}

impl Session {
    pub fn presents(&self) -> bool {
        self.hello.flags & hello_flags::PRESENTS != 0
    }

    pub fn replay(&self) -> bool {
        self.hello.flags & hello_flags::REPLAY != 0
    }

    /// The core takes late pictures and swaps (DEVICES.md 7, draft): a
    /// driver may draw in the background, into two files a layer.
    pub fn late(&self) -> bool {
        self.hello.flags & hello_flags::LATE != 0
    }

    pub fn dir(&self) -> &Path {
        Path::new(&self.hello.session_dir)
    }

    pub fn asks(&self, slot: u8) -> bool {
        self.hello.slots.contains(&slot)
    }
}

/// A device driver: one process, one or more slots (DEVICES.md 1.1), any
/// number of machine instances (1.2).
pub trait Device {
    /// The HELLO reply's description: name, slots (versions, layers, call
    /// tables), properties and services.
    fn info(&mut self, session: &Session) -> DeviceInfo;
    /// A machine instance begins (OPEN). An error refuses it.
    fn open(&mut self, instance: u32, open: &Open, session: &Session) -> Result<(), String>;
    /// The instance is gone (CLOSE).
    fn close(&mut self, instance: u32);
    fn reset(&mut self, instance: u32);
    fn call(&mut self, instance: u32, call: &CallIn, mem: &mut dyn Mem) -> Reply;
    fn begin(&mut self, instance: u32, begin: &Begin, mem: &mut dyn Mem) -> Inputs;
    fn end(&mut self, instance: u32, frame: u32, stopped: bool);
    fn state(&self, instance: u32, slot: u8) -> Vec<u8>;
    /// Restores `slot`'s section from the start of `bytes`; the section's
    /// length, or `None` if it is not a valid section (nothing changed).
    fn restore(&mut self, instance: u32, slot: u8, bytes: &[u8]) -> Option<usize>;
    fn present(&mut self, _instance: u32, _present: &Present, _session: &Session) -> PresentOut {
        PresentOut::default()
    }
    /// A property it publishes (None: not one of them).
    fn get(&mut self, _instance: u32, _name: &str) -> Option<Vec<u8>> {
        None
    }
    /// A property it subscribes to changed.
    fn set(&mut self, _instance: u32, _name: &str, _value: &[u8]) {}
    /// A host service (DEVICES.md 9).
    fn service(&mut self, _instance: u32, name: &str, _request: &[u8]) -> Result<Vec<u8>, String> {
        Err(format!("no service {name}"))
    }
}

/// Guest memory through the socket: ROM from OPEN, RAM by READ; writes go
/// back in the reply.
struct SocketMem<'a> {
    end: &'a mut SocketEnd,
    to: Addr,
    rom: &'a [u8],
    ram_len: usize,
    writes: &'a mut Vec<(u32, Vec<u8>)>,
    buf: Vec<u8>,
}

impl Mem for SocketMem<'_> {
    fn read(&mut self, addr: u32, len: usize) -> Option<Vec<u8>> {
        if len == 0 {
            return Some(Vec::new());
        }
        let off = addr.wrapping_sub(terse_core::ROM_BASE) as usize;
        if off <= self.rom.len() && self.rom.len() - off >= len {
            return Some(self.rom[off..off + len].to_vec());
        }
        ram_range(self.ram_len, addr, len)?;
        let mut out = Vec::new();
        let mut w = Writer::new(&mut out, self.to, msg::READ);
        w.u8(0).u16(0).u32(addr).u32(len as u32);
        w.finish();
        self.end.send(&out).ok()?;
        self.end.recv(&mut self.buf).ok()??;
        let m = proto::split(&self.buf).ok()?;
        let mut r = Reader::new(m.body);
        (r.u8().ok()? == msg::DATA).then_some(())?;
        let ok = r.u8().ok()?;
        r.skip(2).ok()?;
        (ok == 1).then(|| r.rest().to_vec())
    }

    fn write(&mut self, addr: u32, bytes: &[u8]) {
        self.writes.push((addr, bytes.to_vec()));
    }

    fn ram_len(&self) -> usize {
        self.ram_len
    }
}

/// Guest memory in the instance's memory file.
struct ShmMem<'a> {
    map: &'a mut Mapping,
    rom_len: usize,
    ram_len: usize,
}

impl Mem for ShmMem<'_> {
    fn read(&mut self, addr: u32, len: usize) -> Option<Vec<u8>> {
        let b = self.map.bytes();
        let (rom, ram) = (&b[..self.rom_len], &b[proto::MEMORY_RAM_OFFSET..][..self.ram_len]);
        terse_core::content::readable(rom, ram, addr, len).map(<[u8]>::to_vec)
    }

    fn write(&mut self, addr: u32, bytes: &[u8]) {
        if let Some(at) = ram_range(self.ram_len, addr, bytes.len()) {
            self.map.bytes_mut()[proto::MEMORY_RAM_OFFSET + at..][..bytes.len()].copy_from_slice(bytes);
        }
    }

    fn ram_len(&self) -> usize {
        self.ram_len
    }
}

enum DriverLink {
    Socket(SocketEnd),
    Shm(ShmEnd),
}

/// What the driver library keeps of an instance.
struct Instance {
    rom: Vec<u8>,
    ram_len: usize,
    memory: Option<Mapping>,
}

/// The spin of a driver waiting for the core's next request: up to 2 ms
/// (`TERSE_BUS_SPIN_US`), adaptive unless `TERSE_BUS_SPIN=fixed`.
fn driver_spin() -> Spin {
    let max = std::env::var("TERSE_BUS_SPIN_US").ok().and_then(|s| s.parse().ok()).map_or(Duration::from_millis(2), Duration::from_micros);
    Spin { max, adaptive: !std::env::var("TERSE_BUS_SPIN").is_ok_and(|s| s == "fixed") }
}

/// Connects to the core (TERSE_BUS_SOCKET), answers HELLO with `device`'s
/// description, and serves until SHUTDOWN or the core goes. The transport:
/// shared memory if offered, unless TERSE_BUS_TRANSPORT=socket.
pub fn serve(device: &mut dyn Device) -> Result<(), String> {
    let path = std::env::var("TERSE_BUS_SOCKET").map_err(|_| "TERSE_BUS_SOCKET is not set: a driver is started by a core (terse-bus)".to_string())?;
    if let Some(cpu) = std::env::var("TERSE_BUS_CPU").ok().and_then(|c| c.parse().ok()) {
        crate::transport::pin_to(cpu);
    }
    let want_socket = std::env::var("TERSE_BUS_TRANSPORT").is_ok_and(|t| t == "socket");
    let stream = UnixStream::connect(&path).map_err(|e| format!("{path}: {e}"))?;
    let mut sock = SocketEnd::new(stream)?;
    let mut buf = Vec::new();
    sock.recv(&mut buf)?.ok_or("the core closed the socket")?;
    let hello = Hello::decode(proto::split(&buf)?.body)?;
    let session = Session { hello };
    let mut info = device.info(&session);
    // Its identity (DEVICES.md 1.1, PERFORMANCE.md R13): every Rust driver
    // carries the workspace's version and its executable's build.
    if info.version.is_empty() {
        info.version = terse_perflog::identity::VERSION.to_string();
    }
    if info.build.is_empty() {
        info.build = terse_perflog::identity::build_id().to_string();
    }
    let shm = session.hello.flags & hello_flags::SHM != 0 && !want_socket;
    // Shared memory: the bus file is mapped, and the core's sequence
    // number taken, before the reply, after which the core may send its
    // first request (DEVICES.md 4.2).
    let mapped = if shm {
        let map = Mapping::open(Path::new(&session.hello.bus_path), true)?;
        let socket = sock.stream.try_clone().map_err(|e| e.to_string())?;
        Some(ShmEnd::new(map, false, driver_spin(), socket)?)
    } else {
        None
    };
    let mut out = Vec::new();
    info.encode(if shm { proto::TRANSPORT_SHM } else { proto::TRANSPORT_SOCKET }, &mut out);
    sock.send(&out)?;
    let mut tables: HashMap<u8, Vec<Option<CallEntry>>> = HashMap::new();
    for s in &info.slots {
        let mut table = vec![None; 256];
        for e in &s.table {
            table[e.function as usize] = Some(*e);
        }
        tables.insert(s.slot, table);
    }
    let mut link = match mapped {
        Some(end) => DriverLink::Shm(end),
        None => DriverLink::Socket(sock),
    };
    let mut server = Server { tables, session, instances: HashMap::new(), writes: Vec::new(), out: Vec::new() };
    let mut packet = Vec::new();
    loop {
        match &mut link {
            DriverLink::Socket(end) => {
                if end.recv(&mut packet)?.is_none() {
                    return Ok(());
                }
                let m = std::mem::take(&mut packet);
                let done = server.handle(device, proto::split(&m)?, &mut link)?;
                packet = m;
                if done {
                    return Ok(());
                }
            }
            DriverLink::Shm(end) => {
                let Ok(p) = end.recv() else { return Ok(()) };
                packet.clear();
                packet.extend_from_slice(p);
                let all: Vec<Vec<u8>> = proto::messages(&packet).map(|m| m.map(|m| [&m.to.instance.to_le_bytes()[..], &[m.to.slot, 0, 0, 0], m.body].concat())).collect::<Result<_, _>>()?;
                for m in all {
                    if server.handle(device, proto::split(&m)?, &mut link)? {
                        return Ok(());
                    }
                }
            }
        }
    }
}

struct Server {
    tables: HashMap<u8, Vec<Option<CallEntry>>>,
    session: Session,
    instances: HashMap<u32, Instance>,
    writes: Vec<(u32, Vec<u8>)>,
    out: Vec<u8>,
}

impl Server {
    fn send(&mut self, link: &mut DriverLink) -> Result<(), String> {
        let out = std::mem::take(&mut self.out);
        let r = match link {
            DriverLink::Socket(end) => end.send(&out),
            DriverLink::Shm(end) => end.send(&out),
        };
        self.out = out;
        r
    }

    /// Runs `f` with the guest memory of instance `to`.
    fn with_mem<T>(&mut self, link: &mut DriverLink, to: Addr, f: impl FnOnce(&mut dyn Mem) -> T) -> Result<T, String> {
        let inst = self.instances.get_mut(&to.instance).ok_or_else(|| format!("no instance {}", to.instance))?;
        let (rom, ram_len) = (&inst.rom, inst.ram_len);
        Ok(match (link, &mut inst.memory) {
            (_, Some(memory)) => f(&mut ShmMem { map: memory, rom_len: rom.len(), ram_len }),
            (DriverLink::Socket(end), None) => f(&mut SocketMem { end, to, rom, ram_len, writes: &mut self.writes, buf: Vec::new() }),
            (DriverLink::Shm(_), None) => return Err("shared memory without a memory file".into()),
        })
    }

    fn error(&mut self, link: &mut DriverLink, to: Addr, text: &str) -> Result<(), String> {
        self.out.clear();
        Writer::new(&mut self.out, to, msg::ERROR).bytes(text.as_bytes()).finish();
        self.send(link)
    }

    fn write_writes(w: &mut Writer, writes: &[(u32, Vec<u8>)]) {
        w.u32(writes.len() as u32);
        for (addr, b) in writes {
            w.u32(*addr).blob(b);
        }
    }

    /// One message; true once the driver should exit.
    fn handle(&mut self, device: &mut dyn Device, m: proto::Msg, link: &mut DriverLink) -> Result<bool, String> {
        let (to, body) = (m.to, m.body);
        let Some(&kind) = body.first() else { return Err("an empty message".into()) };
        self.out.clear();
        self.writes.clear();
        let known = |s: &Self| s.instances.contains_key(&to.instance);
        // A host service may be asked on behalf of a machine that has none
        // of the driver's devices (a shell without device 4 starting
        // machines, DEVICES.md 1.9): the device decides what it needs of it.
        if !matches!(kind, msg::OPEN | msg::BATCH | msg::SHUTDOWN | msg::ERROR | msg::CLOSE | msg::SERVICE) && !known(self) {
            self.error(link, to, &format!("no instance {}", to.instance))?;
            return Ok(false);
        }
        match kind {
            msg::OPEN => {
                let open = Open::decode(body)?;
                let memory = match open.memory_path.as_str() {
                    "" => None,
                    p => Some(Mapping::open(Path::new(p), true)?),
                };
                if matches!(link, DriverLink::Shm(_)) && memory.is_none() {
                    return Err("shared memory without a memory file".into());
                }
                let result = device.open(to.instance, &open, &self.session);
                if result.is_ok() {
                    self.instances.insert(to.instance, Instance { rom: open.rom.clone(), ram_len: open.ram_len as usize, memory });
                }
                let mut w = Writer::new(&mut self.out, to, msg::OPEN | msg::REPLY);
                match &result {
                    Ok(()) => w.u8(1).u16(0).str(&[]),
                    Err(e) => w.u8(0).u16(0).str(e.as_bytes()),
                };
                w.finish();
                self.send(link)?;
            }
            msg::CLOSE => {
                if self.instances.remove(&to.instance).is_some() {
                    device.close(to.instance);
                }
            }
            msg::CALL => {
                let reply = self.call(device, to, body, link, false)?;
                let mut w = Writer::new(&mut self.out, to, msg::RESULT);
                w.u8(reply.a1.is_some() as u8).u16(0).u32(reply.a0).u32(reply.a1.unwrap_or(0)).u32(reply.charge);
                Self::write_writes(&mut w, &self.writes);
                w.finish();
                self.send(link)?;
            }
            msg::BATCH => {
                let mut r = Reader::new(body);
                r.skip(4)?;
                let n = r.u32()?;
                for _ in 0..n {
                    let call = proto::split(r.blob()?)?;
                    if !known(self) && !self.instances.contains_key(&call.to.instance) {
                        return Err(format!("a batched call for no instance {}", call.to.instance));
                    }
                    let reply = self.call(device, call.to, call.body, link, true)?;
                    #[cfg(debug_assertions)]
                    {
                        let c = proto::decode_call(call.body)?;
                        if let Some(e) = self.tables.get(&call.to.slot).and_then(|t| t[c.function as usize]) {
                            let (a0, a1, charge) = e.batch_outcome(&c.args, buffer_len(&e, &c.args));
                            debug_assert_eq!((reply.a0, reply.a1, reply.charge), (a0, a1, charge), "batched call {:02x}", c.function);
                        }
                    }
                    let _ = reply;
                }
            }
            msg::BEGIN => {
                let mut r = Reader::new(body);
                r.skip(1)?;
                let flags = r.u8()?;
                r.skip(2)?;
                let (frame, time, e) = (r.u32()?, r.u32()?, r.u32()?);
                let mut host = Vec::with_capacity(e as usize);
                for _ in 0..e {
                    let b = r.take(4)?;
                    host.push(Event { kind: b[0], a: b[1], b: b[2], c: b[3] });
                }
                let record = r.blob()?;
                let begin = Begin { frame, time, host: &host, replay: (flags & 1 != 0).then_some(record) };
                let inputs = self.with_mem(link, to, |m| device.begin(to.instance, &begin, m))?;
                let mut w = Writer::new(&mut self.out, to, msg::BEGIN | msg::REPLY);
                w.u8(0).u16(0).u32(inputs.charge).u32(inputs.events.len() as u32);
                for e in &inputs.events {
                    w.bytes(&[e.event.kind, e.event.a, e.event.b, e.event.c, e.position, e.flags]).u16(e.index);
                }
                Self::write_writes(&mut w, &self.writes);
                w.blob(&inputs.record);
                w.finish();
                self.send(link)?;
            }
            msg::END => {
                let mut r = Reader::new(body);
                r.skip(1)?;
                let stopped = r.u8()? != 0;
                r.skip(2)?;
                device.end(to.instance, r.u32()?, stopped);
            }
            msg::STATE => {
                let s = device.state(to.instance, to.slot);
                Writer::new(&mut self.out, to, msg::STATE | msg::REPLY).u8(0).u16(0).blob(&s).finish();
                self.send(link)?;
            }
            msg::RESTORE => {
                let mut r = Reader::new(body);
                r.skip(4)?;
                let taken = device.restore(to.instance, to.slot, r.blob()?);
                Writer::new(&mut self.out, to, msg::RESTORE | msg::REPLY).u8(taken.is_some() as u8).u16(0).u32(taken.unwrap_or(0) as u32).finish();
                self.send(link)?;
            }
            msg::RESET => {
                device.reset(to.instance);
                Writer::new(&mut self.out, to, msg::RESET | msg::REPLY).finish();
                self.send(link)?;
            }
            msg::GET => {
                let mut r = Reader::new(body);
                r.skip(2)?;
                let n = r.u8()?;
                let mut values = Vec::new();
                for _ in 0..n {
                    let name = r.string()?;
                    if let Some(v) = device.get(to.instance, &name) {
                        values.push((name, v));
                    }
                }
                let mut w = Writer::new(&mut self.out, to, msg::GET | msg::REPLY);
                w.u8(values.len() as u8);
                for (name, v) in &values {
                    w.str(name.as_bytes()).blob(v);
                }
                w.finish();
                self.send(link)?;
            }
            msg::SET => {
                let mut r = Reader::new(body);
                r.skip(2)?;
                let name = r.string()?;
                device.set(to.instance, &name, r.blob()?);
            }
            msg::SERVICE => {
                let mut r = Reader::new(body);
                r.skip(2)?;
                let name = r.string()?;
                let result = device.service(to.instance, &name, r.blob()?);
                let mut w = Writer::new(&mut self.out, to, msg::SERVICE | msg::REPLY);
                match &result {
                    Ok(v) => w.u8(1).str(&[]).blob(v),
                    Err(e) => w.u8(0).str(e.as_bytes()).blob(&[]),
                };
                w.finish();
                self.send(link)?;
            }
            msg::PRESENT => {
                let mut r = Reader::new(body);
                r.skip(1)?;
                let flags = r.u8()?;
                let number = r.u16()?;
                let picture = (r.u16()? as u32, r.u16()? as u32);
                let screen = (r.f32()?, r.f32()?, r.f32()?, r.f32()?);
                let cell = r.u16()? as u32;
                let late = flags & proto::present_flags::LATE != 0;
                let out = device.present(to.instance, &Present { picture, screen, cell, late, number }, &self.session);
                let mut w = Writer::new(&mut self.out, to, msg::PRESENT | msg::REPLY);
                w.u8(out.layers.len() as u8).u16(out.picture.unwrap_or(number));
                for l in &out.layers {
                    let flags = match (&l.new_file, l.swap) {
                        (Some(_), _) => proto::layer_flags::NEW_FILE,
                        (None, true) => proto::layer_flags::SWAP,
                        (None, false) => 0,
                    };
                    w.u8(l.slot).u8(l.id).u8(flags);
                    if let Some(p) = &l.new_file {
                        w.str(p.display().to_string().as_bytes());
                    }
                    w.u32(l.damage.len() as u32);
                    for d in &l.damage {
                        w.i32(d[0]).i32(d[1]).i32(d[2]).i32(d[3]);
                    }
                }
                w.finish();
                self.send(link)?;
            }
            msg::SHUTDOWN => return Ok(true),
            msg::ERROR => return Err(format!("the core: {}", String::from_utf8_lossy(&body[1..]))),
            other => self.error(link, to, &format!("unknown message {other:02x}"))?,
        }
        Ok(false)
    }

    fn call(&mut self, device: &mut dyn Device, to: Addr, body: &[u8], link: &mut DriverLink, batched: bool) -> Result<Reply, String> {
        let c = proto::decode_call(body)?;
        let entry = self.tables.get(&to.slot).and_then(|t| t[c.function as usize]);
        // The read buffer: inline, or in the memory file.
        let mut from_memory = Vec::new();
        if c.inline.is_empty()
            && let Some(e) = entry
            && e.has_buffer()
            && e.access & access::READ != 0
            && let Some(Instance { rom, ram_len, memory: Some(memory) }) = self.instances.get(&to.instance)
        {
            let len = buffer_len(&e, &c.args) as usize;
            let addr = c.args[e.buf_addr_arg as usize];
            let b = memory.bytes();
            let ram = &b[proto::MEMORY_RAM_OFFSET..][..*ram_len];
            if let Some(bytes) = terse_core::content::readable(&b[..rom.len()], ram, addr, len) {
                from_memory.extend_from_slice(bytes);
            }
        }
        let buf: &[u8] = if c.inline.is_empty() { &from_memory } else { c.inline };
        let call = CallIn { slot: to.slot, function: c.function, args: c.args, budget: c.budget, buf, batched };
        self.with_mem(link, to, |m| device.call(to.instance, &call, m))
    }
}

fn buffer_len(e: &CallEntry, args: &[u32; 6]) -> u32 {
    e.buffer_len(args).unwrap_or(0)
}

/// A layer's pixels in a file of the session directory (DEVICES.md 7):
/// premultiplied, alpha in the top byte.
///
/// Files are pooled (DEVICES.md 7, "Layer files are reused"): a file
/// dropped goes back to the process's pool, mapped, and the next
/// [`LayerFile::create`] of a size it holds takes it instead of creating,
/// sizing and faulting in a new one, which at start-up and on a change of
/// layout was most of a driver's PRESENT. A file from the pool holds old
/// pixels: the driver's first damage covers the whole picture, which it
/// draws (clears) in full, as for a new file.
pub struct LayerFile {
    pub path: PathBuf,
    map: Option<Mapping>,
    pub size: (u32, u32),
}

/// The pool is closed: files dropped are removed.
static CLOSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Files kept for reuse, at most this many bytes (per driver process).
const POOL_BYTES: usize = 96 << 20;

/// A layer file's capacity: its bytes rounded up to 256 KiB, so that
/// pictures of nearly the same size share files.
fn capacity(size: (u32, u32)) -> usize {
    let n = (size.0 as usize * size.1 as usize * 4).max(4);
    n.div_ceil(256 << 10) * (256 << 10)
}

/// The pool, shared by the threads that draw (a file dropped by one may
/// be taken by another).
static POOL: std::sync::Mutex<Vec<(PathBuf, Mapping)>> = std::sync::Mutex::new(Vec::new());

fn pool() -> std::sync::MutexGuard<'static, Vec<(PathBuf, Mapping)>> {
    POOL.lock().unwrap_or_else(|e| e.into_inner())
}

impl LayerFile {
    pub fn create(dir: &Path, instance: u32, slot: u8, id: u8, size: (u32, u32)) -> Result<Self, String> {
        let need = (size.0 as usize * size.1 as usize * 4).max(4);
        // The smallest pooled file that holds it and is not more than twice
        // its size (a big file kept for a small picture wastes memory).
        let reused = {
            let mut p = pool();
            let best = p.iter().enumerate().filter(|(_, (path, m))| m.len() >= need && m.len() <= 2 * need.max(256 << 10) && path.parent() == Some(dir)).min_by_key(|(_, (_, m))| m.len()).map(|(i, _)| i);
            best.map(|i| p.swap_remove(i))
        };
        if let Some((path, map)) = reused {
            return Ok(LayerFile { path, map: Some(map), size });
        }
        let mut seed = [0u8; 4];
        let _ = getrandom::fill(&mut seed);
        let path = dir.join(format!("layer-{instance}-{slot}-{id}-{}x{}-{:08x}", size.0, size.1, u32::from_le_bytes(seed)));
        let map = Mapping::create(&path, capacity(size))?;
        Ok(LayerFile { path, map: Some(map), size })
    }

    pub fn pixels(&mut self) -> &mut [u32] {
        let n = (self.size.0 * self.size.1) as usize;
        let b = self.map.as_mut().expect("a layer file's mapping").bytes_mut();
        // SAFETY: the mapping is page aligned and n * 4 bytes long at least.
        unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr() as *mut u32, n) }
    }

    /// The pool's files are removed (at SHUTDOWN, or before exiting).
    pub fn clear_pool() {
        CLOSED.store(true, std::sync::atomic::Ordering::Relaxed);
        for (path, map) in std::mem::take(&mut *pool()) {
            drop(map);
            let _ = std::fs::remove_file(&path);
        }
    }
}

impl Drop for LayerFile {
    fn drop(&mut self) {
        let path = std::mem::take(&mut self.path);
        let Some(map) = self.map.take() else { return };
        if CLOSED.load(std::sync::atomic::Ordering::Relaxed) {
            drop(map);
            let _ = std::fs::remove_file(&path);
            return;
        }
        let refused = {
            let mut p = pool();
            let held: usize = p.iter().map(|(_, m)| m.len()).sum();
            if held + map.len() <= POOL_BYTES {
                p.push((path.clone(), map));
                None
            } else {
                Some(map)
            }
        };
        if let Some(map) = refused {
            drop(map);
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// A layer drawn into two files in turn (DEVICES.md 7, "Pictures drawn in
/// the background", draft): the core reads the file it was told of last
/// (the layer's current file) while the next picture is drawn into the
/// other, which the reply then names (a swap, or a new file). Where the
/// other file is behind the current one is copied over before drawing, so
/// a driver draws only what changed, as into one file. With a core that
/// does not take swaps (`double` false) it is one file drawn in place, as
/// before.
pub struct DoubleLayer {
    dir: PathBuf,
    instance: u32,
    slot: u8,
    id: u8,
    double: bool,
    size: (u32, u32),
    /// The newest picture.
    front: Option<LayerFile>,
    /// The other file: the picture before, but where `behind` says.
    back: Option<LayerFile>,
    /// Where the back differs from the front.
    behind: Vec<[i32; 4]>,
    /// The front is not yet the core's: what the next reply tells of it.
    pending: Option<LayerOut>,
    /// Files the core may read until the next reply names another.
    retired: Vec<LayerFile>,
}

/// `r` within a picture of `size` (empty if outside).
fn clip(r: [i32; 4], size: (u32, u32)) -> Option<[i32; 4]> {
    let c = [r[0].max(0), r[1].max(0), r[2].min(size.0 as i32), r[3].min(size.1 as i32)];
    (c[0] < c[2] && c[1] < c[3]).then_some(c)
}

impl DoubleLayer {
    /// A layer of `instance` (its slot and ID), its files in `dir`; two of
    /// them if `double` (`Session::late`).
    pub fn new(dir: &Path, instance: u32, slot: u8, id: u8, double: bool) -> Self {
        DoubleLayer {
            dir: dir.to_path_buf(),
            instance,
            slot,
            id,
            double,
            size: (0, 0),
            front: None,
            back: None,
            behind: Vec::new(),
            pending: None,
            retired: Vec::new(),
        }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Ready for a picture of `size`: true if it is a new one (a new
    /// file), all of which the driver draws.
    pub fn fresh(&mut self, size: (u32, u32)) -> Result<bool, String> {
        if self.front.is_some() && self.size == size {
            return Ok(false);
        }
        self.retired.extend(self.front.take());
        self.retired.extend(self.back.take());
        self.behind.clear();
        let f = LayerFile::create(&self.dir, self.instance, self.slot, self.id, size)?;
        self.pending = Some(LayerOut { slot: self.slot, id: self.id, new_file: Some(f.path.clone()), swap: false, damage: vec![[0, 0, size.0 as i32, size.1 as i32]] });
        self.front = Some(f);
        self.size = size;
        Ok(true)
    }

    /// The pixels to draw `damage` into (the rest holds the newest picture):
    /// the other file, brought up to date, if the core reads the newest.
    /// The driver writes only within `damage`.
    pub fn pixels(&mut self, damage: &[[i32; 4]]) -> &mut [u32] {
        let size = self.size;
        let damage: Vec<[i32; 4]> = damage.iter().filter_map(|&r| clip(r, size)).collect();
        if !damage.is_empty() {
            match &mut self.pending {
                // Not the core's yet: drawn in place.
                Some(p) => {
                    if p.new_file.is_none() {
                        p.damage.extend_from_slice(&damage);
                    }
                    self.behind.extend_from_slice(&damage);
                }
                None if !self.double => {
                    self.pending = Some(LayerOut { slot: self.slot, id: self.id, new_file: None, swap: false, damage: damage.clone() });
                }
                None => {
                    let front = self.front.as_mut().expect("a layer's file");
                    let (w, n) = (size.0 as usize, (size.0 * size.1) as usize);
                    let new = self.back.as_ref().is_none_or(|b| b.size != size || b.map.as_ref().is_none_or(|m| m.len() < n * 4));
                    if new {
                        let mut b = match LayerFile::create(&self.dir, self.instance, self.slot, self.id, size) {
                            Ok(b) => b,
                            Err(e) => {
                                // No second file: drawn in place (the
                                // core may show this one picture torn).
                                eprintln!("{}: {e}", self.dir.display());
                                self.pending = Some(LayerOut { slot: self.slot, id: self.id, new_file: None, swap: false, damage: damage.clone() });
                                return self.front.as_mut().unwrap().pixels();
                            }
                        };
                        b.pixels().copy_from_slice(front.pixels());
                        self.retired.extend(self.back.replace(b));
                    } else {
                        let src = front.pixels();
                        let dst = self.back.as_mut().unwrap().pixels();
                        for r in &self.behind {
                            for y in r[1] as usize..r[3] as usize {
                                dst[y * w + r[0] as usize..y * w + r[2] as usize].copy_from_slice(&src[y * w + r[0] as usize..y * w + r[2] as usize]);
                            }
                        }
                    }
                    std::mem::swap(&mut self.front, &mut self.back);
                    let front = self.front.as_ref().unwrap();
                    self.pending = Some(if new {
                        LayerOut { slot: self.slot, id: self.id, new_file: Some(front.path.clone()), swap: false, damage: vec![[0, 0, size.0 as i32, size.1 as i32]] }
                    } else {
                        LayerOut { slot: self.slot, id: self.id, new_file: None, swap: true, damage: damage.clone() }
                    });
                    self.behind = damage;
                }
            }
        }
        self.front.as_mut().expect("a layer's file").pixels()
    }

    /// Whether the next reply has news of it.
    pub fn changed(&self) -> bool {
        self.pending.is_some()
    }

    /// What the reply tells of the layer (its newest picture becomes the
    /// core's current file); the files it no longer reads are let go.
    pub fn take(&mut self) -> LayerOut {
        self.retired.clear();
        self.pending.take().unwrap_or(LayerOut { slot: self.slot, id: self.id, ..Default::default() })
    }
}

/// A driver's drawing state, drawn in the background (DEVICES.md 7,
/// "Pictures drawn in the background", draft): the state is either here
/// or with the thread drawing.
pub struct Background<S> {
    state: Option<Box<S>>,
    job: Option<std::thread::JoinHandle<Box<S>>>,
}

impl<S: Send + 'static> Background<S> {
    pub fn new(state: S) -> Self {
        Background { state: Some(Box::new(state)), job: None }
    }

    /// The state, unless a drawing still runs (a finished one is taken
    /// back).
    pub fn ready(&mut self) -> Option<&mut S> {
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            self.join();
        }
        self.state.as_deref_mut()
    }

    /// The state, once the drawing that runs (if any) has finished.
    pub fn wait(&mut self) -> &mut S {
        self.join();
        self.state.as_deref_mut().expect("a drawing state")
    }

    /// Whether a drawing runs.
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    fn join(&mut self) {
        if let Some(j) = self.job.take() {
            match j.join() {
                Ok(s) => self.state = Some(s),
                Err(e) => std::panic::resume_unwind(e),
            }
        }
    }

    /// Runs `f` on the state on a thread of its own.
    pub fn run(&mut self, f: impl FnOnce(&mut S) + Send + 'static) {
        let mut s = self.state.take().unwrap_or_else(|| {
            self.join();
            self.state.take().expect("a drawing state")
        });
        self.job = Some(std::thread::spawn(move || {
            f(&mut s);
            s
        }));
    }
}

/// A deliberately slow drawing, for tests (`TERSE_DEV_SLOW_DRAW_MS`): the
/// time each picture drawn takes at least.
pub fn slow_draw() -> Option<Duration> {
    static SLOW: std::sync::OnceLock<Option<Duration>> = std::sync::OnceLock::new();
    *SLOW.get_or_init(|| std::env::var("TERSE_DEV_SLOW_DRAW_MS").ok().and_then(|s| s.parse().ok()).map(Duration::from_millis))
}

/// `--version` among the arguments: prints the driver's identity (`name`,
/// the version, the build identifier: PERFORMANCE.md R13) and returns
/// true; the driver then exits without connecting.
pub fn version(name: &str) -> bool {
    terse_perflog::identity::print_if_asked(name, &std::env::args().skip(1).collect::<Vec<_>>())
}

/// Exits the process with a message if `serve` fails.
pub fn run(device: &mut dyn Device, name: &str) -> std::process::ExitCode {
    if version(name) {
        return std::process::ExitCode::SUCCESS;
    }
    let served = serve(device);
    LayerFile::clear_pool();
    match served {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{name}: {e}");
            std::process::ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A layer file dropped is kept, mapped, and given again for a picture
    /// it holds (not more than twice its size), in the same directory; the
    /// rest are new files.
    #[test]
    fn layer_files_are_reused() {
        let dir = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let a = LayerFile::create(dir.path(), 1, 2, 0, (640, 480)).unwrap();
        let path = a.path.clone();
        drop(a);
        assert!(path.exists(), "kept in the pool");
        // Another directory (another session) never gets it.
        let b = LayerFile::create(other.path(), 1, 2, 0, (640, 480)).unwrap();
        assert_ne!(b.path, path);
        // Much smaller: a new file; a little smaller: the pooled one.
        let c = LayerFile::create(dir.path(), 2, 2, 0, (200, 100)).unwrap();
        assert_ne!(c.path, path);
        let mut d = LayerFile::create(dir.path(), 3, 7, 0, (600, 450)).unwrap();
        assert_eq!(d.path, path);
        assert_eq!(d.pixels().len(), 600 * 450);
        drop((b, c, d));
        LayerFile::clear_pool();
        assert!(!path.exists(), "removed when the pool closes");
    }

    /// DEVICES.md 7, "Pictures drawn in the background": a layer drawn on
    /// another thread into its two files while the core reads the current
    /// one. The current file never changes while it is current (no
    /// tearing), and after each reply it holds exactly the picture told,
    /// though each picture is drawn only where it changed (a band of rows).
    #[test]
    fn a_layer_drawn_in_the_background_is_never_torn() {
        let dir = tempfile::tempdir().unwrap();
        let size = (64u32, 48u32);
        let bands = 6u32;
        let band = move |b: u32| [0, (b * size.1 / bands) as i32, size.0 as i32, ((b + 1) * size.1 / bands) as i32];
        // Picture n: each band holds the last picture that changed it.
        let expected = move |n: u32| -> Vec<u32> {
            (0..size.1)
                .flat_map(|y| {
                    let b = y * bands / size.1;
                    let v = (1..=n).rev().find(|m| m % bands == b).unwrap_or(0);
                    std::iter::repeat_n(v, size.0 as usize)
                })
                .collect()
        };
        // The core's side: the current file and the one before it.
        let mut current: Option<(PathBuf, Mapping)> = None;
        let mut before: Option<(PathBuf, Mapping)> = None;
        let read = |m: &Option<(PathBuf, Mapping)>| -> Vec<u32> {
            let b = m.as_ref().unwrap().1.bytes();
            b[..(size.0 * size.1 * 4) as usize].chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()
        };
        let mut layer = Background::new(DoubleLayer::new(dir.path(), 1, 2, 0, true));
        let (mut told, mut swaps, mut files) = (0, 0, 0);
        for n in 1..=48u32 {
            let want = expected(n);
            layer.run(move |l| {
                let fresh = l.fresh(size).unwrap();
                let r = if fresh { [0, 0, size.0 as i32, size.1 as i32] } else { band(n % bands) };
                let px = l.pixels(&[r]);
                for y in r[1] as usize..r[3] as usize {
                    let w = size.0 as usize;
                    px[y * w..(y + 1) * w].copy_from_slice(&want[y * w..(y + 1) * w]);
                    std::thread::sleep(Duration::from_micros(20));
                }
            });
            // While it draws, the core reads its current file.
            let mut reads = 0;
            while layer.ready().is_none() {
                if current.is_some() {
                    assert_eq!(read(&current), expected(told), "the current file changed while picture {n} was drawn");
                    reads += 1;
                }
            }
            assert!(n == 1 || reads > 0);
            let out = layer.wait().take();
            if let Some(p) = out.new_file {
                files += 1;
                let map = match before.take() {
                    Some((q, m)) if q == p => m,
                    _ => Mapping::open(&p, false).unwrap(),
                };
                before = current.replace((p, map));
            } else if out.swap {
                swaps += 1;
                std::mem::swap(&mut current, &mut before);
            }
            told = n;
            assert_eq!(read(&current), expected(n), "picture {n} as told");
        }
        // Two files, then swaps between them.
        assert_eq!((files, swaps), (2, 46));
    }
}
