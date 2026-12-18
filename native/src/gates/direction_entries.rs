// spec: doctrine-kit/SPEC.md §check-direction-entries — on each bound surface every direction
// stamp sits in a named entry, parses, and names a direction no other entry names
use crate::ere::Ere;
use crate::exit::Fault;
use crate::queue::is_calendar_date;
use crate::{spec, walk};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    crate::exit::finish("check-direction-entries", rule(args))
}

const CLASS: &str = "DOCTRINE_KIT_DIRECTION_CLASS_RE";
const GLOBS: &str = "DOCTRINE_KIT_DIRECTION_GLOBS";
const REACH: &str = "DOCTRINE_KIT_DIRECTION_REACH";

// spec: doctrine-kit/SPEC.md §check-direction-entries — which class matches outside a named entry
// assertion A reads
#[derive(Clone, Copy, PartialEq)]
enum Reach {
    Every,
    Dated,
    Off,
}

fn reach() -> Result<Reach, Fault> {
    match walk::knob_scalar(REACH).map_err(Fault::refused)?.as_str() {
        "every" => Ok(Reach::Every),
        "dated" => Ok(Reach::Dated),
        "off" => Ok(Reach::Off),
        v => Err(Fault::refused(format!("{} must be every|dated|off (got '{}')", REACH, v))),
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).filter(|a| !a.is_empty()).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let mut class: Vec<Ere> = Vec::new();
    for p in walk::knob_array(CLASS).map_err(Fault::refused)? {
        let re = Ere::compile(&p).map_err(|e| Fault::input(format!("{}: pattern '{}' does not compile: {}", CLASS, p, e)))?;
        // spec: doctrine-kit/SPEC.md §check-direction-entries — a pattern runs over the whole
        // flattened unit, where a line anchor never serves, so an anchored one is refused
        if re.has_line_anchor() {
            return Err(Fault::refused(format!(
                "{}: pattern '{}' holds a line anchor (^ or $), which never serves over a whole flattened list item; drop it",
                CLASS, p
            )));
        }
        class.push(re);
    }
    let globs = walk::knob_array(GLOBS).map_err(Fault::refused)?;
    let reach = reach()?;
    match (class.is_empty(), globs.is_empty()) {
        (true, true) => {
            println!("DIRECTION-ENTRIES: clean (not applicable: no direction surface bound — {} and {} are empty)", CLASS, GLOBS);
            return Ok(0);
        }
        (false, false) => {}
        _ => {
            return Err(Fault::refused(format!(
                "{} and {} bind together: one is set and the other empty, so the gate would assert nothing",
                CLASS, GLOBS
            )))
        }
    }
    let mut files: Vec<String> = walk::glob_corpus(Path::new(root), &globs)
        .map_err(Fault::input)?
        .into_iter()
        .filter(|p| p.is_file())
        .map(|p| spec::strip_dot_slash(&p.display().to_string()))
        .collect();
    files.sort();
    files.dedup();

    let mut sink = Sink { class: &class, reach, findings: Vec::new(), entries: Vec::new() };
    spec::walk_prose(&files, &[], READER, &mut sink).map_err(Fault::input)?;
    let Sink { mut findings, entries, .. } = sink;
    // assertion C: a direction's name is unique across every bound surface
    let mut first: BTreeMap<String, &Entry> = BTreeMap::new();
    for e in &entries {
        match first.get(&e.key) {
            Some(f) => findings.push(format!(
                "  {}:{}: [C] a direction name another entry already names: '{}' (first at {}:{})",
                e.file, e.line, e.name, f.file, f.line
            )),
            None => {
                first.insert(e.key.clone(), e);
            }
        }
    }

    if !findings.is_empty() {
        println!("check-direction-entries: {} finding(s) on the bound direction surfaces:", findings.len());
        for f in &findings {
            println!("{}", f);
        }
        println!("  help: [A] land the direction as a named entry, '- **<name>** (<stamp>): <text>', with the stamp alone in the parentheses.");
        println!("  help: [B] write the stamp as the class, ', <YYYY-MM-DD>', then at most one origin (', enforced' first, or ', on <role> proposal') and any free-text note.");
        println!("  help: [C] give one of the two entries its own name, or merge them into one direction.");
        return Ok(1);
    }
    let scope = match reach {
        Reach::Every => "every stamp in its entry and parsed",
        Reach::Dated => "every dated stamp in its entry and parsed",
        Reach::Off => "every entry's stamp parsed, assertion A off",
    };
    println!("DIRECTION-ENTRIES: clean ({} file(s) walked, {} named direction(s), {})", files.len(), entries.len(), scope);
    Ok(0)
}

