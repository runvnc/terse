//! A driver's side of the bus without a system underneath (DEVICES.md 13):
//! messages in, replies out, through a [`Link`] the caller provides. It is
//! the socket transport's semantics (section 3): a call's read buffer
//! comes inline, other guest memory is read with READ and DATA, and what a
//! driver writes goes back in its reply. The browser's drivers
//! (terse-web) run on it, each in a Web Worker, their link a
//! SharedArrayBuffer; terse-bus's native drivers have their own loop with
//! shared memory as well ([`crate::device`] is common to both).
//!
//! A packet may hold several messages (as on shared memory, DEVICES.md
//! 4.2: what needs no reply goes in front of the next request): each is
//! handled in order, and at most one of them is a request whose reply is
//! sent.

use std::collections::HashMap;

use terse_core::Event;
use terse_core::content::ram_range;

use crate::device::{Begin, CallIn, Device, Mem, Present, Reply, Session};
use crate::{Addr, CallEntry, Hello, Open, Reader, Writer, msg};

/// How a driver's messages reach the core.
pub trait Link {
    /// Sends a reply (or READ).
    fn send(&mut self, packet: &[u8]) -> Result<(), String>;
    /// Waits for the core's next packet (DATA after a READ).
    fn recv(&mut self) -> Result<Vec<u8>, String>;
}

/// What the server keeps of an instance.
struct Instance {
    rom: Vec<u8>,
    ram_len: usize,
    /// Its own tables (OPEN's reply), where they differ from HELLO's (for
    /// the debug builds' check of a batch).
    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    tables: HashMap<u8, Vec<CallEntry>>,
}

/// Guest memory through the link: ROM from OPEN, RAM by READ; writes go
/// back in the reply.
struct LinkMem<'a> {
    link: &'a mut dyn Link,
    to: Addr,
    rom: &'a [u8],
    ram_len: usize,
    writes: &'a mut Vec<(u32, Vec<u8>)>,
}

impl Mem for LinkMem<'_> {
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
        self.link.send(&out).ok()?;
        let reply = self.link.recv().ok()?;
        let m = crate::split(reply.get(4..)?).ok()?;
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

/// A driver's server: give it each packet the core sends.
#[derive(Default)]
pub struct Server {
    tables: HashMap<u8, Vec<Option<CallEntry>>>,
    session: Option<Session>,
    instances: HashMap<u32, Instance>,
    writes: Vec<(u32, Vec<u8>)>,
    out: Vec<u8>,
}

impl Server {
    pub fn new() -> Self {
        Self::default()
    }

