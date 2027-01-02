// spec: canon-kit/SPEC.md §The shared spec adapters — the binary side of the corpus primitive the
// manifest-narration gate family shares: ported once and proved N times, so a per-gate
// copy of the derivation has no place to exist
use crate::exit::Fault;
use crate::programs;
use crate::walk;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::walk::knob_array;

// spec: canon-kit/SPEC.md §The shared spec adapters — the finders skip `templates/` stubs; the shell
// filters the emitted path with a fixed substring, so the port matches on the same one
fn under_templates(p: &str) -> bool {
    p.contains("/templates/")
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — a hit's remainder under the root, its
// absolute spelling read against the absolute root; `None` is an absolute glob's hit outside it
fn rel_in<'a>(root: &str, abs_root: &str, p: &'a str) -> Option<&'a str> {
    match walk::rel_under(root, p) {
        Some(r) => Some(r),
        None if walk::path_root(p).is_some() => walk::rel_under(abs_root, p),
        None => Some(p),
    }
}

// spec: canon-kit/SPEC.md §check-spec-pointer — a prose-surface candidate joins the
// manifest set iff slot-free. That pattern is a kit literal rather than consumer config,
// so the port hand-writes the two shapes and owes no regex engine.
fn slot_free(path: &Path) -> Result<bool, String> {
    let text = read_text(path)?;
    for line in text.lines() {
        if line.starts_with("CONSUMER BINDING") {
            return Ok(false);
        }
        if has_binding_slot(line) {
            return Ok(false);
        }
    }
    Ok(true)
}

// spec: canon-kit/SPEC.md §check-spec-pointer — the binding-slot half of that pattern
fn has_binding_slot(line: &str) -> bool {
    let b = line.as_bytes();
    let mut i = 0usize;
    while i + 2 < b.len() {
        if b[i] == b'*' && b[i + 1] == b'<' && b[i + 2].is_ascii_lowercase() {
            let mut j = i + 3;
            while j < b.len() && (b[j].is_ascii_lowercase() || b[j].is_ascii_digit() || b[j] == b'-')
            {
                j += 1;
            }
            if j < b.len() && b[j] == b':' {
                return true;
            }
        }
        i += 1;
    }
    false
}

