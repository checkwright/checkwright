// spec: evidence-kit/SPEC.md §The test stack — a stack of heads checked as one linear chain from a
// named base, each head's change against its parent recorded, and the bisection's first probe named
use super::merge_test_shards::{contract_ok, hex_of, integral};
use super::test_shard_plan::{self as split, CAP, MAX_SHARDS};
use crate::exit::{self, Fault};
use crate::since_base::{self, Base};
use crate::{proc, programs, sha256, walk};
use serde_json::{json, Map, Value};

pub const KNOBS: &[&str] = &[];

pub const CONTRACT: &str = "1.0.0";

// spec: evidence-kit/SPEC.md §The test stack — the minor of a plan whose base carries `refined`
const CONTRACT_REFINED: &str = "1.1.0";

pub const USAGE: &str = "usage: --emit test-stack-plan --base <rev> [--base-verdict <verdict>] <head>...";

// spec: evidence-kit/SPEC.md §The test stack — the head bound is the one `--shards` takes
pub const MAX_HEADS: usize = MAX_SHARDS as usize;

pub struct Head {
    pub head: String,
    pub parent: String,
    pub paths: Vec<String>,
}

// spec: evidence-kit/SPEC.md §The test stack — the first break of the chain from the base, named by
// its head and the rule it breaks: duplicate, parentage, off-base, gap
pub fn chain_break(base: &str, links: &[(String, Vec<String>)]) -> Option<String> {
    for (i, (head, parents)) in links.iter().enumerate() {
        let at = format!("head {} ({})", i + 1, head);
        if links[..i].iter().any(|(h, _)| h == head) {
            return Some(format!("{} breaks the chain by the duplicate rule: it is named twice", at));
        }
        let [parent] = parents.as_slice() else {
            return Some(format!("{} breaks the chain by the parentage rule: it has {} parent(s), where a stack head has one", at, parents.len()));
        };
        if i == 0 && parent != base {
            return Some(format!("{} breaks the chain by the off-base rule: its parent {} is not the base {}", at, parent, base));
        }
        if i > 0 && *parent != links[i - 1].0 {
            return Some(format!("{} breaks the chain by the gap rule: its parent {} is not the head below it, {}", at, parent, links[i - 1].0));
        }
    }
    None
}

// spec: evidence-kit/SPEC.md §The test stack — the probe over the span from head g to head r: head
// ⌊(g+r)/2⌋ anchored at head g, the base where g is 0
pub fn probe(base: &str, heads: &[String], g: usize, m: usize) -> Value {
    let anchor = if g == 0 { base } else { heads[g - 1].as_str() };
    json!({"anchor": anchor, "head": heads[m - 1]})
}

pub fn first_probe(base: &str, heads: &[String]) -> Value {
    probe(base, heads, 0, (heads.len() + 1) / 2)
}

fn unproven(commit: &str) -> Map<String, Value> {
    let mut b = Map::new();
    b.insert("commit".into(), commit.into());
    b.insert("status".into(), "unproven".into());
    b
}

fn commit_at<'a>(o: &'a Map<String, Value>, k: &str) -> Option<&'a str> {
    o.get(k).and_then(Value::as_str).filter(|s| hex_of(s, &[40, 64]))
}

// spec: evidence-kit/SPEC.md §The test stack — a base verdict proves the base where it is a full
// pass at exactly the base, and derives it where it is a stack verdict landing exactly there over a
// base itself proven or derived
pub fn base_from(commit: &str, bytes: &[u8]) -> Result<Map<String, Value>, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("is not JSON: {}", e))?;
    let o = v.as_object().ok_or("is not one JSON object")?;
    if !contract_ok(&v) {
        return Err("carries no `contract` of major 1".into());
    }
    let mut b = unproven(commit);
    b.insert("verdict".into(), sha256::hex(bytes).into());
    match (o.contains_key("stage"), o.contains_key("land")) {
        (true, false) => {
            let stage = split::read_stage(&o["stage"]).map_err(|e| format!("gives a `stage` that {}", e))?;
            if o.get("verdict").and_then(Value::as_str) != Some("pass") {
                return Err("is a test-shard verdict whose `verdict` is not pass".into());
            }
            let head = commit_at(o, "head").ok_or("gives no `head` of 40 or 64 lowercase hex digits")?;
            if head != commit {
                return Err(format!("is a test-shard verdict of head {}, not of the base {}", head, commit));
            }
            if stage.kind != "full" {
                return Err(format!("is a test-shard verdict whose stage is {}, not full: its plan never claimed the full suite", stage.kind));
            }
            let plan = o.get("plan").and_then(Value::as_str).filter(|s| hex_of(s, &[64])).ok_or("gives no `plan` digest of 64 lowercase hex digits")?;
            b.insert("plan".into(), plan.into());
            b.insert("status".into(), "proven".into());
        }
        (false, true) => {
            let land = match o.get("land") {
                Some(Value::Null) => return Err("is a test-stack verdict whose `land` is null, which lands nothing".into()),
                _ => commit_at(o, "land").ok_or("gives no `land` of 40 or 64 lowercase hex digits")?,
            };
            if land != commit {
                return Err(format!("is a test-stack verdict landing {}, not the base {}", land, commit));
            }
            let prior = o.get("base").and_then(Value::as_object).ok_or("has no `base` object")?;
            let (depth, carried) = match prior.get("status").and_then(Value::as_str) {
                Some("proven") => (1, false),
                Some("derived") => {
                    let d = prior.get("depth").and_then(integral).filter(|d| *d >= 1).ok_or("gives its derived `base` no `depth` integer of 1 or more")?;
                    let s = prior.get("scoped").and_then(Value::as_bool).ok_or("gives its derived `base` no `scoped` boolean")?;
                    (d.checked_add(1).ok_or("gives its derived `base` a `depth` with no successor")?, s)
                }
                Some("unproven") => return Err("is a test-stack verdict over an unproven base, which names no full run beneath it".into()),
                _ => return Err("gives its `base` no `status` among derived, proven, unproven".into()),
            };
            let policy = o.get("unowned").and_then(Value::as_str).filter(|p| ["full", "scoped"].contains(p)).ok_or("gives no `unowned` of full or scoped")?;
            b.insert("depth".into(), depth.into());
            b.insert("from".into(), prior["status"].clone());
            b.insert("scoped".into(), (carried || policy == "scoped").into());
            let lifted = states(o, "refined", "scoped".into()).map_err(|v| format!("gives a `refined` of {}, which is not scoped", v))?;
            let sticky = states(prior, "refined", true.into()).map_err(|v| format!("gives its `base` a `refined` of {}, which is not true", v))?;
            if lifted || sticky {
                b.insert("refined".into(), true.into());
            }
            b.insert("status".into(), "derived".into());
        }
        _ => return Err("carries both `stage` and `land` or neither, so it is neither a test-shard verdict nor a test-stack verdict".into()),
    }
    Ok(b)
}