    /// The HELLO the core sent, once it has.
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// Handles every message of `packet`; true once the driver should stop
    /// (SHUTDOWN).
    pub fn packet(&mut self, device: &mut dyn Device, packet: &[u8], link: &mut dyn Link) -> Result<bool, String> {
        let all: Vec<Vec<u8>> = crate::messages(packet)
            .map(|m| m.map(|m| [&(m.body.len() as u32 + 8).to_le_bytes()[..], &m.to.instance.to_le_bytes()[..], &[m.to.slot, 0, 0, 0], m.body].concat()))
            .collect::<Result<_, _>>()?;
        for m in all {
            if self.handle(device, &m[4..], link)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn send(&mut self, link: &mut dyn Link) -> Result<(), String> {
        let out = std::mem::take(&mut self.out);
        let r = link.send(&out);
        self.out = out;
        r
    }

    fn error(&mut self, link: &mut dyn Link, to: Addr, text: &str) -> Result<(), String> {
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

    fn with_mem<T>(&mut self, link: &mut dyn Link, to: Addr, f: impl FnOnce(&mut dyn Mem) -> T) -> Result<T, String> {
        let inst = self.instances.get(&to.instance).ok_or_else(|| format!("no instance {}", to.instance))?;
        Ok(f(&mut LinkMem { link, to, rom: &inst.rom, ram_len: inst.ram_len, writes: &mut self.writes }))
    }

    /// One message (its address and body, without the length); true once
    /// the driver should stop.
    fn handle(&mut self, device: &mut dyn Device, m: &[u8], link: &mut dyn Link) -> Result<bool, String> {
        let to = Addr { instance: crate::u32_at(m, 0), slot: m[4] };
        let body = &m[crate::ADDRESS..];
        let Some(&kind) = body.first() else { return Err("an empty message".into()) };
        self.out.clear();
        self.writes.clear();
        if kind == msg::HELLO {
            let hello = Hello::decode(body)?;
            let session = Session { hello };
            let mut info = device.info(&session);
            if info.version.is_empty() {
                info.version = terse_perflog::identity::VERSION.to_string();
            }
            if info.build.is_empty() {
                info.build = "unknown".to_string();
            }
            for s in &info.slots {
                let mut table = vec![None; 256];
                for e in &s.table {
                    table[e.function as usize] = Some(*e);
                }
                self.tables.insert(s.slot, table);
            }
            self.session = Some(session);
            info.encode(crate::TRANSPORT_SOCKET, &mut self.out);
            self.send(link)?;
            return Ok(false);
        }
        let Some(session) = self.session.take() else { return Err("a message before HELLO".into()) };
        let r = self.handle_open(device, to, body, kind, &session, link);
        self.session = Some(session);
        r
    }

    fn handle_open(&mut self, device: &mut dyn Device, to: Addr, body: &[u8], kind: u8, session: &Session, link: &mut dyn Link) -> Result<bool, String> {
        let known = |s: &Self| s.instances.contains_key(&to.instance);
        if !matches!(kind, msg::OPEN | msg::BATCH | msg::SHUTDOWN | msg::ERROR | msg::CLOSE | msg::SERVICE) && !known(self) {
            self.error(link, to, &format!("no instance {}", to.instance))?;
            return Ok(false);
        }
        match kind {
            msg::OPEN => {
                let open = Open::decode(body)?;
                let result = device.open(to.instance, &open, session);
                let tables = if result.is_ok() { device.tables(to.instance) } else { Vec::new() };
                if result.is_ok() {
                    let own = tables.iter().cloned().collect();
                    self.instances.insert(to.instance, Instance { rom: open.rom.clone(), ram_len: open.ram_len as usize, tables: own });
                }
                let mut w = Writer::new(&mut self.out, to, msg::OPEN | msg::REPLY);
                match &result {
                    Ok(()) => w.u8(1).u16(0).str(&[]),
                    Err(e) => w.u8(0).u16(0).str(e.as_bytes()),
                };
                // Optional: tables of its own for this instance.
                if !tables.is_empty() {
                    w.u8(tables.len() as u8);
                    for (slot, t) in &tables {
                        w.u8(*slot).u8(t.len() as u8);
                        for e in t {
                            let mut b = Vec::new();
                            e.encode(&mut b);
                            w.bytes(&b);
                        }
                    }
                }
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
                    let call = crate::split(r.blob()?)?;
                    if !self.instances.contains_key(&call.to.instance) {
                        return Err(format!("a batched call for no instance {}", call.to.instance));
                    }
                    let reply = self.call(device, call.to, call.body, link, true)?;
                    #[cfg(debug_assertions)]
                    {
                        let c = crate::decode_call(call.body)?;
                        let own = self.instances.get(&call.to.instance).and_then(|i| i.tables.get(&call.to.slot)).and_then(|t| t.iter().find(|e| e.function == c.function).copied());
                        if let Some(e) = own.or_else(|| self.tables.get(&call.to.slot).and_then(|t| t[c.function as usize])) {
                            let (a0, a1, charge) = e.batch_outcome(&c.args, e.buffer_len(&c.args).unwrap_or(0));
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
                let late = flags & crate::present_flags::LATE != 0;
                let out = device.present(to.instance, &Present { picture, screen, cell, late, number }, session);
                // The browser's layers are canvases, not files: a reply
                // names no file and no damage (DEVICES.md 7, "In the browser").
                let mut w = Writer::new(&mut self.out, to, msg::PRESENT | msg::REPLY);
                w.u8(out.layers.len() as u8).u16(out.picture.unwrap_or(number));
                for l in &out.layers {
                    w.u8(l.slot).u8(l.id).u8(0);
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

    fn call(&mut self, device: &mut dyn Device, to: Addr, body: &[u8], link: &mut dyn Link, batched: bool) -> Result<Reply, String> {
        let c = crate::decode_call(body)?;
        let call = CallIn { slot: to.slot, function: c.function, args: c.args, budget: c.budget, buf: c.inline, batched };
        self.with_mem(link, to, |m| device.call(to.instance, &call, m))
    }
}
