// spec: lifecycle-kit/SPEC.md §check-audit-findings — a findings record has the shape §The findings
// record states, its verdict is one word of its class's set, and every location it cites exists in
// the tree it names
use super::audit_roster::{self, word};
use super::survey_record::is_full_sha;
use crate::exit;
use crate::listing;
use crate::proc;
use crate::programs;
use crate::stages;
use crate::walk;

const HEADER: &str = "# audit-findings v1";
const HEAD: [&str; 3] = ["class", "rev", "verdict"];

#[derive(Debug, PartialEq)]
pub(crate) struct Cite {
    pub line: usize,
    pub path: String,
    pub at: usize,
    pub note: String,
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Record {
    pub class: Option<(String, usize)>,
    pub rev: Option<(String, usize)>,
    pub verdict: Option<(String, usize)>,
    pub cites: Vec<Cite>,
}

fn key_line(line: &str) -> Option<(&str, &str)> {
    let (key, val) = line.split_once(':')?;
    (!key.is_empty() && key.bytes().all(|b| b.is_ascii_lowercase())).then(|| (key, val.trim()))
}

// spec: lifecycle-kit/SPEC.md §The findings record — `<path>:<line> <note>`, the line a positive
// decimal and the note non-empty
fn cite(val: &str) -> Result<(String, usize, String), String> {
    let (loc, note) = val.split_once(' ').unwrap_or((val, ""));
    let Some((path, n)) = loc.rsplit_once(':') else {
        return Err(format!("finding '{}' carries no '<path>:<line>' location", val));
    };
    let line = n
        .parse::<usize>()
        .ok()
        .filter(|l| *l > 0 && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit()));
    match line {
        _ if path.is_empty() => Err(format!("finding '{}' names no path before ':'", val)),
        None => Err(format!("finding '{}' has no positive decimal line after '{}:'", val, path)),
        Some(_) if note.trim().is_empty() => Err(format!("finding '{}' carries no note after its location", val)),
        Some(l) => Ok((path.to_string(), l, note.trim().to_string())),
    }
}

// spec: lifecycle-kit/SPEC.md §check-audit-findings — assertion A: one record per file, opening at
// its header and running to the first blank line, the first fence line or the end of the file
pub(crate) fn read(text: &str) -> (Option<Record>, Vec<(usize, String)>) {
    let lines: Vec<&str> = text.lines().collect();
    let headers: Vec<usize> = (0..lines.len()).filter(|&i| lines[i].trim_end() == HEADER).collect();
    let mut findings: Vec<(usize, String)> = Vec::new();
    let Some(&open) = headers.first() else {
        findings.push((1, format!("no '{}' header — the file holds no findings record", HEADER)));
        return (None, findings);
    };
    for &extra in &headers[1..] {
        findings.push((extra + 1, format!("a second record header (first at line {}) — a file holds exactly one record", open + 1)));
    }
    let mut rec = Record::default();
    let mut want = 0usize;
    for (i, line) in lines.iter().enumerate().skip(open + 1) {
        let fnr = i + 1;
        if line.trim().is_empty() || crate::spec::fence_opening(line).is_some() || line.trim_end() == HEADER {
            break;
        }
        let Some((key, val)) = key_line(line) else {
            findings.push((fnr, "stray line inside the record (the grammar is one '<key>: <value>' line per key)".to_string()));
            continue;
        };
        if want < HEAD.len() && key != HEAD[want] {
            let Some(ahead) = HEAD[want..].iter().position(|k| *k == key) else {
                findings.push((fnr, format!("expected the '{}:' line here, found '{}:'", HEAD[want], key)));
                continue;
            };
            for k in &HEAD[want..want + ahead] {
                findings.push((fnr, format!("the record is missing its '{}:' line before '{}:'", k, key)));
            }
            want += ahead;
        }
        if want >= HEAD.len() && key != "finding" {
            findings.push((fnr, format!("'{}:' after the verdict — only 'finding:' lines follow it", key)));
            continue;
        }
        let slot = match key {
            "class" => &mut rec.class,
            "rev" => &mut rec.rev,
            "verdict" => &mut rec.verdict,
            _ => {
                match cite(val) {
                    Ok((path, at, note)) => rec.cites.push(Cite { line: fnr, path, at, note }),
                    Err(e) => findings.push((fnr, e)),
                }
                continue;
            }
        };
        want += 1;
        match key {
            _ if val.is_empty() => findings.push((fnr, format!("empty {}", key))),
            "class" if val.split_whitespace().count() != 1 => {
                findings.push((fnr, format!("class '{}' is not one slug", val)))
            }
            "rev" if !is_full_sha(val) => findings.push((fnr, format!("rev is not a full 40-hex sha: '{}'", val))),
            "verdict" if val.split_whitespace().count() != 1 || !word(val) => {
                findings.push((fnr, format!("verdict '{}' is not one word on [a-z][a-z0-9-]*", val)))
            }
            _ => *slot = Some((val.to_string(), fnr)),
        }
    }
    for key in &HEAD[want..] {
        findings.push((open + 1, format!("the record is missing its '{}:' line", key)));
    }
    findings.sort_by_key(|f| f.0);
    (Some(rec), findings)
}

