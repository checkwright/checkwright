// spec: lifecycle-kit/SPEC.md §check-audit-findings — a findings record has the shape §The findings
// record states, its verdict is one word of its class's set, and every location it cites exists in
// the tree it names
use super::audit_roster::{self, word};
use super::survey_record::is_full_sha;
use crate::emit::feature_roster::{self, CLASSES};
use crate::exit;
use crate::listing;
use crate::proc;
use crate::programs;
use crate::stages;
use crate::walk;
use std::path::{Component, Path};

const HEADER: &str = "# audit-findings v1";
const HEAD: [&str; 3] = ["class", "rev", "verdict"];

const FEATURE: &str = "feature:";

// spec: lifecycle-kit/SPEC.md §The findings record — a finding's subject, a line of a file or a
// shipped feature, its spelling the record's own
#[derive(Debug, PartialEq)]
pub(crate) enum Subject {
    Location { path: String, at: usize },
    Feature { class: &'static str, name: String },
}

impl std::fmt::Display for Subject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Subject::Location { path, at } => write!(f, "{}:{}", path, at),
            Subject::Feature { class, name } => write!(f, "{}{}/{}", FEATURE, class, name.replace(' ', "%20")),
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Cite {
    pub line: usize,
    pub subject: Subject,
    pub note: String,
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Record {
    pub class: Option<(String, usize)>,
    pub rev: Option<(String, usize)>,
    pub verdict: Option<(String, usize)>,
    pub cites: Vec<Cite>,
    pub feature_form: bool,
}

fn key_line(line: &str) -> Option<(&str, &str)> {
    let (key, val) = line.split_once(':')?;
    (!key.is_empty() && key.bytes().all(|b| b.is_ascii_lowercase())).then(|| (key, val.trim()))
}

fn line_number(n: &str) -> Option<usize> {
    n.parse::<usize>()
        .ok()
        .filter(|l| *l > 0 && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit()))
}

// spec: lifecycle-kit/SPEC.md §The findings record — the location is read first, so only a subject
// that is none and opens `feature:` is read as a feature; `None` for any other subject
fn feature_part(subject: &str) -> Option<&str> {
    match subject.rsplit_once(':') {
        Some((_, n)) if line_number(n).is_some() => None,
        _ => subject.strip_prefix(FEATURE),
    }
}

// spec: lifecycle-kit/SPEC.md §The findings record — `<class>/<name>`, `%20` the only escape
fn feature(part: &str) -> Option<Subject> {
    let (class, name) = part.split_once('/')?;
    let class = CLASSES.iter().find(|c| **c == class)?;
    let name = name.replace("%20", " ");
    (!name.trim().is_empty()).then_some(Subject::Feature { class, name })
}

// spec: lifecycle-kit/SPEC.md §The findings record — `<subject> <note>`, the note non-empty
fn cite(val: &str) -> Result<(Subject, String), String> {
    let (subject, note) = val.split_once(' ').unwrap_or((val, ""));
    if let Some(part) = feature_part(subject) {
        return match feature(part) {
            None => Err(format!("finding '{}' names no feature: '{}' is not 'feature:<class>/<name>', its class one of {}", val, subject, CLASSES.join(", "))),
            Some(_) if note.trim().is_empty() => Err(format!("finding '{}' carries no note after its feature", val)),
            Some(s) => Ok((s, note.trim().to_string())),
        };
    }
    let Some((path, n)) = subject.rsplit_once(':') else {
        return Err(format!("finding '{}' carries no '<path>:<line>' location", val));
    };
    match line_number(n) {
        _ if path.is_empty() => Err(format!("finding '{}' names no path before ':'", val)),
        None => Err(format!("finding '{}' has no positive decimal line after '{}:'", val, path)),
        Some(_) if note.trim().is_empty() => Err(format!("finding '{}' carries no note after its location", val)),
        Some(at) => Ok((Subject::Location { path: path.to_string(), at }, note.trim().to_string())),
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
                rec.feature_form |= feature_part(val.split(' ').next().unwrap_or(val)).is_some();
                match cite(val) {
                    Ok((subject, note)) => rec.cites.push(Cite { line: fnr, subject, note }),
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

// spec: lifecycle-kit/SPEC.md §check-audit-findings — assertion C's feature half: each named feature
// is a row of the running binary's roster of the working tree, whatever `rev` is
fn unshipped(rec: &Record, shipped: &[(&'static str, String)]) -> Vec<(usize, String)> {
    rec.cites
        .iter()
        .filter_map(|c| match &c.subject {
            Subject::Feature { class, name } if !shipped.iter().any(|(k, n)| k == class && n == name) => {
                Some((c.line, format!("{} is no row of the feature roster", c.subject)))
            }
            _ => None,
        })
        .collect()
}

// spec: lifecycle-kit/SPEC.md §check-audit-findings — the history the tree holds: only a full one
// makes a rev it lacks evidence
#[derive(Clone, Copy, Debug, PartialEq)]
enum History {
    Full,
    Shallow,
    Unborn,
    Absent,
}

impl History {
    fn unchecked(self) -> Option<&'static str> {
        match self {
            History::Full => None,
            History::Shallow => Some("the shallow history lacks it"),
            History::Unborn => Some("HEAD is unborn"),
            History::Absent => Some("no git repository"),
        }
    }
}

fn history(in_repo: bool) -> Result<History, String> {
    if !in_repo {
        return Ok(History::Absent);
    }
    if git_ok(&["rev-parse", "-q", "--verify", "HEAD^{commit}"])?.is_none() {
        return Ok(History::Unborn);
    }
    let shallow = git_ok(&["rev-parse", "--is-shallow-repository"])?.map(|o| String::from_utf8_lossy(&o).trim().to_string());
    match shallow.as_deref() {
        Some("true") => Ok(History::Shallow),
        Some("false") => Ok(History::Full),
        _ => Err("git could not say whether the history is shallow".to_string()),
    }
}

// spec: lifecycle-kit/SPEC.md §check-audit-findings — where no history holds `rev`, each location is
// a file under the tree's root, its line no greater than that file's line count
fn in_working_tree(rec: &Record, root: &Path) -> Result<Vec<(usize, String)>, String> {
    let mut findings = Vec::new();
    for c in &rec.cites {
        let Subject::Location { path, at } = &c.subject else { continue };
        let inside = Path::new(path).components().all(|p| matches!(p, Component::Normal(_) | Component::CurDir));
        let file = root.join(path);
        if !inside || !file.is_file() {
            findings.push((c.line, format!("{} is no file in the working tree", path)));
            continue;
        }
        let bytes = std::fs::read(&file).map_err(|e| format!("cannot read {}: {}", file.display(), e))?;
        let count = line_count(&bytes);
        if *at > count {
            findings.push((c.line, format!("{} is past the file's end — it has {} line(s) in the working tree", c.subject, count)));
        }
    }
    Ok(findings)
}

type TreeRead = (Vec<(usize, String)>, Option<&'static str>);

// spec: lifecycle-kit/SPEC.md §check-audit-findings — assertion C: the class names a roster block,
// the rev a commit, and each cited path a file at rev holding the cited line; where the history
// cannot hold `rev`, the working tree's file, and the reason `rev` went unchecked
fn tree(rec: &Record, roster: &audit_roster::Roster, root: &Path, history: History) -> Result<TreeRead, String> {
    let mut findings = Vec::new();
    if let Some((c, l)) = &rec.class {
        if !roster.blocks.iter().any(|b| b.class() == Some(c.as_str())) {
            findings.push((*l, format!("class '{}' names no block of the configured roster", c)));
        }
    }
    let Some((rev, l)) = &rec.rev else { return Ok((findings, None)) };
    if history == History::Absent || git_ok(&["cat-file", "-e", &format!("{}^{{commit}}", rev)])?.is_none() {
        let Some(why) = history.unchecked() else {
            findings.push((*l, format!("rev names no commit in this repository: {}", rev)));
            return Ok((findings, None));
        };
        findings.extend(in_working_tree(rec, root)?);
        return Ok((findings, Some(why)));
    }
    for c in &rec.cites {
        let Subject::Location { path, at } = &c.subject else { continue };
        let object = format!("{}:{}", rev, path);
        let kind = git_ok(&["cat-file", "-t", &object])?;
        if kind.as_deref().map(|k| k.strip_suffix(b"\n").unwrap_or(k)) != Some(b"blob") {
            findings.push((c.line, format!("{} is no file in rev {}'s tree", path, rev)));
            continue;
        }
        let Some(blob) = git_ok(&["cat-file", "blob", &object])? else {
            return Err(format!("git could not read {}", object));
        };
        let count = line_count(&blob);
        if *at > count {
            findings.push((c.line, format!("{} is past the file's end — it has {} line(s) at rev {}", c.subject, count, rev)));
        }
    }
    Ok((findings, None))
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

    let mut top = String::new();
    let mut hist = History::Full;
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
        let in_repo = match walk::toplevel_opt() {
            Ok(Some(t)) => {
                top = t;
                true
            }
            Ok(None) => match walk::cwd() {
                Ok(c) => {
                    top = c;
                    false
                }
                Err(e) => return fail(e, exit::TOOL),
            },
            Err(e) => return fail(e, exit::TOOL),
        };
        hist = match history(in_repo) {
            Ok(h) => h,
            Err(e) => return fail(e, exit::TOOL),
        };
        match std::fs::read(&knob) {
            Ok(b) => Some(audit_roster::read(&String::from_utf8_lossy(&b), &stage_roster)),
            Err(e) => return fail(format!("roster not readable: {}: {}", knob, e), exit::INPUT),
        }
    } else {
        None
    };

    let mut findings: Vec<String> = Vec::new();
    let (mut records, mut cites) = (0usize, 0usize);
    let mut feature_form = false;
    let mut shipped: Option<Vec<(&'static str, String)>> = None;
    let (mut unchecked, mut unchecked_records): (Option<&'static str>, usize) = (None, 0);
    for f in &files {
        let text = match std::fs::read(f) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => return fail(format!("record not readable: {}: {}", f, e), exit::INPUT),
        };
        let (rec, mut found) = read(&text);
        if let Some(rec) = rec {
            records += 1;
            cites += rec.cites.len();
            feature_form |= rec.feature_form;
            found = assemble(&rec, found, roster.as_ref(), &default_set, &severities);
            if let Some(r) = &roster {
                if rec.cites.iter().any(|c| matches!(c.subject, Subject::Feature { .. })) {
                    if shipped.is_none() {
                        shipped = match feature_roster::names_at(Path::new(&top)) {
                            Ok(n) => Some(n),
                            Err(e) => return fail(format!("the feature roster could not be read: {}", e.message), e.status()),
                        };
                    }
                    found.extend(unshipped(&rec, shipped.as_deref().unwrap_or_default()));
                }
                match tree(&rec, r, Path::new(&top), hist) {
                    Ok((t, why)) => {
                        found.extend(t);
                        if let Some(why) = why {
                            unchecked = Some(why);
                            unchecked_records += 1;
                        }
                    }
                    Err(e) => return fail(format!("a tree read failed for {}: {}", f, e), exit::TOOL),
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
        println!("  help: a findings record opens at '{}' and runs to the first blank line, fence line or end of file: 'class: <slug>', 'rev: <40-hex commit>', 'verdict: <one word of the class's verdicts, else LIFECYCLE_KIT_AUDIT_VERDICTS>', then zero or more 'finding: <path>:<line> <note>' — one record per file; under the tree check the class names a roster block, rev a commit, and each path:line a line of a file at rev, read in the working tree where no repository, an unborn HEAD or a shallow history cannot hold rev (lifecycle-kit/SPEC.md §The findings record).", HEADER);
        if feature_form {
            println!("  help: a finding may name a shipped feature in place of a location: 'finding: feature:<class>/<name> <note>', its class one of {} and its name as '--emit feature-roster' prints it, each blank written %20; under the tree check it is a row of that roster.", CLASSES.join(", "));
        }
        return 1;
    }
    let rev_note = match unchecked {
        Some(why) => format!("; rev unchecked for {} record(s): {} — its 40-hex shape held, each location read in the working tree", unchecked_records, why),
        None => String::new(),
    };
    println!("AUDIT-FINDINGS: clean ({}: {} record(s), {} finding line(s) in {} file(s){})", label, records, cites, files.len(), rev_note);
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
                Cite { line: 8, subject: Subject::Location { path: "src/a.rs".into(), at: 12 }, note: "an unchecked read".into() },
                Cite { line: 9, subject: Subject::Location { path: "docs/b.md".into(), at: 3 }, note: "stale count".into() }
            ]
        );
        assert!(!rec.feature_form);
        assert!(verdict_in(&rec, &["clear".into(), "findings".into()], "set").is_none());
    }

    // spec: lifecycle-kit/SPEC.md §The findings record — a location is read before a feature, a blank
    // in a feature's name is `%20` alone, and each subject spells back as the record wrote it
    #[test]
    fn a_subject_is_a_location_first_and_a_feature_by_its_prefix() {
        let at = |p: &str, n: usize| Subject::Location { path: p.into(), at: n };
        let f = |c: &'static str, n: &str| Subject::Feature { class: c, name: n.into() };
        for (written, want) in [
            ("feature:gate/check-a", f("gate", "check-a")),
            ("feature:arm/--emit%20audit-due", f("arm", "--emit audit-due")),
            ("feature:skill/a%21b", f("skill", "a%21b")),
            ("feature:hook/a/b", f("hook", "a/b")),
            ("feature:gate/check-a:3", at("feature:gate/check-a", 3)),
            ("feature:notes.md:12", at("feature:notes.md", 12)),
            ("docs/feature:gate/x.md:1", at("docs/feature:gate/x.md", 1)),
            ("a%20b.md:2", at("a%20b.md", 2)),
            ("gate/check-a:9", at("gate/check-a", 9)),
        ] {
            let (s, note) = cite(&format!("{} a note", written)).unwrap_or_else(|e| panic!("{}: {}", written, e));
            assert_eq!((&s, note.as_str()), (&want, "a note"), "{}", written);
            assert_eq!(s.to_string(), written);
        }
        for bad in ["feature:", "feature:gate", "feature:gate/", "feature:gate/%20", "feature:knob/x", "feature:Gate/x", "feature:/x", "feature:gate:0"] {
            let e = cite(&format!("{} a note", bad)).unwrap_err();
            assert!(e.contains("is not 'feature:<class>/<name>', its class one of gate, hook, arm, skill"), "{}: {}", bad, e);
        }
        assert!(cite("feature:gate/check-a").unwrap_err().contains("carries no note after its feature"));
        for (bad, why) in [
            ("Feature:gate/x a note", "has no positive decimal line after 'Feature:'"),
            ("docs/feature:gate/x a note", "has no positive decimal line after 'docs/feature:'"),
            ("gate/check-a a note", "carries no '<path>:<line>' location"),
        ] {
            assert!(cite(bad).unwrap_err().contains(why), "{}", bad);
        }
    }

    // spec: lifecycle-kit/SPEC.md §check-audit-findings — assertion C's feature half matches class and
    // name together and leaves a location to the read at `rev`
    #[test]
    fn a_feature_is_held_to_its_own_class_s_row() {
        let (rec, f) = read(&format!("{}\nclass: c\nrev: {}\nverdict: findings\nfinding: feature:gate/check-a x\nfinding: feature:hook/check-a x\nfinding: feature:arm/--emit%20b x\nfinding: feature:arm/--emit b x\nfinding: check-a:1 x\n", HEADER, REV));
        assert!(f.is_empty(), "{:?}", f);
        let rec = rec.unwrap();
        assert!(rec.feature_form);
        let shipped = [("gate", "check-a".to_string()), ("arm", "--emit b".to_string()), ("skill", "s".to_string()), ("skill", "s".to_string())];
        let lines: Vec<usize> = unshipped(&rec, &shipped).iter().map(|x| x.0).collect();
        assert_eq!(lines, vec![6, 8]);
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

    // spec: lifecycle-kit/SPEC.md §check-audit-findings — with no history to hold rev, a location
    // is a file under the root holding its line, and a path leaving the root is no file of it
    #[test]
    fn a_location_reads_the_working_tree_where_no_history_holds_rev() {
        let d = crate::scratch::temp(format!("checkwright-audit-worktree.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).expect("scratch");
        std::fs::write(d.join("src/a.rs"), "one\ntwo\n").expect("write");
        let (rec, _) = read(&format!("{}\nclass: c\nrev: {}\nverdict: findings\nfinding: src/a.rs:2 held\nfinding: src/a.rs:3 past\nfinding: src/b.rs:1 absent\nfinding: ../a.rs:1 outside\nfinding: src:1 a directory\n", HEADER, REV));
        let found = in_working_tree(&rec.unwrap(), &d).expect("the working tree reads");
        assert_eq!(found.iter().map(|f| f.0).collect::<Vec<_>>(), vec![6, 7, 8, 9]);
        assert!(found[0].1.contains("has 2 line(s) in the working tree"), "{:?}", found);
        assert!(words(&found[1..]).iter().all(|w| w.ends_with("is no file in the working tree")), "{:?}", found);
        assert_eq!(
            [History::Full, History::Shallow, History::Unborn, History::Absent].map(History::unchecked),
            [None, Some("the shallow history lacks it"), Some("HEAD is unborn"), Some("no git repository")]
        );
    }
}
