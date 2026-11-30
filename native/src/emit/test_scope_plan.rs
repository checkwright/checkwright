// spec: evidence-kit/SPEC.md §The test-scope plan — a Rust workspace's tests ordered for a branch:
// the changed packages and their dependents as a scoped stage, then the full suite
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Emit` minted for a machine caller alone, so it
// prints the error document at 2 and 3 with no `--json` option
use crate::exit::{self, Fault};
use crate::since_base::{self, Base};
use crate::{sha256, walk};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

pub const KNOBS: &[&str] = &[since_base::KNOB];

pub const CONTRACT: &str = "1.0.0";

// spec: evidence-kit/SPEC.md §The test-scope plan — the version a plan carrying `inputs.root`,
// `inputs.map` or `mapped` is written at
pub const CONTRACT_KEYED: &str = "1.1.0";

pub const USAGE: &str = "usage: --emit test-scope-plan [--base <ref>] [--head <rev>] [--root <dir>] [--map <file>] (<metadata> | -)";

struct Args {
    base: Option<String>,
    head: Option<String>,
    root: Option<String>,
    map: Option<String>,
    doc: String,
}

fn parse(args: &[String]) -> Result<Args, Fault> {
    let (mut base, mut head, mut root, mut map, mut doc) = (None, None, None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() {
            "--base" => &mut base,
            "--head" => &mut head,
            "--root" => &mut root,
            "--map" => &mut map,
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
    Ok(Args { base, head, root, map, doc })
}

// spec: evidence-kit/SPEC.md §The test-scope plan — `--root` is repository-relative: an absolute
// root or one holding `..` refuses, and `.` is the repository's top
fn root_of(raw: &str) -> Result<String, Fault> {
    if walk::path_root(raw).is_some() {
        return Err(Fault::refused(format!("--root '{}' is absolute — name the workspace's directory relative to the repository's top", raw)));
    }
    let segs: Vec<&str> = raw.split(['/', '\\']).filter(|s| !s.is_empty() && *s != ".").collect();
    if segs.contains(&"..") {
        return Err(Fault::refused(format!("--root '{}' holds '..' — name a directory inside the repository", raw)));
    }
    Ok(segs.join("/"))
}

fn rel_join(parts: &[&str]) -> String {
    parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<&str>>().join("/")
}

// spec: evidence-kit/SPEC.md §The test-scope plan — a document path read with `\` as `/`, relative
// to the workspace root, the empty path for the root itself; None outside it
fn dir_in(ws_root: &str, p: &str) -> Option<String> {
    let (ws_root, p) = (ws_root.replace('\\', "/"), p.replace('\\', "/"));
    if !walk::at_or_under(&ws_root, &p) {
        return None;
    }
    let rel = walk::rel_under(&ws_root, &p).unwrap_or("");
    Some(rel.split('/').filter(|s| !s.is_empty() && *s != ".").collect::<Vec<&str>>().join("/"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgeKind {
    Normal,
    Dev,
    Build,
}

#[derive(Debug)]
struct Member {
    name: String,
    dir: String,
    edges: Vec<(usize, EdgeKind)>,
}

fn bad(rule: impl Into<String>) -> Fault {
    Fault::input(format!("the metadata document {}", rule.into()))
}

fn text<'a>(v: &'a Value, key: &str, what: &str) -> Result<&'a str, Fault> {
    v.get(key).and_then(Value::as_str).ok_or_else(|| bad(format!("gives {} no `{}` string", what, key)))
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the document read strictly: every rule it
// breaks is an `input` fault naming the rule, never a plan that scopes everything
fn workspace(bytes: &[u8]) -> Result<Vec<Member>, Fault> {
    let doc: Value = serde_json::from_slice(bytes).map_err(|e| bad(format!("is not JSON: {}", e)))?;
    if !doc.is_object() {
        return Err(bad("is not one JSON object"));
    }
    if doc.get("version").and_then(Value::as_u64) != Some(1) {
        return Err(bad("has no `version` of 1 — make it with --format-version 1"));
    }
    let ws_root = text(&doc, "workspace_root", "the workspace")?;
    let ids: Vec<&str> = match doc.get("workspace_members").and_then(Value::as_array) {
        Some(a) => a.iter().map(|m| m.as_str().ok_or_else(|| bad("lists a workspace member that is not a string"))).collect::<Result<_, _>>()?,
        None => return Err(bad("has no `workspace_members` array of strings")),
    };
    if ids.is_empty() {
        return Err(bad("lists no workspace member"));
    }
    let packages = doc.get("packages").and_then(Value::as_array).ok_or_else(|| bad("has no `packages` array"))?;
    let mut by_id: Vec<(&str, &Value)> = Vec::new();
    for p in packages {
        if !p.is_object() {
            return Err(bad("holds a package that is not an object"));
        }
        let id = text(p, "id", "a package")?;
        if !ids.contains(&id) {
            return Err(bad(format!("holds package '{}', which is no workspace member — make it with --no-deps", id)));
        }
        by_id.push((id, p));
    }
    let mut members: Vec<Member> = Vec::new();
    let mut raw_deps: Vec<&Vec<Value>> = Vec::new();
    for id in &ids {
        let mut found = by_id.iter().filter(|(i, _)| i == id);
        let Some((_, p)) = found.next() else {
            return Err(bad(format!("names workspace member '{}', the id of no package", id)));
        };
        if found.next().is_some() {
            return Err(bad(format!("names workspace member '{}', the id of more than one package", id)));
        }
        let name = text(p, "name", "a package")?;
        if members.iter().any(|m| m.name == name) {
            return Err(bad(format!("gives two workspace members the name '{}'", name)));
        }
        let manifest = text(p, "manifest_path", "a package")?;
        let cut = manifest.rfind(['/', '\\']);
        let (parent, file) = match cut {
            Some(i) => (&manifest[..i], &manifest[i + 1..]),
            None => ("", manifest),
        };
        let dir = (file == "Cargo.toml").then(|| dir_in(ws_root, parent)).flatten().ok_or_else(|| {
            bad(format!("gives member '{}' the manifest_path '{}', which is no Cargo.toml inside workspace_root '{}'", name, manifest, ws_root))
        })?;
        let deps = p
            .get("dependencies")
            .and_then(Value::as_array)
            .ok_or_else(|| bad(format!("gives member '{}' no `dependencies` array", name)))?;
        members.push(Member { name: name.to_string(), dir, edges: Vec::new() });
        raw_deps.push(deps);
    }
    for (at, deps) in raw_deps.iter().enumerate() {
        let mut edges: Vec<(usize, EdgeKind)> = Vec::new();
        for d in deps.iter() {
            let what = format!("a dependency of member '{}'", members[at].name);
            if !d.is_object() {
                return Err(bad(format!("holds {} that is not an object", what)));
            }
            text(d, "name", &what)?;
            let kind = match d.get("kind") {
                Some(Value::Null) => EdgeKind::Normal,
                Some(Value::String(k)) if k == "dev" => EdgeKind::Dev,
                Some(Value::String(k)) if k == "build" => EdgeKind::Build,
                _ => return Err(bad(format!("gives {} a `kind` other than null, \"dev\" or \"build\"", what))),
            };
            let path = match d.get("path") {
                None => continue,
                Some(Value::String(s)) => s.as_str(),
                Some(_) => return Err(bad(format!("gives {} a `path` that is not a string", what))),
            };
            let Some(dir) = dir_in(ws_root, path) else { continue };
            if let Some(t) = members.iter().position(|m| m.dir == dir) {
                if t != at {
                    edges.push((t, kind));
                }
            }
        }
        members[at].edges = edges;
    }
    Ok(members)
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the member whose directory is a path's deepest
// prefix at a component boundary
fn owner(members: &[Member], rel: &str) -> Option<usize> {
    members
        .iter()
        .enumerate()
        .filter(|(_, m)| m.dir.is_empty() || walk::under(&m.dir, rel))
        .max_by_key(|(_, m)| m.dir.split('/').filter(|s| !s.is_empty()).count())
        .map(|(i, _)| i)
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

// spec: evidence-kit/SPEC.md §The test-scope plan — the map read strictly against the fed
// document's members: every rule it breaks is an `input` fault naming the rule
fn path_map(bytes: &[u8], members: &[Member]) -> Result<PathMap, Fault> {
    let doc: Value = serde_json::from_slice(bytes).map_err(|e| bad_map(format!("is not JSON: {}", e)))?;
    let obj = doc.as_object().ok_or_else(|| bad_map("is not one JSON object"))?;
    let mut keys = Vec::new();
    for (k, v) in obj {
        if k.is_empty() {
            return Err(bad_map("has an empty key"));
        }
        if walk::path_root(k).is_some() {
            return Err(bad_map(format!("has the absolute key '{}' — name a path relative to the repository's top", k)));
        }
        if k.ends_with('/') {
            return Err(bad_map(format!("has the key '{}', which ends in / — name the directory without it", k)));
        }
        if k.split('/').any(|s| s == "." || s == "..") {
            return Err(bad_map(format!("has the key '{}', which holds a . or .. component", k)));
        }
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
fn render(inputs: &Inputs, members: &[Member], root: &str, map: Option<&PathMap>, changed: &[String]) -> String {
    let mut paths: Vec<&String> = changed.iter().collect();
    paths.sort();
    paths.dedup();
    let mut first: BTreeMap<usize, &str> = BTreeMap::new();
    let mut unscoped: Vec<(&str, &str)> = Vec::new();
    let mut omitted: BTreeSet<&str> = BTreeSet::new();
    let mut mapped: Vec<(&str, Vec<&str>)> = Vec::new();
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
            units.push(unit(&members[*m].name, "changed", ("path", first[m])));
        }
        // spec: evidence-kit/SPEC.md §The test-scope plan — the reach over normal and build edges
        // alone, since a dev edge ends it
        let mut reach: Vec<Option<usize>> = vec![None; members.len()];
        let mut frontier: Vec<usize> = changed_members.clone();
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
    let keyed = !root.is_empty() || map.is_some();
    doc.insert("contract".into(), if keyed { CONTRACT_KEYED } else { CONTRACT }.into());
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
    let units = scoped.get("units").and_then(Value::as_array).ok_or("gives its scoped stage no `units` array")?.len();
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
    Ok(ScopeRead { base, head, root, mapped, no_member, omitted, units })
}

fn read_map(file: &str) -> Result<Vec<u8>, Fault> {
    std::fs::read(file).map_err(|e| Fault::input(format!("cannot read the path map {}: {}", file, e)))
}

fn read_doc(arg: &str) -> Result<Vec<u8>, Fault> {
    let mut bytes = Vec::new();
    if arg == "-" {
        std::io::stdin()
            .read_to_end(&mut bytes)
            .map_err(|e| Fault::input(format!("cannot read the metadata document from standard input: {}", e)))?;
        return Ok(bytes);
    }
    std::fs::read(arg).map_err(|e| Fault::input(format!("cannot read the metadata document {}: {}", arg, e)))
}

// spec: evidence-kit/SPEC.md §The test-scope plan — each member's directory under `--root` holds a
// Cargo.toml in the head commit's tree, so a document whose member layout the head lacks is refused
fn plan_from(base: &Base, root: &str, bytes: &[u8], members: &[Member], map: Option<&PathMap>) -> Result<String, Fault> {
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
    Ok(render(&inputs, members, root, map, &changed))
}

fn plan(args: &[String]) -> Result<String, Fault> {
    let a = parse(args)?;
    let root = root_of(a.root.as_deref().unwrap_or("."))?;
    let bytes = read_doc(&a.doc)?;
    let members = workspace(&bytes)?;
    let map = a.map.as_deref().map(|f| read_map(f).and_then(|b| path_map(&b, &members))).transpose()?;
    let base = since_base::resolve(a.base.as_deref(), Some(a.head.as_deref().unwrap_or("HEAD")))?;
    plan_from(&base, &root, &bytes, &members, map.as_ref())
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
    use crate::ere::Ere;
    use crate::exit::Kind;
    use crate::{proc, programs};
    use serde_json::json;

    const WS: &str = "/work/ws";

    fn under_ws(ws: &str, dir: &str) -> String {
        if dir.is_empty() { ws.to_string() } else { format!("{}/{}", ws, dir) }
    }

    fn pkg(ws: &str, name: &str, dir: &str, deps: &[(&str, Option<&str>, Option<&str>)]) -> Value {
        let deps: Vec<Value> = deps
            .iter()
            .map(|(n, kind, path)| {
                let mut d = json!({"name": n, "kind": kind, "req": "*", "target": null});
                if let Some(p) = path {
                    d["path"] = json!(under_ws(ws, p));
                }
                d
            })
            .collect();
        json!({
            "id": format!("path+file://{}#{}@0.1.0", under_ws(ws, dir), name),
            "name": name,
            "version": "0.1.0",
            "manifest_path": format!("{}/Cargo.toml", under_ws(ws, dir)),
            "dependencies": deps,
        })
    }

    fn doc(ws: &str, pkgs: Vec<Value>) -> Vec<u8> {
        let ids: Vec<Value> = pkgs.iter().map(|p| p["id"].clone()).collect();
        let d = json!({"packages": pkgs, "resolve": null, "version": 1, "workspace_members": ids, "workspace_root": ws});
        serde_json::to_vec(&d).unwrap()
    }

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
        let members = workspace(bytes).unwrap();
        let map = map.map(|m| path_map(m, &members).unwrap());
        let inputs = Inputs { base: "1".repeat(40), head: "2".repeat(40), metadata: sha256::hex(bytes) };
        render(&inputs, &members, root, map.as_ref(), &owned(changed))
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
    ];

    const OMITTED_RULE: &str = "omitted is the sorted distinct trigger reasons of unscoped";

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
        assert_eq!(root_of(".").unwrap(), "");
        assert_eq!(root_of("./native/").unwrap(), "native");
        assert_eq!(root_of("a\\b").unwrap(), "a/b");
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — every document rule broken is an `input`
    // fault naming it, and the arm prints the error document for it
    #[test]
    fn each_document_rule_is_an_input_fault_naming_it() {
        let _knobs = crate::knobenv::lock();
        let edit = |f: &dyn Fn(&mut Value)| {
            let mut v: Value = serde_json::from_slice(&golden_ws()).unwrap();
            f(&mut v);
            serde_json::to_vec(&v).unwrap()
        };
        let cases: Vec<(Vec<u8>, &str)> = vec![
            (b"not json".to_vec(), "is not JSON"),
            (b"[]".to_vec(), "is not one JSON object"),
            (edit(&|v| v["version"] = json!(2)), "no `version` of 1"),
            (edit(&|v| v["workspace_root"] = json!(null)), "no `workspace_root` string"),
            (edit(&|v| v["workspace_members"] = json!("x")), "no `workspace_members` array"),
            (edit(&|v| v["workspace_members"][0] = json!(1)), "a workspace member that is not a string"),
            (edit(&|v| v["workspace_members"] = json!([])), "lists no workspace member"),
            (edit(&|v| v["packages"] = json!({})), "no `packages` array"),
            (edit(&|v| v["packages"][0] = json!("core")), "a package that is not an object"),
            (edit(&|v| drop(v["workspace_members"].as_array_mut().unwrap().remove(0))), "which is no workspace member"),
            (edit(&|v| v["workspace_members"].as_array_mut().unwrap().push(json!("ghost"))), "'ghost', the id of no package"),
            (
                edit(&|v| {
                    let p = v["packages"][0].clone();
                    v["packages"].as_array_mut().unwrap().push(p)
                }),
                "the id of more than one package",
            ),
            (edit(&|v| v["packages"][1]["name"] = json!("core")), "two workspace members the name 'core'"),
            (edit(&|v| v["packages"][0]["manifest_path"] = json!("/elsewhere/core/Cargo.toml")), "no Cargo.toml inside workspace_root"),
            (edit(&|v| v["packages"][0]["manifest_path"] = json!("/work/ws/crates/core/Other.toml")), "no Cargo.toml inside workspace_root"),
            (edit(&|v| drop(v["packages"][0].as_object_mut().unwrap().remove("dependencies"))), "no `dependencies` array"),
            (edit(&|v| v["packages"][0]["dependencies"][0] = json!(3)), "of member 'core' that is not an object"),
            (
                edit(&|v| drop(v["packages"][0]["dependencies"][0].as_object_mut().unwrap().remove("name"))),
                "gives a dependency of member 'core' no `name` string",
            ),
            (edit(&|v| v["packages"][0]["dependencies"][0]["kind"] = json!("weird")), "a `kind` other than null"),
            (edit(&|v| v["packages"][0]["dependencies"][0]["path"] = json!(7)), "a `path` that is not a string"),
        ];
        for (bytes, rule) in &cases {
            let e = workspace(bytes).expect_err(rule);
            assert_eq!(e.kind, Kind::Input, "{}", rule);
            assert!(e.contains(rule), "wanted '{}' in: {}", rule, e.message);
        }
        let file = std::env::temp_dir().join(format!("cw-test-scope-doc-{}.json", std::process::id()));
        std::fs::write(&file, &cases[2].0).unwrap();
        let e = fault(&[&file.display().to_string()]);
        let _ = std::fs::remove_file(&file);
        assert_eq!((e.kind, e.status()), (Kind::Input, 3));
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
        let file = std::env::temp_dir().join(format!("cw-test-scope-map-{}.json", std::process::id()));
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
    fn scratch(tag: &str) -> (std::path::PathBuf, String, String) {
        let dir = std::env::temp_dir().join(format!("cw-test-scope-{}-{}", tag, std::process::id()));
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
        let plan = plan_from(&b, "ws", &bytes, &members, None);
        let stray = scratch_doc(&dir, &["a", "f"]);
        let refused = plan_from(&b, "ws", &stray, &workspace(&stray).unwrap(), None);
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
        out
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the goldens break no rule, and each
    // malformed plan breaks exactly the one its name says
    #[test]
    fn the_goldens_keep_every_rule_and_each_malformed_plan_breaks_its_own() {
        let schema = contract_json("schema.json");
        for name in GOLDENS.iter().map(|g| g.0).chain(KEYED.iter().map(|g| g.0)) {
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
        for name in GOLDENS.iter().map(|g| g.0).chain(KEYED.iter().map(|g| g.0)) {
            assert!(read(contract_file(name).as_bytes()).is_ok(), "{}", name);
        }
        let held = [
            ("contract-major.json", "no `contract` of major 1"),
            ("no-full-stage.json", "exactly two stages"),
            ("full-first.json", "no scoped stage first"),
            ("metadata-digest.json", "no `inputs.metadata`"),
            ("unscoped-reason.json", "no `reason` among"),
        ];
        for (name, rule) in held {
            let e = read(contract_file(&format!("malformed/{}", name)).as_bytes()).err().unwrap_or_else(|| panic!("malformed/{} was read", name));
            assert!(e.contains(rule), "malformed/{}: wanted '{}' in: {}", name, rule, e);
        }
        let mut v = contract_json("plan.json");
        v["stages"][1] = json!({"kind": "scoped"});
        assert!(read(format!("{}\n", v).as_bytes()).err().is_some_and(|e| e.contains("no full stage second")));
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
        for name in GOLDENS.iter().map(|g| g.0).chain(KEYED.iter().map(|g| g.0)) {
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