struct Entry {
    file: String,
    line: usize,
    name: String,
    key: String,
}

struct Sink<'a> {
    class: &'a [Ere],
    reach: Reach,
    findings: Vec<String>,
    entries: Vec<Entry>,
}

impl spec::ProseSink for Sink<'_> {
    fn on_pflush(&mut self, file: &str, para: &spec::Para) {
        for unit in spec::item_units(para) {
            self.unit(file, &unit);
        }
    }
}

const READER: spec::ProseReader = spec::ProseReader { tilde: true, front_matter: false };

// spec: lifecycle-kit/SPEC.md §The direction forms — the landing check reads the units this gate
// judges, each flattened to one line
pub(crate) fn flat_units(name: &str, text: &str) -> Vec<String> {
    struct Units(Vec<String>);
    impl spec::ProseSink for Units {
        fn on_pflush(&mut self, _file: &str, para: &spec::Para) {
            self.0.extend(spec::item_units(para).iter().map(|u| spec::flatten_para(u).text));
        }
    }
    let mut sink = Units(Vec::new());
    spec::walk_prose_text(name, text, &[], READER, &mut sink);
    sink.0
}

impl Sink<'_> {
    fn unit(&mut self, file: &str, para: &spec::Para) {
        let flat = spec::flatten_para(para);
        let text = flat.text.as_str();
        let spans = spec::code_spans(text.as_bytes());
        let entry = named_entry(text, &spans);
        let stamp = entry.as_ref().map(|(_, s)| s.clone());
        let inside = |r: &Range<usize>, s: usize, e: usize| r.start <= s && e <= r.end;
        // spec: doctrine-kit/SPEC.md §check-direction-entries — a code span outside the entry's stamp
        // is held out unless its text carries the class and then a digit, a date begun
        let mut keep: Vec<Range<usize>> = stamp.iter().cloned().collect();
        keep.extend(spans.iter().map(|&(s, e)| s..e).filter(|r| dated(&text[r.clone()], self.class)));
        let hay = spec::mask_code_spans(text, &keep).to_ascii_lowercase();
        // spec: doctrine-kit/SPEC.md §check-direction-entries — an entry is stamped when its
        // parenthesis, backticks removed, carries the class, the text `parse_stamp` reads
        let stamped = stamp.as_ref().is_some_and(|r| {
            let bare = text[r.clone()].replace('`', "").to_ascii_lowercase();
            self.class.iter().any(|re| !re.find_all(&bare).is_empty())
        });
        for re in self.class.iter().filter(|_| self.reach != Reach::Off) {
            for (s, e) in re.find_all(&hay) {
                if stamp.as_ref().is_some_and(|r| inside(r, s, e)) {
                    continue;
                }
                // spec: doctrine-kit/SPEC.md §check-direction-entries — under `dated`, a match is a
                // stamp only where `, ` and a digit follow it, the test a code span takes
                if self.reach == Reach::Dated && !dated(&text[char_edges(text, s, s).start..], self.class) {
                    continue;
                }
                // assertion A: a direction stamp sits in a named entry's parentheses
                self.findings.push(format!(
                    "  {}:{}: [A] a direction stamp outside a named entry: '{}'",
                    file,
                    flat.line_at(s),
                    &text[char_edges(text, s, e)]
                ));
            }
        }
        let Some((label, stamp)) = entry.filter(|_| stamped) else { return };
        // assertion B: the stamp parses — the class, a calendar date, at most one origin
        if let Err(why) = parse_stamp(&text[stamp.clone()], self.class) {
            self.findings.push(format!(
                "  {}:{}: [B] a direction stamp that does not parse: {}",
                file,
                flat.line_at(stamp.start),
                why
            ));
        }
        let name = text[label.clone()].trim().to_string();
        self.entries.push(Entry {
            file: file.to_string(),
            line: flat.line_at(label.start),
            key: name.to_ascii_lowercase(),
            name,
        });
    }
}

