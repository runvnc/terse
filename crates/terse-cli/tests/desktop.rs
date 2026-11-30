//! programs/desktop/desktop.terse: the desktop shell (SPEC §machines), run headless
//! as `terse run --shell desktop` runs it, with the built-in programs in a
//! temporary store: windows on device 8 (places, frames, the stacking order
//! of `stack`), focus and raising, moving, minimising to icons,
//! maximising, workspaces, the window keys, menus, the style manager and
//! sessions.

mod common;

use terse_core::machines::state;
use terse_core::{Image, Machine, ProgramId, Script, System};
use terse_net::{BlobStore, Consent, ContentService, HeadlessSystem, Node, builtin};

const DESKTOP: &[u8] = include_bytes!("../../../programs/desktop/desktop.terse");

/// Where the launchers and the workspace buttons are (desktop.c).
const READER: (u16, u16) = (214, 448);
const SOFT_READER: (u16, u16) = (426, 448);
const EDITOR: (u16, u16) = (168, 448);
const STYLE: (u16, u16) = (472, 448);
const PROG_TAB: (u16, u16) = (518, 416);
const WS_ONE: (u16, u16) = (282, 427);
const WS_TWO: (u16, u16) = (362, 427);

struct Desk {
    system: System,
    headless: HeadlessSystem,
    _store: tempfile::TempDir,
    _data: Option<tempfile::TempDir>,
    units: Vec<u64>,
}

impl Desk {
    fn new(script: &str, data: Option<&std::path::Path>) -> Self {
        let store = tempfile::tempdir().unwrap();
        let mut node = Node::new(BlobStore::open(store.path(), None).unwrap(), None);
        let own = data.is_none().then(|| tempfile::tempdir().unwrap());
        let dir = data.map_or_else(|| own.as_ref().unwrap().path().to_path_buf(), |d| d.to_path_buf());
        node.set_records(terse_net::Records::in_data_dir(&dir));
        node.set_snapshots(terse_net::Snapshots::in_data_dir(&dir));
        let ids = builtin::install(node.store(), &[]).unwrap();
        let shell = Image::parse(DESKTOP).unwrap();
        let content = ContentService::start_with_consent(node, Consent::Deny);
        let mut system = System::new(&shell, true, ids);
        system.set_shell_identity(Some(ProgramId { publisher: [0; 32], name: shell.title.clone() }));
        terse_net::snapshots::load_table(&mut system, &dir);
        let headless = HeadlessSystem::new(Some(content), Script::parse(script).unwrap());
        Desk { system, headless, _store: store, _data: own, units: Vec::new() }
    }

    fn run(&mut self, frames: u32) {
        for _ in 0..frames {
            let r = self.headless.frame(&mut self.system);
            self.units.push(r.shell.expect("the shell runs").used);
            assert!(self.system.shell().stopped().is_none(), "{:?}", self.system.shell().stopped());
        }
    }

    fn dev(&self) -> &terse_core::machines::Machines {
        self.system.shell().machines().unwrap()
    }

    fn rect(&self, h: u8) -> (u16, u16, u16, u16) {
        let r = self.dev().slot(h).rect;
        (r.x, r.y, r.w, r.h)
    }

    fn frame(&self, h: u8) -> (u16, u16, u16, u16) {
        let r = self.dev().slot(h).frame;
        (r.x, r.y, r.w, r.h)
    }

    /// The handles in use, in the stacking order from the bottom.
    fn stack(&self) -> Vec<u8> {
        self.dev().stack().iter().copied().filter(|&h| self.dev().slot(h).state != state::NONE).collect()
    }

    fn title(&self, h: u8) -> String {
        self.system.child(h).map_or(String::new(), |c| c.title.clone())
    }

    /// The desktop's own text (its terminal).
    fn text(&self) -> String {
        self.system.shell().terminal().unwrap().text()
    }

    fn machine(&self, h: u8) -> &Machine {
        self.system.child(h).and_then(|c| c.machine.as_ref()).unwrap()
    }
}

/// Three programs from the front panel's launchers: Reader, Editor (Soft reader), Soft reader.
fn three() -> String {
    format!("2 click {} {}\n30 click {} {}\n60 click {} {}\n", READER.0, READER.1, EDITOR.0, EDITOR.1, SOFT_READER.0, SOFT_READER.1)
}

