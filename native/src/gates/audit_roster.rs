// spec: lifecycle-kit/SPEC.md §check-audit-roster — every audit-roster block carries the grammar
// §The audit roster states, under the line cap, with unique classes, a stage-checked last and the
// prompt and paths it names resolving in the index
use super::survey_record::{parse_corpus, Corpus};
use crate::exit;
use crate::listing;
use crate::queue;
use crate::stages;
use crate::walk;
use std::path::Path;

const ORDER: [&str; 7] = ["class", "scope", "due", "prompt", "paths", "verdicts", "last"];
const OPTIONAL: [&str; 3] = ["prompt", "paths", "verdicts"];
const SWEPT: [&str; 3] = ["corpus", "hits", "declined"];

fn key_line(line: &str) -> Option<(&str, &str)> {
    let (key, val) = line.split_once(':')?;
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    Some((key, val.trim()))
}

// spec: lifecycle-kit/SPEC.md §The audit roster — a verdict word and an event name share one
// shape, `[a-z][a-z0-9-]*`
pub(crate) fn word(s: &str) -> bool {
    let b = s.as_bytes();
    b.first().is_some_and(u8::is_ascii_lowercase)
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Term {
    Interval { text: String, secs: i64 },
    Event(String),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Due {
    Prose,
    Machine(Vec<Term>),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Last {
    Never,
    Stamp { iteration: String, stage: String, at: Option<i64> },
    Unread,
}

// spec: lifecycle-kit/SPEC.md §The audit roster — a machine term: `<n>h` or `<n>d`, `<n>` a positive
// decimal with no leading zero, or `event:<name>`
fn term(t: &str) -> Option<Term> {
    if let Some(name) = t.strip_prefix("event:") {
        return word(name).then(|| Term::Event(name.to_string()));
    }
    let unit = match t.as_bytes().last()? {
        b'h' => 3600i64,
        b'd' => 86_400i64,
        _ => return None,
    };
    let n = &t[..t.len() - 1];
    let digits = n.bytes().next().is_some_and(|b| (b'1'..=b'9').contains(&b)) && n.bytes().all(|b| b.is_ascii_digit());
    if !digits {
        return None;
    }
    let secs = n.parse::<i64>().ok()?.checked_mul(unit)?;
    Some(Term::Interval { text: t.to_string(), secs })
}

// spec: lifecycle-kit/SPEC.md §The audit roster — a value whose first term is a machine term parses
// whole; any other value is prose for the review
fn parse_due(value: &str) -> Result<Due, String> {
    let terms: Vec<&str> = value.split(", ").collect();
    if term(terms[0]).is_none() {
        return Ok(Due::Prose);
    }
    let mut out = Vec::new();
    for t in terms {
        match term(t) {
            Some(x) => out.push(x),
            None => {
                return Err(format!(
                    "due opens with a machine term, so it must parse whole, but '{}' is neither '<n>h', '<n>d' nor 'event:<name>'",
                    t
                ))
            }
        }
    }
    Ok(Due::Machine(out))
}

fn parse_last(val: &str, stages: &[String]) -> Result<Last, String> {
    if val == "never" {
        return Ok(Last::Never);
    }
    let parts: Vec<&str> = val.split_whitespace().collect();
    let at = match parts.len() {
        2 => None,
        3 => match crate::release_body::instant_epoch(parts[2]) {
            Some(e) => Some(e),
            None => {
                return Err(format!(
                    "last's time '{}' is not a real UTC instant in the form YYYY-MM-DDTHH:MM:SSZ",
                    parts[2]
                ))
            }
        },
        _ => {
            return Err(format!(
                "last is neither 'never', '<iteration> <stage>' nor '<iteration> <stage>|- <at>': '{}'",
                val
            ))
        }
    };
    let stage = parts[1];
    if stage == "-" && at.is_none() {
        return Err("last names the stage '-', which stands only beside a time".to_string());
    }
    if stage != "-" && !stages::stage_known(stages, stage) {
        return Err(format!(
            "last names '{}', which is not a configured stage (LIFECYCLE_KIT_STAGES)",
            stage
        ));
    }
    Ok(Last::Stamp { iteration: parts[0].to_string(), stage: stage.to_string(), at })
}

pub(crate) struct Block {
    pub first: usize,
    pub keys: Vec<(String, String, usize)>,
    pub due: Due,
    pub last: Last,
    pub paths: Vec<String>,
}

impl Block {
    pub fn value(&self, key: &str) -> Option<(&str, usize)> {
        self.keys.iter().find(|k| k.0 == key).map(|k| (k.1.as_str(), k.2))
    }

    pub fn class(&self) -> Option<&str> {
        self.value("class").map(|v| v.0).filter(|v| !v.is_empty())
    }

    pub fn verdicts(&self) -> Option<Vec<String>> {
        self.value("verdicts").map(|v| v.0.split_whitespace().map(str::to_string).collect())
    }
}

pub(crate) struct Roster {
    pub blocks: Vec<Block>,
    pub findings: Vec<(usize, String)>,
}

fn split_blocks(text: &str) -> Vec<Vec<(usize, &str)>> {
    let mut blocks: Vec<Vec<(usize, &str)>> = Vec::new();
    let mut cur: Vec<(usize, &str)> = Vec::new();
    let mut in_header = true;
    for (idx, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            if !cur.is_empty() {
                blocks.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if in_header && line.starts_with('#') {
            continue;
        }
        in_header = false;
        cur.push((idx + 1, line));
    }
    if !cur.is_empty() {
        blocks.push(cur);
    }
    blocks
}

// spec: lifecycle-kit/SPEC.md §check-audit-roster — the shared block reader: assertion A over the
// text, each block's keys with their lines, its `due:` terms parsed and its `last:` instant read; the
// gate and the due query both call it, so one grammar has one reader
pub(crate) fn read(text: &str, stages: &[String]) -> Roster {
    let mut findings: Vec<(usize, String)> = Vec::new();
    let mut out: Vec<Block> = Vec::new();
    for b in split_blocks(text) {
        let first = b[0].0;
        let mut blk = Block { first, keys: Vec::new(), due: Due::Prose, last: Last::Unread, paths: Vec::new() };
        let mut want: Vec<&str> = ORDER.to_vec();
        let (mut i, mut at) = (0usize, 0usize);
        while i < want.len() {
            let optional = OPTIONAL.contains(&want[i]);
            let Some(&(fnr, line)) = b.get(at) else {
                if !optional {
                    findings.push((first, format!("block is missing its '{}:' line", want[i])));
                }
                i += 1;
                continue;
            };
            let Some((key, val)) = key_line(line) else {
                if !optional {
                    findings.push((
                        fnr,
                        format!("expected the '{}:' line here, found a line with no '<key>:' shape", want[i]),
                    ));
                    at += 1;
                }
                i += 1;
                continue;
            };
            if key != want[i] {
                if optional {
                    i += 1;
                } else if let Some(ahead) = want[i + 1..].iter().position(|w| *w == key) {
                    for w in want[i..i + 1 + ahead].iter().filter(|w| !OPTIONAL.contains(w)) {
                        findings.push((fnr, format!("block is missing its '{}:' line before '{}:'", w, key)));
                    }
                    i += 1 + ahead;
                } else if OPTIONAL.contains(&key) {
                    findings.push((fnr, format!("'{}:' is out of order or repeated — prompt, paths and verdicts come at most once each, in that order, between 'due:' and 'last:'", key)));
                    at += 1;
                } else {
                    findings.push((fnr, format!("expected the '{}:' line here, found '{}:'", want[i], key)));
                    i += 1;
                    at += 1;
                }
                continue;
            }
            blk.keys.push((key.to_string(), val.to_string(), fnr));
            if val.is_empty() {
                let remedy = if key == "declined" { " — write the literal 'none' when nothing was declined" } else { "" };
                findings.push((fnr, format!("empty {}{}", key, remedy)));
            }
            match key {
                "due" if !val.is_empty() => match parse_due(val) {
                    Ok(d) => blk.due = d,
                    Err(e) => findings.push((fnr, e)),
                },
                "paths" if !val.is_empty() => match parse_corpus(val) {
                    Ok(Corpus::Pathspecs(ps)) => blk.paths = ps,
                    Ok(Corpus::None) => findings.push((
                        fnr,
                        "paths takes no 'none' — drop the key for a class with no machine-checkable scope".to_string(),
                    )),
                    Err(e) => findings.push((fnr, format!("paths: {}", e))),
                },
                "verdicts" => {
                    let words: Vec<&str> = val.split_whitespace().collect();
                    for (n, w) in words.iter().enumerate() {
                        if !word(w) {
                            findings.push((fnr, format!("verdicts word '{}' is off the grammar [a-z][a-z0-9-]*", w)));
                        } else if words[..n].contains(w) {
                            findings.push((fnr, format!("verdicts names '{}' twice", w)));
                        }
                    }
                }
                "last" if !val.is_empty() => {
                    if val != "never" {
                        want.extend_from_slice(&SWEPT);
                    }
                    match parse_last(val, stages) {
                        Ok(l) => blk.last = l,
                        Err(e) => findings.push((fnr, e)),
                    }
                }
                "corpus" => {
                    if let Some(list) = val.strip_prefix("surfaces:") {
                        if list.trim().is_empty() {
                            findings.push((fnr, "corpus 'surfaces:' names no surface".to_string()));
                        }
                    }
                }
                "hits" if !val.is_empty() && !val.bytes().all(|c| c.is_ascii_digit()) => {
                    findings.push((fnr, format!("hits is not a decimal integer: '{}'", val)));
                }
                _ => {}
            }
            i += 1;
            at += 1;
        }
        for &(fnr, _) in b.iter().skip(at) {
            findings.push((fnr, "stray line after the block's last key".to_string()));
        }
        out.push(blk);
    }
    findings.sort_by_key(|f| f.0);
    Roster { blocks: out, findings }
}

enum Read {
    Absent,
    Text(String),
}

fn read_file(path: &str) -> Result<Read, String> {
    match std::fs::read(path) {
        Ok(b) => Ok(Read::Text(String::from_utf8_lossy(&b).into_owned())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Read::Absent),
        Err(e) => Err(format!("{}: {}", path, e)),
    }
}

// spec: lifecycle-kit/SPEC.md §check-audit-roster — the pure half: assertions A, B and C over the
// text, returning the findings beside the read roster D and E probe
fn check(text: &str, cap: Option<usize>, stages: &[String]) -> (Vec<(usize, String)>, Roster) {
    let roster = read(text, stages);
    let mut findings = roster.findings.clone();
    // assertion B: no line exceeds the configured byte cap, skipped at `off`
    if let Some(cap) = cap {
        for (idx, line) in text.lines().enumerate().filter(|(_, l)| l.len() > cap) {
            findings.push((idx + 1, format!("line is {} bytes, over the {}-byte cap", line.len(), cap)));
        }
    }
    // assertion C: class slugs are unique
    let classes: Vec<(&str, usize)> =
        roster.blocks.iter().filter_map(|b| b.value("class").filter(|v| !v.0.is_empty())).collect();
    for (n, (c, fnr)) in classes.iter().enumerate() {
        if let Some((_, prior)) = classes[..n].iter().find(|(p, _)| p == c) {
            findings.push((*fnr, format!("duplicate class '{}' (first at line {})", c, prior)));
        }
    }
    findings.sort_by_key(|f| f.0);
    (findings, roster)
}

// spec: lifecycle-kit/SPEC.md §check-audit-roster — assertion D's state read: a data line whose
// first two fields are the iteration and the stage
fn stamped(state: &str, iteration: &str, stage: &str) -> bool {
    stages::data_lines(state).iter().any(|l| stages::stamp_iteration(l) == iteration && stages::stamp_stage(l) == stage)
}

// spec: lifecycle-kit/SPEC.md §check-audit-roster — assertion E: a prompt an index tracks, and a
// pathspec matching at least one tracked path, in the subject's index or the roster holder's; git is
// asked only where a block names one, and only of a tree that can hold it
fn resolved(roster: &Roster, file: &str) -> Result<(Vec<(usize, String)>, usize), String> {
    let mut findings = Vec::new();
    let mut probed = 0usize;
    if !roster.blocks.iter().any(|b| !b.paths.is_empty() || b.value("prompt").is_some_and(|v| !v.0.is_empty())) {
        return Ok((findings, probed));
    }
    let holder = queue::second_holder(file).map_err(|f| f.message)?;
    let indexes: Vec<Option<&str>> = std::iter::once(None).chain(holder.as_ref().map(|(h, _)| Some(h.as_str()))).collect();
    let read = holder.as_ref().map(|(h, _)| format!(" (read: the subject's index and that of {})", h)).unwrap_or_default();
    let in_any = |tracks: &dyn Fn(Option<&str>) -> Result<bool, String>| -> Result<bool, String> {
        for top in &indexes {
            if tracks(*top)? {
                return Ok(true);
            }
        }
        Ok(false)
    };
    for b in &roster.blocks {
        if let Some((p, fnr)) = b.value("prompt").filter(|v| !v.0.is_empty()) {
            probed += 1;
            let as_file = |top: Option<&str>| {
                let Some(spec) = listing::pathspec_in(top, p, true)? else { return Ok(false) };
                Ok(listing::tracked_files(top, &[&spec]).map_err(|r| r.text())?.iter().any(|f| f == p))
            };
            if !in_any(&as_file)? {
                findings.push((fnr, format!("prompt names {}, which the index does not track as a file{}", p, read)));
            }
        }
        let fnr = b.value("paths").map_or(b.first, |v| v.1);
        for p in &b.paths {
            probed += 1;
            let listed = |top: Option<&str>| {
                let Some(spec) = listing::pathspec_in(top, p, false)? else { return Ok(false) };
                Ok(!listing::tracked(top, &[&spec]).map_err(|r| r.text())?.is_empty())
            };
            if !in_any(&listed)? {
                findings.push((fnr, format!("paths pathspec '{}' matches no tracked path{}", p, read)));
            }
        }
    }
    Ok((findings, probed))
}

fn fail(msg: String, status: i32) -> i32 {
    eprintln!("check-audit-roster: {}", msg);
    status
}

pub fn run(args: &[String]) -> i32 {
    let hermetic = args.first().filter(|a| !a.is_empty()).cloned();
    let roster = match &hermetic {
        Some(p) => {
            if !Path::new(p).is_file() {
                return fail(format!("roster file not found: {}", p), exit::REFUSED);
            }
            p.clone()
        }
        None => match walk::knob_scalar("LIFECYCLE_KIT_AUDIT_ROSTER_FILE") {
            Ok(v) if v.is_empty() => {
                println!("AUDIT-ROSTER: clean (not applicable: LIFECYCLE_KIT_AUDIT_ROSTER_FILE is empty — no roster configured)");
                return 0;
            }
            Ok(v) => v,
            Err(e) => return fail(e, exit::REFUSED),
        },
    };
    let cap = match walk::knob_scalar("LIFECYCLE_KIT_AUDIT_ROSTER_LINE_CAP") {
        Ok(v) if v == "off" => None,
        Ok(v) => match v.parse::<usize>() {
            Ok(n) if n > 0 => Some(n),
            _ => {
                return fail(
                    format!("LIFECYCLE_KIT_AUDIT_ROSTER_LINE_CAP is neither a positive integer nor off: {}", v),
                    exit::REFUSED,
                )
            }
        },
        Err(e) => return fail(e, exit::REFUSED),
    };
    let held = if cap.is_some() {
        "grammar, cap and class uniqueness hold"
    } else {
        "grammar and class uniqueness hold, no line cap set"
    };
    let stage_roster = match stages::stages() {
        Ok(s) => s,
        Err(e) => return fail(e, exit::REFUSED),
    };
    let text = match read_file(&roster) {
        Ok(Read::Text(t)) => t,
        Ok(Read::Absent) => {
            println!("AUDIT-ROSTER: clean (not applicable: no roster at {} — inert)", roster);
            return 0;
        }
        Err(e) => return fail(format!("roster file not readable: {}", e), exit::INPUT),
    };

    let (mut findings, read) = check(&text, cap, &stage_roster);
    let blocks = read.blocks.len();
    let stamps: Vec<(usize, &str, &str)> = read
        .blocks
        .iter()
        .filter_map(|b| match (&b.last, b.value("last")) {
            (Last::Stamp { iteration, stage, .. }, Some((_, fnr))) if stage != "-" => {
                Some((fnr, iteration.as_str(), stage.as_str()))
            }
            _ => None,
        })
        .collect();

    let mut d_checked = 0usize;
    let mut e_probed = 0usize;
    if hermetic.is_none() {
        match resolved(&read, &roster) {
            Ok((f, n)) => {
                findings.extend(f);
                e_probed = n;
            }
            Err(e) => return fail(format!("the index could not be read for assertion E: {}", e), exit::TOOL),
        }
    }
    if hermetic.is_none() && !stamps.is_empty() {
        let queue_path = match walk::knob_scalar("LIFECYCLE_KIT_QUEUE_FILE") {
            Ok(v) => v,
            Err(e) => return fail(e, exit::REFUSED),
        };
        let current = match read_file(&queue_path) {
            Ok(Read::Text(q)) => stages::header(&q).map(stages::header_iter),
            Ok(Read::Absent) => None,
            Err(e) => return fail(format!("queue file not readable: {}", e), exit::INPUT),
        };
        if let Some(current) = current.filter(|c| !c.is_empty()) {
            let state_path = match walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE") {
                Ok(v) => v,
                Err(e) => return fail(e, exit::REFUSED),
            };
            let state = match read_file(&state_path) {
                Ok(Read::Text(s)) => s,
                Ok(Read::Absent) => String::new(),
                Err(e) => return fail(format!("state file not readable: {}", e), exit::INPUT),
            };
            // assertion D: a current-iteration last names a stage the state file stamped
            for (line, iteration, stage) in stamps.iter().filter(|s| s.1 == current) {
                d_checked += 1;
                if !stamped(&state, iteration, stage) {
                    findings.push((
                        *line,
                        format!(
                            "last names '{} {}', but {} carries no '{} {}' stamp — the named stage never ran this iteration",
                            iteration, stage, state_path, iteration, stage
                        ),
                    ));
                }
            }
        }
    }
    findings.sort_by_key(|f| f.0);

    if !findings.is_empty() {
        println!("check-audit-roster: {} finding(s) in {}:", findings.len(), roster);
        for (l, w) in &findings {
            println!("  {}:{}: {}", roster, l, w);
        }
        println!("  help: each block is 'class:', 'scope:', 'due:', then optionally 'prompt:', 'paths:' and 'verdicts:', then 'last:' and, unless last is 'never', 'corpus:', 'hits:', 'declined:' — one line each, in that order, blocks separated by a blank line; a due opening with a machine term ('<n>h', '<n>d', 'event:<name>') parses whole, terms separated by ', '; prompt a tracked file, paths tracked pathspecs in the survey record's corpus grammar, verdicts distinct [a-z][a-z0-9-]* words; hits a decimal integer, declined the literal 'none' when nothing was set aside, last '<iteration> <stage>' or '<iteration> <stage>|- <YYYY-MM-DDTHH:MM:SSZ>' naming a configured stage the state file stamped when it is the current iteration, every line within LIFECYCLE_KIT_AUDIT_ROSTER_LINE_CAP bytes unless it is off, and each class once. A sweep replaces its block's attestation lines and sends its narration to the commit message (lifecycle-kit/SPEC.md §The audit roster).");
        return 1;
    }
    if blocks == 0 {
        println!("AUDIT-ROSTER: clean (not applicable: no class block in {} — inert)", roster);
    } else if hermetic.is_some() {
        println!(
            "AUDIT-ROSTER: clean ({} block(s) in {}; {} — hermetic file argument, so no stamp or index check)",
            blocks, roster, held
        );
    } else {
        println!(
            "AUDIT-ROSTER: clean ({} block(s) in {}; {}, {} current-iteration last stamp(s) checked against the state file, {} prompt or pathspec name(s) resolved in the index)",
            blocks, roster, held, d_checked, e_probed
        );
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stages() -> Vec<String> {
        ["scope", "build", "close"].iter().map(|s| s.to_string()).collect()
    }

    fn words(f: &[(usize, String)]) -> Vec<&str> {
        f.iter().map(|x| x.1.as_str()).collect()
    }

    #[test]
    fn a_never_block_closes_after_four_keys_and_a_swept_one_after_seven() {
        let t = "# contract: x\n\nclass: a\nscope: s\ndue: d\nlast: never\n\nclass: b\nscope: s\ndue: d\nlast: it close\ncorpus: surfaces: x, y\nhits: 3\ndeclined: none\n";
        let (f, r) = check(t, Some(1500), &stages());
        assert!(f.is_empty(), "{:?}", f);
        assert_eq!(r.blocks.len(), 2);
        assert_eq!(r.blocks[1].last, Last::Stamp { iteration: "it".into(), stage: "close".into(), at: None });
    }

    #[test]
    fn a_dropped_due_an_empty_declined_and_a_stray_line_each_red() {
        let t = "class: a\nscope: s\nlast: never\n\nclass: b\nscope: s\ndue: d\nlast: it close\ncorpus: c\nhits: x\ndeclined:\nmore\n";
        let (f, _) = check(t, Some(1500), &stages());
        let w = words(&f);
        assert!(w.iter().any(|m| m.contains("missing its 'due:' line before 'last:'")));
        assert!(w.iter().any(|m| m.starts_with("empty declined")));
        assert!(w.iter().any(|m| m.contains("not a decimal integer")));
        assert!(w.iter().any(|m| m.starts_with("stray line")));
    }

    #[test]
    fn the_cap_the_stage_roster_and_class_uniqueness_are_asserted() {
        let t = format!("class: a\nscope: {}\ndue: d\nlast: it validate\ncorpus: c\nhits: 1\ndeclined: none\n\nclass: a\nscope: s\ndue: d\nlast: never\n", "x".repeat(40));
        let (f, _) = check(&t, Some(30), &stages());
        let w = words(&f);
        assert!(w.iter().any(|m| m.contains("over the 30-byte cap")));
        assert!(w.iter().any(|m| m.contains("not a configured stage")));
        assert!(w.iter().any(|m| m.starts_with("duplicate class 'a'")));
    }

    #[test]
    fn a_stamp_matches_on_the_first_two_fields_below_the_separator() {
        let s = "header\n---\nit build sid 2026-01-01 abcdef1\n";
        assert!(stamped(s, "it", "build"));
        assert!(!stamped(s, "it", "close"));
        assert!(!stamped("it build x\n", "it", "build"));
    }

    // spec: lifecycle-kit/SPEC.md §The audit roster — the three optional keys sit between due and
    // last in order, and the machine due and the timed last are read into the block
    #[test]
    fn the_optional_keys_the_machine_due_and_a_timed_last_are_read() {
        let t = "class: a\nscope: s\ndue: 48h, event:release-prep\nprompt: audits/a.md\npaths: lifecycle-kit 'docs/*.md'\nverdicts: clear findings\nlast: it - 2026-12-01T10:00:00Z\ncorpus: c\nhits: 0\ndeclined: none\n\nclass: b\nscope: s\ndue: every close\nverdicts: clear\nlast: never\n";
        let r = read(t, &stages());
        assert!(r.findings.is_empty(), "{:?}", r.findings);
        let a = &r.blocks[0];
        assert_eq!(
            a.due,
            Due::Machine(vec![
                Term::Interval { text: "48h".into(), secs: 48 * 3600 },
                Term::Event("release-prep".into())
            ])
        );
        assert_eq!(a.paths, vec!["lifecycle-kit".to_string(), "docs/*.md".to_string()]);
        assert_eq!(a.verdicts(), Some(vec!["clear".to_string(), "findings".to_string()]));
        assert_eq!(a.last, Last::Stamp { iteration: "it".into(), stage: "-".into(), at: Some(1_796_119_200) });
        assert_eq!((r.blocks[1].due.clone(), r.blocks[1].last.clone()), (Due::Prose, Last::Never));
    }

    // spec: lifecycle-kit/SPEC.md §check-audit-roster — assertion A's new refusals
    #[test]
    fn a_mixed_due_a_bad_time_a_repeated_word_and_a_misplaced_key_each_red() {
        let t = "class: a\nscope: s\ndue: 48h, every close\nverdicts: clear clear Bad\nlast: it close 2026-02-30T00:00:00Z\ncorpus: c\nhits: 0\ndeclined: none\n\nclass: b\nscope: s\ndue: 0h\npaths: x\nprompt: p.md\nlast: it -\ncorpus: c\nhits: 0\ndeclined: none\n\nclass: c\nscope: s\ndue: 7d\npaths: none\nlast: never\n";
        let r = read(t, &stages());
        let w = words(&r.findings);
        assert!(w.iter().any(|m| m.contains("'every close' is neither")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("'2026-02-30T00:00:00Z' is not a real UTC instant")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("names 'clear' twice")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("'Bad' is off the grammar")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("'prompt:' is out of order or repeated")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("stands only beside a time")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("paths takes no 'none'")), "{:?}", w);
        assert_eq!(r.blocks[1].due, Due::Prose, "a zero interval is no machine term");
    }

    #[test]
    fn a_term_is_an_interval_without_a_leading_zero_or_a_named_event() {
        assert_eq!(term("2d"), Some(Term::Interval { text: "2d".into(), secs: 172_800 }));
        for off in ["0h", "08h", "h", "2w", "event:", "event:Up", "1.5h", "99999999999999999999d"] {
            assert_eq!(term(off), None, "{}", off);
        }
        assert_eq!(parse_due("event:x, 1h, 2d").map(|d| matches!(d, Due::Machine(t) if t.len() == 3)), Ok(true));
        assert_eq!(parse_due("each release, 1h"), Ok(Due::Prose));
    }
}