// spec: lifecycle-kit/SPEC.md §check-audit-findings — assertion B over one verdict set
pub(crate) fn verdict_in(rec: &Record, set: &[String], from: &str) -> Option<(usize, String)> {
    let (v, l) = rec.verdict.as_ref()?;
    (!set.contains(v)).then(|| (*l, format!("verdict '{}' is not in {} ({})", v, from, set.join(", "))))
}

// spec: lifecycle-kit/SPEC.md §check-audit-findings — A and B over one record after the caller's own
// roster read: the verdict against its class's declared set where the roster reads, else the default
// set, then the severities, the findings sorted by line
pub(crate) fn assemble(
    rec: &Record,
    mut found: Vec<(usize, String)>,
    roster: Option<&audit_roster::Roster>,
    default_set: &[String],
    severities: &[String],
) -> Vec<(usize, String)> {
    let block = roster.and_then(|r| {
        let c = rec.class.as_ref()?;
        r.blocks.iter().find(|b| b.class() == Some(c.0.as_str()))
    });
    let declared = block.and_then(|b| b.verdicts());
    let (set, from) = match &declared {
        Some(v) => (v.as_slice(), "its class's verdicts set"),
        None => (default_set, "LIFECYCLE_KIT_AUDIT_VERDICTS"),
    };
    found.extend(verdict_in(rec, set, from));
    found.extend(severities_in(rec, severities));
    found.sort_by_key(|x| x.0);
    found
}

// spec: lifecycle-kit/SPEC.md §check-audit-findings — assertion A under a non-empty severity set:
// each note opens with one of its words, then a space
pub(crate) fn severities_in(rec: &Record, severities: &[String]) -> Vec<(usize, String)> {
    if severities.is_empty() {
        return Vec::new();
    }
    rec.cites
        .iter()
        .filter(|c| severity(&c.note, severities).is_none())
        .map(|c| {
            let first = c.note.split(' ').next().unwrap_or_default();
            (c.line, format!("note '{}' opens with '{}', no word of LIFECYCLE_KIT_AUDIT_SEVERITIES ({}) then a space", c.note, first, severities.join(", ")))
        })
        .collect()
}

// spec: lifecycle-kit/SPEC.md §The filing arm — a note's severity is its first word, its rank that
// word's place in the set, lowest first
pub(crate) fn severity(note: &str, severities: &[String]) -> Option<usize> {
    let (first, rest) = note.split_once(' ')?;
    (!rest.trim().is_empty()).then_some(())?;
    severities.iter().position(|s| s == first)
}

fn git_ok(args: &[&str]) -> Result<Option<Vec<u8>>, String> {
    proc::run(&programs::GIT, args).map(|c| c.stdout().map(<[u8]>::to_vec))
}

