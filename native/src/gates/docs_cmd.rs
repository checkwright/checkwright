// spec: canon-kit/SPEC.md §check-docs-cmd — every fenced invoked repo-relative .sh path, every
// backticked/fenced kit-prefixed env knob and every inline-span path citation in the governed doc
// set resolves against the tree or names no path the tree has retired
use super::manifest_temporal::{LineKind, TemporalValve};
use crate::exit::Fault;
use crate::{proc, programs};
use crate::spec;
use crate::walk;
use std::collections::HashSet;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-docs-cmd: {}", e);
            e.status()
        }
    }
}

enum Finding {
    Red(String),
    Valved(String, usize, String),
}

enum Token {
    Path(usize, String),
    Knob(usize, String, bool),
    Cited(usize, String),
    Amendment(usize, String),
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let top = walk::toplevel_opt()
        .map_err(Fault::tool)?
        .ok_or_else(|| Fault::refused("not a git repository — cannot verify tracked paths/knobs"))?;

    let exclude = crate::walk::knob_array("CANON_KIT_MDREF_EXCLUDE").map_err(Fault::refused)?;
    let files: Vec<String> = if !args.is_empty() {
        args.to_vec()
    } else {
        spec::manifest_files(".").map_err(Fault::input)?
            .into_iter()
            .map(|p| p.display().to_string())
            .filter(|f| {
                let rel = spec::strip_dot_slash(f);
                !exclude.iter().any(|g| walk::pattern_match(g, &rel))
            })
            .collect()
    };

    let prefixes = kit_knob_prefixes().map_err(Fault::refused)?;
    let roots: Vec<String> = walk::kit_roots_under(&top).map_err(Fault::refused)?
        .into_iter()
        .map(|r| r.trim_end_matches('/').to_string())
        .filter(|r| !r.is_empty())
        .collect();

    let mut defined = defined_knobs(&top, &roots, &prefixes).map_err(Fault::tool)?;
    // spec: canon-kit/SPEC.md §check-docs-cmd — a static kit's knobs left kit-root source with its
    // library, so the set is unioned with the names the static reader reads
    defined.extend(crate::knobs::static_names());
    let amend_glob = crate::walk::knob_scalar("CANON_KIT_AMENDMENT_GLOB").map_err(Fault::refused)?;
    let valve = TemporalValve::load().map_err(Fault::refused)?;
    let tree = Tree::read(&top).map_err(Fault::tool)?;
    let cwd = walk::cwd().map_err(Fault::tool)?;

    let mut found: Vec<Finding> = Vec::new();
    let mut cands: HashSet<String> = HashSet::new();
    let mut npath = 0usize;
    let mut nknob = 0usize;
    let mut ncited = 0usize;
    for f in &files {
        if !Path::new(f).is_file() {
            continue;
        }
        let docdir = dirname(f);
        let text = spec::read_text(Path::new(f)).map_err(Fault::input)?;
        let cite = !valve.path_exempt(&spec::strip_dot_slash(f));
        for tok in scan(&text, &prefixes, &amend_glob, &valve, cite) {
            match tok {
                Token::Path(ln, t) => {
                    npath += 1;
                    if !path_ok(&docdir, &t).map_err(Fault::tool)? {
                        found.push(Finding::Red(format!("{}:{}: invoked script '{}' is not a tracked file", f, ln, t)));
                    }
                }
                Token::Knob(ln, t, valved) => {
                    nknob += 1;
                    if knob_ok(&defined, &t) {
                        continue;
                    }
                    if valved {
                        cands.insert(t.clone());
                        found.push(Finding::Valved(f.clone(), ln, t));
                    } else {
                        found.push(Finding::Red(knob_finding(f, ln, &t)));
                    }
                }
                Token::Cited(ln, t) => {
                    ncited += 1;
                    let cands = resolutions(&top, &cwd, &docdir, &t, &roots);
                    if tree.retired_unresolved(&cands) {
                        found.push(Finding::Red(format!(
                            "{}:{}: cited path '{}' was retired (no tracked file under any resolution)",
                            f, ln, t
                        )));
                    }
                }
                Token::Amendment(ln, t) => {
                    ncited += 1;
                    if tree.retired_basename(&t) {
                        found.push(Finding::Red(format!(
                            "{}:{}: cited amendment '{}' was retired (no tracked file carries the basename)",
                            f, ln, t
                        )));
                    }
                }
            }
        }
    }

