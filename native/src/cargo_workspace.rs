// spec: evidence-kit/SPEC.md §The test-scope plan — the `cargo metadata --no-deps` document read
// strictly into members with directories and typed internal edges, and the owner rule; shared with
// gate-sdk/SPEC.md §The since-base corpus' `--emit stale-literals`
use crate::exit::Fault;
use crate::walk;
use serde_json::Value;
use std::io::Read;

// spec: evidence-kit/SPEC.md §The test-scope plan — `--root` is repository-relative: an absolute
// root or one holding `..` refuses, and `.` is the repository's top
pub fn root_of(raw: &str) -> Result<String, Fault> {
    if walk::path_root(raw).is_some() {
        return Err(Fault::refused(format!("--root '{}' is absolute — name the workspace's directory relative to the repository's top", raw)));
    }
    let segs: Vec<&str> = raw.split(['/', '\\']).filter(|s| !s.is_empty() && *s != ".").collect();
    if segs.contains(&"..") {
        return Err(Fault::refused(format!("--root '{}' holds '..' — name a directory inside the repository", raw)));
    }
    Ok(segs.join("/"))
}

pub fn rel_join(parts: &[&str]) -> String {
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
pub enum EdgeKind {
    Normal,
    Dev,
    Build,
}

#[derive(Debug)]
pub struct Member {
    pub name: String,
    pub dir: String,
    pub edges: Vec<(usize, EdgeKind)>,
}

pub fn bad(rule: impl Into<String>) -> Fault {
    Fault::input(format!("the metadata document {}", rule.into()))
}

fn text<'a>(v: &'a Value, key: &str, what: &str) -> Result<&'a str, Fault> {
    v.get(key).and_then(Value::as_str).ok_or_else(|| bad(format!("gives {} no `{}` string", what, key)))
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the document read strictly: every rule it
// breaks is an `input` fault naming the rule, never a read that scopes everything
pub fn workspace(bytes: &[u8]) -> Result<Vec<Member>, Fault> {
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

// spec: evidence-kit/SPEC.md §The test-scope plan — a target of a member, `src` relative to the
// workspace root and None outside it
#[derive(Debug, PartialEq)]
pub struct Target {
    pub name: String,
    pub kinds: Vec<String>,
    pub src: Option<String>,
    pub test: bool,
    pub doctest: bool,
}

// spec: evidence-kit/SPEC.md §The test-scope plan — each member's targets in `members`' order, the
// one more rule a run under `--reach` holds the document to; `workspace` asks for none of it
pub fn targets(bytes: &[u8], members: &[Member]) -> Result<Vec<Vec<Target>>, Fault> {
    let doc: Value = serde_json::from_slice(bytes).map_err(|e| bad(format!("is not JSON: {}", e)))?;
    let ws_root = text(&doc, "workspace_root", "the workspace")?;
    let packages = doc.get("packages").and_then(Value::as_array).ok_or_else(|| bad("has no `packages` array"))?;
    let mut out = Vec::new();
    for m in members {
        let of = packages
            .iter()
            .find(|p| p.get("name").and_then(Value::as_str) == Some(&m.name))
            .and_then(|p| p.get("targets"))
            .and_then(Value::as_array)
            .ok_or_else(|| bad(format!("gives member '{}' no `targets` array, which --reach needs", m.name)))?;
        let mut targets = Vec::new();
        for t in of {
            if !t.is_object() {
                return Err(bad(format!("holds a target of member '{}' that is not an object", m.name)));
            }
            let name = text(t, "name", &format!("a target of member '{}'", m.name))?;
            let what = format!("the target '{}' of member '{}'", name, m.name);
            let src = text(t, "src_path", &what)?;
            let kinds = t
                .get("kind")
                .and_then(Value::as_array)
                .filter(|a| !a.is_empty())
                .and_then(|a| a.iter().map(|k| k.as_str().map(str::to_string)).collect::<Option<Vec<String>>>())
                .ok_or_else(|| bad(format!("gives {} no `kind` that is a non-empty array of strings", what)))?;
            let flag = |k: &str| t.get(k).and_then(Value::as_bool).ok_or_else(|| bad(format!("gives {} no `{}` boolean", what, k)));
            targets.push(Target { name: name.to_string(), kinds, src: dir_in(ws_root, src), test: flag("test")?, doctest: flag("doctest")? });
        }
        out.push(targets);
    }
    Ok(out)
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the member whose directory is a path's deepest
// prefix at a component boundary
pub fn owner(members: &[Member], rel: &str) -> Option<usize> {
    members
        .iter()
        .enumerate()
        .filter(|(_, m)| m.dir.is_empty() || walk::under(&m.dir, rel))
        .max_by_key(|(_, m)| m.dir.split('/').filter(|s| !s.is_empty()).count())
        .map(|(i, _)| i)
}

// spec: evidence-kit/SPEC.md §The test-scope plan — the document from a file, or stdin for `-`
pub fn read_doc(arg: &str) -> Result<Vec<u8>, Fault> {
    let mut bytes = Vec::new();
    if arg == "-" {
        std::io::stdin()
            .read_to_end(&mut bytes)
            .map_err(|e| Fault::input(format!("cannot read the metadata document from standard input: {}", e)))?;
        return Ok(bytes);
    }
    std::fs::read(arg).map_err(|e| Fault::input(format!("cannot read the metadata document {}: {}", arg, e)))
}

// spec: evidence-kit/SPEC.md §The test-scope plan — a hand-written document for a reader's tests, so
// they run where no cargo is installed
#[cfg(test)]
pub mod fixture {
    use serde_json::{json, Value};

    pub fn under_ws(ws: &str, dir: &str) -> String {
        if dir.is_empty() { ws.to_string() } else { format!("{}/{}", ws, dir) }
    }

    pub fn pkg(ws: &str, name: &str, dir: &str, deps: &[(&str, Option<&str>, Option<&str>)]) -> Value {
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

    pub fn target(ws: &str, name: &str, kind: &str, src: &str, test: bool, doctest: bool) -> Value {
        json!({"name": name, "kind": [kind], "src_path": under_ws(ws, src), "test": test, "doctest": doctest})
    }

    pub fn doc(ws: &str, pkgs: Vec<Value>) -> Vec<u8> {
        let ids: Vec<Value> = pkgs.iter().map(|p| p["id"].clone()).collect();
        let d = json!({"packages": pkgs, "resolve": null, "version": 1, "workspace_members": ids, "workspace_root": ws});
        serde_json::to_vec(&d).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::{doc, pkg, target};
    use super::*;
    use crate::exit::Kind;
    use serde_json::json;

    const WS: &str = "/work/ws";

    fn pair() -> Vec<u8> {
        doc(WS, vec![pkg(WS, "core", "crates/core", &[("serde", None, None)]), pkg(WS, "util", "crates/util", &[("core", None, Some("crates/core"))])])
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — `--root` relative to the top, `.` its top
    #[test]
    fn a_root_reads_relative_to_the_top() {
        assert_eq!(root_of(".").unwrap(), "");
        assert_eq!(root_of("./native/").unwrap(), "native");
        assert_eq!(root_of("a\\b").unwrap(), "a/b");
        for root in ["/abs", "\\abs", "C:/abs", "a/../b", ".."] {
            assert_eq!(root_of(root).unwrap_err().status(), 2, "{}", root);
        }
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — every document rule broken is an `input`
    // fault naming it
    #[test]
    fn each_document_rule_is_an_input_fault_naming_it() {
        let edit = |f: &dyn Fn(&mut Value)| {
            let mut v: Value = serde_json::from_slice(&pair()).unwrap();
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
            assert!(e.message.contains(rule), "wanted '{}' in: {}", rule, e.message);
        }
        let m = workspace(&pair()).unwrap();
        assert_eq!((m[0].dir.as_str(), m[1].edges.clone()), ("crates/core", vec![(0, EdgeKind::Normal)]), "an external dependency is no edge");
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the `targets` rule is asked for apart: a
    // document without one is read as before, and each part it breaks is an `input` fault naming it
    #[test]
    fn the_targets_rule_is_asked_for_apart_and_names_what_it_breaks() {
        let mut v: Value = serde_json::from_slice(&pair()).unwrap();
        v["packages"][0]["targets"] = json!([target(WS, "core", "lib", "crates/core/src/lib.rs", true, true), target(WS, "far", "custom-build", "../far.rs", false, false)]);
        v["packages"][1]["targets"] = json!([]);
        let read = |v: &Value| {
            let b = serde_json::to_vec(v).unwrap();
            let m = workspace(&b).expect("the workspace reader asks for no targets");
            targets(&b, &m)
        };
        let got = read(&v).unwrap();
        assert_eq!((got[0][0].src.as_deref(), got[0][0].test, got[0][0].doctest), (Some("crates/core/src/lib.rs"), true, true));
        assert_eq!(got[1], []);
        type Edit = fn(&mut Value);
        let cases: &[(Edit, &str)] = &[
            (|p| drop(p.as_object_mut().unwrap().remove("targets")), "gives member 'core' no `targets` array"),
            (|p| p["targets"] = json!({}), "gives member 'core' no `targets` array"),
            (|p| p["targets"][0] = json!("core"), "holds a target of member 'core' that is not an object"),
            (|p| p["targets"][0]["name"] = json!(1), "gives a target of member 'core' no `name` string"),
            (|p| p["targets"][0]["src_path"] = json!(null), "gives the target 'core' of member 'core' no `src_path` string"),
            (|p| p["targets"][0]["kind"] = json!([]), "no `kind` that is a non-empty array of strings"),
            (|p| p["targets"][0]["kind"] = json!(["lib", 1]), "no `kind` that is a non-empty array of strings"),
            (|p| p["targets"][0]["test"] = json!("yes"), "no `test` boolean"),
            (|p| drop(p["targets"][0].as_object_mut().unwrap().remove("doctest")), "no `doctest` boolean"),
        ];
        for (edit, rule) in cases {
            let mut v = v.clone();
            edit(&mut v["packages"][0]);
            let e = read(&v).expect_err(rule);
            assert_eq!(e.kind, Kind::Input, "{}", rule);
            assert!(e.message.contains(rule), "wanted '{}' in: {}", rule, e.message);
        }
    }

    // spec: evidence-kit/SPEC.md §The test-scope plan — the deepest member directory at a component
    // boundary owns a path, and a root package owns what no other member does
    #[test]
    fn a_path_is_owned_by_its_deepest_member() {
        let m = workspace(&doc(WS, vec![pkg(WS, "top", "", &[]), pkg(WS, "outer", "o", &[]), pkg(WS, "inner", "o/i", &[])])).unwrap();
        let name = |p: &str| owner(&m, p).map(|i| m[i].name.as_str());
        assert_eq!(name("o/i/src/lib.rs"), Some("inner"));
        assert_eq!(name("o/ix/lib.rs"), Some("outer"));
        assert_eq!(name("src/main.rs"), Some("top"));
        let m = workspace(&pair()).unwrap();
        assert_eq!(owner(&m, "crates/corefile"), None);
    }
}
