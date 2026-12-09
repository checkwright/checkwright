// spec: gate-sdk/SPEC.md §The since-base corpus — `--emit stale-literals`, the test lines that may
// assert a string the branch removed: a worklist, never a verdict
use crate::cargo_workspace::{self, EdgeKind, Member};
use crate::exit::Fault;
use crate::literals::{self, Floor, Literal};
use crate::since_base::{self, Base};
use crate::walk;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

pub const KNOBS: &[&str] = &[since_base::KNOB, "GATE_SDK_TEST_GLOBS", CHARS_KNOB, LETTERS_KNOB];

const CHARS_KNOB: &str = "GATE_SDK_STALE_LITERAL_CHARS";
const LETTERS_KNOB: &str = "GATE_SDK_STALE_LITERAL_LETTERS";

pub const USAGE: &str = "usage: --emit stale-literals [--base <ref>] [--tools <dir>] [--metadata (<file> | -) [--root <dir>]]";

const NAME: &str = "stale-literals";

struct Args {
    base: Option<String>,
    tools: Option<String>,
    metadata: Option<String>,
    root: Option<String>,
}

fn parse(args: &[String]) -> Result<Args, Fault> {
    let mut a = Args { base: None, tools: None, metadata: None, root: None };
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let slot = match flag.as_str() {
            "--base" => &mut a.base,
            "--tools" => &mut a.tools,
            "--metadata" => &mut a.metadata,
            "--root" => &mut a.root,
            _ => return Err(Fault::usage(USAGE)),
        };
        match it.next() {
            Some(v) if slot.is_none() && !v.is_empty() => *slot = Some(v.clone()),
            _ => return Err(Fault::usage(USAGE)),
        }
    }
    if a.root.is_some() && a.metadata.is_none() {
        return Err(Fault::usage(format!("--root places the --metadata document's workspace, and no document is named\n{}", USAGE)));
    }
    Ok(a)
}

// spec: gate-sdk/SPEC.md §The since-base corpus — a source site: the merge base's path and line
// a changed fragment was removed from
type Site = (String, usize);

// spec: gate-sdk/SPEC.md §The since-base corpus — a crate reaches itself, each member it has an
// edge to of any kind, and from those each member reached through `normal` and `build` edges alone
fn reaches(members: &[Member], from: usize) -> BTreeSet<usize> {
    let mut seen: BTreeSet<usize> = members[from].edges.iter().map(|(t, _)| *t).collect();
    let mut frontier: Vec<usize> = seen.iter().copied().collect();
    seen.insert(from);
    while let Some(m) = frontier.pop() {
        for (t, k) in &members[m].edges {
            if *k != EdgeKind::Dev && seen.insert(*t) {
                frontier.push(*t);
            }
        }
    }
    seen
}

// spec: gate-sdk/SPEC.md §The since-base corpus — the `--metadata` scope: the workspace's members
// placed under `--root`, and each member's reach
struct Scope {
    root: String,
    members: Vec<Member>,
    reach: Vec<BTreeSet<usize>>,
}