// spec: evidence-kit/SPEC.md §The test stack — a key that states one thing or is absent
fn states(o: &Map<String, Value>, k: &str, only: Value) -> Result<bool, Value> {
    match o.get(k) {
        None => Ok(false),
        Some(v) if *v == only => Ok(true),
        Some(v) => Err(v.clone()),
    }
}

pub fn render(base: &Map<String, Value>, heads: &[Head]) -> String {
    let commit = base["commit"].as_str().unwrap_or_default();
    let names: Vec<String> = heads.iter().map(|h| h.head.clone()).collect();
    let list: Vec<Value> = heads.iter().map(|h| json!({"head": h.head, "parent": h.parent, "paths": h.paths})).collect();
    let mut doc = Map::new();
    doc.insert("base".into(), Value::Object(base.clone()));
    doc.insert("bisect".into(), first_probe(commit, &names));
    doc.insert("contract".into(), if base.contains_key("refined") { CONTRACT_REFINED } else { CONTRACT }.into());
    doc.insert("heads".into(), Value::Array(list));
    format!("{}\n", Value::Object(doc))
}

// spec: evidence-kit/SPEC.md §The test stack — each status's companions, and no other's
const COMPANIONS: &[&str] = &["depth", "from", "plan", "scoped", "verdict"];

fn companions(status: &str) -> &'static [&'static str] {
    match status {
        "proven" => &["plan", "verdict"],
        "derived" => &["depth", "from", "scoped", "verdict"],
        _ => &[],
    }
}

pub struct StackPlan {
    pub base: String,
    pub base_value: Value,
    pub heads: Vec<String>,
    pub paths: Vec<Vec<String>>,
}

fn base_ok(b: &Map<String, Value>) -> Result<String, String> {
    let commit = commit_at(b, "commit").ok_or("gives its `base` no `commit` of 40 or 64 lowercase hex digits")?;
    let status = b.get("status").and_then(Value::as_str).filter(|s| ["derived", "proven", "unproven"].contains(s)).ok_or("gives its `base` no `status` among derived, proven, unproven")?;
    let own = companions(status);
    if let Some(k) = COMPANIONS.iter().find(|k| own.contains(k) != b.contains_key(**k)) {
        return Err(format!("gives its {} `base` {} `{}`", status, if own.contains(k) { "no" } else { "a" }, k));
    }
    let refined = states(b, "refined", true.into()).map_err(|v| format!("gives its `base` a `refined` of {}, which is not true", v))?;
    if refined && status != "derived" {
        return Err(format!("gives its {} `base` a `refined`", status));
    }
    let digest = |k: &str| b.get(k).map_or(true, |x| x.as_str().is_some_and(|s| hex_of(s, &[64])));
    if !digest("verdict") || !digest("plan") {
        return Err("gives its `base` a `verdict` or `plan` that is not 64 lowercase hex digits".into());
    }
    if status == "derived" {
        let from = b["from"].as_str().filter(|f| ["derived", "proven"].contains(f)).ok_or("gives its derived `base` no `from` among derived, proven")?;
        let depth = integral(&b["depth"]).filter(|d| *d >= 1).ok_or("gives its derived `base` no `depth` integer of 1 or more")?;
        if (from == "proven") != (depth == 1) {
            return Err(format!("gives its derived `base` the depth {} from a {} base, where only a proven one is depth 1", depth, from));
        }
        b["scoped"].as_bool().ok_or("gives its derived `base` no `scoped` boolean")?;
    }
    Ok(commit.to_string())
}

