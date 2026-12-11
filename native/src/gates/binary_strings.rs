// spec: gate-sdk/SPEC.md §check-binary-strings — no named build output carries a deny term or a
// configured leak shape in a string it would ship
use crate::deny_terms::{self, Entry};
use crate::elf;
use crate::ere::Ere;
use crate::exit::{self, Fault};
use crate::fresh;
use crate::walk;
use std::path::Path;

// spec: gate-sdk/SPEC.md §check-binary-strings — the id a hit takes when no `# rule:` line names one
const DEFAULT_ID: &str = "STRINGS-DENIED";

// spec: gate-sdk/SPEC.md §check-binary-strings — the `strings(1)` default run length, the floor's
// ceiling
const MIN_RUN: usize = 4;

pub fn run(args: &[String]) -> i32 {
    match inner(args) {
        Ok(code) => code,
        Err(fault) => {
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

fn printable(b: u8) -> bool {
    (0x20..=0x7E).contains(&b) || b == b'\t'
}

fn token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-'
}

// spec: gate-sdk/SPEC.md §check-binary-strings — `GATE_SDK_STRINGS_FLOOR`'s two values; any other
// is refused rather than read as either
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Floor {
    Derived,
    Strings,
}

fn floor_policy(raw: &str) -> Result<Floor, String> {
    match raw.trim() {
        "derived" => Ok(Floor::Derived),
        "strings" => Ok(Floor::Strings),
        v => Err(format!("check-binary-strings: GATE_SDK_STRINGS_FLOOR must be derived or strings, not '{}'", v)),
    }
}

// spec: gate-sdk/SPEC.md §check-binary-strings — `GATE_SDK_STRINGS_TOOLCHAIN`'s two values; any
// other is refused rather than read as either
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Toolchain {
    Read,
    Skip,
}

fn toolchain_policy(raw: &str) -> Result<Toolchain, String> {
    match raw.trim() {
        "read" => Ok(Toolchain::Read),
        "skip" => Ok(Toolchain::Skip),
        v => Err(format!("check-binary-strings: GATE_SDK_STRINGS_TOOLCHAIN must be read or skip, not '{}'", v)),
    }
}

// spec: gate-sdk/SPEC.md §check-binary-strings — `GATE_SDK_STRINGS_TERM_MIN` is `off` or a byte
// length of 2 or more; any other value is refused rather than read as either
fn term_min(raw: &str) -> Result<Option<usize>, String> {
    match raw.trim() {
        "off" => Ok(None),
        v => match v.parse::<usize>() {
            Ok(n) if n >= 2 => Ok(Some(n)),
            _ => Err(format!("check-binary-strings: GATE_SDK_STRINGS_TERM_MIN must be off or an integer of 2 or more, not '{}'", v)),
        },
    }
}

// spec: gate-sdk/SPEC.md §check-binary-strings — a term shorter than the minimum is dropped from
// this gate's matcher before the floor derives, so it neither hits nor lowers the floor
fn read_terms(terms: Vec<Entry>, min: Option<usize>) -> (Vec<Entry>, usize) {
    let Some(min) = min else { return (terms, 0) };
    let total = terms.len();
    let kept: Vec<Entry> = terms.into_iter().filter(|t| t.text.len() >= min).collect();
    let short = total - kept.len();
    (kept, short)
}

// spec: gate-sdk/SPEC.md §check-binary-strings — the one recognised toolchain shape: `/rustc/`,
// 40 lowercase hex digits, `/library/`, then `[A-Za-z0-9._/-]` bytes through the first `.rs`
fn toolchain_spans(s: &str) -> Vec<std::ops::Range<usize>> {
    const HEAD: &str = "/rustc/";
    const MID: &str = "/library/";
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = s[from..].find(HEAD) {
        let at = from + i;
        let hex = at + HEAD.len();
        let hashed = b.len() >= hex + 40 && b[hex..hex + 40].iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c));
        let mut end = None;
        if hashed && s[hex + 40..].starts_with(MID) {
            let mut k = hex + 40 + MID.len();
            while k < b.len() && (token_byte(b[k]) || b[k] == b'/') {
                if b[k..].starts_with(b".rs") {
                    end = Some(k + 3);
                    break;
                }
                k += 1;
            }
        }
        match end {
            Some(e) => {
                out.push(at..e);
                from = e;
            }
            None => from = at + 1,
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-binary-strings — under `skip` each recognised span is cut out and
// each piece either side is a string of its own at its own offset, whatever its length
fn pieces(start: usize, s: &str, toolchain: Toolchain) -> (Vec<(usize, &str)>, usize) {
    if toolchain == Toolchain::Read {
        return (vec![(start, s)], 0);
    }
    let spans = toolchain_spans(s);
    let mut out = Vec::new();
    let mut at = 0;
    for r in &spans {
        if r.start > at {
            out.push((start + at, &s[at..r.start]));
        }
        at = r.end;
    }
    if at < s.len() {
        out.push((start + at, &s[at..]));
    }
    (out, spans.len())
}

// spec: gate-sdk/SPEC.md §check-binary-strings — the floor is `MIN_RUN`, lowered under `derived`
// to the shortest term able to hit if that is shorter
fn floor(policy: Floor, terms: &[Entry]) -> usize {
    if policy == Floor::Strings {
        return MIN_RUN;
    }
    terms
        .iter()
        .filter(|t| !t.text.is_empty() && t.text.bytes().all(token_byte))
        .map(|t| t.text.len())
        .fold(MIN_RUN, usize::min)
}

// spec: gate-sdk/SPEC.md §check-binary-strings — every run of printable bytes at least `floor`
// long inside one range, with the file offset of its first byte; a run never crosses a range
fn strings(bytes: &[u8], range: std::ops::Range<usize>, floor: usize) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut at = range.start;
    while at < range.end {
        if !printable(bytes[at]) {
            at += 1;
            continue;
        }
        let start = at;
        while at < range.end && printable(bytes[at]) {
            at += 1;
        }
        if at - start >= floor {
            if let Ok(s) = std::str::from_utf8(&bytes[start..at]) {
                out.push((start, s));
            }
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-binary-strings — the tokens of one string, split at every byte
// outside `[A-Za-z0-9._-]`, each with its offset inside the string
fn tokens(s: &str) -> impl Iterator<Item = (usize, &str)> {
    let b = s.as_bytes();
    let mut at = 0;
    std::iter::from_fn(move || {
        while at < b.len() && !token_byte(b[at]) {
            at += 1;
        }
        if at >= b.len() {
            return None;
        }
        let start = at;
        while at < b.len() && token_byte(b[at]) {
            at += 1;
        }
        Some((start, &s[start..at]))
    })
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Hit {
    offset: usize,
    list: &'static str,
    position: usize,
    id: String,
}

struct Scan {
    hits: Vec<Hit>,
    skipped: usize,
}

fn scan(
    bytes: &[u8],
    ranges: Vec<std::ops::Range<usize>>,
    policy: Floor,
    toolchain: Toolchain,
    terms: &[Entry],
    shapes: &[(Ere, Entry)],
) -> Scan {
    let mut hits = Vec::new();
    let mut skipped = 0;
    let floor = floor(policy, terms);
    for range in ranges {
        for (run_start, run) in strings(bytes, range, floor) {
            let (cut, n) = pieces(run_start, run, toolchain);
            skipped += n;
            for (start, s) in cut {
                for (off, tok) in tokens(s) {
                    for t in terms.iter().filter(|t| t.text.eq_ignore_ascii_case(tok)) {
                        hits.push(Hit { offset: start + off, list: "term", position: t.position, id: t.id_or(DEFAULT_ID).to_string() });
                    }
                }
                for (re, e) in shapes {
                    if let Some((at, _)) = re.find(s) {
                        hits.push(Hit { offset: start + at, list: "shape", position: e.position, id: e.id_or(DEFAULT_ID).to_string() });
                    }
                }
            }
        }
    }
    hits.sort();
    Scan { hits, skipped }
}

fn inner(args: &[String]) -> Result<i32, Fault> {
    if !args.is_empty() {
        return Err(Fault::usage(
            "check-binary-strings: takes no arguments — name the build outputs in GATE_SDK_STRINGS_FILES",
        ));
    }
    let policy = walk::knob_scalar("GATE_SDK_STRINGS_FLOOR")
        .and_then(|v| floor_policy(&v))
        .map_err(Fault::refused)?;
    let toolchain = walk::knob_scalar("GATE_SDK_STRINGS_TOOLCHAIN")
        .and_then(|v| toolchain_policy(&v))
        .map_err(Fault::refused)?;
    let min = walk::knob_scalar("GATE_SDK_STRINGS_TERM_MIN")
        .and_then(|v| term_min(&v))
        .map_err(Fault::refused)?;
    let outputs = walk::knob_words("GATE_SDK_STRINGS_FILES").map_err(Fault::refused)?;
    if outputs.is_empty() {
        println!("BINARY-STRINGS: clean (not applicable: no build output named)");
        return Ok(0);
    }
    let terms = deny_terms::read(&deny_terms::files()?).map_err(|e| e.prefixed("check-binary-strings"))?;
    let (terms, short) = read_terms(terms, min);
    // spec: gate-sdk/SPEC.md §check-binary-strings — the skip names the count and the minimum, never
    // a term or its position
    let short_note = min.map(|n| format!("{} term(s) shorter than {} skipped", short, n));
    let shape_files = walk::knob_words("GATE_SDK_STRINGS_SHAPES").map_err(Fault::refused)?;
    let shape_list = deny_terms::read_lists(&shape_files, "shape list", &deny_terms::CLASS).map_err(|e| e.prefixed("check-binary-strings"))?;

    // spec: gate-sdk/SPEC.md §check-binary-strings — the GNU escape set is refused by name at
    // compile, as check-tree-terms refuses it
    let mut shapes: Vec<(Ere, Entry)> = Vec::new();
    for e in shape_list {
        match Ere::compile(&e.text) {
            Ok(re) => shapes.push((re, e)),
            Err(err) => {
                eprintln!("check-binary-strings: {}: {}", e.text, err);
                return Err(Fault::refused(format!(
                    "BINARY-STRINGS: {}",
                    fresh::fail_closed("shape-compile", Some(exit::REFUSED))
                )));
            }
        }
    }

    let mut records: Vec<String> = Vec::new();
    let mut skipped = 0;
    for path in &outputs {
        if !Path::new(path).is_file() {
            return Err(Fault::refused(format!("check-binary-strings: no build output at {}", path)));
        }
        let bytes = std::fs::read(path)
            .map_err(|e| Fault::input(format!("check-binary-strings: cannot read the build output {}: {}", path, e)))?;
        let ranges = elf::scan_ranges(&bytes)
            .map_err(|e| Fault::input(format!("check-binary-strings: {}: {}", path, e)))?;
        // spec: gate-sdk/SPEC.md §check-binary-strings — a record locates the hit and names the
        // list and position, never the string, the term or the shape
        let found = scan(&bytes, ranges, policy, toolchain, &terms, &shapes);
        skipped += found.skipped;
        records.extend(
            found
                .hits
                .into_iter()
                .map(|h| format!("{}@{}: [{}] {} {}", path, h.offset, h.id, h.list, h.position)),
        );
    }

    if !records.is_empty() {
        println!("check-binary-strings: build output(s) carry a deny term or a leak shape in a shipped string:");
        for r in &records {
            println!("{}", r);
        }
        println!("  help: find what put the string at the named offset (a path the build embedded, a");
        println!("        name a build script wrote) and remove it at its source; the record carries");
        println!("        the rule id and the entry's position, never the string.");
        if let Some(note) = &short_note {
            println!("  {}", note);
        }
        return Ok(1);
    }
    let mut skips = if toolchain == Toolchain::Skip { format!("; {} toolchain path(s) skipped", skipped) } else { String::new() };
    if let Some(note) = &short_note {
        skips.push_str("; ");
        skips.push_str(note);
    }
    println!(
        "BINARY-STRINGS: clean ({} build output(s) scanned; none carry the {} deny term(s) or {} shape(s){})",
        outputs.len(),
        terms.len(),
        shapes.len(),
        skips
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::tests::image;

    fn entry(text: &str, position: usize) -> Entry {
        Entry { text: text.to_string(), id: None, position }
    }

    #[test]
    fn a_term_hits_a_whole_token_and_never_one_it_only_opens() {
        let bytes = b"\x00\x00the zephyr/cfg path\x00zephyrine\x00zephyr.cfg\x00Zephyr\x00";
        let whole = 0..bytes.len();
        let hits = scan(bytes, vec![whole], Floor::Derived, Toolchain::Read, &[entry("zephyr", 1)], &[]).hits;
        let offsets: Vec<usize> = hits.iter().map(|h| h.offset).collect();
        assert_eq!(offsets, vec![6, 43]);
    }

    // spec: gate-sdk/SPEC.md §check-binary-strings — the floor is 4, lowered under `derived` only
    // by a term able to hit, and a run shorter than it is no string
    #[test]
    fn the_string_floor_derives_from_the_shortest_term() {
        assert_eq!(floor(Floor::Derived, &[entry("zephyr", 1)]), 4);
        assert_eq!(floor(Floor::Derived, &[entry("zephyr", 1), entry("qux", 2)]), 3);
        assert_eq!(floor(Floor::Derived, &[entry("zephyr", 1), entry("a/b", 2)]), 4);
        assert!(strings(b"\x00abc\x00", 0..5, 4).is_empty());
        assert_eq!(strings(b"\x00abcd\x00", 0..6, 4), vec![(1, "abcd")]);
        assert_eq!(strings(b"\x00ab\x00abc\x00", 0..8, 3), vec![(4, "abc")]);
        let whole = 0..5;
        assert_eq!(scan(b"\x00qux\x00", vec![whole], Floor::Derived, Toolchain::Read, &[entry("zephyr", 1), entry("qux", 2)], &[]).hits.len(), 1);
    }

    // spec: gate-sdk/SPEC.md §check-binary-strings — under `strings` the floor is 4 whatever the
    // terms, so a short term alone in its run is unread and one inside a longer run still hits
    #[test]
    fn the_strings_floor_is_four_whatever_the_terms() {
        assert_eq!(floor(Floor::Strings, &[entry("zephyr", 1), entry("qux", 2)]), 4);
        assert_eq!(floor(Floor::Strings, &[entry("ab", 1)]), 4);
        let bytes = b"\x00ab\x00x ab y\x00";
        let whole = 0..bytes.len();
        let hits = scan(bytes, vec![whole.clone()], Floor::Strings, Toolchain::Read, &[entry("ab", 1)], &[]).hits;
        assert_eq!(hits.iter().map(|h| h.offset).collect::<Vec<_>>(), vec![6]);
        let hits = scan(bytes, vec![whole], Floor::Derived, Toolchain::Read, &[entry("ab", 1)], &[]).hits;
        assert_eq!(hits.iter().map(|h| h.offset).collect::<Vec<_>>(), vec![1, 6]);
    }

    #[test]
    fn the_floor_knob_refuses_a_value_outside_its_two() {
        assert_eq!(floor_policy("derived"), Ok(Floor::Derived));
        assert_eq!(floor_policy(" strings "), Ok(Floor::Strings));
        assert!(floor_policy("3").is_err());
    }

    // spec: gate-sdk/SPEC.md §check-binary-strings — a term under the minimum neither hits nor lowers
    // the derived floor, and `off` reads every term
    #[test]
    fn a_term_under_the_minimum_is_skipped_and_counted() {
        assert_eq!(term_min("off"), Ok(None));
        assert_eq!(term_min(" 4 "), Ok(Some(4)));
        assert!(term_min("1").is_err());
        assert!(term_min("four").is_err());
        let (kept, short) = read_terms(vec![entry("ab", 1), entry("zephyr", 2)], Some(3));
        assert_eq!((kept.len(), kept[0].position, short), (1, 2, 1));
        assert_eq!(floor(Floor::Derived, &kept), 4);
        let bytes = b"\x00ab\x00x ab y\x00";
        let whole = 0..bytes.len();
        assert!(scan(bytes, vec![whole], Floor::Derived, Toolchain::Read, &kept, &[]).hits.is_empty());
        let (all, none) = read_terms(vec![entry("ab", 1)], None);
        assert_eq!((all.len(), none), (1, 0));
    }

    // spec: gate-sdk/SPEC.md §check-binary-strings — the toolchain shape is exact, and under `skip`
    // its span is cut, each piece judged at its own offset and a shape never matching across the cut
    #[test]
    fn a_recognised_toolchain_path_is_cut_under_skip_alone() {
        let hash = "0123456789abcdef0123456789abcdef01234567";
        let path = format!("/rustc/{}/library/core/src/fmt/mod.rs", hash);
        assert_eq!(toolchain_spans(&path), vec![0..path.len()]);
        assert!(toolchain_spans(&format!("/rustc/{}/library/core/src/fmt/mod.rs", &hash[1..])).is_empty());
        assert!(toolchain_spans(&format!("/rustc/{}/library/core/src/fmt/mod", hash)).is_empty());
        assert!(toolchain_spans(&format!("/rustc/{}/library/core/src/fmt/mod.rs", hash.to_uppercase())).is_empty());
        assert_eq!(toolchain_spans(&format!("x{}y{}", path, path)), vec![1..1 + path.len(), 2 + path.len()..2 + 2 * path.len()]);
        assert_eq!(toolchain_policy("skip"), Ok(Toolchain::Skip));
        assert_eq!(toolchain_policy(" read "), Ok(Toolchain::Read));
        assert!(toolchain_policy("off").is_err());

        let run = format!("\x00ab{}fmt\x00", path);
        let bytes = run.as_bytes();
        let fmt = [entry("fmt", 1)];
        let whole = 0..bytes.len();
        let read = scan(bytes, vec![whole.clone()], Floor::Strings, Toolchain::Read, &fmt, &[]);
        assert_eq!((read.hits.len(), read.skipped), (1, 0));
        let skip = scan(bytes, vec![whole.clone()], Floor::Strings, Toolchain::Skip, &fmt, &[]);
        assert_eq!(skip.hits.iter().map(|h| h.offset).collect::<Vec<_>>(), vec![3 + path.len()]);
        assert_eq!(skip.skipped, 1);
        let across = [(Ere::compile("ab/rustc").unwrap(), entry("ab/rustc", 1)), (Ere::compile("rsfmt").unwrap(), entry("rsfmt", 2))];
        assert!(scan(bytes, vec![whole.clone()], Floor::Strings, Toolchain::Skip, &[], &across).hits.is_empty());
        assert_eq!(scan(bytes, vec![whole.clone()], Floor::Strings, Toolchain::Read, &[], &across).hits.len(), 2);
    }

    #[test]
    fn an_executable_section_is_never_read() {
        let img = image(&[(1, 0x6, b"\x00zephyr\x00"), (1, 0x3, b"\x00quiet data\x00")]);
        let ranges = elf::scan_ranges(&img).unwrap();
        assert!(scan(&img, ranges, Floor::Derived, Toolchain::Read, &[entry("zephyr", 1)], &[]).hits.is_empty());
    }
}
