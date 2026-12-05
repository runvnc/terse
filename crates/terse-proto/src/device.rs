//! The driver's side of a device (DEVICES.md 13): the [`Device`] a driver
//! implements, and what it is given. The native drivers serve it with
//! terse-bus's `driver::serve` (socket or shared memory); the browser's
//! drivers (terse-web) with [`crate::serve::Server`].

use std::path::{Path, PathBuf};

use terse_core::Event;

use crate::{DeviceInfo, Hello, Open, PosEvent, hello_flags};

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
    /// Call tables of its own for `instance`, given in OPEN's reply (a
    /// machine whose screen makes a device's bounds other than its
    /// HELLO's; DEVICES.md 1.2). None by default.
    fn tables(&self, _instance: u32) -> Vec<(u8, Vec<crate::CallEntry>)> {
        Vec::new()
    }
    /// A host service (DEVICES.md 9).
    fn service(&mut self, _instance: u32, name: &str, _request: &[u8]) -> Result<Vec<u8>, String> {
        Err(format!("no service {name}"))
    }
}

