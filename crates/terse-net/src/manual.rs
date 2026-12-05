//! The Terse manual (docs/manual): articles whose links to each other are
//! written as placeholders, `terse:{name}`, which [`build`] replaces with
//! the target's blob ID. IDs are content hashes, so an article's ID
//! depends on the IDs it links to: the links must form no cycle, and the
//! articles are resolved in dependency order.
//!
//! Sources: `docs/manual/manifest` lists the article names in reading order
//! (blank lines and `#` comments ignored); each article is
//! `docs/manual/<name>.txt` and starts with a line `# <title>`. The build
//! output, checked in, is `docs/manual/build/<name>.txt` and
//! `docs/manual/build/manifest`, one line per article in reading order:
//! `<blob ID> <name> <title>`.
//!
//! **Listings.** A manifest line `listing src-<name> <path>` (the path from
//! the repository's top, two directories above the manual's) makes the
//! file at that path articles of the manual, read when the manual is
//! built, so they are always the file: [`listing_parts`] cuts it into pages
//! of at most [`LISTING_PAGE_BYTES`] of fenced lines, the first named
//! `src-<name>`, the next `src-<name>-2` and so on, each linking to the
//! next. Lines wider than the reader's column are wrapped ([`wrap`]). An
//! article links to the page that holds a definition (a function, a
//! label: [`definition`]) as `terse:{src-<name>:<definition>}`.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use crate::{BlobId, blob_id, to_hex};

/// One built article.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    pub name: String,
    pub title: String,
    pub text: String,
    pub id: BlobId,
}

/// The names in a manifest's text, in order.
pub fn manifest_names(manifest: &str) -> Vec<String> {
    manifest.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from).collect()
}

/// The placeholders of `text`: each `terse:{name}`, as (byte range, name).
fn placeholders(text: &str) -> Vec<(std::ops::Range<usize>, &str)> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(i) = text[at..].find("terse:{") {
        let start = at + i;
        let open = start + "terse:{".len();
        match text[open..].find('}') {
            Some(j) if text[open..open + j].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') => {
                out.push((start..open + j + 1, &text[open..open + j]));
                at = open + j + 1;
            }
            _ => at = open,
        }
    }
    out
}

/// The title of an article: its first line, `# <title>`.
pub fn title_of(text: &str) -> Option<&str> {
    let first = text.lines().next()?;
    let t = first.strip_prefix("# ")?.trim();
    (!t.is_empty() && t.len() <= 120).then_some(t)
}

/// Resolves the articles `sources` (name, text) in manifest order: every
/// placeholder is replaced with `terse:` and the target's blob ID. Errors
/// name an unknown target, a cycle of links, or a missing title.
pub fn build(sources: &[(String, String)]) -> Result<Vec<Built>, String> {
    let index: HashMap<&str, usize> = sources.iter().enumerate().map(|(i, (n, _))| (n.as_str(), i)).collect();
    if index.len() != sources.len() {
        return Err("an article is listed twice in the manifest".into());
    }
    for (name, text) in sources {
        if title_of(text).is_none() {
            return Err(format!("{name}: the first line must be `# <title>` (1 to 120 bytes)"));
        }
        for (_, target) in placeholders(text) {
            if !index.contains_key(target) {
                return Err(format!("{name}: link to an unknown article terse:{{{target}}}"));
            }
        }
    }
    // Depth-first, in manifest order: 0 unvisited, 1 on the path, 2 done.
    let mut state = vec![0u8; sources.len()];
    let mut ids: Vec<Option<BlobId>> = vec![None; sources.len()];
    let mut texts: Vec<String> = vec![String::new(); sources.len()];
    fn visit(
        i: usize,
        sources: &[(String, String)],
        index: &HashMap<&str, usize>,
        state: &mut [u8],
        ids: &mut [Option<BlobId>],
        texts: &mut [String],
        path: &mut Vec<usize>,
    ) -> Result<(), String> {
        match state[i] {
            2 => return Ok(()),
            1 => {
                let from = path.iter().position(|&p| p == i).unwrap();
                let cycle: Vec<&str> = path[from..].iter().chain([&i]).map(|&p| sources[p].0.as_str()).collect();
                return Err(format!("the links form a cycle: {}", cycle.join(" -> ")));
            }
            _ => {}
        }
        state[i] = 1;
        path.push(i);
        let text = &sources[i].1;
        for (_, target) in placeholders(text) {
            visit(index[target], sources, index, state, ids, texts, path)?;
        }
        let mut out = String::with_capacity(text.len() + 64);
        let mut at = 0;
        for (range, target) in placeholders(text) {
            out.push_str(&text[at..range.start]);
            out.push_str("terse:");
            out.push_str(&to_hex(&ids[index[target]].unwrap()));
            at = range.end;
        }
        out.push_str(&text[at..]);
        ids[i] = Some(blob_id(out.as_bytes()));
        texts[i] = out;
        path.pop();
        state[i] = 2;
        Ok(())
    }
    for i in 0..sources.len() {
        visit(i, sources, &index, &mut state, &mut ids, &mut texts, &mut Vec::new())?;
    }
    Ok(sources
        .iter()
        .enumerate()
        .map(|(i, (name, src))| Built {
            name: name.clone(),
            title: title_of(src).unwrap().to_string(),
            text: std::mem::take(&mut texts[i]),
            id: ids[i].unwrap(),
        })
        .collect())
}

