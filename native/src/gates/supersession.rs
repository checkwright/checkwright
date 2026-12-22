// spec: canon-kit/SPEC.md §check-supersession — every subject the supersession record declares is
// gone once the task it is bound to resolves closed
use crate::exit::{self, Fault};
use crate::{listing, proc, programs, spec, walk};
use std::collections::HashSet;
use std::path::Path;

const FILE: &str = "CANON_KIT_SUPERSESSION_FILE";
const PROBE_CMD: &str = "CANON_KIT_SUPERSESSION_PROBE_CMD";
const PROBE_TIMEOUT: &str = "CANON_KIT_SUPERSESSION_PROBE_TIMEOUT";
const BUILT_IN: &[&str] = &["path", "spelling", "branch", "worktree"];
const VALVE: &str = "supersession-exempt:";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-supersession: {}", e);
            e.status()
        }
    }
}

#[derive(Debug, PartialEq)]
struct Subject {
    line: usize,
    kind: String,
    subject: String,
    binding: String,
}

#[derive(Debug, PartialEq)]
struct Record {
    blocks: usize,
    subjects: Vec<Subject>,
}

fn is_kind(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty() && b[0].is_ascii_lowercase() && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

// spec: canon-kit/SPEC.md §check-supersession — `<key>: <value>`, the value trimmed
fn field(line: &str) -> Option<(&str, &str)> {
    let (key, rest) = line.split_once(": ").or_else(|| line.strip_suffix(':').map(|k| (k, "")))?;
    Some((key, rest.trim()))
}

// spec: canon-kit/SPEC.md §check-supersession — the record grammar; a line off it is refused with its number
fn parse(text: &str) -> Result<Record, (usize, String)> {
    let mut out = Record { blocks: 0, subjects: Vec::new() };
    let mut task: Option<(usize, String)> = None;
    let mut in_block = false;
    let mut block_subjects = 0usize;
    let mut bound_above = true;
    let close = |task: &Option<(usize, String)>, n: usize| -> Result<(), (usize, String)> {
        match task {
            Some((at, slug)) if n == 0 => Err((*at, format!("task: {} names no subject line", slug))),
            _ => Ok(()),
        }
    };
    for (i, raw) in text.lines().enumerate() {
        let ln = i + 1;
        let trimmed = raw.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        if trimmed.is_empty() {
            if in_block {
                close(&task, block_subjects)?;
            }
            in_block = false;
            continue;
        }
        let indented = raw.starts_with(' ') || raw.starts_with('\t');
        if indented {
            let Some(("deleted-by", slug)) = field(trimmed) else {
                return Err((ln, "an indented line is a 'deleted-by: <slug>' line only".to_string()));
            };
            if !in_block || block_subjects == 0 || bound_above {
                return Err((ln, "deleted-by: has no subject line above it to bind".to_string()));
            }
            if !spec::is_slug(slug) {
                return Err((ln, format!("deleted-by: '{}' is not a slug ([a-z0-9][a-z0-9-]*)", slug)));
            }
            if let Some(s) = out.subjects.last_mut() {
                s.binding = slug.to_string();
            }
            bound_above = true;
            continue;
        }
        let Some((key, value)) = field(trimmed) else {
            return Err((ln, "not a '<kind>: <subject>' line".to_string()));
        };
        if key == "task" {
            if in_block {
                close(&task, block_subjects)?;
            }
            if !spec::is_slug(value) {
                return Err((ln, format!("task: '{}' is not a slug ([a-z0-9][a-z0-9-]*)", value)));
            }
            task = Some((ln, value.to_string()));
            in_block = true;
            block_subjects = 0;
            bound_above = true;
            out.blocks += 1;
            continue;
        }
        if !in_block {
            return Err((ln, "a subject line before its block's task: line".to_string()));
        }
        if key == "deleted-by" {
            return Err((ln, "deleted-by: is indented under the subject line it binds".to_string()));
        }
        if !is_kind(key) {
            return Err((ln, format!("kind '{}' is not [a-z][a-z0-9-]*", key)));
        }
        if value.is_empty() {
            return Err((ln, format!("{}: names an empty subject", key)));
        }
        let binding = task.as_ref().map(|(_, s)| s.clone()).unwrap_or_default();
        out.subjects.push(Subject { line: ln, kind: key.to_string(), subject: value.to_string(), binding });
        block_subjects += 1;
        bound_above = false;
    }
    if in_block {
        close(&task, block_subjects)?;
    }
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-supersession — one line, `present` or `gone`; a carriage return before
// the newline is whitespace
fn probe_answer(text: &str) -> Option<bool> {
    let line = text.strip_suffix('\n').unwrap_or(text);
    if line.contains('\n') {
        return None;
    }
    match line.split_ascii_whitespace().collect::<Vec<_>>().as_slice() {
        ["present"] => Some(true),
        ["gone"] => Some(false),
        _ => None,
    }
}

// spec: canon-kit/SPEC.md §check-supersession — `refs/heads/<name>`, or `refs/remotes/<remote>/<name>`
fn branch_present(refs: &[String], name: &str) -> bool {
    refs.iter().any(|r| {
        r.strip_prefix("refs/heads/") == Some(name)
            || r.strip_prefix("refs/remotes/")
                .and_then(|rest| rest.strip_suffix(name))
                .and_then(|remote| remote.strip_suffix('/'))
                .is_some_and(|remote| !remote.is_empty() && !remote.contains('/'))
    })
}

fn git_out(args: &[&str]) -> Result<String, Fault> {
    let done = proc::run(&programs::GIT, args).map_err(Fault::tool)?;
    match done.stdout() {
        Some(b) => Ok(String::from_utf8_lossy(b).into_owned()),
        None => Err(Fault::tool(format!(
            "git {} failed ({}) — the subjects could not be probed; treating as failure (not clean)",
            args.join(" "),
            done.failure_report().unwrap_or_default()
        ))),
    }
}

fn first_at(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

// spec: canon-kit/SPEC.md §check-supersession — the lines a reasoned valve holds out and the lines a
// reasonless one marks, each its own line and the one below
fn valves(bytes: &[u8]) -> (HashSet<usize>, HashSet<usize>) {
    super::task_path_claim::valve_windows(&String::from_utf8_lossy(bytes), VALVE)
}

// spec: canon-kit/SPEC.md §check-supersession — one tree the built-in kinds are probed in, the scan
// root (`top` none) or the record's own repository; each input is read once per run and only for a
// kind an armed subject names
struct Tree<'a> {
    top: Option<&'a str>,
    root: &'a str,
    record: String,
    corpus: Option<Vec<(String, Vec<u8>)>>,
    refs: Option<Vec<String>>,
    worktrees: Option<Vec<std::path::PathBuf>>,
}

// spec: canon-kit/SPEC.md §check-supersession — a built-in kind's answer over every tree; `Nowhere` is
// a path no tree can hold, which nothing read here can prove gone
enum Answer {
    Gone,
    Present(String),
    Nowhere,
}

struct Probes<'a> {
    root: &'a str,
    trees: Vec<Tree<'a>>,
    probe: Vec<String>,
    secs: u64,
    valved: usize,
}

fn same_place(a: &str) -> std::path::PathBuf {
    let p = std::path::PathBuf::from(a);
    walk::canonical_path(&p).unwrap_or(p)
}

impl<'a> Tree<'a> {
    fn new(top: Option<&'a str>, root: &'a str, record: String) -> Self {
        Tree { top, root, record, corpus: None, refs: None, worktrees: None }
    }

    fn under_root(&self, p: &str) -> String {
        if self.root == "." || walk::path_root(p).is_some() {
            p.to_string()
        } else {
            format!("{}/{}", self.root.trim_end_matches('/'), p)
        }
    }

    // spec: canon-kit/SPEC.md §check-supersession — whether the path can lie in this tree: git errors on
    // one outside the repository it is asked in, so an absolute or climbing path needs an ancestor there
    fn can_hold(&self, subject: &str) -> Result<bool, Fault> {
        let p = self.under_root(subject);
        if walk::path_root(&p).is_none() && !p.split('/').any(|s| s == "..") {
            return Ok(true);
        }
        let (base, top) = match self.top {
            Some(t) => (t.to_string(), t.to_string()),
            None => match walk::toplevel_opt().map_err(Fault::tool)? {
                Some(top) => (walk::cwd().map_err(Fault::tool)?, top),
                None => return Ok(true),
            },
        };
        let top = same_place(&top);
        let abs = walk::abs_against(&base, &p);
        Ok(Path::new(&abs).ancestors().any(|a| same_place(&a.display().to_string()) == top))
    }

    fn git(&self, args: &[&str]) -> Result<String, Fault> {
        let mut argv: Vec<&str> = self.top.map(|t| vec!["-C", t]).unwrap_or_default();
        argv.extend_from_slice(args);
        git_out(&argv)
    }

    fn on_disk(&self, p: &str) -> String {
        self.top.map_or_else(|| p.to_string(), |t| format!("{}/{}", t, p))
    }

    fn spelling_files(&self) -> Result<Vec<(String, Vec<u8>)>, Fault> {
        let mut held: Vec<String> = spec::amendments_strict(self.top.unwrap_or(self.root))
            .map_err(Fault::input)?
            .into_iter()
            .map(|p| {
                let p = p.display().to_string();
                let tail = self.top.and_then(|t| walk::rel_under(t, &p).map(str::to_string));
                tail.unwrap_or_else(|| spec::strip_dot_slash(&p))
            })
            .collect();
        held.push(self.record.clone());
        let mut files = Vec::new();
        for p in listing::on_disk(self.top, spec::spelling_corpus(self.top, self.root, &held, "spelling corpus")?) {
            let p = self.on_disk(&p);
            if !Path::new(&p).is_file() {
                continue;
            }
            let bytes = std::fs::read(&p).map_err(|e| Fault::input(format!("cannot read {}: {}", p, e)))?;
            files.push((p, bytes));
        }
        Ok(files)
    }

    // spec: canon-kit/SPEC.md §check-supersession — `Some` for a present subject, holding what the
    // finding adds: a spelling's first surface, and the repository where it is the record's own
    fn present(&mut self, s: &Subject, valved: &mut usize) -> Result<Option<String>, Fault> {
        let here = self.top.map(|t| format!("; held by {}", t)).unwrap_or_default();
        match s.kind.as_str() {
            "path" => {
                if !self.can_hold(&s.subject)? {
                    return Ok(None);
                }
                let spec = format!(":(literal){}", self.under_root(&s.subject));
                let hits = listing::tracked(self.top, &[spec.as_str()]).map_err(|e| Fault::tool(e.text()))?;
                Ok((!hits.is_empty()).then_some(here))
            }
            "spelling" => {
                if self.corpus.is_none() {
                    self.corpus = Some(self.spelling_files()?);
                }
                let needle = s.subject.as_bytes();
                for (p, bytes) in self.corpus.iter().flatten() {
                    let mut windows = None;
                    let mut from = 0;
                    while let Some(at) = first_at(&bytes[from..], needle).map(|k| from + k) {
                        let line = bytes[..at].iter().filter(|b| **b == b'\n').count() + 1;
                        let (held, reasonless) = windows.get_or_insert_with(|| valves(bytes));
                        if held.contains(&line) {
                            *valved += 1;
                            from = at + needle.len();
                            continue;
                        }
                        let bare = if reasonless.contains(&line) { " (its supersession-exempt valve carries no reason)" } else { "" };
                        return Ok(Some(format!("; first at {}:{}{}", p, line, bare)));
                    }
                }
                Ok(None)
            }
            "branch" => {
                if self.refs.is_none() {
                    let text = self.git(&["for-each-ref", "--format=%(refname)", "refs/heads/", "refs/remotes/"])?;
                    self.refs = Some(text.lines().map(str::to_string).collect());
                }
                Ok(branch_present(self.refs.as_deref().unwrap_or_default(), &s.subject).then_some(here))
            }
            _ => {
                if self.worktrees.is_none() {
                    let text = self.git(&["worktree", "list", "--porcelain"])?;
                    let listed = text.lines().filter_map(|l| l.strip_prefix("worktree ")).map(same_place).collect();
                    self.worktrees = Some(listed);
                }
                let base = match self.top {
                    Some(t) => t.to_string(),
                    None => walk::abs_against(&walk::cwd().map_err(Fault::tool)?, self.root),
                };
                let want = same_place(&walk::abs_against(&base, &s.subject));
                Ok(self.worktrees.iter().flatten().any(|w| *w == want).then_some(here))
            }
        }
    }
}

impl Probes<'_> {
    // spec: canon-kit/SPEC.md §check-supersession — a built-in kind is present where any tree has it,
    // and gone where none does; a consumer kind is its probe's one answer
    fn present(&mut self, s: &Subject) -> Result<Answer, Fault> {
        match s.kind.as_str() {
            k if BUILT_IN.contains(&k) => {
                let mut asked = k != "path";
                for tree in &mut self.trees {
                    if let Some(at) = tree.present(s, &mut self.valved)? {
                        return Ok(Answer::Present(at));
                    }
                    asked = asked || tree.can_hold(&s.subject)?;
                }
                Ok(if asked { Answer::Gone } else { Answer::Nowhere })
            }
            _ => {
                let failed = |what: String| format!("{}: the probe of {} {} {} — treating as failure (not clean)", PROBE_CMD, s.kind, s.subject, what);
                let mut args: Vec<&str> = self.probe[1..].iter().map(String::as_str).collect();
                args.push(&s.kind);
                args.push(&s.subject);
                let bytes = proc::consumer_spawn("CANON_KIT_SUPERSESSION_PROBE_CMD", PROBE_TIMEOUT, &self.probe[0], &args, self.secs, Path::new(self.root), failed)?;
                let text = String::from_utf8_lossy(&bytes);
                let Some(present) = probe_answer(&text) else {
                    return Err(Fault::input(format!(
                        "{}: the probe of {} {} printed '{}', not one line of 'present' or 'gone' — treating as failure (not clean)",
                        PROBE_CMD,
                        s.kind,
                        s.subject,
                        text.trim_end()
                    )));
                };
                Ok(if present { Answer::Present(String::new()) } else { Answer::Gone })
            }
        }
    }
}