impl Scope {
    fn new(root: String, members: Vec<Member>) -> Scope {
        let reach = (0..members.len()).map(|m| reaches(&members, m)).collect();
        Scope { root, members, reach }
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — a file's crate is its owner under `--root`;
    // a file under no member has none
    fn crate_of(&self, p: &str) -> Option<usize> {
        let rel = if self.root.is_empty() { p } else { walk::rel_under(&self.root, p)? };
        cargo_workspace::owner(&self.members, rel)
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — the scoped match: a side with no crate scopes
    // nothing
    fn admits(&self, test: Option<usize>, site: &Site) -> bool {
        match (test, self.crate_of(&site.0)) {
            (Some(t), Some(s)) => self.reach[t].contains(&s),
            _ => true,
        }
    }
}

// spec: gate-sdk/SPEC.md §The since-base corpus — the document read under the test-scope plan's
// rules, each member's directory holding a Cargo.toml in the working tree
fn scope(base: &Base, root: &str, members: Vec<Member>) -> Result<Scope, Fault> {
    for m in &members {
        if !base.path(&cargo_workspace::rel_join(&[root, &m.dir, "Cargo.toml"])).is_file() {
            return Err(cargo_workspace::bad(format!(
                "places member '{}' at {}, which holds no Cargo.toml in the working tree — make the document at this checkout, and name its workspace with --root",
                m.name,
                Some(cargo_workspace::rel_join(&[root, &m.dir])).filter(|d| !d.is_empty()).unwrap_or_else(|| ".".to_string())
            )));
        }
    }
    Ok(Scope::new(root.to_string(), members))
}

fn read_text(path: &Path) -> Result<Option<String>, Fault> {
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = std::fs::read(path).map_err(|e| Fault::input(format!("cannot read {}: {}", path.display(), e)))?;
    Ok((!walk::binary(&bytes)).then(|| String::from_utf8_lossy(&bytes).into_owned()))
}

fn shipped(test_from: Option<usize>, line: usize) -> bool {
    !matches!(test_from, Some(t) if line >= t)
}

// spec: gate-sdk/SPEC.md §The since-base corpus — a literal is removed where any line it spans is,
// so an edit inside a multi-line literal is collected
fn touched(removed: &[(usize, usize)], lit: &Literal) -> bool {
    let last = lit.line + lit.body.matches('\n').count();
    (lit.line..=last).any(|l| since_base::within(removed, l))
}

// spec: gate-sdk/SPEC.md §The since-base corpus — each fragment on a non-test line the branch
// removed, with every site it was removed from
fn removed(base: &Base, changed: &[String], hunks: &HashMap<String, since_base::Hunks>, globs: &[String], floor: Floor) -> Result<BTreeMap<String, BTreeSet<Site>>, Fault> {
    let mut out: BTreeMap<String, BTreeSet<Site>> = BTreeMap::new();
    for p in changed {
        let h = &hunks[p];
        if h.removed.is_empty() {
            continue;
        }
        let bytes = base.blob(p)?;
        if walk::binary(&bytes) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        let test_from = walk::test_code(p, &text, globs);
        for lit in literals::literals(&text, literals::lang(p)) {
            if !shipped(test_from, lit.line) || !touched(&h.removed, &lit) {
                continue;
            }
            for f in literals::fragments(lit.body, lit.escapes, floor) {
                out.entry(f.to_string()).or_default().insert((p.clone(), lit.line));
            }
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The since-base corpus — a fragment some non-test working-tree line still
// holds is no change; the branch's own additions are working-tree lines, so a moved string is held
fn drop_held(base: &Base, corpus: &[String], globs: &[String], fragments: &mut BTreeMap<String, BTreeSet<Site>>) -> Result<(), Fault> {
    for p in corpus {
        if fragments.is_empty() {
            break;
        }
        let Some(text) = read_text(&base.path(p))? else { continue };
        let test_from = walk::test_code(p, &text, globs);
        for (i, line) in text.lines().enumerate() {
            if !shipped(test_from, i + 1) {
                break;
            }
            fragments.retain(|f, _| !line.contains(f.as_str()));
        }
    }
    Ok(())
}

fn overlaps(a: &str, b: &str) -> bool {
    a.contains(b) || b.contains(a)
}

// spec: gate-sdk/SPEC.md §The since-base corpus — a test line's first admitted source site among
// the changed fragments its listable literals overlap
fn listed(
    text: &str,
    path: &str,
    test_from: usize,
    added: &[(usize, usize)],
    changed: &BTreeMap<String, BTreeSet<Site>>,
    floor: Floor,
    admit: &dyn Fn(&Site) -> bool,
) -> BTreeMap<usize, Site> {
    let mut out: BTreeMap<usize, Site> = BTreeMap::new();
    let lits: Vec<Literal> = literals::literals(text, literals::lang(path));
    for lit in lits.iter().filter(|l| l.line >= test_from && !l.message && !since_base::within(added, l.line)) {
        for f in literals::fragments(lit.body, lit.escapes, floor) {
            for site in changed.iter().filter(|(c, _)| overlaps(f, c)).filter_map(|(_, s)| s.iter().find(|s| admit(s))) {
                let slot = out.entry(lit.line).or_insert_with(|| site.clone());
                if site < slot {
                    *slot = site.clone();
                }
            }
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §The since-base corpus — the counting floor, both halves the consumer's
fn floor() -> Result<Floor, Fault> {
    let read = |name: &str, parse: fn(&str) -> Option<usize>| -> Result<usize, Fault> {
        let raw = walk::knob_scalar(name).map_err(Fault::refused)?;
        parse(&raw).ok_or_else(|| Fault::refused(format!("{} must be an integer count (got '{}')", name, raw)))
    };
    Ok(Floor {
        chars: read(CHARS_KNOB, crate::knobs::gate_sdk::positive)?,
        letters: read(LETTERS_KNOB, crate::knobs::gate_sdk::count)?,
    })
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let args = parse(args)?;
    inner(&args).map_err(|e| e.prefixed(NAME))
}

fn inner(args: &Args) -> Result<String, Fault> {
    let root = cargo_workspace::root_of(args.root.as_deref().unwrap_or("."))?;
    let members = args.metadata.as_deref().map(|d| cargo_workspace::read_doc(d).and_then(|b| cargo_workspace::workspace(&b))).transpose()?;
    if let Some(t) = &args.tools {
        if !Path::new(t).is_dir() {
            return Err(Fault::refused(format!("--tools: '{}' is not a directory", t)));
        }
    }
    let base = since_base::resolve(args.base.as_deref(), None)?;
    let scope = members.map(|m| scope(&base, &root, m)).transpose()?;
    let globs = walk::knob_words("GATE_SDK_TEST_GLOBS").map_err(Fault::refused)?;
    let floor = floor()?;
    let changed = base.changed(&[])?;
    let mut hunks: HashMap<String, since_base::Hunks> = HashMap::new();
    for p in &changed {
        hunks.insert(p.clone(), base.hunks(p)?);
    }
    let mut fragments = removed(&base, &changed, &hunks, &globs, floor)?;
    let tracked = base.tracked()?;
    if !fragments.is_empty() {
        let mut corpus = tracked.clone();
        corpus.extend(base.untracked()?);
        drop_held(&base, &corpus, &globs, &mut fragments)?;
    }

    let mut rows: Vec<(String, usize, Site)> = Vec::new();
    if !fragments.is_empty() {
        let none = Vec::new();
        for p in &tracked {
            let Some(text) = read_text(&base.path(p))? else { continue };
            let Some(test_from) = walk::test_code(p, &text, &globs) else { continue };
            let added = hunks.get(p).map_or(&none, |h| &h.added);
            let test = scope.as_ref().map(|s| (s, s.crate_of(p)));
            let admit = |site: &Site| test.map_or(true, |(s, t)| s.admits(t, site));
            rows.extend(listed(&text, p, test_from, added, &fragments, floor, &admit).into_iter().map(|(l, s)| (p.clone(), l, s)));
        }
        if let Some(dir) = &args.tools {
            let files = walk::find_with_prune(Path::new(dir), &|n: &str| n == ".git").map_err(Fault::input)?;
            for f in files {
                let p = f.display().to_string().replace('\\', "/");
                let Some(text) = read_text(&f)? else { continue };
                let admit = |site: &Site| scope.as_ref().map_or(true, |s| s.admits(None, site));
                rows.extend(listed(&text, &p, 1, &[], &fragments, floor, &admit).into_iter().map(|(l, s)| (p.clone(), l, s)));
            }
        }
    }

    let mut out = String::new();
    for (test, line, (src, at)) in &rows {
        out.push_str(&format!("LITERAL {}:{} (was {}:{})\n", test, line, src, at));
    }
    out.push_str(&format!(
        "{}: {} test line(s) listed against merge base {}, {} changed fragment(s)\n",
        NAME,
        rows.len(),
        base.short(),
        fragments.len()
    ));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §The non-gate arm — an unknown flag, a missing value or a repeated
    // flag refuses with the usage before any git is read
    #[test]
    fn a_malformed_argv_refuses_with_the_usage() {
        let _knobs = crate::knobenv::lock();
        for args in [&["--write"][..], &["--base"], &["--base", "a", "--base", "b"], &["main"]] {
            let argv: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            let fault = emit(&argv).expect_err("a malformed argv must refuse");
            assert_eq!(fault.message, USAGE, "{:?}", args);
            assert_eq!(fault.status(), crate::exit::USAGE, "{:?}", args);
        }
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — an unchanged test line's literal overlapping
    // a changed fragment either way is listed; a message, an added line and test-code-free text are not
    #[test]
    fn a_test_line_lists_by_overlap_either_way() {
        let changed: BTreeMap<String, BTreeSet<Site>> = [
            ("cannot read the config".to_string(), [("src/a.rs".to_string(), 7)].into()),
            ("unknown flag given".to_string(), [("src/b.rs".to_string(), 2), ("src/a.rs".to_string(), 9)].into()),
        ]
        .into();
        let text = "fn f() {}\n#[cfg(test)]\nassert!(e.contains(\"read the config\"));\nassert!(x, \"cannot read the config\");\nlet s = \"error: unknown flag given here\";\nlet t = \"cannot read the config\";\n";
        let got = listed(text, "src/c.rs", 2, &[(6, 7)], &changed, Floor { chars: 8, letters: 4 }, &|_| true);
        assert_eq!(got, BTreeMap::from([(3, ("src/a.rs".to_string(), 7)), (5, ("src/a.rs".to_string(), 9))]));
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — crates A and B with no edge, C with a `normal`
    // edge to A, D with a `dev` edge to C, E with a `dev` edge to D, the workspace under `ws`
    fn abcde() -> Scope {
        use crate::cargo_workspace::fixture::{doc, pkg};
        const WS: &str = "/work/ws";
        let bytes = doc(
            WS,
            vec![
                pkg(WS, "a", "crates/a", &[]),
                pkg(WS, "b", "crates/b", &[]),
                pkg(WS, "c", "crates/c", &[("a", None, Some("crates/a"))]),
                pkg(WS, "d", "crates/d", &[("c", Some("dev"), Some("crates/c"))]),
                pkg(WS, "e", "crates/e", &[("d", Some("dev"), Some("crates/d"))]),
            ],
        );
        Scope::new("ws".to_string(), cargo_workspace::workspace(&bytes).unwrap())
    }

    fn site(p: &str, line: usize) -> Site {
        (p.to_string(), line)
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — a `dev` edge reaches one hop, `normal` and
    // `build` edges onward from it
    #[test]
    fn a_dev_edge_reaches_one_hop() {
        let s = abcde();
        let names = |m: usize| s.reach[m].iter().map(|&i| s.members[i].name.as_str()).collect::<Vec<&str>>();
        assert_eq!([names(0), names(1), names(2), names(3), names(4)], [vec!["a"], vec!["b"], vec!["a", "c"], vec!["a", "c", "d"], vec!["d", "e"]]);
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — scoped, a literal removed from A lists A's, C's
    // and D's tests and never B's or E's; a crate-free source site, a crate-free test file and a
    // `--tools` file match unscoped; the record is the first site the test's crate reaches
    #[test]
    fn the_scoped_match_lists_only_reaching_tests() {
        let s = abcde();
        let changed: BTreeMap<String, BTreeSet<Site>> = [
            ("cannot read the config".to_string(), [site("ws/crates/a/src/lib.rs", 4)].into()),
            ("unknown flag given".to_string(), [site("ws/tools/gen.rs", 3)].into()),
            ("the lock is held".to_string(), [site("ws/crates/a/src/lib.rs", 9), site("ws/crates/b/src/lib.rs", 2)].into()),
        ]
        .into();
        let text = "assert!(e.contains(\"cannot read the config\"));\nassert!(e.contains(\"unknown flag given\"));\nassert!(e.contains(\"the lock is held\"));\n";
        let floor = Floor { chars: 8, letters: 4 };
        let run = |test: &str, scoped: bool| {
            let t = (s.crate_of(test), scoped);
            let admit = |st: &Site| !t.1 || s.admits(t.0, st);
            listed(text, test, 1, &[], &changed, floor, &admit)
        };
        for c in ["a", "b", "c", "d", "e"] {
            assert!(run(&format!("ws/crates/{}/tests/t.rs", c), false).contains_key(&1), "unscoped, {}'s test is listed", c);
        }
        for (c, config, lock) in [("a", true, 9), ("b", false, 2), ("c", true, 9), ("d", true, 9), ("e", false, 0)] {
            let got = run(&format!("ws/crates/{}/tests/t.rs", c), true);
            assert_eq!(got.contains_key(&1), config, "scoped, {}'s test against A's literal", c);
            assert_eq!(got.get(&2), Some(&site("ws/tools/gen.rs", 3)), "a site under no member scopes nothing, {}", c);
            assert_eq!(got.get(&3).map_or(0, |st| st.1), lock, "the first site {}'s crate reaches", c);
        }
        for free in ["ws/tests/top.rs", "elsewhere/crates/b/t.rs"] {
            assert_eq!(s.crate_of(free), None, "{}", free);
            assert_eq!(run(free, true).len(), 3, "a test file under no member scopes nothing: {}", free);
        }
        assert!(s.admits(None, &site("ws/crates/a/src/lib.rs", 4)), "a --tools file, no crate, matches unscoped");
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — a document breaking a rule is exit 3, and
    // `--root` without `--metadata` refuses at 2, each before any git is read
    #[test]
    fn a_bad_document_is_3_and_a_bare_root_is_2() {
        let _knobs = crate::knobenv::lock();
        let e = emit(&["--root".to_string(), "ws".to_string()]).expect_err("a bare --root refuses");
        assert_eq!(e.status(), crate::exit::USAGE, "{}", e.message);
        assert!(e.message.ends_with(USAGE), "{}", e.message);
        let mut v: serde_json::Value = serde_json::from_slice(&crate::cargo_workspace::fixture::doc("/work/ws", vec![crate::cargo_workspace::fixture::pkg("/work/ws", "a", "crates/a", &[])])).unwrap();
        v["packages"][0]["manifest_path"] = serde_json::json!("/elsewhere/a/Cargo.toml");
        let file = std::env::temp_dir().join(format!("cw-stale-literals-doc-{}.json", std::process::id()));
        std::fs::write(&file, serde_json::to_vec(&v).unwrap()).unwrap();
        let e = emit(&["--metadata".to_string(), file.display().to_string()]).expect_err("a member outside workspace_root");
        let _ = std::fs::remove_file(&file);
        assert_eq!(e.status(), 3, "{}", e.message);
        assert!(e.message.contains("no Cargo.toml inside workspace_root"), "{}", e.message);
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — an edit on any line a literal spans removes it,
    // a multi-line raw string and a triple-quoted one alike
    #[test]
    fn a_literal_is_removed_on_any_line_it_spans() {
        let rs = "let a = 1;\nlet s = r#\"first line\nsecond line\nthird\"#;\nlet b = 2;\n";
        let py = "a = 1\ns = \"\"\"first\nsecond\n\"\"\"\nb = 2\n";
        for (text, path) in [(rs, "a.rs"), (py, "a.py")] {
            let lits = literals::literals(text, literals::lang(path));
            let lit = lits.iter().find(|l| l.body.contains("first")).expect("the literal");
            assert_eq!(lit.line, 2, "{}", path);
            assert!(touched(&[(3, 4)], lit) && touched(&[(2, 3)], lit), "{}", path);
            assert!(!touched(&[(1, 2)], lit) && !touched(&[(5, 6)], lit), "{}", path);
        }
    }
}