/// Reads the sources of the manual in `dir` (its manifest and articles),
/// with the articles of its listings made from their files, and the links
/// to a listing's definitions resolved to the pages that hold them.
pub fn read_sources(dir: &Path) -> Result<Vec<(String, String)>, String> {
    let manifest = std::fs::read_to_string(dir.join("manifest")).map_err(|e| format!("{}: {e}", dir.join("manifest").display()))?;
    let root = dir.join("../..");
    let mut sources = Vec::new();
    let mut listings: HashMap<String, Vec<ListingPart>> = HashMap::new();
    for entry in manifest_names(&manifest) {
        if let Some(listing) = listing_line(&entry) {
            let (name, path) = listing?;
            let file = root.join(&path);
            let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            if text.trim().is_empty() {
                return Err(format!("{path}: an empty file cannot be listed"));
            }
            let parts = listing_parts(&name, &path, &text);
            for i in 0..parts.len() {
                sources.push((parts[i].name.clone(), listing_article(&path, &text, &parts, i)?));
            }
            listings.insert(name, parts);
            continue;
        }
        let path = dir.join(format!("{entry}.txt"));
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        sources.push((entry, text));
    }
    for (name, text) in &mut sources {
        *text = resolve_definitions(name, text, &listings)?;
    }
    Ok(sources)
}

// --- Source listings ---------------------------------------------------------

/// The columns a listing's line fits in: what the reader's column shows of
/// a fence without cutting it off (docs/manual/README).
pub const LISTING_COLUMNS: usize = 64;

/// The most bytes of fenced lines (and of the list of the definitions
/// among them) one listing page holds, so that with its heading and links
/// it stays under the 16,384 bytes a host downloads automatically
/// (docs/manual/README).
pub const LISTING_PAGE_BYTES: usize = 14_000;

/// What starts a listing line of the manifest: `listing <name> <path>`.
const LISTING: &str = "listing ";

/// The mark a line too long for the column goes on after, on the next line.
pub const CONTINUED: &str = "» ";

/// One page of a listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListingPart {
    /// The article's name: the listing's for the first part, then
    /// `<name>-2`, `<name>-3`, ...
    pub name: String,
    /// The file's lines this part shows, numbered from 1: first, last.
    pub lines: (usize, usize),
    /// The definitions it holds (functions, labels): name, line.
    pub defs: Vec<(String, usize)>,
}