// spec: doctrine-kit/SPEC.md §check-direction-entries — the named-entry shape
// `- **<name>** (<stamp>): <text>`: the label's range and the parenthesis's inner range, its close
// the first `)` outside a code span
fn named_entry(text: &str, spans: &[(usize, usize)]) -> Option<(Range<usize>, Range<usize>)> {
    let b = text.as_bytes();
    let at = spec::list_marker_end(text)?;
    if !text[at..].starts_with("**") {
        return None;
    }
    let lo = at + 2;
    let hi = lo + text[lo..].find("**")?;
    if text[lo..hi].trim().is_empty() {
        return None;
    }
    let mut j = hi + 2;
    if b.get(j) == Some(&b' ') {
        j += 1;
    }
    if b.get(j) != Some(&b'(') {
        return None;
    }
    let open = j + 1;
    let mut k = open;
    loop {
        if let Some(&(_, e)) = spans.iter().find(|(s, e)| *s <= k && k < *e) {
            k = e;
            continue;
        }
        match b.get(k) {
            None => return None,
            Some(b')') => break,
            Some(_) => k += 1,
        }
    }
    (b.get(k + 1) == Some(&b':')).then_some((lo..hi, open..k))
}

// spec: doctrine-kit/SPEC.md §check-direction-entries — the byte-wise matcher's bound can fall inside
// a multibyte character, so a slice widens outward to the character's edges
fn char_edges(s: &str, mut start: usize, mut end: usize) -> Range<usize> {
    while !s.is_char_boundary(start) {
        start -= 1;
    }
    while !s.is_char_boundary(end) {
        end += 1;
    }
    start..end
}

fn class_end(lc: &str, class: &[Ere]) -> Option<usize> {
    class.iter().filter_map(|re| re.find_from(lc, 0)).filter(|(a, _)| *a == 0).map(|(_, e)| e).max()
}

fn after_class<'a>(lc: &'a str, class: &[Ere]) -> Option<&'a str> {
    class_end(lc, class).map(|end| &lc[char_edges(lc, end, end).end..])
}

// spec: doctrine-kit/SPEC.md §check-direction-entries — a mistyped stamp keeps its digits and a
// placeholder date has none, so the first character past the class's comma tells them apart
fn dated(raw: &str, class: &[Ere]) -> bool {
    let lc = raw.replace('`', "").trim().to_ascii_lowercase();
    after_class(&lc, class)
        .and_then(|rest| rest.strip_prefix(", "))
        .is_some_and(|rest| rest.trim_start().starts_with(|c: char| c.is_ascii_digit()))
}

// spec: doctrine-kit/SPEC.md §check-direction-entries — an origin field is `enforced`,
// `on <role> proposal` or `on consult advice`; a proposal naming no one-word role is malformed, and
// any other field is free text
pub(crate) fn is_origin(f: &str) -> Result<bool, String> {
    if f.starts_with("on ") && f.ends_with(" proposal") {
        let role = f.strip_prefix("on ").and_then(|r| r.strip_suffix(" proposal")).unwrap_or("");
        if role.is_empty() || role.contains(char::is_whitespace) {
            return Err(format!("'{}' is not 'on <one word> proposal'", f));
        }
        return Ok(true);
    }
    Ok(f == "enforced" || f == "on consult advice")
}