    let retired = if cands.is_empty() {
        HashSet::new()
    } else {
        retired_knobs(&top, &cands).map_err(Fault::tool)?
    };
    let mut bad: Vec<String> = Vec::new();
    let mut nretired = 0usize;
    for finding in found {
        match finding {
            Finding::Red(s) => bad.push(s),
            Finding::Valved(_, _, t) if retired.contains(&t) => nretired += 1,
            Finding::Valved(f, ln, t) => bad.push(knob_finding(&f, ln, &t)),
        }
    }

    if !bad.is_empty() {
        println!("check-docs-cmd: unresolvable command path(s), env knob(s) or retired cited path(s) in the governed doc set:");
        for b in &bad {
            println!("  {}", b);
        }
        println!("  help: fix the path (relative to the doc, or repo-relative) and track the script, or");
        println!("        correct the knob name. A hypothetical invocation goes outside a fence, or the doc");
        println!("        joins CANON_KIT_MDREF_EXCLUDE.");
        println!("        A retired cited path or a removed knob: re-point it at the capability's current");
        println!("        holder, or mark the line as history with '<!-- manifest-temporal-exempt: <reason> -->'");
        println!("        on it or the line above, CANON_KIT_TEMPORAL_EXEMPT_SECTIONS or");
        println!("        CANON_KIT_TEMPORAL_EXEMPT_PATHS.");
        return Ok(1);
    }
    if files.is_empty() {
        println!("DOCS-CMD: clean (not applicable: the governed doc set is empty — 0 path(s) or knob(s) to resolve)");
        return Ok(0);
    }
    let shallow = if tree.shallow {
        " (shallow clone: retirements limited to fetched history)"
    } else {
        ""
    };
    println!(
        "DOCS-CMD: clean ({} doc(s); {} invoked path(s) + {} kit-prefixed knob(s) resolve; {} retired knob(s) admitted on history lines; {} cited path(s) name no retired path){}",
        files.len(),
        npath,
        nknob - nretired,
        nretired,
        ncited,
        shallow
    );
    Ok(0)
}

// spec: canon-kit/SPEC.md §check-docs-cmd — the kit-prefix roster, derived from the kit
// roots: a caps name carrying one is a namespaced knob to verify
// spec: gate-sdk/SPEC.md §Layout and configuration — two uses, bound apart: the prefix
// vocabulary is basename-derived off every root, since a kit vendored outside this repository
// still owns its knob namespace, while the grep corpus is the pathspec-able subset
pub(crate) fn kit_knob_prefixes() -> Result<Vec<String>, String> {
    let mut prefixes: Vec<String> = Vec::new();
    for root in walk::kit_roots()? {
        let root = root.trim_end_matches('/');
        if root.is_empty() {
            continue;
        }
        let base = root.rsplit('/').next().unwrap_or(root);
        prefixes.push(format!("{}_", base.to_ascii_uppercase().replace('-', "_")));
    }
    Ok(prefixes)
}

