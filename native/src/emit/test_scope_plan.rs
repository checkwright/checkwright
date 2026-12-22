// spec: evidence-kit/SPEC.md §The test-scope plan — a Rust workspace's tests ordered for a branch:
// the changed packages and their dependents as a scoped stage, then the full suite
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Emit` minted for a machine caller alone, so it
// prints the error document at 2 and 3 with no `--json` option
use super::test_shard_plan::{args_of, KINDS};
use crate::cargo_workspace::{bad, owner, read_doc, rel_join, root_of, targets, workspace, EdgeKind, Member, Target};
use crate::exit::{self, Fault};
use crate::since_base::{self, Base};
use crate::{sha256, walk};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const KNOBS: &[&str] = &[since_base::KNOB];

pub const CONTRACT: &str = "1.0.0";

// spec: evidence-kit/SPEC.md §The test-scope plan — the version a plan carrying `inputs.root`,
// `inputs.map` or `mapped` is written at
pub const CONTRACT_KEYED: &str = "1.1.0";

// spec: evidence-kit/SPEC.md §The test-scope plan — the version a plan carrying `inputs.reach` is
// written at
pub const CONTRACT_REACH: &str = "1.2.0";

pub const USAGE: &str = "usage: --emit test-scope-plan [--base <ref>] [--head <rev>] [--root <dir>] [--map <file>] [--reach <file>] (<metadata> | -)";

struct Args {
    base: Option<String>,
    head: Option<String>,
    root: Option<String>,
    map: Option<String>,
    reach: Option<String>,
    doc: String,
}

fn parse(args: &[String]) -> Result<Args, Fault> {
    let (mut base, mut head, mut root, mut map, mut reach, mut doc) = (None, None, None, None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() {
            "--base" => &mut base,
            "--head" => &mut head,
            "--root" => &mut root,
            "--map" => &mut map,
            "--reach" => &mut reach,
            "-" => {
                if doc.replace(a.clone()).is_some() {
                    return Err(Fault::usage(format!("a second document operand: {}\n{}", a, USAGE)));
                }
                continue;
            }
            s if s.starts_with('-') => return Err(Fault::usage(format!("unrecognized option: {}\n{}", s, USAGE))),
            _ => {
                if doc.replace(a.clone()).is_some() {
                    return Err(Fault::usage(format!("a second document operand: {}\n{}", a, USAGE)));
                }
                continue;
            }
        };
        match it.next() {
            Some(v) if slot.is_none() && !v.is_empty() => *slot = Some(v.clone()),
            _ => return Err(Fault::usage(format!("{} takes one non-empty value, once\n{}", a, USAGE))),
        }
    }
    let doc = doc.ok_or_else(|| Fault::usage(format!("no metadata document named — pass a file, or - for stdin\n{}", USAGE)))?;
    Ok(Args { base, head, root, map, reach, doc })
}

// spec: evidence-kit/SPEC.md §The test-scope plan — a directory at or above `--root`, up to the
// repository's top
fn at_or_above(dir: &str, root: &str) -> bool {
    dir.is_empty() || dir == root || walk::under(dir, root)
}

// spec: evidence-kit/SPEC.md §The test-scope plan — class 1: a path that can change how every member
// builds
fn trigger(root: &str, p: &str) -> Option<&'static str> {
    if p == rel_join(&[root, "Cargo.lock"]) {
        return Some("lock");
    }
    if p == rel_join(&[root, "Cargo.toml"]) {
        return Some("workspace-manifest");
    }
    let segs: Vec<&str> = p.split('/').collect();
    let (file, dir) = (segs[segs.len() - 1], segs[..segs.len() - 1].join("/"));
    if (file == "rust-toolchain" || file == "rust-toolchain.toml") && at_or_above(&dir, root) {
        return Some("toolchain");
    }
    for i in 0..segs.len() - 1 {
        if segs[i] == ".cargo" && at_or_above(&segs[..i].join("/"), root) {
            return Some("toolchain");
        }
    }
    None
}

#[derive(Debug, PartialEq)]
enum Class {
    Trigger(&'static str),
    Member(usize),
    NoMember,
    Outside,
}

fn classify(members: &[Member], root: &str, p: &str) -> Class {
    if let Some(r) = trigger(root, p) {
        return Class::Trigger(r);
    }
    let rel = if root.is_empty() { Some(p) } else { walk::rel_under(root, p) };
    match rel {
        None => Class::Outside,
        Some(rel) => owner(members, rel).map_or(Class::NoMember, Class::Member),
    }
}

pub struct Inputs {
    pub base: String,
    pub head: String,
    pub metadata: String,
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the path map: each key with the members it
// names, and the digest of the bytes it was read from
struct PathMap {
    digest: String,
    keys: Vec<(String, Vec<usize>)>,
}

fn bad_map(rule: impl Into<String>) -> Fault {
    Fault::input(format!("the path map {}", rule.into()))
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the rules both caller-fed documents hold a path
// to, `what` the word each calls it by
fn spelled(what: &str, p: &str) -> Result<(), String> {
    if p.is_empty() {
        return Err(format!("has an empty {}", what));
    }
    if walk::path_root(p).is_some() {
        return Err(format!("has the absolute {} '{}' — name a path relative to the repository's top", what, p));
    }
    if p.ends_with('/') {
        return Err(format!("has the {} '{}', which ends in / — name the directory without it", what, p));
    }
    if p.split('/').any(|s| s == "." || s == "..") {
        return Err(format!("has the {} '{}', which holds a . or .. component", what, p));
    }
    Ok(())
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the map read strictly against the fed
// document's members: every rule it breaks is an `input` fault naming the rule
fn path_map(bytes: &[u8], members: &[Member]) -> Result<PathMap, Fault> {
    let doc: Value = serde_json::from_slice(bytes).map_err(|e| bad_map(format!("is not JSON: {}", e)))?;
    let obj = doc.as_object().ok_or_else(|| bad_map("is not one JSON object"))?;
    let mut keys = Vec::new();
    for (k, v) in obj {
        spelled("key", k).map_err(bad_map)?;
        let names = v
            .as_array()
            .filter(|a| !a.is_empty())
            .ok_or_else(|| bad_map(format!("gives the key '{}' a value that is not a non-empty array of member names", k)))?;
        let mut at: Vec<usize> = Vec::new();
        for n in names {
            let n = n.as_str().ok_or_else(|| bad_map(format!("gives the key '{}' a member name that is not a string", k)))?;
            let i = members
                .iter()
                .position(|m| m.name == n)
                .ok_or_else(|| bad_map(format!("names '{}' under the key '{}', which is no member's name in the metadata document", n, k)))?;
            if at.contains(&i) {
                return Err(bad_map(format!("names member '{}' twice under the key '{}'", n, k)));
            }
            at.push(i);
        }
        keys.push((k.clone(), at));
    }
    Ok(PathMap { digest: sha256::hex(bytes), keys })
}

// spec: evidence-kit/SPEC.md §The test-scope plan — a test target, `(kind, target)`, in the plan's
// order
type TestTarget = (String, String);

// spec: evidence-kit/SPEC.md §The test-scope plan — one member under the reach document: its test
// targets sorted, its build scripts and its entries, None where the document does not name it
struct Reached {
    tests: Vec<TestTarget>,
    build: Vec<String>,
    entries: Option<Vec<(TestTarget, Vec<String>)>>,
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the reach document against the fed workspace,
// a value per member, and the digest of the bytes it was read from
struct Reach {
    digest: String,
    members: Vec<Reached>,
}

fn bad_reach(rule: impl Into<String>) -> Fault {
    Fault::input(format!("the reach document {}", rule.into()))
}

const LIBRARY: &[&str] = &["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];

// spec: evidence-kit/SPEC.md §The test-scope plan — a member's test targets, in the test list's
// kinds; a tested target of a kind that list cannot spell is refused, never left out in silence
fn test_targets(member: &str, targets: &[Target]) -> Result<Vec<TestTarget>, Fault> {
    let mut out = BTreeSet::new();
    for t in targets {
        let library = t.kinds.iter().any(|k| LIBRARY.contains(&k.as_str()));
        if t.test {
            let kind = if library { Some("lib") } else { t.kinds.iter().map(String::as_str).find(|k| *k != "doc" && KINDS.contains(k)) };
            let kind = kind.ok_or_else(|| {
                bad(format!("gives the tested target '{}' of member '{}' the kind '{}', which no test list spells", t.name, member, t.kinds.join(", ")))
            })?;
            out.insert((kind.to_string(), t.name.clone()));
        }
        if library && t.doctest {
            out.insert(("doc".to_string(), t.name.clone()));
        }
    }
    Ok(out.into_iter().collect())
}

// spec: evidence-kit/SPEC.md §The test-scope plan — a test target's own source file, which its entry
// owes a path naming
fn own_source<'a>(targets: &'a [Target], (kind, name): &TestTarget) -> Option<&'a str> {
    let library = matches!(kind.as_str(), "lib" | "doc");
    let of_kind = |t: &Target| t.kinds.iter().any(|k| if library { LIBRARY.contains(&k.as_str()) } else { k == kind });
    targets.iter().find(|t| t.name == *name && of_kind(t)).and_then(|t| t.src.as_deref())
}

// spec: evidence-kit/SPEC.md §The test-scope plan — a path belongs to the member that owns what
// lies under it, so a member's own directory is its path and an inner member's is not
fn belongs(members: &[Member], root: &str, at: usize, p: &str) -> bool {
    let rel = match walk::rel_under(root, p) {
        _ if root.is_empty() => p,
        Some(rel) => rel,
        None if p == root => "",
        None => return false,
    };
    owner(members, &rel_join(&[rel, "x"])) == Some(at)
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the reach document read strictly against the
// fed document's members and their test targets: every rule it breaks is an `input` fault naming it
fn reach_doc(bytes: &[u8], members: &[Member], targets: &[Vec<Target>], root: &str) -> Result<Reach, Fault> {
    let doc: Value = serde_json::from_slice(bytes).map_err(|e| bad_reach(format!("is not JSON: {}", e)))?;
    let obj = doc.as_object().ok_or_else(|| bad_reach("is not one JSON object"))?;
    let mut out = Vec::new();
    for (m, ts) in members.iter().zip(targets) {
        let build = ts.iter().filter(|t| t.kinds.iter().any(|k| k == "custom-build")).filter_map(|t| t.src.as_deref()).map(|s| rel_join(&[root, s])).collect();
        out.push(Reached { tests: test_targets(&m.name, ts)?, build, entries: None });
    }
    for (name, v) in obj {
        let at = members
            .iter()
            .position(|m| m.name == *name)
            .ok_or_else(|| bad_reach(format!("has the key '{}', which is no member's name in the metadata document", name)))?;
        let of = v
            .as_object()
            .filter(|o| !o.is_empty())
            .ok_or_else(|| bad_reach(format!("gives member '{}' a value that is not a non-empty object", name)))?;
        let mut entries = Vec::new();
        for (key, paths) in of {
            let target = out[at]
                .tests
                .iter()
                .find(|(k, t)| key.strip_prefix(k.as_str()).and_then(|r| r.strip_prefix('/')) == Some(t))
                .cloned()
                .ok_or_else(|| bad_reach(format!("gives member '{}' the key '{}', which is none of its test targets", name, key)))?;
            let what = format!("gives '{}' of member '{}'", key, name);
            let shape = || bad_reach(format!("{} a value that is not a non-empty array of distinct strings", what));
            let mut read: Vec<String> = Vec::new();
            for p in paths.as_array().filter(|a| !a.is_empty()).ok_or_else(shape)? {
                let p = p.as_str().filter(|p| !read.iter().any(|r| r == p)).ok_or_else(shape)?;
                spelled("path", p).map_err(|e| bad_reach(format!("{} under '{}' of member '{}'", e, key, name)))?;
                if !belongs(members, root, at, p) {
                    return Err(bad_reach(format!("{} the path '{}', which does not belong to that member, so no change could select by it", what, p)));
                }
                read.push(p.to_string());
            }
            if let Some(src) = own_source(&targets[at], &target).map(|s| rel_join(&[root, s])) {
                if belongs(members, root, at, &src) && !read.iter().any(|k| walk::at_or_under(k, &src)) {
                    return Err(bad_reach(format!("{} no path naming its own source file '{}', so a change to that file could pass the target by", what, src)));
                }
            }
            entries.push((target, read));
        }
        out[at].entries = Some(entries);
    }
    Ok(Reach { digest: sha256::hex(bytes), members: out })
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the targets a changed member is refined to by
// its own changed paths, None where a fallback keeps the package or the selection is all of it
fn selection<'a>(r: &'a Reached, manifest: &str, own: &[&str]) -> Option<Vec<&'a TestTarget>> {
    let entries = r.entries.as_ref()?;
    let names = |paths: &[String], p: &str| paths.iter().any(|k| walk::at_or_under(k, p));
    if own.is_empty() || own.iter().any(|p| *p == manifest || r.build.iter().any(|b| b == p) || !entries.iter().any(|(_, k)| names(k, p))) {
        return None;
    }
    let read = |t: &TestTarget| entries.iter().find(|(e, _)| e == t).map_or(true, |(_, k)| own.iter().any(|p| names(k, p)));
    let chosen: Vec<&TestTarget> = r.tests.iter().filter(|t| read(t)).collect();
    (chosen.len() < r.tests.len()).then_some(chosen)
}

fn target_value(package: &str, (kind, target): &TestTarget) -> Value {
    let mut o = Map::new();
    o.insert("args".into(), args_of(package, kind, target).into());
    o.insert("kind".into(), kind.as_str().into());
    o.insert("target".into(), target.as_str().into());
    Value::Object(o)
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the reach over normal and build edges alone,
// since a dev edge ends it: each member's hops from the nearest of `from`
fn hops_from(members: &[Member], from: &[usize]) -> Vec<Option<usize>> {
    let mut reach: Vec<Option<usize>> = vec![None; members.len()];
    let mut frontier: Vec<usize> = from.to_vec();
    for m in &frontier {
        reach[*m] = Some(0);
    }
    let mut hops = 0;
    while !frontier.is_empty() {
        hops += 1;
        let mut next: Vec<usize> = Vec::new();
        for (i, m) in members.iter().enumerate() {
            if reach[i].is_none() && m.edges.iter().any(|(t, k)| *k != EdgeKind::Dev && frontier.contains(t)) {
                reach[i] = Some(hops);
                next.push(i);
            }
        }
        frontier = next;
    }
    reach
}

// spec: evidence-kit/SPEC.md §The test-scope plan — a changed member that would be a dependent of
// another changed one: it holds an edge of any kind to a member the others reach
fn depends_on_changed(members: &[Member], changed: &[usize], m: usize) -> bool {
    let others: Vec<usize> = changed.iter().copied().filter(|c| *c != m).collect();
    let reach = hops_from(members, &others);
    members[m].edges.iter().any(|(t, _)| reach[*t].is_some())
}

fn strings(v: &[&str]) -> Value {
    Value::Array(v.iter().map(|s| Value::String(s.to_string())).collect())
}

fn unit(name: &str, reason: &str, companion: (&str, &str)) -> Value {
    let mut u = Map::new();
    u.insert("args".into(), strings(&["-p", name]));
    u.insert("package".into(), name.into());
    u.insert("reason".into(), reason.into());
    u.insert(companion.0.into(), companion.1.into());
    Value::Object(u)
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the plan from the members and the changed
// paths: classes, dependents and order, keys sorted and no insignificant whitespace
fn render(inputs: &Inputs, members: &[Member], root: &str, map: Option<&PathMap>, reached: Option<&Reach>, changed: &[String]) -> String {
    let mut paths: Vec<&String> = changed.iter().collect();
    paths.sort();
    paths.dedup();
    let mut first: BTreeMap<usize, &str> = BTreeMap::new();
    let mut unscoped: Vec<(&str, &str)> = Vec::new();
    let mut omitted: BTreeSet<&str> = BTreeSet::new();
    let mut mapped: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut own: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    let mut by_map: BTreeSet<usize> = BTreeSet::new();
    for p in paths {
        // spec: evidence-kit/SPEC.md §The test-scope plan — a mapped path keeps its class, scopes
        // every member its keys name, and is never `no-member`
        let named: BTreeSet<usize> = map
            .into_iter()
            .flat_map(|m| m.keys.iter())
            .filter(|(k, _)| walk::at_or_under(k, p))
            .flat_map(|(_, at)| at.iter().copied())
            .collect();
        for m in &named {
            first.entry(*m).or_insert(p);
            by_map.insert(*m);
        }
        if !named.is_empty() {
            let mut names: Vec<&str> = named.iter().map(|m| members[*m].name.as_str()).collect();
            names.sort();
            mapped.push((p, names));
        }
        match classify(members, root, p) {
            Class::Trigger(r) => {
                omitted.insert(r);
                unscoped.push((p, r));
            }
            Class::Member(m) => {
                first.entry(m).or_insert(p);
                own.entry(m).or_default().push(p);
            }
            Class::NoMember if named.is_empty() => unscoped.push((p, "no-member")),
            Class::NoMember | Class::Outside => {}
        }
    }

    let mut units: Vec<Value> = Vec::new();
    if omitted.is_empty() {
        let mut changed_members: Vec<usize> = first.keys().copied().collect();
        changed_members.sort_by(|a, b| members[*a].name.cmp(&members[*b].name));
        for m in &changed_members {
            let mut u = unit(&members[*m].name, "changed", ("path", first[m]));
            let chosen = reached.filter(|_| !by_map.contains(m) && !depends_on_changed(members, &changed_members, *m)).and_then(|r| {
                selection(&r.members[*m], &rel_join(&[root, &members[*m].dir, "Cargo.toml"]), own.get(m).map_or(&[], Vec::as_slice))
            });
            if let Some(chosen) = chosen {
                u["targets"] = chosen.into_iter().map(|t| target_value(&members[*m].name, t)).collect();
            }
            units.push(u);
        }
        let reach = hops_from(members, &changed_members);
        let mut dependents: Vec<(usize, &str, &str)> = Vec::new();
        for (i, m) in members.iter().enumerate() {
            if first.contains_key(&i) {
                continue;
            }
            let Some(d) = m.edges.iter().filter_map(|(t, _)| reach[*t].map(|h| h + 1)).min() else { continue };
            let of = m
                .edges
                .iter()
                .filter(|(t, _)| reach[*t] == Some(d - 1))
                .map(|(t, _)| members[*t].name.as_str())
                .min()
                .unwrap_or_default();
            dependents.push((d, &m.name, of));
        }
        dependents.sort();
        for (_, name, of) in dependents {
            units.push(unit(name, "dependent", ("of", of)));
        }
    }

    let mut scoped = Map::new();
    scoped.insert("kind".into(), "scoped".into());
    scoped.insert("omitted".into(), strings(&omitted.into_iter().collect::<Vec<&str>>()));
    scoped.insert("units".into(), Value::Array(units));
    let mut full = Map::new();
    full.insert("kind".into(), "full".into());
    let mut ins = Map::new();
    ins.insert("base".into(), inputs.base.as_str().into());
    ins.insert("head".into(), inputs.head.as_str().into());
    ins.insert("metadata".into(), inputs.metadata.as_str().into());
    let mut doc = Map::new();
    if !root.is_empty() {
        ins.insert("root".into(), root.into());
    }
    if let Some(m) = map {
        ins.insert("map".into(), m.digest.as_str().into());
        doc.insert(
            "mapped".into(),
            Value::Array(
                mapped
                    .into_iter()
                    .map(|(p, names)| {
                        let mut o = Map::new();
                        o.insert("members".into(), strings(&names));
                        o.insert("path".into(), p.into());
                        Value::Object(o)
                    })
                    .collect(),
            ),
        );
    }
    if let Some(r) = reached {
        ins.insert("reach".into(), r.digest.as_str().into());
    }
    let contract = match (reached, map) {
        (Some(_), _) => CONTRACT_REACH,
        (None, Some(_)) => CONTRACT_KEYED,
        (None, None) if !root.is_empty() => CONTRACT_KEYED,
        (None, None) => CONTRACT,
    };
    doc.insert("contract".into(), contract.into());
    doc.insert("inputs".into(), Value::Object(ins));
    doc.insert("stages".into(), Value::Array(vec![Value::Object(scoped), Value::Object(full)]));
    doc.insert(
        "unscoped".into(),
        Value::Array(
            unscoped
                .into_iter()
                .map(|(p, r)| {
                    let mut o = Map::new();
                    o.insert("path".into(), p.into());
                    o.insert("reason".into(), r.into());
                    Value::Object(o)
                })
                .collect(),
        ),
    );
    format!("{}\n", Value::Object(doc))
}

// spec: evidence-kit/SPEC.md §The test shards — a scope plan as the split and the stack merge
// read it: the fields they take, each held to the contract's shape
pub struct ScopeRead {
    pub base: String,
    pub head: String,
    pub root: String,
    pub mapped: Vec<String>,
    pub no_member: Vec<String>,
    pub omitted: Vec<String>,
    pub units: usize,
    pub refined: Vec<String>,
}

pub fn read(bytes: &[u8]) -> Result<ScopeRead, String> {
    use super::merge_test_shards::{contract_ok, hex_of};
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("is not JSON: {}", e))?;
    let o = v.as_object().ok_or("is not one JSON object")?;
    if !contract_ok(&v) {
        return Err("carries no `contract` of major 1".into());
    }
    let inputs = o.get("inputs").and_then(Value::as_object).ok_or("has no `inputs` object")?;
    let commit = |k: &str| {
        inputs.get(k).and_then(Value::as_str).filter(|s| hex_of(s, &[40, 64])).map(str::to_string).ok_or_else(|| format!("gives no `inputs.{}` of 40 or 64 lowercase hex digits", k))
    };
    let (base, head) = (commit("base")?, commit("head")?);
    if !inputs.get("metadata").and_then(Value::as_str).is_some_and(|s| hex_of(s, &[64])) {
        return Err("gives no `inputs.metadata` of 64 lowercase hex digits".into());
    }
    let root = match inputs.get("root") {
        None => ".".to_string(),
        Some(Value::String(r)) if !r.is_empty() => r.clone(),
        Some(_) => return Err("gives an `inputs.root` that is no non-empty string".into()),
    };
    let stages = o.get("stages").and_then(Value::as_array).filter(|s| s.len() == 2).ok_or("has no `stages` array of exactly two stages")?;
    let scoped = stages[0].as_object().filter(|s| s.get("kind").and_then(Value::as_str) == Some("scoped")).ok_or("has no scoped stage first in `stages`")?;
    if stages[1].get("kind").and_then(Value::as_str) != Some("full") {
        return Err("has no full stage second in `stages`".into());
    }
    let omitted = scoped
        .get("omitted")
        .and_then(Value::as_array)
        .and_then(|a| a.iter().map(|x| x.as_str().map(str::to_string)).collect::<Option<Vec<String>>>())
        .ok_or("gives its scoped stage no `omitted` array of strings")?;
    let units = scoped.get("units").and_then(Value::as_array).ok_or("gives its scoped stage no `units` array")?;
    let refined = refined_of(units)?;
    let units = units.len();
    let mut no_member = Vec::new();
    for u in o.get("unscoped").and_then(Value::as_array).ok_or("has no `unscoped` array")? {
        let path = u.get("path").and_then(Value::as_str).ok_or("holds an `unscoped` entry with no `path` string")?;
        match u.get("reason").and_then(Value::as_str) {
            Some("no-member") => no_member.push(path.to_string()),
            Some("lock" | "toolchain" | "workspace-manifest") => {}
            _ => return Err(format!("gives the `unscoped` entry {} no `reason` among lock, no-member, toolchain, workspace-manifest", path)),
        }
    }
    let mut mapped = Vec::new();
    if let Some(m) = o.get("mapped") {
        for e in m.as_array().ok_or("gives a `mapped` that is not an array")? {
            mapped.push(e.get("path").and_then(Value::as_str).ok_or("holds a `mapped` entry with no `path` string")?.to_string());
        }
    }
    Ok(ScopeRead { base, head, root, mapped, no_member, omitted, units, refined })
}

// spec: evidence-kit/SPEC.md §The test shards — the packages of the units that carry `targets`, in
// ascending byte order, each such unit held to the shape its dispatcher runs
fn refined_of(units: &[Value]) -> Result<Vec<String>, String> {
    let mut refined = BTreeSet::new();
    for u in units {
        let Some(targets) = u.get("targets") else { continue };
        let package = u.get("package").and_then(Value::as_str).ok_or("holds a unit with `targets` and no `package` string")?;
        let whole = |t: &Value| {
            t.get("kind").and_then(Value::as_str).is_some_and(|k| KINDS.contains(&k))
                && t.get("target").is_some_and(Value::is_string)
                && t.get("args").and_then(Value::as_array).is_some_and(|a| a.iter().all(Value::is_string))
        };
        if !targets.as_array().is_some_and(|a| !a.is_empty() && a.iter().all(whole)) {
            return Err(format!(
                "gives the unit '{}' a `targets` that is not a non-empty array of objects, each with a `kind` among {}, a `target` string and an `args` array of strings",
                package,
                KINDS.join(", ")
            ));
        }
        refined.insert(package.to_string());
    }
    Ok(refined.into_iter().collect())
}

fn read_fed(what: &str, file: &str) -> Result<Vec<u8>, Fault> {
    std::fs::read(file).map_err(|e| Fault::input(format!("cannot read the {} {}: {}", what, file, e)))
}

// spec: evidence-kit/SPEC.md §The test-scope plan — each member's directory under `--root` holds a
// Cargo.toml in the head commit's tree, so a document whose member layout the head lacks is refused
fn plan_from(base: &Base, root: &str, bytes: &[u8], members: &[Member], map: Option<&PathMap>, reach: Option<&Reach>) -> Result<String, Fault> {
    let tree: BTreeSet<String> = base.files_at_head(if root.is_empty() { "." } else { root })?.into_iter().collect();
    for m in members {
        let manifest = rel_join(&[root, &m.dir, "Cargo.toml"]);
        if !tree.contains(&manifest) {
            return Err(bad(format!(
                "places member '{}' at {}, which holds no Cargo.toml in the head commit — make the document at the head checkout, and name its workspace with --root",
                m.name,
                rel_join(&[root, &m.dir])
            )));
        }
    }
    let changed = base.changed(&[])?;
    let inputs = Inputs { base: base.commit.clone(), head: base.head.clone().unwrap_or_default(), metadata: sha256::hex(bytes) };
    Ok(render(&inputs, members, root, map, reach, &changed))
}

fn plan(args: &[String]) -> Result<String, Fault> {
    let a = parse(args)?;
    let root = root_of(a.root.as_deref().unwrap_or("."))?;
    let bytes = read_doc(&a.doc)?;
    let members = workspace(&bytes)?;
    let map = a.map.as_deref().map(|f| read_fed("path map", f).and_then(|b| path_map(&b, &members))).transpose()?;
    let reach = a
        .reach
        .as_deref()
        .map(|f| {
            let of = targets(&bytes, &members)?;
            reach_doc(&read_fed("reach document", f)?, &members, &of, &root)
        })
        .transpose()?;
    let base = since_base::resolve(a.base.as_deref(), Some(a.head.as_deref().unwrap_or("HEAD")))?;
    plan_from(&base, &root, &bytes, &members, map.as_ref(), reach.as_ref())
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    plan(args).map_err(|e| {
        let doc = exit::error_document(CONTRACT, e.kind);
        e.with_stdout(doc.trim_end().to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cargo_workspace::fixture::{doc, pkg, target};
    use crate::ere::Ere;
    use crate::exit::Kind;
    use crate::{proc, programs};
    use serde_json::json;

    const WS: &str = "/work/ws";

    // spec: evidence-kit/SPEC.md §The test-scope plan — the goldens' one fixed workspace: a normal
    // chain, a dev edge with a dependent of its own, and a nested pair
    fn golden_ws() -> Vec<u8> {
        doc(
            WS,
            vec![
                pkg(WS, "core", "crates/core", &[("serde", None, None)]),
                pkg(WS, "util", "crates/util", &[("core", None, Some("crates/core"))]),
                pkg(WS, "app", "crates/app", &[("util", None, Some("crates/util"))]),
                pkg(WS, "harness", "crates/harness", &[("core", Some("dev"), Some("crates/core"))]),
                pkg(WS, "cli", "crates/cli", &[("harness", None, Some("crates/harness"))]),
                pkg(WS, "outer", "crates/outer", &[("inner", None, Some("crates/outer/inner"))]),
                pkg(WS, "inner", "crates/outer/inner", &[]),
            ],
        )
    }

    fn owned(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|s| s.to_string()).collect()
    }

    fn rendered_from(bytes: &[u8], root: &str, changed: &[&str]) -> String {
        mapped_from(bytes, root, None, changed)
    }

    fn mapped_from(bytes: &[u8], root: &str, map: Option<&[u8]>, changed: &[&str]) -> String {
        reached_from(bytes, root, map, None, changed)
    }

    fn reached_from(bytes: &[u8], root: &str, map: Option<&[u8]>, reach: Option<&[u8]>, changed: &[&str]) -> String {
        let members = workspace(bytes).unwrap();
        let map = map.map(|m| path_map(m, &members).unwrap());
        let reach = reach.map(|r| reach_doc(r, &members, &targets(bytes, &members).unwrap(), root).unwrap_or_else(|e| panic!("{}", e.message)));
        let inputs = Inputs { base: "1".repeat(40), head: "2".repeat(40), metadata: sha256::hex(bytes) };
        render(&inputs, &members, root, map.as_ref(), reach.as_ref(), &owned(changed))
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the golden workspace with the `targets`
    // only a run under `--reach` reads: a build script, an untested example and a doctest among them
    fn golden_ws_with_targets() -> Vec<u8> {
        let mut v: Value = serde_json::from_slice(&golden_ws()).unwrap();
        for p in v["packages"].as_array_mut().unwrap() {
            let name = p["name"].as_str().unwrap().to_string();
            let dir = if name == "inner" { "crates/outer/inner".to_string() } else { format!("crates/{}", name) };
            let at = |kind: &str, target_name: &str, src: &str, test: bool, doctest: bool| target(WS, target_name, kind, &format!("{}/{}", dir, src), test, doctest);
            p["targets"] = match name.as_str() {
                "app" => json!([at("bin", "app", "src/main.rs", true, false), at("test", "e2e", "tests/e2e.rs", true, false)]),
                "inner" => json!([
                    at("lib", "inner", "src/lib.rs", true, true),
                    at("test", "parse", "tests/parse.rs", true, false),
                    at("test", "print", "tests/print.rs", true, false),
                    at("example", "demo", "examples/demo.rs", false, false),
                    at("custom-build", "build-script-build", "build.rs", false, false),
                ]),
                n => json!([at("lib", n, "src/lib.rs", true, true), at("test", "api", "tests/api.rs", true, false)]),
            };
        }
        serde_json::to_vec(&v).unwrap()
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the refined golden's changed paths under
    // reach.json: one a target of `inner` names, one no entry of `app` names
    const REFINED: &[&str] = &["crates/app/assets/logo.svg", "crates/outer/inner/tests/data/case.json"];

    fn golden_names() -> impl Iterator<Item = &'static str> {
        GOLDENS.iter().map(|g| g.0).chain(KEYED.iter().map(|g| g.0)).chain(["refined.json"])
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the keyed goldens: the golden workspace
    // under `ws`, once with a changed path outside it and once under path-map.json
    const KEYED: &[(&str, bool, &[&str])] = &[
        ("root.json", false, &["README.md", "ws/crates/util/src/lib.rs"]),
        ("mapped.json", true, &["tools/gen.rs", "ws/crates/app/src/main.rs", "ws/fixtures/shared/case.json"]),
    ];

    const GOLDENS: &[(&str, &[&str])] = &[
        ("plan.json", &["crates/core/src/lib.rs"]),
        ("empty.json", &[]),
        ("outside-only.json", &["docs/guide.md", "ci/run.sh"]),
        ("lock-omitted.json", &["crates/util/src/lib.rs", "Cargo.lock"]),
        ("nested.json", &["crates/outer/inner/src/lib.rs"]),
        ("rename.json", &["crates/util/src/moved.rs", "crates/app/src/moved.rs"]),
    ];

    const MALFORMED: &[(&str, &str)] = &[
        ("contract-major.json", "/properties/contract/pattern"),
        ("no-full-stage.json", "/properties/stages/minItems"),
        ("full-first.json", "/properties/stages/prefixItems"),
        ("dependent-without-of.json", "/properties/stages/prefixItems/0/$ref/properties/units/items/$ref/else"),
        ("metadata-digest.json", "/properties/inputs/properties/metadata/$ref/pattern"),
        ("omitted-with-units.json", "/properties/stages/prefixItems/0/$ref/then"),
        ("scoped-key-missing.json", "/properties/stages/prefixItems/0/$ref/required"),
        ("unscoped-reason.json", "/properties/unscoped/items/properties/reason/enum"),
        ("omitted-unexplained.json", OMITTED_RULE),
        ("mapped-without-map.json", "/else/not"),
        ("targets-without-reach.json", REACH_RULE),
        ("targets-empty.json", "/properties/stages/prefixItems/0/$ref/properties/units/items/$ref/properties/targets/minItems"),
    ];

    const OMITTED_RULE: &str = "omitted is the sorted distinct trigger reasons of unscoped";

    const REACH_RULE: &str = "a unit carries targets only where inputs.reach is present";

    fn contract_file(name: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/contracts/test-scope-plan/v1").join(name);
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {}", p.display(), e))
    }

    fn contract_json(name: &str) -> Value {
        serde_json::from_str(&contract_file(name)).unwrap_or_else(|e| panic!("{} is no JSON: {}", name, e))
    }

    fn fault(args: &[&str]) -> Fault {
        emit(&owned(args)).expect_err("a refusal")
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — each golden is the renderer's bytes for its
    // fixed changed paths, and the unreadable document's error document is error.json
    #[test]
    fn each_golden_is_the_renderers_bytes() {
        let _knobs = crate::knobenv::lock();
        for (name, changed) in GOLDENS {
            let got = rendered_from(&golden_ws(), "", changed);
            assert_eq!(got, contract_file(name), "docs/contracts/test-scope-plan/v1/{} is stale; the renderer now writes:\n{}", name, got);
        }
        for (name, mapped, changed) in KEYED {
            let map = mapped.then(|| contract_file("path-map.json"));
            let got = mapped_from(&golden_ws(), "ws", map.as_deref().map(str::as_bytes), changed);
            assert_eq!(got, contract_file(name), "docs/contracts/test-scope-plan/v1/{} is stale; the renderer now writes:\n{}", name, got);
        }
        let got = reached_from(&golden_ws_with_targets(), "", None, Some(contract_file("reach.json").as_bytes()), REFINED);
        assert_eq!(got, contract_file("refined.json"), "docs/contracts/test-scope-plan/v1/refined.json is stale; the renderer now writes:\n{}", got);
        let err = fault(&["no/such/metadata.json"]);
        assert_eq!(err.kind, Kind::Input);
        assert_eq!(format!("{}\n", err.stdout.unwrap_or_default()), contract_file("error.json"));
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a malformed argument vector and a refused
    // `--root` exit 2 with the error document, before any document is read
    #[test]
    fn the_argument_grammar_and_a_refused_root_exit_2() {
        let _knobs = crate::knobenv::lock();
        let shapes: &[&[&str]] = &[
            &[],
            &["--bogus", "-"],
            &["a.json", "b.json"],
            &["-", "-"],
            &["--base"],
            &["--head", "", "-"],
            &["--root", "x", "--root", "y", "-"],
            &["--map", "a.json", "--map", "b.json", "-"],
            &["--map", "", "-"],
            &["--reach", "a.json", "--reach", "b.json", "-"],
            &["--reach", "", "-"],
        ];
        for args in shapes {
            let e = fault(args);
            assert_eq!(e.kind, Kind::Usage, "{:?}: {}", args, e.message);
            assert!(e.message.ends_with(USAGE), "{:?}: {}", args, e.message);
            assert_eq!(e.stdout.as_deref(), Some(r#"{"contract":"1.0.0","error":"usage"}"#));
        }
        for root in ["/abs", "\\abs", "C:/abs", "a/../b", ".."] {
            let e = fault(&["--root", root, "-"]);
            assert_eq!(e.kind, Kind::Refused, "{}: {}", root, e.message);
            assert_eq!(e.status(), 2);
            assert_eq!(e.stdout.as_deref(), Some(r#"{"contract":"1.0.0","error":"refused"}"#));
        }
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a document breaking a rule of the shared
    // reader is an `input` fault, and the arm prints the error document for it
    #[test]
    fn a_broken_document_prints_the_input_error_document() {
        let _knobs = crate::knobenv::lock();
        let mut v: Value = serde_json::from_slice(&golden_ws()).unwrap();
        v["version"] = json!(2);
        let file = crate::scratch::temp(format!("cw-test-scope-doc-{}.json", std::process::id()));
        std::fs::write(&file, serde_json::to_vec(&v).unwrap()).unwrap();
        let e = fault(&[&file.display().to_string()]);
        let _ = std::fs::remove_file(&file);
        assert_eq!((e.kind, e.status()), (Kind::Input, 3));
        assert!(e.contains("no `version` of 1"), "{}", e.message);
        assert_eq!(e.stdout.as_deref(), Some(r#"{"contract":"1.0.0","error":"input"}"#));
    }


    // spec: evidence-kit/SPEC.md §The test-scope plan — each path-map rule broken is an `input`
    // fault naming it, and an unreadable map is one too
    #[test]
    fn each_path_map_rule_is_an_input_fault_naming_it() {
        let _knobs = crate::knobenv::lock();
        let members = workspace(&golden_ws()).unwrap();
        let cases: &[(&str, &str)] = &[
            ("not json", "is not JSON"),
            ("[]", "is not one JSON object"),
            (r#"{"":["core"]}"#, "has an empty key"),
            (r#"{"/abs":["core"]}"#, "has the absolute key '/abs'"),
            (r#"{"C:/abs":["core"]}"#, "has the absolute key 'C:/abs'"),
            (r#"{"fixtures/":["core"]}"#, "which ends in /"),
            (r#"{"a/./b":["core"]}"#, "holds a . or .. component"),
            (r#"{"a/../b":["core"]}"#, "holds a . or .. component"),
            (r#"{"a":[]}"#, "not a non-empty array of member names"),
            (r#"{"a":"core"}"#, "not a non-empty array of member names"),
            (r#"{"a":[1]}"#, "a member name that is not a string"),
            (r#"{"a":["core","core"]}"#, "names member 'core' twice under the key 'a'"),
            (r#"{"a":["ghost"]}"#, "names 'ghost' under the key 'a', which is no member's name"),
        ];
        for (bytes, rule) in cases {
            let e = path_map(bytes.as_bytes(), &members).err().unwrap_or_else(|| panic!("{} was accepted", bytes));
            assert_eq!(e.kind, Kind::Input, "{}", rule);
            assert!(e.contains(rule), "wanted '{}' in: {}", rule, e.message);
        }
        let file = crate::scratch::temp(format!("cw-test-scope-map-{}.json", std::process::id()));
        std::fs::write(&file, golden_ws()).unwrap();
        let e = fault(&["--map", "no/such/map.json", &file.display().to_string()]);
        let _ = std::fs::remove_file(&file);
        assert_eq!((e.kind, e.status()), (Kind::Input, 3));
        assert!(e.contains("cannot read the path map no/such/map.json"), "{}", e.message);
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a mapped path under no member, under another
    // member and outside `--root` each scopes its members and is listed; a trigger stays a trigger;
    // `inputs.root` is written exactly where the root is below the top
    #[test]
    fn a_mapped_path_scopes_its_members_and_is_listed() {
        let map = br#"{"crates/core/fixtures":["app"],"ws/crates/util/data.json":["core","inner"],"Cargo.lock":["cli"]}"#;
        let ws = |p: &str| format!("ws/{}", p);
        let plan = mapped_from(&golden_ws(), "ws", Some(map), &[&ws("crates/util/data.json")]);
        assert_eq!(
            units(&plan),
            [
                "core changed ws/crates/util/data.json",
                "inner changed ws/crates/util/data.json",
                "util changed ws/crates/util/data.json",
                "app dependent util",
                "harness dependent core",
                "outer dependent inner",
            ],
            "a path under util mapped to core and inner scopes all three"
        );
        let v: Value = serde_json::from_str(&plan).unwrap();
        assert_eq!(v["mapped"], json!([{"members": ["core", "inner"], "path": "ws/crates/util/data.json"}]));
        assert_eq!(v["inputs"]["map"], json!(sha256::hex(map)));
        assert_eq!((v["contract"].as_str(), v["inputs"]["root"].as_str()), (Some("1.1.0"), Some("ws")));

        let plan = mapped_from(&golden_ws(), "", Some(map), &["crates/core/fixtures/a/b.json", "crates/core/fixturesx", "docs/x.md"]);
        let v: Value = serde_json::from_str(&plan).unwrap();
        assert_eq!(
            v["mapped"],
            json!([{"members": ["app"], "path": "crates/core/fixtures/a/b.json"}]),
            "a key names its path at a component boundary"
        );
        assert_eq!(v["unscoped"], json!([{"path": "docs/x.md", "reason": "no-member"}]));
        assert!(v["inputs"].get("root").is_none(), "no root is recorded at the top");
        assert_eq!(v["contract"], json!("1.1.0"), "a map alone raises the contract");

        let plan = mapped_from(&golden_ws(), "", Some(map), &["Cargo.lock"]);
        let v: Value = serde_json::from_str(&plan).unwrap();
        assert_eq!(v["stages"][0]["omitted"], json!(["lock"]), "a mapped trigger stays a trigger");
        assert_eq!(v["mapped"], json!([{"members": ["cli"], "path": "Cargo.lock"}]));

        let plan = mapped_from(&golden_ws(), "", Some(b"{}"), &[]);
        let v: Value = serde_json::from_str(&plan).unwrap();
        assert_eq!(v["mapped"], json!([]), "an unused map lists no path, and is still recorded");

        let plan = rendered_from(&golden_ws(), "", &["crates/core/src/lib.rs"]);
        assert_eq!(plan, contract_file("plan.json"), "a run at the top without a map writes 1.0.0 as it always did");
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the deepest member directory at a component
    // boundary owns a path, and a root package owns what no other member does
    #[test]
    fn a_path_maps_to_its_deepest_member_at_a_component_boundary() {
        let m = workspace(&golden_ws()).unwrap();
        let name = |p: &str| match classify(&m, "", p) {
            Class::Member(i) => m[i].name.clone(),
            c => format!("{:?}", c),
        };
        assert_eq!(name("crates/outer/inner/src/lib.rs"), "inner");
        assert_eq!(name("crates/outer/src/lib.rs"), "outer");
        assert_eq!(name("crates/outer/innerx/lib.rs"), "outer");
        assert_eq!(name("crates/core2/src/lib.rs"), "NoMember");
        assert_eq!(name("crates/corefile"), "NoMember");
        let rooted = doc(WS, vec![pkg(WS, "top", "", &[]), pkg(WS, "sub", "sub", &[("top", None, Some(""))])]);
        let m = workspace(&rooted).unwrap();
        assert_eq!(m[1].edges, vec![(0, EdgeKind::Normal)], "a path dependency on the root package is an edge");
        assert_eq!(classify(&m, "", "src/main.rs"), Class::Member(0));
        assert_eq!(classify(&m, "", "sub/src/lib.rs"), Class::Member(1));
        assert_eq!(classify(&m, "", "Cargo.toml"), Class::Trigger("workspace-manifest"), "a root package's manifest is the workspace's");
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the classes in order: each trigger at the
    // root and above it, a path under no member, and a path outside the root left unread
    #[test]
    fn each_path_falls_in_the_first_class_that_holds_it() {
        let bytes = doc("/r/a/ws", vec![pkg("/r/a/ws", "core", "crates/core", &[])]);
        let m = workspace(&bytes).unwrap();
        let cases = [
            ("a/ws/Cargo.lock", Class::Trigger("lock")),
            ("a/ws/Cargo.toml", Class::Trigger("workspace-manifest")),
            ("a/ws/rust-toolchain.toml", Class::Trigger("toolchain")),
            ("a/rust-toolchain", Class::Trigger("toolchain")),
            ("rust-toolchain.toml", Class::Trigger("toolchain")),
            ("a/ws/.cargo/config.toml", Class::Trigger("toolchain")),
            (".cargo/config.toml", Class::Trigger("toolchain")),
            ("a/.cargo/sub/x", Class::Trigger("toolchain")),
            ("a/ws/crates/core/src/lib.rs", Class::Member(0)),
            ("a/ws/crates/core/.cargo/config.toml", Class::Member(0)),
            ("a/ws/crates/core/rust-toolchain", Class::Member(0)),
            ("a/ws/docs/guide.md", Class::NoMember),
            ("a/ws/crates/Cargo.lock", Class::NoMember),
            ("Cargo.lock", Class::Outside),
            ("a/Cargo.toml", Class::Outside),
            ("b/rust-toolchain", Class::Outside),
            ("b/.cargo/config.toml", Class::Outside),
            ("a/wsx/src/lib.rs", Class::Outside),
        ];
        for (p, want) in cases {
            assert_eq!(classify(&m, "a/ws", p), want, "{}", p);
        }
        let plan: Value = serde_json::from_str(&rendered_from(&bytes, "a/ws", &["README.md", "a/ws/docs/guide.md"])).unwrap();
        assert_eq!(plan["unscoped"], json!([{"path": "a/ws/docs/guide.md", "reason": "no-member"}]), "a path outside the root is not read");
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a workspace for the reach document's cases:
    // `lib` with every kind of target, `side` beside it, and `user` over it
    fn reach_ws(user_edge: Option<&str>) -> Vec<u8> {
        let mut v: Value = serde_json::from_slice(&doc(
            WS,
            vec![pkg(WS, "lib", "lib", &[]), pkg(WS, "mid", "mid", &[("lib", None, Some("lib"))]), pkg(WS, "user", "user", &[("mid", user_edge, Some("mid"))]), pkg(WS, "side", "side", &[])],
        ))
        .unwrap();
        v["packages"][0]["targets"] = json!([
            target(WS, "lib", "lib", "lib/src/lib.rs", true, true),
            target(WS, "tool", "bin", "lib/src/bin/tool.rs", true, false),
            target(WS, "one", "test", "lib/tests/one.rs", true, false),
            target(WS, "two", "test", "lib/tests/two.rs", true, false),
            target(WS, "demo", "example", "lib/examples/demo.rs", false, false),
            target(WS, "build-script-build", "custom-build", "lib/gen/build.rs", false, false),
        ]);
        for (i, n) in [(1, "mid"), (2, "user"), (3, "side")] {
            v["packages"][i]["targets"] = json!([target(WS, n, "lib", &format!("{}/src/lib.rs", n), true, false), target(WS, "t", "test", &format!("{}/tests/t.rs", n), true, false)]);
        }
        serde_json::to_vec(&v).unwrap()
    }

    const REACH: &str = r#"{
        "lib": {
            "lib/lib": ["lib/src/lib.rs", "lib/src/shared", "lib/src/gated.rs", "lib/gen"],
            "doc/lib": ["lib/src/lib.rs", "lib/src/shared"],
            "bin/tool": ["lib/src/bin/tool.rs", "lib/src/shared", "lib/Cargo.toml"],
            "test/one": ["lib/src/lib.rs", "lib/src/shared", "lib/tests/one.rs", "lib/tests/common", "lib/tests/data"],
            "test/two": ["lib/src/lib.rs", "lib/src/shared", "lib/tests/two.rs", "lib/tests/common"]
        },
        "side": {"lib/side": ["side/src"], "test/t": ["side/tests"]},
        "user": {"lib/user": ["user/src"], "test/t": ["user/tests"]}
    }"#;

    // spec: evidence-kit/SPEC.md §The test-scope plan — what the plan runs of one package: its
    // targets where the unit is refined, and `whole` where it is not
    fn run_of(plan: &str, package: &str) -> Vec<String> {
        let v: Value = serde_json::from_str(plan).unwrap();
        let units = v["stages"][0]["units"].as_array().unwrap();
        let u = units.iter().find(|u| u["package"] == package).unwrap_or_else(|| panic!("no unit for {} in {}", package, plan));
        assert_eq!(u["args"], json!(["-p", package]), "a unit's own args stay the package's");
        match u.get("targets") {
            None => vec!["whole".into()],
            Some(ts) => ts.as_array().unwrap().iter().map(|t| format!("{}/{}", t["kind"].as_str().unwrap(), t["target"].as_str().unwrap())).collect(),
        }
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — each kind of change once where the narrower
    // plan holds every target whose entry reaches it, and once where the reach is not stated and the
    // unit stays at the package
    #[test]
    fn each_kind_of_change_is_refined_only_where_its_reach_is_stated() {
        let cases: &[(&str, &[&str], &[&str])] = &[
            ("a source file every target reads is the whole package", &["lib/src/shared/mod.rs"], &["whole"]),
            ("a shared module all but the binary read", &["lib/src/lib.rs"], &["doc/lib", "lib/lib", "test/one", "test/two"]),
            ("a module no entry names", &["lib/src/orphan.rs"], &["whole"]),
            ("a feature-gated file one entry names", &["lib/src/gated.rs"], &["lib/lib"]),
            ("a feature-gated file no entry names", &["lib/src/gated_other.rs"], &["whole"]),
            ("a test helper both tests read", &["lib/tests/common/mod.rs"], &["test/one", "test/two"]),
            ("a test helper no entry names", &["lib/tests/helpers.rs"], &["whole"]),
            ("a non-source file one test reads", &["lib/tests/data/in.csv"], &["test/one"]),
            ("a non-source file no entry names", &["lib/templates/a.txt"], &["whole"]),
            ("a file beside a named directory, never under it", &["lib/tests/database.csv"], &["whole"]),
            ("the build script, though an entry names it", &["lib/gen/build.rs"], &["whole"]),
            ("a file beside the build script an entry names", &["lib/gen/table.txt"], &["lib/lib"]),
            ("the member's manifest, though an entry names it", &["lib/Cargo.toml"], &["whole"]),
            ("two changes unite their targets", &["lib/tests/two.rs", "lib/src/bin/tool.rs"], &["bin/tool", "test/two"]),
            ("one unnamed change beside a named one", &["lib/tests/two.rs", "lib/notes.md"], &["whole"]),
            ("an example no entry names", &["lib/examples/demo.rs"], &["whole"]),
        ];
        for (what, changed, want) in cases {
            let plan = reached_from(&reach_ws(None), "", None, Some(REACH.as_bytes()), changed);
            assert_eq!(run_of(&plan, "lib"), *want, "{}", what);
            assert_eq!(run_of(&plan, "mid"), ["whole"], "{}: a dependent stays whole", what);
            let v: Value = serde_json::from_str(&plan).unwrap();
            assert_eq!((v["contract"].as_str(), v["inputs"]["reach"].as_str()), (Some("1.2.0"), Some(sha256::hex(REACH.as_bytes()).as_str())), "{}", what);
        }
        let (named, unnamed) = (r#"{"lib":{"test/one":["lib"]}}"#, r#"{"side":{"lib/side":["side"]}}"#);
        assert_eq!(run_of(&reached_from(&reach_ws(None), "", None, Some(named.as_bytes()), &["lib/x"]), "lib"), ["whole"], "every unlisted target runs, so one listed target is no narrowing");
        assert_eq!(run_of(&reached_from(&reach_ws(None), "", None, Some(unnamed.as_bytes()), &["lib/x"]), "lib"), ["whole"], "a member the document does not name");
        let unlisted = r#"{"lib":{"test/one":["lib/tests"],"test/two":["lib/src","lib/tests/two.rs"]}}"#;
        assert_eq!(
            run_of(&reached_from(&reach_ws(None), "", None, Some(unlisted.as_bytes()), &["lib/tests/one.rs"]), "lib"),
            ["bin/tool", "doc/lib", "lib/lib", "test/one"],
            "an unlisted target runs"
        );
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a lockfile, a workspace manifest or a
    // toolchain file omits the stage under a reach document as without one
    #[test]
    fn a_trigger_omits_the_stage_under_a_reach_document_and_records_it() {
        for (p, reason) in [("Cargo.lock", "lock"), ("Cargo.toml", "workspace-manifest"), (".cargo/config.toml", "toolchain")] {
            let v: Value = serde_json::from_str(&reached_from(&reach_ws(None), "", None, Some(REACH.as_bytes()), &["lib/tests/one.rs", p])).unwrap();
            assert_eq!(v["stages"][0], json!({"kind": "scoped", "omitted": [reason], "units": []}));
            assert_eq!(v["inputs"]["reach"], json!(sha256::hex(REACH.as_bytes())));
        }
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a changed member that depends on another
    // changed one stays whole, over a last hop of any kind, and an unrelated one is still refined
    #[test]
    fn a_changed_member_under_another_changed_one_stays_whole() {
        for edge in [None, Some("dev"), Some("build")] {
            let plan = reached_from(&reach_ws(edge), "", None, Some(REACH.as_bytes()), &["lib/tests/one.rs", "side/tests/t.rs", "user/tests/t.rs"]);
            assert_eq!(run_of(&plan, "user"), ["whole"], "{:?}: user reaches lib through mid", edge);
            assert_eq!(run_of(&plan, "lib"), ["test/one"], "{:?}: lib depends on nothing changed", edge);
            assert_eq!(run_of(&plan, "side"), ["test/t"], "{:?}: side is apart", edge);
            let alone = reached_from(&reach_ws(edge), "", None, Some(REACH.as_bytes()), &["user/tests/t.rs"]);
            assert_eq!(run_of(&alone, "user"), ["test/t"], "{:?}: user changed alone is refined", edge);
        }
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a mapped path that names the member keeps
    // it whole, alone and beside a path its entries name; one that names another leaves it refined
    #[test]
    fn a_mapped_path_keeps_the_member_it_names_whole() {
        let map = br#"{"docs/spec.md":["lib"],"lib/tests/data":["side"]}"#;
        let run = |changed: &[&str], package: &str| run_of(&reached_from(&reach_ws(None), "", Some(map), Some(REACH.as_bytes()), changed), package);
        assert_eq!(run(&["docs/spec.md"], "lib"), ["whole"]);
        assert_eq!(run(&["docs/spec.md", "lib/tests/one.rs"], "lib"), ["whole"]);
        assert_eq!(run(&["lib/tests/data/x"], "lib"), ["test/one"]);
        assert_eq!(run(&["lib/tests/data/x"], "side"), ["whole"]);
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a changed path no member owns, or one a
    // sibling owns, is no part of the refinement: it is listed, and the refined unit's targets are
    // read from the member's own paths alone
    #[test]
    fn a_path_no_member_owns_is_listed_and_leaves_the_refinement() {
        let v = reached_from(&reach_ws(None), "", None, Some(REACH.as_bytes()), &["lib/tests/one.rs", "shared/case.json"]);
        assert_eq!(run_of(&v, "lib"), ["test/one"]);
        let v: Value = serde_json::from_str(&v).unwrap();
        assert_eq!(v["unscoped"], json!([{"path": "shared/case.json", "reason": "no-member"}]));
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — each reach-document rule broken is an
    // `input` fault naming it, an unreadable document among them
    #[test]
    fn each_reach_rule_is_an_input_fault_naming_it() {
        let _knobs = crate::knobenv::lock();
        let bytes = golden_ws_with_targets();
        let members = workspace(&bytes).unwrap();
        let of = targets(&bytes, &members).unwrap();
        let shape = "a value that is not a non-empty array of distinct strings";
        let cases: &[(&str, &str)] = &[
            ("not json", "is not JSON"),
            ("[]", "is not one JSON object"),
            (r#"{"ghost":{"lib/ghost":["x"]}}"#, "has the key 'ghost', which is no member's name"),
            (r#"{"core":[]}"#, "gives member 'core' a value that is not a non-empty object"),
            (r#"{"core":{}}"#, "gives member 'core' a value that is not a non-empty object"),
            (r#"{"core":{"test/ghost":["crates/core/src"]}}"#, "gives member 'core' the key 'test/ghost', which is none of its test targets"),
            (r#"{"core":{"api":["crates/core/src"]}}"#, "the key 'api', which is none of its test targets"),
            (r#"{"inner":{"example/demo":["crates/outer/inner/src"]}}"#, "the key 'example/demo', which is none of its test targets"),
            (r#"{"core":{"lib/core":[]}}"#, shape),
            (r#"{"core":{"lib/core":"crates/core/src"}}"#, shape),
            (r#"{"core":{"lib/core":[1]}}"#, shape),
            (r#"{"core":{"lib/core":["crates/core/src","crates/core/src"]}}"#, shape),
            (r#"{"core":{"lib/core":[""]}}"#, "has an empty path under 'lib/core' of member 'core'"),
            (r#"{"core":{"lib/core":["/abs"]}}"#, "has the absolute path '/abs'"),
            (r#"{"core":{"lib/core":["crates/core/"]}}"#, "has the path 'crates/core/', which ends in /"),
            (r#"{"core":{"lib/core":["crates/core/./src"]}}"#, "holds a . or .. component"),
            (r#"{"core":{"lib/core":["crates/core/../util"]}}"#, "holds a . or .. component"),
            (r#"{"core":{"lib/core":["crates/util/src"]}}"#, "the path 'crates/util/src', which does not belong to that member"),
            (r#"{"core":{"lib/core":["docs"]}}"#, "the path 'docs', which does not belong to that member"),
            (r#"{"core":{"lib/core":["crates"]}}"#, "the path 'crates', which does not belong to that member"),
            (r#"{"outer":{"lib/outer":["crates/outer/inner"]}}"#, "the path 'crates/outer/inner', which does not belong to that member"),
            (r#"{"core":{"test/api":["crates/core/src"]}}"#, "gives 'test/api' of member 'core' no path naming its own source file 'crates/core/tests/api.rs'"),
            (r#"{"core":{"lib/core":["crates/core/tests"]}}"#, "no path naming its own source file 'crates/core/src/lib.rs'"),
            (r#"{"inner":{"doc/inner":["crates/outer/inner/tests"]}}"#, "gives 'doc/inner' of member 'inner' no path naming its own source file"),
        ];
        for (text, rule) in cases {
            let e = reach_doc(text.as_bytes(), &members, &of, "").err().unwrap_or_else(|| panic!("{} was accepted", text));
            assert_eq!(e.kind, Kind::Input, "{}", rule);
            assert!(e.contains(rule), "wanted '{}' in: {}", rule, e.message);
        }
        let own = |root: &str, text: &str| reach_doc(text.as_bytes(), &members, &of, root).map(|_| ()).map_err(|e| e.message);
        assert_eq!(own("", r#"{"core":{"lib/core":["crates/core"]},"outer":{"lib/outer":["crates/outer"]}}"#), Ok(()), "a member's own directory is its path");
        assert_eq!(own("ws", r#"{"core":{"lib/core":["ws/crates/core/src"]}}"#), Ok(()));
        assert!(own("ws", r#"{"core":{"lib/core":["crates/core/src"]}}"#).is_err_and(|e| e.contains("does not belong")), "a path outside --root");

        let rooted = doc(WS, vec![pkg(WS, "top", "", &[])]);
        let m = workspace(&rooted).unwrap();
        let t = vec![vec![Target { name: "top".into(), kinds: vec!["lib".into()], src: None, test: true, doctest: true }]];
        assert!(reach_doc(br#"{"top":{"lib/top":["native"]}}"#, &m, &t, "native").is_ok(), "a root package's directory is --root itself");

        let file = crate::scratch::temp(format!("cw-test-scope-reach-{}.json", std::process::id()));
        std::fs::write(&file, &bytes).unwrap();
        let e = fault(&["--reach", "no/such/reach.json", &file.display().to_string()]);
        let _ = std::fs::remove_file(&file);
        assert_eq!((e.kind, e.status()), (Kind::Input, 3));
        assert!(e.contains("cannot read the reach document no/such/reach.json"), "{}", e.message);
        assert_eq!(e.stdout.as_deref(), Some(r#"{"contract":"1.0.0","error":"input"}"#));
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the metadata document's `targets` is asked
    // for under `--reach` alone
    #[test]
    fn a_document_without_targets_is_refused_only_under_reach() {
        let _knobs = crate::knobenv::lock();
        let file = crate::scratch::temp(format!("cw-test-scope-targets-{}.json", std::process::id()));
        std::fs::write(&file, golden_ws()).unwrap();
        let path = file.display().to_string();
        let under = fault(&["--reach", "no/such/reach.json", &path]);
        let without = plan(&owned(&["--base", "HEAD", &path]));
        let _ = std::fs::remove_file(&file);
        assert!(under.contains("gives member 'core' no `targets` array, which --reach needs"), "{}", under.message);
        assert!(without.err().is_none_or(|e| !e.contains("targets")), "without --reach no target is asked for");
        assert!(workspace(&golden_ws()).is_ok());
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a library's six crate kinds are one `lib`,
    // its doctests one `doc`, and a tested target no list spells is refused
    #[test]
    fn a_members_test_targets_are_spelled_as_the_test_list_spells_them() {
        let t = |kinds: &[&str], test: bool, doctest: bool| Target { name: "x".into(), kinds: owned(kinds), src: None, test, doctest };
        let spell = |of: &[Target]| test_targets("m", of).map(|v| v.into_iter().map(|(k, n)| format!("{}/{}", k, n)).collect::<Vec<String>>()).map_err(|e| e.message);
        for k in LIBRARY {
            assert_eq!(spell(&[t(&[k], true, true)]), Ok(owned(&["doc/x", "lib/x"])), "{}", k);
        }
        assert_eq!(spell(&[t(&["cdylib", "rlib"], true, false)]), Ok(owned(&["lib/x"])));
        assert_eq!(spell(&[t(&["lib"], false, true)]), Ok(owned(&["doc/x"])));
        assert_eq!(spell(&[t(&["bin"], true, true), t(&["bench"], true, false), t(&["example"], true, false), t(&["test"], true, false)]), Ok(owned(&["bench/x", "bin/x", "example/x", "test/x"])));
        assert_eq!(spell(&[t(&["custom-build"], false, false), t(&["test"], false, false)]), Ok(vec![]));
        assert!(spell(&[t(&["novel"], true, false)]).is_err_and(|e| e.contains("the kind 'novel', which no test list spells")));
    }

    fn units(plan: &str) -> Vec<String> {
        let v: Value = serde_json::from_str(plan).unwrap();
        v["stages"][0]["units"]
            .as_array()
            .unwrap()
            .iter()
            .map(|u| {
                let companion = u.get("of").or_else(|| u.get("path")).and_then(Value::as_str).unwrap_or_default();
                format!("{} {} {}", u["package"].as_str().unwrap(), u["reason"].as_str().unwrap(), companion)
            })
            .collect()
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a normal or build edge carries the reach on
    // and a dev edge ends it; changed by name, then dependents by hops and name, each once
    #[test]
    fn a_dev_edge_is_only_a_last_hop_and_the_order_is_hops_then_name() {
        let bytes = doc(
            WS,
            vec![
                pkg(WS, "a", "a", &[]),
                pkg(WS, "b", "b", &[("a", None, Some("a"))]),
                pkg(WS, "c", "c", &[("b", Some("build"), Some("b"))]),
                pkg(WS, "d", "d", &[("c", Some("dev"), Some("c"))]),
                pkg(WS, "e", "e", &[("d", None, Some("d"))]),
                pkg(WS, "f", "f", &[("a", Some("dev"), Some("a"))]),
                pkg(WS, "g", "g", &[("f", None, Some("f"))]),
                pkg(WS, "h", "h", &[("c", None, Some("c")), ("b", None, Some("b"))]),
                pkg(WS, "i", "i", &[("a", None, Some("a")), ("b", Some("dev"), Some("b"))]),
                pkg(WS, "z", "z", &[("a", None, Some("a"))]),
            ],
        );
        let got = units(&rendered_from(&bytes, "", &["z/src/lib.rs", "a/src/lib.rs", "a/Cargo.toml"]));
        assert_eq!(
            got,
            [
                "a changed a/Cargo.toml",
                "z changed z/src/lib.rs",
                "b dependent a",
                "f dependent a",
                "i dependent a",
                "c dependent b",
                "h dependent b",
                "d dependent c",
            ]
        );
    }

    fn git_in(dir: &std::path::Path, args: &[&str]) -> String {
        let mut full = vec!["-C", dir.to_str().expect("a UTF-8 scratch path"), "-c", "user.name=t", "-c", "user.email=t@e.test", "-c", "commit.gpgsign=false"];
        full.extend_from_slice(args);
        let done = proc::run(&programs::GIT, &full).expect("git did not run");
        let out = done.stdout().unwrap_or_else(|| panic!("git {:?}: {:?}", args, done.failure_report()));
        String::from_utf8_lossy(out).trim().to_string()
    }

    fn put(dir: &std::path::Path, rel: &str, body: &str) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a workspace under `ws/` whose head commit
    // renames a file across members, deletes one from a surviving member, drops a member the merge
    // base holds and edits a manifest that depended on it, with an uncommitted edit beside
    fn scratch(tag: &str) -> (crate::scratch::Scratch, String, String) {
        let dir = crate::scratch::temp(format!("cw-test-scope-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        git_in(&dir, &["init", "-q"]);
        put(&dir, "README.md", "r\n");
        put(&dir, "ws/Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
        for m in ["a", "b", "c", "d", "e", "old"] {
            put(&dir, &format!("ws/crates/{}/Cargo.toml", m), &format!("[package]\nname = \"{}\"\n", m));
            put(&dir, &format!("ws/crates/{}/src/lib.rs", m), "\n");
        }
        put(&dir, "ws/crates/a/src/moved.rs", "moved\n");
        put(&dir, "ws/crates/c/src/gone.rs", "gone\n");
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "base"]);
        let base = git_in(&dir, &["rev-parse", "HEAD"]);
        git_in(&dir, &["mv", "ws/crates/a/src/moved.rs", "ws/crates/b/src/moved.rs"]);
        git_in(&dir, &["rm", "-q", "ws/crates/c/src/gone.rs"]);
        git_in(&dir, &["rm", "-q", "-r", "ws/crates/old"]);
        put(&dir, "ws/crates/d/Cargo.toml", "[package]\nname = \"d\"\n# no longer depends on old\n");
        put(&dir, "README.md", "r2\n");
        git_in(&dir, &["commit", "-q", "-am", "head"]);
        let head = git_in(&dir, &["rev-parse", "HEAD"]);
        put(&dir, "ws/crates/e/src/lib.rs", "uncommitted\n");
        put(&dir, "ws/crates/f/Cargo.toml", "[package]\nname = \"f\"\n");
        (dir, base, head)
    }

    fn scratch_doc(dir: &std::path::Path, members: &[&str]) -> Vec<u8> {
        let ws = format!("{}/ws", walk::cross_arg(&dir.display().to_string()));
        doc(&ws, members.iter().map(|m| pkg(&ws, m, &format!("crates/{}", m), &[("e", None, Some("crates/e"))])).collect())
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the corpus's changed paths over a head
    // commit: a rename counts on both sides, a delete counts toward its surviving member, a member
    // only the merge base holds maps to none, and the uncommitted edit is not read
    #[test]
    fn a_head_commits_renames_deletes_and_dropped_member_scope_as_stated() {
        let _knobs = crate::knobenv::lock();
        let (dir, base, head) = scratch("plan");
        let top = dir.display().to_string();
        let b = since_base::resolve_at(top, Some(&base), Some("HEAD")).expect("resolves");
        let bytes = scratch_doc(&dir, &["a", "b", "c", "d", "e"]);
        let members = workspace(&bytes).unwrap();
        let plan = plan_from(&b, "ws", &bytes, &members, None, None);
        let stray = scratch_doc(&dir, &["a", "f"]);
        let refused = plan_from(&b, "ws", &stray, &workspace(&stray).unwrap(), None, None);
        let _ = std::fs::remove_dir_all(&dir);
        let plan = plan.expect("a plan");
        let v: Value = serde_json::from_str(&plan).unwrap();
        assert_eq!(v["contract"], json!("1.1.0"), "a root below the top is recorded");
        assert_eq!(v["inputs"]["root"], json!("ws"));
        assert_eq!(v["inputs"]["base"], json!(base));
        assert_eq!(v["inputs"]["head"], json!(head));
        assert_eq!(v["inputs"]["metadata"], json!(sha256::hex(&bytes)));
        assert_eq!(
            units(&plan),
            [
                "a changed ws/crates/a/src/moved.rs",
                "b changed ws/crates/b/src/moved.rs",
                "c changed ws/crates/c/src/gone.rs",
                "d changed ws/crates/d/Cargo.toml",
            ],
            "e's uncommitted edit is not read, and e depends on none of them"
        );
        assert_eq!(
            v["unscoped"],
            json!([
                {"path": "ws/crates/old/Cargo.toml", "reason": "no-member"},
                {"path": "ws/crates/old/src/lib.rs", "reason": "no-member"},
            ])
        );
        let e = refused.expect_err("f's manifest is untracked");
        assert_eq!(e.kind, Kind::Input);
        assert!(e.contains("member 'f' at ws/crates/f, which holds no Cargo.toml in the head commit"), "{}", e.message);
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — a renamed or deleted file is refined where an
    // entry names the path the base held, and keeps the package where none does
    #[test]
    fn a_renamed_or_deleted_file_is_refined_only_where_its_old_path_is_named() {
        let _knobs = crate::knobenv::lock();
        let (dir, base, _) = scratch("reach");
        let b = since_base::resolve_at(dir.display().to_string(), Some(&base), Some("HEAD")).expect("resolves");
        let ws = format!("{}/ws", walk::cross_arg(&dir.display().to_string()));
        let mut v: Value = serde_json::from_slice(&scratch_doc(&dir, &["a", "b", "c", "d", "e"])).unwrap();
        for (p, m) in v["packages"].as_array_mut().unwrap().iter_mut().zip(["a", "b", "c", "d", "e"]) {
            p["targets"] = json!([target(&ws, m, "lib", &format!("crates/{}/src/lib.rs", m), true, false), target(&ws, "t", "test", &format!("crates/{}/tests/t.rs", m), true, false)]);
        }
        let bytes = serde_json::to_vec(&v).unwrap();
        let members = workspace(&bytes).unwrap();
        let run = |reach: &str| {
            let r = reach_doc(reach.as_bytes(), &members, &targets(&bytes, &members).unwrap(), "ws").unwrap_or_else(|e| panic!("{}", e.message));
            let plan = plan_from(&b, "ws", &bytes, &members, None, Some(&r)).expect("a plan");
            ["a", "b", "c", "d"].map(|m| run_of(&plan, m).join(" "))
        };
        let by_dir = |m: &str| format!(r#""{m}":{{"lib/{m}":["ws/crates/{m}/src"],"test/t":["ws/crates/{m}/tests"]}}"#);
        let by_file = |m: &str| format!(r#""{m}":{{"lib/{m}":["ws/crates/{m}/src/lib.rs"],"test/t":["ws/crates/{m}/tests/t.rs"]}}"#);
        let of = |f: &dyn Fn(&str) -> String| format!("{{{}}}", ["a", "b", "c", "d"].map(f).join(","));
        let (named, silent) = (run(&of(&by_dir)), run(&of(&by_file)));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(named, ["lib/a", "lib/b", "lib/c", "whole"], "both sides of the rename and the deleted file under a named directory; d's manifest keeps it whole");
        assert_eq!(silent, ["whole", "whole", "whole", "whole"], "a document that names only the files left cannot say who read the moved one");
    }

    fn resolve_ref<'a>(root: &'a Value, r: &str) -> &'a Value {
        r.strip_prefix("#/").expect("a local $ref").split('/').fold(root, |at, seg| &at[seg])
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the rules schema.json states, read as the
    // keyword locations a plan fails; a keyword the schema gains and this reader lacks panics
    fn eval(root: &Value, s: &Value, v: &Value, loc: &str, out: &mut Vec<String>) {
        if *s == Value::Bool(false) {
            out.push(loc.to_string());
            return;
        }
        let s = s.as_object().expect("a schema object");
        for (k, sub) in s {
            let at = format!("{}/{}", loc, k);
            let broken = match k.as_str() {
                "$ref" => {
                    eval(root, resolve_ref(root, sub.as_str().unwrap()), v, &at, out);
                    false
                }
                "type" => !match sub.as_str().unwrap() {
                    "object" => v.is_object(),
                    "array" => v.is_array(),
                    "string" => v.is_string(),
                    t => panic!("the rules reader knows no type '{}'", t),
                },
                "const" => v != sub,
                "enum" => !sub.as_array().unwrap().contains(v),
                "pattern" => v.as_str().is_some_and(|t| !Ere::compile(sub.as_str().unwrap()).unwrap().is_match(t)),
                "required" => v.as_object().is_some_and(|o| sub.as_array().unwrap().iter().any(|n| !o.contains_key(n.as_str().unwrap()))),
                "properties" => {
                    for (n, ps) in sub.as_object().unwrap() {
                        if let Some(x) = v.as_object().and_then(|o| o.get(n)) {
                            eval(root, ps, x, &format!("{}/{}", at, n), out);
                        }
                    }
                    false
                }
                "prefixItems" => {
                    for (i, (ps, x)) in sub.as_array().unwrap().iter().zip(v.as_array().into_iter().flatten()).enumerate() {
                        eval(root, ps, x, &format!("{}/{}", at, i), out);
                    }
                    false
                }
                "items" => {
                    let skip = s.get("prefixItems").and_then(Value::as_array).map_or(0, Vec::len);
                    for x in v.as_array().into_iter().flatten().skip(skip) {
                        eval(root, sub, x, &at, out);
                    }
                    false
                }
                "minItems" => v.as_array().is_some_and(|a| (a.len() as u64) < sub.as_u64().unwrap()),
                "maxItems" => v.as_array().is_some_and(|a| (a.len() as u64) > sub.as_u64().unwrap()),
                "uniqueItems" => v.as_array().is_some_and(|a| a.iter().enumerate().any(|(i, x)| a[..i].contains(x))),
                "if" => {
                    let mut probe = Vec::new();
                    eval(root, sub, v, &at, &mut probe);
                    let branch = if probe.is_empty() { "then" } else { "else" };
                    if let Some(b) = s.get(branch) {
                        eval(root, b, v, &format!("{}/{}", loc, branch), out);
                    }
                    false
                }
                "not" => {
                    let mut probe = Vec::new();
                    eval(root, sub, v, &at, &mut probe);
                    probe.is_empty()
                }
                "then" | "else" | "$schema" | "$id" | "$defs" | "title" | "description" => false,
                k => panic!("the rules reader knows no keyword '{}'", k),
            };
            if broken {
                out.push(at);
            }
        }
    }

    fn failures(schema: &Value, plan: &Value) -> Vec<String> {
        let mut out = Vec::new();
        eval(schema, schema, plan, "", &mut out);
        let triggers: BTreeSet<&str> = plan["unscoped"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|u| u["reason"].as_str())
            .filter(|r| ["lock", "toolchain", "workspace-manifest"].contains(r))
            .collect();
        let scoped = plan["stages"].as_array().into_iter().flatten().find(|s| s["kind"] == "scoped");
        let omitted: Vec<&str> = scoped.and_then(|s| s["omitted"].as_array()).into_iter().flatten().filter_map(Value::as_str).collect();
        if omitted != triggers.into_iter().collect::<Vec<&str>>() {
            out.push(OMITTED_RULE.to_string());
        }
        let refined = scoped.and_then(|s| s["units"].as_array()).into_iter().flatten().any(|u| u.get("targets").is_some());
        if refined && plan["inputs"].get("reach").is_none() {
            out.push(REACH_RULE.to_string());
        }
        out
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the goldens break no rule, and each
    // malformed plan breaks exactly the one its name says
    #[test]
    fn the_goldens_keep_every_rule_and_each_malformed_plan_breaks_its_own() {
        let schema = contract_json("schema.json");
        for name in golden_names() {
            assert_eq!(failures(&schema, &contract_json(name)), Vec::<String>::new(), "{}", name);
        }
        for (name, rule) in MALFORMED {
            let got = failures(&schema, &contract_json(&format!("malformed/{}", name)));
            assert!(!got.is_empty() && got.iter().all(|l| l.starts_with(rule)), "malformed/{} breaks {:?}, not only {}", name, got, rule);
        }
    }

    // spec: evidence-kit/SPEC.md §The test shards — the reader the split and the stack merge share
    // reads every golden and refuses each malformed plan breaking a rule it holds, at that rule
    #[test]
    fn the_reader_refuses_each_malformed_plan_it_holds_a_rule_for() {
        for name in golden_names() {
            assert!(read(contract_file(name).as_bytes()).is_ok(), "{}", name);
        }
        let held = [
            ("contract-major.json", "no `contract` of major 1"),
            ("no-full-stage.json", "exactly two stages"),
            ("full-first.json", "no scoped stage first"),
            ("metadata-digest.json", "no `inputs.metadata`"),
            ("unscoped-reason.json", "no `reason` among"),
            ("targets-empty.json", "gives the unit 'inner' a `targets` that is not a non-empty array of objects"),
        ];
        for (name, rule) in held {
            let e = read(contract_file(&format!("malformed/{}", name)).as_bytes()).err().unwrap_or_else(|| panic!("malformed/{} was read", name));
            assert!(e.contains(rule), "malformed/{}: wanted '{}' in: {}", name, rule, e);
        }
        let mut v = contract_json("plan.json");
        v["stages"][1] = json!({"kind": "scoped"});
        assert!(read(format!("{}\n", v).as_bytes()).err().is_some_and(|e| e.contains("no full stage second")));

        assert_eq!(read(contract_file("refined.json").as_bytes()).ok().map(|s| s.refined), Some(owned(&["inner"])));
        assert_eq!(read(contract_file("plan.json").as_bytes()).ok().map(|s| s.refined), Some(vec![]));
        let whole = json!({"args": ["-p", "inner", "--lib"], "kind": "lib", "target": "inner"});
        let edits: [(&str, Value); 6] = [
            ("kind", json!("unit")),
            ("kind", json!(null)),
            ("target", json!(1)),
            ("args", json!("-p inner")),
            ("args", json!(["-p", 1])),
            ("args", json!(null)),
        ];
        for (key, value) in edits {
            let mut v = contract_json("refined.json");
            let mut t = whole.clone();
            t[key] = value;
            v["stages"][0]["units"][1]["targets"] = json!([whole, t]);
            let e = read(format!("{}\n", v).as_bytes()).err().unwrap_or_else(|| panic!("a target with {} was read", t));
            assert!(e.contains("gives the unit 'inner' a `targets` that is not"), "{}", e);
        }
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the schema's property names and `required`
    // sets are the fields the renderer writes, so neither moves without the other
    #[test]
    fn the_schema_names_the_fields_the_renderer_writes() {
        let schema = contract_json("schema.json");
        let keys = |v: &Value| v.as_object().expect("an object").keys().cloned().collect::<BTreeSet<String>>();
        let required = |s: &Value| s["required"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<BTreeSet<String>>();
        let both = |s: &Value| (keys(&s["properties"]), required(s));
        let defs = &schema["$defs"];
        let (mut unit_union, mut unit_common): (BTreeSet<String>, Option<BTreeSet<String>>) = (BTreeSet::new(), None);
        let (mut doc_union, mut doc_common, mut in_union, mut in_common) = (BTreeSet::new(), None::<BTreeSet<String>>, BTreeSet::new(), None::<BTreeSet<String>>);
        for name in golden_names() {
            let p = contract_json(name);
            doc_union.extend(keys(&p));
            doc_common = Some(doc_common.map_or_else(|| keys(&p), |c| c.intersection(&keys(&p)).cloned().collect()));
            in_union.extend(keys(&p["inputs"]));
            in_common = Some(in_common.map_or_else(|| keys(&p["inputs"]), |c| c.intersection(&keys(&p["inputs"])).cloned().collect()));
            for m in p.get("mapped").and_then(Value::as_array).into_iter().flatten() {
                assert_eq!(both(&schema["properties"]["mapped"]["items"]), (keys(m), keys(m)), "{}: a mapped entry", name);
            }
            assert_eq!(both(&defs["scoped"]), (keys(&p["stages"][0]), keys(&p["stages"][0])), "{}: the scoped stage", name);
            assert_eq!(both(&defs["full"]), (keys(&p["stages"][1]), keys(&p["stages"][1])), "{}: the full stage", name);
            for u in p["unscoped"].as_array().unwrap() {
                assert_eq!(both(&schema["properties"]["unscoped"]["items"]), (keys(u), keys(u)), "{}: an unscoped entry", name);
            }
            for u in p["stages"][0]["units"].as_array().unwrap() {
                unit_union.extend(keys(u));
                unit_common = Some(unit_common.map_or_else(|| keys(u), |c| c.intersection(&keys(u)).cloned().collect()));
            }
        }
        assert_eq!(both(&defs["unit"]), (unit_union, unit_common.unwrap_or_default()), "a unit's keys");
        assert_eq!(both(&schema), (doc_union, doc_common.unwrap_or_default()), "the plan's keys");
        assert_eq!(both(&schema["properties"]["inputs"]), (in_union, in_common.unwrap_or_default()), "inputs");
    }
}
