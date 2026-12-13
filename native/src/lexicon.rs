// spec: gate-sdk/SPEC.md §The lexicon — the one reader of a lexicon: the grammar, the comparison
// rules and the refusals; each reader owns its use
use crate::exit::Fault;
use crate::walk;
use std::collections::BTreeSet;

pub const OWN_KNOB: &str = "GATE_SDK_LEXICONS";
pub const TOOL_KNOB: &str = "GATE_SDK_TOOL_LEXICONS";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub line: usize,
    pub term: String,
    pub context: String,
    pub meaning: String,
    pub retired: Vec<String>,
}

impl Row {
    pub fn key(&self) -> String {
        fold(&self.term)
    }

    pub fn same_meaning(&self, other: &Row) -> bool {
        collapse(&self.meaning) == collapse(&other.meaning)
    }

    // spec: gate-sdk/SPEC.md §The lexicon — one term in one context with two meanings
    pub fn conflicts(&self, other: &Row) -> bool {
        self.key() == other.key() && self.context == other.context && !self.same_meaning(other)
    }
}

// spec: gate-sdk/SPEC.md §The lexicon — `named` is the knob's spelling, which every record prints
#[derive(Clone, Debug)]
pub struct Lexicon {
    pub named: String,
    pub path: String,
    pub rows: Vec<Row>,
}

