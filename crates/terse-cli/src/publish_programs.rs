//! `terse feed publish-programs <list> [--key <identity.key>] [--dry-run]`:
//! publishes the programs a list names as program entries of the
//! identity's feed (NETWORK.md 4.2), each with an attachment entry for
//! every blob its image lists, so that relays keep them with it. This is
//! how the project's program feed is made (NETWORK.md 4.4, "The program
//! feed"; `programs/published`, `scripts/publish-programs`).
//!
//! It is idempotent: it first follows the feed on the relays until caught
//! up, then publishes a program only if the feed's current version of
//! that name is another image, and an attachment only if the feed has none
//! for that blob and image. A second run with nothing changed publishes
//! nothing.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use terse_net::account::{self, now};
use terse_net::entry::KIND_ATTACHMENT;
use terse_net::identity::Identity;
use terse_net::{BlobId, Done, blob_id, to_hex};

use crate::{Args, relay_urls};

/// One program to publish: its image, name and the blobs it lists.
pub struct Program {
    pub name: String,
    pub image: Vec<u8>,
    pub blobs: Vec<Vec<u8>>,
}

/// The programs `list` names: one image path a line, relative to the
/// list's directory's parent (the repository root for
/// `programs/published`), or absolute, then any files of blobs the program
/// gets by ID without listing them; `#` starts a comment. Each image's
/// listed blobs (SPEC §image.blobs) are found among the files under the
/// image's directory, by their ID.
pub fn read_list(list: &Path) -> Result<Vec<Program>, String> {
    let text = std::fs::read_to_string(list).map_err(|e| format!("{}: {e}", list.display()))?;
    let root = list.parent().and_then(Path::parent).unwrap_or(Path::new("."));
    let root = if root.as_os_str().is_empty() { Path::new(".") } else { root };
    let mut out: Vec<Program> = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut words = line.split_whitespace();
        let path = root.join(words.next().unwrap_or_default());
        let extra: Vec<PathBuf> = words.map(|w| root.join(w)).collect();
        let image = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let parsed = terse_core::Image::parse(&image).map_err(|e| format!("{}: not a Terse32 image: {e}", path.display()))?;
        let name = String::from_utf8(parsed.title.clone()).map_err(|_| format!("{}: the title is not UTF-8", path.display()))?;
        if !terse_net::profile::valid_name(&name) {
            return Err(format!("{}: the title \"{name}\" is not a valid program name", path.display()));
        }
        if out.iter().any(|p| p.name == name) {
            return Err(format!("{}: a second program named {name}", path.display()));
        }
        let mut files = Vec::new();
        files_under(path.parent().unwrap_or(Path::new(".")), &mut files);
        let mut blobs = Vec::new();
        for b in parsed.blob_list() {
            let found = files.iter().find_map(|f| {
                let meta = std::fs::metadata(f).ok()?;
                if meta.len() != b.size as u64 {
                    return None;
                }
                let bytes = std::fs::read(f).ok()?;
                (blob_id(&bytes) == b.id).then_some(bytes)
            });
            match found {
                Some(bytes) => blobs.push(bytes),
                None => {
                    return Err(format!(
                        "{} lists the blob {} ({} bytes), which no file under its directory holds",
                        path.display(),
                        to_hex(&b.id),
                        b.size
                    ));
                }
            }
        }
        // Blobs the program gets by ID without listing them (fetch's
        // message): attached the same way, so that relays keep them.
        for f in &extra {
            let bytes = std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))?;
            if !blobs.iter().any(|b| *b == bytes) {
                blobs.push(bytes);
            }
        }
        out.push(Program { name, image, blobs });
    }
    Ok(out)
}

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            files_under(&p, out);
        } else {
            out.push(p);
        }
    }
}

pub fn run(rest: &[String]) -> Result<ExitCode, String> {
    let args = Args::parse(rest, &["--dry-run"])?;
    args.check_known(&["--config", "--relay", "--relay-authority", "--store", "--key", "--dry-run"])?;
    let [list] = args.positional.as_slice() else {
        return Err("usage: terse feed publish-programs <list> --relay <url> [--key <identity.key>] [--store <dir>] [--dry-run]".into());
    };
    let programs = read_list(Path::new(list))?;
    let identity = match args.get("--key") {
        Some(k) => Identity::load(Path::new(k))?,
        None => crate::feed::load_identity(&args)?,
    };
    let feed = identity.feed_key();
    if args.all("--relay").next().is_none() {
        return Err("give the relays to publish to with --relay".into());
    }
    let relays = relay_urls(&args, false)?;
    let mut node = crate::open_node(&args, &relays)?;
    // NETWORK 4.3: the feed as the relays hold it, so that the next seq is
    // past theirs and only what changed is published.
    account::follow_once(&mut node, feed, None)?;
    let held = node.feed_store().entries(&feed).map_err(|e| e.to_string())?;
    let attached = |blob: &BlobId, of: &BlobId| {
        held.iter().any(|s| s.entry.kind == KIND_ATTACHMENT && s.entry.blob == *blob && s.entry.reply_to == *of)
    };
    println!("feed {} on {}", to_hex(&feed), relays.join(", "));
    node.set_identity(identity);
    let dry = args.has("--dry-run");
    let (mut published, mut attachments) = (0, 0);
    for p in &programs {
        let id = blob_id(&p.image);
        let current = node.current_program(&feed, p.name.as_bytes()).map(|e| e.blob);
        if current == Some(id) {
            println!("{}: unchanged ({})", p.name, to_hex(&id));
        } else if dry {
            println!("{}: would publish {} ({} bytes)", p.name, to_hex(&id), p.image.len());
        } else {
            let done = node.publish_program(&p.image, &p.name, now());
            crate::say_delivery(&mut node);
            match done {
                Done::Published { seq, .. } => println!("{}: seq {seq} program {} ({} bytes)", p.name, to_hex(&id), p.image.len()),
                Done::Refused => return Err(format!("{}: every relay refused the entry (each one's reason is above)", p.name)),
                _ => return Err(format!("{}: publish failed (store error, or no relay accepted it)", p.name)),
            }
            published += 1;
        }
        for bytes in &p.blobs {
            let b = blob_id(bytes);
            if current == Some(id) && attached(&b, &id) {
                continue;
            }
            if dry {
                println!("{}: would attach {} ({} bytes)", p.name, to_hex(&b), bytes.len());
                continue;
            }
            let done = node.publish_attachment(bytes, id, now());
            crate::say_delivery(&mut node);
            match done {
                Done::Published { seq, .. } => println!("{}: seq {seq} attachment {}", p.name, to_hex(&b)),
                _ => return Err(format!("{}: the blob {} it lists was not published", p.name, to_hex(&b))),
            }
            attachments += 1;
        }
    }
    if dry {
        println!("dry run: nothing published");
    } else {
        println!("{published} programs and {attachments} attachments published, {} programs in the list", programs.len());
    }
    Ok(ExitCode::SUCCESS)
}
