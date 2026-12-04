//! programs/desktop/desktop.terse: the desktop shell (SPEC §machines), run headless
//! as `terse run --shell desktop` runs it, with the built-in programs in a
//! temporary store: windows on device 8 (places, frames, the stacking order
//! of `stack`), focus and raising, moving, minimising to icons,
//! maximising, workspaces, the window keys, menus, the style manager,
//! the desktop's own windows (Applications and Shared Files, device 8's
//! shell windows) and sessions.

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
const APPS: (u16, u16) = (518, 448);
const FILES: (u16, u16) = (122, 448);
/* The shell windows (desktop.c W_APPS, W_FILES). */
const W_APPS: u8 = 9;
const W_FILES: u8 = 10;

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
        self.dev().stack().iter().copied().filter(|&h| h <= 8 && self.dev().slot(h).state != state::NONE).collect()
    }

    /// The handles in use and the shell windows shown (with a frame), in
    /// the stacking order from the bottom.
    fn order(&self) -> Vec<u8> {
        self.dev().stack().iter().copied().filter(|&h| if h > 8 { self.win(h) != (0, 0, 0, 0) } else { self.dev().slot(h).state != state::NONE }).collect()
    }

    /// Shell window w's frame.
    fn win(&self, w: u8) -> (u16, u16, u16, u16) {
        let r = self.dev().window_frame(w);
        (r.x, r.y, r.w, r.h)
    }

    /// Row `n` of the desktop's text.
    fn line(&self, n: usize) -> String {
        self.text().lines().nth(n).unwrap_or("").to_string()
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

/// Three programs from the front panel's launchers: Simple reader, Editor (the Reader), Reader.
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
    for (row, title) in [(1, "Simple reader"), (3, "Reader"), (5, "Reader")] {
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
    // (The pointer off the launcher it last pressed: no name shows while idle.)
    let script = three() + "70 pointer 10 300 0\n100 pointer 120 20 1\n" + &drag + "160 pointer 180 50 0\n"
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

/// Applications is a window of the desktop's own (device 8's shell window
/// 9): framed and stacked among the programs' windows. Its items start
/// programs above it; a press on its title bar raises it over them; it
/// moves by its title bar, resizes by a border to any size with its grid
/// reflowed to the width, minimises to an icon and back, and closes.
#[test]
fn applications_is_a_window() {
    let script = format!(
        "2 click {} {}\n10 click 146 80\n50 click 400 38\n\
         80 pointer 400 38 1\n81 pointer 420 70 1\n82 pointer 420 70 0\n\
         90 pointer 520 200 1\n91 pointer 400 200 1\n92 pointer 400 200 0\n\
         100 click 347 72\n110 click 516 285\n120 click 385 72\n",
        APPS.0, APPS.1
    );
    let mut d = Desk::new(&script, None);
    d.run(8);
    assert_eq!(d.win(W_APPS), (90, 26, 412, 290), "a window near the top");
    assert_eq!(d.order(), [W_APPS]);
    assert_eq!(d.system.focus(), 0, "its keys are the desktop's");
    assert!(d.line(2).contains("Applications"), "{}", d.text());
    // Four across: the manual and the first three built-in programs.
    let row = d.line(6);
    assert!(row.contains("Manual") && row.contains("reader") && row.contains("sparks") && row.contains("fetch"), "{}", d.text());
    // Its first item, the manual: the reader on top of it, with the keyboard.
    d.run(42);
    assert_eq!(d.title(1), "reader");
    assert_eq!(d.order(), [W_APPS, 1]);
    assert_eq!(d.system.focus(), 1);
    // A press on its title bar where it shows raises it over the reader.
    d.run(10);
    assert_eq!(d.order(), [1, W_APPS]);
    assert_eq!(d.system.focus(), 0);
    // Moved by its title bar (the top on a row; later than a double click).
    d.run(30);
    assert_eq!(d.win(W_APPS), (110, 58, 412, 290));
    // Its right border dragged in: narrower, the same height; two across.
    d.run(10);
    assert_eq!(d.win(W_APPS), (110, 58, 290, 290), "any size");
    let (a, b) = (d.line(8), d.line(11));
    assert!(a.contains("Manual") && a.contains("reader") && !a.contains("sparks"), "{}", d.text());
    assert!(b.contains("sparks") && b.contains("fetch"), "{}", d.text());
    // Minimise: an icon at the right; the reader gets the keyboard.
    d.run(10);
    assert_eq!(d.win(W_APPS), (480, 250, 72, 70), "an icon");
    assert_eq!(d.system.focus(), 1);
    // A click on the icon brings it back, on top.
    d.run(10);
    assert_eq!(d.win(W_APPS), (110, 58, 290, 290));
    assert_eq!(d.order(), [1, W_APPS]);
    // Close.
    d.run(10);
    assert_eq!(d.win(W_APPS), (0, 0, 0, 0));
    assert_eq!(d.order(), [1]);
    assert_eq!(d.system.focus(), 1);
}

/// Shared Files is a window too (shell window 10): a sample made from it
/// shows as a folder, a click goes into the folder (its title says
/// which); a double click on its title bar maximises it, Alt+Tab goes
/// round it and the programs' windows, Alt+F4 closes it.
#[test]
fn shared_files_is_a_window() {
    let data = tempfile::tempdir().unwrap();
    let script = format!(
        "2 click {} {}\n10 click 290 110\n30 click 194 110\n\
         40 click 400 70\n41 click 400 70\n50 click {} {}\n\
         200 home tab alt\n210 home tab alt\n220 home f4 alt\n",
        FILES.0, FILES.1, READER.0, READER.1
    );
    let mut d = Desk::new(&script, Some(data.path()));
    d.run(8);
    assert_eq!(d.win(W_FILES), (138, 58, 412, 194));
    assert!(d.line(4).contains("Shared Files"), "{}", d.text());
    assert!(d.text().contains("New sample"), "{}", d.text());
    d.run(20);
    assert!(d.text().contains("diagrams/"), "{}", d.text());
    d.run(10);
    assert!(d.line(4).contains("Shared: diagrams/"), "{}", d.text());
    assert!(d.text().contains("sample.path") && d.text().contains(".. (Up)"), "{}", d.text());
    // Maximised: the desktop left of the icons.
    d.run(10);
    assert_eq!(d.win(W_FILES), (4, 10, 552, 398));
    // The reader above it; Alt+Tab to Shared Files, again to the reader.
    d.run(10);
    assert_eq!(d.order(), [W_FILES, 1]);
    // (After the message about the sample: keys go to it while it shows.)
    d.run(150);
    assert_eq!(d.order().last(), Some(&W_FILES));
    assert_eq!(d.system.focus(), 0);
    d.run(10);
    assert_eq!(d.order().last(), Some(&1));
    assert_eq!(d.system.focus(), 1);
    d.run(10);
    assert_eq!(d.system.state(1), state::NONE, "Alt+F4: the reader closed");
    assert_eq!(d.order(), [W_FILES]);
}

/// Sessions keep the desktop's own windows with the programs': their
/// places, sizes and stacking among the programs' windows, the focus and
/// the folder Shared Files shows.
#[test]
fn session_keeps_the_desktops_windows() {
    let data = tempfile::tempdir().unwrap();
    let script = format!(
        "2 click {} {}\n10 click 146 80\n50 click {} {}\n60 click 290 110\n80 click 194 110\n\
         90 pointer 548 200 1\n91 pointer 505 200 1\n92 pointer 505 200 0\n250 home\n251 press s\n",
        APPS.0, APPS.1, FILES.0, FILES.1
    );
    let mut d = Desk::new(&script, Some(data.path()));
    d.run(280);
    assert!(d.text().contains("Session saved"), "{}", d.text());
    let (apps, files) = (d.win(W_APPS), d.win(W_FILES));
    assert_eq!(files, (138, 58, 367, 194), "resized by its right border");
    assert_eq!(d.order(), [W_APPS, 1, W_FILES]);
    let mut d = Desk::new("", Some(data.path()));
    d.run(10);
    assert!(d.text().contains("Restore your last session (3 windows)?"), "{}", d.text());
    let mut d = Desk::new("10 press enter\n", Some(data.path()));
    d.run(60);
    assert_eq!(d.order(), [W_APPS, 1, W_FILES]);
    assert_eq!((d.win(W_APPS), d.win(W_FILES)), (apps, files));
    assert_eq!(d.title(1), "reader");
    assert_eq!(d.system.focus(), 0, "Shared Files has the keyboard");
    assert!(d.line(4).contains("Shared: diagrams/"), "{}", d.text());
    assert!(d.text().contains("sample.path"), "{}", d.text());
}

/* --- Hover ----------------------------------------------------------------- */

/// Terminal colours the desktop sets (desktop.c C_INK, C_ACTIVE_INK).
const INK: u8 = 17;
const ACTIVE_INK: u8 = 20;

impl Desk {
    /// The desktop's 3D list, as commands.
    fn list(&self) -> Vec<terse_core::vector3::Command> {
        terse_core::vector3::decode(self.system.shell().vector3().unwrap().list()).collect()
    }

    fn generation(&self) -> u64 {
        self.system.shell().vector3().unwrap().generation()
    }

    /// The ink of the cell at `col` on `row`.
    fn ink(&self, col: usize, row: usize) -> u8 {
        self.system.shell().terminal().unwrap().cell(col, row).fg
    }

    /// The column where `word` starts on `row`.
    fn col_of(&self, row: usize, word: &str) -> usize {
        let line = self.line(row);
        let at = line.find(word).unwrap_or_else(|| panic!("{word:?} not on row {row}: {}", self.text()));
        line[..at].chars().count()
    }

    /// The ink of `word` on `row`.
    fn ink_of(&self, row: usize, word: &str) -> u8 {
        self.ink(self.col_of(row, word), row)
    }

    /// The most a frame from `a` to `b` cost.
    fn worst(&self, a: usize, b: usize) -> u64 {
        *self.units[a..b].iter().max().unwrap()
    }
}

/// What `list` draws after what it shares with `base` at the start, on
/// the glass: the bounding box (x0, y0, x1, y1) of its points, or None.
fn tail_box(base: &[terse_core::vector3::Command], list: &[terse_core::vector3::Command]) -> Option<(f64, f64, f64, f64)> {
    use terse_core::vector3::{Command, to_glass};
    let same = base.iter().zip(list).take_while(|(a, b)| a == b).count();
    let mut b: Option<(f64, f64, f64, f64)> = None;
    let mut add = |p: &[i16; 3]| {
        let (x, y) = to_glass([p[0] as f64 / 16.0, p[1] as f64 / 16.0, p[2] as f64 / 16.0], (320.0, 240.0));
        b = Some(b.map_or((x, y, x, y), |(x0, y0, x1, y1)| (x0.min(x), y0.min(y), x1.max(x), y1.max(y))));
    };
    for c in &list[same..] {
        match c {
            Command::Move(p) | Command::Line(p) => add(p),
            Command::Face(n, ps) => ps[..*n as usize].iter().for_each(&mut add),
            _ => {}
        }
    }
    b
}

/// Box `b` lies in the rectangle (x, y, w, h), give or take `slack`.
fn within(b: Option<(f64, f64, f64, f64)>, r: (f64, f64, f64, f64), slack: f64) -> bool {
    b.is_some_and(|(x0, y0, x1, y1)| x0 >= r.0 - slack && y0 >= r.1 - slack && x1 <= r.0 + r.2 + slack && y1 <= r.1 + r.3 + slack)
}

/// Pointer moves over the front panel light what is under the pointer (a
/// launcher, a workspace button, a drawer's tab, the clock): the last
/// part of the 3D list, the rest of it kept as it was; the one left is put
/// out. A while on a launcher shows its name under it. A move to the
/// backdrop leaves the list as it was, nothing lit, no name. Each change
/// costs a small part of what dragging a window does (budget_per_frame),
/// and with the pointer still nothing is drawn.
#[test]
fn hover_on_the_front_panel() {
    let script = "20 pointer 214 448 0\n30 pointer 426 448 0\n40 pointer 362 427 0\n50 pointer 518 416 0\n\
                  60 pointer 28 440 0\n70 pointer 214 448 0\n130 pointer 300 200 0\n";
    let mut d = Desk::new(script, None);
    d.run(18);
    let base = d.list();
    let launcher = |x: f64| (x, 424.0, 44.0, 50.0);
    let steps: [(usize, &str, (f64, f64, f64, f64)); 6] = [
        (20, "Simple reader", launcher(192.0)),
        (30, "Reader", launcher(404.0)),
        (40, "workspace Two", (324.0, 414.0, 76.0, 26.0)),
        (50, "the programs' drawer tab", (500.0, 412.0, 36.0, 10.0)),
        (60, "the clock", (6.0, 418.0, 44.0, 56.0)),
        (70, "Simple reader again", launcher(192.0)),
    ];
    let mut worst = 0;
    for (frame, what, r) in steps {
        d.run((frame + 3 - d.units.len()) as u32);
        let list = d.list();
        assert!(list.starts_with(&base), "{what}: the list before the highlights is kept");
        assert!(within(tail_box(&base, &list), r, 3.0), "{what}: lit at {:?}, not in {r:?}", tail_box(&base, &list));
        worst = worst.max(d.worst(frame - 2, frame + 3));
    }
    eprintln!("desktop budget: hovering across the panel: {worst} units ({:.1}%)", common::pct(worst));
    assert!(worst < 10_000, "a change of hover costs {worst}");
    // Still on the Simple reader launcher: its name shows under it after a while;
    // then nothing is drawn.
    assert!(!d.line(29).contains("Simple reader"), "{}", d.text());
    d.run(40);
    assert!(d.line(29).contains("Simple reader"), "the tip: {}", d.text());
    let g = d.generation();
    d.run(15);
    assert_eq!(d.generation(), g, "the pointer still: nothing drawn");
    assert!(d.worst(110, 128) < 6_000, "idle while hovering: {}", d.worst(110, 128));
    // Off the panel: nothing lit, the name gone.
    d.run(5);
    assert_eq!(d.list(), base);
    assert!(!d.line(29).contains("Simple reader"), "{}", d.text());
}

/// In a drawer the item under the pointer is chosen and lit in the
/// selection colour, and the one it left is not. Only the highlights and
/// those two rows' text are drawn again: a small part of opening it.
#[test]
fn hover_in_a_drawer() {
    let open = format!("2 click {} {}\n", PROG_TAB.0, PROG_TAB.1);
    let mut d = Desk::new(&open, None);
    d.run(10);
    let m = d.text().lines().position(|l| l.contains("Manual")).unwrap();
    let col = d.col_of(m, "Manual");
    let (a, b) = (m + 1, m + 3);
    let x = col * 8 + 4;
    let script = format!("{open}20 pointer {x} {}\n30 pointer {x} {}\n", a * 16 + 8, b * 16 + 8);
    let mut d = Desk::new(&script, None);
    d.run(18);
    assert_eq!((d.ink(col, m), d.ink(col, a)), (ACTIVE_INK, INK), "the first item chosen: {}", d.text());
    d.run(5);
    assert_eq!((d.ink(col, m), d.ink(col, a)), (INK, ACTIVE_INK), "{}", d.text());
    d.run(10);
    assert_eq!((d.ink(col, a), d.ink(col, b)), (INK, ACTIVE_INK), "{}", d.text());
    let opening = d.worst(2, 5);
    let hover = d.worst(18, 33);
    eprintln!("desktop budget: hovering in a drawer: {hover} units ({:.1}%), opening it {opening}", common::pct(hover));
    assert!(hover < 10_000 && hover * 4 < opening, "hover {hover}, opening {opening}");
}

/// Applications: with the keyboard its selection follows the pointer; as
/// a window without it (a press on the backdrop gave the keyboard to the
/// desktop) the item under the pointer is lit in the selection colour,
/// and put out when the pointer leaves. A title bar's button is lit under
/// the pointer, a desktop icon outlined.
#[test]
fn hover_in_applications_and_on_windows() {
    let script = format!(
        "2 click {} {}\n20 pointer 240 80 0\n30 pointer 146 80 0\n40 click 600 300\n\
         50 pointer 240 80 0\n60 pointer 600 300 0\n",
        APPS.0, APPS.1
    );
    let mut d = Desk::new(&script, None);
    d.run(18);
    assert_eq!((d.ink_of(6, "Manual"), d.ink_of(6, "reader")), (ACTIVE_INK, INK), "{}", d.text());
    d.run(5);
    assert_eq!((d.ink_of(6, "Manual"), d.ink_of(6, "reader")), (INK, ACTIVE_INK), "{}", d.text());
    d.run(10);
    assert_eq!((d.ink_of(6, "Manual"), d.ink_of(6, "reader")), (ACTIVE_INK, INK));
    let with_keys = d.worst(18, 33);
    d.run(10);
    assert_eq!(d.ink_of(6, "Manual"), INK, "the keyboard went to the desktop");
    let base = d.list();
    d.run(10);
    assert_eq!(d.ink_of(6, "reader"), ACTIVE_INK);
    assert!(d.list().starts_with(&base), "only the highlight added");
    d.run(10);
    assert_eq!(d.ink_of(6, "reader"), INK, "put out");
    assert_eq!(d.list(), base);
    let without = d.worst(48, 63);
    // Under a program's window (its first item started the reader, which
    // has the keyboard): an item the reader does not cover is lit alone.
    let script = format!("2 click {} {}\n10 click 146 80\n60 pointer 430 80 0\n70 pointer 600 300 0\n", APPS.0, APPS.1);
    let mut d = Desk::new(&script, None);
    d.run(58);
    assert_eq!(d.order(), [W_APPS, 1]);
    assert_eq!(d.ink_of(6, "fetch"), INK);
    d.run(5);
    assert_eq!(d.ink_of(6, "fetch"), ACTIVE_INK, "{}", d.text());
    let under = d.worst(58, 63);
    d.run(10);
    assert_eq!(d.ink_of(6, "fetch"), INK);
    eprintln!("desktop budget: hovering in Applications: {with_keys} units with the keyboard, {without} without, {under} under the reader");
    assert!(with_keys < 12_000 && without < 12_000 && under < 12_000, "{with_keys} {without} {under}");

    // Three windows: the top one's close button lit; then, minimised, its
    // icon outlined.
    let (cx, cy) = (96 + 328 - 4 - 1 - 19 + 9, 74 + 4 + 1 + 9);
    let mx = 96 + 328 - 4 - 1 - 19 * 3 + 9;
    let script = three() + &format!("100 pointer 10 300 0\n110 pointer {cx} {cy} 0\n120 click {mx} {cy}\n130 pointer 590 235 0\n");
    let mut d = Desk::new(&script, None);
    d.run(108);
    let base = d.list();
    d.run(5);
    let list = d.list();
    assert!(list.starts_with(&base));
    assert!(within(tail_box(&base, &list), ((cx - 9) as f64, (cy - 9) as f64, 18.0, 18.0), 2.0), "{:?}", tail_box(&base, &list));
    d.run(14);
    assert_eq!(d.frame(3), (560, 170, 72, 70), "an icon");
    let base = d.list();
    d.run(6);
    let list = d.list();
    assert!(within(tail_box(&base, &list), (560.0, 170.0, 72.0, 70.0), 4.0), "{:?}", tail_box(&base, &list));
}
