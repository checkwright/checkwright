// spec: gate-sdk/SPEC.md §check-tree-terms — no tracked file matches the banned-pattern set (by
// default the tracked-files half of the leak guard; the pattern files and their templates are self-exempt)
use crate::exit::{self, Fault};
use crate::fresh;
use crate::lexicon;
use crate::deny_terms::{self, Attrs, Entry, Rule, COLLISION_ID, OVERLAP_ID, PATTERNS, RETIRED_ID};
use crate::gates::commit_msg::{self, resolve_files, RANGE_FLAG};
use crate::knobs::gate_sdk::{MSG_PATTERN_FILE, STRINGS_SHAPES_FILE};
use crate::proc;
use crate::programs;
use crate::walk;
use std::collections::BTreeSet;
use std::path::Path;

const GATE: &str = "check-tree-terms";

// spec: gate-sdk/SPEC.md §check-tree-terms — the gate's declared knobs, which `--emit term-retired`
// declares too since it judges through the same filter
pub(crate) const KNOBS: &[&str] = crate::walk::prune_knobs!(
    "GATE_SDK_MSG_PATTERN_FILES",
    "GATE_SDK_MSG_PATTERN_FILES_LOCAL",
    "GATE_SDK_TREE_TERMS_PATTERN_FILES",
    "GATE_SDK_DENY_TERMS",
    "GATE_SDK_LEXICONS",
    "GATE_SDK_TOOL_LEXICONS",
    "GATE_SDK_LEXICON_EXEMPT",
    lexicon::ACCEPTED_KNOB,
    "GATE_SDK_TREE_TERMS_PRUNE_PATHS",
    "GATE_SDK_KIT_DIRS",
);