#[test]
fn desktop_image_is_up_to_date() {
    common::check_up_to_date_with_hints(DESKTOP, &["desktop/desktop.c"], true, "desktop", 20, &[(2, 0), (3, 0), (4, 0), (8, 0), (9, 0), (10, 0x80)], &[("screen", "1024x768")]);
}

#[test]
fn desktop_is_the_default_shell() {
    assert_eq!(builtin::SHELL, DESKTOP, "the shell built into the hosts");
    assert_eq!(builtin::shell_named("tiles"), Some(builtin::TILES));
    assert_eq!(builtin::shell_named("desktop"), Some(DESKTOP));
}

/// The desktop holds the ID of the manual's current index (its Manual
/// launcher): a change of the manual without a rebuild fails here.
#[test]
fn desktop_knows_the_manual_index() {
    let id = terse_net::blob_id(builtin::MANUAL[0].2);
    let rom = &Image::parse(DESKTOP).unwrap().rom;
    assert!(rom.windows(32).any(|w| w == id), "programs/desktop/desktop.terse is stale: run programs/desktop/build.sh");
}

/// At start: the front panel, no windows, the keyboard the desktop's, and
/// little work per frame once drawn.
#[test]
fn empty_desktop() {
    let mut d = Desk::new("", None);
    d.run(30);
    assert_eq!(d.system.focus(), 0);
    assert_eq!(d.system.children().count(), 0);
    let text = d.text();
    for w in ["One", "Two", "Three", "Four"] {
        assert!(text.contains(w), "{text}");
    }
    // Drawn once, then idle: a frame's work is the polling of the
    // machines' records.
    let idle = d.units[20..].iter().max().unwrap();
    assert!(*idle < 6_000, "idle frames cost {idle}");
}

/// Launchers start programs in cascaded windows: each new window on top
/// with the keyboard; places are 4:3 pictures inside frames; a click on a
/// lower window raises it and gives it the keyboard.
#[test]
fn windows_stack_and_raise() {
    let script = three() + "100 click 40 150\n";
    let mut d = Desk::new(&script, None);
    d.run(99);
    assert_eq!((d.title(1), d.title(2), d.title(3)), ("reader".into(), "soft-reader".into(), "soft-reader".into()));
    assert!((1..=3).all(|h| d.system.state(h) == state::RUNNING));
    assert_eq!(d.stack(), [1, 2, 3], "the newest on top");
    assert_eq!(d.system.focus(), 3);
    assert_eq!((d.rect(1), d.frame(1)), ((28, 34, 320, 240), (24, 10, 328, 268)));
    assert_eq!((d.rect(2), d.frame(2)), ((64, 66, 320, 240), (60, 42, 328, 268)));
    assert_eq!((d.rect(3), d.frame(3)), ((100, 98, 320, 240), (96, 74, 328, 268)));
    // The titles on the title bars, each on its own row.
    for (row, title) in [(1, "reader"), (3, "soft-reader"), (5, "soft-reader")] {
        assert!(d.text().lines().nth(row).unwrap().contains(title), "{}", d.text());
    }
    // A click on what shows of the reader's picture raises it.
    d.run(3);
    assert_eq!(d.stack(), [2, 3, 1]);
    assert_eq!(d.system.focus(), 1);
    assert!(d.text().lines().nth(1).unwrap().contains("reader"), "{}", d.text());
}

/// Dragging a title bar moves the window (up and down a row at a time),
/// over the other windows' pictures (the desktop keeps the pointer); the
/// minimise button makes it an icon showing its picture small; a click on
/// the icon brings it back.
#[test]
fn move_minimise_restore() {
    let script = three() + "100 pointer 120 20 1\n101 pointer 150 45 1\n102 pointer 170 70 1\n103 pointer 170 70 0\n";
    let mut d = Desk::new(&script, None);
    d.run(101);
    assert_eq!(d.stack(), [2, 3, 1], "a press on its title bar raises it");
    d.run(4);
    // From (24, 10) by (50, 50): the frame's top on a row, 16r - 6.
    assert_eq!(d.frame(1), (74, 58, 328, 268));
    assert_eq!(d.rect(1), (78, 82, 320, 240));
    // Minimise: the button at the right of its title bar, third from the end.
    let (x, y) = (74 + 328 - 4 - 1 - 19 * 3 + 9, 58 + 4 + 1 + 9);
    let mut d = Desk::new(&(script + &format!("120 click {x} {y}\n")), None);
    d.run(122);
    assert_eq!(d.frame(1), (560, 10, 72, 70), "an icon at the top right");
    assert_eq!(d.rect(1), (564, 14, 64, 48), "its live picture");
    assert_eq!(d.system.state(1), state::RUNNING);
    assert_eq!(d.system.focus(), 3, "the top window gets the keyboard");
    let mut d = Desk::new(&(three() + &format!("100 pointer 120 20 1\n101 pointer 170 70 1\n102 pointer 170 70 0\n120 click {x} {y}\n130 click 600 70\n")), None);
    d.run(132);
    assert_eq!(d.frame(1), (74, 58, 328, 268), "restored where it was");
    assert_eq!(d.system.focus(), 1);
}