// spec: evidence-kit/SPEC.md §The test stack — a stack plan read strictly, its chain and its first
// probe re-derived rather than trusted
pub fn read(bytes: &[u8]) -> Result<StackPlan, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("is not JSON: {}", e))?;
    let o = v.as_object().ok_or("is not one JSON object")?;
    if !contract_ok(&v) {
        return Err("carries no `contract` of major 1".into());
    }
    let b = o.get("base").and_then(Value::as_object).ok_or("has no `base` object")?;
    let base = base_ok(b)?;
    let list = o.get("heads").and_then(Value::as_array).filter(|a| (1..=MAX_HEADS).contains(&a.len())).ok_or_else(|| format!("has no `heads` array of 1 to {} heads", MAX_HEADS))?;
    let (mut links, mut paths) = (Vec::new(), Vec::new());
    for (i, h) in list.iter().enumerate() {
        let h = h.as_object().ok_or_else(|| format!("holds a head {} that is not an object", i + 1))?;
        let head = commit_at(h, "head").ok_or_else(|| format!("gives head {} no `head` of 40 or 64 lowercase hex digits", i + 1))?;
        let parent = commit_at(h, "parent").ok_or_else(|| format!("gives head {} no `parent` of 40 or 64 lowercase hex digits", i + 1))?;
        let p: Vec<String> = h
            .get("paths")
            .and_then(Value::as_array)
            .and_then(|a| a.iter().map(|x| x.as_str().filter(|s| !s.is_empty()).map(str::to_string)).collect::<Option<Vec<String>>>())
            .ok_or_else(|| format!("gives head {} no `paths` array of non-empty strings", i + 1))?;
        if p.windows(2).any(|w| w[0] >= w[1]) {
            return Err(format!("lists the paths of head {} out of byte order or twice", i + 1));
        }
        links.push((head.to_string(), vec![parent.to_string()]));
        paths.push(p);
    }
    if let Some(m) = chain_break(&base, &links) {
        return Err(format!("records a chain that {}", m.replacen("breaks the chain by", "breaks it by", 1)));
    }
    let heads: Vec<String> = links.into_iter().map(|(h, _)| h).collect();
    let want = first_probe(&base, &heads);
    if o.get("bisect") != Some(&want) {
        return Err(format!("gives a `bisect` other than the first probe, head {} against {}", want["head"], want["anchor"]));
    }
    Ok(StackPlan { base, base_value: Value::Object(b.clone()), heads, paths })
}

struct Args {
    base: String,
    verdict: Option<String>,
    heads: Vec<String>,
}

fn parse(args: &[String]) -> Result<Args, Fault> {
    let (mut base, mut verdict, mut heads): (Option<String>, Option<String>, Vec<String>) = (None, None, Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--base" => match it.next() {
                Some(v) if base.is_none() => base = Some(v.clone()),
                _ => return Err(Fault::usage(format!("--base takes one value, once\n{}", USAGE))),
            },
            "--base-verdict" => match it.next() {
                Some(v) if verdict.is_none() && !v.is_empty() => verdict = Some(v.clone()),
                _ => return Err(Fault::usage(format!("--base-verdict takes one non-empty value, once\n{}", USAGE))),
            },
            s if s.starts_with('-') => return Err(Fault::usage(format!("unrecognized option: {}\n{}", s, USAGE))),
            _ => heads.push(a.clone()),
        }
    }
    let base = base.ok_or_else(|| Fault::usage(format!("no --base given\n{}", USAGE)))?;
    if heads.is_empty() {
        return Err(Fault::usage(format!("no head named\n{}", USAGE)));
    }
    if heads.len() > MAX_HEADS {
        return Err(Fault::usage(format!("{} heads named, over the {} a stack holds\n{}", heads.len(), MAX_HEADS, USAGE)));
    }
    Ok(Args { base, verdict, heads })
}

fn git(top: &str, args: &[&str]) -> Result<proc::Completed, Fault> {
    let mut argv = vec!["-C", top];
    argv.extend(args);
    proc::run(&programs::GIT, &argv).map_err(Fault::tool)
}

fn resolve(top: &str, rev: &str, what: &str) -> Result<String, Fault> {
    let named = if rev.is_empty() || rev.starts_with('-') { None } else { since_base::commit_of(top, rev)? };
    named.ok_or_else(|| Fault::refused(format!("{} '{}' names no commit", what, rev)))
}

fn parents_of(top: &str, commit: &str) -> Result<Vec<String>, Fault> {
    let c = git(top, &["rev-list", "--parents", "-n", "1", commit])?;
    let out = c.stdout().ok_or_else(|| Fault::tool(c.failure_report().map_or_else(|| "git rev-list failed".to_string(), |r| format!("git rev-list failed: {}", r))))?;
    Ok(String::from_utf8_lossy(out).split_whitespace().skip(1).map(str::to_string).collect())
}