// spec: doctrine-kit/SPEC.md §check-direction-entries — the stamp grammar: the class at the
// parenthesis's start, `, <YYYY-MM-DD>`, then comma-separated fields, of which `enforced`,
// `on <role> proposal` and `on consult advice` are origins; code-span backticks are presentation
fn parse_stamp(raw: &str, class: &[Ere]) -> Result<(), String> {
    let s = raw.replace('`', "");
    let s = s.trim();
    let lc = s.to_ascii_lowercase();
    let Some(after) = after_class(&lc, class) else {
        return Err(format!("'{}' does not open with the direction class", s));
    };
    let Some(rest) = after.strip_prefix(", ") else {
        return Err(format!("'{}' carries no ', <YYYY-MM-DD>' after the class", s));
    };
    let mut fields = rest.split(',').map(str::trim);
    let date = fields.next().unwrap_or("");
    if !is_calendar_date(date) {
        return Err(format!("'{}' is not a calendar date", date));
    }
    let mut origins = 0usize;
    for (k, f) in fields.enumerate() {
        if f == "enforced" && k != 0 {
            return Err("'enforced' is not the first field after the date".to_string());
        }
        origins += usize::from(is_origin(f)?);
    }
    if origins > 1 {
        return Err(format!("'{}' carries two origin fields", s));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn class() -> Vec<Ere> {
        vec![Ere::compile("operator('s)? directions?").unwrap()]
    }

    // spec: doctrine-kit/SPEC.md §check-direction-entries — the grammar every stamp written before
    // the origin field keeps parsing, and each refusal assertion B names
    #[test]
    fn the_stamp_grammar_admits_the_old_spelling_and_refuses_each_named_break() {
        let c = class();
        for ok in [
            "operator direction, 2026-11-30",
            "`operator direction, 2026-12-01`, adopter-relayed",
            "operator direction, 2026-12-01, enforced",
            "operator direction, 2026-12-01, on lead proposal, relayed",
            "operator direction, 2026-12-01, on consult advice",
            "operator directions, 2024-02-29",
        ] {
            assert!(parse_stamp(ok, &c).is_ok(), "{}", ok);
        }
        for bad in [
            "operator direction, 2026-02-30",
            "operator direction, 2026-11-29: \"a quote\"",
            "operator direction 2026-11-29",
            "see operator direction, 2026-11-29",
            "operator direction, 2026-12-01, relayed, enforced",
            "operator direction, 2026-12-01, on the lead proposal",
            "operator direction, 2026-12-01, on proposal",
            "operator direction, 2026-12-01, enforced, on lead proposal",
            "operator direction, 2026-12-01, on lead proposal, on consult advice",
        ] {
            assert!(parse_stamp(bad, &c).is_err(), "{}", bad);
        }
    }

    #[test]
    fn a_span_is_dated_on_a_digit_whether_or_not_its_stamp_parses() {
        let c = class();
        for kept in [
            "`operator direction, 2026-11-30`",
            "`operator direction, 2026-02-30`",
            "`operator direction, 2026-12-01, enforced, on lead proposal`",
        ] {
            assert!(dated(kept, &c), "{}", kept);
        }
        for held in ["`operator direction, <date>`", "`operator direction, YYYY-MM-DD`", "`operator direction`", "`see operator direction, 2026-11-30`"] {
            assert!(!dated(held, &c), "{}", held);
        }
    }

    // spec: doctrine-kit/SPEC.md §check-direction-entries — a class match ending inside a multibyte
    // character widens to the character's edges rather than slicing through it
    #[test]
    fn a_bound_inside_a_multibyte_character_widens_to_its_edges() {
        let t = "ruled é";
        assert_eq!(char_edges(t, 7, 7), 6..8);
        assert_eq!(&t[char_edges(t, 0, 7)], "ruled é");
        let c = vec![Ere::compile("ruled .").unwrap()];
        assert!(parse_stamp("ruled é, 2026-01-01", &c).is_ok());
    }

    // spec: doctrine-kit/SPEC.md §check-direction-entries — the entry shape closes `):` on the first
    // `)` outside a code span, and a dash after the parenthesis is no entry
    #[test]
    fn the_named_entry_shape_is_label_parenthesis_colon() {
        let t = "- **Hotfix ruler** (`operator direction, 2026-11-30`): **`lead`**.";
        let (label, stamp) = named_entry(t, &spec::code_spans(t.as_bytes())).unwrap();
        assert_eq!(&t[label], "Hotfix ruler");
        assert_eq!(&t[stamp], "`operator direction, 2026-11-30`");
        let t = "1. **A (b)** (`x)y`): z";
        let (_, stamp) = named_entry(t, &spec::code_spans(t.as_bytes())).unwrap();
        assert_eq!(&t[stamp], "`x)y`");
        for none in [
            "- **Need** (operator direction, 2026-11-29: \"q\") — text",
            "- **Hotfix sessions.** text (operator direction, 2026-11-30).",
            "text **Name** (operator direction, 2026-11-30): body",
            "- **** (operator direction, 2026-11-30): body",
        ] {
            assert!(named_entry(none, &spec::code_spans(none.as_bytes())).is_none(), "{}", none);
        }
    }
}