/// Workspaces: a window belongs to one; switching hides the others (no
/// picture, no frame) and gives the keyboard to the top window there.
#[test]
fn workspaces() {
    let script = three() + &format!("100 click {} {}\n110 click {} {}\n140 click {} {}\n", WS_TWO.0, WS_TWO.1, READER.0, READER.1, WS_ONE.0, WS_ONE.1);
    let mut d = Desk::new(&script, None);
    d.run(102);
    assert!((1..=3).all(|h| d.rect(h) == (0, 0, 0, 0) && d.frame(h) == (0, 0, 0, 0)));
    assert_eq!(d.system.focus(), 0);
    d.run(30);
    assert_eq!(d.title(4), "reader");
    assert_eq!(d.frame(4), (132, 106, 328, 268), "a new window on workspace Two, cascaded");
    d.run(10);
    assert_eq!(d.rect(4), (0, 0, 0, 0), "back on One");
    assert_eq!(d.stack().last(), Some(&3));
    assert_eq!(d.system.focus(), 3);
}

/// The window keys (the home event carries them): Alt+Tab goes round the
/// windows, Alt+F4 closes the top one, Ctrl+Alt+Right goes to the next
/// workspace.
#[test]
fn window_keys() {
    let script = three() + "100 home tab alt\n105 home tab alt\n110 home f4 alt\n120 home right ctrl alt\n";
    let mut d = Desk::new(&script, None);
    d.run(102);
    assert_eq!(d.system.focus(), 2);
    assert_eq!(d.stack().last(), Some(&2));
    d.run(5);
    assert_eq!(d.system.focus(), 1);
    d.run(5);
    assert_eq!(d.system.state(1), state::NONE, "closed");
    assert_ne!(d.system.focus(), 1);
    d.run(12);
    assert_eq!(d.rect(2), (0, 0, 0, 0), "workspace Two");
}

/// A double click on a title bar maximises the window (the largest 4:3
/// window above the panel) and another restores it; the window menu
/// sends a window to another workspace; the close button stops it.
#[test]
fn maximise_menu_close() {
    let script = three() + "100 click 250 82\n101 click 250 82\n";
    let mut d = Desk::new(&script, None);
    d.run(103);
    assert_eq!(d.frame(3), (56, 10, 500, 397), "maximised, left of the icons");
    assert_eq!(d.rect(3), (60, 34, 492, 369));
    let mut d = Desk::new(&(script + "110 click 250 15\n111 click 250 15\n"), None);
    d.run(113);
    assert_eq!(d.frame(3), (96, 74, 328, 268), "restored");
    // The menu: its first item under the button, "To workspace Two" the sixth.
    let (mx, my) = (96 + 4 + 1 + 9, 74 + 4 + 1 + 9);
    let menu_row = (my + 9 + 15) / 16 + 1;
    let item = |n: u16| (mx + 20, (menu_row + n) * 16 + 8);
    let (ix, iy) = item(5);
    let mut d = Desk::new(&(three() + &format!("100 click {mx} {my}\n105 click {ix} {iy}\n")), None);
    d.run(102);
    assert!(d.text().contains("To workspace Two"), "{}", d.text());
    assert_ne!(d.dev().shell_frame().w, 0, "the menu over every picture");
    d.run(5);
    assert_eq!(d.rect(3), (0, 0, 0, 0), "sent away");
    assert_eq!(d.dev().shell_frame().w, 0);
    assert_eq!(d.system.focus(), 2);
    // Close: the last title button.
    let (cx, cy) = (96 + 328 - 4 - 1 - 19 + 9, 74 + 4 + 1 + 9);
    let mut d = Desk::new(&(three() + &format!("100 click {cx} {cy}\n")), None);
    d.run(103);
    assert_eq!(d.system.state(3), state::NONE);
    assert_eq!(d.system.focus(), 2);
}

