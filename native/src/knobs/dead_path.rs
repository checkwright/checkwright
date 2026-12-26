// spec: gate-sdk/SPEC.md §The knob file — a set path value that names nothing: refused or reported at
// a gate's dispatch, listed by `--doctor`, and said by the session brief of its own knobs
use super::{anchor, owner, resolve, unpack_keyed, unpack_wire, wire_in_value, Kit, Names, Origin, Row, Value, STATIC_KITS};
use crate::{listing, registry, walk};
use std::cell::OnceCell;
use std::path::{Path, PathBuf};

const ABSENT: &str = "names nothing on disk:";
const UNMATCHED: &str = "matches no file:";
const UNMATCHED_WHOLE: &str = "matches no file at all:";

struct Held {
    kit: &'static Kit,
    row: &'static Row,
    members: Vec<String>,
    origin: Origin,
}

impl Held {
    fn of(kit: &'static Kit, row: &'static Row, value: Value, origin: Origin) -> Option<Held> {
        origin.is_set().then(|| Held { kit, row, members: members(row, value), origin })
    }

    fn layer(&self) -> String {
        match self.origin {
            Origin::Env => "the environment".to_string(),
            o => self.kit.layer_path(o == Origin::Local),
        }
    }

    fn dead<'a>(&'a self, tree: &'a Tree) -> impl Iterator<Item = &'a String> {
        self.members.iter().filter(|m| tree.absent(m))
    }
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
    above: OnceCell<Option<PathBuf>>,
    tracked: OnceCell<Option<Vec<String>>>,
}

impl<'a> Tree<'a> {
    fn new(root: Option<&'a Path>) -> Self {
        Tree { root, above: OnceCell::new(), tracked: OnceCell::new() }
    }

    fn at(&self, p: &str) -> PathBuf {
        self.root.map_or_else(|| PathBuf::from(p), |r| walk::onto(r, p))
    }

    fn top(&self) -> Option<String> {
        self.root.map(|r| r.display().to_string())
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — a path that cannot be read is not absent, so its
    // reader refuses it in its own words
    fn absent(&self, p: &str) -> bool {
        nothing_at(&self.at(p)) && (walk::host_absolute(p) || self.above().map_or(true, |top| nothing_at(&walk::onto(top, p))))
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
        if excludes(pattern) || pattern.starts_with("kit:") || !self.absent(pattern) {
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
        && walk::glob_entries_soft(&at.display().to_string()).is_empty()
}

fn excludes(pathspec: &str) -> bool {
    let Some(magic) = pathspec.strip_prefix(':') else { return false };
    magic.starts_with(['!', '^'])
        || magic.strip_prefix('(').and_then(|m| m.split_once(')')).is_some_and(|(words, _)| words.split(',').any(|w| w == "exclude"))
}

fn held_here(name: &str) -> Option<Held> {
    let kit = owner(name)?;
    let row = kit.row(name).filter(|r| judged(r))?;
    let (value, origin) = resolve(name).ok()?;
    Held::of(kit, row, value, origin)
}

// spec: gate-sdk/SPEC.md §The knob file — a gate's knobs read before it runs: the refusal over its
// dead inputs, else the notes over its reported inputs and dead patterns, in the row's own order
pub fn at_dispatch(gate: &str, names: &[&str]) -> Result<Vec<String>, String> {
    let tree = Tree::new(None);
    let held: Vec<Held> = names.iter().filter_map(|n| held_here(n)).collect();
    let mut dead: Vec<String> = Vec::new();
    let mut kits: Vec<&'static Kit> = Vec::new();
    for h in held.iter().filter(|h| h.row.names == Names::Input) {
        for path in h.dead(&tree) {
            dead.push(format!("{}: {} {} {} (set in {})", gate, h.row.name, ABSENT, path, h.layer()));
            if !kits.iter().any(|k| k.root == h.kit.root) {
                kits.push(h.kit);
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
            Names::Reported => notes.extend(h.dead(&tree).map(|p| format!("note: {}: {} {} {}", gate, h.row.name, ABSENT, p))),
            Names::Corpus => {
                let (gone, whole) = dead_patterns(h, &tree);
                if whole {
                    notes.push(format!("note: {}: {} {} {}", gate, h.row.name, UNMATCHED_WHOLE, gone.join(", ")));
                } else {
                    notes.extend(gone.iter().map(|p| format!("note: {}: {} {} {}", gate, h.row.name, UNMATCHED, p)));
                }
            }
            _ => {}
        }
    }
    Ok(notes)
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
// every static kit's table: the line's label and its text
pub fn in_tree(root: &Path, gates_dir: &str) -> Vec<(&'static str, String)> {
    let tree = Tree::new(Some(root));
    let mut out = Vec::new();
    for kit in STATIC_KITS.iter().copied() {
        for row in kit.rows.iter().filter(|r| judged(r)) {
            let resolved = wire_in_value(root, gates_dir, row.name).and_then(|(v, o)| anchor(row, v).map(|v| (v, o)));
            let Some(h) = resolved.ok().and_then(|(v, o)| Held::of(kit, row, v, o)) else { continue };
            match row.names {
                Names::Input | Names::ReaderRefuses => {
                    out.extend(h.dead(&tree).map(|p| ("dead path", format!("{} {} {}", row.name, ABSENT, p))));
                }
                Names::Reported => out.extend(h.dead(&tree).map(|p| ("unmatched", format!("{} {} {}", row.name, ABSENT, p)))),
                Names::Corpus => {
                    out.extend(dead_patterns(&h, &tree).0.iter().map(|p| ("unmatched", format!("{} {} {}", row.name, UNMATCHED, p))));
                }
                Names::Unsaid | Names::Silent(_) => {}
            }
        }
    }
    out
}

// spec: context-kit/SPEC.md §The session-context hook — one of the brief's own paths, said where it
// is set and names nothing
pub fn absent_line(name: &str, path: &str) -> Option<String> {
    let h = held_here(name)?;
    h.members.iter().any(|m| m == path).then_some(())?;
    Tree::new(None).absent(path).then(|| format!("{}: {} {} {}", h.kit.root, name, ABSENT, path))
}
