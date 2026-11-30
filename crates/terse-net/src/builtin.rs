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

/// The built-in programs, in the order `builtin` lists them.
pub const PROGRAMS: [&[u8]; 13] = [
    include_bytes!("../../../programs/reader/reader.terse"),
    include_bytes!("../../../programs/sparks/sparks.terse"),
    include_bytes!("../../../programs/fetch/fetch.terse"),
    include_bytes!("../../../programs/hello/hello.terse"),
    include_bytes!("../../../programs/sketch/sketch.terse"),
    include_bytes!("../../../programs/holo/holo.terse"),
    include_bytes!("../../../programs/reports/reports.terse"),
    include_bytes!("../../../programs/reef/reef.terse"),
    include_bytes!("../../../programs/sheet/sheet.terse"),
    include_bytes!("../../../programs/soft-reader/soft-reader.terse"),
    include_bytes!("../../../programs/stillwind/stillwind.terse"),
    include_bytes!("../../../programs/arcelite/arcelite.terse"),
    include_bytes!("../../../programs/lowbell/lowbell.terse"),
];

/// Other blobs a built-in program needs: the message `fetch` shows,
/// `stillwind`'s room scenes and `lowbell`'s picture details (every blob a
/// built-in image lists, SPEC §image.blobs: `data_has_every_listed_blob`).
pub const DATA: [&[u8]; 23] = [
    include_bytes!("../../../programs/fetch/message.txt"),
    include_bytes!("../../../programs/soft-reader/icon.path"),
    include_bytes!("../../../programs/stillwind/blobs/foot-4cf47c0a8b546aa2.scene"),
    include_bytes!("../../../programs/stillwind/blobs/hall-5b010eae2ef866df.scene"),
    include_bytes!("../../../programs/stillwind/blobs/meadow-2d1630d561ebda01.scene"),
    include_bytes!("../../../programs/lowbell/blobs/detail-bell_chamber-9bb8a488d0973d62.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-cairn-b44fc0d2d08ec53e.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-caught-f49cb60fe78da3d3.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-chandlery-6616ea8ddd9d9246.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-church_lane-1334dfc174919c61.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-dark_shore-2b3bf095255661bd.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-east_water-145c671b38551d80.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-ferry-7d27b7cea107715d.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-grounded-28af6a85762ee6f0.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-missed_ten-4f3951c7ec9d35a3.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-net_sheds-12832decd15a843b.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-one_small_light-d5205def26e5531c.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-quay-bd2be44ea09ea99e.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-the_teeth-e69f3211020eca36.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-tower_foot-350845dd187dbbc0.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-two_lights-dd9e3930fb794b97.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-under_window-9b833aa8b4b6ca1b.bin"),
    include_bytes!("../../../programs/lowbell/blobs/detail-west_water-4c5e57959c843f04.bin"),
];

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
/// the built-in programs' data and the manual's articles.
pub fn install_data(store: &BlobStore) -> Result<(), String> {
    for data in DATA.iter().copied().chain(MANUAL.iter().map(|m| m.2)) {
        store.put_unsynced(data).map_err(|e| format!("blob store: {e}"))?;
    }
    Ok(())
}

/// Puts the built-in programs (and their data, and the manual) and `extra`
/// images into `store`; returns the IDs of the programs, then of `extra`.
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

    /// A built-in image's listed blobs (SPEC §image.blobs) are all in `DATA`,
    /// so a host (and the browser page) has them without a relay.
    #[test]
    fn data_has_every_listed_blob() {
        let held: Vec<[u8; 32]> = DATA.iter().map(|d| crate::blob::blob_id(d)).collect();
        for image in std::iter::once(SHELL).chain(PROGRAMS.iter().copied()) {
            let img = terse_core::image::Image::parse(image).unwrap();
            for b in img.blob_list() {
                assert!(held.contains(&b.id), "{}: a listed blob is not in DATA", String::from_utf8_lossy(&img.title));
            }
        }
    }
}
