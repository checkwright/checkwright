// spec: evidence-kit/SPEC.md §The test shards — a caller-built test list split into N shards by a
// hash of each unit's key
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Emit` minted for a machine caller alone, so it
// prints the error document at 2 and 3 with no `--json` option
use crate::exit::{self, Fault};
use crate::sha256;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::io::Read;

pub const KNOBS: &[&str] = &[];

pub const CONTRACT: &str = "1.1.0";

// spec: evidence-kit/SPEC.md §The test shards — the version a plan or a verdict whose stage carries
// `refined` is written at
pub const CONTRACT_REFINED: &str = "1.2.0";

pub fn contract_of(stage: &Value) -> &'static str {
    if stage.get("refined").is_some() { CONTRACT_REFINED } else { CONTRACT }
}

pub const USAGE: &str = "usage: --emit test-shard-plan --shards <n> [--scope <scope-plan>] [--full] (<list> | -)";

// spec: evidence-kit/SPEC.md §The test shards — the fixed read cap on every input of both arms
pub const CAP: usize = 4_194_304;

pub const MAX_SHARDS: u64 = 1024;

pub const KINDS: &[&str] = &["bench", "bin", "doc", "example", "lib", "test"];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unit {
    pub package: String,
    pub kind: String,
    pub target: String,
    pub test: Option<String>,
}

impl Unit {
    pub fn object(&self) -> Map<String, Value> {
        let mut o = Map::new();
        o.insert("kind".into(), self.kind.as_str().into());
        o.insert("package".into(), self.package.as_str().into());
        o.insert("target".into(), self.target.as_str().into());
        if let Some(t) = &self.test {
            o.insert("test".into(), t.as_str().into());
        }
        o
    }

    // spec: evidence-kit/SPEC.md §The test shards — the key: keys sorted, no insignificant
    // whitespace, strings escaped minimally, which is serde_json's compact rendering of a sorted map
    pub fn key(&self) -> String {
        Value::Object(self.object()).to_string()
    }

    pub fn target_of(&self) -> (String, String, String) {
        (self.package.clone(), self.kind.clone(), self.target.clone())
    }
}

// spec: evidence-kit/SPEC.md §The test shards — the first eight bytes of the key's SHA-256, read
// big-endian, modulo the shard count
pub fn shard_of(key: &str, shards: u64) -> u64 {
    let digest = sha256::hex(key.as_bytes());
    u64::from_str_radix(&digest[..16], 16).unwrap_or(0) % shards
}

pub fn args_of(package: &str, kind: &str, target: &str) -> Vec<String> {
    let mut a = vec!["-p".to_string(), package.to_string()];
    match kind {
        "lib" => a.push("--lib".into()),
        "doc" => a.push("--doc".into()),
        k => {
            a.push(format!("--{}", k));
            a.push(target.to_string());
        }
    }
    a
}

// spec: evidence-kit/SPEC.md §The test shards — §Read caps: no more than the cap is read, one
// byte past it is the refusal, a stdin stream included
pub fn read_capped(arg: &str, what: &str) -> Result<Vec<u8>, Fault> {
    if arg == "-" {
        return capped(std::io::stdin(), arg, what);
    }
    let f = std::fs::File::open(arg).map_err(|e| Fault::input(format!("cannot read the {} {}: {}", what, arg, e)))?;
    capped(f, arg, what)
}

fn capped(r: impl Read, arg: &str, what: &str) -> Result<Vec<u8>, Fault> {
    let mut bytes = Vec::new();
    r.take(CAP as u64 + 1).read_to_end(&mut bytes).map_err(|e| Fault::input(format!("cannot read the {} {}: {}", what, arg, e)))?;
    if bytes.len() > CAP {
        return Err(Fault::input(format!("the {} {} is over the {}-byte read cap", what, arg, CAP)));
    }
    Ok(bytes)
}

// spec: evidence-kit/SPEC.md §The test shards — one unit's object read strictly: exactly the keys
// its kind takes, each a non-empty string, the kind one of the six
pub fn unit_of(v: &Value) -> Result<Unit, String> {
    let o = v.as_object().ok_or("is not one JSON object")?;
    let text = |k: &str| -> Result<String, String> {
        match o.get(k) {
            Some(Value::String(s)) if !s.is_empty() => Ok(s.clone()),
            _ => Err(format!("gives no `{}` as a non-empty string", k)),
        }
    };
    let kind = text("kind")?;
    if !KINDS.contains(&kind.as_str()) {
        return Err(format!("gives the kind '{}', none of {}", kind, KINDS.join(", ")));
    }
    let want: &[&str] = if kind == "doc" { &["kind", "package", "target"] } else { &["kind", "package", "target", "test"] };
    if let Some(k) = o.keys().find(|k| !want.contains(&k.as_str())) {
        return Err(format!("carries the key `{}`, which a `{}` unit does not take", k, kind));
    }
    let test = if kind == "doc" { None } else { Some(text("test")?) };
    Ok(Unit { package: text("package")?, kind, target: text("target")?, test })
}

// spec: evidence-kit/SPEC.md §The test shards — the list read strictly: every rule a line breaks
// is an `input` fault naming the line, never a plan over the rest
pub fn read_list(bytes: &[u8], name: &str) -> Result<Vec<Unit>, Fault> {
    let bad = |n: usize, rule: String| Fault::input(format!("the test list {} line {} {}", name, n, rule));
    if bytes.is_empty() {
        return Err(Fault::input(format!("the test list {} holds no line — an empty list plans a run that proves nothing", name)));
    }
    let body = match bytes.strip_suffix(b"\n") {
        Some(b) => b,
        None => {
            let n = bytes.split(|b| *b == b'\n').count();
            return Err(bad(n, "does not end in a newline".into()));
        }
    };
    let mut units: Vec<Unit> = Vec::new();
    let mut last: Option<String> = None;
    for (i, line) in body.split(|b| *b == b'\n').enumerate() {
        let n = i + 1;
        if line.is_empty() {
            return Err(bad(n, "is blank".into()));
        }
        let v: Value = serde_json::from_slice(line).map_err(|e| bad(n, format!("is not JSON: {}", e)))?;
        let unit = unit_of(&v).map_err(|e| bad(n, e))?;
        let key = unit.key();
        if key.as_bytes() != line {
            return Err(bad(n, format!("is not spelled as its key, which is {}", key)));
        }
        if let Some(prev) = &last {
            if key == *prev {
                return Err(bad(n, "names the unit of the line before it a second time".into()));
            }
            if key < *prev {
                return Err(bad(n, "is out of order — the list is in ascending byte order of its keys".into()));
            }
        }
        last = Some(key);
        units.push(unit);
    }
    Ok(units)
}

// spec: evidence-kit/SPEC.md §The test shards — the units grouped per shard by target, each shard's
// targets ordered by package, kind and target, each target's tests in byte order
pub fn assign(units: &[Unit], shards: u64) -> Vec<BTreeMap<(String, String, String), Vec<String>>> {
    let mut out: Vec<BTreeMap<(String, String, String), Vec<String>>> = vec![BTreeMap::new(); shards as usize];
    for u in units {
        let s = shard_of(&u.key(), shards) as usize;
        let tests = out[s].entry(u.target_of()).or_default();
        if let Some(t) = &u.test {
            tests.push(t.clone());
        }
    }
    for shard in out.iter_mut() {
        for tests in shard.values_mut() {
            tests.sort();
        }
    }
    out
}

// spec: evidence-kit/SPEC.md §The test shards — a plan's declared stage, read strictly: the kind
// decides the shape, the shape's keys each well-typed, and a `none` stage names no head
pub struct Stage {
    pub kind: String,
    pub base: Option<String>,
    pub head: Option<String>,
    pub root: String,
    pub mapped: Vec<String>,
    pub unowned: Vec<String>,
    pub refined: Vec<String>,
    pub value: Value,
}

pub fn read_stage(v: &Value) -> Result<Stage, String> {
    use super::merge_test_shards::hex_of;
    let o = v.as_object().ok_or("is not an object")?;
    let kind = o.get("kind").and_then(Value::as_str).filter(|k| ["full", "none", "scoped"].contains(k)).ok_or("gives no `kind` among full, none, scoped")?;
    let paths = |k: &str| -> Result<Vec<String>, String> {
        o.get(k)
            .and_then(Value::as_array)
            .and_then(|a| a.iter().map(|x| x.as_str().map(str::to_string)).collect::<Option<Vec<String>>>())
            .ok_or_else(|| format!("gives its {} stage no `{}` array of strings", kind, k))
    };
    let named = ["base", "head", "scope"].iter().filter(|k| o.contains_key(**k)).count();
    let scoped_by = kind == "scoped" || (kind == "full" && named > 0);
    if !scoped_by && named > 0 {
        return Err(format!("gives its {} stage a `base`, `head` or `scope`, which only a stage over a scope plan carries", kind));
    }
    let (mut base, mut head) = (None, None);
    if scoped_by {
        let commit = |k: &str| {
            o.get(k).and_then(Value::as_str).filter(|s| hex_of(s, &[40, 64])).map(str::to_string).ok_or_else(|| format!("gives its {} stage no `{}` of 40 or 64 lowercase hex digits", kind, k))
        };
        base = Some(commit("base")?);
        head = Some(commit("head")?);
        o.get("scope").and_then(Value::as_str).filter(|s| hex_of(s, &[64])).ok_or_else(|| format!("gives its {} stage no `scope` digest of 64 lowercase hex digits", kind))?;
    }
    let (mut root, mut mapped, mut unowned) = (".".to_string(), Vec::new(), Vec::new());
    if kind == "scoped" {
        root = o.get("root").and_then(Value::as_str).filter(|r| !r.is_empty()).ok_or("gives its scoped stage no `root` as a non-empty string")?.to_string();
        mapped = paths("mapped")?;
        unowned = paths("unowned")?;
    }
    let mut refined = Vec::new();
    if o.contains_key("refined") {
        if kind != "scoped" {
            return Err(format!("gives its {} stage a `refined`, which only a scoped stage carries", kind));
        }
        refined = paths("refined")?;
        if refined.is_empty() || refined.windows(2).any(|w| w[0] >= w[1]) {
            return Err("gives its scoped stage a `refined` that is not one or more packages in strictly ascending order".into());
        }
    }
    Ok(Stage { kind: kind.to_string(), base, head, root, mapped, unowned, refined, value: v.clone() })
}

// spec: evidence-kit/SPEC.md §The test shards — the stage the flags declare, a scope plan's read as
// §The test-scope plan's reader rules have it read
fn stage_from(scope: Option<&str>, full: bool) -> Result<Value, Fault> {
    let mut st = Map::new();
    let Some(file) = scope else {
        st.insert("kind".into(), if full { "full" } else { "none" }.into());
        return Ok(Value::Object(st));
    };
    let bytes = read_capped(file, "scope plan")?;
    let sp = super::test_scope_plan::read(&bytes).map_err(|e| Fault::input(format!("the scope plan {} {}", file, e)))?;
    if !full && !sp.omitted.is_empty() {
        return Err(Fault::input(format!(
            "the scope plan {} omits its scoped stage for {} — a trigger runs the full suite, so split it with --full",
            file,
            sp.omitted.join(", ")
        )));
    }
    let strs = |v: Vec<String>| Value::Array(v.into_iter().map(Value::String).collect());
    st.insert("base".into(), sp.base.into());
    st.insert("head".into(), sp.head.into());
    st.insert("scope".into(), sha256::hex(&bytes).into());
    if full {
        st.insert("kind".into(), "full".into());
    } else {
        st.insert("kind".into(), "scoped".into());
        st.insert("mapped".into(), strs(sp.mapped));
        if !sp.refined.is_empty() {
            st.insert("refined".into(), strs(sp.refined));
        }
        st.insert("root".into(), sp.root.into());
        st.insert("unowned".into(), strs(sp.no_member));
    }
    Ok(Value::Object(st))
}

pub fn render(units: &[Unit], shards: u64, list_digest: &str, stage: &Value) -> String {
    let mut list = Vec::new();
    for (id, targets) in assign(units, shards).into_iter().enumerate() {
        let mut ts = Vec::new();
        for ((package, kind, target), tests) in targets {
            let mut t = Map::new();
            t.insert("args".into(), Value::Array(args_of(&package, &kind, &target).into_iter().map(Value::String).collect()));
            if kind != "doc" {
                t.insert("tests".into(), Value::Array(tests.into_iter().map(Value::String).collect()));
            }
            t.insert("kind".into(), kind.into());
            t.insert("package".into(), package.into());
            t.insert("target".into(), target.into());
            ts.push(Value::Object(t));
        }
        let mut s = Map::new();
        s.insert("id".into(), (id as u64).into());
        s.insert("targets".into(), Value::Array(ts));
        list.push(Value::Object(s));
    }
    let mut inputs = Map::new();
    inputs.insert("list".into(), list_digest.into());
    inputs.insert("shards".into(), shards.into());
    inputs.insert("stage".into(), stage.clone());
    let mut doc = Map::new();
    doc.insert("contract".into(), contract_of(stage).into());
    doc.insert("inputs".into(), Value::Object(inputs));
    doc.insert("shards".into(), Value::Array(list));
    doc.insert("units".into(), (units.len() as u64).into());
    format!("{}\n", Value::Object(doc))
}

// spec: evidence-kit/SPEC.md §The test shards — a decimal from 1 to the bound with no leading zero
pub fn shard_count(raw: &str) -> Option<u64> {
    let digits = !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit()) && !raw.starts_with('0');
    raw.parse::<u64>().ok().filter(|n| digits && (1..=MAX_SHARDS).contains(n))
}

struct Args {
    shards: u64,
    scope: Option<String>,
    full: bool,
    list: String,
}

fn parse(args: &[String]) -> Result<Args, Fault> {
    let (mut shards, mut list): (Option<u64>, Option<String>) = (None, None);
    let (mut scope, mut full): (Option<String>, bool) = (None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--scope" => match it.next() {
                Some(v) if scope.is_none() && !v.is_empty() => scope = Some(v.clone()),
                _ => return Err(Fault::usage(format!("--scope takes one non-empty value, once\n{}", USAGE))),
            },
            "--full" if !full => full = true,
            "--full" => return Err(Fault::usage(format!("--full is taken once\n{}", USAGE))),
            "--shards" => match (it.next().and_then(|v| shard_count(v)), shards) {
                (Some(n), None) => shards = Some(n),
                _ => {
                    return Err(Fault::usage(format!("--shards takes one decimal from 1 to {} with no leading zero, once\n{}", MAX_SHARDS, USAGE)))
                }
            },
            s if s.starts_with('-') && s != "-" => return Err(Fault::usage(format!("unrecognized option: {}\n{}", s, USAGE))),
            _ => {
                if list.replace(a.clone()).is_some() {
                    return Err(Fault::usage(format!("a second list operand: {}\n{}", a, USAGE)));
                }
            }
        }
    }
    let shards = shards.ok_or_else(|| Fault::usage(format!("no --shards given\n{}", USAGE)))?;
    let list = list.ok_or_else(|| Fault::usage(format!("no test list named — pass a file, or - for stdin\n{}", USAGE)))?;
    Ok(Args { shards, scope, full, list })
}

fn plan(args: &[String]) -> Result<String, Fault> {
    let a = parse(args)?;
    let stage = stage_from(a.scope.as_deref(), a.full)?;
    let bytes = read_capped(&a.list, "test list")?;
    let units = read_list(&bytes, &a.list)?;
    Ok(render(&units, a.shards, &sha256::hex(&bytes), &stage))
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    plan(args).map_err(|e| {
        let doc = exit::error_document(CONTRACT, e.kind);
        e.with_stdout(doc.trim_end().to_string())
    })
}

#[cfg(test)]
pub(crate) mod rules {
    // spec: evidence-kit/SPEC.md §The test shards — the rules a contract's schema.json states, read
    // as the keyword locations a document fails; a keyword a schema gains and this reader lacks panics
    use crate::ere::Ere;
    use serde_json::Value;

    fn resolve_ref<'a>(root: &'a Value, r: &str) -> &'a Value {
        r.strip_prefix("#/").expect("a local $ref").split('/').fold(root, |at, seg| &at[seg])
    }

    pub fn failures(schema: &Value, v: &Value) -> Vec<String> {
        let mut out = Vec::new();
        eval(schema, schema, v, "", &mut out);
        out
    }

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
                "type" => !sub.as_array().map_or_else(|| vec![sub], |a| a.iter().collect()).iter().any(|t| match t.as_str().unwrap() {
                    "object" => v.is_object(),
                    "array" => v.is_array(),
                    "string" => v.is_string(),
                    "integer" => v.is_u64() || v.is_i64(),
                    "boolean" => v.is_boolean(),
                    "null" => v.is_null(),
                    t => panic!("the rules reader knows no type '{}'", t),
                }),
                "const" => v != sub,
                "enum" => !sub.as_array().unwrap().contains(v),
                "pattern" => v.as_str().is_some_and(|t| !Ere::compile(sub.as_str().unwrap()).unwrap().is_match(t)),
                "minLength" => v.as_str().is_some_and(|t| (t.chars().count() as u64) < sub.as_u64().unwrap()),
                "maxLength" => v.as_str().is_some_and(|t| (t.chars().count() as u64) > sub.as_u64().unwrap()),
                "minimum" => v.as_i64().is_some_and(|n| n < sub.as_i64().unwrap()),
                "maximum" => v.as_i64().is_some_and(|n| n > sub.as_i64().unwrap()),
                "required" => v.as_object().is_some_and(|o| sub.as_array().unwrap().iter().any(|n| !o.contains_key(n.as_str().unwrap()))),
                "properties" => {
                    for (n, ps) in sub.as_object().unwrap() {
                        if let Some(x) = v.as_object().and_then(|o| o.get(n)) {
                            eval(root, ps, x, &format!("{}/{}", at, n), out);
                        }
                    }
                    false
                }
                "items" => {
                    for x in v.as_array().into_iter().flatten() {
                        eval(root, sub, x, &at, out);
                    }
                    false
                }
                "minItems" => v.as_array().is_some_and(|a| (a.len() as u64) < sub.as_u64().unwrap()),
                "maxItems" => v.as_array().is_some_and(|a| (a.len() as u64) > sub.as_u64().unwrap()),
                "uniqueItems" => sub.as_bool().unwrap() && v.as_array().is_some_and(|a| a.iter().enumerate().any(|(i, x)| a[..i].contains(x))),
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

    pub fn contract_file(contract: &str, name: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/contracts").join(contract).join("v1").join(name);
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {}", p.display(), e))
    }

    pub fn contract_json(contract: &str, name: &str) -> Value {
        serde_json::from_str(&contract_file(contract, name)).unwrap_or_else(|e| panic!("{}/{} is no JSON: {}", contract, name, e))
    }
}

#[cfg(test)]
mod tests {
    use super::rules::{contract_file, contract_json, failures};
    use super::*;
    use crate::exit::Kind;
    use serde_json::json;
    use std::collections::BTreeSet;

    fn owned(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    fn scratch(tag: &str, body: &[u8]) -> (String, crate::scratch::Scratch) {
        let p = crate::scratch::temp(format!("cw-test-shard-{}-{}", tag, std::process::id()));
        std::fs::write(&p, body).unwrap();
        (p.display().to_string(), p)
    }

    fn run_on(tag: &str, shards: &str, body: &[u8]) -> Result<String, Fault> {
        let (p, _scratch) = scratch(tag, body);
        let got = emit(&owned(&["--shards", shards, &p]));
        let _ = std::fs::remove_file(&p);
        got
    }

    fn unit(package: &str, kind: &str, target: &str, test: Option<&str>) -> Unit {
        Unit { package: package.into(), kind: kind.into(), target: target.into(), test: test.map(String::from) }
    }

    fn list_of(units: &[Unit]) -> Vec<u8> {
        let mut keys: Vec<String> = units.iter().map(Unit::key).collect();
        keys.sort();
        keys.iter().map(|k| format!("{}\n", k)).collect::<String>().into_bytes()
    }

    const C: &str = "test-shard-plan";

    // spec: evidence-kit/SPEC.md §The test shards — plan.json is the split's bytes for list.jsonl at
    // three shards, and the unreadable list's error document is error.json
    #[test]
    fn each_golden_is_the_renderers_bytes() {
        let list = contract_file(C, "list.jsonl");
        let got = run_on("golden", "3", list.as_bytes()).expect("the golden list plans");
        assert_eq!(got, contract_file(C, "plan.json"), "docs/contracts/test-shard-plan/v1/plan.json is stale; the split now writes:\n{}", got);
        let v: Value = serde_json::from_str(&got).unwrap();
        let empty = v["shards"].as_array().unwrap().iter().filter(|s| s["targets"].as_array().unwrap().is_empty()).count();
        assert_eq!(empty, 1, "the golden plan holds one empty shard");
        let kinds: BTreeSet<&str> = list.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).map(|u| match u["kind"].as_str().unwrap() {
            "lib" => "lib",
            "test" => "test",
            "doc" => "doc",
            k => panic!("the golden list holds a {} unit", k),
        }).collect();
        assert_eq!(kinds.len(), 3, "a lib, a test and a doc target");
        let e = emit(&owned(&["--shards", "3", "no/such/list.jsonl"])).expect_err("unreadable");
        assert_eq!((e.kind, e.status()), (Kind::Input, 3));
        assert_eq!(format!("{}\n", e.stdout.unwrap_or_default()), contract_file(C, "error.json"));
        let (scope, refined) = (scope_file("plan.json"), scope_file("refined.json"));
        for (name, flags) in [("scoped.json", &["--scope", &scope][..]), ("full.json", &["--full"][..]), ("refined.json", &["--scope", &refined][..])] {
            let got = staged("golden-stage", flags, list.as_bytes()).expect("the golden list plans");
            assert_eq!(got, contract_file(C, name), "docs/contracts/test-shard-plan/v1/{} is stale; the split now writes:\n{}", name, got);
        }
    }

    fn scope_file(name: &str) -> String {
        crate::walk::child(std::path::Path::new(env!("CARGO_MANIFEST_DIR")), &format!("../docs/contracts/test-scope-plan/v1/{}", name)).display().to_string()
    }

    fn staged(tag: &str, flags: &[&str], body: &[u8]) -> Result<String, Fault> {
        let (p, _scratch) = scratch(tag, body);
        let mut args = vec!["--shards", "3"];
        args.extend_from_slice(flags);
        args.push(&p);
        let got = emit(&owned(&args));
        let _ = std::fs::remove_file(&p);
        got
    }

    fn stage_of(plan: &str) -> Value {
        serde_json::from_str::<Value>(plan).unwrap()["inputs"]["stage"].clone()
    }

    // spec: evidence-kit/SPEC.md §The test shards — the stage each pair of flags declares: the scope
    // plan's base, head and digest, and for a scoped stage its root, its mapped paths and its
    // no-member paths as unowned
    #[test]
    fn each_flag_pair_declares_its_stage() {
        let list = contract_file(C, "list.jsonl");
        let plan = staged("none", &[], list.as_bytes()).unwrap();
        assert_eq!(stage_of(&plan), json!({"kind": "none"}));
        let scope = scope_file("outside-only.json");
        let digest = sha256::hex(std::fs::read(&scope).unwrap().as_slice());
        let (b, h) = ("1".repeat(40), "2".repeat(40));
        let got = stage_of(&staged("outside", &["--scope", &scope], list.as_bytes()).unwrap());
        assert_eq!(
            got,
            json!({"base": b, "head": h, "kind": "scoped", "mapped": [], "root": ".", "scope": digest, "unowned": ["ci/run.sh", "docs/guide.md"]}),
            "a no-member path is unowned"
        );
        let got = stage_of(&staged("outside-full", &["--full", "--scope", &scope], list.as_bytes()).unwrap());
        assert_eq!(got, json!({"base": b, "head": h, "kind": "full", "scope": digest}));
        let got = stage_of(&staged("mapped", &["--scope", &scope_file("mapped.json")], list.as_bytes()).unwrap());
        assert_eq!((got["root"].clone(), got["mapped"].clone()), (json!("ws"), json!(["tools/gen.rs", "ws/fixtures/shared/case.json"])));
        let e = staged("omitted", &["--scope", &scope_file("lock-omitted.json")], list.as_bytes()).expect_err("a trigger");
        assert_eq!((e.kind, e.status()), (Kind::Input, 3));
        assert!(e.message.contains("omits its scoped stage for lock") && e.message.contains("--full"), "{}", e.message);
        let got = stage_of(&staged("omitted-full", &["--scope", &scope_file("lock-omitted.json"), "--full"], list.as_bytes()).unwrap());
        assert_eq!(got["kind"], json!("full"));
        let refined = scope_file("refined.json");
        let under = staged("refined", &["--scope", &refined], list.as_bytes()).unwrap();
        assert_eq!(stage_of(&under)["refined"], json!(["inner"]), "the package of each unit with targets");
        assert_eq!(serde_json::from_str::<Value>(&under).unwrap()["contract"], json!("1.2.0"));
        assert_eq!(read_stage(&stage_of(&under)).ok().map(|s| s.refined), Some(owned(&["inner"])));
        let under = staged("refined-full", &["--scope", &refined, "--full"], list.as_bytes()).unwrap();
        assert_eq!(stage_of(&under).get("refined"), None, "a full stage was refined by nothing");
        assert_eq!(serde_json::from_str::<Value>(&under).unwrap()["contract"], json!("1.1.0"));
        for v in [stage_of(&plan), json!({"kind": "full"}), json!({"base": b, "head": h, "kind": "full", "scope": digest})] {
            assert!(read_stage(&v).is_ok(), "{}", v);
        }
    }

    // spec: evidence-kit/SPEC.md §The test shards — each scope-plan rule the split reads is an `input`
    // fault at 3, and a stage outside the four shapes is refused by the stage reader
    #[test]
    fn each_scope_plan_rule_is_an_input_fault() {
        let golden: Value = serde_json::from_str(&std::fs::read_to_string(scope_file("plan.json")).unwrap()).unwrap();
        let edit = |f: &dyn Fn(&mut Value)| {
            let mut v = golden.clone();
            f(&mut v);
            format!("{}\n", v).into_bytes()
        };
        let cases: Vec<(Vec<u8>, &str)> = vec![
            (b"nope".to_vec(), "is not JSON"),
            (edit(&|v| v["contract"] = json!("2.0.0")), "no `contract` of major 1"),
            (edit(&|v| v["inputs"]["base"] = json!("ABC")), "no `inputs.base` of 40 or 64"),
            (edit(&|v| v["inputs"]["head"] = json!(null)), "no `inputs.head` of 40 or 64"),
            (edit(&|v| v["inputs"]["root"] = json!("")), "`inputs.root` that is no non-empty string"),
            (edit(&|v| v["inputs"]["metadata"] = json!("not-a-digest")), "no `inputs.metadata` of 64"),
            (edit(&|v| v["stages"] = json!([{"kind": "full"}, {"kind": "full"}])), "no scoped stage first"),
            (edit(&|v| drop(v["stages"].as_array_mut().unwrap().pop())), "exactly two stages"),
            (edit(&|v| v["stages"][1] = json!({"kind": "scoped"})), "no full stage second"),
            (edit(&|v| v["stages"][0]["omitted"] = json!("lock")), "no `omitted` array"),
            (edit(&|v| v["unscoped"] = json!([{"path": "a", "reason": "elsewhere"}])), "no `reason` among"),
            (edit(&|v| v["unscoped"] = json!([{"reason": "lock"}])), "no `path` string"),
            (edit(&|v| v["mapped"] = json!([{"members": ["a"]}])), "a `mapped` entry with no `path`"),
            (edit(&|v| v["stages"][0]["units"][0]["targets"] = json!([])), "a `targets` that is not a non-empty array of objects"),
        ];
        let list = contract_file(C, "list.jsonl");
        for (bytes, rule) in &cases {
            let p = crate::scratch::temp(format!("cw-test-shard-scope-{}", std::process::id()));
            std::fs::write(&p, bytes).unwrap();
            let e = staged("scope-rule", &["--scope", &p.display().to_string()], list.as_bytes()).expect_err(rule);
            let _ = std::fs::remove_file(&p);
            assert_eq!((e.kind, e.status()), (Kind::Input, 3), "{}: {}", rule, e.message);
            assert!(e.contains(rule), "wanted '{}' in: {}", rule, e.message);
        }
        let refined = |r: Value| json!({"base": "1".repeat(40), "head": "1".repeat(40), "kind": "scoped", "mapped": [], "refined": r, "root": ".", "scope": "a".repeat(64), "unowned": []});
        let shapes = [
            (json!({"kind": "partial"}), "no `kind` among"),
            (json!({"head": "1".repeat(40), "kind": "none"}), "only a stage over a scope plan carries"),
            (json!({"head": "1".repeat(40), "kind": "full", "scope": "a".repeat(64)}), "no `base`"),
            (json!({"base": "1".repeat(40), "head": "1".repeat(40), "kind": "scoped", "scope": "a".repeat(64), "root": ".", "mapped": []}), "no `unowned`"),
            (json!({"base": "1".repeat(40), "head": "1".repeat(40), "kind": "scoped", "root": ".", "mapped": [], "unowned": []}), "no `scope` digest"),
            (json!({"kind": "none", "refined": ["a"]}), "gives its none stage a `refined`"),
            (json!({"base": "1".repeat(40), "head": "1".repeat(40), "kind": "full", "refined": ["a"], "scope": "a".repeat(64)}), "gives its full stage a `refined`"),
            (refined(json!([])), "a `refined` that is not one or more packages in strictly ascending order"),
            (refined(json!(["b", "a"])), "in strictly ascending order"),
            (refined(json!(["a", "a"])), "in strictly ascending order"),
            (refined(json!("a")), "no `refined` array of strings"),
            (refined(json!([1])), "no `refined` array of strings"),
        ];
        for (v, rule) in shapes {
            let e = read_stage(&v).err().unwrap_or_else(|| panic!("{} was read", v));
            assert!(e.contains(rule), "wanted '{}' in: {}", rule, e);
        }
    }

    // spec: evidence-kit/SPEC.md §The test shards — the escaping golden is its key, the split
    // accepts it, and each other spelling of the same key refuses at 3
    #[test]
    fn the_escaping_golden_is_canonical_and_each_other_spelling_is_refused() {
        let golden = contract_file(C, "key-escaping.jsonl");
        let line = golden.strip_suffix('\n').expect("one line ending in a newline");
        assert!(!line.contains('\n'), "one line");
        let u = unit("shard-golden", "test", "escaping", Some("names::café_\"quoted\"\ttab\u{1f}unit"));
        assert_eq!(line, u.key(), "the golden is the key of its unit");
        assert!(line.contains("café") && line.contains("\\\"quoted\\\"") && line.contains("\\ttab") && line.contains("\\u001funit"));
        run_on("escape-ok", "1", golden.as_bytes()).expect("the golden list plans");
        let alternatives = [
            ("non-ASCII as \\u00e9", line.replace("café", "caf\\u00e9")),
            ("non-ASCII as \\u00E9", line.replace("café", "caf\\u00E9")),
            ("a quote as \\u0022", line.replace("\\\"quoted\\\"", "\\u0022quoted\\u0022")),
            ("a tab as \\u0009", line.replace("\\ttab", "\\u0009tab")),
            ("a tab raw", line.replace("\\ttab", "\ttab")),
            ("U+001F in uppercase hex", line.replace("\\u001funit", "\\u001Funit")),
            ("U+001F raw", line.replace("\\u001funit", "\u{1f}unit")),
        ];
        for (what, alt) in alternatives {
            assert_ne!(alt, line, "{} spells the line unchanged", what);
            let e = run_on("escape-alt", "1", format!("{}\n", alt).as_bytes()).expect_err(what);
            assert_eq!((e.kind, e.status()), (Kind::Input, 3), "{}: {}", what, e.message);
            assert!(e.contains("line 1"), "{}: {}", what, e.message);
        }
    }

    // spec: evidence-kit/SPEC.md §The test shards — the argument grammar refuses at 2 with the error
    // document, before any list is read
    #[test]
    fn the_argument_grammar_exits_2() {
        let shapes: &[&[&str]] = &[
            &[],
            &["-"],
            &["--shards", "2"],
            &["--shards", "0", "-"],
            &["--shards", "01", "-"],
            &["--shards", "1025", "-"],
            &["--shards", "+2", "-"],
            &["--shards", "", "-"],
            &["--shards", "2", "--shards", "2", "-"],
            &["--shards", "2", "a.jsonl", "b.jsonl"],
            &["--shards", "2", "-", "-"],
            &["--bogus", "--shards", "2", "-"],
            &["--shards", "2", "--scope", "a.json", "--scope", "b.json", "-"],
            &["--shards", "2", "--scope", "", "-"],
            &["--shards", "2", "--scope"],
            &["--shards", "2", "--full", "--full", "-"],
        ];
        for args in shapes {
            let e = emit(&owned(args)).expect_err("a refusal");
            assert_eq!((e.kind, e.status()), (Kind::Usage, 2), "{:?}: {}", args, e.message);
            assert!(e.message.ends_with(USAGE), "{:?}: {}", args, e.message);
            assert_eq!(e.stdout.as_deref(), Some(r#"{"contract":"1.1.0","error":"usage"}"#));
        }
        assert_eq!(shard_count("1024"), Some(1024));
        assert_eq!(shard_count("1"), Some(1));
    }

    // spec: evidence-kit/SPEC.md §The test shards — each list rule broken is an `input` fault at 3
    // naming the line
    #[test]
    fn each_list_rule_is_an_input_fault_naming_the_line() {
        let a = r#"{"kind":"lib","package":"p","target":"p","test":"a"}"#;
        let b = r#"{"kind":"lib","package":"p","target":"p","test":"b"}"#;
        let cases: Vec<(String, &str)> = vec![
            (String::new(), "holds no line"),
            (a.to_string(), "line 1 does not end in a newline"),
            (format!("{}\n{}", a, b), "line 2 does not end in a newline"),
            (format!("{}\n\n{}\n", a, b), "line 2 is blank"),
            ("not json\n".into(), "line 1 is not JSON"),
            ("[]\n".into(), "line 1 is not one JSON object"),
            (r#"{"kind":"lib","package":"p","target":"p"}"#.to_string() + "\n", "line 1 gives no `test`"),
            (r#"{"kind":"doc","package":"p","target":"p","test":"x"}"#.to_string() + "\n", "carries the key `test`"),
            (r#"{"extra":"x","kind":"lib","package":"p","target":"p","test":"a"}"#.to_string() + "\n", "carries the key `extra`"),
            (r#"{"kind":"rlib","package":"p","target":"p","test":"a"}"#.to_string() + "\n", "the kind 'rlib'"),
            (r#"{"kind":"lib","package":"","target":"p","test":"a"}"#.to_string() + "\n", "no `package` as a non-empty string"),
            (r#"{"kind":"lib","package":"p","target":7,"test":"a"}"#.to_string() + "\n", "no `target` as a non-empty string"),
            (r#"{"package":"p","kind":"lib","target":"p","test":"a"}"#.to_string() + "\n", "line 1 is not spelled as its key"),
            (r#"{"kind": "lib","package":"p","target":"p","test":"a"}"#.to_string() + "\n", "line 1 is not spelled as its key"),
            (format!("{}\r\n", a), "line 1 is not spelled as its key"),
            (format!("{}\n{}\n", b, a), "line 2 is out of order"),
            (format!("{}\n{}\n", a, a), "line 2 names the unit of the line before it a second time"),
        ];
        for (body, rule) in &cases {
            let e = run_on("rule", "2", body.as_bytes()).expect_err(rule);
            assert_eq!((e.kind, e.status()), (Kind::Input, 3), "{}: {}", rule, e.message);
            assert!(e.contains(rule), "wanted '{}' in: {}", rule, e.message);
            assert_eq!(e.stdout.as_deref(), Some(r#"{"contract":"1.1.0","error":"input"}"#));
        }
    }

    // spec: evidence-kit/SPEC.md §The test shards — one unit set gives one plan in its sorted order,
    // and the same units in another order are refused
    #[test]
    fn the_same_units_in_two_orders_give_one_plan_or_a_refusal() {
        let units = [unit("p", "lib", "p", Some("z")), unit("p", "lib", "p", Some("a")), unit("q", "doc", "q", None), unit("p", "bin", "tool", Some("m"))];
        let sorted = list_of(&units);
        let first = run_on("order-a", "4", &sorted).unwrap();
        let mut reversed: Vec<&str> = std::str::from_utf8(&sorted).unwrap().lines().collect();
        reversed.reverse();
        let reversed = reversed.iter().map(|l| format!("{}\n", l)).collect::<String>();
        let e = run_on("order-b", "4", reversed.as_bytes()).expect_err("out of order");
        assert_eq!(e.status(), 3);
        assert!(e.contains("out of order"), "{}", e.message);
        assert_eq!(run_on("order-c", "4", &list_of(&[units[3].clone(), units[2].clone(), units[1].clone(), units[0].clone()])).unwrap(), first);
    }

    // spec: evidence-kit/SPEC.md §The test shards — the cap read on a file and on stdin, an input at
    // the cap read and one byte past it refused at 3
    #[test]
    fn the_read_cap_refuses_one_byte_past_it() {
        let sized = |n: usize| {
            let (head, tail) = (r#"{"kind":"lib","package":"p","target":"p","test":""#, "\"}\n");
            format!("{}{}{}", head, "x".repeat(n - head.len() - tail.len()), tail)
        };
        let (at, over) = (sized(CAP), sized(CAP + 1));
        assert_eq!((at.len(), over.len()), (CAP, CAP + 1));
        run_on("cap-at", "1", at.as_bytes()).expect("an input at the cap is read");
        let e = run_on("cap-over", "1", over.as_bytes()).expect_err("one byte over");
        assert_eq!((e.kind, e.status()), (Kind::Input, 3));
        assert!(e.contains("over the 4194304-byte read cap"), "{}", e.message);
        assert_eq!(capped(std::io::Cursor::new(at.as_bytes()), "-", "test list").unwrap().len(), CAP);
        let e = capped(std::io::Cursor::new(over.into_bytes()), "-", "test list").expect_err("stdin over");
        assert!(e.contains("the test list - is over the 4194304-byte read cap"), "{}", e.message);
    }

    // spec: evidence-kit/SPEC.md §The test shards — a `lib` unit's args select `--lib`, a `doc` unit's
    // `--doc` with no tests, any other kind its own flag and target
    #[test]
    fn the_kind_selects_the_args() {
        assert_eq!(args_of("p", "lib", "p_lib"), ["-p", "p", "--lib"]);
        assert_eq!(args_of("p", "doc", "p_lib"), ["-p", "p", "--doc"]);
        assert_eq!(args_of("p", "test", "integration"), ["-p", "p", "--test", "integration"]);
        assert_eq!(args_of("p", "example", "demo"), ["-p", "p", "--example", "demo"]);
        let plan: Value = serde_json::from_str(&render(&[unit("q", "doc", "q", None)], 1, "0", &json!({"kind": "none"}))).unwrap();
        assert_eq!(plan["shards"][0]["targets"][0].get("tests"), None, "a doc target carries no tests key");
    }

    // spec: evidence-kit/SPEC.md §The test shards — a unit's shard depends on that unit and the count
    // alone, so adding a unit moves no other
    #[test]
    fn a_units_shard_is_independent_of_the_other_units() {
        let base: Vec<Unit> = (0..40).map(|i| unit("p", "lib", "p", Some(&format!("t{:02}", i)))).collect();
        let before = assign(&base, 5);
        let mut more = base.clone();
        more.extend((0..40).map(|i| unit("q", "test", "it", Some(&format!("u{:02}", i)))));
        let after = assign(&more, 5);
        let key = ("p".to_string(), "lib".to_string(), "p".to_string());
        for s in 0..5 {
            assert_eq!(before[s].get(&key), after[s].get(&key), "shard {}", s);
        }
        let k = base[0].key();
        let want = u64::from_str_radix(&sha256::hex(k.as_bytes())[..16], 16).unwrap() % 5;
        assert_eq!(shard_of(&k, 5), want);
    }

    const MALFORMED: &[(&str, &str)] = &[
        ("contract-major.json", "/properties/contract/pattern"),
        ("shard-count.json", SHARD_COUNT_RULE),
        ("doc-with-tests.json", "/properties/shards/items/properties/targets/items/$ref/then/not"),
        ("misassigned.json", ASSIGNMENT_RULE),
        ("list-digest.json", "/properties/inputs/properties/list/$ref/pattern"),
        ("stage-kind.json", "/properties/inputs/properties/stage/$ref/properties/kind/enum"),
        ("scoped-without-scope.json", "/properties/inputs/properties/stage/$ref/then/required"),
        ("scoped-without-unowned.json", "/properties/inputs/properties/stage/$ref/then/required"),
        ("refined-empty.json", "/properties/inputs/properties/stage/$ref/properties/refined/minItems"),
        ("refined-on-full.json", "/properties/inputs/properties/stage/$ref/else/properties/refined"),
    ];

    const GOLDENS: &[&str] = &["plan.json", "scoped.json", "full.json", "refined.json"];

    const SHARD_COUNT_RULE: &str = "shards holds inputs.shards shards, each id its index";
    const ASSIGNMENT_RULE: &str = "each unit sits in the shard its key hashes to, and units counts them";

    // spec: evidence-kit/SPEC.md §The test shards — the rules no schema states: the shard count and
    // ids, and the hash assignment with its count
    pub(crate) fn plan_failures(schema: &Value, plan: &Value) -> Vec<String> {
        let mut out = failures(schema, plan);
        let n = plan["inputs"]["shards"].as_u64().unwrap_or(0);
        let shards = plan["shards"].as_array().cloned().unwrap_or_default();
        if shards.len() as u64 != n || shards.iter().enumerate().any(|(i, s)| s["id"].as_u64() != Some(i as u64)) {
            out.push(SHARD_COUNT_RULE.to_string());
        }
        let mut count = 0;
        let mut placed = true;
        for (i, s) in shards.iter().enumerate() {
            for t in s["targets"].as_array().into_iter().flatten() {
                let at = |test: Option<&str>| unit(t["package"].as_str().unwrap_or(""), t["kind"].as_str().unwrap_or(""), t["target"].as_str().unwrap_or(""), test);
                let units: Vec<Unit> = match t["tests"].as_array().filter(|_| t["kind"] != "doc") {
                    Some(tests) => tests.iter().map(|x| at(x.as_str())).collect(),
                    None => vec![at(None)],
                };
                for u in units {
                    count += 1;
                    placed &= n > 0 && shard_of(&u.key(), n) == i as u64;
                }
            }
        }
        if !placed || plan["units"].as_u64() != Some(count) {
            out.push(ASSIGNMENT_RULE.to_string());
        }
        out
    }

    // spec: evidence-kit/SPEC.md §The test shards — the golden breaks no rule, and each malformed
    // plan breaks exactly the one its name says
    #[test]
    fn the_golden_keeps_every_rule_and_each_malformed_plan_breaks_its_own() {
        let schema = contract_json(C, "schema.json");
        for name in GOLDENS {
            assert_eq!(plan_failures(&schema, &contract_json(C, name)), Vec::<String>::new(), "{}", name);
        }
        for (name, rule) in MALFORMED {
            let got = plan_failures(&schema, &contract_json(C, &format!("malformed/{}", name)));
            assert!(!got.is_empty() && got.iter().all(|l| l.starts_with(rule)), "malformed/{} breaks {:?}, not only {}", name, got, rule);
        }
    }

    // spec: evidence-kit/SPEC.md §The test shards — a `1.0.x` plan, which the merge still reads, holds
    // to the schema with no stage, and a later minor without one breaks the stage's requirement
    #[test]
    fn the_stage_is_required_past_contract_1_0() {
        let schema = contract_json(C, "schema.json");
        let mut old = contract_json(C, "plan.json");
        old["contract"] = serde_json::json!("1.0.0");
        old["inputs"].as_object_mut().unwrap().remove("stage");
        assert_eq!(plan_failures(&schema, &old), Vec::<String>::new());
        old["contract"] = serde_json::json!("1.1.0");
        assert_eq!(plan_failures(&schema, &old), vec!["/else/properties/inputs/required".to_string()]);
    }

    // spec: evidence-kit/SPEC.md §The test shards — the schema's property names and `required` sets
    // are the fields the split writes
    #[test]
    fn the_schema_names_the_fields_the_split_writes() {
        let schema = contract_json(C, "schema.json");
        let p = contract_json(C, "plan.json");
        let keys = |v: &Value| v.as_object().expect("an object").keys().cloned().collect::<BTreeSet<String>>();
        let required = |s: &Value| s["required"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<BTreeSet<String>>();
        assert_eq!((keys(&schema["properties"]), required(&schema)), (keys(&p), keys(&p)), "the plan's keys");
        let inputs = &schema["properties"]["inputs"];
        let past_1_0 = required(&schema["else"]["properties"]["inputs"]);
        assert_eq!((keys(&inputs["properties"]), &required(inputs) | &past_1_0), (keys(&p["inputs"]), keys(&p["inputs"])), "inputs");
        assert_eq!(past_1_0, BTreeSet::from(["stage".to_string()]), "only the stage waits on the contract minor");
        let stage = &schema["$defs"]["stage"];
        let (mut s_union, mut s_common): (BTreeSet<String>, Option<BTreeSet<String>>) = (BTreeSet::new(), None);
        for name in GOLDENS {
            let st = &contract_json(C, name)["inputs"]["stage"];
            s_union.extend(keys(st));
            s_common = Some(s_common.map_or_else(|| keys(st), |c| c.intersection(&keys(st)).cloned().collect()));
        }
        assert_eq!((keys(&stage["properties"]), required(stage)), (s_union, s_common.unwrap_or_default()), "a stage's keys");
        let shard = &schema["properties"]["shards"]["items"];
        assert_eq!((keys(&shard["properties"]), required(shard)), (keys(&p["shards"][0]), keys(&p["shards"][0])), "a shard");
        let target = &schema["$defs"]["target"];
        let (mut union, mut common): (BTreeSet<String>, Option<BTreeSet<String>>) = (BTreeSet::new(), None);
        for s in p["shards"].as_array().unwrap() {
            for t in s["targets"].as_array().unwrap() {
                union.extend(keys(t));
                common = Some(common.map_or_else(|| keys(t), |c| c.intersection(&keys(t)).cloned().collect()));
            }
        }
        assert_eq!((keys(&target["properties"]), required(target)), (union, common.unwrap_or_default()), "a target's keys");
    }
}