fn line_count(bytes: &[u8]) -> usize {
    let n = bytes.iter().filter(|b| **b == b'\n').count();
    n + usize::from(bytes.last().is_some_and(|b| *b != b'\n'))
}

// spec: lifecycle-kit/SPEC.md §check-audit-findings — assertion C: the class names a roster block,
// the rev a commit, and each cited path a file at rev holding the cited line
fn tree(rec: &Record, roster: &audit_roster::Roster) -> Result<Vec<(usize, String)>, String> {
    let mut findings = Vec::new();
    if let Some((c, l)) = &rec.class {
        if !roster.blocks.iter().any(|b| b.class() == Some(c.as_str())) {
            findings.push((*l, format!("class '{}' names no block of the configured roster", c)));
        }
    }
    let Some((rev, l)) = &rec.rev else { return Ok(findings) };
    if git_ok(&["cat-file", "-e", &format!("{}^{{commit}}", rev)])?.is_none() {
        findings.push((*l, format!("rev names no commit in this repository: {}", rev)));
        return Ok(findings);
    }
    for c in &rec.cites {
        let object = format!("{}:{}", rev, c.path);
        let kind = git_ok(&["cat-file", "-t", &object])?;
        if kind.as_deref().map(|k| k.strip_suffix(b"\n").unwrap_or(k)) != Some(b"blob") {
            findings.push((c.line, format!("{} is no file in rev {}'s tree", c.path, rev)));
            continue;
        }
        let Some(blob) = git_ok(&["cat-file", "blob", &object])? else {
            return Err(format!("git could not read {}", object));
        };
        let count = line_count(&blob);
        if c.at > count {
            findings.push((c.line, format!("{}:{} is past the file's end — it has {} line(s) at rev {}", c.path, c.at, count, rev)));
        }
    }
    Ok(findings)
}

enum Mode {
    Bare,
    Files(Vec<String>),
    Tree(String),
}

fn mode(args: &[String]) -> Result<Mode, String> {
    let args: Vec<&String> = args.iter().filter(|a| !a.is_empty()).collect();
    match args.first().map(|a| a.as_str()) {
        None => Ok(Mode::Bare),
        Some("--tree") => match &args[1..] {
            [f] if !f.starts_with('-') => Ok(Mode::Tree(f.to_string())),
            _ => Err("--tree takes exactly one record file".to_string()),
        },
        _ => match args.iter().find(|a| a.starts_with('-')) {
            Some(flag) => Err(format!("unknown flag '{}' — the forms are bare, <file>... and --tree <file>", flag)),
            None => Ok(Mode::Files(args.iter().map(|a| a.to_string()).collect())),
        },
    }
}

fn fail(msg: String, status: i32) -> i32 {
    eprintln!("check-audit-findings: {}", msg);
    status
}