fn state(t: spec::Task) -> String {
    match t {
        spec::Task::Closed(None) => "closed".to_string(),
        spec::Task::Closed(Some(spec::TaskClass::Once)) => "closed (once)".to_string(),
        spec::Task::Closed(Some(spec::TaskClass::Reusable)) => "closed (reusable)".to_string(),
        _ => "unresolved".to_string(),
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let file = crate::walk::knob_scalar(FILE).map_err(Fault::refused)?;
    if file.is_empty() {
        println!("SUPERSESSION: clean (not applicable: {} is empty — no supersession record names a subject to prove gone)", FILE);
        return Ok(0);
    }
    let text = exit::read_configured(&file, "supersession record")?;
    let record = parse(&text).map_err(|(n, why)| Fault::refused(format!("{}:{}: {}", file, n, why)))?;
    let probe = spec::command(PROBE_CMD).map_err(Fault::refused)?;
    if probe.iter().all(String::is_empty) {
        if let Some(s) = record.subjects.iter().find(|s| !BUILT_IN.contains(&s.kind.as_str())) {
            return Err(Fault::refused(format!(
                "{}:{}: kind '{}' is no built-in kind ({}) and {} is empty — an unprobed subject would read as gone; set the probe command or use a built-in kind",
                file,
                s.line,
                s.kind,
                BUILT_IN.join(", "),
                PROBE_CMD
            )));
        }
    }
    let raw = crate::walk::knob_scalar(PROBE_TIMEOUT).map_err(Fault::refused)?;
    let secs: u64 = spec::knob_int(PROBE_TIMEOUT, &raw)?;
    // spec: canon-kit/SPEC.md §check-supersession — here the record is the subject and the consumer named
    // it, so a record no task source can arm is refused rather than read clean
    let tasks = match spec::TaskResolver::open(root, None)? {
        spec::OpenedTasks::Resolver(r) => r,
        spec::OpenedTasks::NoQueue(queue) => {
            return Err(Fault::refused(format!(
                "no task source: nothing at the queue path {} and CANON_KIT_TASK_LOOKUP_CMD is empty — no task in {} could arm",
                queue, file
            )));
        }
    };

    let mut answers: Vec<(String, spec::Task)> = Vec::new();
    for s in &record.subjects {
        if !answers.iter().any(|(b, _)| *b == s.binding) {
            answers.push((s.binding.clone(), tasks.resolve(&s.binding)?));
        }
    }
    let holder = crate::queue::second_holder(&file)?;
    let mut trees = vec![Tree::new(None, root, walk::toplevel_relative(&file))];
    trees.extend(holder.as_ref().map(|(top, record)| Tree::new(Some(top), ".", record.clone())));
    let mut probes = Probes { root, trees, probe, secs, valved: 0 };
    let mut findings: Vec<String> = Vec::new();
    let (mut gone, mut pending) = (0usize, 0usize);
    let mut spelled = false;
    for s in &record.subjects {
        let answer = answers.iter().find(|(b, _)| *b == s.binding).map(|(_, t)| *t).unwrap_or(spec::Task::Unknown);
        if matches!(answer, spec::Task::Live(_)) {
            pending += 1;
            continue;
        }
        match probes.present(s)? {
            Answer::Gone => gone += 1,
            Answer::Nowhere => findings.push(format!(
                "{}:{}: path {} lies outside every repository this run reads, so nothing here can prove it gone — name a path inside one",
                file, s.line, s.subject
            )),
            Answer::Present(at) => {
                spelled |= s.kind == "spelling";
                findings.push(format!(
                    "{}:{}: {} {} is still present — {} {}{}",
                    file,
                    s.line,
                    s.kind,
                    s.subject,
                    s.binding,
                    state(answer),
                    at
                ));
            }
        }
    }

    if !findings.is_empty() {
        println!("SUPERSESSION: {} violation(s):", findings.len());
        for f in &findings {
            println!("  {}", f);
        }
        // spec: canon-kit/SPEC.md §check-supersession — a spelling finding names both ways to keep a
        // mention: the valve where the file can be edited, the exclude knob where it cannot
        let keep = if spelled {
            " A spelling a file must keep takes a `supersession-exempt: <reason>` valve on its line or the line above; a file you cannot edit, such as a hash-pinned migration, is held out whole by CANON_KIT_RETIRED_SPELLING_EXCLUDE."
        } else {
            ""
        };
        println!("  help: a subject arms once its task resolves closed or unknown, and must then be gone — delete the superseded path, spelling, branch or worktree (or the consumer's own subject), or correct a mistyped slug; the block stays as a guard against the subject coming back until you delete it.{}", keep);
        return Ok(1);
    }
    println!(
        "SUPERSESSION: clean ({} block(s) in {}; {} subject(s) armed and gone, {} pending, {} occurrence(s) valved, through {})",
        record.blocks,
        file,
        gone,
        pending,
        probes.valved,
        tasks.source()
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn subj(line: usize, kind: &str, subject: &str, binding: &str) -> Subject {
        Subject { line, kind: kind.to_string(), subject: subject.to_string(), binding: binding.to_string() }
    }

    #[test]
    fn a_block_of_each_kind_and_a_deleted_by_binding_parse() {
        let text = "task: retire-x\npath: old/tool.sh\nspelling: the old phrase\n  deleted-by: drop-backup\nbranch: feature/x\nworktree: ../wt\ntable: legacy_rows\n";
        let r = parse(text).unwrap();
        assert_eq!(r.blocks, 1);
        assert_eq!(
            r.subjects,
            vec![
                subj(2, "path", "old/tool.sh", "retire-x"),
                subj(3, "spelling", "the old phrase", "drop-backup"),
                subj(5, "branch", "feature/x", "retire-x"),
                subj(6, "worktree", "../wt", "retire-x"),
                subj(7, "table", "legacy_rows", "retire-x"),
            ]
        );
    }

    #[test]
    fn a_comment_and_a_trailing_blank_are_ignored_and_a_blank_line_between_blocks_is_optional() {
        let text = "# contract: x\n\ntask: a\n  # note\npath: p\n\ntask: b\nspelling: s\n\n\n";
        let r = parse(text).unwrap();
        assert_eq!(r.blocks, 2);
        assert_eq!(r.subjects, vec![subj(5, "path", "p", "a"), subj(8, "spelling", "s", "b")]);
    }

    #[test]
    fn an_indented_line_with_no_subject_above_it_is_refused() {
        assert_eq!(parse("task: a\n  deleted-by: b\npath: p\n").unwrap_err().0, 2);
        assert_eq!(parse("task: a\npath: p\n  deleted-by: b\n  deleted-by: c\n").unwrap_err().0, 4);
        assert_eq!(parse("task: a\npath: p\n  path: q\n").unwrap_err().0, 3);
    }

    #[test]
    fn a_subject_before_any_task_and_a_task_with_no_subject_are_refused() {
        assert_eq!(parse("path: p\n").unwrap_err().0, 1);
        assert_eq!(parse("task: a\n\ntask: b\npath: p\n").unwrap_err().0, 1);
        assert_eq!(parse("task: a\npath: p\n\ntask: b\n").unwrap_err().0, 4);
        assert_eq!(parse("task: a\ntask: b\npath: q\n").unwrap_err().0, 1);
    }

    #[test]
    fn a_task_line_closes_the_open_block_so_the_union_merged_shape_parses() {
        let r = parse("task: a\npath: p\ntask: b\npath: q\n  deleted-by: c\ntask: d\nspelling: s\n").unwrap();
        assert_eq!(r.blocks, 3);
        assert_eq!(r.subjects, vec![subj(2, "path", "p", "a"), subj(4, "path", "q", "c"), subj(7, "spelling", "s", "d")]);
        assert_eq!(parse("task: a\npath: p\ntask: B\npath: q\n").unwrap_err().0, 3);
    }

    #[test]
    fn a_kind_off_the_grammar_and_an_empty_subject_are_refused() {
        assert_eq!(parse("task: a\nPath: p\n").unwrap_err().0, 2);
        assert_eq!(parse("task: a\n9path: p\n").unwrap_err().0, 2);
        assert_eq!(parse("task: a\npath:p\n").unwrap_err().0, 2);
        assert_eq!(parse("task: a\npath: \n").unwrap_err().0, 2);
        assert_eq!(parse("task: a\npath:\n").unwrap_err().0, 2);
        assert_eq!(parse("task: a\ndeleted-by: b\n").unwrap_err().0, 2);
    }

    #[test]
    fn a_slug_off_the_binding_grammar_is_refused() {
        assert_eq!(parse("task: Retire\npath: p\n").unwrap_err().0, 1);
        assert_eq!(parse("task: a b\npath: p\n").unwrap_err().0, 1);
        assert_eq!(parse("task: a\npath: p\n  deleted-by: -x\n").unwrap_err().0, 3);
    }

    #[test]
    fn the_probe_answer_is_one_line_of_present_or_gone() {
        assert_eq!(probe_answer("present\n"), Some(true));
        assert_eq!(probe_answer("gone"), Some(false));
        assert_eq!(probe_answer("gone\r\n"), Some(false));
        assert_eq!(probe_answer(""), None);
        assert_eq!(probe_answer("gone\npresent\n"), None);
        assert_eq!(probe_answer("absent\n"), None);
    }

    #[test]
    fn a_valve_holds_its_own_line_and_the_one_below_and_a_reasonless_one_holds_nothing() {
        let (held, reasonless) = valves(b"<!-- supersession-exempt: a migration note -->\nkept\nflagged\n<!-- supersession-exempt: -->\nbare\n");
        assert!(held.contains(&1) && held.contains(&2));
        assert!(!held.contains(&3), "a valve two lines above an occurrence exempts nothing");
        assert!(!held.contains(&4) && !held.contains(&5));
        assert!(reasonless.contains(&4) && reasonless.contains(&5));
    }

    #[test]
    fn a_branch_is_a_local_head_or_a_remote_tracking_ref_of_one_remote() {
        let refs: Vec<String> = ["refs/heads/main", "refs/remotes/origin/feature/x", "refs/remotes/up/stale"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(branch_present(&refs, "main"));
        assert!(branch_present(&refs, "feature/x"));
        assert!(branch_present(&refs, "stale"));
        assert!(!branch_present(&refs, "x"));
        assert!(!branch_present(&refs, "origin/feature/x"));
    }
}