// spec: canon-kit/SPEC.md §check-docs-cmd — (B)'s knob matcher: every caps run carrying a
// kit prefix, the one spelling check-docs-restatement-parity reuses
pub(crate) fn kit_knob_runs(text: &str, prefixes: &[String]) -> Vec<String> {
    caps_runs(text, 1)
        .into_iter()
        .filter(|run| prefixes.iter().any(|p| run.starts_with(p.as_str())))
        .collect()
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — `git grep` grades its own outcome by exit
// code: 1 is "no match" and ≥2 is a real error. Reading stdout through the success-only
// accessor would fold the two together and report an unsearchable tree as an empty knob set.
fn defined_knobs(
    top: &str,
    roots: &[String],
    prefixes: &[String],
) -> Result<HashSet<String>, String> {
    // spec: gate-sdk/SPEC.md §Layout and configuration — no root lies inside this repository, so it
    // tracks no kit source to define a knob; returning the empty set states that, where handing git
    // no positive pathspec would silently widen the grep to the whole tree
    if roots.is_empty() {
        return Ok(HashSet::new());
    }
    let pattern = format!("({})[A-Z0-9_]*", prefixes.join("|"));
    let mut argv: Vec<String> = vec![
        "-C".into(),
        top.into(),
        "grep".into(),
        "-h".into(),
        "-E".into(),
        pattern,
        "--".into(),
    ];
    argv.extend(roots.iter().cloned());
    argv.push(":!*.md".into());
    argv.push(":!*/gate-tests/*".into());
    let borrowed: Vec<&str> = argv.iter().map(String::as_str).collect();
    let out = proc::run(&programs::GIT, &borrowed)?;
    let text = match out.code() {
        Some(0) => String::from_utf8_lossy(out.stdout().unwrap_or(&[])).into_owned(),
        Some(1) => String::new(),
        Some(c) => {
            return Err(format!("git grep failed (exit {}) building the knob set", c));
        }
        None => {
            return Err("git grep failed (killed by a signal) building the knob set".to_string());
        }
    };
    let mut set = HashSet::new();
    for line in text.lines() {
        for run in caps_runs(line, 1) {
            if prefixes.iter().any(|p| run.starts_with(p.as_str())) {
                set.insert(run);
            }
        }
    }
    Ok(set)
}

// spec: canon-kit/SPEC.md §check-docs-cmd — assertion C's two repo-root-relative sets: what the
// index tracks (files and the directories holding them) and what the held history retired
struct Tree {
    tracked: HashSet<String>,
    retired: HashSet<String>,
    tracked_base: HashSet<String>,
    retired_base: HashSet<String>,
    shallow: bool,
}

impl Tree {
    fn read(top: &str) -> Result<Tree, String> {
        let mut tracked = HashSet::new();
        let mut tracked_base = HashSet::new();
        let listed = crate::listing::tracked(Some(top), &[]).map_err(|e| {
            e.text_or(|code| match code {
                Some(c) => format!("git ls-files failed (exit {}) listing tracked files", c),
                None => "git ls-files failed (killed by a signal) listing tracked files".to_string(),
            })
        })?;
        for f in listed {
            tracked_base.insert(basename(&f).to_string());
            let mut i = 0usize;
            while let Some(off) = f[i..].find('/') {
                tracked.insert(f[..i + off].to_string());
                i += off + 1;
            }
            tracked.insert(f);
        }
        let shallow = git_text(top, &["rev-parse", "--is-shallow-repository"], "reading the shallow state")?
            .trim()
            == "true";
        let retired = retired_set(top)?;
        let retired_base = retired.iter().map(|r| basename(r).to_string()).collect();
        Ok(Tree {
            tracked,
            retired,
            tracked_base,
            retired_base,
            shallow,
        })
    }

    fn retired_unresolved(&self, cands: &[String]) -> bool {
        !cands.iter().any(|c| self.tracked.contains(c)) && cands.iter().any(|c| self.retired.contains(c))
    }

    // spec: canon-kit/SPEC.md §check-docs-cmd — an amendment is cited by bare name wherever its
    // component sits, so its basename resolves tree-wide rather than through the three roots
    fn retired_basename(&self, base: &str) -> bool {
        !self.tracked_base.contains(base) && self.retired_base.contains(base)
    }
}

fn knob_finding(f: &str, ln: usize, t: &str) -> String {
    format!("{}:{}: env knob '{}' occurs in no tracked kit source", f, ln, t)
}

// spec: canon-kit/SPEC.md §check-docs-cmd — B's retired knob: a candidate some held commit carried
// in a tracked path outside markdown and the fixture trees, read in one pickaxe pass over the
// candidates alone; an unborn HEAD has retired nothing
fn retired_knobs(top: &str, cands: &HashSet<String>) -> Result<HashSet<String>, String> {
    let head = proc::run(&programs::GIT, &["-C", top, "rev-parse", "--verify", "-q", "HEAD"])?;
    match head.code() {
        Some(0) => {}
        Some(1) => return Ok(HashSet::new()),
        _ => return Err("git rev-parse failed resolving HEAD for the retired knobs".to_string()),
    }
    let mut names: Vec<&str> = cands.iter().map(String::as_str).collect();
    names.sort_unstable();
    let pickaxe = format!("-G({})", names.join("|"));
    let text = git_text(
        top,
        &[
            "log",
            &pickaxe,
            "-p",
            "--format=",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--",
            ".",
            ":!*.md",
            ":!*/gate-tests/*",
        ],
        "reading retired knobs from history",
    )?;
    let mut set = HashSet::new();
    for line in text.lines() {
        if !(line.starts_with('+') || line.starts_with('-')) {
            continue;
        }
        for run in caps_runs(line, 1) {
            if cands.contains(&run) {
                set.insert(run);
            }
        }
    }
    Ok(set)
}

fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

// spec: canon-kit/SPEC.md §check-docs-cmd — every path deleted in held history plus every path
// the index deletes against HEAD, so the deleting commit reds at pre-commit; an unborn HEAD has
// retired nothing
fn retired_set(top: &str) -> Result<HashSet<String>, String> {
    let head = proc::run(&programs::GIT, &["-C", top, "rev-parse", "--verify", "-q", "HEAD"])?;
    match head.code() {
        Some(0) => {}
        Some(1) => return Ok(HashSet::new()),
        _ => return Err("git rev-parse failed resolving HEAD for the retired set".to_string()),
    }
    let mut set: HashSet<String> = HashSet::new();
    set.extend(git_names(
        top,
        &["log", "-z", "--no-renames", "--diff-filter=D", "--name-only", "--format="],
        "reading deletions from history",
    )?);
    set.extend(git_names(
        top,
        &["diff", "--cached", "-z", "--no-renames", "--diff-filter=D", "--name-only"],
        "reading deletions staged in the index",
    )?);
    Ok(set)
}

fn git_text(top: &str, args: &[&str], what: &str) -> Result<String, String> {
    let mut argv: Vec<&str> = vec!["-C", top];
    argv.extend_from_slice(args);
    let out = proc::run(&programs::GIT, &argv)?;
    match out.code() {
        Some(0) => Ok(String::from_utf8_lossy(out.stdout().unwrap_or(&[])).into_owned()),
        Some(c) => Err(format!("git {} failed (exit {}) {}", args[0], c, what)),
        None => Err(format!("git {} failed (killed by a signal) {}", args[0], what)),
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — a deleted name decodes lossily: refusing it would block its own deletion, and history's names never change
fn git_names(top: &str, args: &[&str], what: &str) -> Result<Vec<String>, String> {
    Ok(git_text(top, args, what)?
        .split(['\0', '\n'])
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect())
}

// spec: canon-kit/SPEC.md §check-docs-cmd — a cited token's resolutions, repo-root-relative: the
// doc's directory, the repo root, and each kit root
fn resolutions(top: &str, cwd: &str, docdir: &str, tok: &str, roots: &[String]) -> Vec<String> {
    let docabs = if walk::path_root(docdir).is_some() {
        docdir.to_string()
    } else {
        format!("{}/{}", cwd, docdir)
    };
    let mut out: Vec<String> = Vec::new();
    let mut bases: Vec<String> = vec![docabs, top.to_string()];
    bases.extend(roots.iter().map(|r| format!("{}/{}", top, r)));
    for base in bases {
        if let Some(rel) = under_top(top, &walk::normalize_abs(&format!("{}/{}", base, tok))) {
            if !out.contains(&rel) {
                out.push(rel);
            }
        }
    }
    out
}

fn under_top(top: &str, abs: &str) -> Option<String> {
    walk::rel_under(top, abs).filter(|r| !r.is_empty()).map(str::to_string)
}

// spec: canon-kit/SPEC.md §check-docs-cmd — an exact code occurrence, or for a family stem
// ending '_' any name under it
fn knob_ok(defined: &HashSet<String>, t: &str) -> bool {
    if defined.contains(t) {
        return true;
    }
    t.ends_with('_') && defined.iter().any(|k| k.starts_with(t))
}

// spec: canon-kit/SPEC.md §check-docs-cmd — an invoked token resolves kit-relative (against
// the doc's own directory) or repo-relative
fn path_ok(docdir: &str, tok: &str) -> Result<bool, String> {
    if tok.contains("..") {
        return Ok(false);
    }
    for base in [docdir, "."] {
        let cand = spec::relative_to_cwd(&format!("{}/{}", base, tok));
        if cand.is_empty() || cand.starts_with("../") {
            continue;
        }
        let ls = proc::run(&programs::GIT, &["ls-files", "--error-unmatch", "--", &cand])?;
        if ls.code() == Some(0) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn dirname(p: &str) -> String {
    match p.rfind('/') {
        Some(0) => "/".to_string(),
        Some(i) => p[..i].to_string(),
        None => ".".to_string(),
    }
}

// spec: canon-kit/SPEC.md §check-docs-cmd — the caps-run shape both scans share
fn caps_runs(s: &str, min_tail: usize) -> Vec<String> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if b[i].is_ascii_uppercase() {
            let mut j = i + 1;
            while j < b.len() && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit() || b[j] == b'_')
            {
                j += 1;
            }
            if j - i > min_tail {
                out.push(String::from_utf8_lossy(&b[i..j]).into_owned());
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

// spec: canon-kit/SPEC.md §check-docs-cmd — a history valve exempts a line's cited paths and
// marks its knobs for the retired-knob admission; its fenced invocations are still scanned
fn scan(
    text: &str,
    prefixes: &[String],
    amend_glob: &str,
    valve: &TemporalValve,
    cite: bool,
) -> Vec<Token> {
    let mut out = Vec::new();
    let lines = valve.lines(text);
    let valved: HashSet<usize> = lines.iter().filter(|l| l.valved).map(|l| l.ln).collect();
    let mut para: Vec<(usize, &str)> = Vec::new();
    let flush = |para: &mut Vec<(usize, &str)>, out: &mut Vec<Token>| {
        for (ln, span) in block_spans(para) {
            scan_b(&span, ln, prefixes, !cite || valved.contains(&ln), out);
            if cite && !valved.contains(&ln) {
                scan_c(&span, ln, amend_glob, out);
            }
        }
        para.clear();
    };
    for line in &lines {
        match line.kind {
            LineKind::Prose if !line.raw.trim().is_empty() => para.push((line.ln, line.raw)),
            LineKind::Fenced => {
                flush(&mut para, &mut out);
                scan_a(line.raw, line.ln, &mut out);
                scan_b(line.raw, line.ln, prefixes, false, &mut out);
            }
            LineKind::Heading => {
                flush(&mut para, &mut out);
                para.push((line.ln, line.raw));
                flush(&mut para, &mut out);
            }
            LineKind::Prose | LineKind::Fence => flush(&mut para, &mut out),
        }
    }
    flush(&mut para, &mut out);
    out
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a paragraph's inline spans read whole across its wraps
pub(crate) fn block_spans(para: &[(usize, &str)]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut cur: Vec<(usize, &str)> = Vec::new();
    let mut depth = 0;
    let mut close = |cur: &mut Vec<(usize, &str)>| {
        let mut joined = String::new();
        let mut starts: Vec<usize> = Vec::new();
        for (k, (_, l)) in cur.iter().enumerate() {
            if k > 0 {
                joined.push(' ');
            }
            starts.push(joined.len());
            joined.push_str(l);
        }
        for (s, e) in spec::code_spans(joined.as_bytes()) {
            let n = joined.as_bytes()[s..e].iter().take_while(|c| **c == b'`').count();
            out.push((cur[starts.partition_point(|p| *p <= s) - 1].0, joined[s + n..e - n].to_string()));
        }
        cur.clear();
    };
    for &(ln, raw) in para {
        let (d, line) = super::command_liveness::unquoted(raw);
        if d != depth || (d > 0 && line.trim().is_empty()) {
            close(&mut cur);
            depth = d;
        }
        let single = spec::prose_heading_level(line) > 0 || spec::is_table_row(line);
        if single || spec::is_list_item(line) || super::command_liveness::paren_item(line) {
            close(&mut cur);
        }
        if !line.trim().is_empty() {
            cur.push((ln, line));
        }
        if single {
            close(&mut cur);
        }
    }
    close(&mut cur);
    out
}

fn scan_b(text: &str, ln: usize, prefixes: &[String], history: bool, out: &mut Vec<Token>) {
    for run in kit_knob_runs(text, prefixes) {
        out.push(Token::Knob(ln, run, history));
    }
}

fn scan_c(span: &str, ln: usize, amend_glob: &str, out: &mut Vec<Token>) {
    for w in span.split_whitespace() {
        if let Some(t) = cited_path(w) {
            out.push(Token::Cited(ln, t));
        } else if let Some(t) = cited_amendment(w, amend_glob) {
            out.push(Token::Amendment(ln, t));
        }
    }
}

// spec: canon-kit/SPEC.md §check-docs-cmd — the single-segment shape: one segment matching the
// amendment glob, after the same trims
fn cited_amendment(w: &str, glob: &str) -> Option<String> {
    let e = trim_word(w);
    let rest = e.strip_prefix("./").unwrap_or(e);
    if glob.is_empty() || !seg_ok(rest) || !walk::pattern_match(glob, rest) {
        return None;
    }
    Some(rest.to_string())
}

// spec: canon-kit/SPEC.md §check-docs-cmd — the path shape: two or more segments, an extension on
// the last, no `..`, after (A)'s quote and punctuation trims
fn cited_path(w: &str) -> Option<String> {
    let e = trim_word(w);
    let rest = e.strip_prefix("./").unwrap_or(e);
    let parts: Vec<&str> = rest.split('/').collect();
    if parts.len() < 2 || !parts.iter().all(|p| seg_ok(p)) || parts.contains(&"..") {
        return None;
    }
    if !parts[parts.len() - 1].trim_matches('.').contains('.') {
        return None;
    }
    Some(rest.to_string())
}

fn trim_word(w: &str) -> &str {
    w.trim_start_matches(['`', '"', '\'', '('])
        .trim_end_matches(['`', '"', '\'', ')', ';', ':', ','])
}

fn seg_ok(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}

fn scan_a(line: &str, ln: usize, out: &mut Vec<Token>) {
    for e in invoked_tokens(line) {
        out.push(Token::Path(ln, e));
    }
}

// spec: canon-kit/SPEC.md §check-docs-cmd — assertion (A)'s invocation predicate, the one holder
// its second reader, gate-sdk's check-action-run-path, calls
pub(crate) fn invoked_tokens(line: &str) -> Vec<String> {
    invocations(line, false).iter().filter_map(|i| invoked_script(&i.words[0])).collect()
}

// spec: canon-kit/SPEC.md §check-docs-cmd — one segment's invocation: its text, and its words from
// the program word on, never empty
pub(crate) struct Invocation {
    pub(crate) segment: String,
    pub(crate) words: Vec<String>,
}

// spec: canon-kit/SPEC.md §check-docs-cmd — the invocation position: each segment's first word, or
// for an interpreter head its first operand not opening with `-`; `assignments` passes over a leading
// `NAME=value` run first, which check-procedure-declaration's arm D reads and (A) does not
pub(crate) fn invocations(line: &str, assignments: bool) -> Vec<Invocation> {
    let mut out = Vec::new();
    for seg in crate::bashscan::split_commands(line) {
        let cmd = strip_prompt(seg.trim_start());
        let mut words: Vec<&str> = cmd.split_whitespace().collect();
        if assignments {
            let lead = words.iter().take_while(|w| super::command_liveness::is_assignment(w)).count();
            words.drain(..lead);
        }
        let Some(first) = words.first() else {
            continue;
        };
        let at = if matches!(*first, "bash" | "sh" | "source" | ".") {
            match words.iter().skip(1).position(|w| !w.starts_with('-')) {
                Some(p) => p + 1,
                None => continue,
            }
        } else {
            0
        };
        out.push(Invocation { segment: cmd.trim().to_string(), words: words[at..].iter().map(|w| (*w).to_string()).collect() });
    }
    out
}

// spec: canon-kit/SPEC.md §check-docs-cmd — a copied shell prompt is not the executable
fn strip_prompt(cmd: &str) -> &str {
    let b = cmd.as_bytes();
    if b.is_empty() || !matches!(b[0], b'$' | b'#') {
        return cmd;
    }
    let mut i = 1usize;
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\x0b' | b'\x0c' | b'\r') {
        i += 1;
    }
    if i == 1 {
        return cmd;
    }
    &cmd[i..]
}

// spec: canon-kit/SPEC.md §check-docs-cmd — only an invoked repo-relative `.sh` path counts,
// after the quote and paren trims
fn invoked_script(w: &str) -> Option<String> {
    let e = trim_word(w);
    for lead in ["./", ".", "/", ""] {
        let rest = match e.strip_prefix(lead) {
            Some(r) => r,
            None => continue,
        };
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() < 2 || !parts.iter().all(|p| seg_ok(p)) {
            continue;
        }
        let last = parts[parts.len() - 1];
        if last.ends_with(".sh") && last.len() > 3 {
            return Some(e.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(dir: &str, args: &[&str]) {
        let mut argv: Vec<&str> = vec!["-C", dir, "-c", "user.name=t", "-c", "user.email=t@t"];
        argv.extend_from_slice(args);
        let out = proc::run(&programs::GIT, &argv).expect("git runs");
        assert_eq!(out.code(), Some(0), "git {:?}", args);
    }

    // spec: canon-kit/SPEC.md §check-docs-cmd — the retired set's staged half: a deletion the
    // index holds against HEAD is retired before any commit records it
    #[test]
    fn the_retired_set_holds_history_and_staged_deletions() {
        let dir = std::env::temp_dir().join(format!("cw-docs-cmd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        let d = walk::normalize_abs(&dir.display().to_string());
        git(&d, &["init", "-q"]);
        assert!(retired_set(&d).unwrap().is_empty());
        for f in ["bin/old.sh", "bin/staged.sh", "bin/kept.sh"] {
            std::fs::write(dir.join(f), "x\n").unwrap();
        }
        git(&d, &["add", "."]);
        git(&d, &["commit", "-q", "-m", "a"]);
        git(&d, &["rm", "-q", "bin/old.sh"]);
        git(&d, &["commit", "-q", "-m", "b"]);
        git(&d, &["rm", "-q", "--cached", "bin/staged.sh"]);
        let set = retired_set(&d).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(set.contains("bin/old.sh"));
        assert!(set.contains("bin/staged.sh"));
        assert!(!set.contains("bin/kept.sh"));
    }

    #[test]
    fn a_cited_path_needs_two_segments_and_an_extension() {
        assert_eq!(cited_path("`bin/x.sh`,"), Some("bin/x.sh".to_string()));
        assert_eq!(cited_path("./lib/gate.sh"), Some("lib/gate.sh".to_string()));
        assert_eq!(cited_path("x.sh"), None);
        assert_eq!(cited_path("bin/tool"), None);
        assert_eq!(cited_path("a/.gitignore"), None);
        assert_eq!(cited_path("../a/b.sh"), None);
        assert_eq!(cited_path("*/SPEC.md"), None);
        assert_eq!(cited_path("/abs/b.sh"), None);
    }

    #[test]
    fn an_amendment_basename_is_path_shaped_in_one_segment() {
        let g = "SPEC-*.md";
        assert_eq!(cited_amendment("`SPEC-sqlite.md`,", g), Some("SPEC-sqlite.md".to_string()));
        assert_eq!(cited_amendment("./SPEC-x.md", g), Some("SPEC-x.md".to_string()));
        assert_eq!(cited_amendment("SPEC.md", g), None);
        assert_eq!(cited_amendment("README.md", g), None);
        assert_eq!(cited_amendment("SPEC-<name>.md", g), None);
        assert_eq!(cited_amendment("SPEC-x.md", ""), None);
    }

    #[test]
    fn a_valved_line_exempts_citations_and_still_yields_its_knobs() {
        let valve = TemporalValve::new(vec!["History".into()], vec![]);
        let text = "<!-- manifest-temporal-exempt: port record -->\n`bin/a.sh` `GATE_SDK_NATIVE_BIN`\n## History\n`bin/b.sh`\n## Now\n`bin/c.sh` `GATE_SDK_NATIVE_BIN`\n";
        let toks = scan(text, &["GATE_SDK_".to_string()], "SPEC-*.md", &valve, true);
        let cited: Vec<String> = toks
            .iter()
            .filter_map(|t| match t {
                Token::Cited(_, s) => Some(s.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(cited, vec!["bin/c.sh".to_string()]);
        assert!(toks.iter().any(|t| matches!(t, Token::Knob(2, _, true))));
        assert!(toks.iter().any(|t| matches!(t, Token::Knob(6, _, false))));
    }
}