pub fn read_text(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn cwd() -> String {
    crate::walk::cwd().unwrap_or_else(|_| ".".to_string())
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the absolute form both operands of
// `_spec_prune_kit_roots`' prefix test take: one function rather than a root's and a file's,
// because the four cases that separated them were `walk::abs_against`'s all along
fn abs(p: &str) -> String {
    walk::abs_against(&cwd(), p)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — `_spec_prune_kit_roots`: exclude a file whose
// absolute path falls under a kit root that is a strict descendant of the scan root. An
// ancestor root never prunes; `walk::prune_dirs` is the other, by-directory-name rule.
pub fn prune_kit_roots(root: &str, files: Vec<PathBuf>) -> Result<Vec<PathBuf>, String> {
    if walk::knob_scalar("CANON_KIT_SCAN_KIT_ROOTS")? == "1" {
        return Ok(files);
    }
    let root_abs = abs(root);
    let mut roots: Vec<String> = Vec::new();
    for r in walk::kit_roots()? {
        if r.is_empty() {
            continue;
        }
        let rabs = abs(&r);
        if walk::under(&root_abs, &rabs) {
            roots.push(rabs);
        }
    }
    if roots.is_empty() {
        return Ok(files);
    }
    Ok(files
        .into_iter()
        .filter(|f| {
            let fabs = abs(&f.display().to_string());
            !roots.iter().any(|r| walk::under(r, &fabs))
        })
        .collect())
}

// spec: canon-kit/SPEC.md §The shared spec adapters — `spec_canonical_specs`: the SPEC-name find, directory-pruned
// and kit-root pruned. Lifted out of `manifest_files`' default branch rather than written twice.
pub fn canonical_specs(root: &str) -> Result<Vec<PathBuf>, String> {
    let spec_name = walk::knob_scalar("CANON_KIT_SPEC_NAME")?;
    let prune = canon_spec_prune()?;
    let specs = walk::find_named_pruning(Path::new(root), &[spec_name.as_str()], &prune)?;
    prune_kit_roots(root, specs)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the kit mirror's output root, read by the
// generator, its freshness comparator and the canonical-spec prune through this one reader, in the
// knob-path token's normal form so the registry's declared prune resolves to the same string
pub fn mirror_root() -> Result<String, String> {
    let v = walk::knob_scalar("CANON_KIT_MIRROR_ROOT")?;
    let t = v.trim_end_matches('/');
    Ok(t.strip_prefix("./").unwrap_or(t).to_string())
}

const TEMPLATES_PRUNE: &str = "**/templates";

// spec: canon-kit/SPEC.md §The shared spec adapters — the templates convention and the kit mirror's
// output root, built at run time from the knob
pub fn canon_spec_prune() -> Result<Vec<String>, String> {
    Ok(vec![TEMPLATES_PRUNE.to_string(), format!("{}/*", mirror_root()?)])
}

pub const CANON_SPEC_PRUNE_DECL: &str = "**/templates,knob:CANON_KIT_MIRROR_ROOT/*";

// spec: canon-kit/SPEC.md §The shared spec adapters — `spec_amendments`: the amendment-glob find,
// `templates/`-filtered and kit-root pruned, selecting by a glob on the basename where
// `canonical_specs` above selects by a literal name; a directory it cannot walk refuses the set
pub fn amendments(root: &str) -> Result<Vec<PathBuf>, String> {
    amendments_in(root, &walk::prune_dirs()?, under_templates)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the amendments of the subject and of the queue's
// holder as one set, each walk leaving the other's tree to it, and either refusing whole; with no
// holder, the walk above
pub fn amendments_held(root: &str, holder: Option<&str>) -> Result<Vec<String>, String> {
    let (mut out, held) = walk_held(root, holder, |e| e, |tree, prune, held| {
        let own = |p: &str| under_templates(&format!("/{}", walk::rel_under(tree, p).unwrap_or(p)));
        if held { amendments_in(tree, prune, own) } else { amendments_in(tree, prune, under_templates) }
    })?;
    out.extend(held.unwrap_or_default());
    Ok(out.into_iter().map(|p| p.display().to_string()).collect())
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the two-tree walk over the caller's finder, told
// which tree is the holder's: each tree's prune names the other and is read from its own root
pub fn walk_held<T, E>(
    root: &str,
    holder: Option<&str>,
    refused: impl Fn(String) -> E,
    mut find: impl FnMut(&str, &walk::Prune, bool) -> Result<T, E>,
) -> Result<(T, Option<T>), E> {
    let prune = walk::prune_dirs().map_err(&refused)?;
    let Some(top) = holder else { return Ok((find(root, &prune, false)?, None)) };
    let subject = find(root, &prune.with_dir(top), false)?;
    let held = walk::prune_from(walk::knob_scalar, top).and_then(|p| Ok(p.with_dir(&walk::cwd()?)));
    Ok((subject, Some(find(top, &held.map_err(&refused)?, true)?)))
}

fn amendments_in(root: &str, prune: &walk::Prune, skeleton: impl Fn(&str) -> bool) -> Result<Vec<PathBuf>, String> {
    let glob = walk::knob_scalar("CANON_KIT_AMENDMENT_GLOB")?;
    let hits: Vec<PathBuf> = walk::find_matching(Path::new(root), prune, &[glob])
        .map_err(|e| {
            format!(
                "{} — an amendment there would go unread, so none is judged: make it readable, or hold it out of the walk with {} or {}",
                e,
                walk::PRUNE_EXTRA_DIRS_KNOB,
                walk::PRUNE_PATHS_KNOB
            )
        })?
        .into_iter()
        .filter(|p| !skeleton(&p.display().to_string()))
        .collect();
    prune_kit_roots(root, hits)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the tracked corpus a spelling is read over: `git ls-files`
// under the root, minus the paths the caller holds out, minus `CANON_KIT_RETIRED_SPELLING_EXCLUDE`;
// `top` is the other work tree the root and every path is relative to, `None` the working directory's
pub fn spelling_corpus(top: Option<&str>, root: &str, held: &[String], what: &str) -> Result<Vec<String>, Fault> {
    if top.is_none() && walk::toplevel_opt().map_err(Fault::tool)?.is_none() {
        return Err(Fault::refused(format!("not a git repository — cannot enumerate the {}", what)));
    }
    let listing = crate::listing::tracked(top, &[root]).map_err(|e| {
        Fault::tool(e.text_or(|code| format!("git ls-files exited {} — the {} could not be enumerated", code.unwrap_or(-1), what)))
    })?;
    let exclude = knob_array("CANON_KIT_RETIRED_SPELLING_EXCLUDE").map_err(Fault::refused)?;
    Ok(listing
        .into_iter()
        .filter(|p| !held.iter().any(|a| a == p))
        .filter(|p| !exclude.iter().any(|g| walk::pattern_match(g, p)))
        .collect())
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the sorted spelling the two spec-corpus members read,
// where the shell pipes the finder through `sort`. A byte sort, per the kit-roots cohort's
// ruling that the compiled form implements set semantics rather than a locale's collation.
pub fn canonical_specs_sorted(root: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = canonical_specs(root)?
        .into_iter()
        .map(|p| p.display().to_string())
        .collect();
    out.sort();
    Ok(out)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — `spec_manifest_files`, all three branches in the
// one place the cohort calls. The `CLAUDE.md` find is neither `templates/`-filtered nor
// kit-root pruned while the other two are; the asymmetry is reproduced, not tidied.
// spec: canon-kit/SPEC.md §The shared spec adapters — both configured branches expand through
// `glob_corpus`, so a consumer's `**` narrows by the shared prune set exactly as the default
// branch's walks do rather than admitting fixture trees and a concurrent build's output
pub fn manifest_files(root: &str) -> Result<Vec<PathBuf>, String> {
    let mut out: Vec<PathBuf> = Vec::new();
    let manifest_globs = knob_array("CANON_KIT_MANIFEST_FILES")?;
    let rootp = Path::new(root);
    if !manifest_globs.is_empty() {
        for f in walk::glob_corpus(rootp, &manifest_globs)? {
            if f.is_file() {
                out.push(f);
            }
        }
    } else {
        out.extend(canonical_specs(root)?);

        // consumer-value-exempt: the default branch's file name; CANON_KIT_MANIFEST_FILES replaces the branch
        let readmes = walk::find_named(rootp, &["README.md"])?
            .into_iter()
            .filter(|p| !under_templates(&p.display().to_string()))
            .collect();
        out.extend(prune_kit_roots(root, readmes)?);

        // consumer-value-exempt: the default branch's file name; CANON_KIT_MANIFEST_FILES replaces the branch
        out.extend(walk::find_named(rootp, &["CLAUDE.md"])?);
    }
    let tracked = Tracked::at(root)?;
    let mut out: Vec<PathBuf> = out.into_iter().filter(|f| tracked.keeps(root, f)).collect();
    let prose_globs = knob_array("CANON_KIT_PROSE_SURFACE_GLOBS")?;
    if !prose_globs.is_empty() {
        for f in walk::glob_corpus(rootp, &prose_globs)? {
            if f.is_file() && tracked.keeps(root, &f) && slot_free(&f)? {
                out.push(f);
            }
        }
    }
    Ok(out)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the manifest set is the tracked set inside a
// work tree and the walk outside one; `None` is the walk, and the string is the root made absolute
struct Tracked(Option<(std::collections::HashSet<Vec<u8>>, String)>);

impl Tracked {
    fn at(root: &str) -> Result<Tracked, String> {
        if walk::toplevel_in_opt(root)?.is_none() {
            return Ok(Tracked(None));
        }
        let listed = crate::proc::run(&programs::GIT, &["-C", root, "ls-files", "-z"])?;
        let raw = match listed.stdout() {
            Some(o) => o,
            None => return Err(format!("git ls-files failed in {} — the tracked set is unknown", root)),
        };
        let set = raw.split(|b| *b == 0).filter(|s| !s.is_empty()).map(<[u8]>::to_vec).collect();
        Ok(Tracked(Some((set, walk::abs_against(&walk::cwd()?, root)))))
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — byte-exact against the index, the
    // separator folded only where `\` is one; an absolute hit outside the root is no index's to judge
    fn keeps(&self, root: &str, f: &Path) -> bool {
        let Some((set, abs_root)) = &self.0 else { return true };
        let p = f.display().to_string();
        let Some(rel) = rel_in(root, abs_root, &p) else { return true };
        let rel = strip_dot_slash(rel);
        let rel = if cfg!(windows) { rel.replace('\\', "/") } else { rel };
        set.contains(rel.as_bytes())
    }
}

pub const COMMENT_SURFACE: &str = "CANON_KIT_COMMENT_SURFACE";
pub const TODO_TASK_SURFACE: &str = "CANON_KIT_TODO_TASK_SURFACE";
pub const DEPRECATION_SURFACE: &str = "CANON_KIT_DEPRECATION_SURFACE";
pub const SPEC_POINTER_SURFACE: &str = "CANON_KIT_SPEC_POINTER_SURFACE";

// spec: canon-kit/SPEC.md §The shared spec adapters — `_spec_comment_surface`: the governed-source corpus
// across all four of its arms, with `templates/` kept for the tier gate and pruned for the
// three members that read it as placeholder-by-design
// spec: canon-kit/SPEC.md §The shared spec adapters — the knob selects which *files* the corpus is drawn from and
// nothing else, so every arm past that point is the corpus's definition rather than one branch's and
// both branches pass through all five of them
// spec: canon-kit/SPEC.md §Layout and configuration — `selector` names the knob that selects the files, and an
// empty per-gate selector falls back to the shared one rather than unioning with it
pub fn comment_surface(root: &str, with_templates: bool, selector: &str) -> Result<Vec<String>, String> {
    let rootp = Path::new(root);
    let abs_root = walk::abs_against(&walk::cwd()?, root);
    let mut globs = knob_array(selector)?;
    if globs.is_empty() && selector != COMMENT_SURFACE {
        globs = knob_array(COMMENT_SURFACE)?;
    }
    let actions = comment_actions()?;
    let mut selected: Vec<PathBuf> = if globs.is_empty() {
        walk::find_files(rootp, &["sh", "gate"])?
    } else {
        // spec: canon-kit/SPEC.md §check-comment-tier — the prune set bounds the `**` descent and
        // then the result, the second for a glob that names a pruned directory outright, read
        // under the scan root alone, joined to it for the path half
        let prune = walk::prune_dirs()?.without_vendored();
        walk::glob_files_pruned(rootp, &globs, &prune)?
            .into_iter()
            .filter(|f| {
                let p = f.display().to_string();
                f.is_file() && !rel_in(root, &abs_root, &p).is_some_and(|r| prune.pruned_under(root, r))
            })
            .collect()
    };
    if actions {
        for (f, _) in crate::actions_run::actions_files(rootp)?.files {
            if !selected.contains(&f) {
                selected.push(f);
            }
        }
    }
    let found: Vec<PathBuf> = selected
        .into_iter()
        .filter(|p| {
            let p = p.display().to_string();
            with_templates || rel_in(root, &abs_root, &p).is_none() || !under_templates(&p)
        })
        .collect();
    // spec: gate-sdk/SPEC.md §lib/gate.sh — a byte sort where the shell pipes through `sort`:
    // the kit-roots cohort's ruling that the compiled form implements the contract's set
    // semantics rather than a locale's collation
    let mut out: Vec<String> = prune_kit_roots(root, found)?
        .into_iter()
        .map(|p| p.display().to_string())
        .collect();
    out.sort();
    out.extend(workflow_tier(root)?);
    Ok(out)
}

// spec: canon-kit/SPEC.md §Layout and configuration — `CANON_KIT_COMMENT_ACTIONS` is `off` or `on`,
// and any other value refuses rather than resolving to either
fn comment_actions() -> Result<bool, String> {
    match walk::knob_scalar("CANON_KIT_COMMENT_ACTIONS")?.as_str() {
        "off" => Ok(false),
        "on" => Ok(true),
        v => Err(format!("CANON_KIT_COMMENT_ACTIONS must be off|on (got '{}')", v)),
    }
}

// spec: canon-kit/SPEC.md §check-spec-pointer — the workflow directory's tracked tier,
// whatever the extension. A `git` that cannot answer leaves the tier empty exactly as the
// shell's per-file `|| continue` does; the arm is reproduced rather than tightened here.
// spec: gate-sdk/SPEC.md §Fail-closed contract — a name that is not UTF-8 is no failed listing, and refuses
fn workflow_tier(root: &str) -> Result<Vec<String>, String> {
    use crate::listing::Refusal;
    // spec: gate-sdk/SPEC.md §Layout and configuration — globbed and matched under the scan root,
    // so the anchored directory is folded onto the subject tree
    let wf = walk::knob_folded("GATE_SDK_WORKFLOW_DIR")?;
    let members = match crate::listing::tracked(Some(root), &[&wf]) {
        Ok(names) => names,
        Err(Refusal::Failed(_)) => return Ok(Vec::new()),
        Err(other) => return Err(other.text()),
    };
    let mut out: Vec<String> = Vec::new();
    for f in walk::glob_files(Path::new(root), &[format!("{}/*", wf)])? {
        let p = f.display().to_string();
        if !f.is_file() {
            continue;
        }
        let rel = rel_to_root(root, &p);
        if members.iter().any(|m| m.as_str() == rel) {
            out.push(p);
        }
    }
    Ok(out)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Leader {
    Hash,
    Line,
    Open,
    Star,
}

// spec: canon-kit/SPEC.md §The shared spec adapters — one full-line comment: `text` is all that
// follows the leader, `body` the same with a doc marker and a block's closer off
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CommentLine<'a> {
    pub leader: Leader,
    pub text: &'a str,
    pub body: &'a str,
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the comment-leader reader over one line alone:
// a star or a closer opening it is a block's inner line, whatever language the file is in
pub fn comment_leader<'a>(line: &'a str) -> Option<CommentLine<'a>> {
    let t = line.trim_start_matches([' ', '\t']);
    let unclosed = |s: &'a str| s.split_once("*/").map_or(s, |(open, _)| open.trim_end_matches('*'));
    let (leader, text, body) = if let Some(text) = t.strip_prefix('#') {
        (Leader::Hash, text, text.trim_start_matches('#'))
    } else if t.starts_with("//") {
        let text = t.trim_start_matches('/');
        let inner = if t.len() - text.len() == 2 { text.strip_prefix('!') } else { None };
        (Leader::Line, text, inner.unwrap_or(text))
    } else if let Some(text) = t.strip_prefix("/*") {
        let body = unclosed(text);
        (Leader::Open, text, body.strip_prefix('!').unwrap_or_else(|| body.trim_start_matches('*')))
    } else {
        (Leader::Star, t.strip_prefix('*')?, unclosed(t).strip_prefix('*').unwrap_or(""))
    };
    Some(CommentLine { leader, text, body })
}

// spec: canon-kit/SPEC.md §The shared spec adapters — `spec_comment_whitelisted`: bash's `[[ rel == $g ]]`,
// whose `*` crosses `/` because it has no pathname semantics
pub fn comment_whitelisted(rel: &str, whitelist: &[String]) -> bool {
    whitelist.iter().any(|g| walk::pattern_match(g, rel))
}

// spec: canon-kit/SPEC.md §check-amendment-queue — presence is probed on the link itself, so a dangling link is present
pub fn queue_present(queue: &str) -> Result<bool, String> {
    match std::fs::symlink_metadata(queue) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("cannot stat {}: {}", queue, e)),
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — `spec_queue_slugs`: one walk emitting live for an
// entry heading in an active or deferred section and done for a bare-slug bullet outside them
// spec: gate-sdk/SPEC.md §check-gate-exemption-tasks — the format is written again here
// rather than `crate::queue`'s adapters called: canon-kit is one of its independent holders,
// and two modules in one crate are still two holders where one shared function is not
pub struct QueueSlugs {
    pub live: Vec<String>,
    pub done: Vec<String>,
}

pub fn queue_slugs(path: &Path) -> Result<QueueSlugs, String> {
    let active_names = knob_array("CANON_KIT_ACTIVE_SECTIONS")?;
    let deferred = walk::knob_scalar("CANON_KIT_DEFERRED_SECTION")?;
    let icebox = walk::knob_scalar("CANON_KIT_ICEBOX_SECTION")?;
    let text = read_text(path)?;
    let mut out = QueueSlugs {
        live: Vec::new(),
        done: Vec::new(),
    };
    let mut active = false;
    for raw in text.lines() {
        if let Some(head) = raw.strip_prefix("## ") {
            let name = trim_posix_end(head);
            active = active_names.iter().any(|n| n == name)
                || name == deferred
                || (!icebox.is_empty() && name == icebox);
            continue;
        }
        if active {
            if let Some(s) = entry_heading_slug(raw) {
                out.live.push(s.to_string());
            }
            continue;
        }
        if let Some(rest) = bullet_lead(raw) {
            let body = trim_posix_end(rest);
            if is_slug(body) {
                out.done.push(body.to_string());
            }
        }
    }
    Ok(out)
}

pub(crate) const LOOKUP_CMD: &str = "CANON_KIT_TASK_LOOKUP_CMD";
pub(crate) const LOOKUP_TIMEOUT: &str = "CANON_KIT_TASK_LOOKUP_TIMEOUT";
const GATE_LOOKUP_CMD: &str = "GATE_SDK_TASK_LOOKUP_CMD";
const GATE_LOOKUP_TIMEOUT: &str = "GATE_SDK_TASK_LOOKUP_TIMEOUT";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TaskClass {
    Once,
    Reusable,
}

// spec: canon-kit/SPEC.md §check-todo-task-liveness — a stale finding names the class a lookup answered
pub fn closed_as(class: Option<TaskClass>) -> String {
    match class {
        None => "done".to_string(),
        Some(TaskClass::Once) => "closed (once)".to_string(),
        Some(TaskClass::Reusable) => "closed (reusable)".to_string(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    Live(Option<TaskClass>),
    Closed(Option<TaskClass>),
    Unknown,
}

// spec: gate-sdk/SPEC.md §The task lookup command — one command, opened under the names of the knobs
// its caller read, which every message carries
pub struct TaskLookup {
    cmd: &'static str,
    timeout: &'static str,
    program: programs::Program,
    argv: Vec<String>,
    secs: u64,
    root: PathBuf,
}

type Answers = Mutex<Vec<((Vec<String>, String), Task)>>;

fn answers() -> &'static Answers {
    static ANSWERS: Answers = Mutex::new(Vec::new());
    &ANSWERS
}

fn open_task_lookup(cmd: &'static str, timeout: &'static str, root: &str) -> Result<Option<TaskLookup>, Fault> {
    let argv = command(cmd).map_err(Fault::refused)?;
    if argv.is_empty() {
        return Ok(None);
    }
    let raw = walk::knob_scalar(timeout).map_err(Fault::refused)?;
    let secs = knob_int(timeout, &raw)?;
    let program = programs::Program::consumer(cmd, argv[0].as_str());
    Ok(Some(TaskLookup { cmd, timeout, program, argv, secs, root: PathBuf::from(root) }))
}

// spec: gate-sdk/SPEC.md §The task lookup command — the lookup of a gate that reads the gate-sdk knobs
pub fn gate_task_lookup(root: &str) -> Result<Option<TaskLookup>, Fault> {
    open_task_lookup(GATE_LOOKUP_CMD, GATE_LOOKUP_TIMEOUT, root)
}

impl TaskLookup {
    pub fn source(&self) -> String {
        format!("{} ({})", self.cmd, self.argv[0])
    }

    pub fn resolve(&self, slug: &str) -> Result<Task, Fault> {
        if !is_slug(slug) {
            return Ok(Task::Unknown);
        }
        let key = (self.argv.clone(), slug.to_string());
        if let Some((_, t)) = answers().lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| *k == key) {
            return Ok(*t);
        }
        let mut args: Vec<&str> = self.argv[1..].iter().map(String::as_str).collect();
        args.push(slug);
        let failed = |what: String| format!("{}: the lookup of '{}' {} — treating as failure (not clean)", self.cmd, slug, what);
        let bytes = crate::proc::framed_spawn(&self.program, self.timeout, &args, self.secs, &self.root, failed)?;
        let text = String::from_utf8(bytes).map_err(|_| Fault::input(failed("printed output that is not UTF-8".to_string())))?;
        let Some(task) = task_answer(&text) else {
            return Err(Fault::input(failed(format!(
                "printed '{}', not one line of 'live|closed once|reusable' or 'unknown'",
                text.trim_end()
            ))));
        };
        answers().lock().unwrap_or_else(|e| e.into_inner()).push((key, task));
        Ok(task)
    }
}

// spec: gate-sdk/SPEC.md §The task lookup command — what a finding on an unknown slug adds for a word
// `TaskLookup::resolve` never put to the command
pub fn unasked(slug: &str) -> &'static str {
    if is_slug(slug) {
        ""
    } else {
        " — the word is no task slug ([a-z0-9][a-z0-9-]*), so the command was not asked"
    }
}

enum TaskSource {
    Queue { path: String, slugs: QueueSlugs },
    Command(TaskLookup),
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the task resolver the task-marker gates and check-supersession read
pub struct TaskResolver {
    source: TaskSource,
}

pub enum OpenedTasks {
    Resolver(TaskResolver),
    NoQueue(String),
}

impl TaskResolver {
    // spec: canon-kit/SPEC.md §The shared spec adapters — a set command is the source and no queue is
    // read, the operand included
    pub fn open(root: &str, queue_operand: Option<&String>) -> Result<OpenedTasks, Fault> {
        if let Some(lookup) = open_task_lookup(LOOKUP_CMD, LOOKUP_TIMEOUT, root)? {
            return Ok(OpenedTasks::Resolver(TaskResolver { source: TaskSource::Command(lookup) }));
        }
        let path = match queue_operand {
            Some(q) => q.clone(),
            None => walk::knob_scalar("CANON_KIT_QUEUE_FILE").map_err(Fault::refused)?,
        };
        if !queue_present(&path).map_err(Fault::input)? {
            return Ok(OpenedTasks::NoQueue(path));
        }
        if !Path::new(&path).is_file() {
            return Err(Fault::input(format!("not a file: {}", path)));
        }
        let slugs = queue_slugs(Path::new(&path)).map_err(Fault::input)?;
        Ok(OpenedTasks::Resolver(TaskResolver { source: TaskSource::Queue { path, slugs } }))
    }

    pub fn source(&self) -> String {
        match &self.source {
            TaskSource::Queue { path, .. } => format!("the queue {}", path),
            TaskSource::Command(lookup) => lookup.source(),
        }
    }

    pub fn resolve(&self, slug: &str) -> Result<Task, Fault> {
        match &self.source {
            TaskSource::Queue { slugs, .. } => Ok(if slugs.live.iter().any(|s| s == slug) {
                Task::Live(None)
            } else if slugs.done.iter().any(|s| s == slug) {
                Task::Closed(None)
            } else {
                Task::Unknown
            }),
            TaskSource::Command(lookup) => lookup.resolve(slug),
        }
    }
}

// spec: gate-sdk/SPEC.md §The task lookup command — one line, split on ASCII whitespace
pub fn task_answer(text: &str) -> Option<Task> {
    let line = text.strip_suffix('\n').unwrap_or(text);
    if line.contains('\n') {
        return None;
    }
    let words: Vec<&str> = line.split_ascii_whitespace().collect();
    let class = |w: &str| match w {
        "once" => Some(TaskClass::Once),
        "reusable" => Some(TaskClass::Reusable),
        _ => None,
    };
    match words.as_slice() {
        ["unknown"] => Some(Task::Unknown),
        ["live", c] => class(c).map(|c| Task::Live(Some(c))),
        ["closed", c] => class(c).map(|c| Task::Closed(Some(c))),
        _ => None,
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — `^[[:space:]]*-[[:space:]]+`, returning what follows
fn bullet_lead(line: &str) -> Option<&str> {
    let b = line.as_bytes();
    let mut i = skip_space(b, 0);
    if b.get(i) != Some(&b'-') {
        return None;
    }
    i += 1;
    let after = skip_space(b, i);
    if after == i {
        return None;
    }
    Some(&line[after..])
}

fn trim_posix_end(s: &str) -> &str {
    let b = s.as_bytes();
    let mut e = b.len();
    while e > 0 && is_space(b[e - 1]) {
        e -= 1;
    }
    &s[..e]
}

pub fn is_slug(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() || !(b[0].is_ascii_lowercase() || b[0].is_ascii_digit()) {
        return false;
    }
    b.iter()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

// spec: queue-kit/SPEC.md §The queue format — the entry predicate re-implemented: `### <slug>`, or
// `#### <slug>` for a sub-task, the heading's whole text the slug
pub fn entry_heading_slug(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("#### ").or_else(|| line.strip_prefix("### "))?;
    let slug = trim_posix_end(rest);
    is_slug(slug).then_some(slug)
}

// spec: gate-sdk/SPEC.md §Output contract — the configuration is read before the walk, so a
// malformed knob refuses and a fault the walk then reports is the input's
pub fn configured_manifest_files(root: &str) -> Result<Vec<PathBuf>, Fault> {
    knob_array("CANON_KIT_MANIFEST_FILES").map_err(Fault::refused)?;
    walk::prune_dirs().map_err(Fault::refused)?;
    walk::kit_roots().map_err(Fault::refused)?;
    manifest_files(root).map_err(Fault::input)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the manifest set as the members that sort it read
// it: `spec_manifest_files … | sed 's#^\./##' | sort -u`
pub fn manifest_files_sorted_stripped(root: &str) -> Result<Vec<String>, Fault> {
    let mut v: Vec<String> = configured_manifest_files(root)?
        .into_iter()
        .map(|p| strip_dot_slash(&p.display().to_string()))
        .collect();
    v.sort();
    v.dedup();
    Ok(v)
}

pub fn spec_name() -> Result<String, String> {
    walk::knob_scalar("CANON_KIT_SPEC_NAME")
}

// spec: canon-kit/SPEC.md §check-md-refs — `realpath -m --relative-to=. -- <p>`, shared by
// the two members that resolve a doc-relative token so neither carries a path algebra of
// its own — and now carrying none itself
// spec: gate-sdk/SPEC.md §The crate's crosser — the absoluteness test and the join are
// `abs_against`'s, the relativization `relative_to`'s, which also answers a differing root with
// the target unchanged rather than climbing out of it with `..`
pub fn relative_to_cwd(p: &str) -> String {
    let cwd = crate::walk::cwd().unwrap_or_else(|_| "/".to_string());
    walk::relative_to(&cwd, &walk::abs_against(&cwd, p))
}

// spec: gate-sdk/SPEC.md §Output contract — a knob value the kit's table validated as an integer, so
// a parse failure is a validator bug and refuses
pub fn knob_int<T: std::str::FromStr>(name: &str, raw: &str) -> Result<T, Fault>
where
    T::Err: std::fmt::Display,
{
    knob_validated(name, raw, "an integer")
}

// spec: gate-sdk/SPEC.md §Output contract — a knob the kit's table validated as an integer or the
// word `off`, read by name: `None` for off
pub fn knob_int_or_off(name: &str) -> Result<Option<usize>, Fault> {
    let raw = crate::walk::knob_refused(name)?;
    if raw == "off" {
        return Ok(None);
    }
    knob_int(name, &raw).map(Some)
}

// spec: gate-sdk/SPEC.md §Output contract — `knob_int`'s refusal for a threshold the table validated
// as a decimal, the message naming a number
pub fn knob_number<T: std::str::FromStr>(name: &str, raw: &str) -> Result<T, Fault>
where
    T::Err: std::fmt::Display,
{
    knob_validated(name, raw, "a number")
}

fn knob_validated<T: std::str::FromStr>(name: &str, raw: &str, what: &str) -> Result<T, Fault>
where
    T::Err: std::fmt::Display,
{
    raw.parse()
        .map_err(|e| Fault::refused(format!("{} is '{}', not {} despite table validation: {}", name, raw, what, e)))
}

// spec: gate-sdk/SPEC.md §The POSIX ERE matcher — the one shape a member turns an `EreError`
// into: exit 2 naming the offending pattern and the knob it came from, so a consumer whose
// vocabulary uses a construct the compiled substrate refuses is told which knob to fix
pub fn compile_pattern(pattern: &str, knob: &str) -> Result<crate::ere::Ere, String> {
    crate::ere::Ere::compile(pattern).map_err(|e| {
        format!(
            "the pattern '{}' from {} does not compile: {} — treating as failure (not clean)",
            pattern, knob, e
        )
    })
}

pub fn strip_dot_slash(s: &str) -> String {
    s.strip_prefix("./").unwrap_or(s).to_string()
}

pub fn rel_to_root(root: &str, p: &str) -> String {
    strip_dot_slash(walk::rel_under(root, p).unwrap_or(p))
}

pub fn sorted_unique(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v.dedup();
    v
}

// spec: canon-kit/SPEC.md §check-md-refs — the heading-to-anchor slug rule, held here rather than
// in either reader: `check-md-refs` resolves an `#anchor` against it and the runner's invariant
// line builds a published fragment with it, and two copies is how the two would come to disagree
// spec: canon-kit/SPEC.md §check-md-refs — each space becomes its own hyphen, as GitHub and the
// site's kramdown ids render it, so a dropped character between spaces leaves two
pub fn anchor_slug(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == ' ' || *c == '_' || *c == '-')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

// spec: gate-sdk/SPEC.md §Layout and configuration — `GATE_SDK_SPEC_BASE_URL`'s two placeholders
const SPEC_URL_DIR: &str = "{dir}";
const SPEC_URL_VERSION: &str = "{version}";

// spec: gate-sdk/SPEC.md §Layout and configuration — a brace outside the two placeholders, which
// would be printed as it stands
pub fn spec_url_refusal(value: &str) -> Option<String> {
    let rest = value.replace(SPEC_URL_DIR, "").replace(SPEC_URL_VERSION, "");
    rest.contains(['{', '}'])
        .then(|| format!("GATE_SDK_SPEC_BASE_URL takes the placeholders {} and {} alone (got '{}')", SPEC_URL_DIR, SPEC_URL_VERSION, value))
}

// spec: gate-sdk/SPEC.md §Consumer payload — the value with the installed version in place; `None`
// where it asks for a version the caller has none of, and `version` is asked only where it asks
pub fn versioned_spec_url(value: &str, version: impl FnOnce() -> Option<String>) -> Option<String> {
    if !value.contains(SPEC_URL_VERSION) {
        return Some(value.to_string());
    }
    version().map(|v| value.replace(SPEC_URL_VERSION, &v))
}

// spec: gate-sdk/SPEC.md §Consumer payload — the address of one published SPEC section, joined here
// alone: a value holding `{dir}` is the address of one SPEC, any other the base `<dir>/SPEC` joins
pub fn published_spec(value: &str, dir: &str, anchor: &str) -> String {
    let mut url = if value.contains(SPEC_URL_DIR) {
        value.replace(SPEC_URL_DIR, dir)
    } else {
        format!("{}/{}/SPEC", value.trim_end_matches('/'), dir)
    };
    if !anchor.is_empty() {
        url.push('#');
        url.push_str(anchor);
    }
    url
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the claim-gate primitives the two members share:
// the declaration grammar, the declaration roster, the governed-doc set behind its two
// exclude valves, and the command-knob vocabulary
pub fn declared_id(line: &str, tag: &str) -> Option<String> {
    let b = line.as_bytes();
    let mut i = skip_space(b, 0);
    if !b[i..].starts_with(b"<!--") {
        return None;
    }
    i = skip_space(b, i + 4);
    if !b[i..].starts_with(tag.as_bytes()) {
        return None;
    }
    i = skip_space(b, i + tag.len());
    let s = i;
    if i >= b.len() || !(b[i].is_ascii_lowercase() || b[i].is_ascii_digit()) {
        return None;
    }
    i += 1;
    while i < b.len() && (b[i].is_ascii_lowercase() || b[i].is_ascii_digit() || b[i] == b'-') {
        i += 1;
    }
    // spec: canon-kit/SPEC.md §check-install-claim — the id run and the `-->` terminator share
    // the hyphen, so the greedy run gives it back until the terminator matches: one grammar,
    // where the shell carried a detecting regex and a weaker extracting one that disagreed
    let mut end = i;
    loop {
        let j = skip_space(b, end);
        if b[j..].starts_with(b"-->") && skip_space(b, j + 3) == b.len() {
            return Some(String::from_utf8_lossy(&b[s..end]).into_owned());
        }
        if end > s + 1 && b[end - 1] == b'-' {
            end -= 1;
        } else {
            return None;
        }
    }
}

pub fn skip_space(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && is_space(b[i]) {
        i += 1;
    }
    i
}

pub struct Decl {
    pub file: String,
    pub line: usize,
    pub text: String,
    pub id: String,
}

pub fn declarations(files: &[String], tag: &str) -> Result<Vec<Decl>, String> {
    let mut out: Vec<Decl> = Vec::new();
    for f in files {
        let text = read_text(Path::new(f))?;
        for (idx, raw) in text.lines().enumerate() {
            if let Some(id) = declared_id(raw, tag) {
                out.push(Decl {
                    file: f.clone(),
                    line: idx + 1,
                    text: raw.to_string(),
                    id,
                });
            }
        }
    }
    Ok(out)
}

pub fn governed_docs(root: &str, own_exclude: &str) -> Result<Vec<String>, Fault> {
    let mut ex = knob_array(CANON_MDREF_EXCLUDE).map_err(Fault::refused)?;
    ex.extend(knob_array(own_exclude).map_err(Fault::refused)?);
    let mut v: Vec<String> = configured_manifest_files(root)?
        .into_iter()
        .map(|p| p.display().to_string())
        .collect();
    v.sort();
    v.dedup();
    Ok(v.into_iter()
        .filter(|f| {
            let rel = strip_dot_slash(f);
            let rel = walk::rel_under(root, &rel).unwrap_or(&rel);
            !ex.iter().any(|g| walk::pattern_match(g, rel))
        })
        .collect())
}

const CANON_MDREF_EXCLUDE: &str = "CANON_KIT_MDREF_EXCLUDE";

// spec: canon-kit/SPEC.md §The shared spec adapters — a command knob's argv; empty is no command,
// which each reader takes as its clean skip
pub fn command(knob: &str) -> Result<Vec<String>, String> {
    knob_array(knob)
}

type Lines = Vec<(String, String)>;
type Spawned = Mutex<Vec<((String, Vec<String>), Result<Lines, Fault>)>>;

fn spawned() -> &'static Spawned {
    static SPAWNED: Spawned = Mutex::new(Vec::new());
    &SPAWNED
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the argv spawned once per process and read as
// `<first>⇥<second>` lines under the two validation contracts that section states: a malformed
// knob is refused, a command that cannot run is a tool error and output that does not parse input
fn command_lines(knob: &'static str, slug_keyed: bool) -> Result<Lines, Fault> {
    let argv = command(knob).map_err(Fault::refused)?;
    let key = (knob.to_string(), argv.clone());
    if let Some((_, r)) = spawned().lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| *k == key) {
        return r.clone();
    }
    let parse = || -> Result<Lines, Fault> {
        let Some((program, rest)) = argv.split_first() else {
            return Ok(Vec::new());
        };
        let args: Vec<&str> = rest.iter().map(String::as_str).collect();
        let program = programs::Program::consumer(knob, program.as_str());
        let done = crate::proc::run(&program, &args).map_err(|e| Fault::tool(format!("{}: {}", knob, e)))?;
        let Some(stdout) = done.stdout() else {
            return Err(Fault::tool(format!(
                "{} exited {} — the vocabulary could not be read; treating as failure (not clean) ({})",
                knob,
                done.reported_code(),
                done.failure_report().unwrap_or_default()
            )));
        };
        let text = String::from_utf8_lossy(stdout).into_owned();
        let mut out: Lines = Vec::new();
        let refuse = |what: &str, line: &str| {
            Err(Fault::input(format!("{}: {}: '{}' — treating as failure (not clean)", knob, what, line)))
        };
        for line in text.lines().filter(|l| !l.is_empty()) {
            let Some((first, second)) = line.split_once('\t') else {
                return refuse("line has no tab", line);
            };
            if first.is_empty() || second.is_empty() {
                return refuse("empty field", line);
            }
            if second.contains('\t') {
                return refuse("extra tab in line", line);
            }
            if slug_keyed {
                if !is_slug(first) {
                    return refuse("id is not slug-shaped", first);
                }
                if out.iter().any(|(k, _)| k == first) {
                    return refuse("duplicate id", first);
                }
            }
            out.push((first.to_string(), second.to_string()));
        }
        Ok(out)
    };
    let r = parse();
    spawned().lock().unwrap_or_else(|e| e.into_inner()).push((key, r.clone()));
    r
}

// spec: canon-kit/SPEC.md §check-prose-enum — `<set-name>⇥<member>` lines, a set spanning many
pub fn enum_sets() -> Result<Lines, Fault> {
    command_lines("CANON_KIT_ENUM_SETS_CMD", false)
}

// spec: canon-kit/SPEC.md §check-measured-claim — `<key>⇥<value>` lines, one per slug-shaped key
pub fn measured_claims() -> Result<Lines, Fault> {
    command_lines("CANON_KIT_MEASURED_CLAIMS_CMD", true)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a claim vocabulary's `<id>⇥<ERE>` lines, every
// pattern compiled before the first corpus line is read
pub fn claim_vocabulary(cmd_knob: &'static str) -> Result<Vec<(String, crate::ere::Ere)>, Fault> {
    let mut out: Vec<(String, crate::ere::Ere)> = Vec::new();
    for (id, p) in command_lines(cmd_knob, true)? {
        let ere = compile_pattern(&p, cmd_knob).map_err(Fault::input)?;
        out.push((id, ere));
    }
    Ok(out)
}

// spec: canon-kit/SPEC.md §Layout and configuration — a base vocabulary followed by its consumer's
// extra, the union a reader applies because a file replaces the base whole
pub fn vocabulary(base: &str, extra: &str) -> Result<Vec<String>, String> {
    vocabulary_by(&crate::knobs::wire, base, extra)
}

pub fn vocabulary_by(read: &dyn Fn(&str) -> Result<String, String>, base: &str, extra: &str) -> Result<Vec<String>, String> {
    let mut v = walk::wire_elements(&read(base)?);
    v.extend(walk::wire_elements(&read(extra)?));
    Ok(v)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the paragraph accumulator: physical lines in,
// a logical window back out
#[derive(Default)]
pub struct Para {
    pub fnr: Vec<usize>,
    pub line: Vec<String>,
}

impl Para {
    // spec: canon-kit/SPEC.md §The shared spec adapters — both walk drivers fill this accumulator, the
    // shared prose one below and check-comment-tier's caller-owned comment walk
    pub fn reset(&mut self) {
        self.fnr.clear();
        self.line.clear();
    }
    pub fn add(&mut self, fnr: usize, text: &str) {
        self.fnr.push(fnr);
        self.line.push(text.to_string());
    }
    pub fn len(&self) -> usize {
        self.line.len()
    }
    // spec: canon-kit/SPEC.md §The shared spec adapters — `_sk_join(lo, hi)`, one-based inclusive
    pub fn join(&self, lo: usize, hi: usize) -> String {
        let mut s = String::new();
        for k in lo..=hi {
            if k > lo {
                s.push(' ');
            }
            s.push_str(&self.line[k - 1]);
        }
        s
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the manifest-prose walk driver: fence tracking,
// the blank-line paragraph reset, and the per-site exempt window (the line or the one
// above), whose marker is a kit literal and so a substring test
// spec: canon-kit/SPEC.md §The shared spec adapters — the two hooks the awk driver calls, as one sink
// rather than two callbacks: the member's finding list is the state both write, and a pair
// of closures cannot share it
pub trait ProseSink {
    fn on_line(&mut self, _file: &str, _fnr: usize, _raw: &str) {}
    fn on_pflush(&mut self, _file: &str, _para: &Para) {}
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a member's reader choices for the walk: tilde
// fences admitted, and the front-matter span kept from the sink
#[derive(Clone, Copy)]
pub struct ProseReader {
    pub tilde: bool,
    pub front_matter: bool,
}

// spec: canon-kit/SPEC.md §check-manifest-count — every marker in `exempts` opens the per-site
// window, so a member whose ban has a second sanctioned discharge names both rather than
// carrying a second walk of its own
pub fn walk_prose(
    files: &[String],
    exempts: &[&str],
    reader: ProseReader,
    sink: &mut dyn ProseSink,
) -> Result<(), String> {
    let mut walk = ProseWalk { exempts, reader, para: Para::default(), curfile: String::new() };
    for f in files {
        walk.text(f, &read_text(Path::new(f))?, sink);
    }
    sink.on_pflush(&walk.curfile, &walk.para);
    Ok(())
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the same walk over one text in hand, for a
// caller whose source is no file on disk; `name` is what the sink is told
pub fn walk_prose_text(name: &str, text: &str, exempts: &[&str], reader: ProseReader, sink: &mut dyn ProseSink) {
    let mut walk = ProseWalk { exempts, reader, para: Para::default(), curfile: String::new() };
    walk.text(name, text, sink);
    sink.on_pflush(&walk.curfile, &walk.para);
}

struct ProseWalk<'a> {
    exempts: &'a [&'a str],
    reader: ProseReader,
    para: Para,
    curfile: String,
}

impl ProseWalk<'_> {
    fn text(&mut self, name: &str, text: &str, sink: &mut dyn ProseSink) {
        let marked = |s: &str| self.exempts.iter().any(|e| s.contains(e));
        let lines: Vec<&str> = text.lines().collect();
        if lines.is_empty() {
            return;
        }
        // spec: canon-kit/SPEC.md §The shared spec adapters — the flush at a file's first line closes
        // the *previous* file's paragraph, so it still reports under that file's name
        sink.on_pflush(&self.curfile, &self.para);
        self.para.reset();
        self.curfile = name.to_string();
        // spec: canon-kit/SPEC.md §The shared spec adapters — the front-matter span never steps the
        // fence reader, read or not, since no renderer reads a fence in it
        let meta = front_matter_span(&lines);
        let body = if self.reader.front_matter { meta } else { 0 };
        let mut fence = if self.reader.tilde { Fence::with_tilde() } else { Fence::default() };
        let mut prev = "";
        for (idx, raw) in lines.iter().copied().enumerate() {
            let fnr = idx + 1;
            let before = std::mem::replace(&mut prev, raw);
            if fnr <= body {
                continue;
            }
            if (fnr > meta && fence.delimits(raw))
                || fence.is_open()
                || marked(raw)
                || marked(before)
                || is_blank(raw)
            {
                sink.on_pflush(&self.curfile, &self.para);
                self.para.reset();
                continue;
            }
            sink.on_line(&self.curfile, fnr, raw);
            self.para.add(fnr, raw);
        }
    }
}

// spec: doctrine-kit/SPEC.md §check-direction-entries — the unit: a list item opens one, its wrapped
// lines joining it, and text outside a list is one unit by the paragraph
pub fn item_units(para: &Para) -> Vec<Para> {
    let mut out: Vec<Para> = Vec::new();
    for (fnr, line) in para.fnr.iter().zip(&para.line) {
        if out.is_empty() || is_list_item(line) {
            out.push(Para::default());
        }
        if let Some(unit) = out.last_mut() {
            unit.add(*fnr, line);
        }
    }
    out
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the prose unit's line tests and the
// sentence split, one rule for §check-prose-tells and §check-prose-bounds
fn lstrip_blank(s: &str) -> &str {
    s.trim_start_matches([' ', '\t'])
}

pub fn is_table_row(s: &str) -> bool {
    lstrip_blank(s).starts_with('|')
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a list item opens a unit of its own, so a
// bullet run is never one paragraph
pub fn is_list_item(s: &str) -> bool {
    list_marker_end(s).is_some()
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the list-marker grammar: leading blanks, `-`,
// `*`, `+`, `<digits>.` or `<digits>)`, then one blank; the byte offset just past that blank
pub fn list_marker_end(s: &str) -> Option<usize> {
    let lead = s.len() - lstrip_blank(s).len();
    let t = &s.as_bytes()[lead..];
    let digits = t.iter().take_while(|c| c.is_ascii_digit()).count();
    let mark = match t.first() {
        Some(b'-' | b'*' | b'+') => 1,
        _ if digits > 0 && matches!(t.get(digits), Some(b'.' | b')')) => digits + 1,
        _ => return None,
    };
    matches!(t.get(mark), Some(b' ' | b'\t')).then_some(lead + mark + 1)
}

pub fn prose_heading_level(s: &str) -> usize {
    let t = lstrip_blank(s).as_bytes();
    let mut i = 0usize;
    while i < t.len() && t[i] == b'#' {
        i += 1;
    }
    if i == 0 || i > 6 || i >= t.len() || !(t[i] == b' ' || t[i] == b'\t') {
        return 0;
    }
    i
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the generated region's walk: a marker line, a
// begin or an end, and every line between them are the emitter's, held out of the prose
#[derive(Default)]
pub struct GenRegion {
    open: bool,
}

impl GenRegion {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn holds(&mut self, line: &str) -> bool {
        if is_gen_marker(line, ":end") {
            return std::mem::take(&mut self.open);
        }
        if is_gen_marker(line, ":begin") {
            self.open = true;
        }
        self.open
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the generated region's marker grammar.
pub fn is_gen_marker(s: &str, suffix: &str) -> bool {
    let inner = match s
        .trim()
        .strip_prefix("<!--")
        .and_then(|t| t.strip_suffix("-->"))
    {
        Some(t) => t.trim(),
        None => return false,
    };
    inner.strip_suffix(suffix).is_some_and(is_marker_name)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a marker's name: one or more non-empty
// `:`-joined segments of `[A-Za-z0-9_-]`
pub fn is_marker_name(name: &str) -> bool {
    name.split(':').all(|seg| !seg.is_empty() && seg.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'))
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a run of `.`, `!` or `?` followed by
// whitespace or the span's end closes a sentence; each span is trimmed, its terminal run left out
pub fn sentence_spans(p: &str) -> Vec<(usize, usize)> {
    let b = p.as_bytes();
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut push = |s: usize, e: usize| {
        let mut s = s;
        let mut e = e;
        while s < e && matches!(b[s], b' ' | b'\t') {
            s += 1;
        }
        while e > s && matches!(b[e - 1], b' ' | b'\t') {
            e -= 1;
        }
        if e > s {
            out.push((s, e));
        }
    };
    let mut start = 0usize;
    let mut i = 0usize;
    while i < b.len() {
        if matches!(b[i], b'.' | b'!' | b'?') {
            let mut j = i;
            while j < b.len() && matches!(b[j], b'.' | b'!' | b'?') {
                j += 1;
            }
            if j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
                push(start, i);
                start = j + 1;
                i = j + 1;
                continue;
            }
            let mut k = j;
            while k < b.len() && (b[k] == b' ' || b[k] == b'\t') {
                k += 1;
            }
            if k == b.len() {
                push(start, i);
                start = b.len();
                i = b.len();
                continue;
            }
        }
        i += 1;
    }
    push(start, b.len());
    out
}

pub fn word_count(s: &str) -> usize {
    s.split([' ', '\t']).filter(|w| !w.is_empty()).count()
}

// spec: canon-kit/SPEC.md §The shared spec adapters — an inline code span is one word, spelled as a
// byte no prose carries so neither the sentence split nor the phrase walk reads inside it
const CODE: u8 = 0x01;

pub struct Unit {
    pub fnr: usize,
    pub text: String,
    line_of: Vec<usize>,
}

impl Unit {
    pub fn line_at(&self, byte: usize) -> usize {
        self.line_of.get(byte).or(self.line_of.last()).copied().unwrap_or(self.fnr)
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the unit's lines rejoined with one space, each
// byte mapped to its physical line, and each inline code span collapsed to one word
pub fn build_unit(lines: &[(usize, String)]) -> Unit {
    let mut joined: Vec<u8> = Vec::new();
    let mut lines_of: Vec<usize> = Vec::new();
    for (k, (fnr, l)) in lines.iter().enumerate() {
        if k > 0 {
            joined.push(b' ');
            lines_of.push(*fnr);
        }
        joined.extend_from_slice(l.as_bytes());
        lines_of.extend(std::iter::repeat(*fnr).take(l.len()));
    }
    let mut out: Vec<u8> = Vec::with_capacity(joined.len());
    let mut line_of: Vec<usize> = Vec::with_capacity(joined.len());
    let mut i = 0usize;
    while i < joined.len() {
        if joined[i] == b'`' {
            if let Some(off) = joined[i + 1..].iter().position(|&c| c == b'`') {
                out.push(CODE);
                line_of.push(lines_of[i]);
                i = i + 1 + off + 1;
                continue;
            }
        }
        out.push(joined[i]);
        line_of.push(lines_of[i]);
        i += 1;
    }
    Unit {
        fnr: lines.first().map(|l| l.0).unwrap_or(1),
        text: String::from_utf8_lossy(&out).into_owned(),
        line_of,
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a link target is dropped with the rest of the
// non-prose, so a shared citation is no shared phrase; each kept byte keeps its source offset
fn drop_link_targets(s: &str) -> (String, Vec<usize>) {
    let mut out = String::with_capacity(s.len());
    let mut from: Vec<usize> = Vec::with_capacity(s.len());
    let keep = |out: &mut String, from: &mut Vec<usize>, base: usize, piece: &str| {
        out.push_str(piece);
        from.extend(base..base + piece.len());
    };
    let mut at_base = 0usize;
    let mut rest = s;
    while let Some(at) = rest.find("](") {
        keep(&mut out, &mut from, at_base, &rest[..at + 1]);
        let after = &rest[at + 2..];
        let after_base = at_base + at + 2;
        match after.find(')') {
            Some(close) => {
                rest = &after[close + 1..];
                at_base = after_base + close + 1;
            }
            None => {
                rest = after;
                at_base = after_base;
                break;
            }
        }
    }
    keep(&mut out, &mut from, at_base, rest);
    (out, from)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a token carrying a separator, or a dot between
// two alphanumerics, names a path or a file rather than a word of prose
fn path_shaped(tok: &str) -> bool {
    if tok.contains('/') || tok.contains('\\') {
        return true;
    }
    let b = tok.as_bytes();
    (1..b.len().saturating_sub(1))
        .any(|i| b[i] == b'.' && b[i - 1].is_ascii_alphanumeric() && b[i + 1].is_ascii_alphanumeric())
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the phrase stream: case folded, and code spans,
// link targets, path-shaped tokens and punctuation dropped first; each word carries its source byte
fn phrase_tokens(text: &str) -> Vec<(String, usize)> {
    let (kept, from) = drop_link_targets(text);
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let push = |s: usize, e: usize, out: &mut Vec<(String, usize)>| {
        let tok = &kept[s..e];
        if tok.as_bytes().contains(&CODE) || path_shaped(tok) {
            return;
        }
        let word: String = tok
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '\''))
            .collect();
        let word = word.trim_matches(|c| matches!(c, '-' | '_' | '\''));
        if !word.is_empty() {
            out.push((word.to_lowercase(), from[s]));
        }
    };
    for (i, c) in kept.char_indices() {
        match (c.is_whitespace(), start) {
            (true, Some(s)) => {
                push(s, i, &mut out);
                start = None;
            }
            (false, None) => start = Some(i),
            _ => {}
        }
    }
    if let Some(s) = start {
        push(s, kept.len(), &mut out);
    }
    out
}

pub fn phrase_words(text: &str) -> Vec<String> {
    phrase_tokens(text).into_iter().map(|t| t.0).collect()
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the phrase stream with each word's physical line
pub fn phrase_words_lined(u: &Unit) -> Vec<(String, usize)> {
    phrase_tokens(&u.text).into_iter().map(|(w, b)| (w, u.line_at(b))).collect()
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a comment-only line is markup, not prose
fn comment_only(s: &str) -> bool {
    let t = s.trim();
    t.starts_with("<!--") && t.ends_with("-->")
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the unit-cutting sink; `held` takes a member's
// own hold-outs before the walk
#[derive(Default)]
pub struct UnitSink {
    pub held: HashSet<usize>,
    gen: GenRegion,
    pub headings: Vec<(usize, String)>,
    pub units: Vec<Unit>,
}

impl ProseSink for UnitSink {
    // spec: canon-kit/SPEC.md §The shared spec adapters — headings, table rows, generated regions and
    // comment-only lines are held out; a heading also opens the next section
    fn on_line(&mut self, _file: &str, fnr: usize, raw: &str) {
        if self.gen.holds(raw) {
            self.held.insert(fnr);
            return;
        }
        if prose_heading_level(raw) > 0 {
            let text = raw.trim().trim_start_matches('#').trim().to_string();
            self.headings.push((fnr, text));
            self.held.insert(fnr);
            return;
        }
        if is_table_row(raw) || comment_only(raw) {
            self.held.insert(fnr);
        }
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — each list item and its continuation lines is
    // a unit of its own, and a held-out line closes the unit it interrupts
    fn on_pflush(&mut self, _file: &str, para: &Para) {
        let mut cur: Vec<(usize, String)> = Vec::new();
        for (k, line) in para.line.iter().enumerate() {
            let fnr = para.fnr[k];
            if self.held.contains(&fnr) {
                if !cur.is_empty() {
                    self.units.push(build_unit(&cur));
                    cur.clear();
                }
                continue;
            }
            if is_list_item(line) && !cur.is_empty() {
                self.units.push(build_unit(&cur));
                cur.clear();
            }
            cur.push((fnr, line.clone()));
        }
        if !cur.is_empty() {
            self.units.push(build_unit(&cur));
        }
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the fence reader: one state every fence
// toggle steps, so no two parsers disagree on where a block ends
#[derive(Clone, Copy, Default)]
pub struct Fence {
    tilde: bool,
    open: Option<(u8, usize)>,
}

impl Fence {
    pub fn with_tilde() -> Fence {
        Fence { tilde: true, open: None }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn reset(&mut self) {
        self.open = None;
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — true on a delimiter line, which the
    // call consumes: an opener while closed, a run of the opener's character at least its
    // length while open
    pub fn delimits(&mut self, line: &str) -> bool {
        match self.open {
            None => {
                self.open = fence_run(fence_text(line, self.tilde));
                self.open.is_some()
            }
            Some((c, n)) => {
                let t = lstrip_space(line.as_bytes());
                let closes = t.iter().take_while(|&&b| b == c).count() >= n;
                if closes {
                    self.open = None;
                }
                closes
            }
        }
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the front-matter span: the leading lines the block takes, both rules included; an opening `---` no later `---` or `...` closes delimits no block
pub fn front_matter_span(raw: &[&str]) -> usize {
    let opener = |l: &str| l.trim_end() == "---";
    let closer = |l: &str| matches!(l.trim_end(), "---" | "...");
    if !raw.first().is_some_and(|l| opener(l)) {
        return 0;
    }
    raw.iter().skip(1).position(|l| closer(l)).map_or(0, |close| close + 2)
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the mark a generated page's front matter carries
pub fn marked_generated(text: &str) -> bool {
    let lines = crate::fresh::file_lines(text);
    lines[..front_matter_span(&lines)].iter().any(|l| l.trim() == "generated: true")
}

fn fence_run(t: &str) -> Option<(u8, usize)> {
    let c = *t.as_bytes().first()?;
    Some((c, t.bytes().take_while(|&b| b == c).count()))
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the opener: the run and info string after
// leading blanks, or after a list-item marker and its blank
pub fn fence_opening(raw: &str) -> Option<&str> {
    let t = fence_text(raw, false);
    (!t.is_empty()).then_some(t)
}

pub fn fence_text(raw: &str, tilde: bool) -> &str {
    let runs = |s: &str| s.starts_with("```") || (tilde && s.starts_with("~~~"));
    let lead = lstrip_space(raw.as_bytes()).len();
    let t = &raw[raw.len() - lead..];
    if runs(t) {
        return t;
    }
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    let marker = match t.as_bytes().get(digits) {
        Some(b'-' | b'*' | b'+') if digits == 0 => 1,
        Some(b'.') if digits > 0 => digits + 1,
        _ => return "",
    };
    let rest = &t[marker..];
    let body = rest.trim_start_matches([' ', '\t']);
    if body.len() < rest.len() && runs(body) {
        body
    } else {
        ""
    }
}

pub fn is_blank(line: &str) -> bool {
    lstrip_space(line.as_bytes()).is_empty()
}

fn lstrip_space(b: &[u8]) -> &[u8] {
    let mut i = 0usize;
    while i < b.len() && is_space(b[i]) {
        i += 1;
    }
    &b[i..]
}

// spec: canon-kit/SPEC.md §check-manifest-count — the sole holder of the word branch, which is
// why that section states the single-token rule and cites this table for the list. Each word
// carries its own value: the tens are not consecutive, so position arithmetic would misread them
const CARDINAL_WORDS: &[(&str, u32)] = &[
    ("two", 2),
    ("three", 3),
    ("four", 4),
    ("five", 5),
    ("six", 6),
    ("seven", 7),
    ("eight", 8),
    ("nine", 9),
    ("ten", 10),
    ("eleven", 11),
    ("twelve", 12),
    ("thirteen", 13),
    ("fourteen", 14),
    ("fifteen", 15),
    ("sixteen", 16),
    ("seventeen", 17),
    ("eighteen", 18),
    ("nineteen", 19),
    ("twenty", 20),
    ("thirty", 30),
    ("forty", 40),
    ("fifty", 50),
    ("sixty", 60),
    ("seventy", 70),
    ("eighty", 80),
    ("ninety", 90),
];

// spec: canon-kit/SPEC.md §check-measured-claim — the same alternation read as a value, so
// arm C's "does this cardinal appear in the claim" and check-manifest-count's "is there a
// cardinal here" are one grammar with one spelling
pub fn cardinal_word_value(w: &str) -> Option<String> {
    CARDINAL_WORDS
        .iter()
        .find(|(c, _)| *c == w)
        .map(|(_, v)| v.to_string())
}

// spec: canon-kit/SPEC.md §check-measured-claim — the marker's opening literal, shared by the
// gate that reads it and by check-manifest-count, whose ban the marker discharges
pub const MEASURED_MARKER: &str = "<!-- measured:";

// spec: canon-kit/SPEC.md §check-measured-claim — an inline marker: the marker opener inside a
// line of prose and outside any inline code span, spanning to its `-->` (or to the end of the
// text when unclosed, which its reader refuses as unparsable), binding the sentence ending at it
pub struct InlineMarker {
    pub at: usize,
    pub end: usize,
    pub sentence: (usize, usize),
}

pub fn inline_markers(text: &str) -> Vec<InlineMarker> {
    let b = text.as_bytes();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while let Some(off) = b[i..].iter().position(|&c| c == b'`') {
        let a = i + off;
        match b[a + 1..].iter().position(|&c| c == b'`') {
            Some(o2) => {
                spans.push((a, a + 1 + o2));
                i = a + o2 + 2;
            }
            None => break,
        }
    }
    let mut out = Vec::new();
    for (at, _) in text.match_indices(MEASURED_MARKER) {
        if spans.iter().any(|(s, e)| at > *s && at < *e) {
            continue;
        }
        let from = at + MEASURED_MARKER.len();
        let end = text[from..].find("-->").map(|o| from + o + 3).unwrap_or(text.len());
        out.push(InlineMarker { at, end, sentence: bound_sentence(b, at) });
    }
    out
}

// spec: canon-kit/SPEC.md §check-measured-claim — the sentence ending at the marker: back to the
// previous `.`, `?`, `!` or `;` followed by whitespace, a terminator separated from the marker
// only by whitespace closing the bound sentence rather than opening it
fn bound_sentence(b: &[u8], at: usize) -> (usize, usize) {
    let mut e = at;
    while e > 0 && is_space(b[e - 1]) {
        e -= 1;
    }
    let mut s = 0usize;
    let mut t = e.saturating_sub(1);
    while t > 0 {
        t -= 1;
        if sentence_end(b, t) {
            s = t + 1;
            break;
        }
    }
    while s < e && is_space(b[s]) {
        s += 1;
    }
    (s, e)
}

// spec: canon-kit/SPEC.md §check-provenance-seam — a sentence ends at `.`, `?`, `!` or `;`
// followed by whitespace
pub(crate) fn sentence_end(b: &[u8], t: usize) -> bool {
    matches!(b[t], b'.' | b'?' | b'!' | b';') && b.get(t + 1).is_some_and(|&c| is_space(c))
}

// spec: canon-kit/SPEC.md §check-measured-claim — the `sentence` span: the text's first
// sentence, its leading whitespace skipped and its terminator kept
fn first_sentence_range(text: &str) -> (usize, usize) {
    let b = text.as_bytes();
    let mut s = 0usize;
    while s < b.len() && is_space(b[s]) {
        s += 1;
    }
    let e = (s..b.len()).find(|&t| sentence_end(b, t)).map_or(b.len(), |t| t + 1);
    (s, e)
}

// spec: canon-kit/SPEC.md §check-measured-claim — `CANON_KIT_MEASURED_SPAN`, the claim a
// full-line marker binds; an inline marker's span is its own sentence whatever this holds
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeasuredSpan {
    Paragraph,
    Sentence,
    Off,
}

pub fn measured_span() -> Result<MeasuredSpan, String> {
    match walk::knob_scalar("CANON_KIT_MEASURED_SPAN")?.as_str() {
        "paragraph" => Ok(MeasuredSpan::Paragraph),
        "sentence" => Ok(MeasuredSpan::Sentence),
        "off" => Ok(MeasuredSpan::Off),
        v => Err(format!("CANON_KIT_MEASURED_SPAN must be paragraph|sentence|off (got '{}')", v)),
    }
}

// spec: canon-kit/SPEC.md §check-unmarked-claim — the claim a full-line marker binds, one
// reading for both gates: its block less marker text and inline-bound sentences, narrowed to
// the first sentence at `sentence` and whole at `paragraph` and at `off`
pub struct BoundClaim {
    pub text: String,
    pub range: (usize, usize),
}

pub fn full_line_claim(block: &str, span: MeasuredSpan) -> BoundClaim {
    let inline = inline_markers(block);
    let mut cuts: Vec<(usize, usize)> = inline.iter().map(|m| (m.at, m.end)).collect();
    cuts.extend(inline.iter().map(|m| m.sentence));
    let text = text_without(block, &cuts);
    let range = match span {
        MeasuredSpan::Sentence => first_sentence_range(&text),
        MeasuredSpan::Paragraph | MeasuredSpan::Off => (0, text.len()),
    };
    BoundClaim { text, range }
}

// spec: canon-kit/SPEC.md §check-measured-claim — marker text is never part of any claim, and
// a full-line marker's claim is its paragraph less every inline-bound sentence
pub fn text_without(text: &str, cuts: &[(usize, usize)]) -> String {
    let mut keep = vec![true; text.len()];
    for (s, e) in cuts {
        for k in keep.iter_mut().take(*e.min(&text.len())).skip(*s) {
            *k = false;
        }
    }
    let b = text.as_bytes();
    let bytes: Vec<u8> = (0..b.len()).map(|k| if keep[k] { b[k] } else { b' ' }).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg_attr(test, derive(Default))]
pub struct CountGrammar {
    nouns: Vec<String>,
    wedge: usize,
    phrases: Vec<String>,
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r')
}

fn is_alnum(c: u8) -> bool {
    c.is_ascii_alphanumeric()
}

impl CountGrammar {
    pub fn resolve() -> Result<Self, String> {
        Self::resolve_by(&crate::knobs::wire)
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the collection nouns are the base followed
    // by its extra, the one place consumer vocabulary enters
    fn resolve_by(read: &dyn Fn(&str) -> Result<String, String>) -> Result<Self, String> {
        let nouns: Vec<String> = vocabulary_by(read, "CANON_KIT_COUNT_COLLECTIONS", "CANON_KIT_COUNT_COLLECTIONS_EXTRA")?
            .into_iter()
            .filter(|n| !n.is_empty())
            .map(|n| n.to_ascii_lowercase())
            .collect();
        let wedge: usize = read("CANON_KIT_COUNT_WEDGE_WORDS")?
            .parse()
            .map_err(|_| "CANON_KIT_COUNT_WEDGE_WORDS is not a number".to_string())?;
        let phrases: Vec<String> = walk::wire_elements(&read("CANON_KIT_COUNT_ALLOWED_PHRASES")?)
            .into_iter()
            .filter(|p| !p.is_empty())
            .map(|p| p.to_ascii_lowercase())
            .collect();
        Ok(CountGrammar {
            nouns,
            wedge,
            phrases,
        })
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — a partitive marker on either side of the
    // match, read across one line break: the previous line of the paragraph leads the prefix
    // the partitive test sees, and no other exemption reads it
    pub fn hit_after(&self, lead: &str, text: &str) -> Option<String> {
        // spec: canon-kit/SPEC.md §check-manifest-count — byte-wise because awk's
        // substr/tolower are; a char-wise port shifts every offset on a multi-byte glyph
        let scan = strip_inline_code(text.as_bytes());
        let low: Vec<u8> = scan.iter().map(|c| c.to_ascii_lowercase()).collect();
        let mut lead: Vec<u8> = strip_inline_code(lead.as_bytes()).iter().map(|c| c.to_ascii_lowercase()).collect();
        if !lead.is_empty() {
            lead.push(b' ');
        }
        let (ms, me) = self.first(&low, &lead, 0)?;
        Some(String::from_utf8_lossy(&scan[ms..me]).into_owned())
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the quantifier shape first, then the range
    // shape, each leftmost
    fn first(&self, lb: &[u8], lead: &[u8], from: usize) -> Option<(usize, usize)> {
        [true, false]
            .into_iter()
            .find_map(|quantifier| (from..lb.len()).find_map(|i| self.total_at(lb, lead, i, quantifier)))
    }

    fn last(&self, lb: &[u8]) -> Option<usize> {
        (0..lb.len()).rev().find(|&i| [true, false].iter().any(|&q| self.total_at(lb, &[], i, q).is_some()))
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the longest match at one start, then the
    // boundary rule, then the exemptions
    fn total_at(&self, lb: &[u8], lead: &[u8], i: usize, quantifier: bool) -> Option<(usize, usize)> {
        #[cfg(test)]
        tests::STARTS_READ.with(|n| n.set(n.get() + 1));
        let me = if quantifier { self.match_quantifier(lb, i) } else { self.match_range(lb, i) }?;
        self.accept(lb, lead, i, me, quantifier).then_some((i, me))
    }

    fn accept(&self, lb: &[u8], lead: &[u8], ms: usize, me: usize, quantifier: bool) -> bool {
        let bc = if ms > 0 { lb[ms - 1] } else { b' ' };
        let ac = if me < lb.len() { lb[me] } else { b' ' };
        if is_alnum(bc) {
            return false;
        }
        if is_alnum(ac) || ac == b'-' {
            return false;
        }
        if self.phrase_exempt(lb, ms, me) {
            return false;
        }
        if !quantifier {
            return true;
        }
        let prefix = &lb[..ms];
        let m = &lb[ms..me];
        let suffix = &lb[me..];
        if ends_with_comparator(prefix) {
            return false;
        }
        if trimmed_space_end_ends_with(prefix, b"all but") {
            return false;
        }
        if prefix_of_partitive(prefix) {
            return false;
        }
        // spec: canon-kit/SPEC.md §check-manifest-count — the lead reaches the marker only over a
        // prefix with nothing past `of the` in it, so no longer one is joined to it
        let short = prefix.iter().filter(|c| !is_space(**c)).nth("ofthe".len()).is_none();
        if short && !lead.is_empty() && prefix_of_partitive(&[lead, prefix].concat()) {
            return false;
        }
        if contains_bare_of(m) {
            return false;
        }
        if suffix_is_per(suffix) {
            return false;
        }
        true
    }

    fn phrase_exempt(&self, lb: &[u8], ms: usize, me: usize) -> bool {
        self.phrases.iter().any(|p| {
            let pb = p.as_bytes();
            (me.saturating_sub(pb.len())..=ms).any(|pp| lb[pp..].starts_with(pb))
        })
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the first start whose verdict text past the
    // seam can change: a match, the rate after it and a phrase over it end within so many blank runs
    fn unsettled(&self, lb: &[u8], seam: usize) -> usize {
        let blanks = |t: &String| t.bytes().filter(|c| is_space(*c)).count();
        let own = self.nouns.iter().chain(&self.phrases).map(blanks).max().unwrap_or(0);
        let mut runs = self.wedge.saturating_add(own + 4);
        let mut at = seam;
        while at > 0 && runs > 0 {
            while at > 0 && !is_space(lb[at - 1]) {
                at -= 1;
            }
            at = trim_space_end(&lb[..at]).len();
            runs -= 1;
        }
        at
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the quantifier shape, whose wedge groups
    // are optional, so bare adjacency is this shape's zero-wedge case
    fn match_quantifier(&self, b: &[u8], i: usize) -> Option<usize> {
        let mut best: Option<usize> = None;
        for c_end in cardinal_ends(b, i) {
            self.wedge_then_noun(b, c_end, 0, &mut best);
        }
        best
    }

    fn wedge_then_noun(&self, b: &[u8], p: usize, k: usize, best: &mut Option<usize>) {
        for s in class_ends(b, p, is_space) {
            for n in &self.nouns {
                if b[s..].starts_with(n.as_bytes()) {
                    let e = s + n.len();
                    if best.map(|x| e > x).unwrap_or(true) {
                        *best = Some(e);
                    }
                }
            }
            if k < self.wedge {
                for a in class_ends(b, s, |c| is_alnum(c) || c == b'_' || c == b'-') {
                    self.wedge_then_noun(b, a, k + 1, best);
                }
            }
        }
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the noun-then-range shape
    fn match_range(&self, b: &[u8], i: usize) -> Option<usize> {
        let mut best: Option<usize> = None;
        for n in &self.nouns {
            if !b[i..].starts_with(n.as_bytes()) {
                continue;
            }
            for s in class_ends(b, i + n.len(), is_space) {
                for d1 in class_ends(b, s, |c| c.is_ascii_digit()) {
                    if b.get(d1) != Some(&b'-') {
                        continue;
                    }
                    for d2 in class_ends(b, d1 + 1, |c| c.is_ascii_digit()) {
                        if best.map(|x| d2 > x).unwrap_or(true) {
                            best = Some(d2);
                        }
                    }
                }
            }
        }
        best
    }
}

fn class_ends(b: &[u8], i: usize, f: impl Fn(u8) -> bool) -> Vec<usize> {
    let mut n = i;
    while n < b.len() && f(b[n]) {
        n += 1;
    }
    (i + 1..=n).rev().collect()
}

fn cardinal_ends(b: &[u8], i: usize) -> Vec<usize> {
    let mut out: Vec<usize> = class_ends(b, i, |c| c.is_ascii_digit());
    for (w, _) in CARDINAL_WORDS {
        if b[i..].starts_with(w.as_bytes()) {
            out.push(i + w.len());
        }
    }
    out
}

fn trim_space_end(b: &[u8]) -> &[u8] {
    let mut e = b.len();
    while e > 0 && is_space(b[e - 1]) {
        e -= 1;
    }
    &b[..e]
}

fn trimmed_space_end_ends_with(prefix: &[u8], lit: &[u8]) -> bool {
    trim_space_end(prefix).ends_with(lit)
}

// spec: canon-kit/SPEC.md §check-manifest-count — a threshold, not a total: the comparator
// prefix the span scan exempts
fn ends_with_comparator(prefix: &[u8]) -> bool {
    let t = trim_space_end(prefix);
    const LITS: &[&str] = &[
        "≥",
        "≤",
        ">",
        "<",
        "at least",
        "at most",
        "up to",
        "more than",
        "fewer than",
    ];
    LITS.iter().any(|l| t.ends_with(l.as_bytes()))
}

// spec: canon-kit/SPEC.md §check-manifest-count — a partition, not a total. The shape's
// space run is required, so the trailing whitespace belongs to the match, not to trim.
fn prefix_of_partitive(prefix: &[u8]) -> bool {
    let mut e = prefix.len();
    let mut saw_space = false;
    while e > 0 && is_space(prefix[e - 1]) {
        e -= 1;
        saw_space = true;
    }
    if !saw_space {
        return false;
    }
    let mut head = &prefix[..e];
    if head.ends_with(b"the") {
        let h2 = &head[..head.len() - 3];
        let mut e2 = h2.len();
        let mut saw2 = false;
        while e2 > 0 && is_space(h2[e2 - 1]) {
            e2 -= 1;
            saw2 = true;
        }
        if saw2 {
            head = &h2[..e2];
        }
    }
    if !head.ends_with(b"of") {
        return false;
    }
    let before = head.len() - 2;
    before == 0 || !is_alnum(head[before - 1])
}

// spec: canon-kit/SPEC.md §check-manifest-count — a proportion, not a total
fn contains_bare_of(m: &[u8]) -> bool {
    let mut i = 0usize;
    while i + 2 <= m.len() {
        if &m[i..i + 2] == b"of" {
            let ok_before = i == 0 || is_space(m[i - 1]);
            let ok_after = i + 2 == m.len() || is_space(m[i + 2]);
            if ok_before && ok_after {
                return true;
            }
        }
        i += 1;
    }
    false
}

// spec: canon-kit/SPEC.md §check-manifest-count — a rate, not a total
fn suffix_is_per(suffix: &[u8]) -> bool {
    let mut i = 0usize;
    while i < suffix.len() && is_space(suffix[i]) {
        i += 1;
    }
    if i == 0 {
        return false;
    }
    if !suffix[i..].starts_with(b"per") {
        return false;
    }
    let after = i + 3;
    after == suffix.len() || is_space(suffix[after])
}

// spec: canon-kit/SPEC.md §The shared spec adapters — how a valve reader reads a line: a markdown
// line holds a code span out, any other file's line is read whole
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ValveText {
    Markdown,
    Whole,
}

impl ValveText {
    pub fn of(path: &str) -> ValveText {
        if path.ends_with(".md") { ValveText::Markdown } else { ValveText::Whole }
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the valve token's first occurrence the kind
// admits, and its reason trimmed, ending at an HTML comment's closer; None where no occurrence is
pub fn valve_reason<'a>(line: &'a str, token: &str, kind: ValveText) -> Option<&'a str> {
    let spans = match kind {
        ValveText::Markdown => code_spans(line.as_bytes()),
        ValveText::Whole => Vec::new(),
    };
    let (at, _) = line.match_indices(token).find(|(at, _)| !spans.iter().any(|&(s, e)| s <= *at && *at < e))?;
    let rest = &line[at + token.len()..];
    Some(rest.split("-->").next().unwrap_or(rest).trim())
}

// spec: canon-kit/SPEC.md §The shared spec adapters — a code span is a backtick run closed by the
// next run of its length; an unclosed run is literal
pub fn code_spans(b: &[u8]) -> Vec<(usize, usize)> {
    let mut open = OpenRuns::default();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for (at, n) in backtick_runs(b) {
        if let Some(opener) = open.read(n, at) {
            while spans.last().is_some_and(|&(s, _)| s > opener) {
                spans.pop();
            }
            spans.push((opener, at + n));
        }
    }
    spans
}

fn backtick_runs(b: &[u8]) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut i = 0usize;
    std::iter::from_fn(move || {
        i += b[i..].iter().position(|c| *c == b'`')?;
        let (at, n) = (i, b[i..].iter().take_while(|c| **c == b'`').count());
        i += n;
        Some((at, n))
    })
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the span rule read left to right in one pass:
// the runs still open, each with its place, no two of one length
#[derive(Default)]
struct OpenRuns(Vec<(usize, usize)>);

impl OpenRuns {
    // spec: canon-kit/SPEC.md §The shared spec adapters — a run closing an open one returns that one's
    // place, and every run opened inside the span leaves with it
    fn read(&mut self, n: usize, at: usize) -> Option<usize> {
        match self.0.iter().position(|&(len, _)| len == n) {
            Some(p) => {
                let opener = self.0[p].1;
                self.0.truncate(p);
                Some(opener)
            }
            None => {
                self.0.push((n, at));
                None
            }
        }
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — every code span blanked byte for byte, so a
// match maps back to its column, except a span lying inside one of the keep ranges
pub fn mask_code_spans(s: &str, keep: &[std::ops::Range<usize>]) -> String {
    let mut b = s.as_bytes().to_vec();
    for (start, end) in code_spans(s.as_bytes()) {
        if keep.iter().any(|r| r.start <= start && end <= r.end) {
            continue;
        }
        b[start..end].fill(b' ');
    }
    String::from_utf8_lossy(&b).into_owned()
}

// spec: canon-kit/SPEC.md §The shared spec adapters — each code span's body, its backtick run stripped
pub fn code_span_bodies(t: &str) -> Vec<&str> {
    code_spans(t.as_bytes())
        .into_iter()
        .map(|(s, e)| {
            let n = t.as_bytes()[s..e].iter().take_while(|c| **c == b'`').count();
            &t[s + n..e - n]
        })
        .collect()
}

// spec: canon-kit/SPEC.md §check-manifest-count — a cardinal in inline code is a
// meta-reference, not a restated total
pub fn strip_inline_code(b: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut at = 0usize;
    for (s, e) in code_spans(b) {
        out.extend_from_slice(&b[at..s]);
        at = e;
    }
    out.extend_from_slice(&b[at..]);
    out
}

// spec: canon-kit/SPEC.md §check-manifest-count — the first total whose
// span crosses a line boundary, reported at the span's first physical line. A same-line
// span returns nothing, because the per-line scan already owns it.
pub fn para_wrapped(g: &CountGrammar, para: &Para) -> Option<(usize, String)> {
    if para.len() < 2 {
        return None;
    }
    let mut whole = CountText::default();
    let (comp_k, hit) = para.line.iter().enumerate().find_map(|(n, line)| {
        let seam = whole.push(n + 1, line);
        let (ms, me) = g.first(&whole.low, &[], g.unsettled(&whole.low, seam))?;
        Some((n + 1, String::from_utf8_lossy(&whole.scan[ms..me]).into_owned()))
    })?;
    // spec: canon-kit/SPEC.md §check-manifest-count — a text read once answers for each later line
    // it opens at or before its last total, since an exemption reads only what stands beside a match
    let mut read = vec![(g.last(&whole.low)?, whole)];
    let mut start_k = 1usize;
    for k in 2..=comp_k {
        if !read.iter().any(|(last, t)| t.start_of(k).is_some_and(|at| at <= *last)) {
            let mut t = CountText::default();
            for n in k..=comp_k {
                t.push(n, &para.line[n - 1]);
            }
            let Some(last) = g.last(&t.low) else { break };
            read.push((last, t));
        }
        start_k = k;
    }
    if start_k == comp_k {
        return None;
    }
    Some((para.fnr[start_k - 1], hit))
}

// spec: canon-kit/SPEC.md §check-manifest-count — joined lines with their code spans taken out as
// each line arrives, and where each line opens unless a span holds its opening
#[derive(Default)]
struct CountText {
    scan: Vec<u8>,
    low: Vec<u8>,
    open: OpenRuns,
    starts: Vec<(usize, usize)>,
}

impl CountText {
    // spec: canon-kit/SPEC.md §check-manifest-count — returns the length of the text the line left
    // as it was: a run closing an earlier line's takes that line's tail out
    fn push(&mut self, k: usize, line: &str) -> usize {
        let mut seam = self.scan.len();
        if !self.starts.is_empty() {
            self.scan.push(b' ');
        }
        self.starts.push((k, self.scan.len()));
        let b = line.as_bytes();
        let mut from = 0usize;
        for (at, n) in backtick_runs(b) {
            self.scan.extend_from_slice(&b[from..at]);
            from = at + n;
            match self.open.read(n, self.scan.len()) {
                Some(opener) => {
                    self.scan.truncate(opener);
                    while self.starts.last().is_some_and(|&(_, s)| s > opener) {
                        self.starts.pop();
                    }
                    seam = seam.min(opener);
                }
                None => self.scan.extend_from_slice(&b[at..from]),
            }
        }
        self.scan.extend_from_slice(&b[from..]);
        self.low.truncate(seam);
        self.low.extend(self.scan[seam..].iter().map(|c| c.to_ascii_lowercase()));
        seam
    }

    fn start_of(&self, k: usize) -> Option<usize> {
        self.starts.binary_search_by_key(&k, |&(line, _)| line).ok().map(|i| self.starts[i].1)
    }
}

// spec: canon-kit/SPEC.md §check-unmarked-claim — the wrap-straddling boundary the count
// adapter crosses, served to a pattern matcher: one whitespace-normalized subject that still
// knows which physical line every byte came from
pub struct FlatPara {
    pub text: String,
    line_of: Vec<usize>,
}

impl FlatPara {
    pub fn line_at(&self, byte: usize) -> usize {
        self.line_of
            .get(byte)
            .or_else(|| self.line_of.last())
            .copied()
            .unwrap_or(1)
    }
}

// spec: canon-kit/SPEC.md §check-unmarked-claim — a run of whitespace, the newline at a wrap
// included, collapses to one space, and that space carries the line of the content following
// it
pub fn flatten_para(para: &Para) -> FlatPara {
    let mut text = String::new();
    let mut line_of: Vec<usize> = Vec::new();
    let mut pending = false;
    for (k, l) in para.line.iter().enumerate() {
        let fnr = para.fnr[k];
        for ch in l.chars() {
            if ch.is_whitespace() {
                pending = !text.is_empty();
                continue;
            }
            if pending {
                text.push(' ');
                line_of.push(fnr);
                pending = false;
            }
            text.push(ch);
            while line_of.len() < text.len() {
                line_of.push(fnr);
            }
        }
        pending = pending || !text.is_empty();
    }
    FlatPara { text, line_of }
}

// spec: canon-kit/SPEC.md §The amendment lifecycle — arm A's delta grammar: `### (<N>) <title>`,
// `<N>` a positive decimal integer written without a leading zero, `<title>` non-empty. A heading
// under `## What changes` that this returns `None` for is the arm-A violation.
pub fn delta_number(heading: &str) -> Option<usize> {
    let rest = heading.strip_prefix("### ")?.trim_start();
    let rest = rest.strip_prefix('(')?;
    let close = rest.find(')')?;
    let num = &rest[..close];
    if num.is_empty() || !num.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if num.len() > 1 && num.starts_with('0') {
        return None;
    }
    let n: usize = num.parse().ok()?;
    if n == 0 {
        return None;
    }
    if rest[close + 1..].trim().is_empty() {
        return None;
    }
    Some(n)
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn bounded_at(b: &[u8], at: usize, word: &[u8]) -> bool {
    if !b[at..].starts_with(word) {
        return false;
    }
    if at > 0 && is_word_byte(b[at - 1]) {
        return false;
    }
    let end = at + word.len();
    end == b.len() || !is_word_byte(b[end])
}

fn skip_sp(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    i
}

// spec: canon-kit/SPEC.md §The amendment lifecycle — a citation's integer list: the first
// integer, then any further integer reached through a comma, the word `and`, or both; a trailing
// possessive closes an integer without closing the list
fn integer_list(b: &[u8], start: usize, out: &mut Vec<(usize, usize)>) {
    let mut i = start;
    loop {
        let s = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == s {
            return;
        }
        match std::str::from_utf8(&b[s..i]).ok().and_then(|d| d.parse().ok()) {
            Some(n) => out.push((n, s)),
            None => return,
        }
        if i < b.len() && b[i] == b'\'' {
            i += 1;
            if i < b.len() && b[i] == b's' {
                i += 1;
            }
        }
        let mut j = skip_sp(b, i);
        let mut sep = false;
        if j < b.len() && b[j] == b',' {
            sep = true;
            j = skip_sp(b, j + 1);
        }
        if bounded_at(b, j, b"and") {
            sep = true;
            j = skip_sp(b, j + 3);
        }
        if !sep || j >= b.len() || !b[j].is_ascii_digit() {
            return;
        }
        i = j;
    }
}

// spec: canon-kit/SPEC.md §The amendment lifecycle — the citation grammar over one
// whitespace-normalized entry, one owner for both blocks that cite a delta
pub fn citations(text: &str) -> (Vec<(usize, usize)>, Option<usize>) {
    let lower = text.to_ascii_lowercase();
    let b = lower.as_bytes();
    let mut nums: Vec<(usize, usize)> = Vec::new();
    let mut all: Option<usize> = None;
    let mut i = 0usize;
    while i < b.len() {
        if all.is_none() && bounded_at(b, i, b"all deltas") {
            all = Some(i);
        }
        let word: &[u8] = if bounded_at(b, i, b"deltas") {
            b"deltas"
        } else if bounded_at(b, i, b"delta") {
            b"delta"
        } else {
            i += 1;
            continue;
        };
        let after = skip_sp(b, i + word.len());
        integer_list(b, after, &mut nums);
        i += word.len();
    }
    (nums, all)
}

// spec: canon-kit/SPEC.md §check-amendment-retired-spelling — a bullet's leading backticked
// token: the roster's path convention and the retired-spelling block's spelling convention are
// one extraction, so a bullet opening in anything else names nothing rather than naming prose
pub fn leading_backticked(text: &str) -> Option<String> {
    let rest = text.strip_prefix("- ")?.trim_start();
    let rest = rest.strip_prefix('`')?;
    let close = rest.find('`')?;
    if close == 0 {
        return None;
    }
    Some(rest[..close].to_string())
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the default-statement grammar's one crate-side owner,
// so both readers of a SPEC's stated default read it identically; the knob-name predicate is the
// caller's, since each gate derives its own prefix vocabulary
pub struct DefaultGrammar<'a> {
    pub is_knobname: &'a dyn Fn(&str) -> bool,
}

impl DefaultGrammar<'_> {
    // spec: canon-kit/SPEC.md §The shared spec adapters — `sk_literal_at`: a backticked non-knob string, a
    // quoted string, or a number. A backticked token that *is* a knob name is a name citation, so
    // the scan falls through to the quote and number shapes rather than stopping.
    pub fn literal_at(&self, after: &[u8]) -> String {
        if let Some((s, e)) = delimited(after, b'`', true) {
            let content = String::from_utf8_lossy(&after[s..e]).trim().to_string();
            if !(self.is_knobname)(&content) {
                return content;
            }
        }
        for q in *b"\"'" {
            if let Some((s, e)) = delimited(after, q, false) {
                if e > s {
                    return String::from_utf8_lossy(&after[s..e]).into_owned();
                }
            }
        }
        // spec: canon-kit/SPEC.md §The shared spec adapters — the number shape, last of the three
        let mut i = 0usize;
        while i < after.len() {
            if after[i].is_ascii_digit() {
                let ok_before =
                    i == 0 || !(after[i - 1].is_ascii_alphanumeric() || after[i - 1] == b'_');
                let mut j = i;
                while j < after.len() && after[j].is_ascii_digit() {
                    j += 1;
                }
                let ok_after =
                    j == after.len() || !(after[j].is_ascii_alphanumeric() || after[j] == b'_');
                if ok_before && ok_after {
                    return String::from_utf8_lossy(&after[i..j]).into_owned();
                }
                i = j;
                continue;
            }
            i += 1;
        }
        String::new()
    }

    // spec: canon-kit/SPEC.md §check-knob-citation — the byte offset of every word-bounded "default"
    // that binds a value literal lying wholly within the `span` bytes after it, so a reader can bind
    // a token to the marker it sits beside rather than to any marker on its line
    pub fn default_bound_at(&self, line: &str, span: usize) -> Vec<usize> {
        let low = line.to_ascii_lowercase();
        let low = low.as_bytes();
        let b = line.as_bytes();
        (0..low.len())
            .filter(|&i| {
                low[i..].starts_with(b"default")
                    && (i == 0 || !(low[i - 1].is_ascii_alphanumeric() || low[i - 1] == b'_'))
            })
            .filter(|&i| {
                let after = i + b"default".len();
                !self.literal_at(&b[after..std::cmp::min(after + span, b.len())]).is_empty()
            })
            .collect()
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the backticked and quoted shapes `sk_literal_at` reads,
// leftmost first
fn delimited(b: &[u8], d: u8, nonempty: bool) -> Option<(usize, usize)> {
    let open = b.iter().position(|&c| c == d)?;
    let rest = &b[open + 1..];
    let close = rest.iter().position(|&c| c == d)?;
    if nonempty && close == 0 {
        return None;
    }
    Some((open + 1, open + 1 + close))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: canon-kit/SPEC.md §The shared spec adapters — one list-marker grammar: leading blanks, a
    // tab after the marker, both ordered forms, and the offset just past the blank
    #[test]
    fn the_list_marker_grammar_reports_where_the_item_text_opens() {
        assert_eq!(list_marker_end("- a"), Some(2));
        assert_eq!(list_marker_end("  12.\tb"), Some(6));
        assert_eq!(list_marker_end("\t* c"), Some(3));
        assert_eq!(list_marker_end("1) d"), Some(3));
        assert_eq!(list_marker_end(" 7)\te"), Some(4));
        for none in ["-a", "1.a", "1)", "1)a", ")", ") f", "-", "text", ".", ""] {
            assert_eq!(list_marker_end(none), None, "{:?}", none);
            assert!(!is_list_item(none), "{:?}", none);
        }
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — every leader the reader names, with a doc
    // marker and a closer off the body and kept in the text
    #[test]
    fn a_comment_leader_is_read_in_every_form() {
        for (line, leader, text, body) in [
            ("  ## a", Leader::Hash, "# a", " a"),
            ("#!a", Leader::Hash, "!a", "!a"),
            ("\t// a", Leader::Line, " a", " a"),
            ("/// a", Leader::Line, " a", " a"),
            ("//! a", Leader::Line, "! a", " a"),
            ("///! a", Leader::Line, "! a", "! a"),
            ("/* a */ b", Leader::Open, " a */ b", " a "),
            ("/** a", Leader::Open, "* a", " a"),
            ("/*! a */", Leader::Open, "! a */", " a "),
            ("/**/", Leader::Open, "*/", ""),
            ("/***/", Leader::Open, "**/", ""),
            (" * a */", Leader::Star, " a */", " a "),
            (" */ a", Leader::Star, "/ a", ""),
            ("/* a **/ b", Leader::Open, " a **/ b", " a "),
            ("/** a ***/", Leader::Open, "* a ***/", " a "),
            ("/*! a **/", Leader::Open, "! a **/", " a "),
            (" * a **/", Leader::Star, " a **/", " a "),
            (" * a***/", Leader::Star, " a***/", " a"),
            (" **/", Leader::Star, "*/", ""),
            (" * a ** b", Leader::Star, " a ** b", " a ** b"),
        ] {
            assert_eq!(comment_leader(line), Some(CommentLine { leader, text, body }), "{:?}", line);
        }
        for none in ["", "a // b", "/ a", "-- a"] {
            assert_eq!(comment_leader(none), None, "{:?}", none);
        }
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — the masker blanks a span in place and keeps
    // one a keep range holds whole
    #[test]
    fn the_masker_keeps_only_the_spans_a_keep_range_holds() {
        let s = "`a` x `b`";
        assert_eq!(mask_code_spans(s, &[]), "    x    ");
        assert_eq!(mask_code_spans(s, std::slice::from_ref(&(6..9))), "    x `b`");
        assert_eq!(mask_code_spans(s, std::slice::from_ref(&(7..9))), "    x    ");
    }

    // spec: gate-sdk/SPEC.md §Output contract — a threshold the table validated as a decimal refuses
    // through the integer refusal's shape, naming a number
    #[test]
    fn a_threshold_that_fails_its_parse_refuses_naming_a_number() {
        assert_eq!(knob_number::<f64>("K_T", "1.5").unwrap(), 1.5);
        let f = knob_number::<f64>("K_T", "x").unwrap_err();
        assert_eq!(f.status(), 2);
        assert!(f.contains("K_T is 'x', not a number despite table validation") && !f.contains("integer"), "{}", f);
        let f = knob_int::<u64>("K_I", "1.5").unwrap_err();
        assert!(f.contains("K_I is '1.5', not an integer despite table validation"), "{}", f);
    }

    #[test]
    fn a_task_answer_is_one_line_of_the_grammar() {
        use TaskClass::{Once, Reusable};
        assert_eq!(task_answer("live once\n"), Some(Task::Live(Some(Once))));
        assert_eq!(task_answer("live reusable"), Some(Task::Live(Some(Reusable))));
        assert_eq!(task_answer("closed once\n"), Some(Task::Closed(Some(Once))));
        assert_eq!(task_answer("closed reusable\n"), Some(Task::Closed(Some(Reusable))));
        assert_eq!(task_answer("unknown\n"), Some(Task::Unknown));
        assert_eq!(task_answer("live once\r\n"), Some(Task::Live(Some(Once))));
        assert_eq!(task_answer("closed once \t\n"), Some(Task::Closed(Some(Once))));
        for bad in [
            "", "\n", "live once\n\n", "live once\nunknown\n", "live once extra\n", "unknown once\n",
            "open once\n", "LIVE once\n", "live\n",
        ] {
            assert_eq!(task_answer(bad), None, "{:?}", bad);
        }
    }

    #[test]
    fn a_code_span_is_one_word_and_its_dots_split_nothing() {
        let u = build_unit(&[(3, "Run `a. b. c` now.".to_string()), (4, "Then stop.".to_string())]);
        let spans = sentence_spans(&u.text);
        assert_eq!(spans.len(), 2);
        assert_eq!(word_count(&u.text[spans[0].0..spans[0].1]), 3);
        assert_eq!(u.line_at(spans[1].0), 4);
    }

    #[test]
    fn the_phrase_stream_drops_code_links_paths_and_punctuation() {
        let u = build_unit(&[(1, "The [rule](a/b.md#x) in `k` and SPEC.md, per canon-kit/SPEC.md — stated.".to_string())]);
        let w = phrase_words(&u.text);
        assert_eq!(w, vec!["the", "rule", "in", "and", "per", "stated"]);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — each word keeps its physical line across a
    // wrap and a dropped link target, and a target glued to its text leaves one word
    #[test]
    fn each_phrase_word_carries_its_physical_line() {
        let u = build_unit(&[
            (7, "One [two](x/y.md) `c` three".to_string()),
            (8, "[four](z)s five.".to_string()),
        ]);
        let w = phrase_words_lined(&u);
        let want: Vec<(String, usize)> = [("one", 7), ("two", 7), ("three", 7), ("fours", 8), ("five", 8)]
            .iter()
            .map(|(s, l)| (s.to_string(), *l))
            .collect();
        assert_eq!(w, want);
    }

    fn fenced(text: &str, mut fence: Fence) -> Vec<bool> {
        text.lines().map(|l| fence.delimits(l) || fence.is_open()).collect()
    }

    #[test]
    fn the_opener_follows_leading_blanks_or_a_list_item_marker_and_its_blank() {
        assert_eq!(fence_opening("  ```sh"), Some("```sh"));
        assert_eq!(fence_opening("  * ```bash x"), Some("```bash x"));
        assert_eq!(fence_opening("12.\t```sh"), Some("```sh"));
        assert_eq!(fence_opening("-```sh"), None);
        assert_eq!(fence_opening("- text ```sh"), None);
        assert_eq!(fence_opening("1```sh"), None);
        assert_eq!(fence_opening("1) ```sh"), None);
        assert_eq!(fence_opening("~~~"), None);
    }

    #[test]
    fn a_closer_is_a_run_at_least_the_openers_length_and_never_a_list_item() {
        let f = Fence::default();
        assert_eq!(fenced("- ```sh\n  a\n  ```\nb\n", f), [true, true, true, false]);
        assert_eq!(fenced("````\n```\n- ````\n`````x\nb\n", f), [true, true, true, true, false]);
        assert_eq!(fenced("```\n- ```\n```\nb\n", f), [true, true, true, false]);
    }

    #[test]
    fn the_tilde_reader_closes_a_fence_on_its_own_character_only() {
        let t = Fence::with_tilde();
        assert_eq!(fenced("~~~\n```\n~~~\nb\n", t), [true, true, true, false]);
        assert_eq!(fenced("- ~~~\n  ```\n  ~~~~\nb\n", t), [true, true, true, false]);
        assert_eq!(fenced("~~~\nb\n", Fence::default()), [false, false]);
    }

    #[test]
    fn the_front_matter_span_ends_at_its_closing_rule_and_an_unclosed_one_spans_nothing() {
        assert_eq!(front_matter_span(&["---", "title: x", "---  ", "body"]), 3);
        assert_eq!(front_matter_span(&["---", "---", "body"]), 2);
        assert_eq!(front_matter_span(&["---", "title: x", "", "body"]), 0);
        assert_eq!(front_matter_span(&["body", "---", "more", "---"]), 0);
        assert_eq!(front_matter_span(&["---"]), 0);
        assert_eq!(front_matter_span(&["---", "title: x", "...  ", "body"]), 3);
        assert_eq!(front_matter_span(&["...", "title: x", "...", "body"]), 0);
        assert_eq!(front_matter_span(&[]), 0);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — a fence line in the front-matter span hides
    // no body under either option, the span reaches the sink only when the member reads it, and a
    // tilde fence holds its body out only for a member admitting tildes
    #[test]
    fn the_front_matter_span_steps_no_fence_and_reaches_the_sink_on_its_option() {
        #[derive(Default)]
        struct Lines(Vec<usize>);
        impl ProseSink for Lines {
            fn on_line(&mut self, _file: &str, fnr: usize, _raw: &str) {
                self.0.push(fnr);
            }
        }
        let d = crate::scratch::temp(format!("checkwright-walk-reader.{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("page.md");
        std::fs::write(&f, "---\ntags:\n  - ```shown```\n---\n\nbody\n\n~~~\nshown\n~~~\n\nafter\n").unwrap();
        let files = [f.display().to_string()];
        let walk = |tilde: bool, front_matter: bool| {
            let mut sink = Lines::default();
            walk_prose(&files, &[], ProseReader { tilde, front_matter }, &mut sink).unwrap();
            sink.0
        };
        assert_eq!(walk(true, true), vec![6, 12]);
        assert_eq!(walk(true, false), vec![1, 2, 3, 4, 6, 12]);
        assert_eq!(walk(false, true), vec![6, 8, 9, 10, 12]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — the walk of one text in hand hands the sink
    // what the walk of a file holding it does, and a run of files closes each one's last paragraph
    // under its own name
    #[test]
    fn the_text_walk_is_the_file_walk() {
        #[derive(Default)]
        struct Paras(Vec<(String, Vec<usize>)>);
        impl ProseSink for Paras {
            fn on_pflush(&mut self, file: &str, para: &Para) {
                if para.len() > 0 {
                    self.0.push((file.to_string(), para.fnr.clone()));
                }
            }
        }
        let d = crate::scratch::temp(format!("checkwright-walk-text.{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let reader = ProseReader { tilde: true, front_matter: false };
        let texts = ["one\ntwo\n\n```\nshown\n```\nthree\n", "", "four\n- five\n  six\n"];
        let mut files: Vec<String> = Vec::new();
        let mut by_text = Paras::default();
        for (k, text) in texts.iter().enumerate() {
            let f = d.join(format!("{}.md", k));
            std::fs::write(&f, text).unwrap();
            files.push(f.display().to_string());
            walk_prose_text(&files[k], text, &[], reader, &mut by_text);
        }
        let mut by_file = Paras::default();
        walk_prose(&files, &[], reader, &mut by_file).unwrap();
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(by_text.0, by_file.0);
        let want = [(0, vec![1, 2]), (0, vec![7]), (2, vec![1, 2, 3])].map(|(k, l): (usize, _)| (files[k].clone(), l));
        assert_eq!(by_file.0, want);
    }

    #[test]
    fn a_list_item_opens_a_unit_and_its_wrapped_lines_join_it() {
        let mut para = Para::default();
        for (k, l) in ["lead", "wrap", "- a", "  more", "2. b"].iter().enumerate() {
            para.add(k + 1, l);
        }
        let fnrs: Vec<Vec<usize>> = item_units(&para).into_iter().map(|u| u.fnr).collect();
        assert_eq!(fnrs, [vec![1, 2], vec![3, 4], vec![5]]);
        assert!(item_units(&Para::default()).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-md-refs — the three shapes a collapsing slug got wrong: an em
    // dash between spaces, a dropped `#`, and a leading dropped `§`
    #[test]
    fn each_space_is_its_own_hyphen() {
        assert_eq!(anchor_slug("Content tiering — the star topology"), "content-tiering--the-star-topology");
        assert_eq!(anchor_slug("The # graph: manifest"), "the--graph-manifest");
        assert_eq!(anchor_slug("§ The seam"), "-the-seam");
        assert_eq!(anchor_slug("check-md-refs"), "check-md-refs");
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — the walk and every registry declaration
    // cannot disagree about the prune
    #[test]
    fn the_declared_prune_is_the_walked_prune() {
        let knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-mirror-prune.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        knobs.set("GATE_SDK_GATES_DIR", &d.display().to_string());
        knobs.remove("CANON_KIT_KNOB_FILE");
        knobs.remove("CANON_KIT_LOCAL_KNOB_FILE");
        knobs.remove("CANON_KIT_MIRROR_ROOT");
        for value in ["docs", "./site/ref/"] {
            std::fs::write(d.join("canon-config.knobs"), format!("CANON_KIT_MIRROR_ROOT = {}\n", value)).expect("write");
            crate::knobs::reset(&knobs);
            let declared: Vec<String> = CANON_SPEC_PRUNE_DECL
                .split(',')
                .flat_map(|t| crate::registry::knob_paths(t).expect("the declared prune resolves"))
                .collect();
            assert_eq!(declared, canon_spec_prune().expect("the walked prune builds"), "root {:?}", value);
        }
        knobs.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — an adopter spec under the site root is
    // pruned while the mirror is the site root, and discovered once the mirror moves beneath it
    #[test]
    fn a_site_spec_is_discovered_once_the_mirror_moves_beneath_it() {
        let knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-mirror-move.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let gates = d.join("gates");
        std::fs::create_dir_all(&gates).expect("scratch");
        std::fs::create_dir_all(d.join("docs/api")).expect("scratch");
        std::fs::write(d.join("docs/api/SPEC.md"), "# api\n").expect("write");
        knobs.set("GATE_SDK_GATES_DIR", &gates.display().to_string());
        knobs.remove("CANON_KIT_KNOB_FILE");
        knobs.remove("CANON_KIT_LOCAL_KNOB_FILE");
        knobs.remove("CANON_KIT_MIRROR_ROOT");
        let found = |value: &str| {
            std::fs::write(gates.join("canon-config.knobs"), format!("CANON_KIT_MIRROR_ROOT = {}\n", value)).expect("write");
            crate::knobs::reset(&knobs);
            let root = d.display().to_string();
            canonical_specs(&root).expect("the find runs").len()
        };
        assert_eq!(found("docs"), 0, "the mirror root prunes the adopter's own spec");
        assert_eq!(found("docs/ref"), 1, "a moved mirror leaves the adopter's spec discoverable");
        knobs.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — the actions tier adds nothing under `off`,
    // exactly `actions_files`' set under `on`, and any other value refuses
    #[test]
    fn the_actions_tier_is_the_actions_files_set_under_on_only() {
        let knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-comment-actions.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let gates = d.join("gates");
        let tree = d.join("tree");
        std::fs::create_dir_all(&gates).expect("scratch");
        std::fs::create_dir_all(tree.join(".github/workflows")).expect("scratch");
        std::fs::write(tree.join(".github/workflows/ci.yml"), "jobs:\n  j: {}\n").expect("write");
        std::fs::write(tree.join("action.yaml"), "runs:\n  using: composite\n").expect("write");
        std::fs::write(tree.join("config.yml"), "title: not actions-shaped\n").expect("write");
        std::fs::write(tree.join("a.sh"), "echo\n").expect("write");
        knobs.set("GATE_SDK_GATES_DIR", &gates.display().to_string());
        knobs.remove("CANON_KIT_KNOB_FILE");
        knobs.remove("CANON_KIT_LOCAL_KNOB_FILE");
        knobs.remove("CANON_KIT_COMMENT_SURFACE");
        let root = tree.display().to_string();
        let surface = |value: &str| {
            knobs.set("CANON_KIT_COMMENT_ACTIONS", value);
            crate::knobs::reset(&knobs);
            comment_surface(&root, true, COMMENT_SURFACE)
        };
        let mut actions: Vec<String> = crate::actions_run::actions_files(Path::new(&root))
            .expect("the walk runs")
            .files
            .into_iter()
            .map(|(f, _)| f.display().to_string())
            .collect();
        actions.sort();
        assert_eq!(actions.len(), 2, "the two actions-shaped files, and not config.yml: {:?}", actions);
        let off = surface("off").expect("off resolves");
        let on = surface("on").expect("on resolves");
        assert!(off.iter().all(|f| !actions.contains(f)), "off added an actions file: {:?}", off);
        let mut added: Vec<String> = on.iter().filter(|f| !off.contains(f)).cloned().collect();
        added.sort();
        assert_eq!(added, actions, "on added something other than the actions_files set");
        assert!(surface("yes").is_err(), "a value other than off or on resolved");
        knobs.remove("CANON_KIT_COMMENT_ACTIONS");
        knobs.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — the derived surface is the kit's own gate
    // file types and no language of the consumer's: a `.rs` source joins only through the knob
    #[test]
    fn the_derived_comment_surface_reads_no_consumer_language() {
        let knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-comment-langs.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let gates = d.join("gates");
        let tree = d.join("tree");
        std::fs::create_dir_all(&gates).expect("scratch");
        std::fs::create_dir_all(tree.join("src")).expect("scratch");
        for f in ["a.sh", "b.gate", "src/main.rs"] {
            std::fs::write(tree.join(f), "\n").expect("write");
        }
        knobs.set("GATE_SDK_GATES_DIR", &gates.display().to_string());
        knobs.remove("CANON_KIT_KNOB_FILE");
        knobs.remove("CANON_KIT_LOCAL_KNOB_FILE");
        knobs.remove("CANON_KIT_COMMENT_ACTIONS");
        knobs.remove("CANON_KIT_COMMENT_SURFACE");
        crate::knobs::reset(&knobs);
        let root = tree.display().to_string();
        let base = |f: &String| f.rsplit('/').next().unwrap_or(f).to_string();
        let derived: Vec<String> = comment_surface(&root, true, COMMENT_SURFACE).expect("derives").iter().map(base).collect();
        assert_eq!(derived, vec!["a.sh", "b.gate"], "the derived surface reached a consumer language");
        std::fs::write(
            gates.join("canon-config.knobs"),
            "CANON_KIT_COMMENT_SURFACE[] = **/*.sh\nCANON_KIT_COMMENT_SURFACE[] = **/*.gate\nCANON_KIT_COMMENT_SURFACE[] = **/*.rs\n",
        )
        .expect("write");
        crate::knobs::reset(&knobs);
        let bound: Vec<String> = comment_surface(&root, true, COMMENT_SURFACE).expect("binds").iter().map(base).collect();
        assert_eq!(bound, vec!["a.sh", "b.gate", "main.rs"], "the knob did not bring the language in");
        knobs.remove("CANON_KIT_COMMENT_SURFACE");
        knobs.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — the generated region's marker grammar
    #[test]
    fn a_marker_name_is_colon_joined_segments_alone_on_its_line() {
        for ok in ["widget-kit", "widget-kit:clause", "a_b:c-d:e1"] {
            assert!(is_gen_marker(&format!("  <!-- {ok}:begin -->  "), ":begin"), "{ok}");
            assert!(is_gen_marker(&format!("<!-- {ok}:end -->"), ":end"), "{ok}");
        }
        for bad in ["a::b", ":a", "a:", "", "widget kit", "widget-kit:a b"] {
            assert!(!is_gen_marker(&format!("<!-- {bad}:begin -->"), ":begin"), "{bad:?}");
        }
        assert!(!is_gen_marker("see <!-- widget-kit:begin --> here", ":begin"));
        assert!(!is_gen_marker("<!-- widget-kit:begin --> trailing prose", ":begin"));
        for ok in ["Widget_Kit", "a-b:C_d"] {
            assert!(is_marker_name(ok), "{ok}");
        }
        for bad in ["", "a::b", "a b", "a.b"] {
            assert!(!is_marker_name(bad), "{bad:?}");
        }
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — a region is a begin marker through the next
    // end marker, so an end marker with no region open is no part of one
    #[test]
    fn an_end_marker_is_held_only_while_a_region_is_open() {
        let mut g = GenRegion::default();
        assert!(!g.holds("<!-- widget-kit:end -->"), "an orphan end is prose");
        assert!(!g.holds("prose"));
        assert!(g.holds("<!-- widget-kit:begin -->"));
        assert!(g.holds("inside"));
        assert!(g.holds("<!-- widget-kit:end -->"));
        assert!(!g.holds("prose again"));
        assert!(!g.holds("<!-- widget-kit:end -->"), "a second end after the region closed is orphaned");
    }

    // spec: canon-kit/SPEC.md §Layout and configuration — an empty per-gate selector reads the shared
    // selection, a set one replaces it for its own caller alone, and never unions with it
    #[test]
    fn a_per_gate_selector_falls_back_to_the_shared_one_and_scopes_to_its_caller() {
        let knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-comment-selector.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let gates = d.join("gates");
        let tree = d.join("tree");
        std::fs::create_dir_all(&gates).expect("scratch");
        std::fs::create_dir_all(tree.join("src")).expect("scratch");
        for f in ["a.sh", "src/main.rs", "src/lib.py"] {
            std::fs::write(tree.join(f), "\n").expect("write");
        }
        knobs.set("GATE_SDK_GATES_DIR", &gates.display().to_string());
        for k in ["CANON_KIT_KNOB_FILE", "CANON_KIT_LOCAL_KNOB_FILE", "CANON_KIT_COMMENT_ACTIONS", COMMENT_SURFACE, TODO_TASK_SURFACE, DEPRECATION_SURFACE, SPEC_POINTER_SURFACE] {
            knobs.remove(k);
        }
        let root = tree.display().to_string();
        let base = |f: &String| f.rsplit('/').next().unwrap_or(f).to_string();
        let read = |sel: &str| -> Vec<String> {
            crate::knobs::reset(&knobs);
            comment_surface(&root, false, sel).expect("selects").iter().map(base).collect()
        };
        std::fs::write(gates.join("canon-config.knobs"), "CANON_KIT_COMMENT_SURFACE[] = **/*.rs\n").expect("write");
        assert_eq!(read(TODO_TASK_SURFACE), vec!["main.rs"], "an empty per-gate knob did not take the shared selection");
        assert_eq!(read(DEPRECATION_SURFACE), vec!["main.rs"], "an empty per-gate knob did not take the shared selection");
        assert_eq!(read(SPEC_POINTER_SURFACE), vec!["main.rs"], "an empty per-gate knob did not take the shared selection");
        std::fs::write(
            gates.join("canon-config.knobs"),
            "CANON_KIT_COMMENT_SURFACE[] = **/*.rs\nCANON_KIT_DEPRECATION_SURFACE[] = **/*.py\n",
        )
        .expect("write");
        assert_eq!(read(DEPRECATION_SURFACE), vec!["lib.py"], "a set per-gate knob unioned with the shared selection");
        assert_eq!(read(TODO_TASK_SURFACE), vec!["main.rs"], "one gate's knob reached the other gate");
        assert_eq!(read(SPEC_POINTER_SURFACE), vec!["main.rs"], "one gate's knob reached the other gate");
        assert_eq!(read(COMMENT_SURFACE), vec!["main.rs"], "a per-gate knob moved the shared caller's surface");
        std::fs::write(
            gates.join("canon-config.knobs"),
            "CANON_KIT_COMMENT_SURFACE[] = **/*.rs\nCANON_KIT_SPEC_POINTER_SURFACE[] = **/*.py\n",
        )
        .expect("write");
        assert_eq!(read(SPEC_POINTER_SURFACE), vec!["lib.py"], "a set per-gate knob unioned with the shared selection");
        assert_eq!(read(DEPRECATION_SURFACE), vec!["main.rs"], "one gate's knob reached the other gate");
        assert_eq!(read(TODO_TASK_SURFACE), vec!["main.rs"], "one gate's knob reached the other gate");
        assert_eq!(read(COMMENT_SURFACE), vec!["main.rs"], "a per-gate knob moved the shared caller's surface");
        knobs.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&d);
    }

    fn finder_sandbox(env: &crate::knobenv::KnobEnv, tag: &str, knobs: &str) -> (crate::scratch::Scratch, PathBuf) {
        let d = crate::scratch::temp(format!("checkwright-finder-{}.{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (gates, tree) = (d.join("gates"), d.join("tree"));
        std::fs::create_dir_all(&gates).expect("scratch");
        std::fs::create_dir_all(&tree).expect("scratch");
        std::fs::write(gates.join("canon-config.knobs"), knobs).expect("write");
        env.set("GATE_SDK_GATES_DIR", &gates.display().to_string());
        for k in ["CANON_KIT_KNOB_FILE", "CANON_KIT_LOCAL_KNOB_FILE", "CANON_KIT_MANIFEST_FILES", "CANON_KIT_PROSE_SURFACE_GLOBS", "CANON_KIT_SCAN_KIT_ROOTS"] {
            env.remove(k);
        }
        crate::knobs::reset(env);
        (d, tree)
    }

    fn finder_done(env: &crate::knobenv::KnobEnv, d: &Path) {
        env.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(env);
        let _ = std::fs::remove_dir_all(d);
    }

    fn git_in(tree: &Path, args: &[&str]) {
        let dir = tree.display().to_string();
        let mut all = vec!["-C", dir.as_str()];
        all.extend_from_slice(args);
        let c = crate::proc::run(&programs::GIT, &all).expect("git spawns");
        assert!(c.stdout().is_some(), "git {:?} failed: {:?}", args, c.failure_report());
    }

    fn found(tree: &Path) -> Result<Vec<String>, String> {
        let root = tree.display().to_string();
        let mut rel: Vec<String> = manifest_files(&root)?
            .iter()
            .map(|p| {
                let p = p.display().to_string();
                walk::rel_under(&root, &p).unwrap_or(&p).to_string()
            })
            .collect();
        rel.sort();
        Ok(rel)
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — git refusing a directory a `.git` entry
    // marks is no answer: the finder errs there, walks where nothing marks one, and stops its
    // ascent where git's own discovery stops
    #[test]
    fn a_repository_git_cannot_answer_for_is_refused_rather_than_walked() {
        let env = crate::knobenv::lock();
        let (d, tree) = finder_sandbox(&env, "refused", "");
        std::fs::create_dir_all(tree.join("sub")).expect("scratch");
        std::fs::write(tree.join("sub/README.md"), "# r\n").expect("write");
        let sub = tree.join("sub");
        assert_eq!(found(&sub), Ok(vec!["README.md".to_string()]), "no repository: the walk stands");
        std::fs::write(tree.join(".git"), format!("gitdir: {}\n", walk::child(&tree, "absent").display())).expect("write");
        let refused = found(&sub).expect_err("a broken repository above the scan root was walked");
        assert!(refused.contains("marks a repository"), "{}", refused);
        env.set("GIT_CEILING_DIRECTORIES", &tree.display().to_string());
        assert_eq!(found(&sub), Ok(vec!["README.md".to_string()]), "a ceiling git honours hides the mark");
        env.remove("GIT_CEILING_DIRECTORIES");
        std::fs::remove_file(tree.join(".git")).expect("unmark");
        git_in(&tree, &["init", "-q"]);
        std::fs::create_dir_all(sub.join(".git")).expect("scratch");
        std::fs::write(sub.join(".git/HEAD"), "garbage\n").expect("write");
        let skipped = found(&sub).expect_err("a nested broken repository read as the enclosing one's empty set");
        assert!(skipped.contains("marks a repository beneath it"), "{}", skipped);
        finder_done(&env, &d);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — the separator fold's witness on the host
    // where it runs: a nested tracked manifest is kept, a nested untracked one dropped
    #[test]
    fn a_nested_manifest_joins_the_set_only_when_tracked() {
        let env = crate::knobenv::lock();
        let (d, tree) = finder_sandbox(&env, "nested", "");
        for f in ["kept/README.md", "dropped/README.md"] {
            std::fs::create_dir_all(tree.join(f).parent().expect("parent")).expect("scratch");
            std::fs::write(tree.join(f), "# r\n").expect("write");
        }
        git_in(&tree, &["init", "-q"]);
        git_in(&tree, &["add", "kept/README.md"]);
        assert_eq!(found(&tree), Ok(vec!["kept/README.md".to_string()]));
        finder_done(&env, &d);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — a POSIX name holding a backslash is not
    // the tracked path it would spell once folded
    // spec: gate-sdk/SPEC.md §The crate's crosser — and a directory the walk descends whose name is
    // not UTF-8 is refused by name, never matched by its lossy decoding
    #[cfg(unix)]
    #[test]
    fn the_tracked_set_matches_the_index_byte_exact() {
        use std::os::unix::ffi::OsStrExt;
        let env = crate::knobenv::lock();
        let (d, tree) = finder_sandbox(&env, "bytes", "");
        std::fs::create_dir_all(tree.join("a")).expect("scratch");
        std::fs::write(tree.join("a/README.md"), "# r\n").expect("write");
        std::fs::write(tree.join("a\\README.md"), "# r\n").expect("write");
        git_in(&tree, &["init", "-q"]);
        git_in(&tree, &["add", "a/README.md"]);
        assert_eq!(found(&tree), Ok(vec!["a/README.md".to_string()]));
        let raw = tree.join(std::ffi::OsStr::from_bytes(b"\xff"));
        if std::fs::create_dir_all(&raw).is_ok() {
            std::fs::write(raw.join("README.md"), "# r\n").expect("write");
            std::fs::create_dir_all(tree.join("\u{FFFD}")).expect("scratch");
            std::fs::write(tree.join("\u{FFFD}/README.md"), "# r\n").expect("write");
            git_in(&tree, &["add", "."]);
            git_in(&tree, &["rm", "-q", "--cached", "a\\README.md", "\u{FFFD}/README.md"]);
            let refused = found(&tree).expect_err("a descended name that is not UTF-8 refuses");
            assert!(refused.contains("/\\xff'"), "{}", refused);
        }
        finder_done(&env, &d);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — an absolute glob's hit outside the work
    // tree is kept, no index speaking for it, while one into the tree still answers to the index
    #[test]
    fn an_absolute_manifest_outside_the_tree_is_kept() {
        let env = crate::knobenv::lock();
        let (d, tree) = finder_sandbox(&env, "absolute", "");
        let away = d.join("away");
        std::fs::create_dir_all(&away).expect("scratch");
        std::fs::write(away.join("notes.md"), "# n\n").expect("write");
        for f in ["kept.md", "dropped.md"] {
            std::fs::write(tree.join(f), "# r\n").expect("write");
        }
        git_in(&tree, &["init", "-q"]);
        git_in(&tree, &["add", "kept.md"]);
        let knobs = format!(
            "CANON_KIT_MANIFEST_FILES[] = {}/*.md\nCANON_KIT_MANIFEST_FILES[] = {}/*.md\n",
            away.display(),
            walk::abs_against(&walk::cwd().expect("cwd"), &tree.display().to_string())
        );
        std::fs::write(d.join("gates/canon-config.knobs"), knobs).expect("write");
        crate::knobs::reset(&env);
        let at = walk::normalize_abs(&away.display().to_string());
        let result = found(&tree);
        finder_done(&env, &d);
        let result = result.expect("found");
        assert_eq!(result, vec![format!("{}/notes.md", at), "kept.md".to_string()]);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — the tracked filter runs before the
    // prose-surface fold reads a candidate, so an unreadable untracked one never fails the finder
    #[cfg(unix)]
    #[test]
    fn an_untracked_prose_candidate_is_never_read() {
        let env = crate::knobenv::lock();
        let (d, tree) = finder_sandbox(&env, "unread", "CANON_KIT_PROSE_SURFACE_GLOBS[] = notes/*.md\n");
        std::fs::create_dir_all(tree.join("notes")).expect("scratch");
        std::fs::write(tree.join("notes/kept.md"), "prose\n").expect("write");
        std::fs::write(tree.join("notes/locked.md"), "prose\n").expect("write");
        git_in(&tree, &["init", "-q"]);
        git_in(&tree, &["add", "notes/kept.md"]);
        let lock = crate::exit::sealed::Locked::lock(&tree.join("notes/locked.md"), "an-untracked-prose-candidate");
        let result = found(&tree);
        drop(lock);
        assert_eq!(result, Ok(vec!["notes/kept.md".to_string()]));
        finder_done(&env, &d);
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the tens are not consecutive with the
    // teens, so this is the case position arithmetic over the word list would silently misread
    #[test]
    fn cardinal_values_follow_the_table_not_the_index() {
        assert_eq!(cardinal_word_value("two").as_deref(), Some("2"));
        assert_eq!(cardinal_word_value("twelve").as_deref(), Some("12"));
        assert_eq!(cardinal_word_value("twenty").as_deref(), Some("20"));
        assert_eq!(cardinal_word_value("thirty").as_deref(), Some("30"));
        assert_eq!(cardinal_word_value("ninety").as_deref(), Some("90"));
        assert_eq!(cardinal_word_value("one"), None);
        assert_eq!(cardinal_word_value("hundred"), None);
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — the first occurrence outside a code span
    // on markdown, any occurrence on another file's line, the reason trimmed to a comment closer
    #[test]
    fn a_valve_token_in_inline_code_is_a_mention_on_markdown_alone() {
        let md = |l| valve_reason(l, "x-exempt:", ValveText::Markdown);
        let whole = |l| valve_reason(l, "x-exempt:", ValveText::Whole);
        assert_eq!(md("Write `x-exempt: <reason>` above it."), None);
        assert_eq!(whole("Write `x-exempt: <reason>` above it."), Some("<reason>` above it."));
        assert_eq!(md("`x-exempt:` named, <!-- x-exempt: kept --> tail"), Some("kept"));
        assert_eq!(md("<!-- x-exempt: -->"), Some(""));
        assert_eq!(md("an unclosed ` x-exempt: open"), Some("open"));
        assert_eq!(md("no token here"), None);
        assert_eq!(ValveText::of("docs/a.md"), ValveText::Markdown);
        assert_eq!(ValveText::of("bin/run.sh"), ValveText::Whole);
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the base's nouns, then the extra's, folded and
    // with an empty element dropped; an empty base leaves the extra alone
    #[test]
    fn the_collection_nouns_are_the_base_followed_by_its_extra() {
        let read = |base: &'static str| {
            move |k: &str| -> Result<String, String> {
                Ok(match k {
                    "CANON_KIT_COUNT_COLLECTIONS" => base,
                    "CANON_KIT_COUNT_COLLECTIONS_EXTRA" => "Panels\t\tcontracts",
                    "CANON_KIT_COUNT_WEDGE_WORDS" => "2",
                    _ => "",
                }
                .to_string())
            }
        };
        assert_eq!(CountGrammar::resolve_by(&read("gates\tKPIs")).unwrap().nouns, ["gates", "kpis", "panels", "contracts"]);
        assert_eq!(CountGrammar::resolve_by(&read("")).unwrap().nouns, ["panels", "contracts"]);
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the partitive marker reads across one
    // line break, and only where nothing but an article stands between it and the match
    #[test]
    fn a_wrapped_partitive_exempts_and_nothing_else_reads_the_lead() {
        let g = CountGrammar { nouns: vec!["checks".into()], wedge: 2, phrases: vec![] };
        assert!(g.hit_after("", "the 96 checks counted").is_some());
        assert!(g.hit_after("appeared in 57 of", "the 96 checks counted").is_none());
        assert!(g.hit_after("appeared in 57 of", "96 checks counted").is_none());
        assert!(g.hit_after("appeared in 57 of", "and then 96 checks ran").is_some());
        assert!(g.hit_after("at least", "96 checks ran").is_some());
        assert!(g.hit_after("appeared in 57 of", "the\t 96 checks counted").is_none());
        assert!(g.hit_after("appeared in 57 of", "the of 96 checks counted").is_none());
        assert!(g.hit_after("appeared in 57 of", "the a 96 checks counted").is_some());
    }

    thread_local! {
        pub(super) static STARTS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    fn para_of(lines: &[String]) -> Para {
        let mut p = Para::default();
        for (i, l) in lines.iter().enumerate() {
            p.add(i + 1, l);
        }
        p
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the wrapped-total rule as it reads on paper:
    // every join from the first line, then every join up to the line completing the total
    fn wrapped_by_joins(g: &CountGrammar, para: &Para) -> Option<(usize, String)> {
        let n = para.len();
        let (comp, hit) = (1..=n).find_map(|k| Some((k, g.hit_after("", &para.join(1, k))?)))?;
        let start = (2..=comp).take_while(|&k| g.hit_after("", &para.join(k, comp)).is_some()).last().unwrap_or(1);
        (n > 1 && start != comp).then(|| (para.fnr[start - 1], hit))
    }

    fn spans_by_search(b: &[u8]) -> Vec<(usize, usize)> {
        let runs: Vec<(usize, usize)> = backtick_runs(b).collect();
        let (mut out, mut i) = (Vec::new(), 0usize);
        while i < runs.len() {
            match (i + 1..runs.len()).find(|&j| runs[j].1 == runs[i].1) {
                Some(j) => {
                    out.push((runs[i].0, runs[j].0 + runs[j].1));
                    i = j + 1;
                }
                None => i += 1,
            }
        }
        out
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — drawn paragraphs over every token a verdict
    // turns on, so the one-pass reading and the joins agree where the cases above do not look
    #[test]
    fn one_pass_over_a_paragraph_reads_what_every_join_of_it_reads() {
        const TOKENS: &[&str] = &[
            "six", "12", "checks", "checks", "KPIs", "rules 1-8", "rules", "1-8", "new", "fixed set", "of", "the", "at least",
            "all but", "per", "per run", "`", "`", "``", "```", "``checks`", "a`b", ",", "-", "é", "\t", "of the", "x",
            "the six fixed checks", "six checks of", "≥",
        ];
        let g = CountGrammar {
            nouns: vec!["checks".into(), "kpis".into(), "rules".into(), "fixed set".into()],
            wedge: 2,
            phrases: vec!["the six fixed checks".into(), "12 rules".into()],
        };
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut draw = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let (mut wrapped, mut clean) = (0usize, 0usize);
        for _ in 0..20_000 {
            let lines: Vec<String> = (0..1 + draw(9))
                .map(|_| (0..draw(5)).map(|_| TOKENS[draw(TOKENS.len())]).collect::<Vec<_>>().join(" "))
                .collect();
            let para = para_of(&lines);
            let joined = para.join(1, para.len());
            assert_eq!(code_spans(joined.as_bytes()), spans_by_search(joined.as_bytes()), "{:?}", joined);
            let read = para_wrapped(&g, &para);
            assert_eq!(read, wrapped_by_joins(&g, &para), "{:?}", lines);
            if read.is_some() { wrapped += 1 } else { clean += 1 }
        }
        assert!(wrapped > 1_000 && clean > 1_000, "{} wrapped, {} not", wrapped, clean);
    }

    // spec: canon-kit/SPEC.md §check-manifest-count — the work is held as starts read per byte of
    // the paragraph, so the bound holds on any host
    #[test]
    fn a_long_unbroken_list_is_read_about_once() {
        let g = CountGrammar { nouns: vec!["checks".into()], wedge: 2, phrases: vec!["six fixed checks".into()] };
        let plain: Vec<String> = (0..4_000).map(|i| format!("- item {} names `file-{}` and its owner", i, i)).collect();
        let mut spanned = plain.clone();
        for l in spanned.iter_mut().step_by(2) {
            l.push_str(" `opened");
        }
        let mut late = plain.clone();
        late.extend(["- it runs six".to_string(), "  checks here".to_string()]);
        for (lines, want) in [(plain, None), (spanned, None), (late, Some((4_001, "six   checks".to_string())))] {
            let para = para_of(&lines);
            let bytes: usize = lines.iter().map(|l| l.len() + 1).sum();
            STARTS_READ.with(|n| n.set(0));
            assert_eq!(para_wrapped(&g, &para), want);
            let read = STARTS_READ.with(|n| n.get());
            assert!(read < 8 * bytes, "{} starts read over {} bytes", read, bytes);
        }
    }

    #[test]
    fn an_inline_marker_binds_the_sentence_ending_at_it_outside_code_spans() {
        let t = "One. Two has 3 rows. <!-- measured: k=3 --> Next `<!-- measured: x=1 -->`.";
        let m = inline_markers(t);
        assert_eq!(m.len(), 1);
        assert_eq!(&t[m[0].sentence.0..m[0].sentence.1], "Two has 3 rows.");
        assert_eq!(&t[m[0].at..m[0].end], "<!-- measured: k=3 -->");
    }

    // spec: canon-kit/SPEC.md §check-knob-citation — the literal span is the caller's: a value
    // literal closing past it binds no marker
    #[test]
    fn a_default_binds_only_a_literal_closing_inside_the_span() {
        let g = DefaultGrammar { is_knobname: &|t: &str| t.starts_with("QUEUE_KIT_") };
        let line = "`QUEUE_KIT_ENTRY_CAP` defaults, as the kit table has it, to `7`.";
        assert!(g.default_bound_at(line, 24).is_empty());
        assert_eq!(g.default_bound_at(line, 40), vec![22]);
    }

    #[test]
    fn the_first_sentence_ends_at_a_terminator_followed_by_whitespace() {
        let first_sentence = |t: &'static str| {
            let (s, e) = first_sentence_range(t);
            &t[s..e]
        };
        assert_eq!(first_sentence("   One v1.2 row. Two has 3."), "One v1.2 row.");
        assert_eq!(first_sentence("No terminator"), "No terminator");
        assert_eq!(first_sentence("Ends here."), "Ends here.");
        assert_eq!(first_sentence("  "), "");
    }

    // spec: canon-kit/SPEC.md §The amendment lifecycle — the delta-heading grammar, tested where
    // it now lives rather than beside one of its two readers
    #[test]
    fn the_delta_heading_grammar_is_a_parenthesised_positive_integer_and_a_title() {
        assert_eq!(delta_number("### (1) The grammar"), Some(1));
        assert_eq!(delta_number("### (12) x"), Some(12));
        assert_eq!(delta_number("### (1) `code` title"), Some(1));
        assert_eq!(delta_number("### A1. bold-ish"), None);
        assert_eq!(delta_number("### (i) roman"), None);
        assert_eq!(delta_number("### (0) zero is not positive"), None);
        assert_eq!(delta_number("### (01) leading zero"), None);
        assert_eq!(delta_number("### (2)"), None);
        assert_eq!(delta_number("### (3) "), None);
        assert_eq!(delta_number("#### (1) wrong level"), None);
    }

    // spec: canon-kit/SPEC.md §The amendment lifecycle — the citation grammar, including the
    // plural, the comma/`and` list, the possessive and the whole-amendment literal
    #[test]
    fn a_citation_is_the_word_plus_an_integer_list() {
        let n = |s: &str| -> Vec<usize> { citations(s).0.into_iter().map(|(n, _)| n).collect() };
        assert_eq!(n("… (delta 1)."), vec![1]);
        assert_eq!(n("… (deltas 2, 3)."), vec![2, 3]);
        assert_eq!(n("… (deltas 1, 2 and 3)."), vec![1, 2, 3]);
        assert_eq!(n("… (deltas 4 and 5)."), vec![4, 5]);
        assert_eq!(n("per delta 5's table (delta 5)."), vec![5, 5]);
        assert_eq!(n("Delta 7 capitalised."), vec![7]);
        assert!(n("no delta claims this target.").is_empty());
        assert!(n("the deltas above.").is_empty());
        assert!(citations("… (all deltas).").1.is_some());
        assert!(citations("… (delta 1).").1.is_none());
    }

    // spec: canon-kit/SPEC.md §check-amendment-retired-spelling — the leading-backticked-token
    // extraction both blocks read: a path in the roster, a spelling in the retired block, and
    // nothing at all where a bullet opens in bold or in prose
    #[test]
    fn a_bullet_names_its_subject_by_its_leading_backticked_token() {
        assert_eq!(
            leading_backticked("- `canon-kit/SPEC.md` §One — prose (delta 1)."),
            Some("canon-kit/SPEC.md".to_string())
        );
        assert_eq!(
            leading_backticked("- `a-retired-slug` — retired by delta 6."),
            Some("a-retired-slug".to_string())
        );
        assert_eq!(leading_backticked("- **component/SPEC.md §One** — bold, not backticked."), None);
        assert_eq!(leading_backticked("- prose opening the bullet, then `a/path.md`."), None);
        assert_eq!(leading_backticked("- `` — an empty span names nothing."), None);
        assert_eq!(leading_backticked("not a bullet at all"), None);
    }

    struct LookupDir(crate::scratch::Scratch);

    impl LookupDir {
        fn new(case: &str) -> LookupDir {
            let d = crate::scratch::temp(format!("cw-lookup-{}-{}", std::process::id(), case));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).expect("scratch must be creatable");
            LookupDir(d)
        }
        // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a stub is written by a child
        // process, so no sibling test's fork inherits a write descriptor and meets `ETXTBSY`
        fn stub(&self, name: &str, unix: &str, windows: &str) -> String {
            let (file, text) = if cfg!(unix) {
                (name.to_string(), format!("#!/usr/bin/env bash\n{}\n", unix))
            } else {
                (format!("{}.cmd", name), format!("@echo off\r\n{}\r\n", windows))
            };
            let p = walk::child(&self.0, &file).display().to_string();
            let writer = crate::proc::run(
                &crate::programs::BASH,
                &["-c", "printf '%s' \"$1\" > \"$2\" && chmod +x \"$2\"", "stub", &text, &p],
            )
            .expect("the stub writer must spawn");
            if let Some(report) = writer.failure_report() {
                panic!("the stub writer failed for {}: {}", p, report);
            }
            p
        }
        fn resolver(&self, stub: String, secs: u64) -> TaskResolver {
            TaskResolver { source: TaskSource::Command(self.lookup(LOOKUP_CMD, LOOKUP_TIMEOUT, stub, secs)) }
        }
        fn lookup(&self, cmd: &'static str, timeout: &'static str, stub: String, secs: u64) -> TaskLookup {
            let program = programs::Program::consumer(cmd, stub.as_str());
            TaskLookup { cmd, timeout, program, argv: vec![stub, "--state".to_string()], secs, root: self.0.to_path_buf() }
        }
    }

    // spec: gate-sdk/SPEC.md §The task lookup command — the lookup spawn on each host: a batch-file
    // wrapper on Windows, whose answer ends in a carriage return, receives the slug last, unaltered
    #[test]
    fn a_lookup_answering_in_crlf_reads_live_and_receives_the_slug_last() {
        let d = LookupDir::new("crlf");
        let stub = d.stub("lookup", "printf '%s\\n' \"$@\" > args\nprintf 'live once\\r\\n'", "(echo %*)>args\r\necho live once");
        let got = d.resolver(stub, 30).resolve("some-task-7").map_err(|f| f.message);
        assert_eq!(got, Ok(Task::Live(Some(TaskClass::Once))));
        let args = std::fs::read_to_string(d.0.join("args")).expect("the stub recorded its arguments");
        assert_eq!(args.split_whitespace().collect::<Vec<_>>(), ["--state", "some-task-7"], "argv as received: {:?}", args);
    }

    // spec: gate-sdk/SPEC.md §The task lookup command — a lookup past its bound is the outlived
    // fault and is killed with its tree: a writer its child started never writes, while the same
    // writer under a bound it fits inside does
    #[test]
    fn a_lookup_past_its_bound_is_the_outlived_fault_and_its_child_dies_with_it() {
        let d = LookupDir::new("bound");
        let writer = |marker: &str| {
            let unix = format!("(sleep 2; echo late > {}) &\nwait", marker);
            let windows = format!("start \"\" /b cmd /c \"ping -n 3 127.0.0.1 >nul & echo late>{}\"\r\nping -n 4 127.0.0.1 >nul", marker);
            d.stub(&format!("{}-stub", marker), &unix, &windows)
        };
        let fits = d.resolver(writer("fits"), 60).resolve("fits-task").expect_err("a stub printing no answer resolved");
        assert!(matches!(fits.kind, crate::exit::Kind::Input), "{}", fits.message);
        assert!(d.0.join("fits").exists(), "the control writer never wrote, so the kill case proves nothing");
        let f = d.resolver(writer("killed"), 1).resolve("killed-task").expect_err("the bound did not expire");
        assert!(matches!(f.kind, crate::exit::Kind::Tool), "{}", f.message);
        assert!(f.message.contains("outlived its 1-second bound (CANON_KIT_TASK_LOOKUP_TIMEOUT)"), "{}", f.message);
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(!d.0.join("killed").exists(), "the lookup's child outlived the bound and wrote");
    }

    // spec: gate-sdk/SPEC.md §The task lookup command — a word outside the slug grammar is unknown and
    // reaches no command, and a failure names the knob its opener read
    #[test]
    fn a_word_outside_the_slug_grammar_is_never_spawned_and_a_failure_names_the_opening_knob() {
        let d = LookupDir::new("off-grammar");
        let stub = d.stub("asked", "echo asked > asked-ran", "echo asked>asked-ran");
        let lookup = d.lookup(GATE_LOOKUP_CMD, GATE_LOOKUP_TIMEOUT, stub.clone(), 30);
        for word in ["Ticket_7", "-off", "", "a b", "a&b", "a%PATH%"] {
            assert_eq!(lookup.resolve(word).map_err(|f| f.message), Ok(Task::Unknown), "{}", word);
            assert!(!unasked(word).is_empty(), "{}", word);
        }
        assert!(!d.0.join("asked-ran").exists(), "a word outside the grammar reached the command");
        assert_eq!(unasked("in-grammar-task"), "");
        let f = lookup.resolve("in-grammar-task").expect_err("a stub printing no answer resolved");
        assert!(d.0.join("asked-ran").exists(), "the stub never runs, so the unspawned words prove nothing");
        assert!(f.message.starts_with("GATE_SDK_TASK_LOOKUP_CMD: the lookup of 'in-grammar-task'"), "{}", f.message);
        assert_eq!(lookup.source(), format!("GATE_SDK_TASK_LOOKUP_CMD ({})", stub));
    }
}