/// The style manager (the last launcher): a palette and a backdrop are
/// applied at once and kept in the record "style" for the next run.
#[test]
fn style_manager_keeps_the_choice() {
    let data = tempfile::tempdir().unwrap();
    // Opened by its launcher: Colour, the 8 palettes, Backdrop, 5 patterns.
    let mut d = Desk::new(&format!("2 click {} {}\n", STYLE.0, STYLE.1), Some(data.path()));
    d.run(6);
    let text = d.text();
    assert!(text.contains("Style Manager") && text.contains("Crimson") && text.contains("Bricks"), "{text}");
    let row = |name: &str| text.lines().position(|l| l.contains(name)).unwrap() as u16;
    let (crimson, bricks) = (row("Crimson"), row("Bricks"));
    let script = format!("2 click {} {}\n10 click 260 {}\n20 click 260 {}\n30 press escape\n", STYLE.0, STYLE.1, crimson * 16 + 8, bricks * 16 + 8);
    let mut d = Desk::new(&script, Some(data.path()));
    d.run(40);
    let records = terse_net::Records::in_data_dir(data.path());
    let owner = terse_net::Owner::Program { publisher: [0; 32], name: b"desktop".to_vec() };
    assert_eq!(records.load(&owner, b"style").unwrap(), Some(vec![3, 4]), "Crimson, Bricks");
}

/// Sessions: S (after the home key) keeps every window as a snapshot and
/// the windows' places in the record "session"; the next run asks, and
/// Restore brings them back where they were, the same stacking and focus.
#[test]
fn session_save_and_restore() {
    let data = tempfile::tempdir().unwrap();
    let script = three() + "100 pointer 120 20 1\n101 pointer 170 70 1\n102 pointer 170 70 0\n110 home\n111 press s\n";
    let mut d = Desk::new(&script, Some(data.path()));
    d.run(140);
    assert!(d.text().contains("Session saved"), "{}", d.text());
    let mut d = Desk::new("", Some(data.path()));
    d.run(10);
    assert!(d.text().contains("Restore your last session (3 programs)?"), "{}", d.text());
    let mut d = Desk::new("10 press enter\n", Some(data.path()));
    d.run(60);
    assert_eq!(d.stack(), [1, 2, 3]);
    assert_eq!((d.title(1), d.title(2), d.title(3)), ("soft-reader".into(), "soft-reader".into(), "reader".into()));
    assert_eq!(d.frame(3), (74, 58, 328, 268), "the reader where it was moved");
    assert_eq!(d.system.focus(), 3);
    assert!(d.machine(3).stopped().is_none());
}

/// The desktop's own work per frame (budget 125,000 units): idle, dragging
/// a window (every frame a new place), switching workspace, opening a
/// drawer and the style manager. Printed for the README's table.
#[test]
fn budget_per_frame() {
    let mut drag = String::new();
    for i in 1..60 {
        drag += &format!("{} pointer {} {} 1\n", 100 + i, 120 + i, 20 + (i % 30));
    }
    let script = three() + "100 pointer 120 20 1\n" + &drag + "160 pointer 180 50 0\n"
        + &format!("200 click {} {}\n220 click {} {}\n240 click {} {}\n260 press escape\n280 click {} {}\n300 press escape\n", WS_TWO.0, WS_TWO.1, WS_ONE.0, WS_ONE.1, PROG_TAB.0, PROG_TAB.1, STYLE.0, STYLE.1);
    let mut d = Desk::new(&script, None);
    d.run(320);
    let worst = |a: usize, b: usize| *d.units[a..b].iter().max().unwrap();
    let rows = [
        ("idle, three windows", worst(80, 100)),
        ("dragging a window", worst(101, 160)),
        ("switching workspace", worst(200, 202).max(worst(220, 222))),
        ("opening a drawer", worst(240, 242)),
        ("closing it", worst(260, 262)),
        ("opening the style manager", worst(280, 282)),
    ];
    for (what, u) in rows {
        eprintln!("desktop budget: {what}: {u} units ({:.1}%)", common::pct(u));
        assert!(u < 100_000, "{what}: {u} units");
    }
    assert!(worst(80, 100) < 6_000, "idle");
}