// spec: evidence-kit/SPEC.md §The test stack — the paths a head changes against its parent, read as
// the since-base corpus reads a change, a rename both its paths
fn paths_of(top: &str, parent: &str, head: &str) -> Result<Vec<String>, Fault> {
    let at = Base { top: top.to_string(), commit: parent.to_string(), tip: parent.to_string(), head: Some(head.to_string()) };
    let mut paths = at.changed(&[])?;
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub fn capped(doc: String) -> Result<String, Fault> {
    if doc.len() > CAP {
        return Err(Fault::input(format!("the plan would be {} bytes, over the {}-byte read cap its readers hold", doc.len(), CAP)));
    }
    Ok(doc)
}

fn plan_at(top: &str, a: &Args) -> Result<String, Fault> {
    let base = resolve(top, &a.base, "base")?;
    let mut commits = Vec::new();
    for h in &a.heads {
        commits.push(resolve(top, h, "head")?);
    }
    let mut links = Vec::new();
    for c in commits {
        let parents = parents_of(top, &c)?;
        links.push((c, parents));
    }
    if let Some(m) = chain_break(&base, &links) {
        return Err(Fault::refused(m));
    }
    let b = match &a.verdict {
        None => unproven(&base),
        Some(f) => {
            let bytes = split::read_capped(f, "base verdict")?;
            base_from(&base, &bytes).map_err(|e| Fault::input(format!("the base verdict {} {}", f, e)))?
        }
    };
    let mut heads = Vec::new();
    for (head, parents) in links {
        let paths = paths_of(top, &parents[0], &head)?;
        heads.push(Head { head, parent: parents[0].clone(), paths });
    }
    capped(render(&b, &heads))
}

fn plan(args: &[String]) -> Result<String, Fault> {
    let a = parse(args)?;
    let top = walk::toplevel_opt()
        .map_err(Fault::tool)?
        .ok_or_else(|| Fault::refused("not a git repository — there is no commit to check a stack against"))?;
    plan_at(&top, &a)
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    plan(args).map_err(|e| {
        let doc = exit::error_document(CONTRACT, e.kind);
        e.with_stdout(doc.trim_end().to_string())
    })
}

#[cfg(test)]
pub(crate) mod fixture {
    // spec: evidence-kit/SPEC.md §The test stack — the one fixed stack every stack golden renders
    // from: four heads above the shard verdict golden's head, and two above the fourth
    use super::Head;

    pub const BASE: &str = "0123456789abcdef0123456789abcdef01234567";

    pub fn head(i: usize) -> String {
        if i == 0 {
            return BASE.to_string();
        }
        i.to_string().repeat(40)
    }

    pub fn paths(i: usize) -> Vec<String> {
        let p: &[&str] = match i {
            1 => &["crates/core/src/lib.rs"],
            2 => &["tools/gen.rs", "ws/crates/app/src/main.rs"],
            4 => &["crates/util/src/lib.rs"],
            5 => &["crates/app/src/main.rs"],
            6 => &["docs/guide.md"],
            _ => &[],
        };
        p.iter().map(|s| s.to_string()).collect()
    }

    pub fn stack(from: usize, to: usize) -> Vec<Head> {
        (from..=to).map(|i| Head { head: head(i), parent: head(i - 1), paths: paths(i) }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_shard_plan::rules::{contract_file, contract_json, failures};
    use super::fixture::{self, BASE};
    use super::*;
    use crate::exit::Kind;
    use std::collections::BTreeSet;

    const C: &str = "test-stack-plan";

    fn owned(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    fn proven() -> Map<String, Value> {
        base_from(BASE, contract_file("test-shard-verdict", "full.json").as_bytes()).expect("the full shard verdict proves the base")
    }

    fn derived() -> Map<String, Value> {
        base_from(&fixture::head(4), contract_file("test-stack-verdict", "pass.json").as_bytes()).expect("the passing stack verdict derives its land")
    }

    // spec: evidence-kit/SPEC.md §The test stack — the same verdict as a merge under --scoped-refined
    // writes it
    fn derived_refined() -> Map<String, Value> {
        let mut v = stack_verdict();
        v["refined"] = json!("scoped");
        v["contract"] = json!("1.1.0");
        from(&fixture::head(4), &v).expect("a verdict under --scoped-refined derives its land")
    }

    fn goldens() -> Vec<(&'static str, String)> {
        vec![
            ("plan.json", render(&proven(), &fixture::stack(1, 4))),
            ("unproven.json", render(&unproven(BASE), &fixture::stack(1, 4))),
            ("derived.json", render(&derived(), &fixture::stack(5, 6))),
            ("derived-refined.json", render(&derived_refined(), &fixture::stack(5, 6))),
        ]
    }

    // spec: evidence-kit/SPEC.md §The test stack — each plan golden is the renderer's bytes over the
    // fixed stack, and a gap is error.json at 2
    #[test]
    fn each_golden_is_the_renderers_bytes() {
        for (name, got) in goldens() {
            assert_eq!(got, contract_file(C, name), "docs/contracts/test-stack-plan/v1/{} is stale; the plan now writes:\n{}", name, got);
        }
        let mut links: Vec<(String, Vec<String>)> = (1..=3).map(|i| (fixture::head(i), vec![fixture::head(i - 1)])).collect();
        links[2].1 = vec![fixture::head(1)];
        let m = chain_break(BASE, &links).expect("a gap");
        assert!(m.contains("head 3") && m.contains("the gap rule"), "{}", m);
        let e = Fault::refused(m);
        assert_eq!(e.status(), 2);
        assert_eq!(exit::error_document(CONTRACT, e.kind), contract_file(C, "error.json"));
    }

    // spec: evidence-kit/SPEC.md §The test stack — the first probe is head ⌊(N+1)/2⌋ against the base
    #[test]
    fn the_first_probe_is_the_midpoint_against_the_base() {
        for (n, m) in [(1, 1), (2, 1), (3, 2), (4, 2), (5, 3), (1024, 512)] {
            let heads: Vec<String> = (1..=n).map(|i| format!("{:040x}", i)).collect();
            assert_eq!(first_probe(BASE, &heads), json!({"anchor": BASE, "head": heads[m - 1]}), "N = {}", n);
        }
    }

    // spec: evidence-kit/SPEC.md §The test stack — the argument vector refused at 2
    #[test]
    fn the_argument_grammar_exits_2() {
        let many: Vec<String> = std::iter::once("--base".to_string()).chain(std::iter::once("b".to_string())).chain((0..=MAX_HEADS).map(|i| format!("h{}", i))).collect();
        let shapes: Vec<Vec<String>> = vec![
            owned(&[]),
            owned(&["h1"]),
            owned(&["--base"]),
            owned(&["--base", "b", "--base", "b", "h1"]),
            owned(&["--base", "b"]),
            owned(&["--base", "b", "--base-verdict", "v", "--base-verdict", "v", "h1"]),
            owned(&["--base", "b", "--base-verdict", "", "h1"]),
            owned(&["--base", "b", "--json", "h1"]),
            owned(&["--base", "b", "-", "h1"]),
            many,
        ];
        for args in shapes {
            let e = parse(&args).err().unwrap_or_else(|| panic!("{:?} parsed", args));
            assert_eq!((e.kind, e.status()), (Kind::Usage, 2), "{:?}: {}", args, e.message);
            assert!(e.message.ends_with(USAGE), "{:?}: {}", args, e.message);
        }
        let a = parse(&owned(&["--base-verdict", "v.json", "h1", "--base", "b", "h2"])).expect("flags anywhere");
        assert_eq!((a.base.as_str(), a.verdict.as_deref(), a.heads.len()), ("b", Some("v.json"), 2));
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

    struct Repo {
        dir: crate::scratch::Scratch,
        base: String,
        heads: Vec<String>,
        side: String,
        merge: String,
    }

    // spec: evidence-kit/SPEC.md §The test stack — a base, three heads above it (a rename and an
    // edit, an empty commit, a path outside the workspace), and a side branch merged back
    fn repo(tag: &str) -> Repo {
        let dir = crate::scratch::temp(format!("cw-test-stack-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        git_in(&dir, &["init", "-q"]);
        put(&dir, "ws/a/src/lib.rs", "a\n");
        put(&dir, "ws/a/src/old.rs", "old\n");
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "base"]);
        let base = git_in(&dir, &["rev-parse", "HEAD"]);
        git_in(&dir, &["mv", "ws/a/src/old.rs", "ws/a/src/new.rs"]);
        put(&dir, "ws/a/src/lib.rs", "a2\n");
        git_in(&dir, &["commit", "-q", "-am", "one"]);
        let one = git_in(&dir, &["rev-parse", "HEAD"]);
        git_in(&dir, &["commit", "-q", "--allow-empty", "-m", "two"]);
        let two = git_in(&dir, &["rev-parse", "HEAD"]);
        put(&dir, "docs/guide.md", "g\n");
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "three"]);
        let three = git_in(&dir, &["rev-parse", "HEAD"]);
        git_in(&dir, &["checkout", "-q", "-b", "side", &base]);
        put(&dir, "side.txt", "s\n");
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "side"]);
        let side = git_in(&dir, &["rev-parse", "HEAD"]);
        git_in(&dir, &["merge", "-q", "--no-edit", "--no-ff", &three]);
        let merge = git_in(&dir, &["rev-parse", "HEAD"]);
        Repo { dir, base, heads: vec![one, two, three], side, merge }
    }

    fn planned(r: &Repo, args: &[&str]) -> Result<String, Fault> {
        plan_at(&r.dir.display().to_string(), &parse(&owned(args))?)
    }

    // spec: evidence-kit/SPEC.md §The test stack — a linear chain plans each head against its parent,
    // a rename both its paths and an empty commit none, and a revision naming no commit is refused at 2
    #[test]
    fn a_linear_chain_plans_each_heads_change_against_its_parent() {
        let r = repo("plan");
        let (b, h) = (r.base.as_str(), &r.heads);
        let got = planned(&r, &["--base", b, &h[0], &h[1], &h[2]]).expect("a plan");
        let v: Value = serde_json::from_str(&got).unwrap();
        assert_eq!(v["base"], json!({"commit": b, "status": "unproven"}));
        assert_eq!(
            v["heads"],
            json!([
                {"head": h[0], "parent": b, "paths": ["ws/a/src/lib.rs", "ws/a/src/new.rs", "ws/a/src/old.rs"]},
                {"head": h[1], "parent": h[0], "paths": []},
                {"head": h[2], "parent": h[1], "paths": ["docs/guide.md"]},
            ])
        );
        assert_eq!(v["bisect"], json!({"anchor": b, "head": h[1]}));
        assert!(read(got.as_bytes()).is_ok(), "the merge reads what the plan writes");
        let short = &h[0][..12];
        assert!(planned(&r, &["--base", "HEAD~2", short]).is_ok(), "a revision resolves to its commit");
        for (args, what) in [(vec!["--base", "no-such-rev", short], "base 'no-such-rev' names no commit"), (vec!["--base", b, "no-such-rev"], "head 'no-such-rev' names no commit")] {
            let e = planned(&r, &args).expect_err(what);
            assert_eq!((e.kind, e.status()), (Kind::Refused, 2), "{}", e.message);
            assert!(e.message.contains(what), "{}", e.message);
        }
    }

    // spec: evidence-kit/SPEC.md §The test stack — each chain break refused at 2, naming its head and
    // its rule
    #[test]
    fn each_chain_break_is_refused_at_2_naming_its_rule() {
        let r = repo("chain");
        let (b, h) = (r.base.as_str(), &r.heads);
        let cases: Vec<(Vec<&str>, &str, &str)> = vec![
            (vec!["--base", b, &h[0], &h[0]], "head 2", "duplicate"),
            (vec!["--base", b, &r.merge], "head 1", "parentage"),
            (vec!["--base", h[2].as_str(), &r.merge], "head 1", "parentage"),
            (vec!["--base", &h[0], &r.side], "head 1", "off-base"),
            (vec!["--base", b, &h[1], &h[2]], "head 1", "off-base"),
            (vec!["--base", &h[2], &h[0]], "head 1", "off-base"),
            (vec!["--base", b, &h[0], &h[2]], "head 2", "gap"),
        ];
        for (args, at, rule) in cases {
            let e = planned(&r, &args).expect_err(rule);
            assert_eq!((e.kind, e.status()), (Kind::Refused, 2), "{}: {}", rule, e.message);
            assert!(e.message.contains(at) && e.message.contains(&format!("the {} rule", rule)), "{}: {}", rule, e.message);
        }
        let root = git_in(&r.dir, &["rev-list", "--max-parents=0", &r.base]);
        let e = planned(&r, &["--base", b, &root]).expect_err("a root head");
        assert!(e.message.contains("the parentage rule") && e.message.contains("0 parent(s)"), "{}", e.message);
    }

    fn shard_verdict() -> Value {
        contract_json("test-shard-verdict", "full.json")
    }

    fn stack_verdict() -> Value {
        contract_json("test-stack-verdict", "pass.json")
    }

    fn from(commit: &str, v: &Value) -> Result<Map<String, Value>, String> {
        base_from(commit, format!("{}\n", v).as_bytes())
    }

    // spec: evidence-kit/SPEC.md §The test stack — a base verdict proves or derives the base, and
    // each rule it breaks is an `input` fault at 3 naming it
    #[test]
    fn each_base_verdict_rule_is_held() {
        let p = proven();
        assert_eq!((p["status"].clone(), p["plan"].clone()), (json!("proven"), shard_verdict()["plan"].clone()));
        let d = derived();
        assert_eq!((d["status"].clone(), d["from"].clone(), d["depth"].clone(), d["scoped"].clone()), (json!("derived"), json!("proven"), json!(1), json!(false)));
        let land = fixture::head(4);
        let mut sv = stack_verdict();
        sv["unowned"] = json!("scoped");
        assert_eq!(from(&land, &sv).unwrap()["scoped"], json!(true), "a prior judged under --scoped-unowned");
        let mut dv = stack_verdict();
        dv["base"] = json!({"commit": BASE, "depth": 3, "from": "derived", "scoped": true, "status": "derived", "verdict": "a".repeat(64)});
        let got = from(&land, &dv).unwrap();
        assert_eq!((got["depth"].clone(), got["from"].clone(), got["scoped"].clone()), (json!(4), json!("derived"), json!(true)), "a derived prior's depth plus 1, its scoped carried whatever its own policy");
        let edit = |f: &dyn Fn(&mut Value), v: &Value| {
            let mut v = v.clone();
            f(&mut v);
            v
        };
        let cases: Vec<(Value, &str, &str)> = vec![
            (edit(&|v| v["verdict"] = json!("fail"), &shard_verdict()), BASE, "whose `verdict` is not pass"),
            (shard_verdict(), &land, "not of the base"),
            (edit(&|v| v["stage"] = json!({"base": BASE, "head": BASE, "kind": "scoped", "mapped": [], "root": ".", "scope": "a".repeat(64), "unowned": []}), &shard_verdict()), BASE, "stage is scoped, not full"),
            (edit(&|v| v["stage"] = json!({"kind": "none"}), &shard_verdict()), BASE, "stage is none, not full"),
            (edit(&|v| drop(v.as_object_mut().unwrap().remove("stage")), &shard_verdict()), BASE, "neither"),
            (edit(&|v| v["land"] = json!(fixture::head(3)), &stack_verdict()), &land, "landing"),
            (edit(&|v| v["land"] = json!(null), &stack_verdict()), &land, "`land` is null"),
            (edit(&|v| v["base"] = json!({"commit": BASE, "status": "unproven"}), &stack_verdict()), &land, "over an unproven base"),
            (edit(&|v| v["base"]["status"] = json!("derived"), &stack_verdict()), &land, "no `depth`"),
            (edit(&|v| v["unowned"] = json!("none"), &stack_verdict()), &land, "no `unowned`"),
            (edit(&|v| v["stage"] = json!({"kind": "full"}), &stack_verdict()), &land, "both"),
            (edit(&|v| v["contract"] = json!("2.0.0"), &stack_verdict()), &land, "no `contract` of major 1"),
        ];
        for (v, commit, rule) in cases {
            let e = from(commit, &v).err().unwrap_or_else(|| panic!("'{}' was accepted", rule));
            assert!(e.contains(rule), "wanted '{}' in: {}", rule, e);
        }
        assert!(base_from(BASE, b"nope").unwrap_err().contains("is not JSON"));
        let r = repo("base-verdict");
        let s = r.dir.join("verdict.json");
        std::fs::write(&s, b"{}\n").unwrap();
        let e = planned(&r, &["--base", &r.base, "--base-verdict", &s.display().to_string(), &r.heads[0]]).expect_err("neither key");
        assert_eq!((e.kind, e.status()), (Kind::Input, 3), "{}", e.message);
        let e = planned(&r, &["--base", &r.base, "--base-verdict", &walk::child(&r.dir, "absent.json").display().to_string(), &r.heads[0]]).expect_err("absent");
        assert_eq!(e.status(), 3, "{}", e.message);
    }

    // spec: evidence-kit/SPEC.md §The test stack — a refined run that landed stays on every base
    // derived above it, and on no proven or unproven one
    #[test]
    fn a_refined_landing_is_sticky_through_every_derivation() {
        assert_eq!(derived_refined()["refined"], json!(true));
        assert_eq!((derived().get("refined"), proven().get("refined")), (None, None));
        let land = fixture::head(4);
        let mut over = stack_verdict();
        over["base"] = Value::Object(derived_refined());
        let second = from(&land, &over).expect("a second derivation");
        assert_eq!((second["refined"].clone(), second["depth"].clone(), second["scoped"].clone()), (json!(true), json!(2), json!(false)), "whatever the second merge's own policy");
        for (bad, rule) in [
            ({ let mut v = stack_verdict(); v["refined"] = json!("full"); v }, "which is not scoped"),
            ({ let mut v = over.clone(); v["base"]["refined"] = json!(false); v }, "which is not true"),
        ] {
            let e = from(&land, &bad).expect_err(rule);
            assert!(e.contains(rule), "wanted '{}' in: {}", rule, e);
        }
        let reread = |b: Value| {
            let mut v = contract_json(C, "derived-refined.json");
            v["base"] = b;
            read(format!("{}\n", v).as_bytes()).map(|_| ())
        };
        let good = Value::Object(derived_refined());
        assert_eq!(reread(good.clone()), Ok(()));
        let mut off = good.clone();
        off["refined"] = json!(false);
        assert!(reread(off).unwrap_err().contains("which is not true"));
        for status in ["proven", "unproven"] {
            let mut b = if status == "proven" { Value::Object(proven()) } else { Value::Object(unproven(&land)) };
            b["commit"] = json!(land);
            assert_eq!(reread(b.clone()), Ok(()), "{}", status);
            b["refined"] = json!(true);
            assert!(reread(b).unwrap_err().contains("a `refined`"), "{}", status);
        }
    }

    // spec: evidence-kit/SPEC.md §The test stack — a plan past the 4 MiB cap is an `input` fault
    #[test]
    fn a_plan_past_the_read_cap_is_an_input_fault() {
        assert!(capped("x".repeat(CAP)).is_ok());
        let e = capped("x".repeat(CAP + 1)).expect_err("over");
        assert_eq!((e.kind, e.status()), (Kind::Input, 3));
    }

    const CHAIN_RULE: &str = "each head's parent is the head below it, the base for the first, and no head is named twice";
    const BISECT_RULE: &str = "bisect is head ⌊(N+1)/2⌋ against the base";

    fn plan_failures(schema: &Value, v: &Value) -> Vec<String> {
        let mut out = failures(schema, v);
        let heads: Vec<&Value> = v["heads"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
        let mut below = v["base"]["commit"].clone();
        let mut seen = BTreeSet::new();
        for h in &heads {
            if h["parent"] != below || !seen.insert(h["head"].to_string()) {
                out.push(CHAIN_RULE.to_string());
                break;
            }
            below = h["head"].clone();
        }
        if !heads.is_empty() && v["bisect"] != json!({"anchor": v["base"]["commit"], "head": heads[(heads.len() + 1) / 2 - 1]["head"]}) {
            out.push(BISECT_RULE.to_string());
        }
        out
    }

    type Edit = fn(&mut Value);

    const MALFORMED: &[(&str, &str, &str, Edit)] = &[
        ("contract-major.json", "plan.json", "/properties/contract/pattern", |v| v["contract"] = json!("2.0.0")),
        ("chain-break.json", "plan.json", CHAIN_RULE, |v| v["heads"][2]["parent"] = v["heads"][0]["head"].clone()),
        ("proven-without-verdict.json", "plan.json", "/properties/base/$ref/then/required", |v| drop(v["base"].as_object_mut().unwrap().remove("verdict"))),
        ("derived-without-depth.json", "derived.json", "/properties/base/$ref/else/then/required", |v| drop(v["base"].as_object_mut().unwrap().remove("depth"))),
        ("derived-without-scoped.json", "derived.json", "/properties/base/$ref/else/then/required", |v| drop(v["base"].as_object_mut().unwrap().remove("scoped"))),
        ("derived-from-unproven.json", "derived.json", "/properties/base/$ref/properties/from/enum", |v| v["base"]["from"] = json!("unproven")),
        ("derived-proven-past-depth-1.json", "derived.json", "/properties/base/$ref/else/then/else/properties/depth/maximum", |v| v["base"]["depth"] = json!(2)),
        ("derived-derived-at-depth-1.json", "derived.json", "/properties/base/$ref/else/then/then/properties/depth/minimum", |v| v["base"]["from"] = json!("derived")),
        ("bisect-off-midpoint.json", "plan.json", BISECT_RULE, |v| v["bisect"]["head"] = v["heads"][2]["head"].clone()),
    ];

    // spec: evidence-kit/SPEC.md §The test stack — the goldens break no rule; each malformed plan is
    // its golden with one break, breaks exactly that rule, and is refused by the merge's reader
    #[test]
    fn the_goldens_keep_every_rule_and_each_malformed_plan_breaks_its_own() {
        let schema = contract_json(C, "schema.json");
        for (name, _) in goldens() {
            assert_eq!(plan_failures(&schema, &contract_json(C, name)), Vec::<String>::new(), "{}", name);
            assert!(read(contract_file(C, name).as_bytes()).is_ok(), "{}", name);
        }
        let mut stale = Vec::new();
        for (name, golden, rule, edit) in MALFORMED {
            let mut v = contract_json(C, golden);
            edit(&mut v);
            let want = format!("{}\n", v);
            let at = format!("malformed/{}", name);
            if contract_file(C, &at) != want {
                stale.push(format!("docs/contracts/test-stack-plan/v1/{} is stale; it is:\n{}", at, want));
            }
            let got = plan_failures(&schema, &v);
            assert!(!got.is_empty() && got.iter().all(|l| l.starts_with(rule)), "{} breaks {:?}, not only {}", at, got, rule);
            assert!(read(want.as_bytes()).is_err(), "the merge's reader takes {}", at);
        }
        assert!(stale.is_empty(), "{}", stale.join("\n"));
    }

    fn keys(v: &Value) -> BTreeSet<String> {
        v.as_object().expect("an object").keys().cloned().collect()
    }

    fn required(s: &Value) -> BTreeSet<String> {
        s["required"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
    }

    // spec: evidence-kit/SPEC.md §The test stack — the schema names the fields the plan writes
    #[test]
    fn the_schema_names_the_fields_the_plan_writes() {
        let schema = contract_json(C, "schema.json");
        let docs: Vec<Value> = goldens().iter().map(|(n, _)| contract_json(C, n)).collect();
        let (mut union, mut common): (BTreeSet<String>, Option<BTreeSet<String>>) = (BTreeSet::new(), None);
        for d in &docs {
            assert_eq!((keys(&schema["properties"]), required(&schema)), (keys(d), keys(d)), "the plan's keys");
            let h = &schema["properties"]["heads"]["items"];
            assert_eq!((keys(&h["properties"]), required(h)), (keys(&d["heads"][0]), keys(&d["heads"][0])), "a head");
            let p = &schema["$defs"]["probe"];
            assert_eq!((keys(&p["properties"]), required(p)), (keys(&d["bisect"]), keys(&d["bisect"])), "a probe");
            union.extend(keys(&d["base"]));
            common = Some(common.map_or_else(|| keys(&d["base"]), |c| c.intersection(&keys(&d["base"])).cloned().collect()));
        }
        let b = &schema["$defs"]["base"];
        assert_eq!((keys(&b["properties"]), required(b)), (union, common.unwrap_or_default()), "a base");
        for d in &docs {
            let status = d["base"]["status"].as_str().unwrap();
            let own: BTreeSet<String> = companions(status).iter().map(|s| s.to_string()).collect();
            let written: BTreeSet<String> = keys(&d["base"]).into_iter().filter(|k| COMPANIONS.contains(&k.as_str())).collect();
            assert_eq!(written, own, "{}'s companions", status);
        }
    }

    // spec: evidence-kit/SPEC.md §The test stack — each base the merge's reader refuses, at its rule
    #[test]
    fn the_readers_base_rules_hold() {
        let golden = contract_json(C, "derived.json");
        let cases: Vec<(Value, &str)> = vec![
            (json!({"commit": BASE, "status": "proven", "verdict": "a".repeat(64)}), "no `plan`"),
            (json!({"commit": BASE, "plan": "a".repeat(64), "status": "unproven"}), "a `plan`"),
            (json!({"commit": BASE, "depth": 2, "from": "proven", "scoped": false, "status": "derived", "verdict": "a".repeat(64)}), "only a proven one is depth 1"),
            (json!({"commit": BASE, "depth": 1, "from": "derived", "scoped": false, "status": "derived", "verdict": "a".repeat(64)}), "only a proven one is depth 1"),
            (json!({"commit": BASE, "depth": 1, "from": "proven", "scoped": "no", "status": "derived", "verdict": "a".repeat(64)}), "no `scoped` boolean"),
            (json!({"commit": BASE, "status": "unknown"}), "no `status`"),
        ];
        for (b, rule) in cases {
            let mut v = golden.clone();
            v["base"] = b;
            let e = read(format!("{}\n", v).as_bytes()).err().unwrap_or_else(|| panic!("'{}' was read", rule));
            assert!(e.contains(rule), "wanted '{}' in: {}", rule, e);
        }
        let mut v = golden.clone();
        v["heads"][0]["paths"] = json!(["b", "a"]);
        assert!(read(format!("{}\n", v).as_bytes()).err().is_some_and(|e| e.contains("out of byte order")));
    }
}
