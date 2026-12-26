// spec: gate-sdk/SPEC.md §The knob file — a set path value that names nothing: refused or reported at
// a gate's dispatch, listed by `--doctor`, and said by the session brief of its own knobs
use super::{anchor, derivation_input, input_in, owner, resolve, spelled_held, unpack_keyed, unpack_wire, wire_in_value};
use super::{Kit, Names, Origin, Row, Value, STATIC_KITS};
use crate::{listing, registry, walk};
use std::cell::OnceCell;
use std::path::{Path, PathBuf};

const ABSENT: &str = "names nothing on disk:";
const UNMATCHED: &str = "matches no file:";
const UNMATCHED_WHOLE: &str = "matches no file at all:";

// spec: gate-sdk/SPEC.md §The knob file — the line a consumer wrote: the knob, its kit and its layer,
// which on an inherited value are another row's
#[derive(Clone, Copy)]
struct Written {
    kit: &'static Kit,
    name: &'static str,
    origin: Origin,
}

struct Held {
    row: &'static Row,
    members: Vec<String>,
    by: Written,
}

impl Held {
    fn layer(&self) -> String {
        match self.by.origin {
            Origin::Env => "the environment".to_string(),
            o => self.by.kit.layer_path(o == Origin::Local),
        }
    }

    fn dead<'a>(&'a self, tree: &'a Tree) -> impl Iterator<Item = &'a String> {
        self.members.iter().filter(|m| tree.absent(m, self.row.globs))
    }
}

// spec: gate-sdk/SPEC.md §The knob file — a derived default equal to one of its inputs takes that
// input's value whole, so the input a consumer set, or the one that input takes its own from, wrote it;
// a default composed from an input equals none and stays a default
fn inherited(row: &'static Row, value: &Value, tree: &Tree) -> Option<Written> {
    row.inputs.iter().copied().find_map(|name| {
        let (whole, origin) = tree.input(row, name).ok().filter(|(v, _)| v.wire() == value.wire())?;
        let kit = owner(name)?;
        if origin.is_set() {
            return Some(Written { kit, name, origin });
        }
        inherited(kit.row(name)?, &whole, tree)
    })
}

fn judged(row: &Row) -> bool {
    !matches!(row.names, Names::Unsaid | Names::Silent(_))
}

fn members(row: &Row, value: Value) -> Vec<String> {
    let all: Vec<String> = match (row.packing.zip(row.names_field), value) {
        (Some((packing, field)), value) => {
            let elements = match value {
                Value::Keyed(pairs) => unpack_keyed(packing, &pairs),
                other => unpack_wire(packing, &other.wire(), &[]),
            };
            elements.into_iter().flatten().filter(|(f, _)| *f == field).flat_map(|(_, m)| m).collect()
        }
        (None, Value::Scalar(s)) if row.words => s.split_whitespace().map(String::from).collect(),
        (None, Value::Scalar(s)) => vec![s],
        (None, Value::Indexed(e)) => e,
        (None, Value::Keyed(pairs)) => pairs.into_iter().map(|(_, v)| v).collect(),
    };
    all.into_iter().filter(|m| !m.trim().is_empty()).collect()
}

// spec: gate-sdk/SPEC.md §The knob file — the tree the values are judged in: the working directory,
// or the root `--doctor` was pointed at; its tracked set is listed only once a pattern needs it
struct Tree<'a> {
    root: Option<&'a Path>,
    gates_dir: &'a str,
    above: OnceCell<Option<PathBuf>>,
    tracked: OnceCell<Option<Vec<String>>>,
}

impl<'a> Tree<'a> {
    fn here() -> Self {
        Tree { root: None, gates_dir: "", above: OnceCell::new(), tracked: OnceCell::new() }
    }

    fn of(root: &'a Path, gates_dir: &'a str) -> Self {
        Tree { root: Some(root), gates_dir, above: OnceCell::new(), tracked: OnceCell::new() }
    }

    fn input(&self, row: &Row, name: &str) -> Result<(Value, Origin), String> {
        match self.root {
            Some(root) => input_in(root, self.gates_dir, name),
            None => derivation_input(row)(name),
        }
    }

