//! The host's consent prompt (SPEC §content.feeds): drawn by the host over the bottom
//! rows of the screen, on top of everything the program shows, in colours
//! of its own (the renderer's overlay, not the program's palette). The
//! program cannot draw, read or answer it.

use terse_core::{COLS, ROWS, Terminal};
use terse_net::{Asked, Prompt, to_hex};

/// Rows the prompt covers, at the bottom of the screen.
pub const PROMPT_ROWS: usize = 4;
/// The first row of the prompt.
pub const FIRST_ROW: usize = ROWS - PROMPT_ROWS;

/// Overlay colour codes, as the renderer's overlay draws them (foreground
/// in a cell's foreground byte, background in its background byte).
pub const FG_TEXT: u8 = 0;
pub const FG_KEY: u8 = 1;
pub const FG_DIM: u8 = 2;
/// Dark text, on the key colour (the host's screens, `you`).
pub const FG_INK: u8 = 3;
pub const BG_BASE: u8 = 0;
/// The key colour as a background: what has the focus (`you`).
pub const BG_KEY: u8 = 1;
/// A text field (`you`).
pub const BG_FIELD: u8 = 2;
pub const BG_BAND: u8 = 3;

/// `3fa9c2…c21e07`: the first and last six hex digits of a feed key.
pub fn short_key(key: &[u8; 32]) -> String {
    let hex = to_hex(key);
    format!("{}…{}", &hex[..6], &hex[58..])
}

/// A size in bytes for people: `812 bytes`, `6.1 KB`, `1.2 MB`.
pub fn size_text(n: u32) -> String {
    match n {
        0..1000 => format!("{n} bytes"),
        1000..1_000_000 => format!("{}.{} KB", n / 1000, n % 1000 / 100),
        _ => format!("{}.{} MB", n / 1_000_000, n % 1_000_000 / 100_000),
    }
}

/// Columns `ch` takes in the grid (SPEC §terminal.cells; above U+FFFF it shows as U+FFFD).
pub fn width(ch: char) -> usize {
    match u16::try_from(ch as u32) {
        Ok(c) if terse_core::wide::is_wide(c) => 2,
        _ => 1,
    }
}

/// `s` with control characters replaced, cut with an ellipsis to `cols`.
pub fn fit(s: &str, cols: usize) -> String {
    let clean: Vec<char> = s.chars().map(|c| if c.is_control() { '\u{FFFD}' } else { c }).collect();
    let total: usize = clean.iter().map(|&c| width(c)).sum();
    if total <= cols {
        return clean.into_iter().collect();
    }
    let mut out = String::new();
    let mut w = 0;
    for c in clean {
        if w + width(c) > cols.saturating_sub(1) {
            break;
        }
        w += width(c);
        out.push(c);
    }
    out.push('…');
    out
}

/// The prompt's lines: what is asked and what follows from it.
pub fn describe(program: &str, asked: &Asked) -> (String, String) {
    let program = fit(program, 16);
    match asked {
        Asked::Subscribe { feed, hints } if hints.is_empty() => (
            format!("“{program}” asks to subscribe to the feed {}.", short_key(feed)),
            "Its articles will be downloaded and shown in your timeline.".into(),
        ),
        // NETWORK 4.9: the hints name relays the host will connect to; they
        // get the second line, the reason after them if it fits.
        Asked::Subscribe { feed, hints } => {
            let hints = hints.replace(',', ", ");
            let why = " — contacted if your relays lack it.";
            let then = if (hints.clone() + why).chars().count() <= COLS - 2 { hints + why } else { fit(&hints, COLS - 2) };
            (format!("“{program}” asks to subscribe to {} and look for it on", short_key(feed)), then)
        }
        Asked::Unsubscribe(key) => (
            format!("“{program}” asks to unsubscribe from the feed {}.", short_key(key)),
            "Its articles will no longer be shown in your timeline.".into(),
        ),
        Asked::Publish { title, size, document } => {
            let size = size_text(*size);
            let what = if *document { "the document" } else { "" };
            let room = COLS - 2 - format!("“{program}” asks to publish {what}“” ({size}).").chars().count();
            let what = if *document { "the document " } else { "" };
            (
                format!("“{program}” asks to publish {what}“{}” ({size}).", fit(title, room)),
                "It will be signed with your key and sent to the relay for anyone to read.".into(),
            )
        }
        // NETWORK 4.10: what it replies to, on the second line.
        Asked::PublishReply { title, size, to } => {
            let size = size_text(*size);
            let room = COLS - 2 - format!("“{program}” asks to publish the reply “” ({size}).").chars().count();
            (
                format!("“{program}” asks to publish the reply “{}” ({size}).", fit(title, room)),
                fit(&format!("Signed with your key, for anyone to read; in reply to {to}."), COLS - 2),
            )
        }
        Asked::SetProfile { name, listed } => {
            let room = COLS - 2 - format!("“{program}” asks to publish your name as “”.").chars().count();
            (
                format!("“{program}” asks to publish your name as “{}”.", fit(name, room)),
                if *listed {
                    "Anyone can see it beside your key, and search can find your feed by it.".into()
                } else {
                    "Anyone can see it beside your feed key; search will not find it.".into()
                },
            )
        }
        Asked::SetNickname { feed, name } if name.is_empty() => (
            format!("“{program}” asks to remove your nickname for the feed {}.", short_key(feed)),
            "Nicknames stay on this computer.".into(),
        ),
        Asked::SetNickname { feed, name } => {
            let key = short_key(feed);
            let room = COLS - 2 - format!("“{program}” asks to call the feed {key} “”.").chars().count();
            (
                format!("“{program}” asks to call the feed {key} “{}”.", fit(name, room)),
                "A nickname for you only: it stays on this computer.".into(),
            )
        }
        Asked::SharedAccess { folder, write } => {
            let action = if *write { "read and write" } else { "read" };
            let target = if folder.is_empty() {
                "all shared folders".to_string()
            } else {
                format!("shared folder “{folder}/”")
            };
            (
                format!("“{program}” asks to {action} {target}."),
                "Shared files stay on this computer and are accessible to allowed programs.".into(),
            )
        }
    }
}