pub fn collapse(s: &str) -> String {
    s.split([' ', '\t']).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

// spec: gate-sdk/SPEC.md §The lexicon — how two terms, or a term and a retired name, compare
pub fn fold(s: &str) -> String {
    collapse(s).to_ascii_lowercase()
}

fn word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

// spec: gate-sdk/SPEC.md §The lexicon — a name hits a line with no ASCII letter, digit or `_` on
// either side, ASCII case folded, each run of blanks in the line read as one space
pub fn mentions(line: &str, name: &str) -> bool {
    let line = collapse(line);
    let (l, n) = (line.as_bytes(), name.as_bytes());
    if n.is_empty() || n.len() > l.len() {
        return false;
    }
    (0..=l.len() - n.len()).any(|at| {
        l[at..at + n.len()].eq_ignore_ascii_case(n)
            && (at == 0 || !word_byte(l[at - 1]))
            && l.get(at + n.len()).map_or(true, |b| !word_byte(*b))
    })
}

const SPLIT: &str = "...";

// spec: gate-sdk/SPEC.md §The lexicon — a split name's head and tail, the words either side of its
// one standalone `...`; `None` for a whole name, and for a malformed split, which `parse` refuses
fn split(name: &str) -> Option<(String, String)> {
    let words: Vec<&str> = name.split([' ', '\t']).filter(|w| !w.is_empty()).collect();
    let at = words.iter().position(|w| *w == SPLIT)?;
    let (head, tail) = (&words[..at], &words[at + 1..]);
    (!head.is_empty() && !tail.is_empty() && !tail.contains(&SPLIT)).then(|| (head.join(" "), tail.join(" ")))
}

fn split_malformed(name: &str) -> bool {
    name.split([' ', '\t']).any(|w| w == SPLIT) && split(name).is_none()
}

fn command_end(b: u8) -> bool {
    matches!(b, b';' | b'|' | b'&')
}

// spec: gate-sdk/SPEC.md §The lexicon — a retired name hits a line: a whole name as `mentions`
// reads it, a split name where its tail follows a head hit on the same command
pub fn retired_hits(line: &str, name: &str) -> bool {
    let Some((head, tail)) = split(name) else {
        return mentions(line, name);
    };
    let line = collapse(line);
    let (l, h, t) = (line.as_bytes(), head.as_bytes(), tail.as_bytes());
    if h.len() + t.len() > l.len() {
        return false;
    }
    let head_at = |at: usize| {
        l[at..at + h.len()].eq_ignore_ascii_case(h)
            && (at == 0 || !word_byte(l[at - 1]))
            && l.get(at + h.len()).map_or(true, |b| !word_byte(*b))
    };
    let tail_from = |from: usize| {
        (from + 1..=l.len().saturating_sub(t.len()))
            .take_while(|p| !command_end(l[*p - 1]))
            .any(|p| {
                l[p - 1] == b' '
                    && l[p..p + t.len()].eq_ignore_ascii_case(t)
                    && l.get(p + t.len()).map_or(true, |b| *b == b' ' || *b == b'=' || command_end(*b))
            })
    };
    (0..=l.len() - h.len()).any(|at| head_at(at) && tail_from(at + h.len()))
}

fn context_ok(c: &str) -> bool {
    let head = |x: &u8| x.is_ascii_lowercase() || x.is_ascii_digit();
    let b = c.as_bytes();
    b.first().is_some_and(head) && b.iter().all(|x| head(x) || *x == b'-')
}

// spec: gate-sdk/SPEC.md §The lexicon — a malformed row is named by its field and never by its text
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Fields,
    Empty(usize),
    Context,
    Repeat,
    RetiredIsTerm(usize),
    Split(usize),
    NotUtf8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bad {
    pub line: usize,
    pub why: Why,
}

fn field_name(i: usize) -> String {
    match i {
        0 => "the term".to_string(),
        1 => "the context".to_string(),
        2 => "the meaning".to_string(),
        n => format!("retired name {}", n - 2),
    }
}

pub fn described(file: &str, bad: Bad) -> String {
    let what = match bad.why {
        Why::Fields => "the row has fewer than three tab-separated fields".to_string(),
        Why::Empty(i) => empty_text(&field_name(i)),
        Why::Context => context_text("the context"),
        Why::Repeat => "the term is a second row for one term and context".to_string(),
        Why::RetiredIsTerm(i) => format!("{} is a term this file defines in the same context", field_name(i)),
        Why::Split(i) => format!("{} holds `...` as a word more than once or with an empty head or tail", field_name(i)),
        Why::NotUtf8 => NOT_UTF8_TEXT.to_string(),
    };
    format!("{}:{}: {} (gate-sdk/SPEC.md §The lexicon)", file, bad.line, what)
}

fn blank(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\r'
}

// spec: gate-sdk/SPEC.md §The lexicon — a row's tab-separated fields, trimmed of blanks and a
// carriage return; `None` for a blank or `#` line, which a row file skips. An accepted-pairs list
// reads its lines the same way (§check-tree-terms).
fn row_fields(line: &str) -> Option<Vec<&str>> {
    let body = line.trim_matches(blank);
    if body.is_empty() || body.starts_with('#') {
        return None;
    }
    Some(line.trim_end_matches('\r').split('\t').map(|f| f.trim_matches(|c| c == ' ' || c == '\r')).collect())
}

fn empty_text(field: &str) -> String {
    format!("{} is empty", field)
}

fn context_text(field: &str) -> String {
    format!("{} is off its grammar, [a-z0-9][a-z0-9-]*", field)
}

const NOT_UTF8_TEXT: &str = "the line is not UTF-8";

pub fn parse(text: &str) -> Result<Vec<Row>, Bad> {
    let mut rows: Vec<Row> = Vec::new();
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for (i, line) in crate::fresh::file_lines(text).into_iter().enumerate() {
        let bad = |why| Bad { line: i + 1, why };
        let Some(fields) = row_fields(line) else {
            continue;
        };
        if fields.len()< 3 {
            return Err(bad(Why::Fields));
        }
        if let Some(at) = fields.iter().position(|f| f.is_empty()) {
            return Err(bad(Why::Empty(at)));
        }
        if !context_ok(fields[1]) {
            return Err(bad(Why::Context));
        }
        if let Some(at) = fields.iter().skip(3).position(|f| split_malformed(f)) {
            return Err(bad(Why::Split(at + 3)));
        }
        let row = Row {
            line: i + 1,
            term: collapse(fields[0]),
            context: fields[1].to_string(),
            meaning: fields[2].to_string(),
            retired: fields[3..].iter().map(|r| collapse(r)).collect(),
        };
        if !seen.insert((row.key(), row.context.clone())) {
            return Err(bad(Why::Repeat));
        }
        rows.push(row);
    }
    for row in &rows {
        if let Some(n) = row.retired.iter().position(|r| seen.contains(&(fold(r), row.context.clone()))) {
            return Err(Bad { line: row.line, why: Why::RetiredIsTerm(n + 3) });
        }
    }
    Ok(rows)
}

// spec: gate-sdk/SPEC.md §The lexicon — a file that is not UTF-8 is malformed at the line holding
// its first invalid byte
pub fn decode(bytes: &[u8]) -> Result<&str, Bad> {
    std::str::from_utf8(bytes).map_err(|e| Bad {
        line: bytes[..e.valid_up_to()].iter().filter(|b| **b == b'\n').count() + 1,
        why: Why::NotUtf8,
    })
}

// spec: gate-sdk/SPEC.md §The lexicon — the path's index entry as `ls-files -s` prints it, `None`
// for a path the index does not list
fn index_entry(top: &str, path: &str) -> Result<Option<String>, Fault> {
    let Some(rel) = walk::rel_under(top, path).map(|r| r.trim_start_matches(['/', '\\'])) else {
        return Ok(None);
    };
    if rel.is_empty() {
        return Ok(None);
    }
    let spec = format!(":(literal){}", rel);
    let listed = crate::listing::names(Some(top), &["ls-files", "-s", "-z", "--", spec.as_str()])
        .map_err(|e| Fault::tool(e.text()))?;
    Ok(listed.into_iter().next())
}

// spec: gate-sdk/SPEC.md §The lexicon — each directory between the root and the named file is
// tested, since the index lists a path a working-tree directory link has since redirected
fn through_link(top: &str, path: &str) -> std::io::Result<bool> {
    let Some(rel) = walk::rel_under(top, path) else {
        return Ok(false);
    };
    let parts: Vec<&str> = rel.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
    let mut at = std::path::PathBuf::from(top);
    for part in &parts[..parts.len().saturating_sub(1)] {
        at.push(part);
        if std::fs::symlink_metadata(&at)?.file_type().is_symlink() {
            return Ok(true);
        }
    }
    Ok(false)
}

// spec: gate-sdk/SPEC.md §The lexicon — a symbolic link's index mode
const LINK_MODE: &str = "120000 ";

fn link_refused(knob: &str, named: &str, noun: &str) -> Fault {
    Fault::refused(format!(
        "{} names {} that is a symbolic link: {}\n  help: name the file the link points to, tracked inside the tree",
        knob, noun, named
    ))
}

const LEXICON_NOUN: &str = "a lexicon";

// spec: gate-sdk/SPEC.md §The lexicon — missing, a directory, untracked, a link or reached through
// one is exit 2, tracked and unreadable exit 3; a link is refused before any read, so none is
// followed. An accepted-pairs list takes the same refusals (§check-tree-terms), under its own noun.
fn read_tracked(knob: &str, named: &str, top: &str, noun: &str) -> Result<(String, Vec<u8>), Fault> {
    let path = walk::abs_against(top, named);
    match std::fs::symlink_metadata(&path) {
        Err(e) if crate::exit::names_nothing(&e) => {
            return Err(Fault::refused(format!("{} names {} that is missing: {}", knob, noun, named)));
        }
        Err(e) => return Err(Fault::input(format!("{} names {} that is not readable: {}: {}", knob, noun, named, e))),
        Ok(m) if m.file_type().is_symlink() => return Err(link_refused(knob, named, noun)),
        Ok(m) if !m.is_file() => {
            return Err(Fault::refused(format!("{} names {} that is not a file: {}", knob, noun, named)));
        }
        Ok(_) => {}
    }
    if through_link(top, &path)
        .map_err(|e| Fault::input(format!("{} names {} that is not readable: {}: {}", knob, noun, named, e)))?
    {
        return Err(Fault::refused(format!(
            "{} names {} through a symbolic link: {}
  help: name the file the link points to, tracked inside the tree",
            knob, noun, named
        )));
    }
    let Some(entry) = index_entry(top, &path)? else {
        return Err(Fault::refused(format!(
            "{} names {} that is not in the index: {}\n  help: git add it, since {} is read only where it is tracked",
            knob, noun, named, noun
        )));
    };
    if entry.starts_with(LINK_MODE) {
        return Err(link_refused(knob, named, noun));
    }
    let bytes = std::fs::read(&path)
        .map_err(|e| Fault::input(format!("{} names {} that is not readable: {}: {}", knob, noun, named, e)))?;
    Ok((path, bytes))
}

fn read_one(knob: &str, named: &str, top: &str) -> Result<Lexicon, Fault> {
    let (path, bytes) = read_tracked(knob, named, top, LEXICON_NOUN)?;
    let rows = decode(&bytes).and_then(parse).map_err(|bad| Fault::refused(described(named, bad)))?;
    Ok(Lexicon { named: named.to_string(), path, rows })
}

fn read_knob(knob: &str, top: &str) -> Result<Vec<Lexicon>, Fault> {
    let mut out: Vec<Lexicon> = Vec::new();
    for w in walk::knob_words(knob).map_err(Fault::refused)? {
        let lex = read_one(knob, &w, top)?;
        if !out.iter().any(|l| l.path == lex.path) {
            out.push(lex);
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The lexicon — the tree's own lexicons and its tools'; one both knobs name
// is the tree's own. Outside a repository with both knobs empty there is nothing to read; with
// either set, a lexicon is tracked or refused.
pub fn read_both() -> Result<(Vec<Lexicon>, Vec<Lexicon>), Fault> {
    let own_words = walk::knob_words(OWN_KNOB).map_err(Fault::refused)?;
    let tool_words = walk::knob_words(TOOL_KNOB).map_err(Fault::refused)?;
    if own_words.is_empty() && tool_words.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let Some(top) = walk::toplevel_opt().map_err(Fault::tool)? else {
        return Err(Fault::refused("a lexicon knob is set outside a git repository, where no lexicon is tracked"));
    };
    let own = read_knob(OWN_KNOB, &top)?;
    let mut tool = read_knob(TOOL_KNOB, &top)?;
    tool.retain(|t| !own.iter().any(|o| o.path == t.path));
    Ok((own, tool))
}

// spec: gate-sdk/SPEC.md §check-tree-terms — every own lexicon's retired names, each once
pub fn retired_names(own: &[Lexicon]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for r in own.iter().flat_map(|l| l.rows.iter()).flat_map(|r| r.retired.iter()) {
        if seen.insert(fold(r)) {
            out.push(r.clone());
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the collisions found: each defining line as
// `(lexicon index, line)` over the own lexicons then the tools', ordered, and which of the two
// classes is present, since each takes its own remedy
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Collisions {
    pub lines: Vec<(usize, usize)>,
    pub meaning: bool,
    pub retired: bool,
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a pair holding an own lexicon that defines one term in
// one context with two meanings, or an own retired name any declared lexicon defines
pub fn collisions(own: &[Lexicon], tool: &[Lexicon]) -> Collisions {
    let all: Vec<&Lexicon> = own.iter().chain(tool.iter()).collect();
    let mut out: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut found = Collisions::default();
    for (i, a) in all.iter().enumerate().take(own.len()) {
        for ra in &a.rows {
            for (j, b) in all.iter().enumerate() {
                for rb in &b.rows {
                    let meaning = i != j && ra.conflicts(rb);
                    let retired = ra.retired.iter().any(|r| fold(r) == rb.key());
                    if meaning || retired {
                        out.insert((i, ra.line));
                        out.insert((j, rb.line));
                    }
                    found.meaning |= meaning;
                    found.retired |= retired;
                }
            }
        }
    }
    found.lines = out.into_iter().collect();
    found
}

// spec: gate-sdk/SPEC.md §The lexicon — a pair: an own row and a tool row naming one term with
// another context or meaning, with the own row's lexicon index, sorted by folded term. The one
// pairing `--emit term-overlap` prints and §check-tree-terms' overlap arm judges.
pub fn pairs<'a>(own: &'a [Lexicon], tool: &'a [Lexicon]) -> Vec<(usize, &'a Row, &'a Row)> {
    let mut out = Vec::new();
    for (i, l) in own.iter().enumerate() {
        for o in &l.rows {
            for t in tool.iter().flat_map(|l| l.rows.iter()) {
                if o.key() == t.key() && (o.context != t.context || !o.same_meaning(t)) {
                    out.push((i, o, t));
                }
            }
        }
    }
    out.sort_by_key(|a| a.1.key());
    out
}

pub const ACCEPTED_KNOB: &str = "GATE_SDK_LEXICON_ACCEPTED_OVERLAPS";
const LIST_NOUN: &str = "an accepted-pairs list";

// spec: gate-sdk/SPEC.md §check-tree-terms — one accepted line: the term, folded as a lexicon term
// is, the own context and the tool context
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accepted {
    pub line: usize,
    pub term: String,
    pub own: String,
    pub tool: String,
}

#[derive(Clone, Debug)]
pub struct AcceptedList {
    pub named: String,
    pub path: String,
    pub lines: Vec<Accepted>,
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a malformed accepted line is named by its field and
// never by its text, as a lexicon row is
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListWhy {
    Fields,
    Empty(usize),
    Context(usize),
    Repeat,
    NotUtf8,
}

const LIST_FIELDS: [&str; 3] = ["the term", "the own context", "the tool context"];

pub fn described_list(file: &str, line: usize, why: ListWhy) -> String {
    let what = match why {
        ListWhy::Fields => "the line has other than three tab-separated fields".to_string(),
        ListWhy::Empty(i) => empty_text(LIST_FIELDS[i]),
        ListWhy::Context(i) => context_text(LIST_FIELDS[i]),
        ListWhy::Repeat => "the line repeats an earlier line".to_string(),
        ListWhy::NotUtf8 => NOT_UTF8_TEXT.to_string(),
    };
    format!("{}:{}: {} (gate-sdk/SPEC.md §check-tree-terms)", file, line, what)
}

pub fn parse_accepted(text: &str) -> Result<Vec<Accepted>, (usize, ListWhy)> {
    let mut out: Vec<Accepted> = Vec::new();
    for (i, line) in crate::fresh::file_lines(text).into_iter().enumerate() {
        let Some(fields) = row_fields(line) else {
            continue;
        };
        if fields.len()!= 3 {
            return Err((i + 1, ListWhy::Fields));
        }
        if let Some(at) = fields.iter().position(|f| f.is_empty()) {
            return Err((i + 1, ListWhy::Empty(at)));
        }
        if let Some(at) = (1..3).find(|at| !context_ok(fields[*at])) {
            return Err((i + 1, ListWhy::Context(at)));
        }
        let acc = Accepted { line: i + 1, term: fold(fields[0]), own: fields[1].to_string(), tool: fields[2].to_string() };
        if out.iter().any(|a| (&a.term, &a.own, &a.tool) == (&acc.term, &acc.own, &acc.tool)) {
            return Err((i + 1, ListWhy::Repeat));
        }
        out.push(acc);
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the lists `GATE_SDK_LEXICON_ACCEPTED_OVERLAPS` names,
// each read as a lexicon is; none while the knob is empty, which leaves the arm off
pub fn read_accepted() -> Result<Vec<AcceptedList>, Fault> {
    let words = walk::knob_words(ACCEPTED_KNOB).map_err(Fault::refused)?;
    if words.is_empty() {
        return Ok(Vec::new());
    }
    let Some(top) = walk::toplevel_opt().map_err(Fault::tool)? else {
        return Err(Fault::refused(format!("{} is set outside a git repository, where no list is tracked", ACCEPTED_KNOB)));
    };
    let mut out: Vec<AcceptedList> = Vec::new();
    for w in words {
        let (path, bytes) = read_tracked(ACCEPTED_KNOB, &w, &top, LIST_NOUN)?;
        let text = decode(&bytes).map_err(|bad| Fault::refused(described_list(&w, bad.line, ListWhy::NotUtf8)))?;
        let lines = parse_accepted(text).map_err(|(line, why)| Fault::refused(described_list(&w, line, why)))?;
        if !out.iter().any(|l| l.path == path) {
            out.push(AcceptedList { named: w, path, lines });
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the overlap arm's findings: each unaccepted pair's own
// defining line as `(own lexicon index, line)`, each stale accepted line as `(list index, line)`,
// both ordered, and the count of pairs an accepted line names
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Overlaps {
    pub lines: Vec<(usize, usize)>,
    pub stale: Vec<(usize, usize)>,
    pub accepted: usize,
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a pair passes where one accepted line names its term,
// own context and tool context; an accepted line naming no pair is stale
pub fn overlaps(own: &[Lexicon], tool: &[Lexicon], lists: &[AcceptedList]) -> Overlaps {
    let mut lines: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut used: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut accepted = 0;
    for (i, o, t) in pairs(own, tool) {
        let key = o.key();
        let names: Vec<(usize, usize)> = lists
            .iter()
            .enumerate()
            .flat_map(|(k, l)| l.lines.iter().map(move |a| (k, a)))
            .filter(|(_, a)| a.term == key && a.own == o.context && a.tool == t.context)
            .map(|(k, a)| (k, a.line))
            .collect();
        if names.is_empty() {
            lines.insert((i, o.line));
        } else {
            accepted += 1;
            used.extend(names);
        }
    }
    let stale = lists
        .iter()
        .enumerate()
        .flat_map(|(k, l)| l.lines.iter().map(move |a| (k, a.line)))
        .filter(|at| !used.contains(at))
        .collect();
    Overlaps { lines: lines.into_iter().collect(), stale, accepted }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn why(text: &str) -> Result<(), (usize, Why)> {
        parse(text).map(|_| ()).map_err(|b| (b.line, b.why))
    }

    fn lex(named: &str, text: &str) -> Lexicon {
        Lexicon { named: named.into(), path: named.into(), rows: parse(text).expect("well formed") }
    }

    #[test]
    fn a_row_takes_three_fields_and_an_open_list_of_retired_names() {
        let rows = parse("# a comment\n\n  \t\ncargo\tshipping\tThe goods  moved.\tparcel\t  ship  ment \r\nhold\tship-2\tA space.\n")
            .expect("well formed");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].line, 4);
        assert_eq!(rows[0].term, "cargo");
        assert_eq!(rows[0].retired, vec!["parcel", "ship ment"]);
        assert_eq!(rows[1].line, 5);
        assert!(rows[1].retired.is_empty());
    }

    #[test]
    fn terms_fold_case_and_blanks_and_meanings_fold_blanks_alone() {
        assert_eq!(fold("Port  Run"), "port run");
        let row = |m: &str| Row { line: 1, term: "t".into(), context: "c".into(), meaning: m.into(), retired: vec![] };
        assert!(row("one  meaning").same_meaning(&row("one meaning")));
        assert!(!row("One meaning").same_meaning(&row("one meaning")));
    }

    #[test]
    fn each_malformed_row_is_named_by_its_line_and_field() {
        assert_eq!(why("ok\tc\tm\nterm\tctx\n"), Err((2, Why::Fields)));
        assert_eq!(why(" \tc\tm\n"), Err((1, Why::Empty(0))));
        assert_eq!(why("t\tc\tm\t\n"), Err((1, Why::Empty(3))));
        assert_eq!(why("t\tCtx\tm\n"), Err((1, Why::Context)));
        assert_eq!(why("t\t-c\tm\n"), Err((1, Why::Context)));
        assert_eq!(why("T  x\tc\tm\nt x\tc\tother\n"), Err((2, Why::Repeat)));
        assert_eq!(why("t\tc\tm\nt\td\tm\n"), Ok(()));
        assert_eq!(why("a\tc\tm\tb\nB\tc\tm\n"), Err((1, Why::RetiredIsTerm(3))));
        assert_eq!(why("a\tc\tm\tb\nb\td\tm\n"), Ok(()));
        assert_eq!(decode(b"ok\n\xff\n").map(|_| ()).map_err(|b| (b.line, b.why)), Err((2, Why::NotUtf8)));
    }

    #[test]
    fn the_refusal_names_the_file_line_and_field_and_never_the_row() {
        let said = described("lex.list", Bad { line: 3, why: Why::RetiredIsTerm(4) });
        assert_eq!(said, "lex.list:3: retired name 2 is a term this file defines in the same context (gate-sdk/SPEC.md §The lexicon)");
    }

    #[test]
    fn a_name_is_mentioned_as_a_whole_word_across_any_run_of_blanks() {
        assert!(mentions("the Old \t Name selector", "old name"));
        assert!(mentions("the old\tname", "old name"));
        assert!(mentions("the old  name", "old name"));
        assert!(mentions("(old-name)", "old-name"));
        assert!(!mentions("the old names", "old name"));
    }

    #[test]
    fn an_underscore_joins_a_word_where_a_hyphen_or_bracket_does_not() {
        for hit in ["(pins)", "pins-x", "PINS"] {
            assert!(mentions(hit, "pins"), "{}", hit);
        }
        for miss in ["item_pins", "pins_x", "pins2"] {
            assert!(!mentions(miss, "pins"), "{}", miss);
        }
    }

    #[test]
    fn a_names_own_edge_characters_are_never_read_only_its_neighbours() {
        let cases: [(&str, &[&str], &[&str]); 3] = [
            ("[notes]", &["see [notes]", "([notes])"], &["x[notes]", "[notes]x"]),
            ("Ask::Pin", &["use Ask::Pin;", "Ask::Pin("], &["Ask::Pinned", "MyAsk::Pin", "Ask::Pin_x"]),
            ("icebox.pin", &["icebox.pin()"], &["xicebox.pin", "icebox.pins"]),
        ];
        for (name, hits, misses) in cases {
            for l in hits {
                assert!(mentions(l, name), "{} in {}", name, l);
            }
            for l in misses {
                assert!(!mentions(l, name), "{} in {}", name, l);
            }
        }
    }

    // spec: gate-sdk/SPEC.md §The lexicon — a split name hits where its tail follows its head on
    // one command, the tail bounded by its own right edge
    #[test]
    fn a_split_name_hits_where_its_tail_follows_its_head_on_one_command() {
        let name = "tool grant ... --release";
        for hit in [
            "tool grant --item X --release",
            "tool grant --release=now",
            "tool grant --release",
            "run: tool grant x --release | tee log",
            "TOOL  Grant x --RELEASE",
            "tool grant x --release; other",
        ] {
            assert!(retired_hits(hit, name), "{}", hit);
        }
        for miss in [
            "tool grant --release-all",
            "tool grant x; other --release",
            "tool grant x | other --release",
            "tool grant x && other --release",
            "other --release",
            "tool granted --release",
            "tool grant x--release",
            "--release tool grant",
        ] {
            assert!(!retired_hits(miss, name), "{}", miss);
        }
        assert!(retired_hits("the old name", "old name"), "a whole name reads as mentions does");
        assert!(!retired_hits("tool grant --release", "tool grant --release ..."), "a malformed split is no split");
    }

    #[test]
    fn a_split_name_holds_one_dots_word_between_a_head_and_a_tail() {
        assert_eq!(why("t\tc\tm\ta ... b ... c\n"), Err((1, Why::Split(3))));
        assert_eq!(why("t\tc\tm\tok\t... b\n"), Err((1, Why::Split(4))));
        assert_eq!(why("t\tc\tm\ta ...\n"), Err((1, Why::Split(3))));
        assert_eq!(why("t\tc\tm\ta ... b\ta...b\n"), Ok(()));
        let said = described("lex.list", Bad { line: 2, why: Why::Split(3) });
        assert!(said.contains("retired name 1 holds `...` as a word"), "{}", said);
    }

    #[test]
    fn a_collision_needs_an_own_lexicon_one_context_and_two_meanings() {
        let own = vec![lex("own", "gate\tc\tA check.\tcheck\nkit\tc\tA bundle.\n")];
        let agree = lex("t1", "kit\tc\tA  bundle.\ngate\td\tA door.\n");
        assert_eq!(collisions(&own, &[agree]), Collisions::default(), "agreeing rows and a second context are no collision");
        let differ = lex("t2", "kit\tc\tA box.\n");
        let want = Collisions { lines: vec![(0, 2), (1, 1)], meaning: true, retired: false };
        assert_eq!(collisions(&own, &[differ]), want);
        let retired = lex("t3", "Check\tz\tA test.\n");
        let want = Collisions { lines: vec![(0, 1), (1, 1)], meaning: false, retired: true };
        assert_eq!(collisions(&own, &[retired]), want);
        let (t4, t5) = (lex("t4", "x\tc\tOne.\n"), lex("t5", "x\tc\tTwo.\n"));
        assert_eq!(collisions(&own, &[t4, t5]), Collisions::default(), "two tools disagreeing is not judged");
    }

    #[test]
    fn an_accepted_line_takes_a_term_and_two_contexts_and_names_a_bad_one_by_field() {
        let why = |text: &str| parse_accepted(text).map(|v| v.len());
        assert_eq!(why("# c\n\nCargo  Box\tshipping\tkit\ncargo box\tbilling\tkit\n"), Ok(2));
        assert_eq!(why("cargo\tshipping\n"), Err((1, ListWhy::Fields)));
        assert_eq!(why("cargo\tshipping\tkit\tmore\n"), Err((1, ListWhy::Fields)));
        assert_eq!(why("cargo\t \tkit\n"), Err((1, ListWhy::Empty(1))));
        assert_eq!(why("cargo\tshipping\tKit\n"), Err((1, ListWhy::Context(2))));
        assert_eq!(why("cargo\tshipping\tkit\nCARGO\tshipping\tkit\n"), Err((2, ListWhy::Repeat)));
        let said = described_list("ok.list", 4, ListWhy::Context(1));
        assert_eq!(said, "ok.list:4: the own context is off its grammar, [a-z0-9][a-z0-9-]* (gate-sdk/SPEC.md §check-tree-terms)");
    }

    #[test]
    fn a_pair_passes_where_a_line_names_its_term_and_contexts_and_an_unused_line_is_stale() {
        let own = vec![lex("own", "cargo\tshipping\tThe goods.\nkit\tc\tA bundle.\n")];
        let tool = vec![lex("tool", "Cargo\tkit\tA crate.\nkit\tc\tA  bundle.\n")];
        let list = |text: &str| AcceptedList { named: "a".into(), path: "a".into(), lines: parse_accepted(text).expect("ok") };
        assert_eq!(overlaps(&own, &tool, &[list("")]), Overlaps { lines: vec![(0, 1)], stale: vec![], accepted: 0 });
        assert_eq!(overlaps(&own, &tool, &[list("CARGO\tshipping\tkit\n")]), Overlaps { lines: vec![], stale: vec![], accepted: 1 });
        let want = Overlaps { lines: vec![(0, 1)], stale: vec![(0, 1), (0, 2)], accepted: 0 };
        assert_eq!(overlaps(&own, &tool, &[list("cargo\tkit\tshipping\nkit\tc\tc\n")]), want, "the contexts are ordered, own then tool");
        assert_eq!(pairs(&own, &tool).len(), 1, "an agreeing row is no pair");
    }

    #[test]
    fn retired_names_are_the_own_lexicons_each_once() {
        let own = vec![lex("a", "t\tc\tm\tOld\tolder\n"), lex("b", "u\tc\tm\told\n")];
        assert_eq!(retired_names(&own), vec!["Old", "older"]);
    }

    // spec: gate-sdk/SPEC.md §The lexicon — a directory named as a lexicon is exit 2, refused before
    // the index is asked
    #[test]
    fn a_lexicon_named_as_a_directory_is_refused_as_not_a_file() {
        let dir = std::env::temp_dir().join(format!("lexicon-directory-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("lex.list")).expect("cannot make the scratch dir");
        let refused = read_one(OWN_KNOB, "lex.list", &dir.display().to_string()).unwrap_err();
        assert_eq!(refused.kind, crate::exit::Kind::Refused);
        assert!(refused.message.contains("a lexicon that is not a file: lex.list"), "{}", refused.message);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_lexicon_named_under_a_regular_file_is_refused_as_missing() {
        let dir = std::env::temp_dir().join(format!("lexicon-under-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the scratch dir");
        std::fs::write(dir.join("plain"), "x\n").expect("cannot write the scratch file");
        let top = dir.display().to_string();
        let refused = read_one(OWN_KNOB, "plain/lex.list", &top).unwrap_err();
        assert_eq!(refused.kind, crate::exit::Kind::Refused);
        assert!(refused.message.contains("a lexicon that is missing"), "{}", refused.message);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_lexicon_reached_through_a_linked_directory_is_refused_before_the_index() {
        let dir = std::env::temp_dir().join(format!("lexicon-linked-parent-{}", std::process::id()));
        let (top, away) = (dir.join("top"), dir.join("away"));
        std::fs::create_dir_all(&top).expect("cannot make the scratch dir");
        std::fs::create_dir_all(&away).expect("cannot make the scratch dir");
        std::fs::write(away.join("lex.list"), "cargo\tshipping\tThe goods.\n").expect("cannot write the scratch file");
        std::os::unix::fs::symlink(&away, top.join("vocab")).expect("cannot link the scratch dir");
        let refused = read_one(OWN_KNOB, "vocab/lex.list", &top.display().to_string()).unwrap_err();
        assert_eq!(refused.kind, crate::exit::Kind::Refused);
        assert!(refused.message.contains("through a symbolic link: vocab/lex.list"), "{}", refused.message);
        assert!(!through_link(&top.display().to_string(), &walk::child(&away, "lex.list").display().to_string()).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