    fn held(&self, kit: &'static Kit, row: &'static Row) -> Option<Held> {
        let (spelled, origin) = match self.root {
            Some(root) => wire_in_value(root, self.gates_dir, row.name).ok()?,
            None => {
                resolve(row.name).ok()?;
                spelled_held(row.name).map(|(v, o, _)| (v, o)).ok()?
            }
        };
        let by = if origin.is_set() { Written { kit, name: row.name, origin } } else { inherited(row, &spelled, self)? };
        Some(Held { row, members: members(row, anchor(row, spelled).ok()?), by })
    }

    fn at(&self, p: &str) -> PathBuf {
        self.root.map_or_else(|| PathBuf::from(p), |r| walk::onto(r, p))
    }

    fn top(&self) -> Option<String> {
        self.root.map(|r| r.display().to_string())
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — a path that cannot be read is not absent, so its
    // reader refuses it in its own words
    fn absent(&self, p: &str, globs: bool) -> bool {
        let nothing = |at: PathBuf| nothing_at(&at) && !(globs && expands(&at));
        nothing(self.at(p)) && (walk::host_absolute(p) || self.above().map_or(true, |top| nothing(walk::onto(top, p))))
    }

    // spec: gate-sdk/SPEC.md §The knob file — a relative path is judged from the repository root too,
    // where a reader run below it may resolve it
    fn above(&self) -> Option<&PathBuf> {
        let top = || if self.root.is_some() { None } else { walk::toplevel_opt().ok().flatten().map(PathBuf::from) };
        self.above.get_or_init(top).as_ref()
    }

    fn tracked(&self) -> Option<&Vec<String>> {
        self.tracked.get_or_init(|| listing::tracked_files(self.top().as_deref(), &[]).ok()).as_ref()
    }

    // spec: gate-sdk/SPEC.md §The knob file — a pattern read as the trigger reads it against the
    // tracked files, then as a corpus reader expands it on the disk; outside a repository, and where
    // either read fails, nothing is reported
    fn unmatched(&self, pattern: &str) -> bool {
        if excludes(pattern) || pattern.starts_with("kit:") || !self.absent(pattern, true) {
            return false;
        }
        let Some(tracked) = self.tracked() else { return false };
        if pattern.starts_with(':') {
            return listing::tracked(self.top().as_deref(), &[pattern]).is_ok_and(|n| n.is_empty());
        }
        let folded = walk::folded(pattern);
        if !walk::host_absolute(&folded) {
            let covering = registry::covering_pattern(&folded);
            if tracked.iter().any(|f| registry::couple_matches(f, &covering)) {
                return false;
            }
        }
        walk::glob_corpus(self.root.unwrap_or(Path::new(".")), &[folded]).is_ok_and(|hits| hits.is_empty())
    }
}

fn nothing_at(at: &Path) -> bool {
    matches!(std::fs::metadata(at), Err(e) if crate::exit::names_nothing(&e))
}

fn expands(at: &Path) -> bool {
    !walk::glob_entries_soft(&at.display().to_string()).is_empty()
}

fn excludes(pathspec: &str) -> bool {
    let Some(magic) = pathspec.strip_prefix(':') else { return false };
    magic.starts_with(['!', '^'])
        || magic.strip_prefix('(').and_then(|m| m.split_once(')')).is_some_and(|(words, _)| words.split(',').any(|w| w == "exclude"))
}

fn held_by(name: &str, tree: &Tree) -> Option<Held> {
    let kit = owner(name)?;
    tree.held(kit, kit.row(name).filter(|r| judged(r))?)
}

// spec: gate-sdk/SPEC.md §The knob file — a gate's knobs read before it runs: the refusal over its
// dead inputs, else the notes over its reported inputs and dead patterns, in the row's own order, each
// line once however many rows take the one value
pub fn at_dispatch(gate: &str, names: &[&str]) -> Result<Vec<String>, String> {
    let tree = Tree::here();
    let held: Vec<Held> = names.iter().filter_map(|n| held_by(n, &tree)).collect();
    let mut dead: Vec<String> = Vec::new();
    let mut kits: Vec<&'static Kit> = Vec::new();
    for h in held.iter().filter(|h| h.row.names == Names::Input) {
        for path in h.dead(&tree) {
            once(&mut dead, format!("{}: {} {} {} (set in {})", gate, h.by.name, ABSENT, path, h.layer()));
            if !kits.iter().any(|k| k.root == h.by.kit.root) {
                kits.push(h.by.kit);
            }
        }
    }
    if !dead.is_empty() {
        dead.extend(kits.iter().map(|k| {
            format!(
                "  help: correct the path, add the file or delete the line. A file only this host holds is named in {}, so a clone without it takes the kit default",
                k.layer_path(true)
            )
        }));
        return Err(dead.join("\n"));
    }
    let mut notes: Vec<String> = Vec::new();
    for h in &held {
        match h.row.names {
            Names::Reported => h.dead(&tree).for_each(|p| once(&mut notes, format!("note: {}: {} {} {}", gate, h.by.name, ABSENT, p))),
            Names::Corpus => {
                let (gone, whole) = dead_patterns(h, &tree);
                if whole {
                    once(&mut notes, format!("note: {}: {} {} {}", gate, h.by.name, UNMATCHED_WHOLE, gone.join(", ")));
                } else {
                    gone.iter().for_each(|p| once(&mut notes, format!("note: {}: {} {} {}", gate, h.by.name, UNMATCHED, p)));
                }
            }
            _ => {}
        }
    }
    Ok(notes)
}

fn once(lines: &mut Vec<String>, line: String) {
    if !lines.contains(&line) {
        lines.push(line);
    }
}

fn dead_patterns<'a>(h: &'a Held, tree: &Tree) -> (Vec<&'a str>, bool) {
    let reads: Vec<&str> = h.members.iter().map(String::as_str).filter(|m| !excludes(m)).collect();
    let gone: Vec<&str> = reads.iter().copied().filter(|m| tree.unmatched(m)).collect();
    let whole = !gone.is_empty() && gone.len() == reads.len();
    (gone, whole)
}