fn line(t: &mut Terminal, row: usize, bg: u8, parts: &[(u8, &str)]) {
    t.set_colours(FG_TEXT, bg);
    t.set_cursor(0, row as u32);
    t.command(0x04); // clear to the end of the row
    for (fg, text) in parts {
        t.set_colours(*fg, bg);
        t.write(text.as_bytes());
    }
}

/// `shown` with the prompt for `prompt` in its bottom rows; `waiting` is
/// how many requests wait, this one included.
pub fn with_prompt(shown: &Terminal, program: &str, prompt: &Prompt, waiting: usize) -> Terminal {
    let mut t = shown.clone();
    // The prompt is the host's own text, drawn with every character (SPEC
    // §terminal.text); the rows above it are drawn so too while it is shown.
    t.set_full_text(true);
    let (what, then) = describe(program, &prompt.asked);
    let more = match waiting {
        0 | 1 => String::new(),
        n => format!("{} more waiting ", n - 1),
    };
    let head = " Tersenet · permission";
    let pad = COLS.saturating_sub(head.chars().count() + more.chars().count());
    line(&mut t, FIRST_ROW, BG_BAND, &[(FG_KEY, head), (FG_TEXT, &" ".repeat(pad)), (FG_DIM, &more)]);
    line(&mut t, FIRST_ROW + 1, BG_BASE, &[(FG_TEXT, " "), (FG_TEXT, &fit(&what, COLS - 2))]);
    line(&mut t, FIRST_ROW + 2, BG_BASE, &[(FG_DIM, " "), (FG_DIM, &fit(&then, COLS - 2))]);
    line(
        &mut t,
        FIRST_ROW + 3,
        BG_BASE,
        &[(FG_TEXT, " Allow?   "), (FG_KEY, "Y"), (FG_TEXT, " yes     "), (FG_KEY, "N"), (FG_TEXT, " or "), (FG_KEY, "Esc"), (FG_TEXT, " no")],
    );
    t.command(0x06); // no cursor in the prompt
    t
}

/// What the shell's screen shows with the host's own drawing over it,
/// and the first row of that drawing (the overlay): the host's screens
/// (`you`) from row 1, then a consent prompt or else a notice over the
/// bottom rows.
pub fn host_drawn<'a>(
    shown: std::borrow::Cow<'a, Terminal>,
    screen: Option<&Terminal>,
    prompt: &crate::display::ShownPrompt,
    notice: Option<&Notice>,
) -> (std::borrow::Cow<'a, Terminal>, Option<usize>) {
    use std::borrow::Cow;
    let (shown, first) = match screen {
        Some(s) => (Cow::Owned(crate::you::over(&shown, s)), Some(1)),
        None => (shown, None),
    };
    match (prompt, notice) {
        (Some((p, waiting, title)), _) => (Cow::Owned(with_prompt(&shown, title, p, *waiting)), first.or(Some(FIRST_ROW))),
        (None, Some(n)) => (Cow::Owned(with_notice(&shown, &n.heading, &n.what, &n.then)), first.or(Some(FIRST_ROW))),
        (None, None) => (shown, first),
    }
}

/// A notice of the host's (`PERFORMANCE.md` R15): a heading and two lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub heading: String,
    pub what: String,
    pub then: String,
}