/// The fence's language word for a file, by its extension.
fn fence_word(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, e)| e) {
        Some("c" | "h") => "c",
        Some("S" | "s") => "asm",
        Some("py") => "python",
        Some("sh") => "sh",
        Some("rs") => "rust",
        Some("go") => "go",
        _ => "text",
    }
}

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The name a line defines at the top level of a source, if any: in C a
/// function (a line at the margin with a type, the name and `(`, not ending
/// in `;`), in assembly a label (`name:`), in Python `def` or `class`, in a
/// shell script `name()`, in Rust and Go `fn`/`func`.
pub fn definition(path: &str, line: &str) -> Option<String> {
    let first = *line.as_bytes().first()?;
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return None;
    }
    let ident_at = |s: &str| -> Option<String> {
        let n = s.bytes().take_while(|&b| is_ident(b)).count();
        (n > 0 && !s.as_bytes()[0].is_ascii_digit()).then(|| s[..n].to_string())
    };
    match fence_word(path) {
        "c" => {
            let t = line.trim_end();
            if t.ends_with(';') {
                return None;
            }
            let open = line.find('(')?;
            let before = &line[..open];
            if before.contains(['=', '"', '\'']) {
                return None;
            }
            let words: Vec<&str> = before.split(|c: char| c.is_whitespace() || c == '*').filter(|w| !w.is_empty()).collect();
            let (name, kind) = (words.last()?, &words[..words.len() - 1]);
            const NOT: [&str; 9] = ["typedef", "return", "if", "else", "for", "while", "switch", "case", "do"];
            if kind.is_empty() || words.iter().any(|w| NOT.contains(w)) || !name.bytes().all(is_ident) {
                return None;
            }
            Some(name.to_string())
        }
        "asm" => {
            let name = ident_at(line)?;
            line[name.len()..].starts_with(':').then_some(name)
        }
        "python" => ident_at(line.strip_prefix("def ").or_else(|| line.strip_prefix("class "))?),
        "sh" => {
            let name = ident_at(line)?;
            line[name.len()..].trim_start().starts_with("()").then_some(name)
        }
        "rust" => ident_at(line.strip_prefix("pub fn ").or_else(|| line.strip_prefix("fn "))?),
        "go" => ident_at(line.strip_prefix("func ")?),
        _ => None,
    }
}

/// A line as the listing shows it: tabs as spaces to the next multiple of
/// 8, then cut into lines of at most [`LISTING_COLUMNS`] characters, each
/// one after the first indented as the line was and starting with
/// [`CONTINUED`]; a cut is at the last blank that leaves at least half the
/// column, else at the column's edge.
pub fn wrap(line: &str) -> Vec<String> {
    let mut expanded = String::new();
    for c in line.chars() {
        if c == '\t' {
            let n = 8 - expanded.chars().count() % 8;
            expanded.extend(std::iter::repeat_n(' ', n));
        } else {
            expanded.push(c);
        }
    }
    let line = expanded.trim_end();
    let indent = line.chars().take_while(|&c| c == ' ').count().min(LISTING_COLUMNS / 2);
    let mut out = Vec::new();
    let mut rest: Vec<char> = line.chars().collect();
    let mut prefix: Vec<char> = Vec::new();
    loop {
        let room = LISTING_COLUMNS - prefix.len();
        if rest.len() <= room {
            out.push(prefix.iter().chain(&rest).collect());
            return out;
        }
        let cut = (room / 2..room).rev().find(|&i| rest[i] == ' ' && rest[..i].iter().any(|&c| c != ' ')).unwrap_or(room);
        out.push(prefix.iter().chain(&rest[..cut]).collect::<String>().trim_end().to_string());
        rest = rest[cut..].iter().copied().skip_while(|&c| c == ' ').collect();
        prefix = std::iter::repeat_n(' ', indent).chain(CONTINUED.chars()).collect();
    }
}

