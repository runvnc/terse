//! The host's built-in programs (SPEC §machines.calls `builtin`) and the shell: the
//! images every host binary carries, put into its store at start so that a
//! shell can start them by ID.

use crate::store::BlobStore;
use crate::BlobId;

/// The desktop (programs/desktop): the shell a host runs when no image is
/// named.
pub const DESKTOP: &[u8] = include_bytes!("../../../programs/desktop/desktop.terse");

/// The tiling shell (programs/shell): `--shell tiles`.
pub const TILES: &[u8] = include_bytes!("../../../programs/shell/shell.terse");

/// The shell run when no image is named: the desktop.
pub const SHELL: &[u8] = DESKTOP;

/// The built-in shells by the names `--shell` takes, the default first.
pub const SHELLS: [(&str, &[u8]); 2] = [("desktop", DESKTOP), ("tiles", TILES)];

/// The built-in shell named `name` (`desktop`, `tiles`).
pub fn shell_named(name: &str) -> Option<&'static [u8]> {
    SHELLS.iter().find(|s| s.0 == name).map(|s| s.1)
}

/// The programs every host carries, in the order `builtin` lists them:
/// the two readers. Reading is the core of Tersenet (an article reader
/// needs no network to show the manual and what the store holds), and the
/// shells' Manual and Compose start them, so they work on a first run and
/// offline. Every other program is content: published by the program feed
/// ([`program_feed`]) and fetched from the relays (NETWORK.md 4.4, "The
/// program feed"; `programs/published`).
pub const PROGRAMS: [&[u8]; 2] = [
    include_bytes!("../../../programs/reader/reader.terse"),
    include_bytes!("../../../programs/soft-reader/soft-reader.terse"),
];

/// Other blobs a carried program needs: the soft reader's icon (every blob
/// a carried image lists, SPEC §image.blobs: `data_has_every_listed_blob`).
pub const DATA: [&[u8]; 1] = [include_bytes!("../../../programs/soft-reader/icon.path")];

/// The environment variable that names another program feed, by its
/// address (`<key>` or `<key>@<hints>`, NETWORK.md 4.9), or `none`: for
/// tests, and for a host built for another project.
pub const PROGRAM_FEED_VAR: &str = "TERSE_PROGRAM_FEED";

/// Where the project's program feed is published: the hint of its address
/// (NETWORK.md 4.9), used when the host's own relays do not hold it.
pub const PROGRAM_FEED_HINT: &str = "relay.tersenet.org";

/// The host's program feed (NETWORK.md 4.4, "The program feed") and the
/// hints of its address: the project's
/// ([`terse_core::content::PROGRAM_FEED`] at [`PROGRAM_FEED_HINT`]) unless
/// `TERSE_PROGRAM_FEED` names another (or `none`). A value that is not an
/// address gives none, so that a mistyped key never trusts the wrong feed.
pub fn program_feed() -> Option<([u8; 32], String)> {
    match std::env::var(PROGRAM_FEED_VAR) {
        Err(_) => Some((terse_core::content::PROGRAM_FEED, PROGRAM_FEED_HINT.into())),
        Ok(v) => crate::address::parse_address(&v).ok().map(|a| (a.key, a.hints)),
    }
}

/// Makes `node` follow the host's program feed ([`program_feed`]): a host
/// that runs a shell does, so that its programs are offered (SPEC
/// §machines.calls).
pub fn follow_program_feed(node: &mut crate::Node) {
    match program_feed() {
        Some((key, hints)) => node.set_program_feed(Some(key), Some(&hints)),
        None => node.set_program_feed(None, None),
    }
}

// The manual (docs/manual/build): `MANUAL`, (name, title, text) in
// reading order, the index first.
include!(concat!(env!("OUT_DIR"), "/manual.rs"));

/// Puts the manual's articles into `store` (a host does at start, also
/// when it runs one image on its own, so that its reader finds them).
pub fn install_manual(store: &BlobStore) -> Result<(), String> {
    for m in MANUAL {
        store.put_unsynced(m.2).map_err(|e| format!("blob store: {e}"))?;
    }
    Ok(())
}

/// Puts the blobs every host carries besides the programs into `store`:
/// the carried programs' data and the manual's articles.
pub fn install_data(store: &BlobStore) -> Result<(), String> {
    for data in DATA.iter().copied().chain(MANUAL.iter().map(|m| m.2)) {
        store.put_unsynced(data).map_err(|e| format!("blob store: {e}"))?;
    }
    Ok(())
}

/// Puts the carried programs (and their data, and the manual) and `extra`
/// images into `store`; returns the IDs of the programs, then of `extra`
/// (what `builtin` lists; the program feed's programs follow them as
/// built-ins, SPEC §machines.calls).
pub fn install(store: &BlobStore, extra: &[Vec<u8>]) -> Result<Vec<BlobId>, String> {
    install_data(store)?;
    let mut ids = Vec::new();
    for image in PROGRAMS.iter().copied().chain(extra.iter().map(Vec::as_slice)) {
        ids.push(store.put_unsynced(image).map_err(|e| format!("blob store: {e}"))?);
    }
    Ok(ids)
}

#[cfg(test)]
mod data_tests {
    use super::*;

    /// A carried image's listed blobs (SPEC §image.blobs) are all in `DATA`,
    /// so a host (and the browser page) has them without a relay.
    #[test]
    fn data_has_every_listed_blob() {
        let held: Vec<[u8; 32]> = DATA.iter().map(|d| crate::blob::blob_id(d)).collect();
        for image in SHELLS.iter().map(|s| s.1).chain(PROGRAMS.iter().copied()) {
            let img = terse_core::image::Image::parse(image).unwrap();
            for b in img.blob_list() {
                assert!(held.contains(&b.id), "{}: a listed blob is not in DATA", String::from_utf8_lossy(&img.title));
            }
        }
    }

    /// The pinned key is the project's.
    #[test]
    fn the_program_feed() {
        assert_eq!(crate::to_hex(&terse_core::content::PROGRAM_FEED), "ca8d7b8d7643969c67da73cf2024bf08bda0cfb2be932122120a39a7e3559325");
    }
}
