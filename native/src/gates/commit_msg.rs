// spec: gate-sdk/SPEC.md §check-commit-msg — the commit message matches no banned pattern, the
// leak guard for the message surface the pre-commit hook never sees
use crate::deny_terms::{self, Rule, RETIRED_ID};
use crate::exit::{self, Fault};
use crate::fresh;
use crate::lexicon;
use crate::proc;
use crate::programs;
use crate::walk;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

// spec: gate-sdk/SPEC.md §check-commit-msg — one helper both commit-msg-tier gates print, so the
// remedy cannot drift apart between two refusals that fire at the same moment
pub(super) const REISSUE_REMEDY: [&str; 3] = [
    "  next: re-issue `git commit` — NOT `git commit --amend`. This hook refuses",
    "        before your commit object exists, so an amend rewrites the commit",
    "        already at HEAD, which under a shared index may be another session's.",
];

pub(super) fn print_reissue_remedy() {
    for line in REISSUE_REMEDY {
        println!("{}", line);
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the range mode's remedy, shared as the re-issue one
// is: a judged commit already exists, so the repair is a rewrite
pub(super) const REWRITE_REMEDY: [&str; 2] = [
    "  next: reword each named commit before it is pushed (`git rebase -i <base>`); for a",
    "        commit already pushed, follow the repository's own history-rewrite process.",
];

// spec: gate-sdk/SPEC.md §check-identity — the ident variant: the rewrite resets the ident in
// place of rewording the message, beside the same already-pushed clause
pub(super) const IDENT_REWRITE_REMEDY: [&str; 2] = [
    "  next: reset each named commit's ident before it is pushed (`git rebase <base> --exec 'git commit --amend --no-edit --reset-author'`);",
    "        for a commit already pushed, follow the repository's own history-rewrite process.",
];

pub(super) enum Rewrite {
    Reword,
    Ident,
}

pub(super) fn print_rewrite_remedy(kind: Rewrite) {
    let lines = match kind {
        Rewrite::Reword => &REWRITE_REMEDY,
        Rewrite::Ident => &IDENT_REWRITE_REMEDY,
    };
    for line in lines {
        println!("{}", line);
    }
}

pub(super) const RANGE_FLAG: &str = "--range";

// spec: gate-sdk/SPEC.md §check-commit-msg — one commit of a range: the abbreviated name its
// records carry, its stored message, its first parent, `None` for a root commit or a record, and
// its stored author and committer emails, empty for a record
pub(super) struct Commit {
    pub short: String,
    pub message: String,
    pub parent: Option<String>,
    pub author: String,
    pub committer: String,
}

impl Commit {
    pub(super) fn record(short: &str, message: &str) -> Commit {
        Commit { short: short.to_string(), message: message.to_string(), parent: None, author: String::new(), committer: String::new() }
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the `rev-list` format's fields in the order `read_range`
// reads them: abbreviated hash, parents, author email, committer email, message
const FIELDS: [&str; 5] = ["%h", "%p", "%ae", "%ce", "%B"];

// spec: gate-sdk/SPEC.md §check-commit-msg — the range value, refused where absent or where git
// would read it as an option
pub(super) fn range_value<'a>(gate: &str, args: &'a [String]) -> Result<&'a str, i32> {
    match args.first() {
        None => {
            eprintln!("{}: {} needs a revision range", gate, RANGE_FLAG);
            Err(exit::REFUSED)
        }
        Some(v) if v.starts_with('-') => {
            eprintln!("{}: {} value opens '-', which git would read as an option: {}", gate, RANGE_FLAG, v);
            Err(exit::REFUSED)
        }
        Some(v) => Ok(v),
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — every commit `git rev-list --reverse` lists for the
// range, oldest first, each with its abbreviated parents and its stored message: one spawn,
// NUL-fenced fields, since a message cannot hold a NUL
pub(super) fn read_range(gate: &str, label: &str, range: &str) -> Result<Vec<Commit>, i32> {
    let format = format!("--format=%x00{}%x00", FIELDS.join("%x00"));
    let done = proc::run(&programs::GIT, &["rev-list", "--reverse", &format, range, "--"]).map_err(|e| {
        eprintln!("{}: {}", gate, e);
        eprintln!("{}: {}", label, fresh::fail_closed("git", Some(exit::INPUT)));
        exit::INPUT
    })?;
    let Some(out) = done.stdout() else {
        eprintln!(
            "{}: git cannot resolve the range {} ({})",
            gate,
            range,
            done.failure_report().unwrap_or_default()
        );
        return Err(exit::REFUSED);
    };
    let text = String::from_utf8_lossy(out);
    let fields: Vec<&str> = text.split('\0').collect();
    Ok(fields
        .get(1..)
        .unwrap_or(&[])
        .chunks(FIELDS.len() + 1)
        .filter(|c| c.len() >= FIELDS.len())
        .map(|c| Commit {
            parent: c[1].split_whitespace().next().map(String::from),
            author: c[2].to_string(),
            committer: c[3].to_string(),
            ..Commit::record(c[0], c[4])
        })
        .collect())
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the pattern set either mode judges by: positional
// files win, else the knobs' resolution, each read under §The deny-term list's grammar with its
// ids and attributes; `Err` carries the exit its diagnostic already printed
fn load_patterns(positional: &[String]) -> Result<Vec<Rule>, i32> {
    let files: Vec<String> = if !positional.is_empty() {
        positional.to_vec()
    } else {
        match resolve_files() {
            Ok(f) => f,
            Err(e) => {
                eprintln!("{}", e.message);
                eprintln!("COMMIT-MSG: {}", fresh::fail_closed("pattern-files", Some(e.status())));
                return Err(e.status());
            }
        }
    };

    let mut attrs = deny_terms::Attrs::new();
    let mut patterns = Vec::new();
    for f in &files {
        let Ok(bytes) = std::fs::read(f) else {
            eprintln!("COMMIT-MSG: {}", fresh::fail_closed("grep-patterns", Some(exit::INPUT)));
            return Err(exit::INPUT);
        };
        match deny_terms::parse_with(&String::from_utf8_lossy(&bytes), &deny_terms::PATTERNS, &mut attrs) {
            Ok(p) => patterns.extend(p),
            Err(bad) => {
                eprintln!("check-commit-msg: {}", deny_terms::described(f, bad, &deny_terms::PATTERNS));
                return Err(exit::REFUSED);
            }
        }
    }

    let mut compiled: Vec<Rule> = Vec::new();
    for (p, id) in patterns {
        match Rule::compile(&p, id, &attrs) {
            Ok(r) => compiled.push(r),
            Err(e) => {
                eprintln!("check-commit-msg: {}: {}", p, e);
                eprintln!("COMMIT-MSG: {}", fresh::fail_closed("grep", Some(exit::REFUSED)));
                return Err(exit::REFUSED);
            }
        }
    }
    Ok(compiled)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — whether a message line hits a pattern: an id scoped to
// paths judges no message, and an excused span is no hit
fn message_hit(rule: &Rule, line: &str) -> bool {
    rule.reaches(None) && rule.hits(line)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — a range record: the commit, the line and the 1-based
// position of the first pattern with an unexcused span, never the line's text
fn pattern_hits(c: &Commit, compiled: &[Rule]) -> Vec<String> {
    let mut hits = Vec::new();
    for (i, line) in fresh::file_lines(&c.message).iter().enumerate() {
        if let Some(p) = compiled.iter().position(|r| message_hit(r, line)) {
            hits.push(format!("{}:{}: pattern {}", c.short, i + 1, p + 1));
        }
    }
    hits
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the header naming which of the two classes hit
fn found_header(subject: &str, pattern: bool, retired: bool) -> String {
    match (pattern, retired) {
        (true, false) => format!("{} matches a banned pattern (leaked local/private term):", subject),
        (false, _) => format!("{} names a retired name of a lexicon {} names:", subject, lexicon::OWN_KNOB),
        (true, true) => format!(
            "{} matches a banned pattern (leaked local/private term) or names a retired name of a lexicon {} names:",
            subject,
            lexicon::OWN_KNOB
        ),
    }
}

pub(crate) const RETIRED_KNOB: &str = "GATE_SDK_COMMIT_MSG_RETIRED";

// spec: gate-sdk/SPEC.md §Layout and configuration — `off` and empty judge no retired name,
// `parent` judges each message against the lexicons of the commit it follows
fn retired_selected() -> Result<bool, i32> {
    let value = walk::knob_scalar(RETIRED_KNOB).map_err(|e| {
        eprintln!("check-commit-msg: {}", e);
        exit::REFUSED
    })?;
    match value.trim() {
        "" | "off" => Ok(false),
        "parent" => Ok(true),
        other => {
            eprintln!("check-commit-msg: {} must be off|parent (got '{}')", RETIRED_KNOB, other);
            Err(exit::REFUSED)
        }
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — a retired name and the term its row writes in its place
#[derive(Clone, Debug, PartialEq, Eq)]
struct Retired {
    name: String,
    term: String,
}

// spec: gate-sdk/SPEC.md §check-commit-msg — each retired name once by its folded spelling, the
// first row naming it giving its term
fn distinct<'a>(names: impl IntoIterator<Item = &'a Retired>) -> Vec<Retired> {
    let mut seen = BTreeSet::new();
    names.into_iter().filter(|r| seen.insert(lexicon::fold(&r.name))).cloned().collect()
}

// spec: gate-sdk/SPEC.md §check-commit-msg — one record per name per line, ordered by line, then
// folded name; the record prints the name, which a tracked lexicon already publishes
fn retired_records(label: &str, message: &str, names: &[Retired]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, line) in fresh::file_lines(message).iter().enumerate() {
        let mut hit: Vec<&Retired> = names.iter().filter(|r| lexicon::retired_hits(line, &r.name)).collect();
        hit.sort_by_key(|r| lexicon::fold(&r.name));
        out.extend(hit.into_iter().map(|r| format!("{}:{}: [{}] {} (now {})", label, i + 1, RETIRED_ID, r.name, r.term)));
    }
    out
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the lexicon paths as the knob resolves them now, each
// beside its path from the repository root; `None` for a path outside the tree, which no revision holds
struct Paths {
    named: Vec<(String, Option<String>)>,
}

// spec: gate-sdk/SPEC.md §check-commit-msg — `None` while no lexicon is named, so no git runs; one
// named outside a work tree refuses, as a run outside a repository does
fn lexicon_paths() -> Result<Option<Paths>, Fault> {
    let words = walk::knob_words(lexicon::OWN_KNOB).map_err(Fault::refused)?;
    if words.is_empty() {
        return Ok(None);
    }
    let Some(top) = walk::toplevel_opt().map_err(Fault::tool)? else {
        return Err(Fault::refused(format!(
            "{} names a lexicon outside a git repository, where no revision holds one",
            lexicon::OWN_KNOB
        )));
    };
    let named = words
        .into_iter()
        .map(|w| {
            let abs = walk::abs_against(&top, &w);
            let rel = walk::rel_under(&top, &abs)
                .map(|r| r.trim_start_matches(['/', '\\']).replace('\\', "/").trim_end_matches('/').to_string())
                .filter(|r| !r.is_empty());
            (w, rel)
        })
        .collect();
    Ok(Some(Paths { named }))
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the refusal of a lexicon path a revision holds as no
// regular file; a range run may also start past the revision, the narrower range
fn held_as(rev: &str, named: &str, what: &str, in_range: bool) -> Fault {
    let narrower = if in_range { format!(", or start the range after {}", rev) } else { String::new() };
    Fault::refused(format!(
        "{} names a lexicon that {} holds as {}: {}\n  help: name a regular file tracked inside the tree{}",
        lexicon::OWN_KNOB, rev, what, named, narrower
    ))
}

// spec: gate-sdk/SPEC.md §check-commit-msg — each named path's blob at the revision through one
// `git ls-tree -z`, which gives each path's mode where `cat-file --batch` alone follows no mode; a
// path the revision lacks contributes nothing
fn listed_at(paths: &Paths, rev: &str, in_range: bool) -> Result<Vec<(String, String)>, Fault> {
    let rels: Vec<&str> = paths.named.iter().filter_map(|(_, r)| r.as_deref()).collect();
    if rels.is_empty() {
        return Ok(Vec::new());
    }
    let mut args = vec!["ls-tree", "-z", "--full-tree", rev, "--"];
    args.extend(rels.iter().copied());
    let done = proc::run(&programs::GIT, &args).map_err(Fault::tool)?;
    let Some(out) = done.stdout() else {
        return Err(Fault::tool(format!(
            "git cannot list the lexicon paths at {} ({})",
            rev,
            done.failure_report().unwrap_or_default()
        )));
    };
    let records = crate::listing::decode(out).map_err(|e| Fault::tool(e.text()))?;
    blobs_listed(paths, &records, rev, in_range)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — each named path's blob among a revision's `ls-tree`
// records; a path the records lack contributes nothing
fn blobs_listed(paths: &Paths, records: &[String], rev: &str, in_range: bool) -> Result<Vec<(String, String)>, Fault> {
    let mut entries: Vec<(&str, &str, &str, &str)> = Vec::new();
    for rec in records {
        let Some((meta, path)) = rec.split_once('\t') else {
            return Err(Fault::tool(format!("git ls-tree printed an unreadable entry at {}", rev)));
        };
        let mut f = meta.split(' ');
        let (Some(mode), Some(kind), Some(oid)) = (f.next(), f.next(), f.next()) else {
            return Err(Fault::tool(format!("git ls-tree printed an unreadable entry at {}", rev)));
        };
        entries.push((mode, kind, oid, path));
    }
    let mut blobs = Vec::new();
    for (named, rel) in &paths.named {
        let Some(rel) = rel else { continue };
        let Some(&(mode, kind, oid, _)) = entries.iter().find(|e| e.3 == rel) else { continue };
        match kind {
            _ if mode == crate::since_base::LINK => return Err(held_as(rev, named, "a symbolic link", in_range)),
            "tree" => return Err(held_as(rev, named, "a directory", in_range)),
            "blob" => blobs.push((named.clone(), oid.to_string())),
            _ => return Err(held_as(rev, named, "a submodule", in_range)),
        }
    }
    Ok(blobs)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — every distinct blob through one `git cat-file
// --batch` for the run; an object git cannot read is input it could not reach
fn blob_bytes(oids: &[String]) -> Result<HashMap<String, Vec<u8>>, Fault> {
    let mut found = HashMap::new();
    if oids.is_empty() {
        return Ok(found);
    }
    let input: String = oids.iter().map(|o| format!("{}\n", o)).collect();
    let done = proc::run_with_stdin(&programs::GIT, &["cat-file", "--batch"], input.as_bytes()).map_err(Fault::tool)?;
    let Some(mut out) = done.stdout() else {
        return Err(Fault::tool(format!(
            "git cannot read the lexicon blobs ({})",
            done.failure_report().unwrap_or_default()
        )));
    };
    for oid in oids {
        let unread = || Fault::tool(format!("git cannot read the lexicon blob {}", oid));
        let nl = out.iter().position(|b| *b == b'\n').ok_or_else(unread)?;
        let header = String::from_utf8_lossy(&out[..nl]).into_owned();
        let size: usize = match header.split(' ').collect::<Vec<_>>()[..] {
            [_, "blob", n] => n.parse().map_err(|_| unread())?,
            _ => return Err(unread()),
        };
        let body = out.get(nl + 1..nl + 1 + size).ok_or_else(unread)?;
        found.insert(oid.clone(), body.to_vec());
        out = out.get(nl + 2 + size..).unwrap_or(&[]);
    }
    Ok(found)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the retired names each revision's lexicons hold, every
// distinct blob parsed once; a blob that does not parse refuses naming the first revision holding it
fn retired_at(paths: &Paths, revs: &[&str], in_range: bool) -> Result<HashMap<String, Vec<Retired>>, Fault> {
    let mut listed: Vec<(&str, Vec<(String, String)>)> = Vec::new();
    for rev in revs {
        if listed.iter().all(|(r, _)| r != rev) {
            listed.push((rev, listed_at(paths, rev, in_range)?));
        }
    }
    let mut oids: Vec<String> = Vec::new();
    for (_, blobs) in &listed {
        for (_, oid) in blobs {
            if !oids.contains(oid) {
                oids.push(oid.clone());
            }
        }
    }
    let bytes = blob_bytes(&oids)?;
    let mut parsed: HashMap<String, Vec<Retired>> = HashMap::new();
    let mut out = HashMap::new();
    for (rev, blobs) in listed {
        let mut names = Vec::new();
        for (named, oid) in blobs {
            if !parsed.contains_key(&oid) {
                let raw = bytes.get(&oid).ok_or_else(|| Fault::tool(format!("git cannot read the lexicon blob {}", oid)))?;
                let rows = lexicon::decode(raw)
                    .and_then(lexicon::parse)
                    .map_err(|bad| Fault::refused(lexicon::described(&format!("{}:{}", rev, named), bad)))?;
                let found = rows
                    .iter()
                    .flat_map(|row| row.retired.iter().map(|n| Retired { name: n.clone(), term: row.term.clone() }))
                    .collect();
                parsed.insert(oid.clone(), found);
            }
            names.extend(parsed[&oid].iter().cloned());
        }
        out.insert(rev.to_string(), distinct(&names));
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the retired names each named revision's own tree
// holds, by revision, through this module's per-revision reader; `None` while no lexicon is named
pub(super) fn retired_names_at(revs: &[&str]) -> Result<Option<HashMap<String, Vec<String>>>, Fault> {
    let Some(paths) = lexicon_paths()? else {
        return Ok(None);
    };
    let by = retired_at(&paths, revs, true)?;
    Ok(Some(by.into_iter().map(|(rev, names)| (rev, names.into_iter().map(|r| r.name).collect())).collect()))
}

// spec: gate-sdk/SPEC.md §check-commit-msg — what the retired-name arm judges a commit list by
enum Arm {
    Off,
    Unjudged,
    Parent(HashMap<String, Vec<Retired>>),
}

impl Arm {
    // spec: gate-sdk/SPEC.md §check-commit-msg — the range mode counts distinct names across the
    // revisions read
    fn read(&self) -> usize {
        match self {
            Arm::Parent(by) => distinct(by.values().flatten()).len(),
            _ => 0,
        }
    }

    fn names(&self, c: &Commit) -> &[Retired] {
        match (self, &c.parent) {
            (Arm::Parent(by), Some(p)) => by.get(p).map_or(&[][..], |v| &v[..]),
            _ => &[],
        }
    }

    fn clause(&self) -> String {
        match self {
            Arm::Off => String::new(),
            Arm::Unjudged => "; retired names unjudged: records carry no parent".to_string(),
            Arm::Parent(_) => format!("; {} retired name(s) read", self.read()),
        }
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the range mode's arm: each commit's first parent's
// lexicons, a root commit reading none
fn range_arm(selected: bool, commits: &[Commit]) -> Result<Arm, i32> {
    if !selected {
        return Ok(Arm::Off);
    }
    let Some(paths) = lexicon_paths().map_err(said)? else {
        return Ok(Arm::Parent(HashMap::new()));
    };
    shallow_cut(commits).map_err(said)?;
    let parents: Vec<&str> = commits.iter().filter_map(|c| c.parent.as_deref()).collect();
    retired_at(&paths, &parents, true).map(Arm::Parent).map_err(said)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — a commit the shallow file lists shows no parent, though
// it has one whose lexicons this clone does not hold: judging it as a root would pass a retired
// name, so the range refuses at 3 rather than judge it
fn shallow_cut(commits: &[Commit]) -> Result<(), Fault> {
    if commits.iter().all(|c| c.parent.is_some()) {
        return Ok(());
    }
    let cut = crate::history::shallow_boundary(".")?;
    match commits.iter().find(|c| c.parent.is_none() && cut.iter().any(|s| s.starts_with(&c.short))) {
        Some(c) => Err(Fault::tool(format!(
            "commit {} sits on this shallow clone's boundary, so the parent whose lexicons judge its retired names is not here — run git fetch --unshallow, or name a range above the boundary",
            c.short
        ))),
        None => Ok(()),
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the hook mode's names: HEAD's lexicons, an unborn HEAD
// holding none
fn head_names(selected: bool) -> Result<Option<Vec<Retired>>, i32> {
    if !selected {
        return Ok(None);
    }
    let Some(paths) = lexicon_paths().map_err(said)? else {
        return Ok(Some(Vec::new()));
    };
    let born = proc::run(&programs::GIT, &["rev-parse", "--verify", "--quiet", "HEAD"]).map_err(|e| said(Fault::tool(e)))?;
    match born.code() {
        Some(0) => {}
        Some(1) => return Ok(Some(Vec::new())),
        _ => {
            return Err(said(Fault::tool(format!(
                "git cannot resolve HEAD ({})",
                born.failure_report().unwrap_or_default()
            ))))
        }
    }
    let mut by = retired_at(&paths, &["HEAD"], false).map_err(said)?;
    Ok(Some(by.remove("HEAD").unwrap_or_default()))
}

// spec: gate-sdk/SPEC.md §check-commit-msg — a lexicon refusal prints in the gate's voice and
// exits at its class
fn said(f: Fault) -> i32 {
    eprintln!("check-commit-msg: {}", f.message);
    f.status()
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the help for a message naming a retired name
const RETIRED_HELP: &str = "  help: write the term the record names in the retired name's place (gate-sdk/SPEC.md §The lexicon).";

pub(crate) const RECORDS_KNOB: &str = "GATE_SDK_COMMIT_MSG_RECORDS";

// spec: gate-sdk/SPEC.md §check-commit-msg — the records a no-argument run judges: `None` while
// the knob is empty, else the file as named and its records, each cut to the range mode's
// abbreviated name; `Err` carries the exit its diagnostic already printed
pub(super) fn read_records(gate: &str, label: &str) -> Result<Option<(String, Vec<Commit>)>, i32> {
    let named = walk::knob_scalar(RECORDS_KNOB).map_err(|e| {
        eprintln!("{}: {}", gate, e);
        exit::REFUSED
    })?;
    let named = named.trim();
    if named.is_empty() {
        return Ok(None);
    }
    let path = if walk::host_absolute(named) {
        std::path::PathBuf::from(named)
    } else {
        match walk::toplevel_opt() {
            Ok(Some(top)) => Path::new(&top).join(named),
            Ok(None) => std::path::PathBuf::from(named),
            Err(e) => {
                eprintln!("{}: {}", gate, e);
                eprintln!("{}: {}", label, fresh::fail_closed("git", Some(exit::INPUT)));
                return Err(exit::INPUT);
            }
        }
    };
    if let Err(f) = exit::present(&path, "records file") {
        if f.kind == exit::Kind::Refused {
            eprintln!("{}: {} names a records file that is not there: {}", gate, RECORDS_KNOB, named);
        } else {
            eprintln!("{}: {}", gate, f);
        }
        return Err(f.status());
    }
    let bytes = std::fs::read(&path).map_err(|e| {
        eprintln!(
            "{}: cannot read the records file {} ({}) — the check could not run; treating as failure (not clean)",
            gate, named, e
        );
        exit::INPUT
    })?;
    let text = String::from_utf8_lossy(&bytes);
    match parse_records(&text) {
        Ok(records) => Ok(Some((named.to_string(), records))),
        Err(n) => {
            eprintln!(
                "{}: {}: record {} does not open with a sha of 4 to 64 lowercase hex digits and a line feed",
                gate, named, n
            );
            Err(exit::REFUSED)
        }
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — `git log -z --format=%H%n%B`'s bytes: NUL-separated
// records of a sha, a line feed and the message, a trailing NUL or line feed allowed; `Err` is the
// 1-based ordinal of the first record whose sha is malformed
fn parse_records(text: &str) -> Result<Vec<Commit>, usize> {
    let mut pieces: Vec<&str> = text.split('\0').collect();
    if pieces.last().is_some_and(|p| p.is_empty() || *p == "\n") {
        pieces.pop();
    }
    let mut out = Vec::new();
    for (i, piece) in pieces.iter().enumerate() {
        let Some((sha, message)) = piece.split_once('\n') else { return Err(i + 1) };
        let shaped = (4..=64).contains(&sha.len()) && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if !shaped {
            return Err(i + 1);
        }
        out.push(Commit::record(&sha[..sha.len().min(7)], message));
    }
    Ok(out)
}

fn run_range(args: &[String], selected: bool) -> i32 {
    let range = match range_value("check-commit-msg", args) {
        Ok(r) => r,
        Err(code) => return code,
    };
    let compiled = match load_patterns(&args[1..]) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let commits = match read_range("check-commit-msg", "COMMIT-MSG", range) {
        Ok(c) => c,
        Err(code) => return code,
    };
    if commits.is_empty() {
        println!("COMMIT-MSG: clean (not applicable: 0 commits in {})", range);
        return 0;
    }
    let arm = match range_arm(selected, &commits) {
        Ok(a) => a,
        Err(code) => return code,
    };
    judge_commits(&commits, range, &compiled, &arm)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the no-argument run under the records knob, each
// record judged as the range mode judges a commit; a record carries no parent to read
fn run_records(file: &str, commits: &[Commit], selected: bool) -> i32 {
    if commits.is_empty() {
        println!("COMMIT-MSG: clean (not applicable: 0 records in {})", file);
        return 0;
    }
    let compiled = match load_patterns(&[]) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let arm = if selected { Arm::Unjudged } else { Arm::Off };
    judge_commits(commits, file, &compiled, &arm)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the range mode's judgment of a commit list, which
// `source` names in its lines: each commit's pattern records, then its retired-name records
fn judge_commits(commits: &[Commit], source: &str, compiled: &[Rule], arm: &Arm) -> i32 {
    if compiled.is_empty() && arm.read() == 0 {
        let clause = if matches!(arm, Arm::Unjudged) { arm.clause() } else { String::new() };
        println!(
            "COMMIT-MSG: clean (not applicable: 0 banned pattern(s) configured; {} commit message(s) unchecked{})",
            commits.len(),
            clause
        );
        return 0;
    }
    let (mut hits, mut pattern, mut retired) = (Vec::new(), false, false);
    for c in commits {
        let p = pattern_hits(c, compiled);
        let r = retired_records(&c.short, &c.message, arm.names(c));
        pattern |= !p.is_empty();
        retired |= !r.is_empty();
        hits.extend(p);
        hits.extend(r);
    }
    if !hits.is_empty() {
        println!("check-commit-msg: {}", found_header(&format!("a commit message in {}", source), pattern, retired));
        for h in &hits {
            println!("{}", h);
        }
        if pattern {
            println!("  help: rewrite the message to remove the leaked term; the pattern set is");
            println!("        GATE_SDK_MSG_PATTERN_FILES (+ the local list), in that order.");
        }
        if retired {
            println!("{}", RETIRED_HELP);
        }
        print_rewrite_remedy(Rewrite::Reword);
        return 1;
    }
    println!(
        "COMMIT-MSG: clean ({} commit message(s) in {} match none of {} banned pattern(s){})",
        commits.len(),
        source,
        compiled.len(),
        arm.clause()
    );
    0
}

// spec: gate-sdk/SPEC.md §check-commit-msg — `gate_msg_pattern_files` with no positional: every
// required file must exist and be readable, and each local one is optional under §Output contract:
// nothing at its path skips it, and anything there that is not a readable regular file is input
pub(crate) fn resolve_files() -> Result<Vec<String>, Fault> {
    let required = walk::knob_words("GATE_SDK_MSG_PATTERN_FILES").map_err(Fault::refused)?;
    let local = walk::knob_words("GATE_SDK_MSG_PATTERN_FILES_LOCAL").map_err(Fault::refused)?;
    let mut out: Vec<String> = Vec::new();
    for f in required {
        required_readable(&f)?;
        out.push(f);
    }
    for f in local {
        if local_present(&f)? {
            out.push(f);
        }
    }
    Ok(out)
}

fn local_present(f: &str) -> Result<bool, Fault> {
    exit::read_optional(f, "local pattern file")
        .map(|t| t.is_some())
        .map_err(|e| Fault::input(format!("gate_msg_pattern_files: {}", e.message)))
}

// spec: gate-sdk/SPEC.md §check-commit-msg — a required pattern file under §Output contract's
// configured-file split: absent, a directory included, is a refusal; unreached or unopenable is input
fn required_readable(f: &str) -> Result<(), Fault> {
    let unread = || Fault::input(format!("gate_msg_pattern_files: pattern file not readable: {}", f));
    match exit::lookup(Path::new(f)) {
        exit::Lookup::Absent => {
            Err(Fault::refused(format!("gate_msg_pattern_files: required tracked pattern file missing: {}", f)))
        }
        exit::Lookup::Unreached(_) => Err(unread()),
        exit::Lookup::File => std::fs::File::open(f).map(drop).map_err(|_| unread()),
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the live lines of every resolved file, in order; `None`
// is a file that could not be read, which each reader refuses in its own voice
pub(crate) fn live_patterns(files: &[String]) -> Option<Vec<String>> {
    let mut patterns: Vec<String> = Vec::new();
    for f in files {
        let text = String::from_utf8_lossy(&std::fs::read(f).ok()?).into_owned();
        patterns.extend(
            fresh::file_lines(&text)
                .into_iter()
                .filter(|l| fresh::live_line(l))
                .map(String::from),
        );
    }
    Some(patterns)
}

pub fn run(args: &[String]) -> i32 {
    let selected = match retired_selected() {
        Ok(s) => s,
        Err(code) => return code,
    };
    if args.first().map(String::as_str) == Some(RANGE_FLAG) {
        return run_range(&args[1..], selected);
    }
    // spec: gate-sdk/SPEC.md §check-commit-msg — no-arg is a clean skip unless the records knob
    // names a file: the message is not a whole-tree surface, and the history scan is the range mode's
    let Some(msg) = args.first() else {
        match read_records("check-commit-msg", "COMMIT-MSG") {
            Ok(Some((file, commits))) => return run_records(&file, &commits, selected),
            Ok(None) => {}
            Err(code) => return code,
        }
        println!("COMMIT-MSG: clean (not applicable: no message file argument — the commit-msg hook surface is not a whole-tree target; skipped)");
        return 0;
    };
    if let Err(f) = exit::present(Path::new(msg), "message file") {
        eprintln!("check-commit-msg: {}", f);
        return f.status();
    }

    let compiled = match load_patterns(&args[1..]) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let names = match head_names(selected) {
        Ok(n) => n,
        Err(code) => return code,
    };
    let read = names.as_ref().map_or(0, Vec::len);
    if compiled.is_empty() && read == 0 {
        println!("COMMIT-MSG: clean (not applicable: 0 banned pattern(s) configured; message unchecked)");
        return 0;
    }

    let Ok(bytes) = std::fs::read(msg) else {
        eprintln!("COMMIT-MSG: {}", fresh::fail_closed("grep", Some(exit::INPUT)));
        return exit::INPUT;
    };
    let text = String::from_utf8_lossy(&bytes).into_owned();
    // spec: gate-sdk/SPEC.md §check-commit-msg — `grep -EnHf`: one record per *matching line*,
    // filename-prefixed and line-numbered, however many patterns that line matches
    let hits: Vec<String> = fresh::file_lines(&text)
        .iter()
        .enumerate()
        .filter(|(_, line)| compiled.iter().any(|r| message_hit(r, line)))
        .map(|(i, line)| format!("{}:{}:{}", msg, i + 1, line))
        .collect();
    let retired = retired_records(msg, &text, names.as_deref().unwrap_or(&[]));

    if !hits.is_empty() || !retired.is_empty() {
        println!("check-commit-msg: {}", found_header("commit message", !hits.is_empty(), !retired.is_empty()));
        for h in hits.iter().chain(retired.iter()) {
            println!("{}", h);
        }
        if !hits.is_empty() {
            println!("  help: rewrite the message to remove the leaked term; the pattern set is");
            println!("        GATE_SDK_MSG_PATTERN_FILES (+ the local list).");
        }
        if !retired.is_empty() {
            println!("{}", RETIRED_HELP);
        }
        print_reissue_remedy();
        return 1;
    }

    let clause = names.map_or(String::new(), |n| format!("; {} retired name(s) read", n.len()));
    println!(
        "COMMIT-MSG: clean (message matches none of {} banned pattern(s){})",
        compiled.len(),
        clause
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range_hits(commits: &[Commit], compiled: &[Rule]) -> Vec<String> {
        commits.iter().flat_map(|c| pattern_hits(c, compiled)).collect()
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — the message operand and the records file take the
    // configured-file split: nothing there refused at 2, a file unreached input at 3
    #[cfg(unix)]
    #[test]
    fn an_unreached_message_or_records_file_is_input_and_an_absent_one_refused() {
        let knobs = crate::knobenv::lock();
        let s = crate::exit::sealed::Sealed::new("commit-msg");
        knobs.set("GATE_SDK_COMMIT_MSG_RETIRED", "");
        assert_eq!(run(&[s.absent()]), exit::REFUSED);
        let code = |at: String| {
            knobs.set(RECORDS_KNOB, &at);
            read_records("check-commit-msg", "COMMIT-MSG").err()
        };
        assert_eq!(code(s.absent()), Some(exit::REFUSED));
        if let Some(behind) = s.behind() {
            assert_eq!(run(std::slice::from_ref(&behind)), exit::INPUT);
            assert_eq!(code(behind), Some(exit::INPUT));
        }
        knobs.remove(RECORDS_KNOB);
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — a required pattern file is the configured-file
    // split's: a directory is absent at 2, a file behind an unsearchable directory unreached at 3
    #[test]
    fn a_required_directory_is_refused_at_2_and_an_unreached_file_is_input_at_3() {
        let d = crate::scratch::temp(format!("checkwright-pattern-dir.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("dir")).expect("scratch");
        std::fs::write(d.join("plain.list"), "x\n").expect("pattern file");
        let at = |rel: &str| walk::child(&d, rel).display().to_string();
        assert_eq!(required_readable(&at("dir")).unwrap_err().status(), exit::REFUSED);
        assert_eq!(required_readable(&at("absent.list")).unwrap_err().status(), exit::REFUSED);
        assert_eq!(required_readable(&at("plain.list/under")).unwrap_err().status(), exit::REFUSED);
        assert!(required_readable(&at("plain.list")).is_ok());
        #[cfg(unix)]
        {
            let s = crate::exit::sealed::Sealed::new("commit-msg-pattern");
            if let Some(behind) = s.behind() {
                assert_eq!(required_readable(&behind).unwrap_err().status(), exit::INPUT);
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — a local pattern file is optional: nothing at the
    // path skips it, a directory there is input at 3
    #[test]
    fn a_local_pattern_file_skips_when_absent_and_a_directory_there_is_input_at_3() {
        let d = crate::scratch::temp(format!("checkwright-local-pattern.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("dir.list")).expect("scratch");
        std::fs::write(d.join("plain.list"), "x\n").expect("pattern file");
        let at = |rel: &str| walk::child(&d, rel).display().to_string();
        assert!(!local_present(&at("absent.list")).expect("absent skips"));
        assert!(local_present(&at("plain.list")).expect("present joins"));
        assert_eq!(local_present(&at("dir.list")).unwrap_err().status(), exit::INPUT);
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — the remedy names re-issuing and refuses the
    // amend, which is the reflex a message-shaped refusal invites
    #[test]
    fn the_shared_remedy_names_re_issue_and_names_amend_only_to_refuse_it() {
        let text = REISSUE_REMEDY.join("\n");
        assert!(text.contains("re-issue `git commit`"));
        assert!(text.contains("NOT `git commit --amend`"));
        assert!(!text.contains("run `git commit --amend`"));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — a range record names the commit, the line and the
    // first matching pattern's position, and never carries the matched text
    #[test]
    fn a_range_record_names_commit_line_and_pattern_position_never_the_text() {
        let none = deny_terms::Attrs::new();
        let compiled = vec![Rule::compile("alpha", None, &none).unwrap(), Rule::compile("secret-[0-9]+", None, &none).unwrap()];
        let commits = vec![
            Commit::record("abc1234", "feat: clean\n\nbody\n"),
            Commit::record("def5678", "fix: x\n\nleaks secret-42 here\nalpha secret-7\n"),
        ];
        let hits = range_hits(&commits, &compiled);
        assert_eq!(hits, vec!["def5678:3: pattern 2", "def5678:4: pattern 1"]);
        assert!(hits.iter().all(|h| !h.contains("secret")));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — an excused span is no hit while an unexcused one
    // beside it still is, and an id scoped to paths judges no message
    #[test]
    fn an_exception_excuses_a_whole_span_and_a_scoped_id_skips_the_message() {
        let mut attrs = deny_terms::Attrs::new();
        let text = "# rule: USER
# rule-except: user-0
# rule-except: user-[a-z]
user-[a-z0-9]+
# rule: DOC
# rule-scope: *.md
secret
";
        let parsed = deny_terms::parse_with(text, &deny_terms::PATTERNS, &mut attrs).unwrap();
        let compiled: Vec<Rule> = parsed.into_iter().map(|(p, id)| Rule::compile(&p, id, &attrs).unwrap()).collect();
        let commits = vec![Commit::record("abc1234", "fix: a\n\nuser-0 and user-x\nuser-0 beside user-77\nsecret here\nuser-01\n")];
        assert_eq!(range_hits(&commits, &compiled), vec!["abc1234:4: pattern 1", "abc1234:6: pattern 1"]);
        assert!(compiled[1].reaches(Some("docs/a.md")) && !compiled[1].reaches(Some("a.txt")));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — an exempting id judges a message exactly as it
    // would without the attribute
    #[test]
    fn an_exempting_id_still_judges_the_message() {
        let mut attrs = deny_terms::Attrs::new();
        let parsed = deny_terms::parse_with("# rule: E\n# rule-exempt: *\nsecret\n", &deny_terms::PATTERNS, &mut attrs).unwrap();
        let compiled: Vec<Rule> = parsed.into_iter().map(|(p, id)| Rule::compile(&p, id, &attrs).unwrap()).collect();
        let commits = vec![Commit::record("abc1234", "fix: a\n\nsecret here\n")];
        assert_eq!(range_hits(&commits, &compiled), vec!["abc1234:3: pattern 1"]);
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — one retired-name record per name per line, ordered
    // by line then folded name, each naming the term its row writes in its place
    #[test]
    fn a_retired_record_names_each_name_and_its_term_by_line_then_folded_name() {
        let names = vec![
            Retired { name: "Zeta".into(), term: "omega".into() },
            Retired { name: "alpha".into(), term: "first".into() },
        ];
        let got = retired_records("msg", "fix: a\n\nzeta and Alpha here\nalpha_x\n", &names);
        assert_eq!(got, vec!["msg:3: [TERM-RETIRED] alpha (now first)", "msg:3: [TERM-RETIRED] Zeta (now omega)"]);
        let twice = vec![names[0].clone(), Retired { name: "zeta".into(), term: "other".into() }];
        assert_eq!(distinct(&twice), vec![names[0].clone()]);
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — a commit reads its first parent's names, a root
    // commit or a record none, and the range clean line counts names distinct across revisions
    #[test]
    fn a_commit_reads_its_parents_names_and_the_count_is_distinct_across_revisions() {
        let r = |n: &str| Retired { name: n.into(), term: "t".into() };
        let mut by = HashMap::new();
        by.insert("p1".to_string(), vec![r("old")]);
        by.insert("p2".to_string(), vec![r("OLD"), r("older")]);
        let arm = Arm::Parent(by);
        let child = Commit { parent: Some("p2".into()), ..Commit::record("c", "") };
        let root = Commit::record("r", "");
        assert_eq!(arm.names(&child).len(), 2);
        assert!(arm.names(&root).is_empty());
        assert_eq!(arm.clause(), "; 2 retired name(s) read");
        assert_eq!(Arm::Unjudged.clause(), "; retired names unjudged: records carry no parent");
        assert_eq!(Arm::Off.clause(), "");
    }

    // spec: gate-sdk/SPEC.md §check-tree-terms — a named path a revision's tree lacks contributes no
    // blob, and one it holds as a directory refuses naming the revision
    #[test]
    fn a_path_absent_from_a_revision_contributes_nothing() {
        let paths = Paths {
            named: vec![
                ("lexicon.list".to_string(), Some("lexicon.list".to_string())),
                ("kit/lexicon.list".to_string(), Some("kit/lexicon.list".to_string())),
            ],
        };
        let held = vec!["100644 blob 1111\tkit/lexicon.list".to_string()];
        assert_eq!(blobs_listed(&paths, &held, "c1", true).unwrap(), vec![("kit/lexicon.list".to_string(), "1111".to_string())]);
        assert!(blobs_listed(&paths, &[], "c0", true).unwrap().is_empty());
        let dir = vec!["040000 tree 2222\tlexicon.list".to_string()];
        let e = blobs_listed(&paths, &dir, "c2", true).expect_err("a refusal");
        assert_eq!(e.kind, crate::exit::Kind::Refused);
        assert!(e.message.contains("c2 holds as a directory"), "{}", e.message);
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — with the arm off, a pattern hit's header is the
    // one the gate printed before the arm existed
    #[test]
    fn the_header_names_each_class_that_hit() {
        assert_eq!(
            found_header("commit message", true, false),
            "commit message matches a banned pattern (leaked local/private term):"
        );
        assert!(found_header("m", false, true).contains("names a retired name of a lexicon GATE_SDK_LEXICONS names"));
        assert!(found_header("m", true, true).contains("banned pattern (leaked local/private term) or names a retired name"));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — the range value is refused where absent or where
    // it opens '-', so git never reads it as an option
    #[test]
    fn the_range_value_refuses_absence_and_a_leading_dash() {
        assert_eq!(range_value("g", &[]), Err(exit::REFUSED));
        assert_eq!(range_value("g", &["-x".to_string()]), Err(exit::REFUSED));
        assert_eq!(range_value("g", &["a..b".to_string()]), Ok("a..b"));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — the records file is `git log -z --format=%H%n%B`'s
    // bytes, each sha cut to seven digits, and a malformed sha is refused by its ordinal
    #[test]
    fn records_parse_as_git_log_writes_them() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let recs = parse_records(&format!("{}\nfix: a\n\nbody\n\0abcd\nfeat: b\n\0", sha)).unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!((recs[0].short.as_str(), recs[0].message.as_str()), ("0123456", "fix: a\n\nbody\n"));
        assert_eq!(recs[1].short, "abcd");
        assert_eq!(parse_records("").unwrap().len(), 0);
        assert_eq!(parse_records("abcd\nx\n\0\n").unwrap().len(), 1);
        assert_eq!(parse_records("abcd\nx\0ABCD\ny").err(), Some(2));
        assert_eq!(parse_records("abc\nx").err(), Some(1));
        assert_eq!(parse_records("abcd").err(), Some(1));
    }

    // spec: gate-sdk/SPEC.md §The POSIX ERE matcher — the live pattern shapes this gate ships
    // with, compiled and matched through the crate's own engine rather than through grep.
    // spec: gate-sdk/SPEC.md §check-commit-msg — read the shipped template rather than compile a
    // copy, so a template edit is what this test exercises and the two cannot drift apart
    #[test]
    fn the_shipped_pattern_shapes_compile_and_select_the_right_lines() {
        let tpl = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk/templates/msg-patterns.list");
        let text = std::fs::read_to_string(&tpl)
            .unwrap_or_else(|e| panic!("cannot read {}: {}", tpl.display(), e));
        let off = |l: &str| l.strip_prefix('#').filter(|p| !p.is_empty() && !p.starts_with(' ')).map(str::to_string);
        let live: Vec<&str> = text.lines().filter(|l| fresh::live_line(l)).collect();
        assert_eq!(live, [r"claude\.com/claude-code", r"claude\.ai/"]);
        let res: Vec<crate::ere::Ere> = text
            .lines()
            .filter_map(|l| off(l).or_else(|| fresh::live_line(l).then(|| l.to_string())))
            .map(|p| crate::ere::Ere::compile(&p).expect("a shipped pattern failed to compile"))
            .collect();
        assert_eq!(res.len(), 5);
        let hit = |s: &str| res.iter().any(|r| r.is_match(s));
        // spec: gate-sdk/SPEC.md §check-tree-terms — the leaking shape is composed rather than
        // spelled: this module is tracked, and the same pattern set scans the tracked tree
        assert!(hit(&format!("see /{}/someone/x for the log", "home")));
        assert!(hit("Session-Id: 3f2504e0-4f89-41d3-9a0c-0305e82c3301"));
        // spec: gate-sdk/SPEC.md §check-commit-msg — the value is bounded by the token, not by a
        // count: a URL-valued trailer hits and a prose lead-in quoting a UUID after a space does not
        assert!(hit("Link: https://example.com/session/3f2504e0-4f89-41d3-9a0c-0305e82c3301"));
        assert!(!hit("Note: the harness prints a session id such as 3f2504e0-4f89-41d3-9a0c-0305e82c3301"));
        // spec: gate-sdk/SPEC.md §check-commit-msg — the account-identification class matches a
        // handle-shaped token either side of a singular or plural noun, never a role, CLI name
        // or punctuation-only token
        let noun = ["account", "login"];
        assert!(hit(&format!("the active forge {} was `acct-0`", noun[0])));
        assert!(hit(&format!("the `acct-1` {} was the other one", noun[1])));
        assert!(hit(&format!("the {}s were `acct-0` and `acct-1`", noun[0])));
        assert!(hit(&format!("two {}s: `acct-0`, `acct-1`", noun[1])));
        assert!(!hit("the account carrying `workflow` scope pushed the tag"));
        assert!(!hit("the guard handles a `..` traversal"));
        assert!(!hit("the wrapper handles `gh` before the push"));
        assert!(!hit("check the login with `gh` before pushing the tag"));
        assert!(!hit("the `usage-verdict` login-window reroute is the case"));
        assert!(!hit("Co-Authored-By: A Contributor <noreply@example.com>"));
        assert!(!hit("tighten the resize path"));
        assert!(!hit("  3f2504e0-4f89-41d3-9a0c-0305e82c3301"));
    }
}
