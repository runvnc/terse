//! `terse-host --help`: the usage forms, then one entry per option or
//! topic (a heading line, its description indented and wrapped, a blank
//! line between entries), in colour only on a terminal that wants it.

use std::io::IsTerminal;

/// The forms of the command line.
const FORMS: &str = "\
terse-host [<image|id|link> | --shell <image|id|desktop|tiles>] [--builtin <image|id>]... [--demo] [--relay ws://...|none]...
           [--no-feed-relays] [--no-prefetch] [--no-program-download] [--consent ask|allow|deny] [--store <dir>]
           [--config <dir>] [--data <dir>] [--no-trails] [--force-phosphor] [--size <W>x<H>] [--log-connections]
           [--parallax off|pointer|always] [--eye <dx>,<dy>] [--panels perspective|flat|auto] [--volume <0-100>] [--mute]
terse-host [<image|id> | --shell [<image|id>]] --screenshot <out.png> --frames <N> [--size <W>x<H>] [--eye <dx>,<dy>]
           [--events <file>] [--demo] [--consent ask|allow|deny] [--relay ws://...] [--store <dir>]
           [--config <dir>] [--data <dir>] [--no-trails] [--force-phosphor]
           [--builtin <image|id>]...
terse-host --selftest <image|id> | --selftest --shell [<image|id>] [--frames <N>] [--events <file>] [--csv <file>]
           [--size <W>x<H>] [--consent allow|deny] [--no-trails] [--force-phosphor]
           [--store <dir>] [--config <dir>] [--data <dir>] [--builtin <image|id>]...
terse-host --bench-render [<image|id> | --shell [<image|id>]] --frames <N> [--warmup <N>] [--size <W>x<H>]
           [--events <file>] [--renderer gpu|software] [--threads <n>] [--sweep-eye] [--consent allow|deny] [...]
terse-host [<image|id> | --shell [<image|id>]] --drive <script|fifo|-> [--size <W>x<H>] [--renderer gpu|software]
           [--consent ask|allow|deny] [--relay ws://...] [--store <dir>] [--config <dir>] [--data <dir>] [...]
terse-host --sound-check <image|id> [--frames <N>] [--events <file>] [--store <dir>] [--config <dir>] [--data <dir>]
terse-host --version | --hardware-check | --help";

/// What a heading names: an option (or several), or a topic (an
/// environment variable, a part of the host).
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Option,
    Topic,
}
use Kind::*;

/// The entries: heading, kind, description.
const ENTRIES: &[(&str, Kind, &str)] = &[
    (
        "--perf-log <dir>|off, --perf-rule on|off",
        Option,
        "Every form takes --perf-log <dir>|off: where the performance record goes (RECORD.md; default: <data>/perf \
         for a window, none otherwise; it never leaves this computer), and --perf-rule on|off: whether the rule \
         acts (PERFORMANCE.md R15; default on in a window, off for --selftest): the look is shed first; a machine \
         that keeps making frames late is saved at 3 late frames within 60 and saved and stopped (halted) at 10 \
         within 300 (a machine alone: exit status 4); the host's own drawing is warned about and, with nothing \
         left to shed, recorded as not keeping up.",
    ),
    ("--version", Option, "--version prints the host's name, version and build identifier, then its fonts and what it can play sound through."),
    (
        "--hardware-check",
        Option,
        "--hardware-check times the drawing of the worst legal frames (PERFORMANCE.md R16) and opens and closes the \
         sound output, saying what it plays through or why there is none.",
    ),
    ("--help, -h", Option, "Prints this help."),
    (
        "Sound: TERSE_AUDIO, --volume <0-100>, --mute",
        Topic,
        "Sound (device 6, SPEC §sound) plays in a window through PipeWire or PulseAudio, else ALSA (Linux; \
         CoreAudio on macOS, WASAPI on Windows), opened when a program first makes a sound; if it cannot be \
         heard, a notice and one line on stderr say why, once. TERSE_AUDIO=off plays nothing and says nothing; \
         TERSE_AUDIO=pulse[:<server>] or alsa[:<pcm>] chooses the output (none: as if none were found; null: \
         an output with no device, which takes the samples at a device's pace and plays nothing); \
         --selftest plays only when TERSE_AUDIO is set. The volume (on the way out; the machines never know) \
         starts full, or as --volume and --mute say; Ctrl+Alt+minus and Ctrl+Alt+plus turn it down and up a \
         tenth, Ctrl+Alt+M mutes (and the keyboard's volume keys, if the desktop lets them through): keys the \
         host keeps, which no program receives. The volume lasts until the host exits: it is not saved.",
    ),
    (
        "--sound-check",
        Option,
        "--sound-check runs the image headless at 60 frames a second, no picture, its sound handed to the null \
         output (never heard, whatever TERSE_AUDIO says), and prints each frame's hand-over to the output \
         (PERFORMANCE.md R19): p50, p99 and max (default 600 frames).",
    ),
    (
        "3D vector display: --parallax off|pointer|always, --eye <dx>,<dy>",
        Topic,
        "3D vector display (device 9, SPEC §vector3d): in a window the eye follows the pointer (parallax): the \
         pointer at the picture's centre is the reference eye, at an edge the eye is 160 units that way; \
         over a machine whose image lists device 9 (alone, or its tile or panel) it rests instead, so the \
         pointer is over what that program drew (spec/vector3d.md §vector3d.space); --parallax off keeps it \
         still. --eye <dx>,<dy> (screen units, each -160 to 160, default 0,0) \
         puts the eye there for --screenshot and --bench-render (and keeps it there with --parallax off).",
    ),
    (
        "--panels perspective|flat|auto",
        Option,
        "--panels: how the software renderer draws the machines the shell shows as panels in its 3D \
         scene (SPEC §vector3d.list Screen): in perspective (perspective, auto: the default) or flat, upright in \
         the rectangle the panel covers; the GPU renderer always draws them in perspective.",
    ),
    (
        "--renderer gpu|software|auto, --threads <n>",
        Option,
        "Every form also takes --renderer gpu|software|auto (default auto: the GPU if a hardware graphics \
         adapter is found, else the software renderer) and --threads <n> (the software renderer's drawing \
         threads; default one per core).",
    ),
    (
        "--look mame|classic|pencil|engraving, --font-strokes arcade|hershey|drafting|off",
        Option,
        "--look mame|classic|pencil|engraving (default mame: MAME's vector CRT renderer, \
         a sharp beam, MAME's bloom and tone map, brighter and glowing as on the website, trails as long as the program's persistence asks; classic: the earlier look with its \
         halo and afterglow; pencil and engraving: every screen as ink on light paper, brightness as the \
         darkness of the ink, the pencil grainy and a little wobbly with fills as washes, the engraving crisp \
         with fills, figures and 3D faces hatched; a program's look hint, SPEC §image.hints, is followed \
         when no --look, --tube or 3D fill option and no look file says otherwise), --font-strokes arcade|hershey|drafting|off (the terminal's characters drawn by \
         the beam in that stroke font, default arcade; off: as light), both also read from <config>/look.",
    ),
    (
        "--tube xy|p31|amber|vectrex, --vignette",
        Option,
        "--tube xy|p31|amber|vectrex and --vignette: how the phosphor \
         display style (SPEC §vector.phosphor) is drawn: a colour XY monitor with each line in its colour \
         (xy, the default), a green P31 oscilloscope tube, an amber tube or the Vectrex's white tube (the \
         monochrome ones show colours as brightness), and with --vignette a glass darker towards the corners.",
    ),
    (
        "--no-shed",
        Option,
        "The phosphor look sheds its costliest parts when a frame draws much (more than a quarter of a \
         screen of ink: no smear; a third: no halo; two fifths: plain lines, as SPEC §vector.phosphor \
         allows), and in a window also after 3 frames in a row that took longer than a frame to draw (one \
         level more each time; one less after 120 quick frames); --no-shed keeps the whole look always.",
    ),
    (
        "The shell: --shell <image|desktop|tiles>, --builtin <image|id>, terse: links",
        Topic,
        "With no image, runs the shell built into terse-host, the desktop (programs/desktop, SPEC \
         §machines): it starts the built-in programs (reader, sparks, fetch, hello, sketch, holo, reports, \
         reef, sheet, soft-reader, stillwind, lowbell, and each --builtin image) as machines of \
         their own, each in a window, with four workspaces and a front panel. --shell tiles runs the \
         earlier tiling shell (programs/shell) instead, --shell desktop the desktop. F12, the home key, \
         gives the keyboard back to the shell; F12 never reaches a program. In a system the host also \
         keeps Alt+Tab, Alt+F4, Alt+Space and Ctrl+Alt+Left/Right for the shell: each acts as the home \
         key and its home event carries the key. F10 opens and closes the host's own screens: your \
         signature (key), profile, publishing, the feeds you follow and your relays, without a \
         terminal (README, Getting started); their sixth page, Connections (F10 then 6), shows each \
         relay connection live: its state, its transport (QUIC, or the WebSocket over TLS on TCP and \
         why not QUIC), how long it took to connect, round trips, bytes and the last error. --shell <image> runs another image as the shell; with \
         --screenshot and --selftest, --shell alone is the built-in shell. <image> alone runs that image \
         as a single machine, as before. A terse: link instead of <image> (README, Links on the command \
         line): terse:<id> runs an image alone and gives any other blob (an article, a document) to the \
         built-in shell to open; terse:program/<key>/<name> runs that program alone (a built-in, or the \
         current version of a feed held here); a terse:feed/ link says how to subscribe.",
    ),
    (
        "--demo",
        Option,
        "--demo: before the window opens, make sure you have a feed key, subscribe to your own feed and, \
         if it has no articles yet, publish four sample articles to it; then run the shell.",
    ),
    (
        "Relays: --relay, --no-feed-relays, --relay-authority <file>",
        Topic,
        "Relays (windowed runs): the --relay options if given (several may be; none: no network); else \
         the list in <config>/relays (`terse relay add <url>` writes it; an older <config>/relay is read \
         if there is no list); else a relay already running on ws://127.0.0.1:7878; else one started \
         inside terse-host on that port, with its store in $XDG_DATA_HOME/terse/relay (else \
         ~/.local/share/terse/relay; ~/Library/Application Support/terse/data/relay on macOS; %LOCALAPPDATA%\\terse\\relay on Windows). One line on stderr says \
         which. The host connects to all of them \
         (at most 8) and, for feeds whose profile names relays, to up to two of those too, unless \
         --no-feed-relays. --screenshot and --selftest use relays only with --relay. A relay without a \
         scheme is wss:// (encrypted) whatever its port, but localhost or a loopback address is ws://; \
         hints and profiles never name a plain relay. A --relay value may \
         carry options as a line of <config>/relays does (authority=, only-authority=, pin=), and \
         --relay-authority <file> trusts a PEM file's authorities for every relay (README \"Private \
         authorities and pins\").",
    ),
    (
        "--log-connections",
        Option,
        "--log-connections: a line on stderr whenever a relay connection is made (with its transport: \
         QUIC, or the WebSocket over TLS (TCP) and why not QUIC, and how long it took), lost or fails \
         to be made. The same connections, live, are on the host's Connections page (F10, then 6).",
    ),
    (
        "--no-prefetch, --no-program-download",
        Option,
        "--no-prefetch: when an article is downloaded automatically, do not also fetch the first eight \
         terse: links in it (NETWORK 4.4). --no-program-download: do not download the current version of \
         each program of the subscribed feeds as it arrives (NETWORK 4.4).",
    ),
    (
        "--data <dir>",
        Option,
        "--data: where programs' named records are kept, in records/ (SPEC §content.records; default \
         $XDG_DATA_HOME/terse, else ~/.local/share/terse; ~/Library/Application Support/terse/data on macOS; %LOCALAPPDATA%\\terse on Windows). They never leave this machine.",
    ),
    (
        "--consent ask|allow|deny",
        Option,
        "--consent: how requests by a program to subscribe, unsubscribe, publish, set the profile or set a nickname (SPEC §content.feeds) are \
         answered: ask shows the host's prompt at the bottom of the window, naming the program (Y allows, \
         N or Esc refuses); default ask in the window, deny for --screenshot and --selftest (where nobody \
         can answer; a --screenshot with ask shows the prompt, unanswered).",
    ),
    (
        "--store <dir>",
        Option,
        "--store: the blob store (default $XDG_CACHE_HOME/terse/blobs, else ~/.cache/terse/blobs; ~/Library/Caches/terse/blobs on macOS; %LOCALAPPDATA%\\terse\\blobs \
         on Windows); the \
         built-in programs are put into it at start.",
    ),
    (
        "--config <dir>",
        Option,
        "--config holds your feed key and subscriptions \
         (default $XDG_CONFIG_HOME/terse, else ~/.config/terse; ~/Library/Application Support/terse on macOS; %APPDATA%\\terse on Windows).",
    ),
    ("--events <file>", Option, "--events is scripted input, as for `terse run` (`home` is the home key)."),
    (
        "--size <W>x<H>; the window's keys",
        Option,
        "--size: the picture's size in pixels for --screenshot \
         (default: the grid at the font's size), the window's for the other forms; the screen \
         fills it at 4:3, letterboxed on the other axis (Alt+minus, Alt+equals and Alt+0 zoom it \
         in the window, F11 toggles full screen).",
    ),
    (
        "--selftest, --csv <file>",
        Option,
        "--selftest runs N frames (default 200) in the window with only the scripted input (default: \
         the image's name with .events, if that file exists) and prints per-frame timings; \
         --csv writes them per frame.",
    ),
    ("--no-trails", Option, "--no-trails: the phosphor display style (SPEC §vector.phosphor) without persistence."),
    (
        "--force-phosphor",
        Option,
        "--force-phosphor: show the phosphor presentation (the whole screen as a glowing \
         tube) whatever style the program sets; for testing.",
    ),
    (
        "--3d-fill, --no-3d-fill, --3d-shade, --no-3d-shade, --3d-shadows, --no-3d-shadows",
        Option,
        "--3d-fill: fill 3D faces (v3_face3/v3_face4) using the dominant colour of edges touching each \
         face's vertices; implies --3d-shade unless --no-3d-shade is given. --3d-shade / --no-3d-shade: \
         enable or disable studio key+hemisphere lighting on filled 3D faces. --3d-shadows: cast shadows \
         between 3D faces and soft drop shadows behind elevated 3D panels. All three are on for the \
         built-in desktop shell (its frames and front panel are 3D faces); --no-3d-fill and \
         --no-3d-shadows turn them off (it then shows them as line art).",
    ),
    (
        "Fonts",
        Topic,
        "Text is drawn with the built-in fonts and \
         those <config>/fonts names (`terse fonts`; README, Fonts), loaded at start; --version lists them.",
    ),
    (
        "--bench-render, --warmup <N>, --sweep-eye",
        Option,
        "--bench-render runs the image (or the system) headless like --screenshot, with the page's scroll \
         animated as in a window, and draws every frame offscreen with the chosen renderer, timing only the \
         drawing (taking the machines' screens and drawing the picture; a GPU frame is timed until the GPU \
         has finished it): it prints p50, p99 and max per frame over the N frames after --warmup frames \
         (default 60), and how many took over 16.7 ms. No window is opened. --sweep-eye moves the eye every \
         frame (round an ellipse 160 units to either side and 80 up and down, once every 120 frames), as a \
         pointer moving over the window would, so 3D lists are projected again each frame.",
    ),
    ("Paste", Topic, "Paste with Ctrl+V or Shift+Insert: the clipboard's text goes to the focused program as typed text."),
    (
        "--drive <script|fifo|->, TERSE_DRIVE_DISPLAY",
        Option,
        "--drive runs the window driven by a script and watched (README, Driving the window; STATE.md 6.5): \
         keys as a keyboard gives them, the pointer in window pixels, the window's size; pictures as \
         presented, dumps of the terminal, page, vectors and state, a watch for pictures that change while \
         idle, expectations (exit status 1 if one fails). No window is shown on this desktop: on Linux it \
         starts a headless compositor (weston) of its own; on Windows and macOS it refuses, unless \
         TERSE_DRIVE_DISPLAY=current, which shows the window here (for a CI machine only). The \
         script is a file, a FIFO (read again after each writer) or - (standard input); with no --store, \
         --config or --data, scratch directories are used and removed after; no relay unless --relay.",
    ),
];

/// The width descriptions are wrapped to, and their indent.
const WIDTH: usize = 100;
const INDENT: &str = "    ";

/// Whether to colour the help: standard output is a terminal, NO_COLOR is
/// not set and TERM is not "dumb".
pub fn use_color() -> bool {
    std::io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty())
        && std::env::var("TERM").map_or(true, |t| t != "dumb")
}