/// The parts of a listing of `text` (the file at `path`): each part as
/// many whole lines as fit in [`LISTING_PAGE_BYTES`] once wrapped (with
/// their definitions' entries in the part's list), ending
/// where possible before a line at the margin after a blank line (a
/// function or its comment), so that a definition is not cut in two.
pub fn listing_parts(name: &str, path: &str, text: &str) -> Vec<ListingPart> {
    let lines: Vec<&str> = text.lines().collect();
    // A line's bytes once wrapped, and its entry in the part's list of
    // definitions if it starts one.
    let cost = |i: usize| {
        let l = lines[i];
        let def = definition(path, l).map_or(0, |d| d.len() + format!("{}", i + 1).len() + 7);
        wrap(l).iter().map(|w| w.len() + 1).sum::<usize>() + def
    };
    let good = |i: usize| i > 0 && lines[i - 1].trim().is_empty() && lines[i].starts_with(|c: char| !c.is_whitespace());
    let mut parts = Vec::new();
    let mut start = 0;
    while start < lines.len() || parts.is_empty() {
        let (mut size, mut j, mut last_good) = (0, start, None);
        while j < lines.len() && (j == start || size + cost(j) <= LISTING_PAGE_BYTES) {
            if j > start && good(j) && size >= LISTING_PAGE_BYTES / 2 {
                last_good = Some(j);
            }
            size += cost(j);
            j += 1;
        }
        if j < lines.len() {
            if let Some(g) = last_good {
                j = g;
            }
        }
        let n = parts.len() + 1;
        let defs = (start..j).filter_map(|i| definition(path, lines[i]).map(|d| (d, i + 1))).collect();
        parts.push(ListingPart { name: if n == 1 { name.to_string() } else { format!("{name}-{n}") }, lines: (start + 1, j.max(start + 1)), defs });
        start = j.max(start + 1);
    }
    parts
}

/// The article of part `i` of `parts`, a listing of `text` (the file at
/// `path`, from the repository's top).
pub fn listing_article(path: &str, text: &str, parts: &[ListingPart], i: usize) -> Result<String, String> {
    let p = &parts[i];
    let lines: Vec<&str> = text.lines().collect();
    let total = lines.len();
    let title = |i: usize| if parts.len() == 1 { path.to_string() } else { format!("{path} ({} of {})", i + 1, parts.len()) };
    let mut out = format!("# {}\n\n", title(i));
    let (first, last) = p.lines;
    if parts.len() == 1 {
        let _ = writeln!(out, "The file `{path}` of the repository, all {total} lines of it.");
    } else {
        let _ = writeln!(out, "Lines {first} to {last} of the {total} of `{path}`, from the repository.");
    }
    let _ = writeln!(out, "A line wider than the column goes on in the next one, after `»`.");
    if !p.defs.is_empty() {
        let list: Vec<String> = p.defs.iter().map(|(d, l)| format!("`{d}` ({l})")).collect();
        let _ = write!(out, "\nIn this part, by line: {}.\n", list.join(", "));
    }
    let _ = writeln!(out, "\n```{}", fence_word(path));
    for (n, l) in lines[first - 1..last].iter().enumerate() {
        if l.starts_with("```") {
            return Err(format!("{path}:{}: a line starting with ``` cannot be in a listing", first + n));
        }
        for w in wrap(l) {
            out.push_str(&w);
            out.push('\n');
        }
    }
    out.push_str("```\n");
    if let Some(next) = parts.get(i + 1) {
        let _ = write!(out, "\nNext: [{}](terse:{{{}}}), lines {} to {}.\n", title(i + 1), next.name, next.lines.0, next.lines.1);
    }
    Ok(out)
}

/// The listing lines of a manifest: (position among the names before it,
/// listing name, path).
fn listing_line(line: &str) -> Option<Result<(String, String), String>> {
    let rest = line.strip_prefix(LISTING)?;
    let words: Vec<&str> = rest.split_whitespace().collect();
    Some(match words.as_slice() {
        [name, path] if name.starts_with("src-") && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') => {
            Ok((name.to_string(), path.to_string()))
        }
        _ => Err(format!("manifest: `{line}`: a listing is `listing src-<name> <path from the repository's top>`")),
    })
}

/// Replaces each `terse:{<listing>:<definition>}` in `text` with
/// `terse:{<part>}`, the part of the listing that holds the definition.
fn resolve_definitions(name: &str, text: &str, listings: &HashMap<String, Vec<ListingPart>>) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(i) = text[at..].find("terse:{") {
        let open = at + i + "terse:{".len();
        out.push_str(&text[at..open]);
        at = open;
        let Some(j) = text[open..].find('}') else { break };
        let inner = &text[open..open + j];
        let Some((listing, def)) = inner.split_once(':') else { continue };
        let named = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if !named(listing) || !named(def) {
            continue;
        }
        let Some(parts) = listings.get(listing) else {
            return Err(format!("{name}: terse:{{{inner}}}: {listing} is not a listing of the manifest"));
        };
        let part = parts
            .iter()
            .find(|p| p.defs.iter().any(|(d, _)| d == def))
            .ok_or(format!("{name}: terse:{{{inner}}}: the listing {listing} defines no {def}"))?;
        out.push_str(&part.name);
        out.push('}');
        at = open + j + 1;
    }
    out.push_str(&text[at..]);
    Ok(out)
}