// spec: gate-sdk/SPEC.md §run-gates — the knob a dispatch note says has nothing left, or whose
// reported input is absent, which is what the battery's `unmatched:` line names
pub fn whole_note(line: &str) -> Option<&str> {
    let (_, said) = line.strip_prefix("note: ")?.split_once(": ")?;
    let (name, rest) = said.split_once(' ')?;
    (rest.starts_with(UNMATCHED_WHOLE) || rest.starts_with(ABSENT)).then_some(name)
}

// spec: installer/SPEC.md §doctor — every set path in the tree at `root` that names nothing, over
// every static kit's table: the line's label and its text, one line per knob and path, a refused path
// standing over a report of the same one
pub fn in_tree(root: &Path, gates_dir: &str) -> Vec<(&'static str, String)> {
    let tree = Tree::of(root, gates_dir);
    let mut found: Vec<(&'static str, &'static str, &'static str, String)> = Vec::new();
    for kit in STATIC_KITS.iter().copied() {
        for row in kit.rows.iter().filter(|r| judged(r)) {
            let Some(h) = tree.held(kit, row) else { continue };
            let (label, said, paths): (_, _, Vec<String>) = match row.names {
                Names::Corpus => ("unmatched", UNMATCHED, dead_patterns(&h, &tree).0.into_iter().map(String::from).collect()),
                Names::Reported => ("unmatched", ABSENT, h.dead(&tree).cloned().collect()),
                _ => ("dead path", ABSENT, h.dead(&tree).cloned().collect()),
            };
            for path in paths {
                match found.iter_mut().find(|(_, name, _, p)| *name == h.by.name && *p == path) {
                    None => found.push((label, h.by.name, said, path)),
                    Some(line) if label == "dead path" => (line.0, line.2) = (label, said),
                    Some(_) => {}
                }
            }
        }
    }
    found.into_iter().map(|(label, name, said, path)| (label, format!("{} {} {}", name, said, path))).collect()
}

// spec: context-kit/SPEC.md §The session-context hook — one of the brief's own paths, said where it
// is set and names nothing
pub fn absent_line(name: &str, path: &str) -> Option<String> {
    let tree = Tree::here();
    let h = held_by(name, &tree)?;
    let gone = h.dead(&tree).any(|m| m == path);
    gone.then(|| format!("{}: {} {} {}", h.by.kit.root, h.by.name, ABSENT, path))
}