pub fn run(args: &[String]) -> i32 {
    let mode = match mode(args) {
        Ok(m) => m,
        Err(e) => return fail(e, exit::REFUSED),
    };
    let default_set = match walk::knob_array("LIFECYCLE_KIT_AUDIT_VERDICTS") {
        Ok(v) => v,
        Err(e) => return fail(e, exit::REFUSED),
    };
    let severities = match walk::knob_array("LIFECYCLE_KIT_AUDIT_SEVERITIES") {
        Ok(v) => v,
        Err(e) => return fail(e, exit::REFUSED),
    };
    let (files, label, runs_c) = match &mode {
        Mode::Files(f) => (f.clone(), "file argument(s), shape and verdict against LIFECYCLE_KIT_AUDIT_VERDICTS", false),
        Mode::Tree(f) => (vec![f.clone()], "--tree, shape, verdict and tree", true),
        Mode::Bare => {
            let globs = match walk::knob_array("LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS") {
                Ok(v) => v,
                Err(e) => return fail(e, exit::REFUSED),
            };
            if globs.is_empty() {
                println!("AUDIT-FINDINGS: clean (not applicable: LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS is empty — no committed findings records)");
                return 0;
            }
            match walk::toplevel_opt() {
                Ok(Some(_)) => {}
                Ok(None) => return fail("not a git repository — bare mode reads tracked records".to_string(), exit::INPUT),
                Err(e) => return fail(e, exit::TOOL),
            }
            let specs: Vec<String> = globs.iter().map(|g| format!(":(glob){}", g)).collect();
            let refs: Vec<&str> = specs.iter().map(String::as_str).collect();
            match listing::tracked(None, &refs) {
                Ok(f) => (f, "bare, shape, verdict and tree over LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS", true),
                Err(r) => return fail(format!("the index could not be read: {}", r.text()), exit::TOOL),
            }
        }
    };

    let roster = if runs_c {
        let knob = match walk::knob_scalar("LIFECYCLE_KIT_AUDIT_ROSTER_FILE") {
            Ok(v) => v,
            Err(e) => return fail(e, exit::REFUSED),
        };
        if knob.is_empty() {
            return fail("LIFECYCLE_KIT_AUDIT_ROSTER_FILE is empty — the tree assertion reads each record's class from the roster".to_string(), exit::REFUSED);
        }
        let stage_roster = match stages::stages() {
            Ok(s) => s,
            Err(e) => return fail(e, exit::REFUSED),
        };
        match walk::toplevel_opt() {
            Ok(Some(_)) => {}
            Ok(None) => return fail("not a git repository — the tree assertion reads rev's tree".to_string(), exit::INPUT),
            Err(e) => return fail(e, exit::TOOL),
        }
        match std::fs::read(&knob) {
            Ok(b) => Some(audit_roster::read(&String::from_utf8_lossy(&b), &stage_roster)),
            Err(e) => return fail(format!("roster not readable: {}: {}", knob, e), exit::INPUT),
        }
    } else {
        None
    };

    let mut findings: Vec<String> = Vec::new();
    let (mut records, mut cites) = (0usize, 0usize);
    for f in &files {
        let text = match std::fs::read(f) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => return fail(format!("record not readable: {}: {}", f, e), exit::INPUT),
        };
        let (rec, mut found) = read(&text);
        if let Some(rec) = rec {
            records += 1;
            cites += rec.cites.len();
            found = assemble(&rec, found, roster.as_ref(), &default_set, &severities);
            if let Some(r) = &roster {
                match tree(&rec, r) {
                    Ok(t) => found.extend(t),
                    Err(e) => return fail(format!("a git read failed for {}: {}", f, e), exit::TOOL),
                }
            }
        }
        found.sort_by_key(|x| x.0);
        findings.extend(found.into_iter().map(|(l, m)| format!("{}:{}: {}", f, l, m)));
    }

    if !findings.is_empty() {
        println!("check-audit-findings: {} finding(s):", findings.len());
        for f in &findings {
            println!("  {}", f);
        }
        println!("  help: a findings record opens at '{}' and runs to the first blank line, fence line or end of file: 'class: <slug>', 'rev: <40-hex commit>', 'verdict: <one word of the class's verdicts, else LIFECYCLE_KIT_AUDIT_VERDICTS>', then zero or more 'finding: <path>:<line> <note>' — one record per file; under the tree check the class names a roster block, rev a commit, and each path:line a line of a file at rev (lifecycle-kit/SPEC.md §The findings record).", HEADER);
        return 1;
    }
    println!("AUDIT-FINDINGS: clean ({}: {} record(s), {} finding line(s) in {} file(s))", label, records, cites, files.len());
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(f: &[(usize, String)]) -> Vec<&str> {
        f.iter().map(|x| x.1.as_str()).collect()
    }

    const REV: &str = "0123456789abcdef0123456789abcdef01234567";

    // spec: lifecycle-kit/SPEC.md §The findings record — a fenced record after a preamble reads to
    // its fence, and the postscript is never read
    #[test]
    fn a_fenced_record_after_a_preamble_reads_to_its_fence() {
        let t = format!("The sweep found two.\n\n```\n{}\nclass: weekly\nrev: {}\nverdict: findings\nfinding: src/a.rs:12 an unchecked read\nfinding: docs/b.md:3 stale count\n```\n\npostscript: x\n", HEADER, REV);
        let (rec, f) = read(&t);
        assert!(f.is_empty(), "{:?}", f);
        let rec = rec.unwrap();
        assert_eq!(rec.class.as_ref().map(|c| c.0.as_str()), Some("weekly"));
        assert_eq!(
            rec.cites,
            vec![
                Cite { line: 8, path: "src/a.rs".into(), at: 12, note: "an unchecked read".into() },
                Cite { line: 9, path: "docs/b.md".into(), at: 3, note: "stale count".into() }
            ]
        );
        assert!(verdict_in(&rec, &["clear".into(), "findings".into()], "set").is_none());
    }

    // spec: lifecycle-kit/SPEC.md §check-audit-findings — assertion A's refusals
    #[test]
    fn a_second_header_a_dropped_rev_a_two_word_verdict_and_a_bad_finding_each_red() {
        let t = format!("{}\nclass: weekly\nverdict: clear findings\nfinding: src/a.rs a note\nfinding: src/a.rs:0 a note\nfinding: src/a.rs:4\nnot a key\n\n{}\n", HEADER, HEADER);
        let (_, f) = read(&t);
        let w = words(&f);
        assert!(w.iter().any(|m| m.contains("a second record header")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("missing its 'rev:' line before 'verdict:'")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("is not one word")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("carries no '<path>:<line>' location")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("no positive decimal line")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("carries no note")), "{:?}", w);
        assert!(w.iter().any(|m| m.starts_with("stray line")), "{:?}", w);
        assert!(w.iter().any(|m| m.contains("missing its 'rev:' line")), "{:?}", w);
        assert_eq!(read("prose only\n").1.len(), 1);
    }

    #[test]
    fn a_verdict_off_its_set_reds_and_a_file_counts_its_last_line() {
        let (rec, _) = read(&format!("{}\nclass: c\nrev: {}\nverdict: maybe\n", HEADER, REV));
        assert!(verdict_in(&rec.unwrap(), &["clear".into()], "set").is_some_and(|f| f.1.contains("'maybe' is not in set")));
        assert_eq!((line_count(b""), line_count(b"a\nb\n"), line_count(b"a\nb")), (0, 2, 2));
    }

    // spec: lifecycle-kit/SPEC.md §check-audit-findings — assertion A's severity word, read only
    // under a non-empty set
    #[test]
    fn a_note_opens_with_a_severity_word_only_under_a_set() {
        let (rec, _) = read(&format!("{}\nclass: c\nrev: {}\nverdict: findings\nfinding: a.rs:1 high a leak\nfinding: a.rs:2 a leak\nfinding: a.rs:3 urgent a leak\nfinding: a.rs:4 low\n", HEADER, REV));
        let rec = rec.unwrap();
        assert!(severities_in(&rec, &[]).is_empty());
        let set: Vec<String> = ["low", "high"].iter().map(|s| s.to_string()).collect();
        let lines: Vec<usize> = severities_in(&rec, &set).iter().map(|f| f.0).collect();
        assert_eq!(lines, vec![6, 7, 8]);
        assert_eq!((severity("high a leak", &set), severity("low x", &set)), (Some(1), Some(0)));
    }

    #[test]
    fn the_three_forms_parse_and_a_stray_flag_refuses() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(matches!(mode(&s(&[])), Ok(Mode::Bare)));
        assert!(matches!(mode(&s(&["a", "b"])), Ok(Mode::Files(f)) if f.len() == 2));
        assert!(matches!(mode(&s(&["--tree", "r.txt"])), Ok(Mode::Tree(_))));
        for bad in [&["--tree"][..], &["--tree", "a", "b"], &["a", "--x"]] {
            assert!(mode(&s(bad)).is_err(), "{:?}", bad);
        }
    }
}