/// The build manifest: `<blob ID> <name> <title>` per article.
pub fn build_manifest(built: &[Built]) -> String {
    built.iter().map(|b| format!("{} {} {}\n", to_hex(&b.id), b.name, b.title)).collect()
}

/// Builds the manual in `dir` and writes `dir/build`: the articles and the
/// build manifest; files of articles no longer listed are removed.
pub fn build_dir(dir: &Path) -> Result<Vec<Built>, String> {
    let built = build(&read_sources(dir)?)?;
    let out = dir.join("build");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let write = |path: &Path, data: &str| std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()));
    for entry in std::fs::read_dir(&out).map_err(|e| format!("{}: {e}", out.display()))?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".txt") && !built.iter().any(|b| format!("{}.txt", b.name) == name) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    for b in &built {
        write(&out.join(format!("{}.txt", b.name)), &b.text)?;
    }
    write(&out.join("manifest"), &build_manifest(&built))?;
    Ok(built)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect()
    }

    #[test]
    fn links_are_resolved_in_dependency_order() {
        let s = src(&[
            ("index", "# Index\n\n[A](terse:{a}) and terse:{b}, not terse:{x y} or terse:{\n"),
            ("a", "# A\n\nsee [B](terse:{b})\n"),
            ("b", "# B\n\nleaf\n"),
        ]);
        let built = build(&s).unwrap();
        let b = blob_id(b"# B\n\nleaf\n");
        assert_eq!(built[2].id, b);
        assert_eq!(built[1].text, format!("# A\n\nsee [B](terse:{})\n", to_hex(&b)));
        assert_eq!(built[1].id, blob_id(built[1].text.as_bytes()));
        assert!(built[0].text.contains(&format!("[A](terse:{})", to_hex(&built[1].id))));
        assert!(built[0].text.contains("not terse:{x y} or terse:{\n"), "not placeholders: left as they are");
        assert_eq!(built[0].title, "Index");
        // Deterministic.
        assert_eq!(build(&s).unwrap(), built);
        assert!(build_manifest(&built).starts_with(&format!("{} index Index\n", to_hex(&built[0].id))));
    }

    #[test]
    fn cycles_unknown_names_and_titles_are_errors() {
        let e = build(&src(&[("a", "# A\nterse:{b}"), ("b", "# B\nterse:{c}"), ("c", "# C\nterse:{a}")])).unwrap_err();
        assert_eq!(e, "the links form a cycle: a -> b -> c -> a");
        let e = build(&src(&[("a", "# A\nterse:{a}")])).unwrap_err();
        assert_eq!(e, "the links form a cycle: a -> a");
        let e = build(&src(&[("a", "# A\n[x](terse:{nope})")])).unwrap_err();
        assert!(e.contains("unknown article terse:{nope}"), "{e}");
        assert!(build(&src(&[("a", "no title\n")])).unwrap_err().contains("first line"));
        assert!(build(&src(&[("a", "# A\n"), ("a", "# A\n")])).is_err());
    }

    #[test]
    fn long_lines_are_wrapped() {
        assert_eq!(wrap("short\tline  "), ["short   line"]);
        let long = format!("    call({});", ["argument"; 9].join(", "));
        let w = wrap(&long);
        assert!(w.len() > 1 && w.iter().all(|l| l.chars().count() <= LISTING_COLUMNS), "{w:?}");
        assert!(w[1].starts_with("    » "), "{w:?}");
        // Unwrapped, the words are the line's.
        let joined: String = w.iter().map(|l| l.trim_start().trim_start_matches(CONTINUED)).collect::<Vec<_>>().join(" ");
        assert_eq!(joined, long.trim());
        // No blank to cut at: cut at the column.
        let w = wrap(&"x".repeat(150));
        assert_eq!(w[0].len(), LISTING_COLUMNS);
        assert_eq!(w.concat().replace(CONTINUED, "").len(), 150);
    }

    #[test]
    fn definitions_by_language() {
        assert_eq!(definition("a.c", "static void draw(int x,").as_deref(), Some("draw"));
        assert_eq!(definition("a.c", "int main(void)").as_deref(), Some("main"));
        assert_eq!(definition("a.c", "static const char *glyph(char c)").as_deref(), Some("glyph"));
        assert_eq!(definition("a.h", "void f(int x);"), None, "a declaration");
        assert_eq!(definition("a.c", "    call(x)"), None, "indented");
        assert_eq!(definition("a.c", "static int t[] = { f(1) };"), None);
        assert_eq!(definition("a.c", "#define F(x) x"), None);
        assert_eq!(definition("a.S", "m3_dot:").as_deref(), Some("m3_dot"));
        assert_eq!(definition("a.S", ".Lloop:"), None);
        assert_eq!(definition("a.py", "def parse(x):").as_deref(), Some("parse"));
        assert_eq!(definition("a.sh", "terse() {").as_deref(), Some("terse"));
        assert_eq!(definition("a.rs", "pub fn go() {").as_deref(), Some("go"));
    }

    /// A listing in the manifest is its file's articles, cut into parts
    /// that link on, and a link to a definition goes to its part.
    #[test]
    fn listings_from_the_manifest() {
        let tmp = std::env::temp_dir().join(format!("terse-manual-listing-{}", std::process::id()));
        let dir = tmp.join("docs/manual");
        std::fs::create_dir_all(&dir).unwrap();
        let mut file = String::new();
        let mut n = 0;
        while file.len() < LISTING_PAGE_BYTES * 2 {
            n += 1;
            file.push_str(&format!("/* function {n} */\nstatic int f{n}(int x)\n{{\n    return x * {n};\n}}\n\n"));
        }
        std::fs::write(tmp.join("prog.c"), &file).unwrap();
        std::fs::write(dir.join("manifest"), "index\nlisting src-prog prog.c\n").unwrap();
        std::fs::write(dir.join("index.txt"), format!("# Index\n\n[prog.c](terse:{{src-prog}}), [the last](terse:{{src-prog:f{n}}}).\n")).unwrap();
        let sources = read_sources(&dir).unwrap();
        let names: Vec<&str> = sources.iter().map(|(n, _)| n.as_str()).collect();
        let parts = names.len() - 1;
        assert!(parts >= 3, "{names:?}");
        assert_eq!(&names[..3], ["index", "src-prog", "src-prog-2"]);
        assert!(sources[0].1.contains(&format!("(terse:{{src-prog-{parts}}})")), "{}", sources[0].1);
        assert!(sources[1].1.starts_with(&format!("# prog.c (1 of {parts})\n")), "{}", sources[1].1);
        assert!(sources[1].1.contains(&format!("\nNext: [prog.c (2 of {parts})](terse:{{src-prog-2}}), lines ")), "{}", sources[1].1);
        assert!(!sources[parts].1.contains("Next:"));
        // The parts hold the file, whole functions each.
        let mut back = String::new();
        for (_, text) in &sources[1..] {
            let body = &text[text.find("```c\n").unwrap() + 5..text.rfind("```\n").unwrap()];
            assert!(body.starts_with("/* function"), "{body}");
            back.push_str(body);
        }
        assert_eq!(back, file);
        let built = build(&sources).unwrap();
        assert!(built.iter().all(|b| b.text.len() <= 16_384));
        // An unknown definition, an unknown listing.
        std::fs::write(dir.join("index.txt"), "# Index\n\nterse:{src-prog:nothing}\n").unwrap();
        assert!(read_sources(&dir).unwrap_err().contains("defines no nothing"));
        std::fs::write(dir.join("index.txt"), "# Index\n\nterse:{src-other:f1}\n").unwrap();
        assert!(read_sources(&dir).unwrap_err().contains("not a listing"));
        std::fs::write(dir.join("manifest"), "index\nlisting prog prog.c\n").unwrap();
        assert!(read_sources(&dir).unwrap_err().contains("listing src-<name>"));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