pub fn run(args: &[String]) -> i32 {
    let result = if args.first().map(String::as_str) == Some(RANGE_FLAG) {
        run_range(&args[1..])
    } else {
        inner(args)
    };
    match result {
        Ok(code) => code,
        Err(fault) => {
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the id a hit takes when no `# rule:` line names one
pub(crate) const DEFAULT_ID: &str = "TEXT-DENIED";

// spec: gate-sdk/SPEC.md §The deny-term list — a term hits where it occurs with no ASCII letter or
// digit on either side, ASCII case folded
pub(crate) fn word_hit(line: &[u8], term: &[u8]) -> bool {
    if term.is_empty() || term.len() > line.len() {
        return false;
    }
    (0..=line.len() - term.len()).any(|at| {
        line[at..at + term.len()].eq_ignore_ascii_case(term)
            && (at == 0 || !line[at - 1].is_ascii_alphanumeric())
            && line.get(at + term.len()).map_or(true, |b| !b.is_ascii_alphanumeric())
    })
}

// spec: gate-sdk/SPEC.md §check-tree-terms — every distinct id hitting one line, ordered, among
// the patterns whose id judges the line's path and the retired names that judge it
fn line_ids<'a>(line: &str, judged: &Judged<'a>, terms: &'a [Entry]) -> BTreeSet<&'a str> {
    let mut ids = BTreeSet::new();
    for p in judged.rules.iter().filter(|p| p.hits(line)) {
        ids.insert(p.id.as_deref().unwrap_or(DEFAULT_ID));
    }
    for t in terms.iter().filter(|t| word_hit(line.as_bytes(), t.text.as_bytes())) {
        ids.insert(t.id_or(DEFAULT_ID));
    }
    if judged.retired.iter().any(|r| lexicon::retired_hits(line, r)) {
        ids.insert(RETIRED_ID);
    }
    ids
}

type Line = (String, Option<String>);

// spec: gate-sdk/SPEC.md §check-tree-terms — each resolved pattern file's live lines with the
// `# rule:` id in force above each, and every id's attributes, under §The deny-term list's grammar
fn read_patterns(files: &[String]) -> Result<(Vec<Line>, Attrs), Fault> {
    let mut out = Vec::new();
    let mut attrs = Attrs::new();
    for f in files {
        let bytes = std::fs::read(f).map_err(|e| {
            let fault = Fault::reading(f, format!("check-tree-terms: cannot read the pattern file {}: {}", f, e));
            let closed = fresh::fail_closed("grep-patterns", Some(fault.status()));
            Fault { message: format!("{}\nTREE-TERMS: {}", fault.message, closed), ..fault }
        })?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let parsed = deny_terms::parse_with(&text, &PATTERNS, &mut attrs);
        out.extend(parsed.map_err(|bad| deny_terms::malformed(f, bad, &PATTERNS).prefixed("check-tree-terms"))?);
    }
    Ok((out, attrs))
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the tracked set is the subject, so a non-repo cwd is
// fail-closed before anything else: there is no listing to be clean about
fn require_repo() -> Result<(), Fault> {
    if walk::toplevel_opt().map_err(|e| Fault::tool(format!("check-tree-terms: {}", e)))?.is_none() {
        return Err(Fault::refused(
            "check-tree-terms: not a git repository — cannot enumerate tracked files",
        ));
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §check-tree-terms — what both modes judge by: the set compiled once for
// the run, and the per-path filter both share
pub(crate) struct Set {
    compiled: Vec<Rule>,
    terms: Vec<Entry>,
    retired: Vec<String>,
    exempt: Vec<String>,
    prune: walk::Prune,
    prune_paths: Vec<String>,
    lexicon_exempt: Vec<String>,
    prefix: String,
}

// spec: gate-sdk/SPEC.md §check-tree-terms — what judges one path: the patterns whose id's scope
// reaches it, and the retired names unless `GATE_SDK_LEXICON_EXEMPT` matches it
struct Judged<'a> {
    rules: Vec<&'a Rule>,
    retired: &'a [String],
}

impl Set {
    // spec: gate-sdk/SPEC.md §check-tree-terms — nothing judges a path a prune dir, a pruned path
    // or the self-exempt paths skip; else a scope's globs and the exempt globs match the path made
    // relative to the repository root
    fn judging(&self, path: &str) -> Option<Judged<'_>> {
        self.judging_by(path, &self.retired)
    }

    // spec: gate-sdk/SPEC.md §check-tree-terms — the range mode's filter: the retired names the
    // judged commit's own tree holds, in place of HEAD's
    fn judging_by<'a>(&'a self, path: &str, retired: &'a [String]) -> Option<Judged<'a>> {
        if walk::path_pruned(path, &self.prune)
            || under_pruned_path(path, &self.prune_paths)
            || self.exempt.iter().any(|e| e == path)
        {
            return None;
        }
        let rooted = format!("{}{}", self.prefix, path);
        let retired = match self.lexicon_exempt.iter().any(|g| walk::glob_match(g, &rooted)) {
            true => &[][..],
            false => retired,
        };
        Some(Judged { rules: self.compiled.iter().filter(|r| r.reaches(Some(&rooted))).collect(), retired })
    }

    // spec: gate-sdk/SPEC.md §The lexicon — `--emit term-retired`'s reach: the retired names
    // judging a path through the gate's own per-path filter
    pub(crate) fn retired_judging(&self, path: &str) -> &[String] {
        self.judging(path).map_or(&[][..], |j| j.retired)
    }
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a path prune matches on a component boundary, against
// the path the listing yields
fn under_pruned_path(path: &str, prune_paths: &[String]) -> bool {
    prune_paths.iter().any(|d| walk::under(d, path))
}

// spec: gate-sdk/SPEC.md §check-tree-terms — `GATE_SDK_TREE_TERMS_PRUNE_PATHS`' values through the
// kit's shared path validator
fn prune_paths(who: &str) -> Result<Vec<String>, Fault> {
    const KNOB: &str = "GATE_SDK_TREE_TERMS_PRUNE_PATHS";
    let refused = |e: String| Fault::refused(format!("{}: {}", who, e));
    let words = walk::knob_words(KNOB).map_err(refused)?;
    words.iter().map(|w| crate::knobs::gate_sdk::prune_path(KNOB, w).map_err(refused)).collect()
}

// spec: gate-sdk/SPEC.md §check-tree-terms — `GATE_SDK_LEXICON_EXEMPT`'s globs; a value holding a
// root or an empty, `.` or `..` component matches no listed path, so it refuses at 2
fn lexicon_exempt(who: &str) -> Result<Vec<String>, Fault> {
    const KNOB: &str = "GATE_SDK_LEXICON_EXEMPT";
    let words = walk::knob_words(KNOB).map_err(|e| Fault::refused(format!("{}: {}", who, e)))?;
    for w in &words {
        let fault = if walk::path_root(w).is_some() {
            Some("a root")
        } else if w.split('/').any(|c| c.is_empty() || c == "." || c == "..") {
            Some("an empty, '.' or '..' component")
        } else {
            None
        };
        if let Some(why) = fault {
            return Err(Fault::refused(format!(
                "{}: {} value '{}' holds {}; name each glob by its path from the repository root, such as docs/migration/*",
                who, KNOB, w, why
            )));
        }
    }
    Ok(words)
}

const PATTERN_KNOB: &str = "GATE_SDK_TREE_TERMS_PATTERN_FILES";

// spec: gate-sdk/SPEC.md §check-tree-terms — what every clean line after the resolution carries
// when the knob supplied the patterns
const OWN_SOURCE_NOTE: &str =
    "; patterns from GATE_SDK_TREE_TERMS_PATTERN_FILES, the shared message patterns not scanned";

// spec: gate-sdk/SPEC.md §check-tree-terms — every file the knob names is required: missing is a
// refusal, present and unreadable an input error, the shared required knob's split
fn own_files(words: &[String]) -> Result<Vec<String>, Fault> {
    for f in words {
        let unreadable = || {
            Fault::input(format!("check-tree-terms: {} names a pattern file that is not readable: {}", PATTERN_KNOB, f))
        };
        match crate::exit::lookup(Path::new(f)) {
            crate::exit::Lookup::Absent => {
                return Err(Fault::refused(format!(
                    "check-tree-terms: {} names a pattern file that is missing: {}{}",
                    PATTERN_KNOB,
                    f,
                    below_root_help(f)
                )))
            }
            crate::exit::Lookup::Unreached(_) => return Err(unreadable()),
            crate::exit::Lookup::File => {}
        }
        if std::fs::File::open(f).is_err() {
            return Err(unreadable());
        }
    }
    Ok(words.to_vec())
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a pattern file missing below the root that the root
// holds names the root run; the help is advisory, so a git failure probing for it adds nothing
fn below_root_help(f: &str) -> String {
    let below = walk::cwd_prefix().is_ok_and(|p| !p.is_empty());
    let top = if below { walk::toplevel_opt().ok().flatten() } else { None };
    match top {
        Some(top) if walk::onto(Path::new(&top), f).is_file() => format!(
            "\n  help: {} exists from the repository root; a pattern file resolves from the working directory, so run from the root",
            f
        ),
        _ => String::new(),
    }
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a resolution refusal prints its diagnostic, then the
// fail-closed line at its own status
fn pattern_files_fault(e: Fault) -> Fault {
    eprintln!("{}", e.message);
    let status = e.status();
    Fault { message: format!("TREE-TERMS: {}", fresh::fail_closed("pattern-files", Some(status))), ..e }
}

// spec: gate-sdk/SPEC.md §check-tree-terms — what a run judges by: `set` is `None` for the empty
// set, which leaves the corpus unchecked and clean; `note` is every clean line's suffix, and
// `collisions` the lexicon records printed ahead of the tree's
struct Prepared {
    set: Option<Set>,
    note: String,
    collisions: Collisions,
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the lexicon records: the collision records and which
// classes they hold, the unaccepted overlaps and the stale accepted lines, each class taking its
// own help line
struct Collisions {
    lines: Vec<String>,
    meaning: bool,
    retired: bool,
    overlaps: Vec<String>,
    stale: Vec<String>,
}

impl Collisions {
    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.overlaps.is_empty() && self.stale.is_empty()
    }
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the lists the accepted-pairs knob names, read as names
// against the root, for the self-exempt paths in every mode
fn accepted_names() -> Result<Vec<String>, Fault> {
    let words = walk::knob_words(lexicon::ACCEPTED_KNOB).map_err(Fault::refused)?;
    let Some(top) = walk::toplevel_opt().map_err(Fault::tool)? else {
        return Ok(words);
    };
    Ok(words.iter().map(|w| walk::abs_against(&top, w)).collect())
}

fn shared_names() -> Result<Vec<String>, Fault> {
    let mut n = walk::knob_words("GATE_SDK_MSG_PATTERN_FILES").map_err(Fault::refused)?;
    n.extend(walk::knob_words("GATE_SDK_MSG_PATTERN_FILES_LOCAL").map_err(Fault::refused)?);
    Ok(n)
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a kit's shipped lexicon template, which records the
// names its kit retired and is never the tree's prose
const LEXICON_TEMPLATE: &str = "lexicon.list";

// spec: gate-sdk/SPEC.md §check-tree-terms — the self-exempt paths: the named pattern files, the
// deny-term lists, every declared lexicon and accepted-pairs list, and each kit's starter rosters
// and lexicon template
fn self_exempt(mut named: Vec<String>, term_files: Vec<String>, lexicons: &[&lexicon::Lexicon]) -> Result<Vec<String>, Fault> {
    named.extend(term_files);
    named.extend(lexicons.iter().map(|l| l.path.clone()));
    named.extend(accepted_names().map_err(|e| e.prefixed("check-tree-terms"))?);
    walk::self_exempt_paths(&named, &[MSG_PATTERN_FILE, STRINGS_SHAPES_FILE, LEXICON_TEMPLATE])
        .map_err(|e| Fault::refused(format!("check-tree-terms: {}", e)))
}

// spec: gate-sdk/SPEC.md §check-tree-terms — `prefix` is the working directory under the root,
// which a tip listing's paths are relative to and a patch's never are; `range` keeps a set built
// while an own lexicon is declared, since a commit's own tree may retire a name HEAD's does not
fn prepare(positional: &[String], prefix: String, range: bool) -> Result<Prepared, Fault> {
    let prune_paths = prune_paths(GATE)?;
    let lexicon_exempt = lexicon_exempt(GATE)?;
    let own = walk::knob_words(PATTERN_KNOB).map_err(|e| Fault::refused(format!("check-tree-terms: {}", e)))?;
    // spec: gate-sdk/SPEC.md §check-tree-terms — precedence: the positional list, then the knob,
    // then the shared pair; the self-exempt names follow the branch that supplied the patterns
    let (files, named, source): (Vec<String>, Vec<String>, &'static str) = if !positional.is_empty() {
        (positional.to_vec(), positional.to_vec(), "")
    } else if !own.is_empty() {
        let files = own_files(&own).map_err(pattern_files_fault)?;
        let mut named = own.clone();
        named.extend(shared_names()?);
        (files, named, OWN_SOURCE_NOTE)
    } else {
        let files = resolve_files().map_err(pattern_files_fault)?;
        (files, shared_names()?, "")
    };

    let (patterns, attrs) = read_patterns(&files)?;
    let term_files = deny_terms::files().map_err(|e| e.prefixed("check-tree-terms"))?;
    let terms = deny_terms::read(&term_files).map_err(|e| e.prefixed("check-tree-terms"))?;

    let (own, tool) = lexicon::read_both().map_err(|e| e.prefixed("check-tree-terms"))?;
    let retired = lexicon::retired_names(&own);
    let all: Vec<&lexicon::Lexicon> = own.iter().chain(tool.iter()).collect();
    let found = lexicon::collisions(&own, &tool);
    // spec: gate-sdk/SPEC.md §check-tree-terms — the overlap arm is the tip scan's alone, and off
    // while its knob is empty
    let lists = match range {
        true => Vec::new(),
        false => lexicon::read_accepted().map_err(|e| e.prefixed("check-tree-terms"))?,
    };
    let over = lexicon::overlaps(&own, &tool, &lists);
    let collisions = Collisions {
        lines: found.lines.iter().map(|&(i, line)| format!("{}:{}: [{}]", all[i].named, line, COLLISION_ID)).collect(),
        meaning: found.meaning,
        retired: found.retired,
        overlaps: match lists.is_empty() {
            true => Vec::new(),
            false => over.lines.iter().map(|&(i, line)| format!("{}:{}: [{}]", own[i].named, line, OVERLAP_ID)).collect(),
        },
        stale: over.stale.iter().map(|&(k, line)| format!("{}:{}: [{}]", lists[k].named, line, OVERLAP_ID)).collect(),
    };
    let mut note = match all.len() {
        0 => source.to_string(),
        n => format!("{}; {} lexicon(s) read", source, n),
    };
    if !lists.is_empty() {
        note.push_str(&format!("; {} overlap(s) accepted", over.accepted));
    }

    // spec: gate-sdk/SPEC.md §check-tree-terms — the fail-closed obligation is on a missing
    // pattern file, never on an empty one
    if patterns.is_empty() && terms.is_empty() && retired.is_empty() && !(range && !own.is_empty()) {
        return Ok(Prepared { set: None, note, collisions });
    }

    // spec: gate-sdk/SPEC.md §check-tree-terms — the GNU escape set is refused by name at
    // compile, which is exit 2: a pattern the compiled engine cannot honour must not read as a
    // tree with nothing in it
    let mut compiled: Vec<Rule> = Vec::new();
    for (p, id) in &patterns {
        match Rule::compile(p, id.clone(), &attrs) {
            Ok(r) => compiled.push(r),
            Err(e) => {
                eprintln!("check-tree-terms: {}: {}", p, e);
                return Err(Fault::refused(format!(
                    "TREE-TERMS: {}",
                    fresh::fail_closed("grep", Some(exit::REFUSED))
                )));
            }
        }
    }

    let exempt = self_exempt(named, term_files, &all)?;
    let prune = walk::prune_dirs().map_err(|e| Fault::refused(format!("check-tree-terms: {}", e)))?;
    let set = Set { compiled, terms, retired, exempt, prune, prune_paths, lexicon_exempt, prefix };
    Ok(Prepared { set: Some(set), note, collisions })
}

// spec: gate-sdk/SPEC.md §The lexicon — `--emit term-retired`'s judge, run from the repository
// root: the gate's per-path filter over the own retired names alone, the self-exempt paths read as
// names; `None` while no own lexicon is declared
pub(crate) fn retired_set(who: &str) -> Result<Option<Set>, Fault> {
    let prune_paths = prune_paths(who)?;
    let lexicon_exempt = lexicon_exempt(who)?;
    let (own, tool) = lexicon::read_both()?;
    if own.is_empty() {
        return Ok(None);
    }
    let mut named = walk::knob_words(PATTERN_KNOB).map_err(Fault::refused)?;
    named.extend(shared_names()?);
    let all: Vec<&lexicon::Lexicon> = own.iter().chain(tool.iter()).collect();
    let term_files = deny_terms::files()?;
    // spec: gate-sdk/SPEC.md §The lexicon — a term list naming a reserved id refuses here as at the gate
    deny_terms::read(&term_files)?;
    let exempt = self_exempt(named, term_files, &all)?;
    let prune = walk::prune_dirs().map_err(Fault::refused)?;
    let retired = lexicon::retired_names(&own);
    let set = Set { compiled: Vec::new(), terms: Vec::new(), retired, exempt, prune, prune_paths, lexicon_exempt, prefix: String::new() };
    Ok(Some(set))
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a run reading the tracked tree from the repository
// root wherever it starts enters the root, so every knob path resolves as a run from the root does
pub(crate) fn enter_root(who: &str) -> Result<(), Fault> {
    let top = walk::toplevel_fault().map_err(|e| e.prefixed(who))?;
    // spec: gate-sdk/SPEC.md §Fail-closed contract — cwd-write-exempt: the range mode and
    // `--emit term-retired` enter the toplevel in their own process, and no test reaches either
    std::env::set_current_dir(&top).map_err(|e| Fault::tool(format!("{}: cannot enter the work tree at {}: {}", who, top, e)))
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the collision records, the overlap records and the stale
// accepted lines, then the tree's under their header, then a help line per class present
fn report(collisions: &Collisions, header: &str, hits: &[String], help: &[&str]) {
    if !collisions.lines.is_empty() {
        println!("check-tree-terms: declared lexicons define one term in one context differently:");
        for c in &collisions.lines {
            println!("{}", c);
        }
    }
    if !collisions.overlaps.is_empty() {
        println!("check-tree-terms: an own lexicon shares a term with a tool lexicon under a pair no accepted line names:");
        for c in &collisions.overlaps {
            println!("{}", c);
        }
    }
    if !collisions.stale.is_empty() {
        println!("check-tree-terms: an accepted line names no pair the declared lexicons hold:");
        for c in &collisions.stale {
            println!("{}", c);
        }
    }
    if !hits.is_empty() {
        println!("{}", header);
        for h in hits {
            println!("{}", h);
        }
        for line in help {
            println!("{}", line);
        }
    }
    if hits.iter().any(|h| h.ends_with(&format!("[{}]", RETIRED_ID))) {
        println!("  help: replace the retired name with the term its lexicon row names.");
    }
    if collisions.meaning {
        println!("  help: make the two rows agree, or give one its own context.");
    }
    if collisions.retired {
        println!("  help: drop the retired name from its row, or rename the term another lexicon defines.");
    }
    if !collisions.overlaps.is_empty() {
        println!(
            "  help: record the agreement as a line '<term> TAB <own context> TAB <tool context>' in a list {} names, or rename the own term.",
            lexicon::ACCEPTED_KNOB
        );
    }
    if !collisions.stale.is_empty() {
        println!("  help: delete the stale accepted line, since it names no pair the declared lexicons hold.");
    }
}

fn inner(args: &[String]) -> Result<i32, Fault> {
    let scanroot = fresh::positional(args, 0, ".").to_string();
    require_repo()?;
    let prefix = walk::cwd_prefix().map_err(|e| Fault::tool(format!("check-tree-terms: {}", e)))?;
    let Prepared { set, note, collisions } = prepare(args.get(1..).unwrap_or(&[]), prefix, false)?;
    let Some(set) = set else {
        if !collisions.is_empty() {
            report(&collisions, "", &[], &[]);
            return Ok(1);
        }
        println!(
            "TREE-TERMS: clean (not applicable: 0 banned pattern(s) and 0 deny term(s) configured; tree unchecked{})",
            note
        );
        return Ok(0);
    };
    let terms = &set.terms;

    let listing = crate::listing::tracked(None, &[&scanroot])
        .map_err(|e| Fault::tool(format!("check-tree-terms: {}", e.text())))?;

    // spec: gate-sdk/SPEC.md §check-tree-terms — the cheap-filter-then-match split: the per-path
    // filter costs no process, and the pattern set is compiled once for the whole walk rather than
    // per file. A port recompiling per file is the regression the split exists to prevent.
    let mut paths: Vec<(&str, Judged<'_>)> = Vec::new();
    for path in listing.iter().map(String::as_str) {
        let Some(judged) = set.judging(path) else {
            continue;
        };
        if Path::new(path).is_file() {
            paths.push((path, judged));
        }
    }

    if paths.is_empty() {
        if !collisions.is_empty() {
            report(&collisions, "", &[], &[]);
            return Ok(1);
        }
        println!(
            "TREE-TERMS: clean (not applicable: 0 tracked file(s) left to scan under {} after the skips; {} banned pattern(s) and {} deny term(s) configured{})",
            scanroot,
            set.compiled.len(),
            terms.len(),
            note
        );
        return Ok(0);
    }

    let mut hits: Vec<String> = Vec::new();
    for (path, judged) in &paths {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        if walk::binary(&bytes) {
            // spec: gate-sdk/SPEC.md §check-tree-terms — a binary hit is a path-only record per
            // distinct id, and still reds
            let mut ids = BTreeSet::new();
            for line in fresh::file_lines(&text) {
                ids.extend(line_ids(line, judged, terms));
            }
            hits.extend(ids.into_iter().map(|id| format!("{}: [{}]", path, id)));
            continue;
        }
        // spec: gate-sdk/SPEC.md §check-tree-terms — one record per matching line per distinct id,
        // never the line itself, and two identical lines are two records
        for (i, line) in fresh::file_lines(&text).iter().enumerate() {
            for id in line_ids(line, judged, terms) {
                hits.push(format!("{}:{}: [{}]", path, i + 1, id));
            }
        }
    }

    if !hits.is_empty() || !collisions.is_empty() {
        report(
            &collisions,
            "check-tree-terms: tracked file(s) match a banned pattern or deny term:",
            &hits,
            &[
                "  help: remove or replace the term on the line each record names; the record carries",
                "        the rule id, never the term. A private term list belongs in a gitignored",
                "        local file, never in a tracked one.",
            ],
        );
        return Ok(1);
    }

    println!(
        "TREE-TERMS: clean ({} tracked file(s) scanned under {}; none match the {} banned pattern(s) or {} deny term(s){})",
        paths.len(),
        scanroot,
        set.compiled.len(),
        terms.len(),
        note
    );
    Ok(0)
}

// spec: gate-sdk/SPEC.md §check-tree-terms — one line a commit adds: its path, its number in that
// commit's version of the file, and its text
#[derive(Debug, PartialEq, Eq)]
struct Added<'a> {
    path: String,
    line: usize,
    text: &'a str,
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the new side's start of a hunk header
// `@@ -<a>[,<b>] +<start>[,<n>] @@`
fn hunk_start(header: &str) -> Option<usize> {
    let rest = header.strip_prefix("@@ ")?;
    let plus = rest.split(' ').find_map(|w| w.strip_prefix('+'))?;
    plus.split(',').next()?.parse().ok()
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a `+++` path as git prints it: `/dev/null` for a
// deleted file, else `b/`-prefixed and C-quoted where it holds a byte git escapes
fn diff_path(raw: &str) -> Option<String> {
    if raw == "/dev/null" {
        return None;
    }
    let bytes = match raw.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        Some(quoted) => c_unquote(quoted.as_bytes()),
        None => raw.as_bytes().to_vec(),
    };
    let path = String::from_utf8_lossy(&bytes).into_owned();
    Some(path.strip_prefix("b/").map(str::to_string).unwrap_or(path))
}

fn c_unquote(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' || i + 1 >= b.len() {
            out.push(b[i]);
            i += 1;
            continue;
        }
        if let Some(d) = b.get(i + 1..i + 4).filter(|d| d.iter().all(|x| (b'0'..=b'7').contains(x))) {
            out.push(d.iter().fold(0u32, |n, x| n * 8 + u32::from(x - b'0')) as u8);
            i += 4;
            continue;
        }
        out.push(match b[i + 1] {
            b'n' => b'\n',
            b't' => b'\t',
            b'r' => b'\r',
            b'a' => 0x07,
            b'b' => 0x08,
            b'f' => 0x0c,
            b'v' => 0x0b,
            other => other,
        });
        i += 2;
    }
    out
}

// spec: gate-sdk/SPEC.md §check-tree-terms — every `+` line of a text hunk in one commit's patch,
// and the count of binary changes, which carry no lines
fn added_lines(patch: &str) -> (Vec<Added<'_>>, usize) {
    let mut added = Vec::new();
    let mut binary = 0;
    let mut path: Option<String> = None;
    let mut next: Option<usize> = None;
    for line in fresh::file_lines(patch) {
        if line.starts_with("diff --git ") {
            path = None;
            next = None;
            continue;
        }
        if line.starts_with("@@ ") {
            next = hunk_start(line);
            continue;
        }
        let Some(n) = next else {
            if let Some(raw) = line.strip_prefix("+++ ") {
                path = diff_path(raw);
            } else if line.starts_with("Binary files ") && line.ends_with(" differ") {
                binary += 1;
            }
            continue;
        };
        match (line.strip_prefix('+'), &path) {
            (Some(text), Some(p)) => {
                added.push(Added { path: p.clone(), line: n, text });
                next = Some(n + 1);
            }
            (None, _) if line.starts_with(' ') => next = Some(n + 1),
            _ => {}
        }
    }
    (added, binary)
}

// spec: gate-sdk/SPEC.md §check-tree-terms — one commit's patch against its first parent, renames
// detected; a root commit against the empty tree, and a merge commit's own patch is empty
fn commit_patch(short: &str) -> Result<String, Fault> {
    let done = proc::run(&programs::GIT, &["diff-tree", "-p", "-U0", "-M", "--no-color", "--root", short])
        .map_err(|e| Fault::tool(format!("check-tree-terms: {}", e)))?;
    let Some(out) = done.stdout() else {
        return Err(Fault::tool(format!(
            "check-tree-terms: git cannot diff the commit {} ({})",
            short,
            done.failure_report().unwrap_or_default()
        )));
    };
    Ok(String::from_utf8_lossy(out).into_owned())
}

fn run_range(args: &[String]) -> Result<i32, Fault> {
    require_repo()?;
    let range = match commit_msg::range_value(GATE, args) {
        Ok(r) => r,
        Err(code) => return Ok(code),
    };
    // spec: gate-sdk/SPEC.md §check-tree-terms — a patch's paths are root-relative, so the range
    // mode resolves every knob path against the toplevel; a positional file keeps the directory it
    // was named from, respelled from the root
    let prefix = walk::cwd_prefix().map_err(|e| Fault::tool(format!("check-tree-terms: {}", e)))?;
    let positional: Vec<String> = args[1..]
        .iter()
        .map(|f| match walk::path_root(f) {
            Some(_) => f.clone(),
            None => format!("{}{}", prefix, f),
        })
        .collect();
    enter_root(GATE)?;
    let Prepared { set, note, collisions } = prepare(&positional, String::new(), true)?;
    let commits = match commit_msg::read_range(GATE, "TREE-TERMS", range) {
        Ok(c) => c,
        Err(code) => return Ok(code),
    };
    if commits.is_empty() && collisions.is_empty() {
        println!("TREE-TERMS: clean (not applicable: 0 commits in {}{})", range, note);
        return Ok(0);
    }
    let Some(set) = set else {
        if !collisions.is_empty() {
            report(&collisions, "", &[], &[]);
            return Ok(1);
        }
        println!(
            "TREE-TERMS: clean (not applicable: 0 banned pattern(s) and 0 deny term(s) configured; {} commit(s) unchecked{})",
            commits.len(),
            note
        );
        return Ok(0);
    };

    // spec: gate-sdk/SPEC.md §check-tree-terms — a commit's added lines meet the retired names its own
    // tree's lexicons hold, a path that tree lacks contributing none
    let shorts: Vec<&str> = commits.iter().map(|c| c.short.as_str()).collect();
    let by_commit = commit_msg::retired_names_at(&shorts).map_err(|e| e.prefixed(GATE))?.unwrap_or_default();
    let mut hits: Vec<String> = Vec::new();
    let mut binary = 0;
    for c in &commits {
        let patch = commit_patch(&c.short)?;
        let (added, unread) = added_lines(&patch);
        binary += unread;
        let retired = by_commit.get(&c.short).map_or(&[][..], |v| &v[..]);
        for a in &added {
            let Some(judged) = set.judging_by(&a.path, retired) else {
                continue;
            };
            for id in line_ids(a.text, &judged, &set.terms) {
                hits.push(format!("{}:{}:{}: [{}]", c.short, a.path, a.line, id));
            }
        }
    }

    if !hits.is_empty() || !collisions.is_empty() {
        let header = format!("check-tree-terms: a commit in {} adds a line matching a banned pattern or deny term:", range);
        report(
            &collisions,
            &header,
            &hits,
            &[
                "  help: remove or replace the term on the line each record names, in the commit that",
                "        adds it; the record carries the rule id, never the term.",
            ],
        );
        if !hits.is_empty() {
            commit_msg::print_rewrite_remedy(commit_msg::Rewrite::Reword);
        }
        return Ok(1);
    }
    println!(
        "TREE-TERMS: clean ({} commit(s) in {} add no line matching the {} banned pattern(s) or {} deny term(s); {} binary change(s) unread{})",
        commits.len(),
        range,
        set.compiled.len(),
        set.terms.len(),
        binary,
        note
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §check-tree-terms — this module sits inside the corpus the gate
    // scans, so a banned shape is composed here and never spelled
    fn banned_home_path() -> String {
        format!("clone into /{}/bob/projects and run it", "home")
    }

    // spec: gate-sdk/SPEC.md §check-tree-terms — the test corpus is the gate's own fixture pair,
    // never the consumer's tracked pattern list
    fn fixture_patterns(case: &str) -> Vec<Rule> {
        let dir = walk::fixture_case_dirs("check-tree-terms")
            .into_iter()
            .find(|d| d.ends_with(case))
            .expect("the check-tree-terms fixture pair is missing a case dir");
        let text = std::fs::read_to_string(dir.join("patterns.list"))
            .expect("the fixture case has no patterns.list");
        let mut attrs = Attrs::new();
        let parsed = deny_terms::parse_with(&text, &PATTERNS, &mut attrs).expect("the fixture list is malformed");
        parsed
            .into_iter()
            .map(|(p, id)| Rule::compile(&p, id, &attrs).expect("a fixture pattern failed to compile"))
            .collect()
    }

    #[test]
    fn the_fixture_patterns_compile_and_the_anchored_shape_stays_anchored() {
        let res = fixture_patterns("good");
        assert_eq!(res.len(), 8, "the good case's blank lines and comments are not patterns");
        let hit = |s: &str| res.iter().any(|r| r.reaches(None) && r.hits(s));
        assert!(hit(&banned_home_path()));
        let uuid = "3f2504e0-4f89-41d3-9a0c-0305e82c3301";
        assert!(hit(&format!("Session-Id: {}", uuid)));
        assert!(!hit(&format!("  Session-Id: {}", uuid)));
        assert!(!hit(&format!("a-bare-uuid {} with no trailer key", uuid)));
        let noun = "account";
        assert!(hit(&format!("the forge {}s were `acct-0` and `acct-1`", noun)));
        assert!(!hit("the resolver handles a `..` traversal segment"));
        assert!(!hit("the wrapper handles `gh` before it pushes the tag"));
    }

    // spec: gate-sdk/SPEC.md §check-tree-terms — a GNU escape in a consumer's pattern file is
    // refused by name at compile, which the caller turns into exit 2 rather than an empty set
    #[test]
    fn a_gnu_escape_is_refused_by_name_rather_than_silently_accepted() {
        let err = match crate::ere::Ere::compile("\\bparcel\\b") {
            Ok(_) => panic!("a GNU escape must not compile"),
            Err(e) => e,
        };
        assert!(format!("{}", err).contains("\\b"));
    }

    #[test]
    fn a_pruned_path_matches_on_a_component_boundary_and_never_by_basename() {
        let pruned = vec!["vendor/kit".to_string()];
        assert!(under_pruned_path("vendor/kit/a.md", &pruned));
        assert!(under_pruned_path("vendor/kit/deep/b.md", &pruned));
        assert!(!under_pruned_path("vendor/kitchen/a.md", &pruned));
        assert!(!under_pruned_path("other/vendor/kit/a.md", &pruned));
        assert!(!under_pruned_path("kit/a.md", &pruned));
    }

    // spec: gate-sdk/SPEC.md §The deny-term list — a term hits as a whole word, case folded, and
    // never inside a longer word; `_` stays a boundary, the lexicon's own match being the one that
    // joins a word with it
    #[test]
    fn a_term_hits_as_a_whole_word_and_never_inside_a_longer_one() {
        assert!(word_hit(b"ships the Term today", b"term"));
        assert!(word_hit(b"term", b"term"));
        assert!(word_hit(b"(term-x)", b"term"));
        assert!(word_hit(b"acme_x", b"acme"));
        assert!(!word_hit(b"the terms2 table", b"term"));
        assert!(!word_hit(b"determine", b"term"));
        assert!(!word_hit(b"ter", b"term"));
    }

    // spec: gate-sdk/SPEC.md §check-tree-terms — an exempt glob drops the retired names from a path
    // and leaves its patterns judging it
    #[test]
    fn an_exempt_path_loses_the_retired_names_alone() {
        let set = Set {
            compiled: fixture_patterns("bad"),
            terms: Vec::new(),
            retired: vec!["old".to_string()],
            exempt: vec!["msg-patterns.list".to_string()],
            prune: walk::Prune::default(),
            prune_paths: Vec::new(),
            lexicon_exempt: vec!["docs/migration/*".to_string()],
            prefix: "docs/".to_string(),
        };
        let judged = set.judging("migration/deep/note.md").expect("an exempt path is still judged");
        assert!(judged.retired.is_empty());
        assert_eq!(judged.rules.len(), set.judging("guide.md").expect("judged").rules.len());
        assert_eq!(set.retired_judging("guide.md"), &["old".to_string()]);
        assert!(set.retired_judging("msg-patterns.list").is_empty(), "a self-exempt path is not judged");
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — the range mode's filter drops an id from a path
    // its exempt glob matches, against the path made relative to the repository root
    #[test]
    fn a_range_mode_path_an_exempt_glob_matches_is_not_judged_by_its_id() {
        let set = Set {
            compiled: fixture_patterns("good"),
            terms: Vec::new(),
            retired: Vec::new(),
            exempt: Vec::new(),
            prune: walk::Prune::default(),
            prune_paths: Vec::new(),
            lexicon_exempt: Vec::new(),
            prefix: "tree/".to_string(),
        };
        let carved = |path: &str| {
            let judged = set.judging_by(path, &[]).expect("judged");
            judged.rules.iter().any(|r| r.id.as_deref() == Some("NOT-LEGAL"))
        };
        assert!(!carved("legal/terms.txt"));
        assert!(carved("legal.txt") && carved("legalese/terms.txt"));
    }

    // spec: gate-sdk/SPEC.md §check-tree-terms — the new side's start, with its count or without
    #[test]
    fn a_hunk_header_sets_the_new_side_line_counter() {
        assert_eq!(hunk_start("@@ -0,0 +1,3 @@"), Some(1));
        assert_eq!(hunk_start("@@ -4 +5 @@ fn context()"), Some(5));
        assert_eq!(hunk_start("@@ -7,2 +6,0 @@"), Some(6));
        assert_eq!(hunk_start("not a header"), None);
    }

    // spec: gate-sdk/SPEC.md §check-tree-terms — each `+` line with its new-side number, a removed
    // line advancing nothing, a deleted file and a binary change contributing no line
    #[test]
    fn a_patch_yields_its_added_lines_numbered_and_counts_its_binary_changes() {
        let patch = "abc1234\n\
            diff --git a/f.txt b/f.txt\n\
            --- a/f.txt\n\
            +++ b/f.txt\n\
            @@ -2 +2,2 @@\n\
            -old\n\
            +new two\n\
            ++++ plus-led\n\
            @@ -9,0 +11 @@\n\
            +eleven\n\
            \\ No newline at end of file\n\
            diff --git a/gone.txt b/gone.txt\n\
            deleted file mode 100644\n\
            --- a/gone.txt\n\
            +++ /dev/null\n\
            @@ -1 +0,0 @@\n\
            -bye\n\
            diff --git a/p.png b/p.png\n\
            Binary files a/p.png and b/p.png differ\n\
            diff --git \"a/sp ace\\303\\251\" \"b/sp ace\\303\\251\"\n\
            --- \"a/sp ace\\303\\251\"\n\
            +++ \"b/sp ace\\303\\251\"\n\
            @@ -0,0 +1 @@\n\
            +quoted\n";
        let (added, binary) = added_lines(patch);
        let got: Vec<(&str, usize, &str)> = added.iter().map(|a| (a.path.as_str(), a.line, a.text)).collect();
        assert_eq!(
            got,
            vec![
                ("f.txt", 2, "new two"),
                ("f.txt", 3, "+++ plus-led"),
                ("f.txt", 11, "eleven"),
                ("sp ace\u{e9}", 1, "quoted"),
            ]
        );
        assert_eq!(binary, 1);
    }

    #[test]
    fn a_nul_bearing_file_is_binary_and_a_text_one_is_not() {
        assert!(walk::binary(b"PNG\x00\x01"));
        assert!(!walk::binary(banned_home_path().as_bytes()));
    }

    #[cfg(unix)]
    #[test]
    fn a_pattern_file_under_a_regular_file_is_refused_and_one_unreached_is_input() {
        let _knobs = crate::knobenv::lock();
        let s = crate::exit::sealed::Sealed::new("tree-terms-own");
        assert_eq!(own_files(&[s.under_plain()]).unwrap_err().kind, crate::exit::Kind::Refused);
        if let Some(behind) = s.behind() {
            assert_eq!(own_files(&[behind]).unwrap_err().kind, crate::exit::Kind::Input);
        }
    }
}
