// spec: gate-sdk/SPEC.md §lib/gate.sh — the Rust counterpart of gate_find's pruned walk, over the
// one prune set both substrates read
use crate::programs;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

// spec: gate-sdk/SPEC.md §Layout and configuration — the path prune's knob, the one spelling every
// declaration naming `GATE_SDK_PRUNE_DIRS` names beside it
pub const PRUNE_PATHS_KNOB: &str = "GATE_SDK_PRUNE_PATHS";
pub const PRUNE_DIRS_KNOB: &str = "GATE_SDK_PRUNE_DIRS";
pub const PRUNE_EXTRA_DIRS_KNOB: &str = "GATE_SDK_PRUNE_EXTRA_DIRS";

// spec: gate-sdk/SPEC.md §Layout and configuration — a declaration of knob reads names the three
// prune knobs through this fragment, then its own: a fourth prune knob is one edit, here
macro_rules! prune_knobs {
    ($($own:expr),* $(,)?) => {
        &[
            $crate::walk::PRUNE_DIRS_KNOB,
            $crate::walk::PRUNE_EXTRA_DIRS_KNOB,
            $crate::walk::PRUNE_PATHS_KNOB,
            $($own,)*
        ]
    };
}
pub(crate) use prune_knobs;

// spec: gate-sdk/SPEC.md §lib/gate.sh — the prune set composed at the reader: the replacing knob's
// words, then the appending knob's, and the path knob's read from the working directory
pub fn prune_dirs() -> Result<Prune, String> {
    prune_from(knob_scalar, &cwd()?)
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the same composition over a caller's knob reader, for a walk
// reading another tree's knobs; the root is held for the path half and the vendored set alone, so a
// tree with neither leaves it unobserved
pub fn prune_from(read: impl Fn(&str) -> Result<String, String>, top: &str) -> Result<Prune, String> {
    let mut names = words_with(PRUNE_DIRS_KNOB, &read)?;
    names.extend(words_with(PRUNE_EXTRA_DIRS_KNOB, &read)?);
    let prune = Prune::rooted(top, names, &words_with(PRUNE_PATHS_KNOB, &read)?)?;
    Ok(Prune { vendored: Vendored::recorded(top), ..prune })
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — what `init` placed in the tree at `root`: each recorded path
// under a recorded kit at its row's hash, and the gate binary by its file name, at none; a lock this
// build cannot read vendors nothing. The files are hashed in one batch when a listing first asks
#[derive(Clone, Debug, Default)]
struct Vendored {
    rows: HashMap<String, Option<String>>,
    unedited: Arc<OnceLock<HashSet<String>>>,
}

impl Vendored {
    fn recorded(root: &str) -> Vendored {
        use crate::installer::lock;
        let Some(m) = lock::Manifest::read(&lock::path(Path::new(root))).filter(lock::Manifest::schema_ok) else {
            return Vendored::default();
        };
        let kits = m.field("kits");
        let placed = |(p, row): (String, String)| {
            let base = p.rsplit('/').next().unwrap_or(&p);
            if base.strip_suffix(".exe").unwrap_or(base) == crate::provenance::TOOL_NAME {
                return Some((p, None));
            }
            let kit = p.split_once('/').is_some_and(|(dir, _)| kits.split_whitespace().any(|k| k == dir));
            (kit && !row.is_empty()).then_some((p, Some(row)))
        };
        Vendored { rows: m.files().into_iter().filter_map(placed).collect(), ..Vendored::default() }
    }

    fn holds(&self, root: &str, p: &str) -> bool {
        self.rows.get(p).is_some_and(|row| row.is_none() || self.unedited.get_or_init(|| self.matching(root)).contains(p))
    }

    fn matching(&self, root: &str) -> HashSet<String> {
        let at = |p: &String| Path::new(root).join(p);
        let rows: Vec<_> = self.rows.iter().filter_map(|(p, row)| row.as_ref().map(|r| (p, r))).filter(|(p, _)| at(p).is_file()).collect();
        let files: Vec<PathBuf> = rows.iter().map(|(p, _)| at(p)).collect();
        let now = crate::installer::lock::hash_all(&files);
        rows.into_iter().zip(now).filter(|((_, row), now)| *row == now).map(|((p, _), _)| p.clone()).collect()
    }
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the crate's prune: names matched as basenames, paths
// resolved against the directory they are read from, and the vendored set, which a listing filter
// asks and a descent never does; private, so no reader takes one part alone
#[derive(Clone, Debug, Default)]
pub struct Prune {
    names: Vec<String>,
    root: String,
    paths: Vec<String>,
    vendored: Vendored,
}

impl Prune {
    // spec: gate-sdk/SPEC.md §lib/gate.sh — a name set with no path half, for a walk reading no
    // gate-sdk prune knob
    pub fn names(names: Vec<String>) -> Prune {
        Prune { names, ..Prune::default() }
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — each path value validated as the knob
    // table validates it and held resolved against `root`
    pub fn rooted(root: &str, names: Vec<String>, paths: &[String]) -> Result<Prune, String> {
        let mut held = Vec::new();
        for w in paths {
            held.push(abs_against(root, &crate::knobs::gate_sdk::prune_path(PRUNE_PATHS_KNOB, w)?));
        }
        Ok(Prune { names, root: root.to_string(), paths: held, ..Prune::default() })
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the prune for a reader matching a path the project wrote,
    // which may name a vendored file
    pub fn without_vendored(self) -> Prune {
        Prune { vendored: Vendored::default(), ..self }
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — the half the shell adapters read
    pub fn names_only(&self) -> Prune {
        Prune::names(self.names.clone())
    }

    pub fn with_names(mut self, more: &[&str]) -> Prune {
        self.names.extend(more.iter().map(|n| n.to_string()));
        self
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — an absolute directory a second walk reads
    pub fn with_dir(mut self, dir: &str) -> Prune {
        self.paths.push(dir.to_string());
        self
    }

    pub fn name(&self, n: &str) -> bool {
        self.names.iter().any(|d| d == n)
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — whether `init` placed the file `p` names from the prune's
    // root, asked alone by a gate whose globbed targets reach no listing filter
    pub fn vendored(&self, p: &str) -> bool {
        !self.vendored.rows.is_empty()
            && rel_under(&self.root, &abs_against(&self.root, p))
                .is_some_and(|r| self.vendored.holds(&self.root, r.trim_start_matches(SEPS)))
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the path parts for a path read from the prune's root
    fn path(&self, p: &str) -> bool {
        self.vendored(p)
            || (!self.paths.is_empty() && {
                let at = abs_against(&self.root, p);
                self.paths.iter().any(|d| at_or_under(d, &at))
            })
    }

    // spec: canon-kit/SPEC.md §The shared spec adapters — a path read under another scan root joins
    // that root first
    pub fn pruned_under(&self, root: &str, p: &str) -> bool {
        path_pruned_names(p, &self.names)
            || (!(self.paths.is_empty() && self.vendored.rows.is_empty())
                && self.path(&abs_against(&abs_against(&self.root, root), p)))
    }
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — a whitespace-list knob's words, split by its reader and
// expanded by nothing; a row not declared `.words()` is refused, so a list-scalar cannot go undeclared
pub fn knob_words(knob: &str) -> Result<Vec<String>, String> {
    words_with(knob, knob_scalar)
}

fn words_with(knob: &str, read: impl Fn(&str) -> Result<String, String>) -> Result<Vec<String>, String> {
    if !crate::knobs::is_words(knob) {
        return Err(format!(
            "{} is read as a word list but its row is not declared `.words()` — declare it in its kit's knob table; treating as failure (not clean)",
            knob
        ));
    }
    Ok(read(knob)?.split_whitespace().map(String::from).collect())
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — `gate_path_pruned`: the prune-dir set matched as a
// leading, `./`-led or interior path component, beside the `prune_dirs` whose value it reads; the
// path half reads `p` from the prune's root
pub fn path_pruned(p: &str, prune: &Prune) -> bool {
    path_pruned_names(p, &prune.names) || prune.path(p)
}

fn path_pruned_names(p: &str, names: &[String]) -> bool {
    names.iter().any(|d| {
        p.starts_with(&format!("{}/", d))
            || p.starts_with(&format!("./{}/", d))
            || p.contains(&format!("/{}/", d))
    })
}

// spec: gate-sdk/SPEC.md §check-tree-terms — a NUL byte is what makes a file binary, the same
// test `grep` applies before it substitutes a path-only verdict for the matching line
pub fn binary(bytes: &[u8]) -> bool {
    bytes.contains(&0)
}

// spec: gate-sdk/SPEC.md §The test-code classifier — the line test code starts at in a file: 1
// for a test path or a `.rs` file under a file-level `#![cfg(test)]`, else a `.rs` file's first
// `#[cfg(test)]` line, else none
pub fn test_code(path: &str, text: &str, globs: &[String]) -> Option<usize> {
    let (dirs, base) = path.rsplit_once('/').map_or(("", path), |(d, b)| (d, b));
    let hit = globs.iter().any(|g| match g.strip_suffix('/') {
        Some(dir) => dirs.split('/').any(|c| glob_match(dir, c)),
        None => glob_match(g, base),
    });
    if hit {
        return Some(1);
    }
    if !base.ends_with(".rs") {
        return None;
    }
    let mut head = text.lines().map(str::trim).take_while(|l| l.is_empty() || l.starts_with("//") || l.starts_with("#!["));
    if head.any(|l| l.starts_with("#![cfg(test)]")) {
        return Some(1);
    }
    text.lines().position(|l| l.trim_start().starts_with("#[cfg(test)]")).map(|i| i + 1)
}

// spec: gate-sdk/SPEC.md §The test-code classifier — a 1-based line is shipped code when it sits
// before the start line `test_code` returned, or the file holds no test code
pub fn shipped_line(test_from: Option<usize>, line: usize) -> bool {
    test_from.map_or(true, |t| line < t)
}

// spec: gate-sdk/SPEC.md §check-gate-exemption-tasks — the compiled face of the `--tree` corpus
// rule: tracked `*.sh`, minus the `*.test.sh` suffix, minus `path_pruned` above. A tree with no
// tracked set yields none, on `authoring_tree`'s own degrade; an unresolved knob still fails closed
pub fn tracked_shell_tree() -> Result<Vec<String>, String> {
    shell_outside(&prune_dirs()?)
}

fn shell_outside(prune: &Prune) -> Result<Vec<String>, String> {
    Ok(tracked_matching("*.sh")?
        .into_iter()
        .filter(|l| !l.ends_with(".test.sh") && !path_pruned(l, prune))
        .collect())
}

// spec: gate-sdk/SPEC.md §check-pipe-membership — the tracked unit-test suites: a `*.test.sh` whose
// parent directory is a kit's `gate-tests` or the resolved `GATE_SDK_TESTS_DIR`, whose path
// above it is unpruned and which is not vendored, on the same degrade, beside the files above
pub fn tracked_shell_and_suites() -> Result<(Vec<String>, Vec<String>), String> {
    let prune = prune_dirs()?;
    let tests_dir = knob_scalar("GATE_SDK_TESTS_DIR")?;
    let tests_dir = tests_dir.trim_end_matches('/');
    let tests_dir = tests_dir.strip_prefix("./").unwrap_or(tests_dir);
    let mut suites = tracked_matching("*.test.sh")?;
    suites.retain(|l| is_suite(l, &prune, tests_dir));
    Ok((shell_outside(&prune)?, suites))
}

fn is_suite(p: &str, prune: &Prune, tests_dir: &str) -> bool {
    let Some((dir, _)) = p.rsplit_once('/') else {
        return false;
    };
    let (above, name) = dir.rsplit_once('/').unwrap_or(("", dir));
    (name == "gate-tests" || dir == tests_dir) && !prune.vendored(p) && (above.is_empty() || !path_pruned(&format!("{}/", above), prune))
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — a listing git could not produce degrades to none; a name that is not UTF-8 refuses
fn tracked_matching(pathspec: &str) -> Result<Vec<String>, String> {
    match crate::listing::tracked(None, &[pathspec]) {
        Ok(names) => Ok(names),
        Err(crate::listing::Refusal::NotUtf8(e)) => Err(e),
        Err(_) => Ok(Vec::new()),
    }
}

// spec: gate-sdk/SPEC.md §port-blockers — the file's own header block, the leading run of shebang,
// comment and blank lines. It sits on this universal layer beside the corpus rule it is the other
// half of, and both readers of the disposition below are readers of it.
pub fn header_block(text: &str) -> String {
    let mut out = String::new();
    for (idx, line) in text.lines().enumerate() {
        let t = line.trim_start_matches([' ', '\t']);
        if !(t.is_empty() || t.starts_with('#') || (idx == 0 && line.starts_with("#!"))) {
            break;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

// spec: gate-sdk/SPEC.md §port-blockers — the port disposition a header block declares. There is no
// fourth member because there is no fourth disposition, and *held* is separated from *no-port*
// because a temporary hold is not a permanent one: folding them silently falsifies a subtraction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Disposition {
    Owed,
    NoPort,
    PortUntil(String),
}

// spec: gate-sdk/SPEC.md §port-blockers — the shape fault the one well-formedness rule found.
// There is no fifth member because the rule has four ways to be broken; each is read by
// §check-gate-substrate-parity's assertion G at its own run, one finding apiece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapeFault {
    DoubledCause(usize),
    EmptyCause,
    DoubledHold(usize),
    EmptySlug,
    BothFields,
}

// spec: gate-sdk/SPEC.md §port-blockers — the richer verdict the disposition triple projects from:
// the faults in the order a reader meets them, and the declaration a fault-free file made. One
// derivation with two readers, so the classifier and assertion G cannot disagree about well-formedness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape {
    pub faults: Vec<ShapeFault>,
    pub declared: Option<Disposition>,
}

impl Shape {
    // spec: gate-sdk/SPEC.md §port-blockers — every fault maps to `Owed`, which is what the reader
    // returned before the verdict was made explicit: a file that has not made a reviewable
    // declaration has not made one, and so is indistinguishable here from one that made none.
    pub fn project(&self) -> Disposition {
        self.declared.clone().unwrap_or(Disposition::Owed)
    }
}

// spec: gate-sdk/SPEC.md §port-blockers — one well-formedness rule rather than three: an empty
// cause, a missing slug, a doubled field and a file carrying **both** are each a fault, because a
// file that has not made a reviewable declaration has not made one.
// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — its argument is a text and not a corpus,
// so the declaration half hands it a whole file and the tree half a `header_block`
pub fn shape(text: &str) -> Shape {
    let no_port = header_field(text, "no-port:");
    let port_until = header_field(text, "port-until:");
    let mut faults: Vec<ShapeFault> = Vec::new();
    if no_port.len() > 1 {
        faults.push(ShapeFault::DoubledCause(no_port.len()));
    } else if no_port.len() == 1 && no_port[0].chars().all(char::is_whitespace) {
        faults.push(ShapeFault::EmptyCause);
    }
    let mut slug = String::new();
    if port_until.len() > 1 {
        faults.push(ShapeFault::DoubledHold(port_until.len()));
    } else if port_until.len() == 1 {
        let t = port_until[0].trim_start_matches([' ', '\t']).as_bytes();
        let mut n = 0usize;
        while n < t.len() && (t[n].is_ascii_lowercase() || t[n].is_ascii_digit() || t[n] == b'-') {
            n += 1;
        }
        if n == 0 {
            faults.push(ShapeFault::EmptySlug);
        } else {
            slug = String::from_utf8_lossy(&t[..n]).into_owned();
        }
    }
    if !no_port.is_empty() && !port_until.is_empty() {
        faults.push(ShapeFault::BothFields);
    }
    let declared = if !faults.is_empty() {
        None
    } else if no_port.len() == 1 {
        Some(Disposition::NoPort)
    } else if port_until.len() == 1 {
        Some(Disposition::PortUntil(slug))
    } else {
        None
    };
    Shape { faults, declared }
}

// spec: gate-sdk/SPEC.md §port-blockers — the three-valued disposition, now a projection of the
// verdict above rather than a second computation of it
pub fn disposition(header: &str) -> Disposition {
    shape(header).project()
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — a header field opens the line: '#' in column
// one, optional blanks, the field name. An indented '#' is a comment inside a block rather than a
// header field, which is what keeps a nested declaration out of the read.
fn header_field<'a>(header: &'a str, name: &str) -> Vec<&'a str> {
    header
        .lines()
        .filter_map(|l| l.strip_prefix('#'))
        .filter_map(|r| r.trim_start_matches([' ', '\t']).strip_prefix(name))
        .collect()
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the read of one indexed knob's elements; an empty value is
// a resolved-empty set
pub fn knob_array(knob: &str) -> Result<Vec<String>, String> {
    Ok(wire_elements(&knob_wire(knob)?))
}

pub fn wire_elements(raw: &str) -> Vec<String> {
    if raw.is_empty() {
        return Vec::new();
    }
    raw.split('\t').map(String::from).collect()
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the read of a *keyed* knob, the map counterpart of
// knob_array: each pair splits on its first `=`, and pairs arrive sorted by key
pub fn knob_map(knob: &str) -> Result<Vec<(String, String)>, String> {
    let raw = knob_wire(knob)?;
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for el in raw.split('\t') {
        match el.split_once('=') {
            Some((k, v)) => out.push((k.to_string(), v.to_string())),
            None => {
                return Err(format!(
                    "{} carries the element '{}', which has no '=' — a keyed knob's element \
                     is <key>=<value>, so it could not be read as a map",
                    knob, el
                ))
            }
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The knob file — the read of a knob *family*: its kit's members, keyed by
// the suffix the prefix leaves
pub fn knob_prefix(prefix: &str) -> Result<Vec<(String, String)>, String> {
    Ok(crate::knobs::family(prefix)?
        .into_iter()
        .filter_map(|(n, v)| n.strip_prefix(prefix).map(|s| (s.to_string(), v)))
        .collect())
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — a prefix is a *resolution set, never a roster*: this
// answers "what is <name>'s value", and the caller's roster comes from its own roster knob. A
// reader enumerating `knob_prefix` instead would publish `EVIDENCE_KIT_RUN_ID` as a suite.
pub fn knob_in_family(family: &[(String, String)], name: &str) -> Option<String> {
    family
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.clone())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the gate-sdk root locator: the environment,
// else the conventional vendoring place relative to the working directory
pub const SDK_ROOT_DEFAULT: &str = "gate-sdk";

pub fn sdk_root() -> String {
    anchored(
        &std::env::var("GATE_SDK_ROOT")
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| SDK_ROOT_DEFAULT.to_string()),
    )
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the project designation's three set sources, in
// precedence order after the token
pub const PROJECT_FLAG: &str = "--project";
pub const PROJECT_VAR: &str = "GATE_SDK_PROJECT";
pub const PROJECT_MARKER: &str = "gate-project";

static PROJECT_TOKEN: std::sync::RwLock<Option<(String, ProjectSource)>> = std::sync::RwLock::new(None);

// spec: gate-sdk/SPEC.md §The harness-integration arm — the `--project` operand, held for the process
// by the arm that parses it, so a member's worker threads read the same root
pub fn set_project_token(dir: Option<&str>) {
    hold(dir.map(|d| (d.to_string(), ProjectSource::Token)));
}

fn hold(root: Option<(String, ProjectSource)>) {
    *PROJECT_TOKEN.write().unwrap_or_else(|e| e.into_inner()) = root;
}

// spec: guard-kit/SPEC.md §Layout and configuration — the harness's project held as the root for this
// process, or the one its own marker names; a token or a knob that designates a root already stands
pub fn hold_harness_project(project: &str) -> Result<(), String> {
    let set = PROJECT_TOKEN.read().unwrap_or_else(|e| e.into_inner()).is_some();
    if set || std::env::var(PROJECT_VAR).is_ok_and(|v| !v.is_empty()) {
        return Ok(());
    }
    hold(Some(match marker_in(project)? {
        Some((value, path)) => (value, ProjectSource::Marker(path)),
        None => (project.to_string(), ProjectSource::Harness),
    }));
    Ok(())
}

// spec: gate-sdk/SPEC.md §install-hooks — one argument in either spelling the parser below takes
pub fn is_project_flag(arg: &str) -> bool {
    arg.strip_prefix(PROJECT_FLAG).is_some_and(|r| r.is_empty() || r.starts_with('='))
}

// spec: gate-sdk/SPEC.md §install-hooks — the one parser of the `--project` pair, in either spelling,
// `--project <dir>` or `--project=<dir>`, taken out wherever it stands. A missing or empty operand
// and a second pair refuse with one wording each; the caller prints it on its own channel and exit.
pub fn take_project_pair(args: &[String]) -> Result<(Option<String>, Vec<String>), String> {
    let (mut dir, mut rest, mut i) = (None, Vec::new(), 0);
    while i < args.len() {
        let a = args[i].as_str();
        let operand = if a == PROJECT_FLAG {
            i += 1;
            args.get(i).filter(|n| !n.starts_with('-')).cloned()
        } else if let Some(v) = a.strip_prefix(PROJECT_FLAG).and_then(|r| r.strip_prefix('=')) {
            Some(v.to_string())
        } else {
            rest.push(args[i].clone());
            i += 1;
            continue;
        };
        let Some(v) = operand.filter(|v| !v.is_empty()) else {
            return Err(format!("{} names no directory — pass the project's absolute directory", PROJECT_FLAG));
        };
        if dir.replace(v).is_some() {
            return Err(format!("{} is given twice", PROJECT_FLAG));
        }
        i += 1;
    }
    Ok((dir, rest))
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProjectSource {
    Token,
    Env,
    Marker(String),
    Harness,
}

impl ProjectSource {
    pub fn named(&self) -> String {
        match self {
            ProjectSource::Token => PROJECT_FLAG.to_string(),
            ProjectSource::Env => PROJECT_VAR.to_string(),
            ProjectSource::Marker(path) => format!("the marker {}", path),
            ProjectSource::Harness => crate::hook::binding::PROJECT_DIR_VAR.to_string(),
        }
    }
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the configuration root and the source that set
// it, `None` where nothing designates one and the root stays the working directory's toplevel
pub fn designation() -> Result<Option<(String, ProjectSource)>, String> {
    if crate::hook::tree_free() {
        return Ok(None);
    }
    let token = PROJECT_TOKEN.read().unwrap_or_else(|e| e.into_inner()).clone();
    let env = std::env::var(PROJECT_VAR).ok().filter(|v| !v.is_empty());
    let marker = match (&token, &env) {
        (None, None) => cwd().ok().map(|here| marker_held(&here)).transpose()?.flatten(),
        _ => None,
    };
    designated(token, env, marker)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the precedence and the refusal, over sources
// already read
pub fn designated(
    token: Option<(String, ProjectSource)>,
    env: Option<String>,
    marker: Option<(String, String)>,
) -> Result<Option<(String, ProjectSource)>, String> {
    let (raw, source) = match (token, env, marker) {
        (Some(held), _, _) => held,
        (None, Some(e), _) => (e, ProjectSource::Env),
        (None, None, Some((value, path))) => (value, ProjectSource::Marker(path)),
        (None, None, None) => return Ok(None),
    };
    if !host_absolute(&raw) || !Path::new(&raw).is_dir() {
        return Err(format!(
            "{} names '{}', which is not an absolute path to an existing directory, so no configuration root resolves — the project designation names a directory (gate-sdk/SPEC.md §Layout and configuration)\n  help: name the project's directory absolute, or remove the designation",
            source.named(),
            raw
        ));
    }
    Ok(Some((normalize_abs(&raw), source)))
}

type MarkerRead = Result<Option<(String, String)>, String>;

// spec: gate-sdk/SPEC.md §Layout and configuration — the marker is read once per process for each
// working directory, since every knob read consults the root
fn marker_held(here: &str) -> MarkerRead {
    static HELD: std::sync::Mutex<Vec<(String, MarkerRead)>> = std::sync::Mutex::new(Vec::new());
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, r)) = held.iter().find(|(h, _)| h == here) {
        return r.clone();
    }
    let r = marker_in(here);
    held.push((here.to_string(), r.clone()));
    r
}

// spec: gate-sdk/SPEC.md §install-hooks — the marker in the common git directory of the repository
// holding `dir`: its one line and the file's path, none outside a repository or where it is absent
pub fn marker_in(dir: &str) -> MarkerRead {
    let Some(path) = marker_path(dir) else { return Ok(None) };
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("cannot read the marker {}: {}", path, e)),
    };
    let value = text.lines().next().unwrap_or("").trim_end_matches('\r').to_string();
    Ok(Some((value, path)))
}

// spec: gate-sdk/SPEC.md §install-hooks — where the marker lives for the repository holding `dir`
pub fn marker_path(dir: &str) -> Option<String> {
    let (_, common, _) = git_dirs(dir, false)?;
    Some(child(Path::new(&common), PROJECT_MARKER).display().to_string())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the designated configuration root, `None`
// where nothing designates one
pub fn config_root() -> Result<Option<String>, String> {
    Ok(designation()?.map(|(root, _)| root))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a relative layout value under a designation
// answers against the configuration root; an unresolvable designation is the dispatcher's refusal
pub fn anchored(value: &str) -> String {
    match config_root() {
        Ok(Some(root)) if !value.is_empty() && path_root(value).is_none() => abs_against(&root, value),
        _ => value.to_string(),
    }
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the fold: a path in the form `git ls-files`
// names it, its empty, `.` and `..` segments folded, an absolute path under the subject toplevel (as
// spelled, else resolved through its links) reduced to its tail, any other path as spelled
pub fn toplevel_relative(path: &str) -> String {
    if !host_absolute(path) {
        return folded_tail(path).unwrap_or_else(|| path.strip_prefix("./").unwrap_or(path).to_string());
    }
    let Ok(Some(top)) = toplevel_opt() else { return path.to_string() };
    let resolved = canonicalize(path);
    let tail = [Some(path), Some(lexical_on("", path, cfg!(windows)).as_str()), resolved.as_deref()]
        .into_iter()
        .flatten()
        .find_map(|p| rel_under(&top, p).and_then(folded_tail));
    tail.unwrap_or_else(|| path.to_string())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a relative path's empty, `.` and `..` segments
// folded, its trailing separator kept, or `None` for one that climbs out
fn folded_tail(path: &str) -> Option<String> {
    let seps = host_seps(cfg!(windows));
    let mut parts: Vec<&str> = Vec::new();
    if fold_up(&mut parts, 0, path, seps) > 0 {
        return None;
    }
    if parts.is_empty() {
        return Some(path.strip_prefix("./").unwrap_or(path).to_string());
    }
    Some(format!("{}{}", parts.join("/"), if path.ends_with(seps) { "/" } else { "" }))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a value a root-anchored row made absolute,
// folded onto the subject tree; a relative value is kept byte for byte
pub fn folded(value: &str) -> String {
    if host_absolute(value) {
        toplevel_relative(value)
    } else {
        value.to_string()
    }
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — one kit root as its override spelled it, or absolute where
// the derivation produced it; the three spellings below are all computed from this one list
enum Root {
    Given(String),
    Derived(String),
}

fn roots() -> Result<(String, Vec<Root>), String> {
    roots_from(&sdk_root(), &knob_scalar("GATE_SDK_KIT_DIRS")?)
}

fn roots_from(sdk_root: &str, kit_dirs: &str) -> Result<(String, Vec<Root>), String> {
    roots_at(cwd()?, sdk_root, kit_dirs)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — an override entry that is not a directory,
// as the line naming the knob, the entry and both remedies
fn gone_root(here: &str, dirs: &[String]) -> Option<String> {
    let gone = dirs.iter().find(|d| !Path::new(&abs_against(here, d.trim_end_matches('/'))).is_dir())?;
    Some(format!(
        "GATE_SDK_KIT_DIRS names {}, which is not a directory: restore the kit there, or drop {} from GATE_SDK_KIT_DIRS",
        gone, gone
    ))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the override's refusal read on its own, for the
// dispatcher to raise at exit 2 before a rule reaches the roots through a helper whose error is
// typed as a read failure
pub fn declared_root_gone() -> Option<String> {
    let dirs: Vec<String> = knob_scalar("GATE_SDK_KIT_DIRS").ok()?.split_whitespace().map(String::from).collect();
    gone_root(&cwd().ok()?, &dirs)
}

fn roots_at(here: String, sdk_root: &str, kit_dirs: &str) -> Result<(String, Vec<Root>), String> {
    let sdk = abs_against(&here, sdk_root.trim_end_matches('/'));
    let dirs: Vec<String> = kit_dirs.split_whitespace().map(String::from).collect();
    if !dirs.is_empty() {
        if let Some(refusal) = gone_root(&here, &dirs) {
            return Err(refusal);
        }
        return Ok((here, dirs.into_iter().map(Root::Given).collect()));
    }
    let mut out = vec![Root::Derived(sdk.clone())];
    if let Some((parent, _)) = sdk.rsplit_once('/') {
        let parent = if parent.is_empty() { "/" } else { parent };
        for (name, _) in list_dir(Path::new(parent))? {
            let kit = child(Path::new(parent), &name).display().to_string();
            if name.starts_with('.') || kit == sdk || !Path::new(&kit).is_dir() {
                continue;
            }
            if Path::new(&kit).join("checks").is_dir() || Path::new(&kit).join("smoke").is_dir() {
                out.push(Root::Derived(kit));
            }
        }
    }
    Ok((here, out))
}

// spec: gate-sdk/SPEC.md §The path-dialect contract — a lexical relative path between two
// absolute paths in one dialect; a differing root answers the target unchanged
pub fn relative_to(base: &str, target: &str) -> String {
    let (b, t) = (normalize_abs(base), normalize_abs(target));
    if path_root(&b) != path_root(&t) {
        return t;
    }
    let bs: Vec<&str> = b.split('/').filter(|c| !c.is_empty()).collect();
    let ts: Vec<&str> = t.split('/').filter(|c| !c.is_empty()).collect();
    let common = bs.iter().zip(&ts).take_while(|(x, y)| x == y).count();
    let mut parts: Vec<&str> = vec![".."; bs.len() - common];
    parts.extend(&ts[common..]);
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — a root spelled against an anchor: the remainder where the
// root lies under it, a relative path where it is elsewhere, and an override's relative entry as given
fn spelled(anchor: &str, root: &Root) -> String {
    match root {
        Root::Given(r) if path_root(r).is_none() => r.clone(),
        Root::Given(r) | Root::Derived(r) => {
            let r = normalize_abs(r);
            match r.strip_prefix(&format!("{}/", anchor.trim_end_matches('/'))) {
                Some(rest) => rest.to_string(),
                None => relative_to(anchor, &r),
            }
        }
    }
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the kit roots spelled relative to the working
// directory, the spelling a root takes when it is joined onto a path that is opened, statted,
// walked or handed to git as a pathspec, and the spelling `--emit kit-roots` prints
pub fn kit_roots() -> Result<Vec<String>, String> {
    kit_roots_at(&cwd()?)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the same spelling against a named anchor, the
// form a reader asking about a tree it has not entered takes. Pass an absolute anchor: a rootless
// one is normalized, never resolved against the working directory, so `.` reads as `/`.
pub fn kit_roots_at(anchor: &str) -> Result<Vec<String>, String> {
    let (here, roots) = roots_at(normalize_abs(anchor), &sdk_root(), &knob_scalar("GATE_SDK_KIT_DIRS")?)?;
    Ok(roots.iter().map(|r| spelled(&here, r)).collect())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the same roots relative to the gate-sdk root's
// parent, the spelling a root takes when it is matched against text naming kits from their common
// parent, computed beside the absolute spelling so the two stay index-aligned
pub fn kit_roots_rel() -> Result<Vec<String>, String> {
    kit_roots_rel_from(&sdk_root(), &knob_scalar("GATE_SDK_KIT_DIRS")?)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the roots a git pathspec against `anchor` can
// name at all: spelled by `kit_roots_at` (an absolute anchor) and narrowed to those under it, since
// a root elsewhere is no path in that repository: passing it is exit 128, not an empty match
pub fn kit_roots_under(anchor: &str) -> Result<Vec<String>, String> {
    Ok(kit_roots_at(anchor)?
        .into_iter()
        .filter(|r| !r.is_empty() && !r.starts_with("../") && r != ".." && path_root(r).is_none())
        .collect())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the working-directory spelling over a locator
// and an override its caller already resolved: the twin of `kit_roots_rel_from` for a resolver
// whose roots are joined onto paths rather than matched against kit-parent text
pub fn kit_roots_from(sdk_root: &str, kit_dirs: &str) -> Result<Vec<String>, String> {
    let (here, roots) = roots_from(sdk_root, kit_dirs)?;
    Ok(roots.iter().map(|r| spelled(&here, r)).collect())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the same derivation over a locator and an
// override its caller already resolved, the form a derived knob default reads through its resolver
pub fn kit_roots_rel_from(sdk_root: &str, kit_dirs: &str) -> Result<Vec<String>, String> {
    let (here, roots) = roots_from(sdk_root, kit_dirs)?;
    let sdk = abs_against(&here, sdk_root.trim_end_matches('/'));
    let anchor = match sdk.rsplit_once('/') {
        Some(("", _)) | None => "/".to_string(),
        Some((p, _)) => p.to_string(),
    };
    Ok(roots.iter().map(|r| spelled(&anchor, r)).collect())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a locator's root spelled relative to the working
// directory where it lies under it, the spelling a derived command a reader prints takes
pub fn spelled_here(root: &str) -> Result<String, String> {
    let here = cwd()?;
    Ok(spelled(&here, &Root::Derived(abs_against(&here, root.trim_end_matches('/')))))
}

// spec: gate-sdk/SPEC.md §The non-gate arm — `--emit kit-roots`: one root per line, relative to the
// working directory, for the shell callers that still need the set
pub fn emit_kit_roots(_args: &[String]) -> Result<String, crate::exit::Fault> {
    Ok(kit_roots().map_err(crate::exit::Fault::refused)?.into_iter().map(|r| format!("{}\n", r)).collect())
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the read of one scalar knob
pub fn knob_scalar(knob: &str) -> Result<String, String> {
    knob_wire(knob)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the read of one knob as spelled, before its
// row's anchor, in the wire serialization
pub fn knob_spelled(knob: &str) -> Result<String, String> {
    crate::knobs::wire_spelled(knob)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the read of one path knob folded onto the
// subject tree, for a reader that matches it against repo-relative paths or names it to git
pub fn knob_folded(knob: &str) -> Result<String, String> {
    knob_scalar(knob).map(|v| folded(&v))
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the read of one scalar knob, its fault a refusal: the form
// every gate or arm reading a knob it cannot run without returns
pub fn knob_refused(knob: &str) -> Result<String, crate::exit::Fault> {
    knob_scalar(knob).map_err(crate::exit::Fault::refused)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a seconds knob a spawn is bounded by: a
// positive integer, the refusal naming the knob
pub fn knob_secs(knob: &str) -> Result<u64, crate::exit::Fault> {
    crate::knobs::gate_sdk::positive_of::<u64>(&knob_refused(knob)?)
        .ok_or_else(|| crate::exit::Fault::refused(format!("{} is not a positive integer", knob)))
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — every reader above resolves through `knobs::wire`
fn knob_wire(knob: &str) -> Result<String, String> {
    crate::knobs::wire(knob)
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the kit roots absolutized against the working directory
pub fn kit_roots_abs() -> Result<Vec<String>, String> {
    let (here, roots) = roots()?;
    Ok(absolutized(&here, &roots))
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the same roots a battery run from `anchor` derives, for a
// reader asking about a tree it has not entered
pub fn kit_roots_abs_at(anchor: &str, gates_dir: &str) -> Result<Vec<String>, String> {
    let kit_dirs = crate::knobs::wire_in(Path::new(anchor), gates_dir, "GATE_SDK_KIT_DIRS")?;
    let (here, roots) = roots_at(normalize_abs(anchor), &sdk_root(), &kit_dirs)?;
    Ok(absolutized(&here, &roots))
}

fn absolutized(here: &str, roots: &[Root]) -> Vec<String> {
    roots
        .iter()
        .map(|r| match r {
            Root::Given(p) | Root::Derived(p) => abs_against(here, p.trim_end_matches('/')),
        })
        .collect()
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the self-exempt paths of a pattern gate: each pattern
// file it resolved and each kit root's starter roster `<kit root>/templates/<starter>`, spelled as
// `git ls-files` prints a tracked path from the working directory, for a lexical comparison
pub fn self_exempt_paths(resolved: &[String], starters: &[&str]) -> Result<Vec<String>, String> {
    let here = cwd()?;
    let spell = |p: &str| -> String {
        let abs = abs_against(&here, p);
        match rel_under(&here, &abs) {
            Some(r) => r.trim_start_matches(SEPS).to_string(),
            None => abs,
        }
    };
    let mut out: Vec<String> = resolved.iter().map(|f| spell(f)).collect();
    for r in kit_roots()? {
        let r = r.trim_end_matches('/');
        let base = if r.is_empty() { "." } else { r };
        for starter in starters {
            out.push(spell(&format!("{}/templates/{}", base, starter)));
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the crate's only `std::env::current_dir()`, and
// the crossing itself: the producer's answer converts here, once, so no reader downstream has to
pub fn cwd() -> Result<String, String> {
    let here = std::env::current_dir().map_err(|e| format!("cannot read the current directory: {}", e))?;
    let text = here.to_str().ok_or_else(|| not_utf8("the current directory", &escaped_os(here.as_os_str())))?;
    Ok(normalize_abs(text))
}

// spec: gate-sdk/SPEC.md §The crate's crosser — a repository path with no UTF-8 spelling is refused
// by name: the read, the escaped path and the remedy, never a lossy decode
pub fn not_utf8(read: &str, escaped: &str) -> String {
    format!(
        "{} is '{}', which is not UTF-8, and this binary reads a repository path in UTF-8 alone — nothing was read there\n  help: rename the directory to a UTF-8 name, or run from one whose path is UTF-8",
        read, escaped
    )
}

// spec: gate-sdk/SPEC.md §The crate's crosser — bytes escaped for a message alone, each byte that is
// not UTF-8 as `\xNN`
pub fn escaped_bytes(mut b: &[u8]) -> String {
    let mut out = String::new();
    loop {
        match std::str::from_utf8(b) {
            Ok(s) => return out + s,
            Err(e) => {
                let (good, rest) = b.split_at(e.valid_up_to());
                out.push_str(std::str::from_utf8(good).unwrap_or_default());
                let bad = e.error_len().unwrap_or(rest.len());
                for byte in &rest[..bad] {
                    out.push_str(&format!("\\x{:02x}", byte));
                }
                b = &rest[bad..];
            }
        }
    }
}

// spec: gate-sdk/SPEC.md §The crate's crosser — an OS string's own units, escaped for a message
// alone: its bytes on POSIX, each unpaired surrogate of its UTF-16 on Windows
#[cfg(not(windows))]
pub fn escaped_os(s: &std::ffi::OsStr) -> String {
    use std::os::unix::ffi::OsStrExt;
    escaped_bytes(s.as_bytes())
}

#[cfg(windows)]
pub fn escaped_os(s: &std::ffi::OsStr) -> String {
    use std::os::windows::ffi::OsStrExt;
    char::decode_utf16(s.encode_wide())
        .map(|c| match c {
            Ok(c) => c.to_string(),
            Err(e) => format!("\\u{{{:04x}}}", e.unpaired_surrogate()),
        })
        .collect()
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the crate's only `git rev-parse --show-toplevel`
// spawn. Git-for-Windows answers in Windows spelling even to a Rust process, so this producer
// crosses for the same reason `cwd()` does.
pub fn toplevel() -> Result<String, String> {
    toplevel_opt()?.ok_or_else(|| "not a git repository".to_string())
}

// spec: gate-sdk/SPEC.md §Output contract — the same answer typed by the cut: a run outside a
// repository is the caller's refusal, and a git that could not answer is a tool error
pub fn toplevel_fault() -> Result<String, crate::exit::Fault> {
    match toplevel_opt() {
        Ok(Some(top)) => Ok(top),
        Ok(None) => Err(crate::exit::Fault::refused("not a git repository")),
        Err(e) => Err(crate::exit::Fault::tool(e)),
    }
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the same producer asked from another directory.
// Two callers compare a `-C` answer against a bare one, so both sides must cross or the compare
// is between dialects rather than between directories.
pub fn toplevel_in(dir: &str) -> Result<String, String> {
    toplevel_args(Some(dir), None)?.map(|(top, _)| top).ok_or_else(|| "not a git repository".to_string())
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the working directory's path under the work tree's
// root as git prints it, `/`-ended, empty at the root, which turns a listed path root-relative
pub fn cwd_prefix() -> Result<String, String> {
    let c = crate::proc::run(&programs::GIT, &["rev-parse", "--show-prefix"])?;
    let out = c.stdout().ok_or_else(|| c.failure_report().unwrap_or_else(|| "git rev-parse --show-prefix failed".to_string()))?;
    Ok(String::from_utf8_lossy(out).trim().to_string())
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the producer's three refusals kept apart, for the
// callers that report a dead `git` and a refused repository differently from a directory outside
// a work tree
pub fn toplevel_opt()-> Result<Option<String>, String> {
    Ok(toplevel_args(None, None)?.map(|(top, _)| top))
}

// spec: context-kit/SPEC.md §The clear verdict — `toplevel_opt` where every git it starts ends by `until`
pub fn toplevel_by(until: Instant) -> Result<Option<String>, String> {
    Ok(toplevel_args(None, Some(until))?.map(|(top, _)| top))
}

pub fn toplevel_in_opt(dir: &str) -> Result<Option<String>, String> {
    Ok(toplevel_args(Some(dir), None)?.map(|(top, _)| top))
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the toplevel with `dir`'s own path under it as git
// prints it, `/`-ended and empty at the root: git resolves a linked spelling, so the pair names the
// directory in the tree's own terms
pub fn work_tree_in(dir: &str) -> Result<Option<(String, String)>, String> {
    toplevel_args(Some(dir), None)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — git's stdout, none on a non-zero exit; a call with an
// instant to end by is stopped at it, and not started where none is left
fn git_answer(args: &[&str], until: Option<Instant>) -> Result<Option<Vec<u8>>, String> {
    let Some(until) = until else {
        return Ok(crate::proc::run(&programs::GIT, args)?.stdout().map(<[u8]>::to_vec));
    };
    let left = until.saturating_duration_since(Instant::now());
    let secs = left.as_secs() + u64::from(left.subsec_nanos() > 0);
    let done = if secs == 0 { None } else { crate::proc::run_bounded_capture(&programs::GIT, args, secs, &[], None)? };
    let (code, out) = done.ok_or("git rev-parse did not answer in the time it had")?;
    Ok((code == 0).then_some(out))
}

fn toplevel_args(dir: Option<&str>, until: Option<Instant>) -> Result<Option<(String, String)>, String> {
    let mut args: Vec<&str> = dir.map(|d| vec!["-C", d]).unwrap_or_default();
    args.extend_from_slice(&["rev-parse", "--show-toplevel", "--show-prefix"]);
    let Some(answer) = git_answer(&args, until)? else { return refused_or_absent(dir) };
    let out = std::str::from_utf8(&answer)
        .map_err(|_| not_utf8("the work tree git answers", &escaped_bytes(split_answer_bytes(&answer))))?;
    let (top, prefix) = split_answer(out);
    let Some(top) = Some(top.trim()).filter(|s| !s.is_empty()).map(normalize_abs) else {
        return Ok(None);
    };
    match nested_mark(dir, &top, prefix, until) {
        None => Ok(Some((top, prefix.to_string()))),
        Some(mark) => Err(format!(
            "git answers the toplevel {} at {}, though {} marks a repository beneath it — git skips a repository it cannot read and answers the enclosing one, which is not read as this tree's (`git --git-dir={} status` prints git's reason)",
            top,
            child(Path::new(&top), prefix.trim_end_matches('/')).display(),
            mark.display(),
            mark.display()
        )),
    }
}

// spec: gate-sdk/SPEC.md §The crate's crosser — git ends each answer with one newline and quotes
// neither, so the toplevel ends at the first and the prefix, last, runs to its own terminator
fn split_answer_bytes(out: &[u8]) -> &[u8] {
    out.split(|b| *b == b'\n').next().unwrap_or(out)
}

fn split_answer(out: &str) -> (&str, &str) {
    let (top, rest) = out.split_once('\n').unwrap_or((out, ""));
    let rest = rest.strip_suffix('\n').unwrap_or(rest);
    (top, rest.strip_suffix('\r').unwrap_or(rest))
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the nearest `.git` entry of any type on git's own
// prefix beneath the toplevel it answered, unless it is the repository git selected; under a
// `GIT_DIR` reaching the child git discovers nothing, so nothing was skipped
fn nested_mark(dir: Option<&str>, top: &str, prefix: &str, until: Option<Instant>) -> Option<PathBuf> {
    if aimed_git_dir(dir).is_some() {
        return None;
    }
    let runs: Vec<&str> = prefix.split('/').filter(|s| !s.is_empty()).collect();
    let mark = (1..=runs.len()).rev().find_map(|n| {
        let mark = child(Path::new(top), &format!("{}/.git", runs[..n].join("/")));
        mark.symlink_metadata().is_ok().then_some(mark)
    })?;
    (!selected_repository(dir, &mark, until)).then_some(mark)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — git's `--absolute-git-dir` answer is the repository
// it selected, which a `GIT_WORK_TREE` above it puts on the prefix; asked only once a mark is found
fn selected_repository(dir: Option<&str>, mark: &Path, until: Option<Instant>) -> bool {
    let mut args: Vec<&str> = dir.map(|d| vec!["-C", d]).unwrap_or_default();
    args.extend_from_slice(&["rev-parse", "--absolute-git-dir"]);
    let Ok(Some(answer)) = git_answer(&args, until) else { return false };
    let Ok(out) = std::str::from_utf8(&answer) else { return false };
    let selected = out.strip_suffix('\n').unwrap_or(out);
    matches!((marked_repository(mark).and_then(canonicalize), canonicalize(selected)), (Some(a), Some(b)) if a == b)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the git dir a `.git` entry names, through a gitfile
// where it is one; none where the file names no target
fn marked_repository(mark: &Path) -> Option<PathBuf> {
    match fs::read_to_string(mark) {
        Ok(text) => match gitfile_target(&text)? {
            t if path_root(t).is_some() => Some(PathBuf::from(t)),
            t => Some(child(mark.parent().unwrap_or(Path::new("")), t)),
        },
        Err(_) => Some(mark.to_path_buf()),
    }
}

// spec: gate-sdk/SPEC.md §The crate's crosser — whether `dir` stands in another repository than the
// one git's exported locators aim at or the working directory stands in; read off the marks alone,
// so the spawn funnel asks it of every aimed git child without a git start of its own
pub fn another_repository(dir: &Path) -> bool {
    let set = |n: &&str| std::env::var_os(n).is_some_and(|v| !v.is_empty());
    if !crate::proc::GIT_REPO_LOCATORS.iter().any(set) {
        return false;
    }
    let named = |mark: PathBuf| same_place(marked_repository(&mark).unwrap_or(mark));
    let Some(theirs) = dir.to_str().and_then(git_mark).map(named) else { return false };
    let aimed = std::env::var_os("GIT_DIR").filter(|d| !d.is_empty()).map(|d| same_place(PathBuf::from(d)));
    let ours = [aimed, git_mark(".").map(named)];
    ours.iter().any(Option::is_some) && !ours.iter().flatten().any(|o| *o == theirs)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the `GIT_DIR` a query from `dir` reaches git with
fn aimed_git_dir(dir: Option<&str>) -> Option<PathBuf> {
    let d = std::env::var_os("GIT_DIR").filter(|d| !d.is_empty())?;
    (!dir.is_some_and(|dir| another_repository(Path::new(dir)))).then(|| PathBuf::from(d))
}

// spec: gate-sdk/SPEC.md §The crate's crosser — a gitfile's target as git reads it: line endings
// stripped, any other trailing whitespace kept, since git refuses a target carrying it
pub(crate) fn gitfile_target(text: &str) -> Option<&str> {
    let line = text.lines().next()?.strip_prefix("gitdir: ")?;
    Some(line.trim_end_matches('\r'))
}

// spec: gate-sdk/SPEC.md §The crate's crosser — git's stderr cannot tell a broken repository from
// none, so a non-zero exit is classified by the mark at the anchor alone
fn refused_or_absent<T>(dir: Option<&str>) -> Result<Option<T>, String> {
    let here = match cwd() {
        Ok(here) => here,
        Err(unspelled) if std::env::current_dir().is_ok() => return Err(unspelled),
        Err(_) => return Ok(None),
    };
    let operand = dir.unwrap_or(".");
    let Some(start) = physical(operand).filter(|p| Path::new(p).is_dir()) else { return Ok(None) };
    let anchor = match operand {
        "." => here,
        d if path_root(d).is_some() => d.to_string(),
        d => child(Path::new(&here), d).display().to_string(),
    };
    match aimed_git_dir(dir).or_else(|| mark_above(&start)) {
        None => Ok(None),
        Some(mark) => Err(format!(
            "git answers no work tree at {} though {} marks a repository — a refused or broken repository is not read as outside one (`git -C {} status` prints git's reason)",
            anchor,
            mark.display(),
            anchor
        )),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the `.git` entry that holds a directory, whatever
// `GIT_DIR` names: the ignored-target test's repository of a target outside the session's own
pub fn git_mark(dir: &str) -> Option<PathBuf> {
    mark_above(&physical(dir)?)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — a `.git` entry of any type at the anchor or above,
// ascending the physical path no further than git's own discovery would; an entry whose lookup is
// denied counts, since nothing says it is absent
fn mark_above(start: &str) -> Option<PathBuf> {
    let ceilings: Vec<String> = std::env::var_os("GIT_CEILING_DIRECTORIES")
        .map(|v| {
            std::env::split_paths(&v)
                .map(|c| c.display().to_string())
                .filter(|c| path_root(c).is_some())
                .map(|c| physical(&c).unwrap_or(c))
                .collect()
        })
        .unwrap_or_default();
    for (i, dir) in Path::new(start).ancestors().enumerate() {
        if i > 0 && ceilings.iter().any(|c| Path::new(c) == dir) {
            return None;
        }
        let mark = child(dir, ".git");
        let absent = mark.symlink_metadata().is_err_and(|e| e.kind() != std::io::ErrorKind::PermissionDenied);
        if !absent {
            return Some(mark);
        }
    }
    None
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the anchor resolved physically with no lexical step
// first; `\` folds on Windows alone, where it separates, since on POSIX it is a name byte
fn physical(p: &str) -> Option<String> {
    Some(physical_text(&canonicalize(p)?))
}

fn physical_text(c: &str) -> String {
    if cfg!(windows) { normalize_abs(c) } else { c.to_string() }
}

fn joined_onto(here: &str, p: &str) -> String {
    if path_root(p).is_some() { p.to_string() } else { child(Path::new(here), p).display().to_string() }
}

fn physical_rest(raw: &Path, base: &Path, resolved: String) -> String {
    let rest = raw.strip_prefix(base).map(|r| r.display().to_string()).unwrap_or_default();
    if rest.is_empty() {
        return resolved;
    }
    let composed = child(Path::new(&resolved), &rest).display().to_string();
    if cfg!(windows) { normalize_abs(&composed) } else { composed }
}

// spec: gate-sdk/SPEC.md §The crate's crosser — a path joined onto `here` and resolved as the
// filesystem resolves it: the deepest prefix that exists resolves physically and the rest is kept
// unfolded, so `<symlink>/..` names the link target's parent and a missing segment stays missing
pub fn physical_against(here: &str, p: &str) -> String {
    let joined = joined_onto(here, p);
    let raw = Path::new(&joined);
    for base in raw.ancestors() {
        let Some(resolved) = physical(&base.display().to_string()) else { continue };
        return physical_rest(raw, base, resolved);
    }
    abs_against(here, p)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — `physical_against`'s strict form: the resolved deepest
// existing ancestor, its bytes untouched, where it has no UTF-8 spelling
pub fn physical_against_strict(here: &str, p: &str) -> Result<String, PathBuf> {
    let joined = joined_onto(here, p);
    let raw = Path::new(&joined);
    let Some((base, resolved)) = deepest_resolved(raw) else { return Ok(abs_against(here, p)) };
    let Some(text) = resolved.to_str() else { return Err(resolved) };
    Ok(physical_rest(raw, base, physical_text(text)))
}

fn deepest_resolved(raw: &Path) -> Option<(&Path, PathBuf)> {
    raw.ancestors().find_map(|base| resolve(base).map(|r| (base, r)))
}

// spec: gate-sdk/SPEC.md §The crate's crosser — `physical_against`'s answer with its bytes kept where
// the resolved prefix has no UTF-8 spelling: that `PathBuf`, its extended-length disk prefix stripped,
// the unresolved rest appended
pub fn physical_against_path(here: &str, p: &str) -> PathBuf {
    let joined = joined_onto(here, p);
    let raw = Path::new(&joined);
    let Some((base, resolved)) = deepest_resolved(raw).filter(|(_, r)| r.to_str().is_none()) else {
        return PathBuf::from(physical_against(here, p));
    };
    let mut parts = resolved.components();
    let mut out = match parts.next() {
        Some(std::path::Component::Prefix(pre)) => match pre.kind() {
            std::path::Prefix::VerbatimDisk(d) => PathBuf::from(format!("{}:", d as char)).join(parts.as_path()),
            _ => resolved.clone(),
        },
        _ => resolved.clone(),
    };
    if let Some(rest) = raw.strip_prefix(base).ok().filter(|r| !r.as_os_str().is_empty()) {
        out.push(rest);
    }
    out
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the main checkout's root when the working directory
// is a linked worktree whose common dir's leaf is `.git`; none anywhere else, a failed spawn included
pub fn main_checkout_root() -> Option<String> {
    let (git_dir, common, _) = git_dirs(&cwd().ok()?, false)?;
    linked_main(&git_dir, &common)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the git dir and the common dir of the repository
// holding `here`, each canonical, and its toplevel where asked, which a git dir itself has none of
fn git_dirs(here: &str, toplevel: bool) -> Option<(String, String, Option<String>)> {
    git_dirs_under(here, toplevel, &[])
}

fn git_dirs_under(here: &str, toplevel: bool, env: &[(String, String)]) -> Option<(String, String, Option<String>)> {
    let mut args = vec!["-C", here, "rev-parse", "--git-dir", "--git-common-dir"];
    if toplevel {
        args.push("--show-toplevel");
    }
    let c = crate::proc::run_with_env(&programs::GIT, &args, env).ok()?;
    dirs_in(here, std::str::from_utf8(c.stdout()?).ok()?)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — git's answers opened unfolded, which a share needs
fn dirs_in(here: &str, out: &str) -> Option<(String, String, Option<String>)> {
    let mut lines = out.lines().map(|line| canonicalize(onto(Path::new(here), line)));
    let (git_dir, common) = (lines.next()??, lines.next()??);
    Some((git_dir, common, lines.next().flatten()))
}

// consumer-value-exempt: git's own placeholder and ignore-file names, which no consumer renames
pub const PLACEHOLDERS: [&str; 2] = [".gitkeep", ".gitignore"];

// spec: gate-sdk/SPEC.md §Layout and configuration — what one sweep leaves: its keep list's knob, and
// whether it leaves the path given it, spelled from the scratch directory
pub struct Leaves<'a> {
    pub knob: &'a str,
    pub path: &'a dyn Fn(&str) -> bool,
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the one path a sweep of `dir` run at `here` may
// delete in, `None` where nothing is there, or what bars the sweep and the help for it
pub fn sweep_root(here: &str, dir: &str, files: &[&str], leaves: &Leaves) -> Result<Option<PathBuf>, (String, String)> {
    let alone = |why: String| (why, "name a directory that holds scratch alone".to_string());
    match scratch_dir(here, dir, files).map_err(alone)? {
        Some((at, false)) => match tracked_in(&at, leaves).map_err(alone)? {
            Some(f) => Err((format!("holds {}, a file git tracks", f), format!("take {} out of git, or spare its top-level name in {}", f, leaves.knob))),
            None => Ok(Some(at)),
        },
        found => Ok(found.map(|(at, _)| at)),
    }
}

// spec: gate-sdk/SPEC.md §Layout and configuration — `dir` resolved as the filesystem resolves it, and
// whether it lies in the git directory; `files` are the project's own, held by what each resolves to and
// by where it is named
fn scratch_dir(here: &str, dir: &str, files: &[&str]) -> Result<Option<(PathBuf, bool)>, String> {
    let named = joined_onto(here, dir);
    let Some(at) = canonical_path(&named) else {
        return if Path::new(&named).is_dir() { Err("does not resolve".to_string()) } else { Ok(None) };
    };
    if !at.is_dir() {
        return Ok(None);
    }
    let holds = |p: &Path| canonical_path(p).is_some_and(|p| p.starts_with(&at));
    if let Some(live) = [Some(here.to_string()), cwd().ok()].into_iter().flatten().find(|d| holds(Path::new(d))) {
        return Err(format!("is or holds the working directory {}", live));
    }
    if at.join(".git").symlink_metadata().is_ok() {
        return Err("holds a .git entry, so it is a checkout".to_string());
    }
    let mut in_git_dir = false;
    if let Some((git_dir, common, top)) = git_dirs(here, true) {
        in_git_dir = at.starts_with(&git_dir) || at.starts_with(&common);
        if let Some(d) = [top, Some(common), Some(git_dir)].into_iter().flatten().find(|d| holds(Path::new(d))) {
            return Err(format!("is or holds this project's {}", d));
        }
    }
    let held = files.iter().filter(|f| !f.is_empty()).find(|f| {
        let p = PathBuf::from(joined_onto(here, f));
        holds(&p) || p.parent().is_some_and(holds)
    });
    if let Some(f) = held {
        return Err(format!("holds the project file {}", f));
    }
    Ok(Some((at, in_git_dir)))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a file git tracks there that the sweep may take; a
// repository that does not answer is no proof that it tracks none, and a name git spells otherwise than
// the directory lists it is not the name the sweep will meet
fn tracked_in(at: &Path, leaves: &Leaves) -> Result<Option<String>, String> {
    let dir = at.display().to_string();
    let listed = match crate::listing::tracked(Some(&dir), &[]) {
        Ok(listed) => listed,
        Err(crate::listing::Refusal::NotUtf8(_)) => return Err("holds a file git tracks, its name not UTF-8".to_string()),
        Err(_) => return git_mark(&dir).map_or(Ok(None), |m| Err(format!("lies in the repository {} marks, where git does not say what it tracks", m.display()))),
    };
    let met: Vec<String> = fs::read_dir(at).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
    Ok(listed.into_iter().find(|f| {
        let top = f.split('/').next().unwrap_or(f);
        !(leaves.path)(f) || (!met.iter().any(|m| m == top) && at.join(top).symlink_metadata().is_ok())
    }))
}

// spec: gate-sdk/SPEC.md §install-hooks — whether the working directory is a linked worktree of a
// clone that has a main checkout, and that checkout's root where git records it; a bare clone has none
pub fn linked_checkout() -> Option<Option<String>> {
    let (git_dir, common, _) = git_dirs(&cwd().ok()?, false)?;
    if bare_dir(&git_dir) == bare_dir(&common) {
        return None;
    }
    let at = format!("--git-dir={}", bare_dir(&common));
    let c = crate::proc::run(&programs::GIT, &[at.as_str(), "rev-parse", "--is-bare-repository"]).ok()?;
    if std::str::from_utf8(c.stdout()?).ok()?.trim() == "true" {
        return None;
    }
    Some(common_main(&common).or_else(|| configured_tree(&common)))
}

// spec: guard-kit/SPEC.md §The declared confinement root — the main working tree of the repository
// holding the working directory, for every layout git records one in; none anywhere else, a failed
// spawn included
pub fn main_working_tree() -> Option<String> {
    main_working_tree_in(&cwd().ok()?)
}

pub(crate) fn main_working_tree_in(here: &str) -> Option<String> {
    let (git_dir, common, top) = git_dirs(here, true)?;
    if bare_dir(&git_dir) == bare_dir(&common) {
        return Some(normalize_abs(&top?));
    }
    common_main(&common).or_else(|| configured_tree(&common))
}

// spec: guard-kit/SPEC.md §The declared confinement root — from a linked worktree whose common dir is
// no `<main>/.git`, the work tree that dir's `core.worktree` names, read against the dir, as a
// submodule's git dir records it
fn configured_tree(common: &str) -> Option<String> {
    let common = bare_dir(common);
    let config = format!("{}/config", common);
    let c = crate::proc::run(&programs::GIT, &["config", "--file", &config, "--get", "core.worktree"]).ok()?;
    let value = std::str::from_utf8(c.stdout()?).ok()?.trim_end_matches(['\n', '\r']);
    if value.is_empty() {
        return None;
    }
    canonicalize(abs_against(common, value)).map(|tree| normalize_abs(&tree))
}

// spec: guard-kit/SPEC.md §The generic ruleset — one work tree as git names it: its git dir, the
// repository's common dir and its toplevel, each canonical
pub struct WorkTree {
    pub git_dir: String,
    pub common: String,
    pub top: String,
}

// spec: guard-kit/SPEC.md §The generic ruleset — the work tree holding `dir` moved by each of `moves`
// in order, each step resolved on disk as git's own change of directory is; `None` where a step names
// no directory this host roots, or git answers no work tree
pub fn work_tree_at(dir: &str, moves: &[&str]) -> Option<WorkTree> {
    let mut at = String::new();
    for step in std::iter::once(&dir).chain(moves) {
        if step.is_empty() {
            continue;
        }
        let step = msys_drive(step, cfg!(windows));
        if path_root(&step).is_some() || at.is_empty() {
            if !host_absolute(&step) {
                return None;
            }
            at = canonicalize(&step)?;
        } else {
            at = canonicalize(joined_onto(&at, &step))?;
        }
    }
    if at.is_empty() {
        return None;
    }
    // spec: gate-sdk/SPEC.md §The crate's crosser — the shell's own git carries the exported locators into
    // whatever tree it is moved to, so this read hands them on; none where one has no UTF-8 spelling
    let mut exported = Vec::new();
    for name in crate::proc::GIT_REPO_LOCATORS {
        if let Some(v) = std::env::var_os(name) {
            exported.push((name.to_string(), v.into_string().ok()?));
        }
    }
    let (git_dir, common, top) = git_dirs_under(&at, true, &exported)?;
    Some(WorkTree { git_dir, common, top: top? })
}

// spec: guard-kit/SPEC.md §Layout and configuration — the toplevel of the project the harness names, the
// directory as named where git answers none; `None` where `here` is in that project. The project is asked
// without the exported locators, and it alone says which work trees are its own
pub fn other_project(named: &str, here: &str) -> Option<String> {
    let moved = |n: &&str| std::env::var_os(n).is_some_and(|v| !v.is_empty());
    if named == here && !crate::proc::GIT_REPO_LOCATORS.iter().any(moved) {
        return None;
    }
    let Some((common, own)) = project_dirs(named) else {
        return Some(named.to_string());
    };
    let lists = |top: &str| {
        let list = crate::guard::git::ask(&own, &["worktree", "list", "--porcelain"]).unwrap_or_default();
        list.lines().filter_map(|l| l.strip_prefix("worktree ")).any(|t| canonicalize(t).is_some_and(|t| t == top))
    };
    let call = work_tree_at(here, &[]);
    let ours = call.is_some_and(|c| c.common == common && (c.top == own || lists(&c.top)));
    (!ours).then(|| normalize_abs(&own))
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — the toplevel of the project the harness names, or
// the directory as named where git answers none
pub fn project_top(named: &str) -> String {
    project_dirs(named).map_or_else(|| msys_drive(named, cfg!(windows)), |(_, own)| normalize_abs(&own))
}

fn project_dirs(named: &str) -> Option<(String, String)> {
    let at = Some(msys_drive(named, cfg!(windows))).filter(|n| host_absolute(n)).and_then(canonicalize)?;
    let answer = crate::guard::git::ask(&at, &["rev-parse", "--git-dir", "--git-common-dir", "--show-toplevel"])?;
    let (_, common, own) = dirs_in(&at, &answer)?;
    Some((common, own?))
}

// spec: evidence-kit/SPEC.md §The producer-liveness lock — on a Windows host `/<letter>` and
// `/<letter>/…` read as `<letter>:/…`, an MSYS shell's spelling of a drive; any other path, and every
// path elsewhere, as given
pub fn msys_drive(p: &str, windows: bool) -> String {
    let b = p.as_bytes();
    let drive = b.len() >= 2 && b[0] == b'/' && b[1].is_ascii_alphabetic() && matches!(b.get(2), None | Some(b'/'));
    if !windows || !drive {
        return p.to_string();
    }
    let rest = &p[2..];
    format!("{}:{}", &p[1..2], if rest.is_empty() { "/" } else { rest })
}

// spec: guard-kit/SPEC.md §The generic ruleset — a word on its segment's directory, folded before a drive
// is read, since `/./c` and a `c` under `/` name one too; a `\`-led word names none, and `None` for a
// share other than the directory's own, which nothing opens. `temp` is where the shell mounts `/tmp`
pub fn shell_word_at(dir: Option<&str>, value: &str, windows: bool, temp: Option<&str>) -> Option<String> {
    let value = if windows { unqualified(value) } else { value };
    if let Some(at) = share_word(dir, value, windows)? {
        return Some(at);
    }
    let base = if root_on(value, windows).is_some() { "/" } else { dir? };
    let at = lexical_on(base, value, windows);
    if !windows || value.starts_with('\\') || (value.starts_with("//") && !value.starts_with("///")) {
        return Some(at);
    }
    let mounted = at.get(..4).filter(|m| m.eq_ignore_ascii_case("/tmp")).map(|m| &at[m.len()..]);
    match temp.zip(mounted.filter(|r| r.is_empty() || r.starts_with('/'))) {
        Some((temp, rest)) => shell_word_at(dir, &format!("{temp}/{rest}"), true, None),
        None => Some(msys_drive(&at, true)),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — a word on the share its directory stands on, folded with
// the share kept: `Some(None)` for a word on no share, `None` for one on another
pub fn share_word(dir: Option<&str>, value: &str, windows: bool) -> Option<Option<String>> {
    let rooted = root_on(value, windows).is_some();
    let Some(share) = share_of(if rooted { value } else { dir? }, windows) else { return Some(None) };
    let dir = dir?;
    let own = share_of(dir, windows)?;
    if !own.split(SEPS).map(str::to_ascii_lowercase).eq(share.split(SEPS).map(str::to_ascii_lowercase)) {
        return None;
    }
    let at = if rooted { value.to_string() } else { format!("{}/{}", dir, value) };
    Some(Some(fold_from(&at, share, &SEPS).replace('\\', "/")))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the `//host/share` a path opens with on a Windows host, in
// either separator; the `\\?\` and `\\.\` prefixes answer as the share of a host that is none
fn share_of(p: &str, windows: bool) -> Option<&str> {
    let host = p.strip_prefix(SEPS)?.strip_prefix(SEPS).filter(|_| windows)?;
    let name = host[host.find(SEPS).filter(|n| *n > 0)?..].trim_start_matches(SEPS);
    let end = p.len() - name.len() + name.find(SEPS).unwrap_or(name.len());
    (!name.is_empty()).then(|| &p[..end])
}

// spec: guard-kit/SPEC.md §The generic ruleset — a path PowerShell's `FileSystem::` qualifies, less that prefix
fn unqualified(value: &str) -> &str {
    let named = |p: &str| p.rsplit('\\').next().is_some_and(|p| p.eq_ignore_ascii_case("filesystem"));
    value.split_once("::").filter(|(p, _)| named(p)).map_or(value, |(_, at)| at)
}

fn bare_dir(p: &str) -> &str {
    p.trim_end_matches(['/', '\\'])
}

fn linked_main(git_dir: &str, common: &str) -> Option<String> {
    (bare_dir(git_dir) != bare_dir(common)).then(|| common_main(common)).flatten()
}

fn common_main(common: &str) -> Option<String> {
    let (main, leaf) = bare_dir(common).rsplit_once(['/', '\\'])?;
    (leaf == ".git" && !main.is_empty()).then(|| normalize_abs(main))
}

// spec: gate-sdk/SPEC.md §The workflow directory — capture has one home per clone: a relative
// capture path from a linked worktree resolves against the main checkout; any other value is returned
// as given, for the caller's own resolution
pub fn capture_path(value: &str) -> String {
    // spec: gate-sdk/SPEC.md §The harness-integration arm — under the tree-free mark there is no
    // checkout to rebase onto, and every value is absolute by then
    if crate::hook::tree_free() {
        return value.to_string();
    }
    capture_path_in(value, main_checkout_root().as_deref())
}

fn capture_path_in(value: &str, main: Option<&str>) -> String {
    match main {
        Some(m) if path_root(value).is_none() && !value.is_empty() => abs_against(m, value),
        _ => value.to_string(),
    }
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the scratch directory ignores itself: every
// writer creating it, or a file directly in it, comes through here; the self-ignore is created
// exclusively, its failure not the caller's, and never beside a `.git`, which marks a work tree's root
pub fn make_scratch(dir: impl AsRef<Path>) -> std::io::Result<()> {
    let dir = dir.as_ref();
    std::fs::create_dir_all(dir)?;
    if names_cwd(dir) || fs::symlink_metadata(dir.join(".git")).is_ok() {
        return Ok(());
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dir.join(".gitignore"))
    {
        use std::io::Write;
        let _ = f.write_all(b"*\n");
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a scratch spelling naming the working
// directory itself, which is never told to ignore itself
pub fn names_cwd(p: &Path) -> bool {
    p.components().all(|c| matches!(c, std::path::Component::CurDir))
}

// spec: gate-sdk/SPEC.md §check-gate-exemption-tasks — the authoring predicate both port gates
// scope by, held here so it is shared rather than spelled twice: tracked *source* under the crate
// root, so build output cannot read as authorship, and every refusal degrades to false
pub fn authoring_tree(crate_dir: &str) -> bool {
    if !Path::new(crate_dir).is_dir() {
        return false;
    }
    match crate::proc::run(&programs::GIT, &["-C", crate_dir, "ls-files", "-z"]) {
        Ok(c) => c
            .stdout()
            .map(|o| !String::from_utf8_lossy(o).trim().is_empty())
            .unwrap_or(false),
        Err(_) => false,
    }
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the crate's only `std::fs::canonicalize`, beneath
// `canonicalize`, `canonical_path`, `physical_against_strict` and `physical_against_path`, its answer
// stripped here so that no reader composes onto a prefix under which `/` separates nothing
fn resolve(p: impl AsRef<Path>) -> Option<PathBuf> {
    let at = fs::canonicalize(p).ok()?;
    let plain = at.to_str().map(|t| PathBuf::from(&*strip_extended_prefix(t)));
    Some(plain.unwrap_or(at))
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the resolution with its bytes kept, for a caller
// that opens or writes the answer
pub fn canonical_path(p: impl AsRef<Path>) -> Option<PathBuf> {
    resolve(p)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — a path as the key of the place it names; one that
// does not resolve keeps its spelling
pub fn same_place(p: impl AsRef<Path>) -> PathBuf {
    canonical_path(&p).unwrap_or_else(|| p.as_ref().to_path_buf())
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the resolution as text, in the host's own separator
pub fn canonicalize(p: impl AsRef<Path>) -> Option<String> {
    resolve(p).map(|c| c.display().to_string())
}

// spec: gate-sdk/SPEC.md §The crate's crosser — a path a caller hands the binary as an argument
// crosses here, folding separators only: an argument may be relative, which `normalize_abs` reads
// as separator-rooted
pub fn cross_arg(p: &str) -> String {
    p.replace('\\', "/")
}

// spec: gate-sdk/SPEC.md §The crate's crosser — Windows' extended-length spelling of a drive or a share
// as its plain one; any other path, a volume's among them, as given
pub fn strip_extended_prefix(c: &str) -> Cow<'_, str> {
    match c.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => Cow::Borrowed(rest),
        Some(rest) => rest.strip_prefix(r"UNC\").map_or(Cow::Borrowed(c), |share| Cow::Owned(format!(r"\\{}", share))),
        None => Cow::Borrowed(c),
    }
}

// spec: gate-sdk/SPEC.md §The path-dialect contract — absoluteness is a two-dialect question, and
// this is its single owner: `Some("")` is separator-rooted, `Some("D:")` drive-rooted, `None`
// relative.
pub fn path_root(p: &str) -> Option<&str> {
    let b = p.as_bytes();
    match b.first() {
        Some(b'/') | Some(b'\\') => return Some(""),
        _ => {}
    }
    if b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'/' || b[2] == b'\\')
    {
        return Some(&p[..2]);
    }
    None
}

// spec: gate-sdk/SPEC.md §The crate's crosser — absolute as the host resolves it, for a value no
// crosser reaches: `path_root` less the spellings the host reads against an unstated drive or directory
pub fn host_absolute(p: &str) -> bool {
    absolute_on(p, cfg!(windows))
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the host test's pure form, the host a parameter so a
// caller injecting its host for a test answers for both
pub fn absolute_on(p: &str, windows: bool) -> bool {
    let sep = |c: u8| c == b'/' || c == b'\\';
    let b = p.as_bytes();
    if !windows {
        return b.first() == Some(&b'/');
    }
    match path_root(p) {
        Some("") => b.len() > 2 && sep(b[1]) && !sep(b[2]),
        Some(_) => true,
        None => false,
    }
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the pure half: `cwd()` and `toplevel()` are the
// producers, and these two are functions of their inputs alone.
// spec: gate-sdk/SPEC.md §lib/gate.sh — a relative root may climb out with `..`, so the
// join is normalised rather than concatenated: an unnormalised `..` component makes every later
// path-prefix comparison fail silently, the defect the canon-kit cohort's edge tree caught.
pub fn abs_against(here: &str, p: &str) -> String {
    if path_root(p).is_some() {
        return normalize_abs(p);
    }
    if p == "." {
        return normalize_abs(here);
    }
    normalize_abs(&format!("{}/{}", here, p.strip_prefix("./").unwrap_or(p)))
}

// spec: gate-sdk/SPEC.md §The path-dialect contract — the composed result carries the input's own
// root and segments split on either separator; that section also rules the rootless input, which
// keeps its pre-repair reading.
pub fn normalize_abs(abs: &str) -> String {
    fold(abs, &['/', '\\'])
}

// spec: guard-kit/SPEC.md §The generic ruleset — the confinement fold, a word against its directory
// with the root kept, `\` a separator and a root on a Windows host alone
pub fn lexical_on(here: &str, p: &str, windows: bool) -> String {
    let seps = host_seps(windows);
    match root_on(p, windows) {
        Some(root) => fold_from(p, root, seps),
        None => {
            let abs = format!("{}/{}", here, p);
            fold_from(&abs, root_on(&abs, windows).unwrap_or(""), seps)
        }
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the confinement fold's root test, by host: a drive
// or a leading `\` roots only on a Windows one
pub fn root_on(s: &str, windows: bool) -> Option<&str> {
    if windows {
        path_root(s)
    } else {
        s.starts_with('/').then_some("")
    }
}

fn fold(abs: &str, seps: &[char]) -> String {
    fold_from(abs, path_root(abs).unwrap_or(""), seps)
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — the one lexical fold of
// a relative path onto a segment stack, split on the given separators; the result is the count of
// `..` segments that found none above the first `keep` to pop
pub fn fold_up<'a>(stack: &mut Vec<&'a str>, keep: usize, rel: &'a str, seps: &[char]) -> usize {
    let mut refused = 0;
    for seg in rel.split(seps) {
        match seg {
            "" | "." => {}
            ".." if stack.len() > keep => {
                stack.pop();
            }
            ".." => refused += 1,
            s => stack.push(s),
        }
    }
    refused
}

fn fold_from(abs: &str, root: &str, seps: &[char]) -> String {
    let mut stack: Vec<&str> = Vec::new();
    fold_up(&mut stack, 0, &abs[root.len()..], seps);
    format!("{}/{}", root, stack.join("/"))
}

// spec: gate-sdk/SPEC.md §lib/inject.sh — the links a path may take before it settles, bounded as the
// platform's own resolution bounds a link chain
pub const LINK_HOPS: usize = 40;

// spec: gate-sdk/SPEC.md §lib/inject.sh — a path with its `.` and `..` components folded by spelling,
// its bytes kept
pub fn folded_path(at: &Path) -> PathBuf {
    let mut folded = PathBuf::new();
    for c in at.components() {
        match c {
            std::path::Component::ParentDir => {
                folded.pop();
            }
            std::path::Component::CurDir => {}
            c => folded.push(c),
        }
    }
    folded
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — the containment
// primitive's single owner: segments split on either separator, so a `\`-spelled operand answers
// as a `/`-spelled one does and a trailing separator on either side is immaterial
pub fn under(parent: &str, p: &str) -> bool {
    rel_under(parent, p).is_some()
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — the same primitive
// where the parent itself satisfies the caller, the `x == root || x.starts_with(root/)` shape
pub fn at_or_under(parent: &str, p: &str) -> bool {
    same_path(parent, p) || under(parent, p)
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — the containment test
// read for its remainder, the `strip_prefix(root/)` shape. An empty parent contains nothing and a
// differing root answers None, so a relative path is never read as lying under an absolute one.
pub fn rel_under<'a>(parent: &str, p: &'a str) -> Option<&'a str> {
    rel_under_split(parent, p, &SEPS)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the confinement fold's containment test, splitting
// on `\` only where `lexical_on` folds it
pub fn rel_under_on<'a>(parent: &str, p: &'a str, windows: bool) -> Option<&'a str> {
    rel_under_split(parent, p, host_seps(windows))
}

// spec: guard-kit/SPEC.md §The generic ruleset — `at_or_under` on the same host-sensitive split
pub fn at_or_under_on(parent: &str, p: &str, windows: bool) -> bool {
    let seps = host_seps(windows);
    same_path_split(parent, p, seps) || rel_under_split(parent, p, seps).is_some()
}

fn rel_under_split<'a>(parent: &str, p: &'a str, seps: &[char]) -> Option<&'a str> {
    if path_root(parent) != path_root(p) {
        return None;
    }
    let mut at = 0usize;
    let mut matched = false;
    for w in segments_split(parent, seps) {
        matched = true;
        at += p[at..].len() - p[at..].trim_start_matches(seps).len();
        if !p[at..].starts_with(w) {
            return None;
        }
        let end = at + w.len();
        if end < p.len() && !p[end..].starts_with(seps) {
            return None;
        }
        at = end;
    }
    if !matched {
        return None;
    }
    let tail = p[at..].trim_start_matches(seps);
    if tail.is_empty() {
        return None;
    }
    Some(tail)
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — two spellings of one
// location, the equality half `at_or_under` rides
fn same_path(a: &str, b: &str) -> bool {
    same_path_split(a, b, &SEPS)
}

fn same_path_split(a: &str, b: &str, seps: &[char]) -> bool {
    path_root(a) == path_root(b) && segments_split(a, seps).eq(segments_split(b, seps))
}

const SEPS: [char; 2] = ['/', '\\'];

fn host_seps(windows: bool) -> &'static [char] {
    if windows {
        &SEPS
    } else {
        &['/']
    }
}

// spec: gate-sdk/SPEC.md §The crate's crosser — one segment split for every text-level path
// question here, on the rule that section states: segments split on either separator
fn segments(p: &str) -> impl Iterator<Item = &str> {
    segments_split(p, &SEPS)
}

fn segments_split<'a>(p: &'a str, seps: &'a [char]) -> impl Iterator<Item = &'a str> {
    p.split(seps).filter(|c| !c.is_empty())
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — bash's `[[ str == pat ]]`: whole
// string, no pathname semantics, so `*` and `?` cross `/`. `glob_files`' per-component
// matcher is the pathname-expansion counterpart, and is a different rule from this one.
pub fn pattern_match(pat: &str, s: &str) -> bool {
    glob_here(pat.as_bytes(), s.as_bytes())
}

// spec: canon-kit/SPEC.md §The shared spec adapters — the walk `gate_find <root> -name <n> -type f`
// performs, for a finder selecting by whole filename rather than by extension
pub fn find_named(root: &Path, names: &[&str]) -> Result<Vec<PathBuf>, String> {
    find_named_pruning(root, names, &[])
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the same walk with a caller-declared prune set beside
// the knob one: root-relative directory globs, `**`-capable. The set is **recorded**, because an
// unrecorded narrowing is the self-certification that section refuses.
pub fn find_named_pruning(
    root: &Path,
    names: &[&str],
    prune_globs: &[String],
) -> Result<Vec<PathBuf>, String> {
    #[cfg(test)]
    recorder::note_prune(&root.display().to_string(), prune_globs);
    let pruned = prune_dirs()?;
    let rootstr = root.display().to_string();
    walk_pruned(
        root,
        &|n| pruned.name(n),
        Some(&pruned),
        Links::Skip,
        Some(&|dir: &Path| dir_prune_matches(&rootstr, dir, prune_globs)),
        &|name: &[u8]| names.iter().any(|n| n.as_bytes() == name),
    )
}

// spec: gate-sdk/SPEC.md §check-reads-couples — a directory is pruned when its **root-relative**
// path matches a declared glob, so the set is stated the way a declaration can carry it and the same
// string means the same thing in the registry and in the walk
pub fn dir_prune_matches(root: &str, dir: &Path, prune_globs: &[String]) -> bool {
    if prune_globs.is_empty() {
        return false;
    }
    let d = dir.display().to_string();
    let rel = rel_under(root, &d).unwrap_or_else(|| d.strip_prefix("./").unwrap_or(&d));
    if rel.is_empty() || rel == root {
        return false;
    }
    prune_globs.iter().any(|g| dir_glob_match(g, rel))
}

// spec: gate-sdk/SPEC.md §check-reads-couples — component-wise with `**`, the discipline
// `walk::glob_files` uses, so a declared glob reads as the walker reads a path
pub fn dir_glob_match(glob: &str, path: &str) -> bool {
    let gs: Vec<&str> = glob.split('/').filter(|c| !c.is_empty()).collect();
    let ps: Vec<&str> = path.split('/').filter(|c| !c.is_empty()).collect();
    dir_glob_walk(&gs, &ps)
}

fn dir_glob_walk(gs: &[&str], ps: &[&str]) -> bool {
    match (gs.first(), ps.first()) {
        (None, None) => true,
        (None, Some(_)) => false,
        (Some(&"**"), _) => {
            dir_glob_walk(&gs[1..], ps) || (!ps.is_empty() && dir_glob_walk(gs, &ps[1..]))
        }
        (Some(_), None) => false,
        (Some(g), Some(p)) => pattern_match(g, p) && dir_glob_walk(&gs[1..], &ps[1..]),
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — a directory that cannot be read is
// an error the caller must surface, never a silently smaller corpus: an unreadable
// tree reported as clean is the vacuity the substrate port exists not to introduce.
pub fn find_files(root: &Path, exts: &[&str]) -> Result<Vec<PathBuf>, String> {
    find_by_extension(root, exts, Links::Skip)
}

// spec: delegation-kit/SPEC.md §The delegation model — the same traversal, a symlink to a file
// yielded beside the files, one to a directory or to nothing not
pub fn find_files_linked(root: &Path, exts: &[&str]) -> Result<Vec<PathBuf>, String> {
    let mut out = find_by_extension(root, exts, Links::File)?;
    out.retain(|p| p.is_file());
    Ok(out)
}

fn find_by_extension(root: &Path, exts: &[&str], links: Links) -> Result<Vec<PathBuf>, String> {
    let prune = prune_dirs()?;
    walk_pruned(root, &|n| prune.name(n), Some(&prune), links, None, &|name: &[u8]| {
        extension(name).is_some_and(|e| exts.iter().any(|x| x.as_bytes() == e))
    })
}

// spec: gate-sdk/SPEC.md §The crate's crosser — `Path::extension` on a name's own bytes: what
// follows its last `.`, none where that `.` leads the name
fn extension(name: &[u8]) -> Option<&[u8]> {
    name.iter().rposition(|&b| b == b'.').filter(|&i| i > 0).map(|i| &name[i + 1..])
}

// spec: gate-sdk/SPEC.md §The workflow directory — a single-level listing, immediate children
// only and both entry kinds, for a member that inspects one directory's own membership (tracked
// vs ignored) rather than walking a tree beneath it
// spec: gate-sdk/SPEC.md §check-reads-couples — deliberately **not** noted to the recorder, on the
// same ground `glob_entries` is not: the invariant is over a *recursive* walk, and a single-level
// listing descends nothing.
pub fn list_dir(root: &Path) -> Result<Vec<(String, bool)>, String> {
    let rd = fs::read_dir(root)
        .map_err(|e| format!("cannot read directory {}: {}", root.display(), e))?;
    let mut out: Vec<(String, bool)> = Vec::new();
    for ent in rd {
        let ent = ent.map_err(|e| format!("cannot read entry in {}: {}", root.display(), e))?;
        let name = ent
            .file_name()
            .into_string()
            .map_err(|_| format!("non-UTF-8 entry name under {}", root.display()))?;
        let is_dir = ent
            .file_type()
            .map_err(|e| format!("cannot stat {} in {}: {}", name, root.display(), e))?
            .is_dir();
        out.push((name, is_dir));
    }
    out.sort();
    Ok(out)
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — what a walk that follows no link met
// at one path: its own metadata, a reason it could not be read, or a name with no UTF-8 spelling
pub enum Met<'a> {
    Meta(&'a fs::Metadata),
    Unreadable(String),
    NotUtf8,
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — every entry under `root` (itself `.`) by
// its `/`-joined relative path, never through a link, a non-UTF-8 name escaped; `see` answers whether
// to descend a directory, and one whose listing fails is met again as unreadable
pub fn walk_unfollowed(root: &Path, see: &mut dyn FnMut(&str, &Path, Met) -> bool) {
    #[cfg(test)]
    recorder::note(&root.display().to_string());
    let mut stack = vec![(root.to_path_buf(), ".".to_string())];
    while let Some((at, rel)) = stack.pop() {
        let meta = match fs::symlink_metadata(&at) {
            Ok(m) => m,
            Err(e) => {
                see(&rel, &at, Met::Unreadable(format!("unreadable ({})", e)));
                continue;
            }
        };
        if !see(&rel, &at, Met::Meta(&meta)) || !meta.file_type().is_dir() {
            continue;
        }
        let rd = match fs::read_dir(&at) {
            Ok(rd) => rd,
            Err(e) => {
                see(&rel, &at, Met::Unreadable(format!("unreadable ({})", e)));
                continue;
            }
        };
        for ent in rd {
            let ent = match ent {
                Ok(ent) => ent,
                Err(e) => {
                    see(&rel, &at, Met::Unreadable(format!("an entry is unreadable ({})", e)));
                    continue;
                }
            };
            let name = ent.file_name();
            let joined = |n: &str| if rel == "." { n.to_string() } else { format!("{}/{}", rel, n) };
            match name.to_str() {
                Some(n) => stack.push((ent.path(), joined(n))),
                None => {
                    see(&joined(&escaped_os(&name)), &ent.path(), Met::NotUtf8);
                }
            }
        }
    }
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the children `list_dir` refuses to name, handed to a remover as paths and kinds
pub fn unnamed_children(root: &Path) -> Vec<(PathBuf, bool)> {
    let Ok(rd) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out: Vec<(PathBuf, bool)> = rd
        .flatten()
        .filter(|ent| ent.file_name().to_str().is_none())
        .map(|ent| (ent.path(), ent.file_type().is_ok_and(|t| t.is_dir())))
        .collect();
    out.sort();
    out
}

// spec: gate-sdk/SPEC.md §run-gates — the children a UTF-8 name spells, for a sweep that skips what it cannot read
pub fn named_children(root: &Path) -> Vec<String> {
    let Ok(rd) = fs::read_dir(root) else {
        return Vec::new();
    };
    rd.flatten().filter_map(|ent| ent.file_name().into_string().ok()).collect()
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the same traversal with the prune predicate
// supplied by the caller, because `gate_find`'s configured set is not every shell form's rule: a
// member whose original reached for a bare `find` prunes what that `find` pruned.
pub fn find_with_prune(
    root: &Path,
    prune: &dyn Fn(&str) -> bool,
) -> Result<Vec<PathBuf>, String> {
    walk_pruned(root, prune, None, Links::Skip, None, &|_| true)
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the same traversal under the crate's prune, both halves
pub fn find_pruned(root: &Path, prune: &Prune) -> Result<Vec<PathBuf>, String> {
    walk_pruned(root, &|n| prune.name(n), Some(prune), Links::Skip, None, &|_| true)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the same walk selecting by whole-name glob
// (`pattern_match`'s rule), judged on each name's own bytes
pub fn find_matching(
    root: &Path,
    prune: &Prune,
    globs: &[String],
) -> Result<Vec<PathBuf>, String> {
    walk_pruned(root, &|n| prune.name(n), Some(prune), Links::Skip, None, &|name: &[u8]| {
        globs.iter().any(|g| glob_here(g.as_bytes(), name))
    })
}

// spec: context-kit/SPEC.md §Index-first reading — `find`'s own entry model, which that section's
// traversal rule needs and a gate corpus does not: a symlink is an entry, matched and read through.
// A gate asking which tracked *source files* these are keeps `Skip`, or `File` to match a link too.
pub enum Links {
    Skip,
    File,
    Entry,
}

pub fn find_link_entries_with_prune(
    root: &Path,
    prune: &dyn Fn(&str) -> bool,
) -> Result<Vec<PathBuf>, String> {
    walk_pruned(root, prune, None, Links::Entry, None, &|_| true)
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the second prune is by *path* where the first is by
// component name, because a declared prune is root-relative and a knob one is a directory name
type DirPrune<'a> = Option<&'a dyn Fn(&Path) -> bool>;

// spec: gate-sdk/SPEC.md §The crate's crosser — `select` judges a file's name on its own bytes, so
// a name with no UTF-8 spelling is refused only where the walk would yield it or descend it
fn walk_pruned(
    root: &Path,
    prune: &dyn Fn(&str) -> bool,
    held: Option<&Prune>,
    links: Links,
    dir_prune: DirPrune,
    select: &dyn Fn(&[u8]) -> bool,
) -> Result<Vec<PathBuf>, String> {
    // spec: gate-sdk/SPEC.md §check-reads-couples — every walk passes here, so recording at
    // this one line is what makes unit test A's observation complete.
    #[cfg(test)]
    recorder::note(&root.display().to_string());
    let skip = match links {
        Links::Skip | Links::File => Descent::at(root, prune, held)?,
        Links::Entry => Descent::named(prune),
    };
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let rd = fs::read_dir(&dir)
            .map_err(|e| format!("cannot read directory {}: {}", dir.display(), e))?;
        let mut entries: Vec<PathBuf> = Vec::new();
        for ent in rd {
            let ent = ent.map_err(|e| format!("cannot read entry in {}: {}", dir.display(), e))?;
            match entry_path(&dir, &ent) {
                Some(p) => entries.push(p),
                None => {
                    let name = ent.file_name();
                    let kind = ent.file_type().map_err(|e| format!("cannot stat {}: {}", escaped_os(&name), e))?;
                    let descended = kind.is_dir() && !(skip.name)(&name.to_string_lossy());
                    let yielded = (kind.is_file() || (!matches!(links, Links::Skip) && kind.is_symlink()))
                        && select(&name_bytes(&name));
                    if descended || yielded {
                        return Err(unspelled_entry(Reach::Walk, &dir, &name));
                    }
                }
            }
        }
        entries.sort();
        for p in entries {
            let name = match p.file_name().and_then(|n| n.to_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };
            let meta = fs::symlink_metadata(&p)
                .map_err(|e| format!("cannot stat {}: {}", p.display(), e))?;
            if meta.is_dir() {
                if (skip.name)(&name) || dir_prune.is_some_and(|f| f(&p)) || skip.scratch(&p) {
                    continue;
                }
                stack.push(p);
            } else if (meta.is_file() || (!matches!(links, Links::Skip) && meta.is_symlink())) && select(name.as_bytes()) {
                out.push(p);
            }
        }
    }
    out.sort();
    Ok(out)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a descent's two prunes: the caller's by name, and
// by path the prune's paths and the tmp and run-scratch dirs, a linked one under both spellings, each
// held only where it lies under the walk's root
// spec: context-kit/SPEC.md §Index-first reading — `named` is the index walk's, which keeps scratch
struct Descent<'a> {
    name: &'a dyn Fn(&str) -> bool,
    here: String,
    held: Vec<String>,
}

impl<'a> Descent<'a> {
    fn at(root: &Path, name: &'a dyn Fn(&str) -> bool, prune: Option<&Prune>) -> Result<Self, String> {
        let here = cwd()?;
        let tmp = abs_against(&here, &knob_scalar("GATE_SDK_TMP_DIR")?);
        let run = abs_against(&here, &knob_scalar("GATE_SDK_RUN_SCRATCH_DIR")?);
        let root = abs_against(&here, &root.display().to_string());
        let bare = segments(&root).next().is_none();
        let holds = |d: &str| (bare && path_root(&root) == path_root(d)) || under(&root, d);
        let run = (run != tmp).then_some(run);
        let scratch: Vec<String> = std::iter::once(tmp).chain(run).collect();
        let behind: Vec<String> = scratch.iter().filter_map(|d| behind_link(&root, d)).collect();
        let mut held: Vec<String> = scratch.into_iter().chain(behind).filter(|d| holds(d)).collect();
        held.extend(prune.into_iter().flat_map(|p| p.paths.iter()).filter(|d| holds(d)).cloned());
        Ok(Descent { name, here, held })
    }

    fn named(name: &'a dyn Fn(&str) -> bool) -> Self {
        Descent { name, here: String::new(), held: Vec::new() }
    }

    fn scratch(&self, dir: &Path) -> bool {
        !self.held.is_empty() && {
            let at = abs_against(&self.here, &dir.display().to_string());
            self.held.iter().any(|t| same_path(t, &at))
        }
    }
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the directory <dir> resolves to, spelled as a
// walk rooted at <root> meets it; none where it lies outside that root
fn behind_link(root: &str, dir: &str) -> Option<String> {
    let (top, at) = (canonicalize(root)?, canonicalize(dir)?);
    let tail = rel_under(&top, &at)?;
    Some(abs_against(root, tail))
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — one glob component, matched as bash
// matches a pathname component: `*` and `?` never cross `/`, and a leading `.` is literal
// unless the pattern spells it
fn match_component(pat: &str, name: &[u8]) -> bool {
    if name.first() == Some(&b'.') && !pat.starts_with('.') {
        return false;
    }
    glob_here(pat.as_bytes(), name)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — a name with no UTF-8 spelling, judged by the
// matcher on its own bytes, or on Windows its lossy text, an unpaired surrogate having no byte
#[cfg(not(windows))]
fn name_bytes(s: &std::ffi::OsStr) -> std::borrow::Cow<'_, [u8]> {
    use std::os::unix::ffi::OsStrExt;
    std::borrow::Cow::Borrowed(s.as_bytes())
}

#[cfg(windows)]
fn name_bytes(s: &std::ffi::OsStr) -> std::borrow::Cow<'_, [u8]> {
    std::borrow::Cow::Owned(s.to_string_lossy().into_owned().into_bytes())
}

// spec: gate-sdk/SPEC.md §The crate's crosser — a walk's refusal: the entry it would read, escaped,
// and the remedy
fn unspelled_entry(reach: Reach, dir: &Path, name: &std::ffi::OsStr) -> String {
    let (walker, narrowed) = match reach {
        Reach::Glob => ("a glob", "the glob"),
        Reach::Walk => ("the walk", "the walk's root or prune set"),
    };
    format!(
        "{} reaches '{}', whose name is not UTF-8, and this binary reads a repository path in UTF-8 alone — the corpus would omit it\n  help: rename it to a UTF-8 name, or narrow {} so it does not reach it",
        walker,
        child(dir, &escaped_os(name)).display(),
        narrowed
    )
}

#[derive(Clone, Copy)]
enum Reach {
    Glob,
    Walk,
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — the whole-string form of the same matcher,
// which is what `[[ "$s" == $pattern ]]` performs: `*` crosses every byte, the leading-dot and
// separator rules above belong to the pathname reader and not to the match itself.
pub fn glob_match(pattern: &str, s: &str) -> bool {
    glob_here(pattern.as_bytes(), s.as_bytes())
}

fn glob_here(p: &[u8], s: &[u8]) -> bool {
    let (mut pi, mut si) = (0usize, 0usize);
    let (mut star_p, mut star_s) = (usize::MAX, 0usize);
    while si < s.len() {
        if pi < p.len() {
            match p[pi] {
                b'*' => {
                    star_p = pi;
                    pi += 1;
                    star_s = si;
                    continue;
                }
                b'?' => {
                    pi += 1;
                    si += 1;
                    continue;
                }
                b'[' => {
                    if let Some((ok, next)) = bracket(p, pi, s[si]) {
                        if ok {
                            pi = next;
                            si += 1;
                            continue;
                        }
                    } else if p[pi] == s[si] {
                        pi += 1;
                        si += 1;
                        continue;
                    }
                }
                c => {
                    if c == s[si] {
                        pi += 1;
                        si += 1;
                        continue;
                    }
                }
            }
        }
        if star_p != usize::MAX {
            star_s += 1;
            si = star_s;
            pi = star_p + 1;
            continue;
        }
        return false;
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — a bracket expression with `!`/`^`
// negation and `a-z` ranges; an unterminated `[` is a literal, as the shell reads it
fn bracket(p: &[u8], at: usize, c: u8) -> Option<(bool, usize)> {
    let mut i = at + 1;
    let neg = matches!(p.get(i), Some(&b'!') | Some(&b'^'));
    if neg {
        i += 1;
    }
    let mut matched = false;
    let mut first = true;
    while i < p.len() {
        if p[i] == b']' && !first {
            return Some((matched != neg, i + 1));
        }
        first = false;
        if i + 2 < p.len() && p[i + 1] == b'-' && p[i + 2] != b']' {
            if p[i] <= c && c <= p[i + 2] {
                matched = true;
            }
            i += 3;
            continue;
        }
        if p[i] == c {
            matched = true;
        }
        i += 1;
    }
    None
}

fn has_meta(s: &str) -> bool {
    s.bytes().any(|b| b == b'*' || b == b'?' || b == b'[')
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — the descent's one
// speller. `Path::join` appends `MAIN_SEP`, which is not the declared dialect's separator, and the
// fs answering it is what makes the wrong spelling survive to a `/`-splitting reader.
pub fn child(dir: &Path, name: &str) -> PathBuf {
    if dir.as_os_str().is_empty() {
        return PathBuf::from(name);
    }
    let tail = dir.as_os_str().to_string_lossy();
    let mut d = dir.as_os_str().to_os_string();
    if !(tail.ends_with('/') || (cfg!(windows) && tail.ends_with('\\'))) {
        d.push("/");
    }
    d.push(name);
    PathBuf::from(d)
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — `child` for a value
// that may itself be rooted, a knob or a parameter: a rooted value stands as `Path::join` reads it
pub fn onto(dir: &Path, p: &str) -> PathBuf {
    match path_root(p) {
        Some(_) if cfg!(windows) => dir.join(p),
        Some(_) => PathBuf::from(p),
        None => child(dir, p),
    }
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — how a hand-written linked worktree spells the two paths
// it records: as the host prints them, or with every `\` turned to `/`.
#[derive(Clone, Copy)]
pub enum Slashes {
    #[cfg_attr(not(test), allow(dead_code))]
    Native,
    Forward,
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the crate's one linked-worktree writer, git's on-disk
// layout by hand since crate source never adds one through git; `head` is a sha or a `ref:` line
pub fn link_worktree(main: &Path, name: &str, linked: &Path, head: &str, slashes: Slashes, index: bool) -> Result<PathBuf, String> {
    let admin = child(&child(main, ".git/worktrees"), name);
    let spell = |p: &Path| match slashes {
        Slashes::Native => p.display().to_string(),
        Slashes::Forward => p.display().to_string().replace('\\', "/"),
    };
    for dir in [admin.as_path(), linked] {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {}", dir.display(), e))?;
    }
    let head = if head.ends_with('\n') { head.to_string() } else { format!("{}\n", head) };
    for (file, text) in [
        (child(&admin, "HEAD"), head),
        (child(&admin, "commondir"), "../..\n".to_string()),
        (child(&admin, "gitdir"), format!("{}\n", spell(&child(linked, ".git")))),
        (child(linked, ".git"), format!("gitdir: {}\n", spell(&admin))),
    ] {
        fs::write(&file, text).map_err(|e| format!("cannot write {}: {}", file.display(), e))?;
    }
    if index {
        let (from, to) = (child(main, ".git/index"), child(&admin, "index"));
        fs::copy(&from, &to).map_err(|e| format!("cannot copy {} to {}: {}", from.display(), to.display(), e))?;
    }
    Ok(admin)
}

// spec: gate-sdk/SPEC.md §The path-dialect contract — a directory entry named through `child`
// rather than through `DirEntry::path`, so one line answers "what is this entry's path" for every
// walk in the crate and a reader cannot reach the unspelled form by accident
fn entry_path(dir: &Path, ent: &fs::DirEntry) -> Option<PathBuf> {
    ent.file_name().to_str().map(|n| child(dir, n))
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — `**`-capable list matching over a
// knob's glob array, the semantics committed once there rather than re-decided per port.
// Bash-faithful: no prune set applies, because pathname expansion has none.
// spec: gate-sdk/SPEC.md §Layout and configuration — the tmp dir's own prune still bounds `**`
pub fn glob_files(root: &Path, globs: &[String]) -> Result<Vec<PathBuf>, String> {
    glob_files_pruned(root, globs, &Prune::default())
}

// spec: canon-kit/SPEC.md §check-comment-tier — the same expansion whose `**` never descends into a
// directory the caller prunes, so a build tree a concurrent build is rewriting is never walked
pub fn glob_files_pruned(
    root: &Path,
    globs: &[String],
    prune: &Prune,
) -> Result<Vec<PathBuf>, String> {
    #[cfg(test)]
    recorder::note(&root.display().to_string());
    let name = |n: &str| prune.name(n);
    let skip = Descent::at(root, &name, Some(prune))?;
    let mut out = Vec::new();
    for g in globs {
        let mut hits: Vec<PathBuf> = Vec::new();
        match glob_root(g, cfg!(windows)) {
            Some((start, comps)) => {
                let lit = comps.iter().take_while(|c| !has_meta(c)).count();
                let base = comps[..lit].iter().fold(PathBuf::from(start), |b, c| child(&b, c));
                #[cfg(test)]
                recorder::note(&base.display().to_string());
                expand(&base, &comps[lit..], &Descent::at(&base, &name, Some(prune))?, &mut hits)?;
            }
            None => {
                let comps: Vec<&str> = g.split('/').filter(|c| !c.is_empty()).collect();
                expand(root, &comps, &skip, &mut hits)?;
            }
        }
        hits.sort();
        out.extend(hits);
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — an absolute glob's own root and its
// components, `None` for a glob expanded from the walk's root; on Windows a lone leading separator
// names the current drive's root, and `\` separates too
fn glob_root(g: &str, windows: bool) -> Option<(String, Vec<&str>)> {
    let root = path_root(g)?;
    if !(absolute_on(g, windows) || (windows && root.is_empty())) {
        return None;
    }
    let rest = &g[root.len()..];
    let sep = |c: char| c == '/' || (windows && c == '\\');
    let unc = windows && root.is_empty() && rest.chars().nth(1).is_some_and(sep);
    let start = if unc { "//".to_string() } else { format!("{}/", root) };
    Some((start, rest.split(sep).filter(|c| !c.is_empty()).collect()))
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — a corpus reader's expansion of a
// consumer's glob: the prune set bounds the `**` descent, and a literal component still reaches a
// pruned directory the glob names outright
pub fn glob_corpus(root: &Path, globs: &[String]) -> Result<Vec<PathBuf>, String> {
    glob_files_pruned(root, globs, &prune_dirs()?)
}

// spec: canon-kit/SPEC.md §check-provenance-seam — the listed names a corpus glob matches, read off
// the names alone: `names` are `/`-joined under the working directory, and no directory is opened
pub fn glob_listed(names: &[String], globs: &[String]) -> Result<Vec<String>, String> {
    let here = cwd()?;
    let here = physical_against(&here, &here);
    let prune = prune_dirs()?;
    let name = |n: &str| prune.name(n);
    let mut out = Vec::new();
    for g in globs {
        let (start, comps) = glob_root(g, cfg!(windows)).unwrap_or_else(|| (here.clone(), g.split('/').collect()));
        let comps: Vec<&str> = comps.into_iter().filter(|c| !matches!(*c, "" | ".")).collect();
        // spec: canon-kit/SPEC.md §check-provenance-seam — the literal directories resolve as the
        // filesystem resolves them; the last component stays a name, so a link keeps its own
        let lit = comps.iter().take_while(|c| !has_meta(c)).count().min(comps.len().saturating_sub(1));
        let base = comps[..lit].iter().fold(PathBuf::from(start), |b, c| child(&b, c));
        let base = PathBuf::from(physical_against(&here, &base.display().to_string()));
        let skip = Descent::at(&base, &name, Some(&prune))?;
        let at = base.display().to_string();
        let top: Vec<&str> = at.split('/').filter(|s| !s.is_empty()).collect();
        for n in names {
            let full: Vec<&str> = here.split('/').filter(|s| !s.is_empty()).chain(n.split('/')).collect();
            if full.strip_prefix(top.as_slice()).is_some_and(|rest| reaches(&base, &comps[lit..], rest, &skip)) {
                out.push(n.clone());
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — `expand`'s rules over one path's components:
// `**` crosses the directories the descent enters, and a literal component reaches any
fn reaches(base: &Path, comps: &[&str], path: &[&str], skip: &Descent) -> bool {
    let Some((head, rest)) = comps.split_first() else { return path.is_empty() };
    if *head == "**" && reaches(base, rest, path, skip) {
        return true;
    }
    let Some((first, below)) = path.split_first() else { return false };
    let next = child(base, first);
    if *head == "**" {
        let entered = !below.is_empty() && !first.starts_with('.') && !(skip.name)(first) && !skip.scratch(&next);
        return entered && reaches(&next, comps, below, skip);
    }
    let matched = if has_meta(head) { match_component(head, first.as_bytes()) } else { head == first };
    matched && reaches(&next, rest, below, skip)
}

// spec: canon-kit/SPEC.md §check-provenance-seam — one file by whatever spelling reached it: its
// directory resolved and its own name kept, so a linked file stays apart from its target
pub fn file_key(here: &str, p: &str) -> String {
    let at = Path::new(p);
    let (Some(dir), Some(name)) = (at.parent(), at.file_name().and_then(|n| n.to_str())) else {
        return physical_against(here, p);
    };
    let dir = if dir.as_os_str().is_empty() { here.to_string() } else { dir.display().to_string() };
    let dir = physical_against(here, &dir);
    child(Path::new(&dir), name).display().to_string()
}

fn expand(
    base: &Path,
    comps: &[&str],
    skip: &Descent,
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    if comps.is_empty() {
        if base.is_file() {
            out.push(base.to_path_buf());
        }
        return Ok(());
    }
    let (head, rest) = (comps[0], &comps[1..]);
    if head == "**" {
        expand(base, rest, skip, out)?;
        for d in subdirs(base, skip)? {
            expand(&d, comps, skip, out)?;
        }
        return Ok(());
    }
    if !has_meta(head) {
        return expand(&child(base, head), rest, skip, out);
    }
    let rd = match fs::read_dir(base) {
        Ok(r) => r,
        Err(e) if crate::exit::names_nothing(&e) => return Ok(()),
        Err(e) => return Err(format!("cannot read {}: {}", base.display(), e)),
    };
    let mut names: Vec<PathBuf> = Vec::new();
    for ent in rd {
        let ent = ent.map_err(|e| format!("cannot read entry in {}: {}", base.display(), e))?;
        match entry_path(base, &ent) {
            Some(p) => names.push(p),
            None if match_component(head, &name_bytes(&ent.file_name())) => {
                return Err(unspelled_entry(Reach::Glob, base, &ent.file_name()));
            }
            None => {}
        }
    }
    names.sort();
    for p in names {
        let name = match p.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };
        if match_component(head, name.as_bytes()) {
            expand(&p, rest, skip, out)?;
        }
    }
    Ok(())
}

// spec: context-kit/SPEC.md §check-memory-off — bash pathname expansion of one word, over
// entries of *any* kind rather than files only, existence-filtered: a metacharacter-free word
// expands to itself, so one filter covers that branch and the globbed one as `[[ -e ]]` did.
// spec: gate-sdk/SPEC.md §check-reads-couples — like `glob_files` it resolves corpus roots
// rather than reading a corpus, so directories opened while expanding are not noted to the
// recorder; the caller's own walk of each resolved root is what unit test A observes.
// spec: gate-sdk/SPEC.md §The crate's crosser — an entry a component matches whose name is not
// UTF-8 is refused, judged on its own bytes
pub fn glob_entries(pattern: &str) -> Result<Vec<String>, String> {
    expand_pattern(pattern, Mode::Strict)
}

// spec: gate-sdk/SPEC.md §The crate's crosser — soft sites answer none: a harness-owned directory,
// read by a readout that must never block, drops a name it cannot spell
pub fn glob_entries_soft(pattern: &str) -> Vec<String> {
    expand_pattern(pattern, Mode::Soft).unwrap_or_default()
}

// spec: gate-sdk/SPEC.md §Output contract — the soft walk with its failures kept: what names
// nothing is skipped, and what exists and cannot be listed or stat'd, a directory readable but not
// searchable included, is the walk's error
pub fn glob_entries_listed(pattern: &str) -> Result<Vec<String>, String> {
    expand_pattern(pattern, Mode::Listed)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Strict,
    Soft,
    Listed,
}

fn expand_pattern(pattern: &str, mode: Mode) -> Result<Vec<String>, String> {
    if pattern.is_empty() {
        return Ok(Vec::new());
    }
    if !has_meta(pattern) {
        return Ok(if Path::new(pattern).exists() {
            vec![pattern.to_string()]
        } else {
            Vec::new()
        });
    }
    let comps: Vec<&str> = pattern.split('/').filter(|c| !c.is_empty()).collect();
    let anchor = if pattern.starts_with('/') { "/" } else { "" };
    let mut out: Vec<String> = Vec::new();
    expand_entries(anchor, &comps, &mut out, mode)?;
    out.sort();
    Ok(out)
}

fn glob_join(prefix: &str, name: &str) -> String {
    match prefix {
        "" => name.to_string(),
        "/" => format!("/{}", name),
        p => format!("{}/{}", p, name),
    }
}

fn expand_entries(prefix: &str, comps: &[&str], out: &mut Vec<String>, mode: Mode) -> Result<(), String> {
    let Some((head, rest)) = comps.split_first() else {
        if prefix.is_empty() {
            return Ok(());
        }
        match fs::metadata(prefix) {
            Ok(_) => out.push(prefix.to_string()),
            Err(e) if mode == Mode::Listed && !crate::exit::names_nothing(&e) => {
                return Err(format!("cannot read {}: {}", prefix, e));
            }
            Err(_) => {}
        }
        return Ok(());
    };
    if !has_meta(head) {
        return expand_entries(&glob_join(prefix, head), rest, out, mode);
    }
    let dir = if prefix.is_empty() { "." } else { prefix };
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if mode == Mode::Listed && !crate::exit::names_nothing(&e) => {
            return Err(format!("cannot read {}: {}", dir, e));
        }
        Err(_) => return Ok(()),
    };
    let mut names: Vec<String> = Vec::new();
    for ent in rd.flatten() {
        let name = ent.file_name();
        match name.to_str() {
            Some(n) => names.push(n.to_string()),
            None if mode == Mode::Strict && match_component(head, &name_bytes(&name)) => {
                return Err(unspelled_entry(Reach::Glob, Path::new(dir), &name));
            }
            None => {}
        }
    }
    names.sort();
    for n in names {
        if match_component(head, n.as_bytes()) {
            expand_entries(&glob_join(prefix, &n), rest, out, mode)?;
        }
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — bash's `[[ -r "$d" && -x "$d" ]]` on a
// directory, answered by attempting the open. It enumerates nothing into a corpus, so it is
// deliberately not noted to the recorder unit test A observes through.
pub fn dir_readable(p: &Path) -> bool {
    fs::read_dir(p).is_ok()
}

fn subdirs(base: &Path, skip: &Descent) -> Result<Vec<PathBuf>, String> {
    let rd = match fs::read_dir(base) {
        Ok(r) => r,
        Err(e) if crate::exit::names_nothing(&e) => return Ok(Vec::new()),
        Err(e) => return Err(format!("cannot read {}: {}", base.display(), e)),
    };
    let mut out = Vec::new();
    for ent in rd {
        let ent = ent.map_err(|e| format!("cannot read entry in {}: {}", base.display(), e))?;
        let Some(p) = entry_path(base, &ent) else {
            let name = ent.file_name();
            let descended = ent.file_type().is_ok_and(|t| t.is_dir()) && name_bytes(&name).first() != Some(&b'.');
            if descended {
                return Err(unspelled_entry(Reach::Glob, base, &name));
            }
            continue;
        };
        if p.file_name().and_then(|n| n.to_str()).is_some_and(skip.name) {
            continue;
        }
        let meta = fs::symlink_metadata(&p).map_err(|e| format!("cannot stat {}: {}", p.display(), e))?;
        if meta.is_dir() && !skip.scratch(&p) {
            let hidden = p
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with('.'))
                .unwrap_or(false);
            if !hidden {
                out.push(p);
            }
        }
    }
    out.sort();
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the recorder unit test A observes through.
// Test-scoped deliberately: a production recorder would be state with no reader.
#[cfg(test)]
pub mod recorder {
    use std::cell::RefCell;

    thread_local! {
        static OBSERVED: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
        static PRUNED: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    }

    pub fn start() {
        OBSERVED.with(|o| *o.borrow_mut() = Some(Vec::new()));
        PRUNED.with(|o| *o.borrow_mut() = Some(Vec::new()));
    }

    pub fn stop() -> Vec<String> {
        OBSERVED.with(|o| o.borrow_mut().take()).unwrap_or_default()
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — the prune set a walk was invoked with, recorded
    // beside the root because a *declared* prune narrows the coverage demand: its failure direction
    // is silent under-demand, so assertion A holds the declaration to this observation
    pub fn stop_prunes() -> Vec<String> {
        PRUNED.with(|o| o.borrow_mut().take()).unwrap_or_default()
    }

    pub fn note(root: &str) {
        OBSERVED.with(|o| {
            if let Some(v) = o.borrow_mut().as_mut() {
                if !v.iter().any(|e| e == root) {
                    v.push(root.to_string());
                }
            }
        });
    }

    pub fn note_prune(root: &str, globs: &[String]) {
        note(root);
        PRUNED.with(|o| {
            if let Some(v) = o.borrow_mut().as_mut() {
                for g in globs {
                    if !v.iter().any(|e| e == g) {
                        v.push(g.clone());
                    }
                }
            }
        });
    }
}

// spec: gate-sdk/SPEC.md §check-reads-couples — unit test A's case-dir lookup lives here
// rather than beside the registry so that the directory scan it needs obeys test B instead
// of being excused from it.
#[cfg(test)]
pub fn fixture_case_dirs(gate: &str) -> Vec<PathBuf> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let rd = fs::read_dir(&repo)
        .unwrap_or_else(|e| panic!("cannot read repo root {}: {}", repo.display(), e));
    let mut kits: Vec<PathBuf> = Vec::new();
    for ent in rd {
        kits.push(ent.expect("cannot read a repo-root entry").path());
    }
    kits.sort();
    let mut out = Vec::new();
    for kit in kits {
        for case in ["good", "bad"] {
            let d = kit.join("gate-tests").join(gate).join(case);
            if d.is_dir() {
                out.push(d);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §install-hooks — the pair is taken in either spelling wherever it
    // stands, the rest kept in order, and a missing operand or a second pair refuses
    #[test]
    fn the_project_pair_is_taken_once_in_either_spelling() {
        let argv = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(take_project_pair(&argv(&["--force"])), Ok((None, argv(&["--force"]))));
        for pair in [argv(&["--project", "/p"]), argv(&["--project=/p"])] {
            let mut args = argv(&["--force"]);
            args.extend(pair);
            assert_eq!(take_project_pair(&args), Ok((Some("/p".to_string()), argv(&["--force"]))), "{:?}", args);
        }
        for shape in [
            vec!["--project"],
            vec!["--project="],
            vec!["--project", "--force"],
            vec!["--project", "/p", "--project", "/q"],
            vec!["--project=/p", "--project", "/q"],
        ] {
            let said = take_project_pair(&argv(&shape)).expect_err("a malformed pair must refuse");
            assert!(said.starts_with(PROJECT_FLAG), "{:?}: {}", shape, said);
        }
        for (arg, is) in [("--project", true), ("--project=/p", true), ("--projects", false), ("project", false)] {
            assert_eq!(is_project_flag(arg), is, "{}", arg);
        }
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the first set source wins, in the order
    // token, knob, marker; with none the root stays the toplevel's
    #[test]
    fn the_designation_takes_the_token_then_the_knob_then_the_marker() {
        let d = crate::scratch::temp(format!("walk-designation-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for sub in ["t", "e", "m"] {
            std::fs::create_dir_all(d.join(sub)).expect("scratch");
        }
        let at = |s: &str| normalize_abs(&d.join(s).display().to_string());
        let marker = || Some((at("m"), "/git/gate-project".to_string()));
        assert_eq!(designated(Some((at("t"), ProjectSource::Token)), Some(at("e")), marker()), Ok(Some((at("t"), ProjectSource::Token))));
        assert_eq!(designated(None, Some(at("e")), marker()), Ok(Some((at("e"), ProjectSource::Env))));
        assert_eq!(
            designated(None, None, marker()),
            Ok(Some((at("m"), ProjectSource::Marker("/git/gate-project".to_string()))))
        );
        assert_eq!(designated(None, None, None), Ok(None));
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a designated value naming no existing
    // absolute directory refuses, naming the token, the knob or the marker file that set it
    #[test]
    fn a_designation_naming_no_directory_refuses_naming_its_source() {
        let d = crate::scratch::temp(format!("walk-designation-refusal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        std::fs::write(d.join("file"), "x\n").expect("scratch file");
        let at = |s: &str| normalize_abs(&d.join(s).display().to_string());
        for (value, kind) in [("relative/dir".to_string(), "relative"), (at("gone"), "missing"), (at("file"), "a file"), (String::new(), "empty")] {
            let by_token = designated(Some((value.clone(), ProjectSource::Token)), None, None).expect_err(kind);
            assert!(by_token.starts_with(PROJECT_FLAG), "{}: {}", kind, by_token);
            let by_env = designated(None, Some(value.clone()), None).expect_err(kind);
            assert!(by_env.starts_with(PROJECT_VAR), "{}: {}", kind, by_env);
            let by_marker = designated(None, None, Some((value.clone(), "/g/gate-project".to_string()))).expect_err(kind);
            assert!(by_marker.contains("/g/gate-project"), "{}: {}", kind, by_marker);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the marker is one line in the common git directory,
    // absent outside a repository or where no marker was written
    #[test]
    fn the_marker_is_read_from_the_common_git_directory() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        let d = crate::scratch::temp(format!("walk-marker-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("repo/sub")).expect("scratch");
        let repo = normalize_abs(&d.join("repo").display().to_string());
        assert_eq!(marker_in(&repo), Ok(None), "outside a repository");
        crate::proc::run(&programs::GIT, &["init", "-q", &repo]).expect("git init").stdout().expect("git init succeeds");
        assert_eq!(marker_in(&repo), Ok(None), "a repository with no marker");
        let path = marker_path(&repo).expect("a marker path inside a repository");
        assert!(path.ends_with(&format!(".git/{}", PROJECT_MARKER)), "{}", path);
        assert!(!path.starts_with(r"\\?\"), "a verbatim path takes no '/' after its prefix: {}", path);
        std::fs::write(&path, "/the/project\n").expect("marker");
        let sub = normalize_abs(&d.join("repo/sub").display().to_string());
        assert_eq!(marker_in(&sub), Ok(Some(("/the/project".to_string(), path.clone()))));
        if let Some(v) = inherited {
            env.set("GIT_DIR", &v);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — each layout resolver answers its value as
    // given with no designation, and under one the same value against the designated directory
    #[test]
    fn each_layout_resolver_answers_the_designated_root() {
        let env = crate::knobenv::lock();
        const HELD: [&str; 7] = [
            PROJECT_VAR,
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_ROOT",
            "GATE_SDK_WORKFLOW_DIR",
            "GATE_SDK_TMP_DIR",
            "GATE_SDK_TESTS_DIR",
            "GATE_SDK_KIT_DIRS",
        ];
        let inherited: Vec<(&str, Option<String>)> = HELD.iter().map(|n| (*n, std::env::var(n).ok())).collect();
        for n in HELD {
            env.remove(n);
        }
        crate::knobs::reset(&env);
        let d = crate::scratch::temp(format!("walk-designated-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("gate-sdk/checks")).expect("scratch");
        let root = normalize_abs(&d.display().to_string());
        let read = || {
            [
                crate::knobs::gates_dir(),
                sdk_root(),
                knob_scalar("GATE_SDK_WORKFLOW_DIR").expect("workflow dir"),
                knob_scalar("GATE_SDK_TMP_DIR").expect("tmp dir"),
                knob_scalar("GATE_SDK_TESTS_DIR").expect("tests dir"),
            ]
        };
        let undesignated = read();
        assert_eq!(undesignated, ["scripts", "gate-sdk", ".workflow", ".tmp", "scripts/gate-tests"].map(String::from));
        assert_eq!(config_root(), Ok(None));
        env.set(PROJECT_VAR, &root);
        crate::knobs::reset(&env);
        let designated_reads = read();
        assert_eq!(designated_reads, undesignated.map(|v| format!("{}/{}", root, v)));
        assert!(kit_roots_abs().expect("kit roots").contains(&format!("{}/gate-sdk", root)));
        env.set("GATE_SDK_KIT_DIRS", "a b");
        crate::knobs::reset(&env);
        assert_eq!(knob_scalar("GATE_SDK_KIT_DIRS"), Ok(format!("{r}/a {r}/b", r = root)));
        env.set("GATE_SDK_GATES_DIR", "/elsewhere/gates");
        assert_eq!(crate::knobs::gates_dir(), "/elsewhere/gates", "an absolute value is the configuration's own");
        for (n, v) in inherited {
            match v {
                Some(v) => env.set(n, &v),
                None => env.remove(n),
            }
        }
        crate::knobs::reset(&env);
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: canon-kit/SPEC.md §check-provenance-seam — over names that are the files on disk, the
    // matcher answers as the walk does, and every spelling of one glob answers alike
    #[test]
    fn a_glob_over_the_listed_names_answers_as_the_walk_does() {
        let _knobs = crate::knobenv::lock();
        let here = cwd().expect("cwd");
        let names = ["src/gates/path_dialect.rs", "src/gates/prose_bounds.rs", "src/walk.rs"].map(String::from);
        let hits = |g: &str| glob_listed(&names, &[g.to_string()]).expect("matches");
        for g in ["src/*.rs", "src/**/p*.rs", "**/walk.rs", "src/walk.rs", "src/w?lk.rs", "src/walk.rs/**", "src/**", "src", "src/*/prose_bounds.rs"] {
            let walked: Vec<String> = glob_corpus(Path::new("."), &[g.to_string()])
                .expect("walks")
                .iter()
                .map(|p| p.display().to_string().trim_start_matches("./").to_string())
                .filter(|p| names.contains(p))
                .collect();
            assert_eq!(hits(g), walked, "{g}");
            assert_eq!(hits(&format!("./{g}")), walked, "./{g}");
            assert_eq!(hits(&format!("{here}/{g}")), walked, "absolute {g}");
            assert_eq!(hits(&format!("src/../{g}")), walked, "src/../{g}");
        }
        let hidden = [".dot/a.md".to_string(), "node_modules/a.md".to_string()];
        let reach = |g: &str| glob_listed(&hidden, &[g.to_string()]).expect("matches").len();
        assert_eq!((reach("**/a.md"), reach("*/a.md"), reach(".dot/*.md"), reach("node_modules/**/*.md")), (0, 1, 1, 1));
    }

    // spec: gate-sdk/SPEC.md §The test-code classifier — a directory glob matches a directory
    // component, any other glob the basename, and a `.rs` file's test module starts its test lines
    #[test]
    fn test_code_reads_the_path_then_a_rust_test_module() {
        let globs: Vec<String> = ["tests/", "*_test.*", "test_*"].iter().map(|g| g.to_string()).collect();
        assert_eq!(test_code("a/tests/b/x.sh", "", &globs), Some(1));
        assert_eq!(test_code("tests", "", &globs), None);
        assert_eq!(test_code("src/run_test.go", "", &globs), Some(1));
        assert_eq!(test_code("test_x.py", "", &globs), Some(1));
        assert_eq!(test_code("src/a.rs", "fn a() {}\n  #[cfg(test)]\nmod t {}\n", &globs), Some(2));
        assert_eq!(test_code("src/a.rs", "// a\n#![cfg(test)]\nfn t() {}\n", &globs), Some(1));
        assert_eq!(test_code("src/a.rs", "fn a() {}\nmod t {\n    #![cfg(test)]\n}\n", &globs), None, "a module's inner attribute is not the file's");
        assert_eq!(test_code("src/a.sh", "#[cfg(test)]\n", &globs), None);
        assert_eq!(test_code("tests/a.rs", "x\n", &[]), None);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a non-zero exit at a marked anchor is the
    // refused answer under every form, at an unmarked or missing one the absent answer
    #[test]
    fn a_repository_git_refuses_is_kept_apart_from_outside_a_work_tree() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        env.remove("GIT_CEILING_DIRECTORIES");
        let d = crate::scratch::temp(format!("walk-toplevel-refusal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let sub = d.join("sub");
        std::fs::create_dir_all(&sub).expect("scratch");
        let (top, at) = (normalize_abs(&d.display().to_string()), normalize_abs(&sub.display().to_string()));
        assert_eq!(toplevel_in_opt(&at), Ok(None), "an unmarked directory is outside a work tree");
        std::fs::write(d.join(".git"), format!("gitdir: {}\n", d.join("absent").display())).expect("write");
        let refused = toplevel_in_opt(&at).expect_err("a broken repository read as none");
        assert!(refused.contains(&format!("at {} though", at)), "{}", refused);
        assert!(refused.contains(".git marks a repository"), "{}", refused);
        assert_eq!(toplevel_in(&at), Err(refused.clone()), "the refusal is not folded into the absent sentence");
        assert_eq!(toplevel_in_opt(&format!("{}/missing", at)), Ok(None), "a -C anchor that is no directory");
        env.set("GIT_CEILING_DIRECTORIES", &top);
        assert_eq!(toplevel_in_opt(&at), Ok(None), "a ceiling git honours hides the mark");
        env.remove("GIT_CEILING_DIRECTORIES");
        std::fs::remove_file(d.join(".git")).expect("unmark");
        env.set("GIT_DIR", &d.join("absent").display().to_string());
        let named = toplevel_in_opt(&at).expect_err("a GIT_DIR naming nothing read as none");
        assert!(named.contains("marks a repository"), "{}", named);
        match inherited {
            Some(v) => env.set("GIT_DIR", &v),
            None => env.remove("GIT_DIR"),
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a directory git cannot enter may hold a repository,
    // so a denied lookup of its mark is no absence
    #[cfg(unix)]
    #[test]
    fn a_repository_root_git_cannot_enter_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        env.remove("GIT_CEILING_DIRECTORIES");
        let d = crate::scratch::temp(format!("walk-toplevel-sealed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sealed/.git")).expect("scratch");
        std::fs::create_dir_all(d.join("open")).expect("scratch");
        let at = |name: &str| normalize_abs(&d.join(name).display().to_string());
        let mode = |m| std::fs::set_permissions(d.join("sealed"), std::fs::Permissions::from_mode(m)).expect("chmod");
        mode(0o000);
        let privileged = std::fs::read_dir(d.join("sealed")).is_ok();
        let (sealed, mark, beside) = (toplevel_in_opt(&at("sealed")), git_mark(&at("sealed")), toplevel_in_opt(&at("open")));
        mode(0o755);
        if let Some(v) = inherited {
            env.set("GIT_DIR", &v);
        }
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(beside, Ok(None), "a readable directory beside it is outside a work tree");
        if privileged {
            eprintln!("SKIP: this user enters a 0000 directory, as root does");
            return;
        }
        assert!(sealed.expect_err("a sealed repository read as none").contains("marks a repository"));
        assert!(mark.is_some_and(|m| m.ends_with("sealed/.git")));
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — every spelling of a tracked path folds to the
    // one git prints, and one that climbs out stays as spelled
    #[test]
    fn a_path_is_folded_to_the_form_git_names_it_in() {
        let _env = crate::knobenv::lock();
        for spelled in ["Q.md", "./Q.md", "././Q.md", ".//Q.md", "x/../Q.md"] {
            assert_eq!(toplevel_relative(spelled), "Q.md", "{:?}", spelled);
        }
        for (spelled, folded) in [("docs//./Q.md", "docs/Q.md"), ("docs//", "docs/"), ("docs/.", "docs"), ("../Q.md", "../Q.md"), (".", "."), ("", "")] {
            assert_eq!(toplevel_relative(spelled), folded, "{:?}", spelled);
        }
        let top = toplevel().unwrap();
        let base = top.rsplit('/').next().unwrap();
        for tail in ["Q.md", "/Q.md", "./Q.md", "x/../Q.md", &format!("../{}/Q.md", base)] {
            let spelled = format!("{}/{}", top, tail);
            assert_eq!(toplevel_relative(&spelled), "Q.md", "{:?}", spelled);
        }
        let beside = format!("{}/../Q.md", top);
        assert_eq!(toplevel_relative(&beside), beside);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the mark ascends the physical path git
    // discovers through, so an anchor spelled through a symlink into a refused repository is refused
    #[cfg(unix)]
    #[test]
    fn an_anchor_spelled_through_a_symlink_finds_the_mark_git_discovers() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        env.remove("GIT_CEILING_DIRECTORIES");
        let d = crate::scratch::temp(format!("walk-toplevel-symlink-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (repo, outside) = (d.join("repo"), d.join("outside"));
        std::fs::create_dir_all(repo.join("sub")).expect("scratch");
        std::fs::create_dir_all(&outside).expect("scratch");
        std::fs::write(repo.join(".git"), format!("gitdir: {}\n", d.join("absent").display())).expect("write");
        let link = outside.join("link");
        std::os::unix::fs::symlink(repo.join("sub"), &link).expect("symlink");
        let at = normalize_abs(&link.display().to_string());
        let refused = toplevel_in_opt(&at).expect_err("a refused repository reached through a symlink read as none");
        assert!(refused.contains("marks a repository"), "{}", refused);
        env.set("GIT_CEILING_DIRECTORIES", &repo.display().to_string());
        assert_eq!(toplevel_in_opt(&at), Ok(None), "a ceiling at the physical repository hides its mark");
        env.remove("GIT_CEILING_DIRECTORIES");
        if let Some(v) = inherited {
            env.set("GIT_DIR", &v);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the anchor is resolved physically with no lexical
    // step first: a `..` after a symlink climbs the target's parent, and a POSIX name may carry `\`
    #[cfg(unix)]
    #[test]
    fn an_anchor_is_resolved_physically_before_the_mark_search() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        env.remove("GIT_CEILING_DIRECTORIES");
        let d = crate::scratch::temp(format!("walk-toplevel-physical-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (repo, outside) = (d.join("repo"), d.join("outside"));
        std::fs::create_dir_all(repo.join("sub")).expect("scratch");
        std::fs::create_dir_all(repo.join(r"a\b")).expect("scratch");
        std::fs::create_dir_all(&outside).expect("scratch");
        std::fs::write(repo.join(".git"), format!("gitdir: {}\n", d.join("absent").display())).expect("write");
        std::os::unix::fs::symlink(repo.join("sub"), outside.join("link")).expect("symlink");
        let up = format!("{}/link/..", outside.display());
        let refused = toplevel_in_opt(&up).expect_err("a symlink-then-`..` operand into a refused repository read as none");
        assert!(refused.contains(&format!("at {} though", up)), "{}", refused);
        assert!(refused.contains("marks a repository"), "{}", refused);
        let named = format!(r"{}/a\b", repo.display());
        let refused = toplevel_in_opt(&named).expect_err("a backslash-bearing name in a refused repository read as none");
        assert!(refused.contains("marks a repository"), "{}", refused);
        if let Some(v) = inherited {
            env.set("GIT_DIR", &v);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a joined path resolves as the filesystem
    // resolves it: `<symlink>/..` climbs the target's parent, the deepest existing prefix resolves
    // and a missing tail is kept unfolded
    #[cfg(unix)]
    #[test]
    fn a_joined_path_resolves_physically_past_a_link_and_keeps_a_missing_tail() {
        let d = crate::scratch::temp(format!("walk-physical-against-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (repo, outside) = (d.join("repo"), d.join("outside"));
        std::fs::create_dir_all(&repo).expect("scratch");
        std::fs::create_dir_all(outside.join("sub")).expect("scratch");
        std::fs::create_dir_all(outside.join("hooks")).expect("scratch");
        std::os::unix::fs::symlink(outside.join("sub"), repo.join("alias")).expect("symlink");
        let top = physical(&repo.display().to_string()).expect("resolves");
        let out = physical(&outside.display().to_string()).expect("resolves");
        let through = physical_against(&top, "alias/../hooks");
        let missing = physical_against(&top, "alias/../absent/../x");
        let rooted = physical_against("/elsewhere", &format!("{}/alias/../hooks", top));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(through, format!("{}/hooks", out));
        assert_eq!(rooted, format!("{}/hooks", out));
        assert_eq!(missing, format!("{}/absent/../x", out), "a missing segment was folded away");
        assert_eq!(abs_against(&top, "alias/../hooks"), format!("{}/hooks", top), "the lexical control");
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the strict form answers what `physical_against`
    // answers where the resolved prefix is UTF-8, and otherwise the resolved deepest existing
    // ancestor's own bytes
    #[cfg(target_os = "linux")]
    #[test]
    fn the_strict_form_answers_the_resolved_bytes_where_they_are_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let d = crate::scratch::temp(format!("walk-physical-strict-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let odd = d.join(std::ffi::OsStr::from_bytes(b"h\xffk"));
        std::fs::create_dir_all(&odd).expect("scratch");
        std::fs::create_dir_all(d.join("plain")).expect("scratch");
        std::os::unix::fs::symlink(&odd, d.join("link")).expect("symlink");
        let top = physical(&d.display().to_string()).expect("resolves");
        let plain = (physical_against_strict(&top, "plain/absent"), physical_against(&top, "plain/absent"));
        let through = physical_against_strict(&top, "link/absent");
        let resolved = resolve(&odd).expect("resolves");
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(plain.0, Ok(plain.1));
        assert_eq!(through, Err(resolved.clone()));
        assert!(resolved.as_os_str().as_bytes().ends_with(b"/h\xffk"), "{:?}", resolved);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the byte-keeping form answers the lossy form's
    // path where it is UTF-8, and the resolved bytes with the rest appended where they are not
    #[cfg(target_os = "linux")]
    #[test]
    fn the_path_form_keeps_the_resolved_bytes_and_appends_the_rest() {
        use std::os::unix::ffi::OsStrExt;
        let d = crate::scratch::temp(format!("walk-physical-path-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let odd = d.join(std::ffi::OsStr::from_bytes(b"h\xffk"));
        std::fs::create_dir_all(&odd).expect("scratch");
        std::fs::create_dir_all(d.join("plain")).expect("scratch");
        std::os::unix::fs::symlink(&odd, d.join("link")).expect("symlink");
        let top = physical(&d.display().to_string()).expect("resolves");
        let plain = (physical_against_path(&top, "plain/absent"), physical_against(&top, "plain/absent"));
        let (whole, under) = (physical_against_path(&top, "link"), physical_against_path(&top, "link/a/b"));
        let resolved = resolve(&odd).expect("resolves");
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(plain.0, PathBuf::from(plain.1));
        assert_eq!(whole, resolved);
        assert_eq!(under, resolved.join("a").join("b"));
    }

    fn git_init(dir: &Path) {
        let d = dir.display().to_string();
        let c = crate::proc::run(&programs::GIT, &["init", "-q", d.as_str()]).expect("git spawns");
        assert!(c.stdout().is_some(), "git init failed: {:?}", c.failure_report());
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a zero exit whose prefix crosses a `.git` entry
    // beneath the answered toplevel is refused: git skipped a repository it cannot read
    #[test]
    fn a_repository_git_skips_beneath_the_toplevel_is_refused() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        env.remove("GIT_CEILING_DIRECTORIES");
        let d = crate::scratch::temp(format!("walk-toplevel-nested-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (outer, inner) = (d.join("outer"), d.join("outer").join("inner"));
        std::fs::create_dir_all(inner.join("sub")).expect("scratch");
        git_init(&outer);
        let (top, at) = (normalize_abs(&outer.display().to_string()), normalize_abs(&inner.join("sub").display().to_string()));
        std::fs::create_dir_all(inner.join(".git")).expect("scratch");
        std::fs::write(inner.join(".git").join("HEAD"), "garbage\n").expect("write");
        let refused = toplevel_in_opt(&at).expect_err("a skipped broken repository read as the enclosing one");
        assert!(refused.contains("inner/.git marks a repository beneath it"), "{}", refused);
        assert!(refused.contains("--git-dir="), "{}", refused);
        assert_eq!(toplevel_in(&at), Err(refused.clone()), "the refusal is not folded into the absent sentence");
        std::fs::remove_file(inner.join(".git").join("HEAD")).expect("empty");
        let empty = toplevel_in_opt(&at).expect_err("an empty .git directory read as the enclosing repository");
        assert!(empty.contains("marks a repository beneath it"), "{}", empty);
        std::fs::remove_dir_all(inner.join(".git")).expect("unmark");
        git_init(&inner);
        let valid = toplevel_in_opt(&at);
        assert!(matches!(&valid, Ok(Some(t)) if t.ends_with("/inner")), "a valid inner repository answers itself: {:?}", valid);
        std::fs::remove_dir_all(inner.join(".git")).expect("unmark");
        std::fs::create_dir_all(inner.join(".git")).expect("scratch");
        std::fs::write(inner.join(".git").join("HEAD"), "garbage\n").expect("write");
        let at_top = toplevel_in_opt(&top);
        assert!(matches!(&at_top, Ok(Some(t)) if t.ends_with("/outer")), "the mark is not on the prefix: {:?}", at_top);
        env.set("GIT_DIR", &outer.join(".git").display().to_string());
        assert_eq!(nested_mark(None, &top, "inner/sub/", None), None, "under a GIT_DIR git discovers nothing");
        assert_eq!(toplevel_in_opt(&at), Err(refused), "a GIT_DIR naming the enclosing repository hid the skipped one");
        match inherited {
            Some(v) => env.set("GIT_DIR", &v),
            None => env.remove("GIT_DIR"),
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the third skipped shape, a `.git` symlink naming
    // nothing; Windows symlink creation needs a privilege a test cannot assume
    #[cfg(unix)]
    #[test]
    fn a_dangling_git_symlink_beneath_the_toplevel_is_refused() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        env.remove("GIT_CEILING_DIRECTORIES");
        let d = crate::scratch::temp(format!("walk-toplevel-dangling-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (outer, inner) = (d.join("outer"), d.join("outer").join("inner"));
        std::fs::create_dir_all(&inner).expect("scratch");
        git_init(&outer);
        std::os::unix::fs::symlink(d.join("absent"), inner.join(".git")).expect("symlink");
        let refused = toplevel_in_opt(&normalize_abs(&inner.display().to_string())).expect_err("a dangling .git symlink read as the enclosing repository");
        assert!(refused.contains("inner/.git marks a repository beneath it"), "{}", refused);
        if let Some(v) = inherited {
            env.set("GIT_DIR", &v);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a `GIT_WORK_TREE` above the repository git
    // selected puts that repository's `.git` on the prefix, a directory or a gitfile; it is no mark
    #[test]
    fn the_repository_git_selected_under_a_work_tree_above_it_is_not_refused() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        env.remove("GIT_CEILING_DIRECTORIES");
        let d = crate::scratch::temp(format!("walk-toplevel-worktree-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (outer, inner) = (d.join("outer"), d.join("outer").join("inner"));
        std::fs::create_dir_all(inner.join("sub")).expect("scratch");
        git_init(&inner);
        let at = normalize_abs(&inner.join("sub").display().to_string());
        env.set("GIT_WORK_TREE", &outer.display().to_string());
        let above = normalize_abs(&outer.display().to_string());
        let nested = || nested_mark(Some(&at), &above, "inner/sub/", None);
        assert_eq!(nested(), None, "the selected repository read as skipped");
        let own = toplevel_in_opt(&at);
        assert!(matches!(&own, Ok(Some(t)) if t.ends_with("/inner")), "a work tree exported for another repository was applied: {:?}", own);
        std::fs::create_dir_all(inner.join("sub").join(".git")).expect("scratch");
        assert!(nested().is_some_and(|m| m.ends_with("sub/.git")), "a broken repository nearer than the selected one read as none");
        std::fs::remove_dir_all(inner.join("sub").join(".git")).expect("unmark");
        std::fs::remove_dir_all(inner.join(".git")).expect("unmark");
        env.remove("GIT_WORK_TREE");
        let (sep, inner_s) = (d.join("sep").display().to_string(), inner.display().to_string());
        let c = crate::proc::run(&programs::GIT, &["init", "-q", "--separate-git-dir", sep.as_str(), inner_s.as_str()]).expect("git spawns");
        assert!(c.stdout().is_some(), "git init failed: {:?}", c.failure_report());
        env.set("GIT_WORK_TREE", &outer.display().to_string());
        assert_eq!(nested(), None, "a gitfile naming the selected repository read as skipped");
        env.remove("GIT_WORK_TREE");
        if let Some(v) = inherited {
            env.set("GIT_DIR", &v);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the gitfile read strips line endings alone, as
    // git and the shell twin do
    #[test]
    fn a_gitfile_target_keeps_every_trailing_byte_but_its_line_ending() {
        assert_eq!(gitfile_target("gitdir: ../s/.git\n"), Some("../s/.git"));
        assert_eq!(gitfile_target("gitdir: ../s/.git\r\n"), Some("../s/.git"));
        assert_eq!(gitfile_target("gitdir: ../s/.git\r\r\n"), Some("../s/.git"));
        assert_eq!(gitfile_target("gitdir: ../s/.git \n"), Some("../s/.git "));
        assert_eq!(gitfile_target("gitdir: ../s/.git\t"), Some("../s/.git\t"));
        assert_eq!(gitfile_target("gitdir:../s/.git\n"), None);
        assert_eq!(gitfile_target(""), None);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the answer splits as git delimits it, so a
    // newline in a prefix component stays in the prefix
    #[test]
    fn the_answer_splits_at_the_toplevels_newline_and_the_prefixs_terminator() {
        assert_eq!(split_answer("/r\na\nb/c/\n"), ("/r", "a\nb/c/"));
        assert_eq!(split_answer("/r\n\n"), ("/r", ""));
        assert_eq!(split_answer("C:/r\r\nsub/\r\n"), ("C:/r\r", "sub/"));
        assert_eq!(split_answer("/r"), ("/r", ""));
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a skipped mark beneath a newline-bearing
    // component is found; Windows admits no newline in a name
    #[cfg(unix)]
    #[test]
    fn a_skipped_mark_beneath_a_newline_bearing_component_is_refused() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        env.remove("GIT_CEILING_DIRECTORIES");
        let d = crate::scratch::temp(format!("walk-toplevel-newline-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (outer, inner) = (d.join("outer"), d.join("outer").join("a\nb"));
        std::fs::create_dir_all(inner.join(".git")).expect("scratch");
        std::fs::create_dir_all(inner.join("sub")).expect("scratch");
        git_init(&outer);
        let at = normalize_abs(&inner.join("sub").display().to_string());
        let refused = toplevel_in_opt(&at).expect_err("a mark beneath a newline-bearing component read as the enclosing repository");
        assert!(refused.contains("a\nb/.git marks a repository beneath it"), "{}", refused);
        if let Some(v) = inherited {
            env.set("GIT_DIR", &v);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — under the locators a hook inherits, a child aimed
    // at another repository reads that one, and one aimed at theirs keeps the index they name
    #[test]
    fn a_git_child_aimed_at_another_repository_sheds_the_exported_locators() {
        let env = crate::knobenv::lock();
        let inherited: Vec<(&str, Option<String>)> = crate::proc::GIT_REPO_LOCATORS.iter().map(|n| (*n, std::env::var(n).ok())).collect();
        for n in crate::proc::GIT_REPO_LOCATORS {
            env.remove(n);
        }
        let d = crate::scratch::temp(format!("walk-aimed-elsewhere-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (ours, theirs) = (d.join("ours"), d.join("theirs"));
        for (dir, name) in [(&ours, "ours.txt"), (&theirs, "theirs.txt")] {
            std::fs::create_dir_all(dir.join("sub")).expect("scratch");
            git_init(dir);
            std::fs::write(dir.join(name), "x\n").expect("write");
            crate::proc::run(&programs::GIT, &["-C", dir.to_str().expect("a UTF-8 scratch path"), "add", name]).expect("git add");
        }
        let at = |p: &Path| normalize_abs(&p.display().to_string());
        let listed = |p: &Path| crate::listing::tracked_files(Some(&at(p)), &[":/"]).expect("lists");
        let top_of = |p: &Path| toplevel_in_opt(&at(p)).expect("answers").map(|t| canonicalize(t).expect("exists"));
        let (their_top, here) = (canonicalize(at(&theirs)), Path::new("."));
        assert!(!another_repository(&theirs), "no locator is exported");
        env.set("GIT_INDEX_FILE", &at(&ours.join(".git/index")));
        assert!(another_repository(&theirs) && !another_repository(here));
        assert_eq!(listed(&theirs), ["theirs.txt"], "an exported index reached another repository");
        env.set("GIT_DIR", &at(&ours.join(".git")));
        env.set("GIT_WORK_TREE", &at(&ours));
        assert!(another_repository(&theirs.join("sub")) && !another_repository(&ours.join("sub")) && !another_repository(here));
        assert_eq!((listed(&theirs), listed(&ours)), (vec!["theirs.txt".to_string()], vec!["ours.txt".to_string()]));
        assert_eq!(top_of(&theirs.join("sub")), their_top, "an exported GIT_DIR answered another repository's toplevel");
        let own = crate::proc::run_with_env(&programs::GIT, &["-C", &at(&theirs), "ls-files", "-z"], &[("GIT_INDEX_FILE".to_string(), at(&ours.join(".git/index")))]);
        assert_eq!(own.expect("git runs").stdout(), Some(&b"ours.txt\0"[..]), "a caller's own locator still wins");
        assert!(!another_repository(&d.join("missing")), "a directory nothing marks keeps the environment");
        for (n, v) in inherited {
            match v {
                Some(v) => env.set(n, &v),
                None => env.remove(n),
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a repository started under the locators a hook
    // inherits, by `init` or by `clone`, is its own, and the exported one is unmoved
    #[test]
    fn a_repository_started_under_the_exported_locators_is_its_own() {
        let env = crate::knobenv::lock();
        let inherited: Vec<(&str, Option<String>)> = crate::proc::GIT_REPO_LOCATORS.iter().map(|n| (*n, std::env::var(n).ok())).collect();
        for n in crate::proc::GIT_REPO_LOCATORS {
            env.remove(n);
        }
        let d = crate::scratch::temp(format!("walk-started-elsewhere-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let ours = d.join("ours");
        std::fs::create_dir_all(&ours).expect("scratch");
        git_init(&ours);
        let at = |p: &Path| normalize_abs(&p.display().to_string());
        let config = || std::fs::read(ours.join(".git/config")).expect("a config");
        let before = config();
        env.set("GIT_DIR", &at(&ours.join(".git")));
        env.set("GIT_WORK_TREE", &at(&ours));
        env.set("GIT_INDEX_FILE", &at(&ours.join(".git/index")));
        let made = |name: &str| at(&d.join(name));
        std::fs::create_dir_all(made("aimed")).expect("scratch");
        for argv in [
            vec!["-C", &made("aimed"), "-c", "init.defaultBranch=main", "init", "-q"],
            vec!["init", "-q", "--bare", &made("bare")],
            vec!["clone", "-q", "--no-checkout", &at(&ours), &made("cloned")],
        ] {
            let done = crate::proc::run_merged(&programs::GIT, &argv).expect("git runs");
            assert_eq!(done.reported_code(), 0, "{:?}: {}", argv, String::from_utf8_lossy(done.output()));
        }
        for config in ["aimed/.git/config", "bare/config", "cloned/.git/config"] {
            assert!(d.join(config).is_file(), "{} was not made", config);
        }
        assert_eq!(config(), before, "starting a repository wrote the exported one");
        for n in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
            env.remove(n);
        }
        let git = |dir: &str, args: &[&str]| {
            let argv: Vec<&str> = ["-C", dir].iter().chain(args).copied().collect();
            let done = crate::proc::run_merged(&programs::GIT, &argv).expect("git runs");
            assert_eq!(done.reported_code(), 0, "{:?}: {}", argv, String::from_utf8_lossy(done.output()));
            String::from_utf8_lossy(done.output()).into_owned()
        };
        env.set("GIT_CONFIG", &at(&ours.join(".git/config")));
        git(&made("aimed"), &["config", "probe.key", "v"]);
        env.remove("GIT_CONFIG");
        assert_eq!(config(), before, "a scratch's git config wrote the exported file");
        assert_eq!(git(&made("aimed"), &["config", "--local", "--get", "probe.key"]), "v\n");
        for dir in [at(&ours), made("aimed")] {
            std::fs::write(Path::new(&dir).join("same.txt"), "same\n").expect("write");
        }
        git(&at(&ours), &["add", "same.txt"]);
        env.set("GIT_ALTERNATE_OBJECT_DIRECTORIES", &at(&ours.join(".git/objects")));
        git(&made("aimed"), &["add", "same.txt"]);
        env.remove("GIT_ALTERNATE_OBJECT_DIRECTORIES");
        assert!(git(&made("aimed"), &["count-objects"]).starts_with("1 "), "a scratch borrowed the exported store's object");
        for (n, v) in inherited {
            match v {
                Some(v) => env.set(n, &v),
                None => env.remove(n),
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — git ignores a relative ceiling entry, so the
    // mark's ascent passes it
    #[test]
    fn a_relative_ceiling_entry_stops_no_ascent() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        let d = crate::scratch::temp(format!("walk-toplevel-ceiling-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let sub = d.join("sub");
        std::fs::create_dir_all(&sub).expect("scratch");
        std::fs::write(d.join(".git"), format!("gitdir: {}\n", d.join("absent").display())).expect("write");
        let (top, at) = (normalize_abs(&d.display().to_string()), normalize_abs(&sub.display().to_string()));
        let rel = relative_to(&cwd().expect("cwd"), &top);
        if path_root(&rel).is_none() {
            env.set("GIT_CEILING_DIRECTORIES", &rel);
            let refused = toplevel_in_opt(&at).expect_err("a relative ceiling git ignores hid the mark");
            assert!(refused.contains("marks a repository"), "{}", refused);
        }
        env.set("GIT_CEILING_DIRECTORIES", &top);
        assert_eq!(toplevel_in_opt(&at), Ok(None), "an absolute ceiling still hides the mark");
        env.remove("GIT_CEILING_DIRECTORIES");
        if let Some(v) = inherited {
            env.set("GIT_DIR", &v);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — linked only when the two dirs differ and the
    // common dir's leaf is `.git`; a bare repository's worktree and the main checkout itself are not
    #[test]
    fn a_main_checkout_is_named_only_from_a_linked_worktree() {
        assert_eq!(linked_main("/r/.git/worktrees/w", "/r/.git").as_deref(), Some("/r"));
        assert_eq!(linked_main("/r/.git/worktrees/w/", "/r/.git/").as_deref(), Some("/r"));
        assert_eq!(linked_main(r"C:\r\.git\worktrees\w", r"C:\r\.git").as_deref(), Some("C:/r"));
        assert_eq!(linked_main("/r/.git", "/r/.git"), None);
        assert_eq!(linked_main("/r.git/worktrees/w", "/r.git"), None);
        assert_eq!(linked_main("/.git/worktrees/w", "/.git"), None);
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — the main working tree for each layout
    // git records one in: a plain repository, a separated git dir and a submodule, each read from a
    // subdirectory of its main checkout; the linked-worktree cases are the gate-tests suite's
    #[test]
    fn the_main_working_tree_is_read_from_git_for_every_layout() {
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-main-tree-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("scratch");
        let root = normalize_abs(&canonicalize(&base).expect("the scratch resolves"));
        let at = |p: &str| format!("{}/{}", root, p);
        let git = |args: &[&str]| {
            let mut a = vec!["-c", "user.email=t@example.invalid", "-c", "user.name=t", "-c", "protocol.file.allow=always"];
            a.extend_from_slice(args);
            let c = crate::proc::run(&programs::GIT, &a).expect("git spawns");
            assert_eq!(c.code(), Some(0), "git {:?}", args);
        };
        let seed = |dir: &str| {
            std::fs::create_dir_all(format!("{}/task", dir)).expect("a subdirectory");
            std::fs::write(format!("{}/a", dir), "a\n").expect("a file");
            git(&["-C", dir, "add", "-A"]);
            git(&["-C", dir, "commit", "-qm", "seed"]);
        };
        let (main, sep, sub) = (at("main"), at("sep"), at("main/sub"));
        git(&["init", "-q", &main]);
        seed(&main);
        git(&["init", "-q", "--separate-git-dir", &at("sep.git"), &sep]);
        seed(&sep);
        git(&["-C", &main, "submodule", "add", "-q", &sep, "sub"]);
        std::fs::create_dir_all(format!("{}/task", sub)).expect("a submodule subdirectory");
        let tree = |d: &str| main_working_tree_in(d);
        assert_eq!(tree(&format!("{}/task", main)), Some(main.clone()));
        assert_eq!(tree(&format!("{}/task", sep)), Some(sep.clone()));
        assert_eq!(tree(&format!("{}/task", sub)), Some(sub.clone()));
        assert_eq!(tree(&root), None, "outside any repository");
        let _ = std::fs::remove_dir_all(&base);
    }

    // spec: evidence-kit/SPEC.md §The producer-liveness lock — the drive-letter spelling, on both hosts
    #[test]
    fn an_msys_drive_is_read_on_a_windows_host_alone() {
        for (p, on_windows) in [
            ("/c/w/a", "c:/w/a"),
            ("/D/", "D:/"),
            ("/c", "c:/"),
            ("/C", "C:/"),
            ("/cc", "/cc"),
            ("/cc/w", "/cc/w"),
            ("/1", "/1"),
            ("/", "/"),
            ("C:/w", "C:/w"),
            ("//c", "//c"),
            ("//c/w", "//c/w"),
            ("c", "c"),
            ("c/w", "c/w"),
            ("", ""),
        ] {
            assert_eq!(msys_drive(p, true), on_windows);
            assert_eq!(msys_drive(p, false), p);
        }
    }

    #[test]
    fn a_drive_is_read_off_the_folded_word_on_a_windows_host_alone() {
        for (dir, word, on_windows, elsewhere) in [
            ("C:/w", "/c", "c:/", "/c"),
            ("C:/w", "/C/.", "C:/", "/C"),
            ("C:/w", "/./c/*", "c:/*", "/c/*"),
            ("C:/w", "/c/../d/a", "d:/a", "/d/a"),
            ("/", "c", "c:/", "/c"),
            ("C:/w", "/cc", "/cc", "/cc"),
        ] {
            assert_eq!(shell_word_at(Some(dir), word, true, None).as_deref(), Some(on_windows), "{word}");
            assert_eq!(shell_word_at(Some(dir), word, false, None).as_deref(), Some(elsewhere), "{word}");
        }
        assert_eq!(shell_word_at(Some("c:/"), "a", true, None).as_deref(), Some("c:/a"));
        assert_eq!(shell_word_at(Some("C:/w"), r"\c\a", true, None).as_deref(), Some("/c/a"));
        assert_eq!(shell_word_at(None, "/c", true, None).as_deref(), Some("c:/"));
        assert_eq!(shell_word_at(None, "c", true, None), None);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — `/tmp` read where Git Bash mounts it, off the folded
    // word and on a component boundary, by no host but Windows and by no shell that names no mount; the
    // temp directory is a path like any other, so one on a foreign share is none
    #[test]
    fn the_shell_s_tmp_is_read_where_the_host_keeps_it() {
        let temp = r"D:\t\Temp\";
        for (dir, word, on_windows) in [
            ("C:/w", "/tmp", "D:/t/Temp"),
            ("C:/w", "/tmp/", "D:/t/Temp"),
            ("C:/w", "/tmp/a/b.md", "D:/t/Temp/a/b.md"),
            ("C:/w", "/TMP/a", "D:/t/Temp/a"),
            ("C:/w", "/./usr/../tmp/a/*", "D:/t/Temp/a/*"),
            ("C:/w", "///tmp/a", "D:/t/Temp/a"),
            ("/", "tmp/a", "D:/t/Temp/a"),
            ("C:/w", "/tmp/../c/a", "c:/a"),
            ("C:/w", "/tmp/../ab", "/ab"),
            ("C:/w", "/tmpx/a", "/tmpx/a"),
            ("C:/w", "/opt/tmp/a", "/opt/tmp/a"),
            ("C:/w", "/w/tmp/a", "w:/tmp/a"),
            ("C:/w", "tmp/a", "C:/w/tmp/a"),
            ("C:/w", "C:/tmp/a", "C:/tmp/a"),
            ("C:/w", r"\tmp\a", "/tmp/a"),
            ("C:/w", "//tmp/a/b", ""),
        ] {
            let read = shell_word_at(Some(dir), word, true, Some(temp));
            assert_eq!(read.unwrap_or_default(), on_windows, "{word} from {dir}");
        }
        assert_eq!(shell_word_at(Some("C:/w"), "/tmp/a", true, None).as_deref(), Some("/tmp/a"));
        assert_eq!(shell_word_at(Some("/w"), "/tmp/a", false, Some(temp)).as_deref(), Some("/tmp/a"));
        assert_eq!(shell_word_at(None, "/tmp/a", true, Some("D:/t")).as_deref(), Some("D:/t/a"));
        assert_eq!(shell_word_at(Some("C:/w"), "/tmp/a", true, Some(r"\\srv\x\t")), None);
        assert_eq!(shell_word_at(Some("//srv/x"), "/tmp/a", true, Some(r"\\srv\x\t")).as_deref(), Some("//srv/x/t/a"));
    }

    // spec: guard-kit/SPEC.md §The prior-art advisory — the three answers of the share test
    #[test]
    fn a_word_is_on_no_share_or_the_directory_s_own_or_another() {
        let on = |dir, word, windows| share_word(Some(dir), word, windows);
        assert_eq!(on("C:/w", "C:/a", true), Some(None));
        assert_eq!(on("//srv/x/w", "//srv/x/a", true), Some(Some("//srv/x/a".into())));
        assert_eq!(on("C:/w", "//srv/x/a", true), None);
        assert_eq!(on("//srv/x/w", "//srv/y/a", true), None);
        assert_eq!(on("/w", "//srv/x/a", false), Some(None));
        assert_eq!(share_word(None, "a", true), None);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a share is read where the directory stands on it, however
    // either is spelled, with no `..` climbing above it, and any other share is no path; two slashes name a
    // path like any other elsewhere
    #[test]
    fn a_share_is_read_on_the_directory_s_own_share_alone() {
        for (dir, word, on_windows) in [
            ("C:/w", "//srv/x/a", None),
            ("C:/w", r"\\srv\x\a", None),
            ("C:/w", r"FileSystem::\\srv\x\a", None),
            ("C:/w", r"Microsoft.PowerShell.Core\FileSystem::\\srv\x", None),
            ("C:/w", r"\\?\UNC\srv\x\a", None),
            ("C:/w", r"\\?\C:\w\a", None),
            ("C:/w", "//srv/*", None),
            ("C:/w", "//srv", Some("/srv")),
            ("C:/w", "///c/a", Some("c:/a")),
            ("C:/w", r"filesystem::D:\a", Some("D:/a")),
            ("//srv/x/w", "//srv/x/a", Some("//srv/x/a")),
            ("//srv/x/w", r"\\SRV\X\a", Some("//SRV/X/a")),
            ("//srv/x/w", "a", Some("//srv/x/w/a")),
            (r"\\srv\x\w", r"..\..\..\a", Some("//srv/x/a")),
            ("//srv/x/w", "//srv/y/a", None),
            ("//srv/x/w", "//other/x/a", None),
            ("//srv/x/w", "C:/a", Some("C:/a")),
        ] {
            assert_eq!(shell_word_at(Some(dir), word, true, None).as_deref(), on_windows, "{word} from {dir}");
        }
        assert_eq!(shell_word_at(None, "//srv/x/a", true, None), None);
        assert_eq!(shell_word_at(Some("/w"), "//srv/x/a", false, None).as_deref(), Some("/srv/x/a"));
        assert_eq!(shell_word_at(Some("//srv/x"), "a", false, None).as_deref(), Some("/srv/x/a"));
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the moves step on disk as git's do, so a `..`
    // after a symlink leaves the link's target; an empty move stays, and a missing step answers nothing
    #[cfg(unix)]
    #[test]
    fn a_work_tree_is_read_through_each_move_as_git_steps() {
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-work-tree-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for d in ["a/sub", "b/in"] {
            std::fs::create_dir_all(base.join(d)).expect("scratch");
        }
        let root = physical(&base.display().to_string()).expect("the scratch resolves");
        let at = |p: &str| format!("{}/{}", root, p);
        for d in ["a", "b"] {
            let c = crate::proc::run(&programs::GIT, &["init", "-q", &at(d)]).expect("git spawns");
            assert_eq!(c.code(), Some(0));
        }
        std::os::unix::fs::symlink(at("b/in"), at("a/link")).expect("a symlink");
        let top = |dir: &str, moves: &[&str]| work_tree_at(dir, moves).map(|w| w.top);
        assert_eq!(top(&at("a/sub"), &[]), Some(at("a")));
        assert_eq!(top(&at("a/sub"), &["..", "", "../b"]), Some(at("b")));
        assert_eq!(top(&at("a"), &["link/.."]), Some(at("b")), "`..` leaves the link's target");
        assert_eq!(top(&at("a"), &["link", ".."]), Some(at("b")));
        assert_eq!(top("a", &[&at("b")]), None, "an unrooted start");
        assert_eq!(top("", &[]), None);
        assert_eq!(top(&at("a"), &["absent", ".."]), None);
        assert_eq!(top(&at("a/.git"), &[]), None, "a git dir has no work tree");
        assert_eq!(top(&root, &[]), None, "outside any repository");
        let _ = std::fs::remove_dir_all(&base);
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — one scan root spelled four ways prunes the same
    // directories, and a directory whose name only opens with the root's is not under it
    #[test]
    fn a_root_prunes_alike_however_its_slashes_are_spelled() {
        let globs = ["docs/kits/*".to_string()];
        for root in ["sub", "sub/", "./sub//", "/r/sub/", ".", "./", "/"] {
            let under = |p: &str| dir_prune_matches(root, &Path::new(root).join(p), &globs);
            assert!(under("docs/kits/one"), "{} kept the mirror", root);
            assert!(!under("docs/kits") && !under("sub/docs/kits/one"), "{} pruned another", root);
        }
        assert!(!dir_prune_matches("sub/", Path::new("subdocs/kits/one"), &globs));
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a sweep is barred from each directory that
    // holds the project or is a checkout, and runs in one inside the tree or beside it
    #[test]
    fn a_sweep_is_barred_from_what_holds_the_project() {
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-sweep-bar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for d in ["p/sub", "p/state", "p/.tmp", "p/kept", "p/src/deep", "p/part/saved", "p/whole/saved", "p/.git/scratch", "beside", "other", "clone/.git", "broken/.git", "broken/scratch"] {
            std::fs::create_dir_all(base.join(d)).expect("scratch");
        }
        let root = physical(&base.display().to_string()).expect("the scratch resolves");
        let at = |p: &str| format!("{}/{}", root, p);
        let c = crate::proc::run(&programs::GIT, &["init", "-q", &at("p")]).expect("git spawns");
        assert_eq!(c.code(), Some(0));
        std::fs::write(at("other/.git"), "gitdir: elsewhere\n").expect("a .git file");
        for f in ["p/src/deep/main.rs", "p/part/saved/a.txt", "p/part/b.txt", "p/whole/saved/a.txt", "p/kept/.gitkeep", "p/kept/.gitignore"] {
            std::fs::write(at(f), "x").expect("a tracked file");
        }
        let c = crate::proc::run(&programs::GIT, &["-C", &at("p"), "add", "src", "kept", "part", "whole"]).expect("git spawns");
        assert_eq!(c.code(), Some(0));
        let files = ["state/STATE.txt", "QUEUE.md", ""];
        let leaves = Leaves { knob: "A_KEEP_LIST", path: &|f| f.starts_with("saved/") || PLACEHOLDERS.contains(&f) };
        let bar = |here: &str, dir: &str| sweep_root(&at(here), dir, &files, &leaves).err().map(|(why, help)| format!("{} — {}", why, help));
        for (here, dir, why) in [
            ("p", ".", "working directory"),
            ("p", "./", "working directory"),
            ("p", "sub/..", "working directory"),
            ("p", "..", "working directory"),
            ("p/sub", "..", "working directory"),
            ("p", "/", "working directory"),
            ("p", "state", "project file state/STATE.txt"),
            ("p", ".git", "this project's"),
            ("p", "../other", ".git entry"),
            ("p", "../clone", ".git entry"),
            ("p", "src", "holds deep/main.rs, a file git tracks"),
            ("p", "src/deep", "holds main.rs, a file git tracks"),
            ("p", "part", "holds b.txt, a file git tracks — take b.txt out of git, or spare its top-level name in A_KEEP_LIST"),
            ("p", "../broken/scratch", "git does not say what it tracks"),
        ] {
            let got = bar(here, dir).unwrap_or_default();
            assert!(got.contains(why), "{} from {}: {:?}", dir, here, got);
        }
        for (dir, root) in [
            (".tmp", Some("p/.tmp")),
            ("kept", Some("p/kept")),
            ("whole", Some("p/whole")),
            ("sub/../.tmp", Some("p/.tmp")),
            ("../beside", Some("beside")),
            (".git/scratch", Some("p/.git/scratch")),
            ("absent", None),
            (&at("beside"), Some("beside")),
        ] {
            assert_eq!(sweep_root(&at("p"), dir, &files, &leaves), Ok(root.map(|r| PathBuf::from(at(r)))), "{}", dir);
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(at("p"), at("link")).expect("a symlink");
            assert!(bar("p", "../link").is_some_and(|w| w.contains("working directory")));
            std::os::unix::fs::symlink(at("p/sub"), at("p/.tmp/link")).expect("a symlink");
            assert!(bar("p", ".tmp/link/..").is_some_and(|w| w.contains("working directory")));
            std::os::unix::fs::symlink(at("beside"), at("p/.tmp/out")).expect("a symlink");
            assert_eq!(sweep_root(&at("p"), ".tmp/out", &files, &leaves), Ok(Some(PathBuf::from(at("beside")))));
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    // spec: gate-sdk/SPEC.md §The workflow directory — only a relative value moves, and only from a
    // linked worktree
    #[test]
    fn a_capture_path_moves_only_when_relative_and_linked() {
        assert_eq!(capture_path_in(".workflow/x.log", Some("/r")), "/r/.workflow/x.log");
        assert_eq!(capture_path_in("./.metric/y.log", Some("C:/r")), "C:/r/.metric/y.log");
        assert_eq!(capture_path_in("/abs/x.log", Some("/r")), "/abs/x.log");
        assert_eq!(capture_path_in(".workflow/x.log", None), ".workflow/x.log");
        assert_eq!(capture_path_in("", Some("/r")), "");
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the self-ignore is written where absent and
    // an existing one is left byte-identical
    #[test]
    fn the_scratch_dir_ignores_itself_and_keeps_a_consumers_own_ignore() {
        let base = crate::scratch::temp(format!("walk-make-scratch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let fresh = base.join("fresh/deep");
        make_scratch(&fresh).expect("the scratch dir must be creatable");
        assert_eq!(std::fs::read_to_string(fresh.join(".gitignore")).expect("self-ignore"), "*\n");
        make_scratch(&fresh).expect("a second call must succeed");
        assert_eq!(std::fs::read_to_string(fresh.join(".gitignore")).expect("self-ignore"), "*\n");
        let owned = base.join("owned");
        std::fs::create_dir_all(&owned).expect("mk");
        std::fs::write(owned.join(".gitignore"), "!keep\n").expect("w");
        make_scratch(&owned).expect("an existing dir must be accepted");
        assert_eq!(std::fs::read_to_string(owned.join(".gitignore")).expect("own ignore"), "!keep\n");
        let tree = base.join("tree");
        std::fs::create_dir_all(tree.join(".git")).expect("mk");
        make_scratch(&tree).expect("a work tree's root must be accepted");
        assert!(!tree.join(".gitignore").exists(), "a work tree's root was made to ignore itself");
        let _ = std::fs::remove_dir_all(&base);
        let before = Path::new(".gitignore").exists();
        make_scratch("").expect("an empty spelling is accepted");
        make_scratch(".").expect("the working directory is accepted");
        assert_eq!(Path::new(".gitignore").exists(), before, "the working directory was told to ignore itself");
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the glob walk refuses a name with no UTF-8
    // spelling that a component matches or a `**` descends, and passes one it never reaches
    #[cfg(target_os = "linux")]
    #[test]
    fn the_glob_walk_refuses_a_name_it_reaches_that_is_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-glob-not-utf8-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let odd = |dir: &str, name: &[u8]| base.join(dir).join(std::ffi::OsStr::from_bytes(name));
        fs::create_dir_all(base.join("docs")).expect("scratch");
        fs::write(base.join("docs/a.md"), "x\n").expect("write");
        fs::write(odd("docs", b"h\xffk.md"), "x\n").expect("write");
        fs::create_dir_all(odd("deep", b"d\xfe")).expect("scratch");
        fs::write(odd("deep", b"d\xfe").join("x.md"), "x\n").expect("write");
        fs::create_dir_all(odd("hid", b".h\xfe")).expect("scratch");
        let run = |g: &str| glob_files(&base, &[g.to_string()]);
        let (matched, unmatched, descended, hidden) =
            (run("docs/*.md"), run("docs/a.*"), run("deep/**/*.md"), run("hid/**/*.md"));
        let _ = fs::remove_dir_all(&base);
        let refused = matched.expect_err("a matched name that is not UTF-8 refuses");
        assert!(refused.contains("/docs/h\\xffk.md'"), "{}", refused);
        assert_eq!(unmatched.expect("an unmatched name is never read"), vec![child(&base.join("docs"), "a.md")]);
        let refused = descended.expect_err("a descended directory that is not UTF-8 refuses");
        assert!(refused.contains("/deep/d\\xfe'"), "{}", refused);
        assert_eq!(hidden.expect("a hidden directory is never descended"), Vec::<PathBuf>::new());
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — a prune composed from the two name knobs and no path
    // value is the name set alone, whatever root it is composed over
    #[test]
    fn a_prune_composed_with_no_path_value_is_its_names_alone() {
        let _knobs = crate::knobenv::lock();
        let read = |k: &str| match k {
            PRUNE_DIRS_KNOB => Ok("alpha beta".to_string()),
            PRUNE_EXTRA_DIRS_KNOB => Ok("gamma".to_string()),
            _ => Ok(String::new()),
        };
        let (one, two) = (prune_from(read, "/one").expect("composes"), prune_from(read, "/two").expect("composes"));
        assert_eq!(one.names, vec!["alpha", "beta", "gamma"]);
        assert!(one.paths.is_empty() && two.paths.is_empty());
        for (root, p) in [("x", "alpha/f"), ("x", "gamma/f"), ("x", "delta/f"), ("y/z", "beta/inner")] {
            assert_eq!(one.pruned_under(root, p), two.pruned_under(root, p), "{} {}", root, p);
        }
        assert!(one.pruned_under("x", "gamma/f") && !one.pruned_under("x", "delta/f"));
    }

    // spec: gate-sdk/SPEC.md §Output contract — the glob walk reads a directory that names nothing, an
    // absent one or a path under a regular file, as no match on every platform
    #[test]
    fn the_glob_walk_reads_a_directory_that_names_nothing_as_no_match() {
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-glob-names-nothing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("scratch");
        fs::write(base.join("plain"), "x\n").expect("write");
        let run = |g: &str| glob_files(&base, &[g.to_string()]);
        let (absent, absent_descent, under_file, under_wildcard) =
            (run("absent/*.md"), run("absent/**/x.md"), run("plain/*.md"), run("*/*.md"));
        let _ = fs::remove_dir_all(&base);
        assert_eq!(absent.expect("an absent directory is no match"), Vec::<PathBuf>::new());
        assert_eq!(absent_descent.expect("an absent directory under a `**` is no match"), Vec::<PathBuf>::new());
        assert_eq!(under_file.expect("a path under a file is no match"), Vec::<PathBuf>::new());
        assert_eq!(under_wildcard.expect("a wildcard component over a regular file is no match"), Vec::<PathBuf>::new());
    }

    // spec: gate-sdk/SPEC.md §Output contract — the glob walk fails on a directory it cannot list, at
    // the component site and at the `**` descent alike
    #[cfg(unix)]
    #[test]
    fn the_glob_walk_fails_on_a_directory_it_cannot_list() {
        use std::os::unix::fs::PermissionsExt;
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-glob-unlistable-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let locked = base.join("locked");
        fs::create_dir_all(locked.join("sub")).expect("scratch");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("chmod");
        let privileged = fs::read_dir(&locked).is_ok();
        let run = |g: &str| glob_files(&base, &[g.to_string()]);
        let (component, descent) = (run("locked/*.md"), run("locked/**/x.md"));
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("chmod");
        let _ = fs::remove_dir_all(&base);
        if !privileged {
            let refused = component.expect_err("an unlistable directory under a component refuses");
            assert!(refused.contains("cannot read") && refused.contains("locked"), "{}", refused);
            let refused = descent.expect_err("an unlistable directory under a `**` refuses");
            assert!(refused.contains("cannot read") && refused.contains("locked"), "{}", refused);
        }
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the find walk refuses a name with no UTF-8
    // spelling that its filter selects or that it descends, and passes one its filter never selects
    #[cfg(target_os = "linux")]
    #[test]
    fn the_find_walk_refuses_a_name_it_selects_or_descends_that_is_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-find-not-utf8-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let odd = |dir: &str, name: &[u8]| base.join(dir).join(std::ffi::OsStr::from_bytes(name));
        for dir in ["files", "dirs"] {
            fs::create_dir_all(base.join(dir)).expect("scratch");
            fs::write(base.join(dir).join("a.md"), "x\n").expect("write");
        }
        fs::write(odd("files", b"h\xffk.md"), "x\n").expect("write");
        fs::write(odd("files", b"h\xffk.txt"), "x\n").expect("write");
        fs::create_dir_all(odd("dirs", b"d\xfe")).expect("scratch");
        let files = base.join("files");
        let (selected, by_ext, by_name, everything, descended) = (
            find_files(&files, &["md"]),
            find_files(&files, &["sh"]),
            find_named(&files, &["a.md"]),
            find_with_prune(&files, &|_| false),
            find_files(&base.join("dirs"), &["md"]),
        );
        let _ = fs::remove_dir_all(&base);
        let refused = selected.expect_err("a selected name that is not UTF-8 refuses");
        assert!(refused.contains("/files/h\\xffk.md'"), "{}", refused);
        assert_eq!(by_ext.expect("an unselected extension is never read"), Vec::<PathBuf>::new());
        assert_eq!(by_name.expect("an unselected name is never read"), vec![child(&files, "a.md")]);
        assert!(everything.is_err(), "a walk selecting every file reads each name");
        let refused = descended.expect_err("a descended directory that is not UTF-8 refuses");
        assert!(refused.contains("/dirs/d\\xfe'"), "{}", refused);
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the entry expansion refuses a name with no UTF-8
    // spelling that a component matches, and its soft form drops it
    #[cfg(target_os = "linux")]
    #[test]
    fn the_entry_expansion_refuses_a_matched_name_that_is_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let base = crate::scratch::temp(format!("walk-entries-not-utf8-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("scratch");
        fs::write(base.join("a.run"), "x\n").expect("write");
        fs::write(base.join(std::ffi::OsStr::from_bytes(b"h\xffk.run")), "x\n").expect("write");
        let root = base.display().to_string();
        let pattern = |g: &str| format!("{}/{}", root, g);
        let (matched, unmatched, soft) = (
            glob_entries(&pattern("*.run")),
            glob_entries(&pattern("a.*")),
            glob_entries_soft(&pattern("*.run")),
        );
        let _ = fs::remove_dir_all(&base);
        let refused = matched.expect_err("a matched name that is not UTF-8 refuses");
        assert!(refused.contains("/h\\xffk.run'"), "{}", refused);
        assert_eq!(unmatched.expect("an unmatched name is never read"), vec![pattern("a.run")]);
        assert_eq!(soft, vec![pattern("a.run")]);
    }

    // spec: gate-sdk/SPEC.md §The port-candidate criteria — which globs expand from their own root,
    // on each host: a drive or a leading separator on Windows, a leading `/` on POSIX
    #[test]
    fn an_absolute_glob_names_its_own_root_on_each_host() {
        let posix = |g: &'static str| glob_root(g, false);
        let windows = |g: &'static str| glob_root(g, true);
        assert_eq!(posix("/srv/notes/**/*.md"), Some(("/".to_string(), vec!["srv", "notes", "**", "*.md"])));
        assert_eq!(posix("//srv/*.md"), Some(("/".to_string(), vec!["srv", "*.md"])));
        assert_eq!(posix("docs/*.md"), None);
        assert_eq!(posix("C:/docs/*.md"), None);
        assert_eq!(posix("\\docs\\*.md"), None);
        assert_eq!(windows("C:\\Users\\a/*.md"), Some(("C:/".to_string(), vec!["Users", "a", "*.md"])));
        assert_eq!(windows("/docs/*.md"), Some(("/".to_string(), vec!["docs", "*.md"])));
        assert_eq!(windows("\\\\host\\share\\*.md"), Some(("//".to_string(), vec!["host", "share", "*.md"])));
        assert_eq!(windows("docs\\*.md"), None);
    }

    // spec: gate-sdk/SPEC.md §The port-candidate criteria — an absolute glob reads files outside the
    // walk's root, its `**` bounded by the prune set, and a leading slash never names the walk's root
    #[test]
    fn an_absolute_glob_expands_from_its_own_root() {
        let _knobs = crate::knobenv::lock();
        let tag = format!("walk-abs-glob-{}", std::process::id());
        let (root, away) = (crate::scratch::temp(format!("{}-root", tag)), crate::scratch::temp(&tag));
        let _ = (fs::remove_dir_all(&root), fs::remove_dir_all(&away));
        for f in ["a.md", "deep/b.md", "skip/c.md", "deep/d.txt"] {
            let p = away.join(f);
            fs::create_dir_all(p.parent().expect("parent")).expect("scratch");
            fs::write(&p, "x\n").expect("write");
        }
        fs::create_dir_all(root.join(&tag)).expect("scratch");
        fs::write(root.join(&tag).join("e.md"), "x\n").expect("write");
        let at = normalize_abs(&away.display().to_string());
        let abs = format!("{}/**/*.md", away.display());
        let hits = glob_files_pruned(&root, &[abs], &Prune::names(vec!["skip".to_string()]));
        let slashed = glob_files(&root, &[format!("/{}/*.md", tag)]);
        let relative = glob_files(&root, &[format!("{}/*.md", tag)]);
        let _ = (fs::remove_dir_all(&root), fs::remove_dir_all(&away));
        let spelled = |v: Vec<PathBuf>| v.iter().map(|p| p.display().to_string()).collect::<Vec<_>>();
        assert_eq!(spelled(hits.expect("expands")), vec![format!("{}/a.md", at), format!("{}/deep/b.md", at)]);
        assert_eq!(slashed.expect("expands"), Vec::<PathBuf>::new());
        assert_eq!(relative.expect("expands"), vec![child(&child(&root, &tag), "e.md")]);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the tmp dir and the run-scratch dir are each
    // pruned by resolved path under an unpruned name: a namesake elsewhere is still walked, and a walk
    // rooted in either reads it
    #[test]
    fn a_walk_prunes_the_resolved_tmp_dir_by_path_and_not_by_name() {
        let env = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-tmp-prune-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for f in ["src/a.txt", "scratch/run/b.txt", "src/scratch/c.txt", "ram/run/d.txt", "src/ram/e.txt"] {
            let p = base.join(f);
            std::fs::create_dir_all(p.parent().expect("parent")).expect("mk");
            std::fs::write(&p, "x").expect("w");
        }
        env.set("GATE_SDK_TMP_DIR", &base.join("scratch").display().to_string());
        env.set("GATE_SDK_RUN_SCRATCH_DIR", &base.join("ram").display().to_string());
        let rel = |root: &Path| -> Vec<String> {
            find_with_prune(root, &|_| false)
                .expect("the walk must succeed")
                .iter()
                .map(|p| p.strip_prefix(root).expect("under root").display().to_string().replace('\\', "/"))
                .collect()
        };
        assert_eq!(rel(&base), vec!["src/a.txt", "src/ram/e.txt", "src/scratch/c.txt"]);
        assert_eq!(rel(&base.join("scratch")), vec!["run/b.txt"]);
        assert_eq!(rel(&base.join("ram")), vec!["run/d.txt"]);
        let indexed = find_link_entries_with_prune(&base, &|_| false).expect("the index walk must succeed");
        assert_eq!(indexed.len(), 5, "the index walk keeps scratch: {:?}", indexed);
        let globbed = |g: &str| -> Vec<String> {
            glob_files(&base, &[g.to_string()])
                .expect("the expansion must succeed")
                .iter()
                .map(|p| p.strip_prefix(&base).expect("under root").display().to_string().replace('\\', "/"))
                .collect()
        };
        assert_eq!(globbed("**/*.txt"), vec!["src/a.txt", "src/ram/e.txt", "src/scratch/c.txt"]);
        assert_eq!(globbed("scratch/**/*.txt"), vec!["scratch/run/b.txt"]);
        env.remove("GATE_SDK_TMP_DIR");
        env.remove("GATE_SDK_RUN_SCRATCH_DIR");
        let _ = std::fs::remove_dir_all(&base);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a run-scratch dir reached through a link, its
    // own or a parent's, is pruned where it lies, also from a root itself reached through one
    #[cfg(unix)]
    #[test]
    fn a_walk_prunes_the_directory_a_linked_run_scratch_dir_resolves_to() {
        use std::os::unix::fs::symlink;
        let env = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-run-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let tree = base.join("tree");
        for f in ["src/a.txt", "real/ram/run/b.txt", "src/ram/c.txt"] {
            let p = tree.join(f);
            std::fs::create_dir_all(p.parent().expect("parent")).expect("mk");
            std::fs::write(&p, "x").expect("w");
        }
        symlink(tree.join("real/ram"), base.join("own")).expect("link");
        symlink(tree.join("real"), base.join("parent")).expect("link");
        symlink(&tree, base.join("alias")).expect("link");
        env.set("GATE_SDK_TMP_DIR", &base.join("tmp").display().to_string());
        for (root, knob) in [("tree", "own"), ("tree", "parent/ram"), ("alias", "own"), ("tree", "alias/real/ram")] {
            env.set("GATE_SDK_RUN_SCRATCH_DIR", &base.join(knob).display().to_string());
            let root = base.join(root);
            let seen: Vec<String> = find_with_prune(&root, &|_| false)
                .expect("the walk must succeed")
                .iter()
                .map(|p| p.strip_prefix(&root).expect("under root").display().to_string())
                .collect();
            assert_eq!(seen, vec!["src/a.txt", "src/ram/c.txt"], "{} from {}", knob, root.display());
        }
        env.remove("GATE_SDK_TMP_DIR");
        env.remove("GATE_SDK_RUN_SCRATCH_DIR");
        let _ = std::fs::remove_dir_all(&base);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a tmp dir reached through a link, its own or
    // a parent's, is pruned where it lies, and one resolving to the walk's own root prunes nothing
    #[cfg(unix)]
    #[test]
    fn a_walk_prunes_the_directory_a_linked_tmp_dir_resolves_to() {
        use std::os::unix::fs::symlink;
        let env = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-tmp-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let tree = base.join("tree");
        for f in ["src/a.txt", "real/scratch/run/b.txt", "src/scratch/c.txt"] {
            let p = tree.join(f);
            std::fs::create_dir_all(p.parent().expect("parent")).expect("mk");
            std::fs::write(&p, "x").expect("w");
        }
        symlink(tree.join("real/scratch"), base.join("own")).expect("link");
        symlink(tree.join("real"), base.join("parent")).expect("link");
        symlink(&tree, base.join("alias")).expect("link");
        env.remove("GATE_SDK_RUN_SCRATCH_DIR");
        let outside = vec!["src/a.txt", "src/scratch/c.txt"];
        let all = vec!["real/scratch/run/b.txt", "src/a.txt", "src/scratch/c.txt"];
        for (root, knob, kept) in [
            ("tree", "own", &outside),
            ("tree", "parent/scratch", &outside),
            ("alias", "own", &outside),
            ("tree", "alias/real/scratch", &outside),
            ("tree", "alias", &all),
            ("tree/real/scratch", "own", &vec!["run/b.txt"]),
        ] {
            env.set("GATE_SDK_TMP_DIR", &base.join(knob).display().to_string());
            let root = base.join(root);
            let seen: Vec<String> = find_with_prune(&root, &|_| false)
                .expect("the walk must succeed")
                .iter()
                .map(|p| p.strip_prefix(&root).expect("under root").display().to_string())
                .collect();
            assert_eq!(&seen, kept, "{} from {}", knob, root.display());
        }
        env.remove("GATE_SDK_TMP_DIR");
        let _ = std::fs::remove_dir_all(&base);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the path half matches from the prune's root
    // on component boundaries, case-sensitive, a `./` lead stripped
    #[test]
    fn the_path_half_matches_on_component_boundaries() {
        let _knobs = crate::knobenv::lock();
        let words = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let prune = Prune::rooted("/repo", words(&["dist"]), &words(&["vendor/gate", "lib/"])).expect("valid paths");
        for p in ["vendor/gate/a.rs", "./vendor/gate/deep/b.rs", "lib/x.md", "dist/y.md", "src/dist/z.md", "/repo/vendor/gate/c"] {
            assert!(path_pruned(p, &prune), "{}", p);
        }
        for p in ["vendor/gate-sdk/a.rs", "src/vendor/gate/a.rs", "Vendor/gate/a.rs", "vendor/Gate/a.rs", "library/x.md", "/elsewhere/vendor/gate/c"] {
            assert!(!path_pruned(p, &prune), "{}", p);
        }
        assert!(prune.pruned_under("vendor", "gate/a.rs") && !prune.pruned_under("src", "vendor/gate/a.rs"));
        let more = prune.with_names(&["smoke"]);
        assert!(path_pruned("vendor/gate/a.rs", &more) && path_pruned("x/smoke/a.sh", &more));
        assert!(!path_pruned("vendor/gate/a.rs", &more.names_only()) && path_pruned("dist/y.md", &more.names_only()));
        assert!(Prune::rooted("/repo", Vec::new(), &words(&["../up"])).is_err());
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a descent skips a held path and its
    // namesake elsewhere is still walked; a walk rooted inside one, or a glob's literal component
    // naming one, reads it
    #[test]
    fn a_descent_skips_a_held_path_and_reads_a_walk_rooted_inside_it() {
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-path-prune-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        for f in ["src/a.md", "vendor/kit/b.md", "src/vendor/kit/c.md", "vendor/kitchen/d.md"] {
            let p = base.join(f);
            fs::create_dir_all(p.parent().expect("parent")).expect("mk");
            fs::write(&p, "x").expect("w");
        }
        let top = base.display().to_string();
        let prune = Prune::rooted(&top, Vec::new(), &["vendor/kit".to_string()]).expect("valid path");
        let rel = |v: Result<Vec<PathBuf>, String>, root: &Path| -> Vec<String> {
            v.expect("the walk must succeed")
                .iter()
                .map(|p| p.strip_prefix(root).expect("under root").display().to_string().replace('\\', "/"))
                .collect()
        };
        let walked = rel(find_pruned(&base, &prune), &base);
        let inside = rel(find_pruned(&base.join("vendor/kit"), &prune), &base);
        let matched = rel(find_matching(&base, &prune, &["*.md".to_string()]), &base);
        let starred = rel(glob_files_pruned(&base, &["**/*.md".to_string()], &prune), &base);
        let literal = rel(glob_files_pruned(&base, &["vendor/kit/*.md".to_string()], &prune), &base);
        let more = rel(find_pruned(&base, &prune.clone().with_names(&["src"])), &base);
        let _ = fs::remove_dir_all(&base);
        let kept = vec!["src/a.md", "src/vendor/kit/c.md", "vendor/kitchen/d.md"];
        assert_eq!(walked, kept);
        assert_eq!(matched, kept);
        assert_eq!(starred, kept);
        assert_eq!(inside, vec!["vendor/kit/b.md"]);
        assert_eq!(literal, vec!["vendor/kit/b.md"]);
        assert_eq!(more, vec!["vendor/kitchen/d.md"]);
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the vendored set is the lock's files under a recorded kit
    // that still match their rows, and the gate binary under either spelling; a lock with any fault
    // vendors nothing
    #[test]
    fn the_vendored_set_is_what_the_lock_records_under_a_kit_and_the_binary() {
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-vendored-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("scratch");
        let top = base.display().to_string();
        let lock = crate::installer::lock::path(&base);
        let compose = || prune_from(|_| Ok(String::new()), &top).expect("composes");
        let mut emit = crate::installer::lock::Emit::new().ident("kits", "alpha beta");
        for p in ["alpha/a.sh", "beta/gate-tests/b.test.sh", "AGENTS.md", "scripts/gates.list", "alphabet/c.sh", "alpha/edited.sh", "alpha/no-row.sh", "alpha/gone.sh"] {
            let at = base.join(p);
            fs::create_dir_all(at.parent().expect("a parent")).expect("scratch");
            fs::write(&at, p).expect("write");
            let row = if p == "alpha/no-row.sh" { String::new() } else { crate::installer::lock::hash(&at).expect("hashes") };
            emit = emit.file(p, &row);
        }
        fs::write(base.join("alpha/edited.sh"), "mine").expect("write");
        fs::remove_file(base.join("alpha/gone.sh")).expect("remove");
        for p in ["out/checkwright-gates", "out/checkwright-gates.exe", "alpha"] {
            emit = emit.file(p, "0");
        }
        let good = emit.render();
        fs::write(&lock, &good).expect("write");
        let prune = compose();
        let mut faults = Vec::new();
        for text in [good.replace("lock v1", "lock v0"), good.replace("\"schema\"", "\"scheme\""), good[1..].to_string(), String::new()] {
            fs::write(&lock, text).expect("write");
            faults.push(compose());
        }
        fs::remove_file(&lock).expect("remove");
        faults.push(compose());
        let abs = format!("{}/alpha/a.sh", top);
        for p in ["alpha/a.sh", "./alpha/a.sh", abs.as_str(), "beta/gate-tests/b.test.sh", "out/checkwright-gates", "out/checkwright-gates.exe"] {
            assert!(prune.vendored(p) && path_pruned(p, &prune), "{}", p);
            assert!(!path_pruned(p, &prune.clone().without_vendored()) && !path_pruned(p, &prune.names_only()), "{}", p);
            assert!(faults.iter().all(|f| !path_pruned(p, f)), "{}", p);
        }
        for p in ["AGENTS.md", "scripts/gates.list", "alphabet/c.sh", "alpha", "alpha/mine.sh", "src/alpha/a.sh", "alpha/edited.sh", "alpha/no-row.sh", "alpha/gone.sh"] {
            assert!(!prune.vendored(p) && !path_pruned(p, &prune), "{}", p);
        }
        assert!(prune.pruned_under("alpha", "a.sh") && !prune.pruned_under("src", "alpha/a.sh"));
        assert!(!is_suite("beta/gate-tests/b.test.sh", &prune, "scripts/gate-tests"));
        assert!(is_suite("beta/gate-tests/mine.test.sh", &prune, "scripts/gate-tests"));
        let _ = fs::remove_dir_all(&base);
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — a descent never asks for the vendored set
    #[test]
    fn a_descent_enters_a_directory_whose_every_file_is_vendored() {
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("walk-vendored-descent-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("alpha")).expect("scratch");
        fs::write(base.join("alpha/a.md"), "x").expect("write");
        let row = crate::installer::lock::hash(&base.join("alpha/a.md")).expect("hashes");
        let text = crate::installer::lock::Emit::new().ident("kits", "alpha").file("alpha/a.md", &row).render();
        fs::write(crate::installer::lock::path(&base), text).expect("write");
        let prune = prune_from(|_| Ok(String::new()), &base.display().to_string()).expect("composes");
        let (walked, starred) =
            (find_matching(&base, &prune, &["*.md".to_string()]), glob_files_pruned(&base, &["**/*.md".to_string()], &prune));
        assert!(prune.vendored("alpha/a.md"));
        let _ = fs::remove_dir_all(&base);
        assert_eq!(walked.expect("walks").len(), 1);
        assert_eq!(starred.expect("globs").len(), 1);
    }

    // spec: gate-sdk/SPEC.md §check-pipe-membership — a suite is a direct child of an unpruned tests
    // dir; a file inside a case directory, or under a pruned component above, stays out
    #[test]
    fn a_suite_is_a_direct_child_of_an_unpruned_tests_dir() {
        let prune = Prune::names(["gate-tests", ".tmp"].iter().map(|s| s.to_string()).collect());
        assert!(is_suite("gate-sdk/gate-tests/lib-gate.test.sh", &prune, "scripts/gate-tests"));
        assert!(is_suite("scripts/gate-tests/x.test.sh", &prune, "scripts/gate-tests"));
        assert!(is_suite("gate-tests/x.test.sh", &prune, "scripts/gate-tests"));
        assert!(is_suite("tree/gate-tests/clean.test.sh", &prune, "scripts/gate-tests"));
        assert!(!is_suite("tree/gate-tests/check-x/bad/violating.test.sh", &prune, "scripts/gate-tests"));
        assert!(!is_suite("gate-sdk/gate-tests/check-x/good/tree/gate-tests/x.test.sh", &prune, "scripts/gate-tests"));
        assert!(!is_suite(".tmp/gate-tests/x.test.sh", &prune, "scripts/gate-tests"));
        assert!(!is_suite("gate-sdk/tests/x.test.sh", &prune, "scripts/gate-tests"));
        assert!(!is_suite("x.test.sh", &prune, "scripts/gate-tests"));
    }

    // spec: gate-sdk/SPEC.md §check-pipe-membership — a relocated tests dir holds suites by its
    // resolved path, beside every kit's `gate-tests`, and a same-named directory elsewhere does not
    #[test]
    fn a_relocated_tests_dir_holds_its_suites() {
        let prune = Prune::names(["gate-tests", ".tmp"].iter().map(|s| s.to_string()).collect());
        assert!(is_suite("ops/tests/x.test.sh", &prune, "ops/tests"));
        assert!(is_suite("gate-sdk/gate-tests/lib-gate.test.sh", &prune, "ops/tests"));
        assert!(!is_suite("other/tests/x.test.sh", &prune, "ops/tests"));
        assert!(!is_suite("ops/tests/check-x/bad/x.test.sh", &prune, "ops/tests"));
        assert!(!is_suite(".tmp/ops/tests/x.test.sh", &prune, ".tmp/ops/tests"));
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a drive's and a share's extended spelling read as
    // the plain one, and every other path as given
    #[test]
    fn strip_extended_prefix_plains_a_drive_and_a_share_alone() {
        let volume = r"\\?\Volume{0b1c}\repo";
        for (given, want) in [
            (r"\\?\C:\repo", r"C:\repo"),
            (r"\\?\UNC\host\share\repo", r"\\host\share\repo"),
            (volume, volume),
            (r"C:\repo", r"C:\repo"),
            (r"\\host\share\repo", r"\\host\share\repo"),
            ("/c/repo", "/c/repo"),
        ] {
            assert_eq!(strip_extended_prefix(given), want);
        }
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — every resolution answers a path a caller can compose
    // onto with `/`, from either spelling of the directory
    #[test]
    fn a_resolved_directory_holds_what_is_joined_onto_it() {
        let d = crate::scratch::temp(format!("walk-composable-{}", std::process::id()));
        let long = d.join("a long directory name");
        fs::create_dir_all(long.join("sub")).expect("scratch");
        fs::write(long.join("sub/f"), "x").expect("write");
        let respelled = crate::scratch::respelled(&long);
        assert_eq!(canonicalize(&respelled), canonicalize(&long), "{} names another directory", respelled);
        for given in [long.display().to_string(), respelled] {
            let answers = [canonicalize(&given), canonical_path(&given).map(|p| p.display().to_string()), Some(physical_against("/", &given))];
            for at in answers.map(|a| a.expect("the directory resolves")) {
                assert!(!at.starts_with(r"\\?\") && child(Path::new(&at), "sub/f").is_file(), "{} answers {}, which holds no sub/f", given, at);
            }
        }
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the ground for the strip, read off the host itself:
    // its own resolution carries the prefix, under which a `/` join names nothing
    #[cfg(windows)]
    #[test]
    fn a_slash_join_onto_the_hosts_verbatim_answer_names_nothing() {
        let d = crate::scratch::temp(format!("walk-verbatim-{}", std::process::id()));
        fs::create_dir_all(&d).expect("scratch");
        fs::write(d.join("f"), "x").expect("write");
        let raw = fs::canonicalize(&d).expect("resolves");
        assert!(raw.display().to_string().starts_with(r"\\?\"), "{} carries no prefix", raw.display());
        assert!(raw.join("f").is_file() && !child(&raw, "f").exists(), "{} holds f across a `/`", raw.display());
    }

    const ROOTED_CORPUS: &[&str] = &[
        "/x", "\\x", "//srv", "\\\\srv", "C:/x", "c:\\x", "C:", "C:x", "1:/x", "./x", "x", "", "é:/x", "Ä:\\x",
    ];

    // spec: gate-sdk/SPEC.md §The crate's crosser — the host test admits what each host's
    // `Path::is_absolute` admits, and refuses each spelling `path_root` admits whose location
    // depends on context
    #[test]
    fn the_host_test_refuses_each_context_dependent_spelling() {
        for (p, windows, posix) in [
            ("/x", false, true),
            ("\\x", false, false),
            ("C:/x", true, false),
            ("c:\\x", true, false),
            ("\\\\srv\\share", true, false),
            ("//srv/share", true, true),
            ("\\\\?\\C:\\x", true, false),
            ("\\\\", false, false),
            ("C:x", false, false),
            ("x", false, false),
            ("", false, false),
        ] {
            assert_eq!(absolute_on(p, true), windows, "{:?} on Windows", p);
            assert_eq!(absolute_on(p, false), posix, "{:?} on POSIX", p);
            assert!(!absolute_on(p, true) || path_root(p).is_some(), "{:?} widens path_root", p);
        }
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — gate_path_rooted answers path_root's predicate over one
    // corpus, under bash's default range reading and under a locale-collated one
    #[test]
    fn the_shell_absoluteness_predicate_answers_what_path_root_answers() {
        let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk/lib/gate.sh");
        for (prelude, locale) in [("", None), ("shopt -u globasciiranges; ", Some("en_US.UTF-8"))] {
            for p in ROOTED_CORPUS {
                let script = format!(
                    "{}source \"$1\" || exit 2; if gate_path_rooted \"$2\"; then echo rooted; else echo relative; fi",
                    prelude
                );
                let lib = lib.to_string_lossy();
                let env: Vec<(String, String)> =
                    locale.map(|l| ("LC_ALL".to_string(), l.to_string())).into_iter().collect();
                let out = crate::proc::run_with_env(&crate::programs::BASH, &["-c", &script, "bash", &lib, p], &env)
                    .expect("cannot run the shell library");
                let got = String::from_utf8_lossy(out.streams().0).trim().to_string();
                let want = if path_root(p).is_some() { "rooted" } else { "relative" };
                assert_eq!(got, want, "gate_path_rooted {:?} under {:?}", p, prelude);
            }
        }
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the bootstrap's twin is the library's body byte for byte,
    // from the definition line through the closing brace, each extracted by name
    #[test]
    fn the_bootstrap_carries_the_library_predicate_byte_for_byte() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let body = |rel: &str| -> String {
            let text = std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{}: {}", rel, e));
            let lines: Vec<&str> = text
                .lines()
                .skip_while(|l| !l.starts_with("gate_path_rooted() {"))
                .collect();
            let end = lines
                .iter()
                .position(|l| *l == "}")
                .unwrap_or_else(|| panic!("{} defines no closed gate_path_rooted()", rel));
            lines[..=end].join("\n")
        };
        let lib = body("gate-sdk/lib/gate.sh");
        assert!(lib.contains("return 0"), "the library's body was not extracted: {:?}", lib);
        assert_eq!(body("installer/bin/checkwright.sh"), lib);
    }

    // spec: gate-sdk/SPEC.md §port-blockers — the header block ends at the first line that is
    // neither shebang, comment nor blank, which is what stops a declaration being read out of a
    // heredoc literal in a script that writes shell
    #[test]
    fn the_header_block_ends_at_the_first_code_line() {
        let text = "#!/usr/bin/env bash\n# no-port: a cause\n\nset -e\n# port-until: later\n";
        let header = header_block(text);
        assert!(header.contains("# no-port: a cause"));
        assert!(
            !header.contains("port-until"),
            "a field below the first code line was read as a header field"
        );
        assert_eq!(disposition(&header), Disposition::NoPort);
    }

    // spec: gate-sdk/SPEC.md §port-blockers — one well-formedness rule rather than three: an empty
    // cause, a missing slug, a doubled field and a file carrying both are each `Owed`
    #[test]
    fn a_declaration_that_is_not_reviewable_is_owed() {
        assert_eq!(disposition("# no-port:\n"), Disposition::Owed);
        assert_eq!(disposition("# no-port:   \n"), Disposition::Owed);
        assert_eq!(disposition("# port-until:\n"), Disposition::Owed);
        assert_eq!(disposition("# port-until: NotASlug\n"), Disposition::Owed);
        assert_eq!(
            disposition("# no-port: a cause\n# port-until: a-slug\n"),
            Disposition::Owed,
            "a file carrying both fields declared neither"
        );
        assert_eq!(
            disposition("# no-port: one\n# no-port: two\n"),
            Disposition::Owed,
            "two causes are not one reviewable declaration"
        );
        assert_eq!(disposition("#!/usr/bin/env bash\n\n"), Disposition::Owed);
    }

    // spec: gate-sdk/SPEC.md §port-blockers — the projection maps every fault to `Owed`, which is
    // the byte-identity the port-blockers arms rest on: the fault kind is new information beside a
    // verdict that did not move, never a verdict that moved.
    #[test]
    fn every_shape_fault_projects_to_owed_and_a_clean_declaration_projects_to_itself() {
        for (text, want) in [
            ("# no-port:\n", ShapeFault::EmptyCause),
            ("# no-port:   \n", ShapeFault::EmptyCause),
            ("# port-until:\n", ShapeFault::EmptySlug),
            ("# port-until: NotASlug\n", ShapeFault::EmptySlug),
            ("# no-port: one\n# no-port: two\n", ShapeFault::DoubledCause(2)),
            (
                "# port-until: a-one\n# port-until: a-two\n",
                ShapeFault::DoubledHold(2),
            ),
        ] {
            let s = shape(text);
            assert!(s.faults.contains(&want), "{}: {:?}", text, s.faults);
            assert_eq!(s.project(), Disposition::Owed, "{}", text);
            assert_eq!(s.declared, None, "{}", text);
        }
        let both = shape("# no-port: a cause\n# port-until: a-slug\n");
        assert_eq!(both.faults, vec![ShapeFault::BothFields]);
        assert_eq!(both.project(), Disposition::Owed);
        assert!(shape("#!/usr/bin/env bash\n\n").faults.is_empty());
        assert_eq!(shape("#!/usr/bin/env bash\n\n").project(), Disposition::Owed);
        let clean = shape("# no-port: a cause\n");
        assert!(clean.faults.is_empty());
        assert_eq!(clean.project(), Disposition::NoPort);
    }

    // spec: gate-sdk/SPEC.md §port-blockers — the faults arrive in the order a reader meets them:
    // the cause clauses, the hold clauses, then the clause neither field owns alone. Assertion G
    // emits one finding per fault in this order, so it is the report's order too.
    #[test]
    fn the_faults_of_one_file_are_ordered_cause_then_hold_then_the_shared_clause() {
        assert_eq!(
            shape("# no-port:\n# port-until:\n").faults,
            vec![
                ShapeFault::EmptyCause,
                ShapeFault::EmptySlug,
                ShapeFault::BothFields
            ]
        );
        assert_eq!(
            shape("# no-port: a\n# no-port: b\n# port-until: a-slug\n").faults,
            vec![ShapeFault::DoubledCause(2), ShapeFault::BothFields]
        );
    }

    // spec: gate-sdk/SPEC.md §port-blockers — the slug is the leading run of `[a-z0-9-]` after the
    // field, and an indented '#' is a comment inside a block rather than a header field
    #[test]
    fn a_held_declaration_yields_its_slug_and_an_indented_one_yields_none() {
        assert_eq!(
            disposition("#port-until: a-slug trailing prose\n"),
            Disposition::PortUntil("a-slug".to_string())
        );
        assert_eq!(
            disposition("#\tport-until:\ta-slug\n"),
            Disposition::PortUntil("a-slug".to_string())
        );
        assert_eq!(disposition("  # port-until: a-slug\n"), Disposition::Owed);
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the prune predicate is a path *component* test, so a
    // basename that merely starts with a prune name is not pruned. One test, because there is now
    // one predicate: it sat beside each consuming member while each carried its own copy.
    #[test]
    fn the_prune_predicate_matches_components_and_not_prefixes() {
        let p = Prune::names(vec![
            "gate-tests".to_string(),
            "worktrees".to_string(),
            ".git".to_string(),
        ]);
        assert!(path_pruned("kit/gate-tests/x/good/a.md", &p));
        assert!(path_pruned("gate-tests/a.md", &p));
        assert!(path_pruned("./worktrees/a.md", &p));
        assert!(path_pruned("worktrees/a.md", &p));
        assert!(!path_pruned("kit/gate-tests-notes/a.md", &p));
        assert!(!path_pruned("a/b.md", &p));
    }

    // spec: gate-sdk/SPEC.md §How the claim is held, with no oracle that can run it — `cwd()`'s
    // spelling is the injected input, so the decision under test is a pure function of `(here, p)`;
    // that section carries the honest limit a green run here does not discharge.
    #[test]
    fn a_drive_lettered_working_directory_composes_a_root_the_registry_can_resolve() {
        let here = "D:\\a\\_temp\\x";
        let resolved = abs_against(here, "gate-sdk");
        assert_eq!(resolved, "D:/a/_temp/x/gate-sdk");
        assert_eq!(
            format!("{}/checks", resolved),
            "D:/a/_temp/x/gate-sdk/checks",
            "the registry's `checks` segment did not compose onto a resolvable root"
        );
        assert_eq!(
            abs_against(here, "D:\\a\\_temp\\y"),
            "D:/a/_temp/y",
            "an already-absolute drive-lettered root was joined onto the working directory"
        );
        assert_eq!(abs_against(here, "."), "D:/a/_temp/x");
        assert_eq!(normalize_abs("D:\\a\\b\\..\\c"), "D:/a/c");
    }

    // spec: gate-sdk/SPEC.md §How the claim is held, with no oracle that can run it — the paired
    // vacuity control that section requires: the fixture exercises the defect only for as long as
    // the pre-repair composition still reproduces the string the Windows leg printed.
    #[test]
    fn the_pre_repair_composition_still_reproduces_the_observed_failure_string() {
        fn posix_only(abs: &str) -> String {
            let mut stack: Vec<&str> = Vec::new();
            for seg in abs.split('/') {
                match seg {
                    "" | "." => {}
                    ".." => {
                        stack.pop();
                    }
                    s => stack.push(s),
                }
            }
            format!("/{}", stack.join("/"))
        }
        let here = "D:\\a\\_temp\\x";
        let drive_rooted = "D:\\a\\_temp\\y";
        assert!(
            !drive_rooted.starts_with('/'),
            "the leading-slash test did not misjudge a drive-rooted path, so the join-onto-cwd \
             arm is not the one under repair and the pairing proves nothing"
        );
        assert_eq!(
            posix_only(&format!("{}/{}", here, "gate-sdk")),
            "/D:\\a\\_temp\\x/gate-sdk",
            "the pre-repair composition no longer reproduces the observed failure string"
        );
        assert_ne!(
            posix_only(&format!("{}/{}", here, "gate-sdk")),
            abs_against(here, "gate-sdk"),
            "the repair returns what the defect returned, so the assertion pair is vacuous"
        );
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — the repaired pair reaches every reader of a
    // resolved root, so the POSIX mapping is pinned unchanged: it has no small blast radius, and a
    // silent shift here would move every gate's corpus at once.
    #[test]
    fn a_posix_root_maps_exactly_as_it_did_before_the_dialect_repair() {
        assert_eq!(normalize_abs("/r/a/../b/c"), "/r/b/c");
        assert_eq!(normalize_abs("/r/a/./b"), "/r/a/b");
        assert_eq!(normalize_abs("/"), "/");
        assert_eq!(normalize_abs("r/a"), "/r/a");
        assert_eq!(abs_against("/srv/x/repo", "gate-sdk"), "/srv/x/repo/gate-sdk");
        assert_eq!(abs_against("/srv/x/repo", "./gate-sdk"), "/srv/x/repo/gate-sdk");
        assert_eq!(abs_against("/srv/x/repo", "../sib"), "/srv/x/sib");
        assert_eq!(abs_against("/srv/x/repo", "/opt/kit"), "/opt/kit");
        assert_eq!(abs_against("/srv/x/repo", "."), "/srv/x/repo");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the confinement fold reads a root, and splits on
    // `\`, by host: a drive or a leading `\` roots only on a Windows one, the host injected so both
    // are asserted
    #[test]
    fn the_confinement_fold_keeps_the_root_and_reads_a_backslash_by_host() {
        assert_eq!(lexical_on("/m/wt/t", "../../docs/./x", false), "/m/docs/x");
        assert_eq!(lexical_on("/m", "/m/a/../b", false), "/m/b");
        assert_eq!(lexical_on("/m/wt/t", "a\\..\\..\\..\\x", false), "/m/wt/t/a\\..\\..\\..\\x");
        assert_eq!(lexical_on("C:/m/wt", "../docs/x", true), "C:/m/docs/x");
        assert_eq!(lexical_on("C:/m/wt", "C:\\m\\docs\\..\\x", true), "C:/m/x");
        assert_eq!(lexical_on("C:/m/wt", "a\\..\\..\\b", true), "C:/m/b");
        assert_eq!(lexical_on("/m", "C:/x", false), "/m/C:/x");
        assert_eq!(lexical_on("/m", "\\notes.md", false), "/m/\\notes.md");
        assert_eq!(lexical_on("/m", "\\docs\\..\\..\\x.md", false), "/m/\\docs\\..\\..\\x.md");
        assert_eq!(lexical_on("C:/m", "\\notes.md", true), "/notes.md");
        assert_eq!(lexical_on("C:/m", "D:\\x", true), "D:/x");
    }

    // spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — the containment
    // primitive on the injected spelling §How the claim is held requires, paired with the control
    // that the composed-prefix idiom it replaces still misjudges the same operands.
    #[test]
    fn the_containment_primitive_answers_across_both_dialects() {
        let root = "D:/w/kit";
        let win = "D:\\w\\kit\\checks\\check-graph.gate";
        assert!(under(root, win), "a `\\`-spelled operand lies under its own root");
        assert!(
            !win.starts_with(&format!("{}/", root)),
            "the composed-prefix idiom answered the same as the primitive, so the pair is vacuous"
        );
        assert!(under("a/b", "a/b/c") && !under("a/b", "a/bc") && !under("a/b", "a/b"));
        assert!(at_or_under("a/b", "a/b") && at_or_under("a/b", "a/b/c"));
        assert_eq!(rel_under("/r", "/r/a/b"), Some("a/b"));
        assert_eq!(rel_under("/r/a", "/r/a"), None);
        assert_eq!(rel_under("a", "/a/b"), None, "a relative parent holds no absolute path");
        assert_eq!(rel_under("", "x"), None, "an empty parent contains nothing");
        assert_eq!(rel_under("D:/w", "D:\\w\\a"), Some("a"));
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the confinement containment test splits as the
    // fold does: off Windows `\\` is a filename byte, so `<root>\\x` lies beside the root
    #[test]
    fn the_confinement_containment_test_reads_a_backslash_as_the_fold_does() {
        assert_eq!(rel_under_on("/m/wt", "/m/wt\\x", false), None);
        assert_eq!(rel_under_on("/m/wt", "/m/wt\\x", true), Some("x"));
        assert_eq!(rel_under_on("/m", "/m/wt\\x", false), Some("wt\\x"));
        assert!(!at_or_under_on("/m/.tmp", "/m/.tmp\\j.md", false));
        assert!(at_or_under_on("/m/.tmp", "/m/.tmp\\j.md", true));
        assert!(at_or_under_on("/m/.tmp", "/m/.tmp", false) && at_or_under_on("/m/.tmp", "/m/.tmp/j.md", false));
        assert!(under("/m/wt", "/m/wt\\x"), "the dialect-neutral primitive still splits on either separator");
    }

    // spec: gate-sdk/SPEC.md §check-gate-exemption-tasks — the shared authoring predicate, pinned
    // on both verdicts: this crate's own directory is tracked source, and every refusal (absent
    // directory, untracked directory) degrades to "not the authoring tree" rather than erroring.
    #[test]
    fn the_authoring_predicate_answers_for_a_tracked_crate_and_degrades_otherwise() {
        let crate_dir = env!("CARGO_MANIFEST_DIR");
        assert!(authoring_tree(crate_dir), "the crate's own source is tracked");
        assert!(!authoring_tree(&format!("{}/no-such-dir", crate_dir)));
        assert!(!authoring_tree(&format!("{}/Cargo.toml", crate_dir)));
    }

    // spec: gate-sdk/SPEC.md §check-gate-exemption-tasks — the property the union's de-duplication
    // rests on: the declaration walk and the tracked tree spell one file differently, so only a
    // canonicalized comparison matches it to itself
    #[test]
    fn two_spellings_of_one_path_canonicalize_to_one_string() {
        let direct = format!("{}/Cargo.toml", env!("CARGO_MANIFEST_DIR"));
        let detoured = format!("{}/src/../Cargo.toml", env!("CARGO_MANIFEST_DIR"));
        assert_ne!(direct, detoured, "the two spellings differ, which is the hazard");
        assert_eq!(canonicalize(&direct), canonicalize(&detoured));
        assert!(canonicalize(&direct).is_some(), "an unresolved pair proves nothing");
    }

    // spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — asserted by
    // construction rather than by running a walk, because the host that develops this is the one
    // dialect in which the fault cannot appear
    #[test]
    fn a_descent_composes_in_the_declared_dialect_whatever_the_host_separator_is() {
        let hit = child(&child(Path::new("D:/w/gate-sdk"), "checks"), "check-graph.gate");
        assert_eq!(hit.display().to_string(), "D:/w/gate-sdk/checks/check-graph.gate");
        assert!(!hit.display().to_string().contains('\\'));
        assert_eq!(
            hit.display().to_string().rsplit_once('/').map(|(_, b)| b),
            Some("check-graph.gate")
        );
        assert_eq!(child(Path::new("/srv/repo"), "kit").display().to_string(), "/srv/repo/kit");
        assert_eq!(child(Path::new("/"), "kit").display().to_string(), "/kit");
        assert_eq!(child(Path::new(""), "kit").display().to_string(), "kit");
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let raw = Path::new(std::ffi::OsStr::from_bytes(b"/h\xff"));
            assert_eq!(child(raw, ".local/share").as_os_str().as_bytes(), b"/h\xff/.local/share", "a non-UTF-8 parent is kept whole");
        }
    }

    // spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — a rooted value in
    // either dialect stands, and a relative one descends in the declared dialect
    #[test]
    fn onto_keeps_a_rooted_value_and_descends_a_relative_one() {
        assert_eq!(onto(Path::new("D:/w"), "checks/x").display().to_string(), "D:/w/checks/x");
        assert_eq!(onto(Path::new("/w"), "E:/gates").display().to_string(), "E:/gates");
        assert_eq!(onto(Path::new("/w"), r"\gates").display().to_string(), r"\gates");
        if !cfg!(windows) {
            assert_eq!(onto(Path::new("D:/w"), "/srv/gates").display().to_string(), "/srv/gates");
        }
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — on Windows a value with a root and no drive keeps
    // the base's drive, as `Path::join` reads it
    #[cfg(windows)]
    #[test]
    fn onto_keeps_the_base_drive_for_a_drive_less_root_on_windows() {
        for v in ["/AGENTS.md", r"\AGENTS.md"] {
            let got = onto(Path::new("D:/repo"), v);
            assert_eq!(got, Path::new("D:/repo").join(v));
            assert!(got.display().to_string().starts_with("D:"), "{}", got.display());
        }
        assert_eq!(onto(Path::new("D:/repo"), "E:/x"), PathBuf::from("E:/x"));
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — an override entry naming no directory
    // refuses the whole set, naming the knob, the entry and both remedies
    #[test]
    fn a_declared_kit_root_that_is_not_a_directory_refuses() {
        let base = crate::scratch::temp_spelled(child, &format!("checkwright-kit-roots.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(child(&base, "gate-sdk")).expect("the sdk root");
        std::fs::create_dir_all(child(&base, "a-kit")).expect("a kit root");
        std::fs::write(child(&base, "a-file"), "").expect("a file");
        let here = base.display().to_string();
        let given = roots_at(here.clone(), "gate-sdk", "gate-sdk a-kit/").map(|(_, r)| r.len());
        assert_eq!(given, Ok(2));
        for gone in ["gone-kit", "a-file"] {
            let refused = roots_at(here.clone(), "gate-sdk", &format!("gate-sdk {} a-kit", gone)).map(|_| ());
            assert_eq!(
                refused,
                Err(format!(
                    "GATE_SDK_KIT_DIRS names {}, which is not a directory: restore the kit there, or drop {} from GATE_SDK_KIT_DIRS",
                    gone, gone
                ))
            );
        }
        assert!(roots_at(here, "gate-sdk", "").is_ok(), "the derived set reads what is there");
        let _ = std::fs::remove_dir_all(&base);
    }

    // spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — a trailing `\`
    // folds as a separator on Windows alone, so a POSIX walk descends a directory whose name ends
    // in one and stats a path that exists
    #[test]
    fn a_trailing_backslash_is_a_separator_on_windows_alone() {
        let _knobs = crate::knobenv::lock();
        if cfg!(windows) {
            assert_eq!(child(Path::new("C:\\"), "kit").display().to_string(), "C:\\kit");
            return;
        }
        assert_eq!(child(Path::new("a\\"), "README.md").display().to_string(), "a\\/README.md");
        let d = crate::scratch::temp_spelled(child, &format!("walk-child-backslash-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let file = PathBuf::from(format!("{}/a\\/README.md", d.display()));
        fs::create_dir_all(file.parent().expect("parent")).expect("scratch");
        fs::write(&file, "x\n").expect("write");
        let found = find_files(&d, &["md"]).expect("walk");
        let _ = fs::remove_dir_all(&d);
        assert_eq!(found, vec![file]);
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — unit test B: a walk outside this file
    // would be invisible to the recorder and would unverify test A, so the roster of walk
    // spellings is asserted absent from every other module but one whose first line is test-only.
    const WALK_APIS: &[&str] = &["read_dir", "ReadDir"];

    #[test]
    fn no_module_outside_this_one_walks_the_filesystem() {
        let _knobs = crate::knobenv::lock();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = find_files(&src, &["rs"]).expect("cannot enumerate the crate's sources");
        assert!(!files.is_empty(), "no crate source found to scan");
        let mut offenders: Vec<String> = Vec::new();
        for f in &files {
            if f.file_name().and_then(|n| n.to_str()) == Some("walk.rs") {
                continue;
            }
            let text = fs::read_to_string(f)
                .unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            if text.lines().next() == Some("#![cfg(test)]") {
                continue;
            }
            for api in WALK_APIS {
                if text.contains(api) {
                    offenders.push(format!("{} names {}", f.display(), api));
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "a filesystem walk outside walk.rs is invisible to the recorder, so unit test A \
             would assert over an incomplete observation: {:?} — route it through \
             walk::find_files",
            offenders
        );
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a repository probe is the crosser's: git's own
    // `--git-dir` and `--is-inside-work-tree` read a refused repository as none, and answer the
    // enclosing one at exit 0 where git skipped a nested repository
    #[test]
    fn no_module_outside_this_one_probes_for_a_repository() {
        let _knobs = crate::knobenv::lock();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = find_files(&src, &["rs"]).expect("cannot enumerate the crate's sources");
        let mut offenders: Vec<String> = Vec::new();
        for f in &files {
            if f.file_name().and_then(|n| n.to_str()) == Some("walk.rs") {
                continue;
            }
            let text = fs::read_to_string(f)
                .unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            for (i, line) in text.lines().enumerate() {
                if line.contains("\"rev-parse\"")
                    && (line.contains("\"--git-dir\"") || line.contains("\"--is-inside-work-tree\""))
                {
                    offenders.push(format!("{}:{}", f.display(), i + 1));
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "a repository probe outside walk.rs reads a repository git refuses as none: {:?} — \
             ask walk::toplevel_opt or walk::toplevel_in_opt, degrading on Ok(None) alone",
            offenders
        );
    }

    // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — one entry
    // per crate in the resolved graph, with the clause of the dependency bar it was admitted
    // under
    const ADMITTED_CRATES: &[(&str, &str)] = &[
        ("adler2", "the inflate decoder's checksum; no walk, no subprocess, no socket"),
        ("itoa", "integer formatting; no walk, no subprocess, no socket"),
        (
            "libc",
            "raw C bindings, unix targets only; no walk, no subprocess, no socket",
        ),
        ("memchr", "byte search; no walk, no subprocess, no socket"),
        (
            "miniz_oxide",
            "the outbound scan's gzip inflate, from a byte slice; no walk, no subprocess, no socket",
        ),
        (
            "proc-macro2",
            "build-time token plumbing, lock-only (not feature-activated); no walk",
        ),
        (
            "quote",
            "build-time token plumbing, lock-only (not feature-activated); no walk",
        ),
        (
            "serde",
            "serialization traits, lock-only (not feature-activated); no walk",
        ),
        ("serde_core", "serialization traits; no walk, no subprocess, no socket"),
        (
            "serde_derive",
            "proc macro, build-time and lock-only (not feature-activated); no walk",
        ),
        (
            "serde_json",
            "the JSON reader this cohort took; parses from a string the gate reads, so no walk of its own",
        ),
        (
            "syn",
            "build-time parser, lock-only (not feature-activated); no walk",
        ),
        (
            "unicode-ident",
            "build-time character classification, lock-only (not feature-activated); no walk",
        ),
        ("zmij", "float formatting; no walk, no subprocess, no socket"),
    ];

    // spec: gate-sdk/SPEC.md §check-reads-couples — the same assertion's other half: a vendored
    // walker cannot be caught by a spelling roster, so the graph that could carry one is held to
    // an allowlist instead of assumed empty
    #[test]
    fn every_crate_in_the_resolved_graph_is_admitted_by_name() {
        let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock");
        let text = fs::read_to_string(&lock).unwrap_or_else(|e| {
            panic!(
                "cannot read {}: {} — the lock is tracked precisely so this assertion has a \
                 graph to read without resolving one from the network",
                lock.display(),
                e
            )
        });
        let mut resolved: Vec<String> = Vec::new();
        for line in text.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("name = \"") {
                if let Some(name) = rest.strip_suffix('"') {
                    if name != "checkwright-gates" {
                        resolved.push(name.to_string());
                    }
                }
            }
        }
        assert!(
            !resolved.is_empty(),
            "the lock named no dependency — with an empty graph this assertion holds over \
             nothing, so read it as unverified rather than as clean"
        );
        let unadmitted: Vec<&String> = resolved
            .iter()
            .filter(|n| !ADMITTED_CRATES.iter().any(|(a, _)| *a == n.as_str()))
            .collect();
        assert!(
            unadmitted.is_empty(),
            "the resolved graph carries crate(s) no clause admits ({:?}). A vendored walker \
             would bypass walk.rs's recorder and unverify unit test A — confirm each new crate \
             performs no filesystem walk, spawns no subprocess and opens no socket, then add it \
             to ADMITTED_CRATES with the clause it was admitted under",
            unadmitted
        );
        let stale: Vec<&str> = ADMITTED_CRATES
            .iter()
            .map(|(n, _)| *n)
            .filter(|n| !resolved.iter().any(|r| r == n))
            .collect();
        assert!(
            stale.is_empty(),
            "ADMITTED_CRATES names crate(s) the resolved graph no longer carries ({:?}) — an \
             allowlist that outlives its graph stops being the machine-held form of the bar",
            stale
        );
    }
}