/// `shown` with the host's notice in its bottom rows (`PERFORMANCE.md`
/// R15: a device that does not keep up): a heading and two lines. Like
/// the prompt it is the host's own drawing, over everything a program
/// shows; unlike it, it asks nothing and takes no key.
pub fn with_notice(shown: &Terminal, heading: &str, what: &str, then: &str) -> Terminal {
    let mut t = shown.clone();
    t.set_full_text(true);
    let head = format!(" Tersenet · {heading}");
    line(&mut t, FIRST_ROW, BG_BAND, &[(FG_KEY, &fit(&head, COLS))]);
    line(&mut t, FIRST_ROW + 1, BG_BASE, &[(FG_TEXT, " "), (FG_TEXT, &fit(what, COLS - 2))]);
    line(&mut t, FIRST_ROW + 2, BG_BASE, &[(FG_DIM, " "), (FG_DIM, &fit(then, COLS - 2))]);
    line(&mut t, FIRST_ROW + 3, BG_BASE, &[(FG_DIM, " This notice takes no keys; it goes by itself.")]);
    t.command(0x06);
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notice_text() {
        let t = with_notice(&Terminal::default(), "a slow device", "Device 7 (terse-dev-page 0.1.0 b3:00) is slow.", "If it goes on, its machines are saved and stopped.");
        let text = t.text();
        let rows: Vec<&str> = text.lines().collect();
        assert!(rows[FIRST_ROW].contains("Tersenet · a slow device") && rows[FIRST_ROW + 1].contains("is slow"), "{text}");
        assert!(rows[..FIRST_ROW].iter().all(|r| r.trim().is_empty()));
    }

    #[test]
    fn prompt_text() {
        assert_eq!(short_key(&[0xAB; 32]), "ababab…ababab");
        assert_eq!((size_text(812), size_text(6150), size_text(1_048_576)), ("812 bytes".into(), "6.1 KB".into(), "1.0 MB".into()));
        assert_eq!(fit("a\u{1b}b", 10), "a\u{FFFD}b");
        assert_eq!(fit("日本語の題名", 7), "日本語…");
        let p = Prompt { tag: 0, handle: 1, asked: Asked::Publish { title: "x".repeat(120), size: 2000, document: false } };
        let t = with_prompt(&Terminal::default(), "reader", &p, 3);
        let text = t.text();
        let rows: Vec<&str> = text.lines().collect();
        assert!(rows[FIRST_ROW].contains("2 more waiting"), "{text}");
        assert!(rows[FIRST_ROW + 1].starts_with(" “reader” asks to publish “xxx") && rows[FIRST_ROW + 1].contains("…” (2.0 KB)."), "{text}");
        assert!(rows[FIRST_ROW + 3].contains("Y yes"));
        assert!(rows[..FIRST_ROW].iter().all(|r| r.trim().is_empty()), "the rest is the program's");
        // Set profile shows the name and whether search finds it; set
        // nickname the key and the name.
        let listed = describe("reader", &Asked::SetProfile { name: "Ana".into(), listed: true });
        assert!(listed.0.contains("“Ana”") && listed.1.contains("search can find"), "{listed:?}");
        let unlisted = describe("reader", &Asked::SetProfile { name: "Ana".into(), listed: false });
        assert!(unlisted.1.contains("search will not find it"), "{unlisted:?}");
        let nick = describe("reader", &Asked::SetNickname { feed: [0xAB; 32], name: "Bo".into() });
        assert!(nick.0.contains("ababab…ababab") && nick.0.contains("“Bo”"), "{nick:?}");
        let gone = describe("reader", &Asked::SetNickname { feed: [0xAB; 32], name: String::new() });
        assert!(gone.0.contains("remove"), "{gone:?}");
        let hinted = describe("reader", &Asked::Subscribe { feed: [0xAB; 32], hints: "relay.example:7000,b.example".into() });
        assert!(hinted.0.ends_with("ababab…ababab and look for it on"), "{hinted:?}");
        assert!(hinted.1.starts_with("relay.example:7000, b.example — contacted if your relays lack it"), "{hinted:?}");
        let long = describe("reader", &Asked::Subscribe { feed: [0xAB; 32], hints: format!("{0}.e,{0}.f", "a".repeat(60)) });
        assert!(long.1.ends_with('…') && !long.1.contains("contacted"), "{long:?}");
        let plain = describe("a program with a long name", &Asked::Subscribe { feed: [0xAB; 32], hints: String::new() });
        assert!(plain.1.contains("timeline"), "{plain:?}");
        for (a, b) in [listed, unlisted, nick, gone, hinted, long, plain] {
            assert!(a.chars().count() <= COLS - 2 && b.chars().count() <= COLS - 2, "{a} / {b}");
        }
    }
}
