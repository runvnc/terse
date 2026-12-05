//! The browser's bus off the browser: each driver on a thread of its own,
//! its channel two queues, so that the tests run the same core and the
//! same drivers as the page's workers do (`try-bus.js`), message for
//! message.

use std::sync::mpsc::{Receiver, Sender, channel};

use terse_proto::device::Device;
use terse_proto::serve::{Link, Server};

use super::core::{Chan, Wanted};

/// The core's end of a driver on a thread.
pub struct ThreadChan {
    to: Sender<Vec<u8>>,
    from: Receiver<Vec<u8>>,
}

impl Chan for ThreadChan {
    fn send(&mut self, packet: &[u8]) -> Result<(), String> {
        self.to.send(packet.to_vec()).map_err(|_| "the driver has gone".to_string())
    }

    fn recv(&mut self) -> Result<Vec<u8>, String> {
        self.from.recv().map_err(|_| "the driver has gone".to_string())
    }
}

struct ThreadLink {
    to: Sender<Vec<u8>>,
    from: Receiver<Vec<u8>>,
}

impl Link for ThreadLink {
    fn send(&mut self, packet: &[u8]) -> Result<(), String> {
        self.to.send(packet.to_vec()).map_err(|_| "the core has gone".to_string())
    }

    fn recv(&mut self) -> Result<Vec<u8>, String> {
        self.from.recv().map_err(|_| "the core has gone".to_string())
    }
}

/// Starts `device` on a thread; its channel.
pub fn spawn(mut device: Box<dyn Device + Send>) -> ThreadChan {
    let (to_driver, driver_in) = channel();
    let (driver_out, from_driver) = channel();
    std::thread::spawn(move || {
        let mut link = ThreadLink { to: driver_out, from: driver_in };
        let mut server = Server::new();
        while let Ok(packet) = link.from.recv() {
            match server.packet(device.as_mut(), &packet, &mut link) {
                Ok(true) => return,
                Ok(false) => {}
                Err(e) => {
                    eprintln!("terse-web driver: {e}");
                    return;
                }
            }
        }
    });
    ThreadChan { to: to_driver, from: from_driver }
}

/// The reference drivers on threads, in the order of their lowest slots:
/// the terminal (2, 10), the vector displays (3, 9), content (4, with
/// `content` as the page's store), sound (6) and the page (7).
pub fn reference(content: super::content::ContentDriver) -> Vec<Wanted> {
    vec![
        Wanted { chan: Box::new(spawn(Box::<super::terminal::TerminalDriver>::default())), slots: vec![2, 10] },
        Wanted { chan: Box::new(spawn(Box::<super::vector::VectorDriver>::default())), slots: vec![3, 9] },
        Wanted { chan: Box::new(spawn(Box::new(content))), slots: vec![4] },
        Wanted { chan: Box::new(spawn(Box::<super::sound::SoundDriver>::default())), slots: vec![6] },
        Wanted { chan: Box::new(spawn(Box::<super::page::PageDriver>::default())), slots: vec![7] },
    ]
}