/// `text` word-wrapped to [`WIDTH`] columns after [`INDENT`].
fn wrap(text: &str) -> String {
    let mut out = String::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && INDENT.len() + line.chars().count() + 1 + word.chars().count() > WIDTH {
            out += INDENT;
            out += &line;
            out.push('\n');
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line += word;
    }
    if !line.is_empty() {
        out += INDENT;
        out += &line;
        out.push('\n');
    }
    out
}

/// The whole help; with `color`, option headings bold and section and
/// topic headings in cyan (ANSI SGR), nothing else.
pub fn text(color: bool) -> String {
    let paint = |s: &str, code: &str| if color { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() };
    let mut out = paint("usage:", "36") + "\n";
    for l in FORMS.lines() {
        out += "  ";
        out += l;
        out.push('\n');
    }
    out += "\n";
    out += &paint("options and topics:", "36");
    out += "\n";
    for (heading, kind, description) in ENTRIES {
        out += "\n";
        out += &paint(heading, if *kind == Option { "1" } else { "36" });
        out += "\n";
        out += &wrap(description);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_help_has_no_escapes_and_lines_fit() {
        let t = text(false);
        assert!(!t.contains('\x1b'));
        for (heading, _, description) in ENTRIES {
            assert!(t.contains(heading));
            // Every word of the description is there, in order.
            let words: Vec<&str> = description.split_whitespace().collect();
            assert!(t.split_whitespace().collect::<Vec<_>>().windows(words.len()).any(|w| w == words), "{heading}");
        }
        let body = t.split("options and topics:").nth(1).unwrap();
        for l in body.lines() {
            assert!(l.chars().count() <= WIDTH || !l.trim().contains(' '), "too long: {l}");
        }
        // Entries are separated by a blank line.
        assert_eq!(body.matches("\n\n").count(), ENTRIES.len());
        let c = text(true);
        assert!(c.contains("\x1b[1m--version\x1b[0m") && c.contains("\x1b[36musage:\x1b[0m"));
    }

    /// Every option the parser (lib.rs) takes is in the help.
    #[test]
    fn every_option_is_in_the_help() {
        let t = text(false);
        let src = include_str!("lib.rs");
        let mut n = 0;
        for piece in src.split('"').skip(1).step_by(2) {
            let is_option = piece.starts_with("--") && piece.len() > 2 && piece[2..].chars().all(|c| c.is_ascii_lowercase() || c == '-');
            if is_option && src.contains(&format!("\"{piece}\" =>")) || src.contains(&format!("\"{piece}\" |")) && is_option {
                n += 1;
                assert!(t.contains(piece), "{piece} is not in the help");
            }
        }
        assert!(n > 30, "{n} options found");
    }
}
