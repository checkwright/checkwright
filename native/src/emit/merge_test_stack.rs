// spec: evidence-kit/SPEC.md §The test stack — one verification per head judged against the stack
// plan into the first failing head and the green prefix that may land
use super::merge_test_shards::{contract_ok, hex_of};
use super::test_scope_plan;
use super::test_shard_plan as split;
use super::test_stack_plan::{self as stack, StackPlan};
use crate::exit::{self, Fault};
use crate::{sha256, walk};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const KNOBS: &[&str] = &[];

pub const CONTRACT: &str = "1.0.0";

// spec: evidence-kit/SPEC.md §The test stack — the minor of a verdict that names a refined run
const CONTRACT_REFINED: &str = "1.1.0";

pub const USAGE: &str = "usage: --merge-test-stack [--scoped-unowned] [--scoped-refined] [--expect <head>=<digest>]... <stack-plan> <evidence>...";

pub fn run(args: &[String]) -> i32 {
    match merge(args) {
        Ok((verdict, findings, status)) => {
            for f in &findings {
                eprintln!("merge-test-stack: {}", f);
            }
            print!("{}", verdict);
            status
        }
        Err(e) => {
            eprintln!("merge-test-stack: {}", e.message);
            print!("{}", exit::error_document(CONTRACT, e.kind));
            e.status()
        }
    }
}

// spec: evidence-kit/SPEC.md §The test stack — the caller's two opt-outs, each lifting its own rule
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Policy {
    pub unowned: bool,
    pub refined: bool,
}

struct Args {
    policy: Policy,
    expect: Vec<(String, String)>,
    plan: String,
    evidence: Vec<String>,
}

// spec: evidence-kit/SPEC.md §The test stack — the options open the argument vector
fn parse(args: &[String]) -> Result<Args, Fault> {
    let (mut policy, mut expect, mut operands): (Policy, Vec<(String, String)>, Vec<String>) = (Policy::default(), Vec::new(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--scoped-unowned" | "--scoped-refined" if operands.is_empty() => {
                let lifted = if a == "--scoped-unowned" { &mut policy.unowned } else { &mut policy.refined };
                if std::mem::replace(lifted, true) {
                    return Err(Fault::usage(format!("{} is taken once\n{}", a, USAGE)));
                }
            }
            "--expect" if operands.is_empty() => {
                let v = it.next().ok_or_else(|| Fault::usage(format!("--expect takes one <head>=<digest>\n{}", USAGE)))?;
                let (h, d) = v
                    .split_once('=')
                    .filter(|(h, d)| hex_of(h, &[40, 64]) && hex_of(d, &[64]))
                    .ok_or_else(|| Fault::usage(format!("--expect '{}' is no <head>=<digest>, a full object name of 40 or 64 lowercase hex digits and a digest of 64\n{}", v, USAGE)))?;
                if expect.iter().any(|(e, _): &(String, String)| e == h) {
                    return Err(Fault::usage(format!("--expect names the head {} twice\n{}", h, USAGE)));
                }
                expect.push((h.to_string(), d.to_string()));
            }
            s if s.starts_with('-') => return Err(Fault::usage(format!("unrecognized option: {}\n{}", s, USAGE))),
            _ => operands.push(a.clone()),
        }
    }
    let (plan, evidence) = match operands.split_first() {
        Some((p, rest)) if !rest.is_empty() => (p.clone(), rest.to_vec()),
        Some(_) => return Err(Fault::usage(format!("no evidence named — pass the stack plan and at least one verification\n{}", USAGE))),
        None => return Err(Fault::usage(format!("no stack plan named\n{}", USAGE))),
    };
    Ok(Args { policy, expect, plan, evidence })
}

// spec: evidence-kit/SPEC.md §The test stack — a verification as its document states it, before the
// stack places it
struct Read {
    head: String,
    anchor: String,
    kind: String,
    pass: bool,
    plan: Option<String>,
    full: bool,
    owning: bool,
    root: String,
    mapped: Vec<String>,
    stated: Vec<String>,
    refined: Vec<String>,
}

fn read_evidence(bytes: &[u8]) -> Result<Read, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("is not JSON: {}", e))?;
    let o = v.as_object().ok_or("is not one JSON object")?;
    if !contract_ok(&v) {
        return Err("carries no `contract` of major 1".into());
    }
    match (o.contains_key("verdict"), o.contains_key("stages")) {
        (true, false) => {
            let stage = o.get("stage").ok_or("is a test-shard verdict with no `stage`, as one of contract 1.0.x is: a head's evidence names the anchor it was scoped against")?;
            let stage = split::read_stage(stage).map_err(|e| format!("gives a `stage` that {}", e))?;
            let (Some(head), Some(anchor)) = (stage.head.clone(), stage.base.clone()) else {
                return Err(format!("is a test-shard verdict whose stage is {} with no head: a head's evidence names the anchor it was scoped against", stage.kind));
            };
            if o.get("head").and_then(Value::as_str) != Some(head.as_str()) {
                return Err(format!("gives a `head` other than its stage's head {}", head));
            }
            let pass = match o.get("verdict").and_then(Value::as_str) {
                Some("pass") => true,
                Some("fail") => false,
                _ => return Err("gives no `verdict` of fail or pass".into()),
            };
            let plan = o.get("plan").and_then(Value::as_str).filter(|s| hex_of(s, &[64])).ok_or("gives no `plan` digest of 64 lowercase hex digits")?;
            let full = stage.kind == "full";
            Ok(Read { head, anchor, kind: stage.kind, pass, plan: Some(plan.to_string()), full, owning: true, root: stage.root, mapped: stage.mapped, stated: stage.unowned, refined: stage.refined })
        }
        (false, true) => {
            let s = test_scope_plan::read(bytes)?;
            if s.units > 0 || !s.omitted.is_empty() {
                return Err("is a test-scope plan with something to run, a unit or a trigger: its head's evidence is the test-shard verdict of that run".into());
            }
            Ok(Read { head: s.head, anchor: s.base, kind: "scoped".into(), pass: true, plan: None, full: false, owning: false, root: s.root, mapped: s.mapped, stated: s.no_member, refined: Vec::new() })
        }
        _ => Err("carries both `verdict` and `stages` or neither, so it is neither a test-shard verdict nor a test-scope plan".into()),
    }
}

pub struct Verification {
    pub head: usize,
    pub anchor: usize,
    pub pass: bool,
    pub unowned: Vec<String>,
    pub refined: Vec<String>,
}

impl Verification {
    // spec: evidence-kit/SPEC.md §The test stack — what a verification says of its head under the
    // policy, the unowned rule first where both hold
    fn standing(&self, policy: Policy) -> &'static str {
        if !self.pass {
            "fail"
        } else if !policy.unowned && !self.unowned.is_empty() {
            "unowned"
        } else if !policy.refined && !self.refined.is_empty() {
            "refined"
        } else {
            "pass"
        }
    }
}

fn in_root(root: &str, p: &str) -> bool {
    root == "." || walk::at_or_under(root, p)
}

// spec: evidence-kit/SPEC.md §The test stack — a verification's unowned paths
fn unowned_of(r: &Read, span: &[Vec<String>]) -> Vec<String> {
    if r.full {
        return Vec::new();
    }
    let mut out: BTreeSet<String> = r.stated.iter().cloned().collect();
    out.extend(span.iter().flatten().filter(|p| !r.owning || (!in_root(&r.root, p) && !r.mapped.contains(p))).cloned());
    out.into_iter().collect()
}

#[derive(Debug, PartialEq)]
pub struct Judgment {
    pub statuses: Vec<&'static str>,
    pub land: usize,
    pub first: Option<usize>,
    pub verdict: &'static str,
    pub probe: Option<(usize, usize)>,
    pub full: Vec<(usize, usize)>,
}

// spec: evidence-kit/SPEC.md §The test stack — the judgment, heads numbered 1 to N above the base 0
pub fn judge(n: usize, vs: &[Verification], policy: Policy) -> Judgment {
    let mut g = 0;
    while let Some(h) = vs.iter().filter(|v| v.pass && v.head > g && v.anchor <= g).map(|v| v.head).max() {
        g = h;
    }
    if let Some(low) = vs.iter().filter(|v| !v.pass).map(|v| v.head).min() {
        g = g.min(low - 1);
    }
    let red = vs.iter().filter(|v| !v.pass && v.anchor <= g).map(|v| v.head).min();
    let first = red.filter(|r| *r == g + 1);
    let statuses: Vec<&'static str> = (1..=n)
        .map(|h| {
            let named: Vec<&Verification> = vs.iter().filter(|v| v.head == h).collect();
            if h <= g {
                ["pass", "unowned", "refined"].into_iter().find(|s| named.iter().any(|v| v.standing(policy) == *s)).unwrap_or("covered")
            } else if first == Some(h) {
                "fail"
            } else if red.is_some_and(|r| h > r) || !named.is_empty() {
                "unverified"
            } else {
                "missing"
            }
        })
        .collect();
    let land = (1..=g).find(|h| statuses[h - 1] != "pass").map_or(g, |h| h - 1);
    let verdict = if land == n {
        "pass"
    } else if first.is_some() {
        "fail"
    } else {
        "incomplete"
    };
    let covered = (1..=n).find(|h| statuses[h - 1] == "covered");
    let probe = if verdict == "incomplete" || (verdict == "fail" && covered.is_some()) {
        let m = (g + red.unwrap_or(n + 1)) / 2;
        if m > g {
            Some((g, m))
        } else {
            covered.map(|c| (c - 1, c))
        }
    } else {
        None
    };
    let full = (1..=n).filter(|h| matches!(statuses[h - 1], "unowned" | "refined")).map(|h| (h - 1, h)).collect();
    Judgment { statuses, land, first, verdict, probe, full }
}

struct Placed {
    name: String,
    digest: String,
    plan_digest: String,
    read: Read,
    v: Verification,
}

fn finding(i: usize, head: &str, status: &str, named: &[String]) -> String {
    let why = match status {
        "fail" => "fail — a run of it over a green anchor failed".to_string(),
        "unverified" => "unverified — no verification of it stands on a green anchor".to_string(),
        "missing" => "missing — no evidence names it".to_string(),
        "refined" => format!("refined — its passing run took only the targets a reach document named of {}, and its --full run is owed", named.join(", ")),
        _ => format!("unowned — its passing run left out {}, and its --full run is owed", named.join(", ")),
    };
    format!("head {} ({}): {}", i, head, why)
}

fn render(sp: &StackPlan, plan_digest: &str, placed: &[Placed], j: &Judgment, policy: Policy) -> (String, Vec<String>) {
    let commit = |i: usize| if i == 0 { sp.base.clone() } else { sp.heads[i - 1].clone() };
    let probe = |(a, h): (usize, usize)| json!({"anchor": commit(a), "head": commit(h)});
    let mut findings = Vec::new();
    let mut heads = Vec::new();
    for (i, status) in j.statuses.iter().enumerate() {
        let mine: Vec<&Placed> = placed.iter().filter(|p| p.v.head == i + 1).collect();
        let evidence: Vec<Value> = mine
            .iter()
            .map(|p| {
                let mut e = json!({"anchor": commit(p.v.anchor), "digest": p.digest, "kind": p.read.kind, "outcome": if p.v.pass { "pass" } else { "fail" }, "unowned": p.v.unowned});
                if let Some(d) = &p.read.plan {
                    e["plan"] = json!(d);
                }
                if !p.v.refined.is_empty() {
                    e["refined"] = json!(p.v.refined);
                }
                e
            })
            .collect();
        if !matches!(*status, "pass" | "covered") {
            let short = mine.iter().filter(|p| p.v.standing(policy) == *status);
            let named: BTreeSet<String> = short.flat_map(|p| if *status == "refined" { p.v.refined.clone() } else { p.v.unowned.clone() }).collect();
            findings.push(finding(i + 1, &sp.heads[i], status, &named.into_iter().collect::<Vec<String>>()));
        }
        heads.push(json!({"evidence": evidence, "head": sp.heads[i], "status": status}));
    }
    let names_refined = policy.refined || sp.base_value.get("refined").is_some() || placed.iter().any(|p| !p.v.refined.is_empty());
    let mut doc = Map::new();
    doc.insert("base".into(), sp.base_value.clone());
    doc.insert("bisect".into(), j.probe.map_or(Value::Null, probe));
    doc.insert("contract".into(), if names_refined { CONTRACT_REFINED } else { CONTRACT }.into());
    doc.insert("findings".into(), json!(findings));
    doc.insert("first".into(), j.first.map_or(Value::Null, |f| commit(f).into()));
    doc.insert("full".into(), Value::Array(j.full.iter().map(|f| probe(*f)).collect()));
    doc.insert("heads".into(), Value::Array(heads));
    doc.insert("land".into(), if j.land == 0 { Value::Null } else { commit(j.land).into() });
    doc.insert("plan".into(), plan_digest.into());
    if policy.refined {
        doc.insert("refined".into(), "scoped".into());
    }
    doc.insert("unowned".into(), if policy.unowned { "scoped" } else { "full" }.into());
    doc.insert("verdict".into(), j.verdict.into());
    (format!("{}\n", Value::Object(doc)), findings)
}

fn merge(args: &[String]) -> Result<(String, Vec<String>, i32), Fault> {
    let a = parse(args)?;
    let plan_bytes = split::read_capped(&a.plan, "stack plan")?;
    let sp = stack::read(&plan_bytes).map_err(|e| Fault::input(format!("the stack plan {} {}", a.plan, e)))?;
    let plan_digest = sha256::hex(&plan_bytes);
    let mut reads = Vec::new();
    for f in &a.evidence {
        let bytes = split::read_capped(f, "evidence")?;
        let r = read_evidence(&bytes).map_err(|e| Fault::input(format!("the evidence {} {}", f, e)))?;
        reads.push((f.clone(), sha256::hex(&bytes), r));
    }
    // spec: evidence-kit/SPEC.md §The test stack — the set refused after every file is read: a head
    // outside the stack, an anchor not below its head, an `--expect` the evidence does not meet
    let index: BTreeMap<&str, usize> = std::iter::once((sp.base.as_str(), 0)).chain(sp.heads.iter().enumerate().map(|(i, h)| (h.as_str(), i + 1))).collect();
    let mut placed: BTreeMap<String, Placed> = BTreeMap::new();
    for (name, digest, read) in reads {
        let head = index.get(read.head.as_str()).copied().filter(|h| *h > 0).ok_or_else(|| Fault::refused(format!("the evidence {} names the head {}, which is no head of the stack plan {}", name, read.head, a.plan)))?;
        let anchor = index.get(read.anchor.as_str()).copied().filter(|x| *x < head).ok_or_else(|| {
            Fault::refused(format!("the evidence {} is anchored at {}, which is neither the base nor a head below its head {}", name, read.anchor, read.head))
        })?;
        let v = Verification { head, anchor, pass: read.pass, unowned: unowned_of(&read, &sp.paths[anchor..head]), refined: read.refined.clone() };
        let plan_digest = read.plan.clone().unwrap_or_else(|| digest.clone());
        placed.entry(digest.clone()).or_insert(Placed { name, digest, plan_digest, read, v });
    }
    for (h, d) in &a.expect {
        let i = index.get(h.as_str()).copied().filter(|i| *i > 0).ok_or_else(|| Fault::refused(format!("--expect names {}, which is no head of the stack plan {}", h, a.plan)))?;
        let mine: Vec<&Placed> = placed.values().filter(|p| p.v.head == i).collect();
        if let Some(p) = mine.iter().find(|p| p.plan_digest != *d) {
            return Err(Fault::refused(format!("head {} ({}) is expected to carry the plan {}, and the evidence {} carries {}", i, h, d, p.name, p.plan_digest)));
        }
        if mine.is_empty() {
            return Err(Fault::refused(format!("head {} ({}) is expected to carry the plan {}, and no evidence verifies it", i, h, d)));
        }
    }
    let placed: Vec<Placed> = placed.into_values().collect();
    let vs: Vec<Verification> = placed.iter().map(|p| Verification { head: p.v.head, anchor: p.v.anchor, pass: p.v.pass, unowned: p.v.unowned.clone(), refined: p.v.refined.clone() }).collect();
    let j = judge(sp.heads.len(), &vs, a.policy);
    let (doc, findings) = render(&sp, &plan_digest, &placed, &j, a.policy);
    Ok((doc, findings, i32::from(j.verdict != "pass")))
}

#[cfg(test)]
mod tests {
    use super::super::test_shard_plan::rules::{contract_file, contract_json, failures};
    use super::super::test_stack_plan::fixture::{self, head, BASE};
    use super::*;
    use crate::exit::Kind;

    const PLAN: &str = "test-stack-plan";
    const C: &str = "test-stack-verdict";

    fn owned(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    fn scope_digest() -> String {
        sha256::hex(contract_file("test-scope-plan", "plan.json").as_bytes())
    }

    fn shard_plan() -> String {
        sha256::hex(contract_file("test-shard-plan", "scoped.json").as_bytes())
    }

    // spec: evidence-kit/SPEC.md §The test stack — a test-shard verdict of head h over anchor a
    fn shard(h: usize, a: usize, verdict: &str, root: &str, mapped: &[&str]) -> Value {
        let mut v = contract_json("test-shard-verdict", if verdict == "pass" { "pass.json" } else { "fail.json" });
        v["head"] = json!(head(h));
        v["plan"] = json!(shard_plan());
        v["stage"] = json!({"base": head(a), "head": head(h), "kind": "scoped", "mapped": mapped, "root": root, "scope": scope_digest(), "unowned": []});
        v
    }

    // spec: evidence-kit/SPEC.md §The test stack — that verdict of a run whose stage names a refined
    // package
    fn refined(h: usize, a: usize, verdict: &str, root: &str) -> Value {
        let mut v = shard(h, a, verdict, root, &[]);
        v["contract"] = json!("1.2.0");
        v["stage"]["refined"] = json!(["core"]);
        v
    }

    fn full(h: usize, a: usize) -> Value {
        let mut v = contract_json("test-shard-verdict", "full.json");
        v["head"] = json!(head(h));
        v["stage"] = json!({"base": head(a), "head": head(h), "kind": "full", "scope": scope_digest()});
        v
    }

    fn empty(h: usize, a: usize) -> Value {
        let mut v = contract_json("test-scope-plan", "empty.json");
        v["inputs"]["base"] = json!(head(a));
        v["inputs"]["head"] = json!(head(h));
        v
    }

    struct Scratch(crate::scratch::Scratch);

    fn put(s: &Scratch, name: &str, body: &[u8]) -> String {
        let p = s.0.join(name);
        std::fs::write(&p, body).unwrap();
        p.display().to_string()
    }

    fn bytes(v: &Value) -> Vec<u8> {
        format!("{}\n", v).into_bytes()
    }

    fn merged(tag: &str, flags: &[&str], plan: &[u8], evidence: &[Value]) -> Result<(String, Vec<String>, i32), Fault> {
        let d = crate::scratch::temp(format!("cw-merge-stack-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let s = Scratch(d);
        let mut args = owned(flags);
        args.push(put(&s, "plan.json", plan));
        for (i, e) in evidence.iter().enumerate() {
            args.push(put(&s, &format!("evidence-{}.json", i), &bytes(e)));
        }
        merge(&args)
    }

    fn plan_of(name: &str) -> Vec<u8> {
        contract_file(PLAN, name).into_bytes()
    }

    fn verdict_of(tag: &str, flags: &[&str], plan: &str, evidence: &[Value]) -> (Value, i32) {
        let (doc, _, status) = merged(tag, flags, &plan_of(plan), evidence).unwrap_or_else(|e| panic!("{}: {}", tag, e.message));
        (serde_json::from_str(&doc).unwrap(), status)
    }

    fn goldens() -> Vec<(&'static str, &'static str, Vec<Value>)> {
        vec![
            ("pass.json", "plan.json", vec![shard(1, 0, "pass", ".", &[]), shard(2, 1, "pass", ".", &[]), empty(3, 2), full(4, 3)]),
            ("fail.json", "plan.json", vec![shard(1, 0, "pass", ".", &[]), shard(2, 1, "fail", ".", &[]), shard(3, 2, "pass", ".", &[]), shard(4, 3, "pass", ".", &[])]),
            ("bisect.json", "unproven.json", vec![shard(2, 0, "pass", ".", &[])]),
            ("unowned.json", "plan.json", vec![shard(1, 0, "pass", ".", &[]), shard(2, 1, "pass", "ws", &[]), empty(3, 2), shard(4, 3, "pass", ".", &[])]),
            ("refined.json", "plan.json", vec![shard(1, 0, "pass", ".", &[]), refined(2, 1, "pass", "."), empty(3, 2), full(4, 3)]),
        ]
    }

    // spec: evidence-kit/SPEC.md §The test stack — each verdict golden is the merge's bytes over the
    // fixed stack, at its exit, and a head outside the stack is error.json at 2
    #[test]
    fn each_golden_is_the_merges_bytes() {
        for (name, plan, evidence) in goldens() {
            let (doc, findings, status) = merged(name, &[], &plan_of(plan), &evidence).unwrap_or_else(|e| panic!("{}: {}", name, e.message));
            assert_eq!(doc, contract_file(C, name), "docs/contracts/test-stack-verdict/v1/{} is stale; the merge now writes:\n{}", name, doc);
            let v: Value = serde_json::from_str(&doc).unwrap();
            assert_eq!(status, i32::from(v["verdict"] != "pass"), "{}", name);
            assert_eq!(json!(findings), v["findings"], "{}", name);
        }
        let e = merged("error", &[], &plan_of("plan.json"), &[shard(5, 4, "pass", ".", &[])]).expect_err("a head outside");
        assert_eq!((e.kind, e.status()), (Kind::Refused, 2), "{}", e.message);
        assert!(e.message.contains("no head of the stack plan"), "{}", e.message);
        assert_eq!(exit::error_document(CONTRACT, e.kind), contract_file(C, "error.json"));
    }

    // spec: evidence-kit/SPEC.md §The test stack — the argument vector refused at 2
    #[test]
    fn the_argument_grammar_exits_2() {
        let h = head(1);
        let d = "a".repeat(64);
        let pair = format!("{}={}", h, d);
        let shapes: Vec<Vec<String>> = vec![
            owned(&[]),
            owned(&["plan.json"]),
            owned(&["--scoped-unowned", "--scoped-unowned", "p", "e"]),
            owned(&["p", "--scoped-unowned", "e"]),
            owned(&["--scoped-refined", "--scoped-refined", "p", "e"]),
            owned(&["p", "--scoped-refined", "e"]),
            owned(&["--expect"]),
            owned(&["--expect", &h, "p", "e"]),
            owned(&["--expect", &format!("{}={}", &h[..12], d), "p", "e"]),
            owned(&["--expect", &format!("{}={}", h, &d[..40]), "p", "e"]),
            owned(&["--expect", &format!("{}={}", "A".repeat(40), d), "p", "e"]),
            owned(&["--expect", &pair, "--expect", &pair, "p", "e"]),
            owned(&["--json", "p", "e"]),
            owned(&["p", "-", "e"]),
        ];
        for args in shapes {
            let e = parse(&args).err().unwrap_or_else(|| panic!("{:?} parsed", args));
            assert_eq!((e.kind, e.status()), (Kind::Usage, 2), "{:?}: {}", args, e.message);
            assert!(e.message.ends_with(USAGE), "{:?}: {}", args, e.message);
        }
        let a = parse(&owned(&["--expect", &pair, "--scoped-unowned", "p", "e", "f"])).expect("options first");
        assert_eq!((a.policy, a.expect.len(), a.plan.as_str(), a.evidence.len()), (UNOWNED, 1, "p", 2));
        let a = parse(&owned(&["--scoped-refined", "--scoped-unowned", "p", "e"])).expect("both options");
        assert_eq!(a.policy, BOTH);
    }

    const FULL: Policy = Policy { unowned: false, refined: false };
    const UNOWNED: Policy = Policy { unowned: true, refined: false };
    const REFINED: Policy = Policy { unowned: false, refined: true };
    const BOTH: Policy = Policy { unowned: true, refined: true };

    fn v(head: usize, anchor: usize, pass: bool) -> Verification {
        Verification { head, anchor, pass, unowned: Vec::new(), refined: Vec::new() }
    }

    fn short(head: usize, anchor: usize) -> Verification {
        Verification { unowned: vec!["tools/gen.rs".into()], ..v(head, anchor, true) }
    }

    // spec: evidence-kit/SPEC.md §The test stack — each status and verdict of the judgment
    #[test]
    fn each_status_and_verdict_of_the_judgment() {
        let j = judge(4, &[v(1, 0, true), v(2, 1, true), v(3, 2, true), v(4, 3, true)], FULL);
        assert_eq!((j.statuses.clone(), j.land, j.verdict, j.probe), (vec!["pass"; 4], 4, "pass", None));
        let j = judge(4, &[v(1, 0, true), v(2, 1, false), v(3, 2, true), v(4, 3, true)], FULL);
        assert_eq!((j.statuses.clone(), j.land, j.first, j.verdict, j.probe), (vec!["pass", "fail", "unverified", "unverified"], 1, Some(2), "fail", None));
        let j = judge(4, &[v(1, 0, true), v(2, 1, true), v(4, 3, true)], FULL);
        assert_eq!((j.statuses.clone(), j.land, j.verdict, j.probe), (vec!["pass", "pass", "missing", "unverified"], 2, "incomplete", Some((2, 3))));
        let j = judge(4, &[v(2, 0, true)], FULL);
        assert_eq!((j.statuses.clone(), j.land, j.verdict, j.probe), (vec!["covered", "pass", "missing", "missing"], 0, "incomplete", Some((2, 3))));
        let j = judge(4, &[v(4, 0, true)], FULL);
        assert_eq!((j.statuses.clone(), j.land, j.verdict, j.probe), (vec!["covered", "covered", "covered", "pass"], 0, "incomplete", Some((0, 1))));
        let j = judge(4, &[v(1, 0, true), short(2, 1), v(3, 2, true), v(4, 3, true)], FULL);
        assert_eq!((j.statuses.clone(), j.land, j.verdict, j.probe, j.full.clone()), (vec!["pass", "unowned", "pass", "pass"], 1, "incomplete", None, vec![(1, 2)]));
        let j = judge(4, &[v(1, 0, true), short(2, 1), v(3, 2, true), v(4, 3, true)], UNOWNED);
        assert_eq!((j.statuses.clone(), j.land, j.verdict, j.full.clone()), (vec!["pass"; 4], 4, "pass", vec![]));
        for policy in [FULL, UNOWNED, REFINED, BOTH] {
            let red = Verification { pass: false, refined: vec!["core".into()], ..short(2, 1) };
            let j = judge(4, &[v(1, 0, true), red, v(3, 2, true), v(4, 3, true)], policy);
            assert_eq!((j.first, j.verdict), (Some(2), "fail"), "a failing run that is unowned and refined fails under any policy");
        }
        let j = judge(4, &[v(1, 0, true), short(2, 1), v(3, 2, true), v(4, 3, true), v(2, 1, true)], FULL);
        assert_eq!((j.statuses[1], j.land, j.verdict), ("pass", 4, "pass"), "the --full run joining the set");
    }

    // spec: evidence-kit/SPEC.md §The test stack — a red midpoint narrows the span and the next probe
    // is never the probe already run, so the rounds reach the first failing head
    #[test]
    fn a_red_midpoint_narrows_the_span() {
        let j = judge(4, &[v(2, 0, false)], FULL);
        assert_eq!((j.statuses.clone(), j.first, j.verdict, j.probe), (vec!["missing", "unverified", "unverified", "unverified"], None, "incomplete", Some((0, 1))));
        let j = judge(8, &[v(4, 0, false), v(2, 0, true)], FULL);
        assert_eq!((j.first, j.verdict, j.probe), (None, "incomplete", Some((2, 3))));
        let j = judge(8, &[v(4, 0, false), v(2, 0, true), v(3, 2, false)], FULL);
        assert_eq!((j.statuses[..4].to_vec(), j.first, j.verdict, j.land, j.probe), (vec!["covered", "pass", "fail", "unverified"], Some(3), "fail", 0, Some((0, 1))));
        let j = judge(8, &[v(4, 0, false), v(2, 0, true), v(3, 2, false), v(1, 0, true)], FULL);
        assert_eq!((j.land, j.verdict, j.probe), (2, "fail", None));
    }

    // spec: evidence-kit/SPEC.md §The test stack — every break position and every shape: the
    // bisection's rounds, then its covered heads, reach the parallel shape's `land` and `first`
    #[test]
    fn the_two_shapes_reach_one_verdict_over_a_persisting_break() {
        for n in 1..=9 {
            for brk in 1..=n + 1 {
                let green = |h: usize| h < brk;
                let par: Vec<Verification> = (1..=n).map(|h| v(h, h - 1, green(h))).collect();
                let want = judge(n, &par, FULL);
                let mut set: Vec<Verification> = Vec::new();
                let mut rounds = 0;
                let got = loop {
                    let j = judge(n, &set, FULL);
                    let Some((a, h)) = j.probe else { break j };
                    assert!(!set.iter().any(|x| (x.head, x.anchor) == (h, a)), "n {} break {}: the probe ({}, {}) repeats", n, brk, a, h);
                    set.push(v(h, a, green(h)));
                    rounds += 1;
                    assert!(rounds <= 2 * n + 2, "n {} break {}: no end", n, brk);
                };
                assert_eq!((got.land, got.first, got.verdict), (want.land, want.first, want.verdict), "n {} break {}", n, brk);
            }
        }
    }

    // spec: evidence-kit/SPEC.md §The test stack — a bisection probe over a clean stack lands below
    // its covered head, and a repaired break's covered red head is never landed
    #[test]
    fn a_covered_head_is_never_landed() {
        let j = judge(4, &[v(4, 0, true)], FULL);
        assert_eq!((j.land, j.probe), (0, Some((0, 1))));
        let j = judge(4, &[v(4, 0, true), v(1, 0, true), v(2, 1, true)], FULL);
        assert_eq!((j.land, j.probe), (2, Some((2, 3))));
        let j = judge(4, &[v(4, 0, true), v(1, 0, true), v(2, 1, true), v(3, 2, false)], FULL);
        assert_eq!((j.statuses.clone(), j.land, j.first, j.verdict, j.probe), (vec!["pass", "pass", "fail", "unverified"], 2, Some(3), "fail", None), "the repaired red head");
    }

    // spec: evidence-kit/SPEC.md §The test stack — a span's path outside its root and unmapped is
    // unowned, a mapped one not, and a path changed and restored inside a span counts
    #[test]
    fn a_spans_unowned_paths() {
        let read = |root: &str, mapped: &[&str], stated: &[&str], full: bool| Read {
            head: head(2),
            anchor: BASE.into(),
            kind: if full { "full" } else { "scoped" }.into(),
            pass: true,
            plan: None,
            full,
            owning: true,
            root: root.into(),
            mapped: mapped.iter().map(|s| s.to_string()).collect(),
            stated: stated.iter().map(|s| s.to_string()).collect(),
            refined: Vec::new(),
        };
        let span = vec![fixture::paths(1), fixture::paths(2)];
        assert_eq!(unowned_of(&read(".", &[], &[], false), &span), Vec::<String>::new());
        assert_eq!(unowned_of(&read("ws", &[], &[], false), &span), vec!["crates/core/src/lib.rs", "tools/gen.rs"]);
        assert_eq!(unowned_of(&read("ws", &["tools/gen.rs"], &[], false), &span), vec!["crates/core/src/lib.rs"]);
        assert_eq!(unowned_of(&read("ws", &[], &["ws/x.md"], false), &[]), vec!["ws/x.md"]);
        assert_eq!(unowned_of(&read("ws", &[], &[], true), &span), Vec::<String>::new());
        let restored = vec![vec!["ci/run.sh".to_string()], vec!["ci/run.sh".to_string()]];
        assert_eq!(unowned_of(&read("ws", &[], &[], false), &restored), vec!["ci/run.sh"], "the union, never the net change");
    }

    // spec: evidence-kit/SPEC.md §The test stack — a scope plan with nothing to run passes cleanly only
    // over an empty change, and a passing unowned run lands under --scoped-unowned with its paths listed
    #[test]
    fn an_empty_scope_plan_and_the_scoped_unowned_policy() {
        let (got, status) = verdict_of("empty-over-change", &[], "plan.json", &[shard(1, 0, "pass", ".", &[]), empty(2, 1), empty(3, 2), full(4, 3)]);
        assert_eq!((got["heads"][1]["status"].clone(), got["heads"][1]["evidence"][0]["unowned"].clone(), status), (json!("unowned"), json!(["tools/gen.rs", "ws/crates/app/src/main.rs"]), 1), "a scope plan with nothing to run owns no path its span changes");
        let base = goldens().into_iter().find(|g| g.0 == "unowned.json").unwrap();
        let (got, status) = verdict_of("scoped-unowned", &["--scoped-unowned"], "plan.json", &base.2);
        assert_eq!((got["verdict"].clone(), got["unowned"].clone(), got["full"].clone(), status), (json!("pass"), json!("scoped"), json!([]), 0));
        assert_eq!(got["heads"][1]["evidence"][0]["unowned"], json!(["tools/gen.rs"]));
        let mut evidence = base.2.clone();
        evidence.push(full(2, 1));
        let (got, status) = verdict_of("full-joins", &[], "plan.json", &evidence);
        assert_eq!((got["verdict"].clone(), got["land"].clone(), got["heads"][1]["evidence"].as_array().unwrap().len(), status), (json!("pass"), json!(head(4)), 2, 0));
        let mut v = empty(2, 1);
        v["stages"][0]["units"] = json!([{"args": ["-p", "core"], "package": "core", "path": "crates/core/src/lib.rs", "reason": "changed"}]);
        let e = merged("scope-with-unit", &[], &plan_of("plan.json"), &[v]).expect_err("a unit");
        assert_eq!(e.status(), 3, "{}", e.message);
    }

    // spec: evidence-kit/SPEC.md §The test stack — the four pairings of the two options over a passing
    // run that is unowned, refined, both and neither: each option lifts its own rule alone
    #[test]
    fn each_option_lifts_its_own_rule_alone() {
        let unowned = |x: Verification| Verification { unowned: vec!["tools/gen.rs".into()], ..x };
        let refined = |x: Verification| Verification { refined: vec!["core".into()], ..x };
        let cases = [
            (v(1, 0, true), ["pass"; 4]),
            (unowned(v(1, 0, true)), ["unowned", "pass", "unowned", "pass"]),
            (refined(v(1, 0, true)), ["refined", "refined", "pass", "pass"]),
            (refined(unowned(v(1, 0, true))), ["unowned", "refined", "unowned", "pass"]),
        ];
        for (x, want) in cases {
            for (policy, status) in [FULL, UNOWNED, REFINED, BOTH].into_iter().zip(want) {
                let j = judge(1, std::slice::from_ref(&x), policy);
                let clean = status == "pass";
                let owed = if clean { vec![] } else { vec![(0, 1)] };
                assert_eq!((j.statuses[0], j.land, j.verdict, j.probe, j.full), (status, usize::from(clean), if clean { "pass" } else { "incomplete" }, None, owed), "{:?} {:?} under {:?}", x.unowned, x.refined, policy);
            }
        }
        let j = judge(1, &[refined(v(1, 0, true)), unowned(v(1, 0, true))], FULL);
        assert_eq!(j.statuses, vec!["unowned"], "two short runs of one head: the unowned one names it");
        let j = judge(2, &[refined(v(1, 0, true)), v(1, 0, true), v(2, 1, true)], FULL);
        assert_eq!((j.land, j.verdict), (2, "pass"), "the --full run joining the set");
    }

    // spec: evidence-kit/SPEC.md §The test stack — a refined run names its packages under either
    // policy, the verdict states the policy, and the minor rises only where a refined run is named
    #[test]
    fn a_refined_run_is_named_and_lands_only_under_its_option() {
        let set = goldens().into_iter().find(|g| g.0 == "refined.json").unwrap().2;
        let (got, status) = verdict_of("refined-full", &[], "plan.json", &set);
        assert_eq!((got["land"].clone(), got["contract"].clone(), got.get("refined"), status), (json!(head(1)), json!("1.1.0"), None, 1));
        let said = got["findings"][0].as_str().unwrap();
        assert!(said.contains("refined") && said.contains("core") && said.contains("--full run is owed"), "{}", said);
        let (got, status) = verdict_of("refined-scoped", &["--scoped-refined"], "plan.json", &set);
        assert_eq!((got["verdict"].clone(), got["refined"].clone(), got["unowned"].clone(), got["full"].clone(), got["contract"].clone(), status), (json!("pass"), json!("scoped"), json!("full"), json!([]), json!("1.1.0"), 0));
        assert_eq!(got["heads"][1]["evidence"][0]["refined"], json!(["core"]), "named either way");
        let (got, status) = verdict_of("refined-red", &["--scoped-refined"], "plan.json", &[shard(1, 0, "pass", ".", &[]), refined(2, 1, "fail", ".")]);
        assert_eq!((got["verdict"].clone(), got["first"].clone(), status), (json!("fail"), json!(head(2)), 1));
        let plain = &goldens()[0].2;
        assert_eq!(verdict_of("no-refined", &["--scoped-unowned"], "plan.json", plain).0["contract"], json!("1.0.0"));
        assert_eq!(verdict_of("policy-alone", &["--scoped-refined"], "plan.json", plain).0["contract"], json!("1.1.0"));
        let above = [shard(5, 4, "pass", ".", &[]), full(6, 5)];
        let (got, status) = verdict_of("over-refined-base", &[], "derived-refined.json", &above);
        assert_eq!((got["base"]["refined"].clone(), got["contract"].clone(), got.get("refined"), status), (json!(true), json!("1.1.0"), None, 0), "a base derived under the option");
        let mut bad = set[1].clone();
        bad["stage"]["refined"] = json!([]);
        assert_eq!(merged("refined-empty", &[], &plan_of("plan.json"), &[bad]).expect_err("an empty list").status(), 3);
    }

    fn unowned_scope(span_paths: &[&str]) -> Value {
        let mut v = empty(2, 1);
        v["unscoped"] = json!(span_paths.iter().map(|p| json!({"path": p, "reason": "no-member"})).collect::<Vec<Value>>());
        v
    }

    // spec: evidence-kit/SPEC.md §The test stack — evidence reuse: a second shard plan digest is a
    // second entry, the same bytes twice are one, and a head by any other commit is refused at 2
    #[test]
    fn evidence_is_reused_only_as_the_document_it_was() {
        let one = shard(1, 0, "pass", ".", &[]);
        let mut other = one.clone();
        other["plan"] = json!("b".repeat(64));
        let (got, _) = verdict_of("reuse", &[], "plan.json", &[one.clone(), one.clone(), other.clone()]);
        let ev = got["heads"][0]["evidence"].as_array().unwrap();
        assert_eq!(ev.len(), 2, "two digests, two entries; the same bytes, one");
        assert!(ev.windows(2).all(|w| w[0]["digest"].as_str() < w[1]["digest"].as_str()), "in digest order");
        let mut red = other.clone();
        red["verdict"] = json!("fail");
        let (got, _) = verdict_of("reuse-red", &[], "plan.json", &[one.clone(), red]);
        assert_eq!(got["heads"][0]["status"], json!("fail"), "a failing one still fails");
        let mut abbreviated = one.clone();
        abbreviated["head"] = json!("1".repeat(64));
        abbreviated["stage"]["head"] = json!("1".repeat(64));
        let e = merged("reuse-other-commit", &[], &plan_of("plan.json"), &[abbreviated]).expect_err("another commit");
        assert_eq!(e.status(), 2, "{}", e.message);
        let mut off = one.clone();
        off["stage"]["base"] = json!(head(2));
        let e = merged("anchor-above", &[], &plan_of("plan.json"), &[off]).expect_err("an anchor above");
        assert!(e.status() == 2 && e.message.contains("neither the base nor a head below"), "{}", e.message);
        let (got, _) = verdict_of("no-member", &[], "plan.json", &[one, unowned_scope(&["docs/guide.md"])]);
        assert_eq!(got["heads"][1]["evidence"][0]["unowned"], json!(["docs/guide.md", "tools/gen.rs", "ws/crates/app/src/main.rs"]));
    }

    // spec: evidence-kit/SPEC.md §The test stack — each --expect refusal at 2 naming its head
    #[test]
    fn each_expect_refusal_names_its_head() {
        let ok = format!("{}={}", head(1), shard_plan());
        let (_, status) = verdict_of("expect-ok", &["--expect", &ok], "plan.json", &goldens()[0].2);
        assert_eq!(status, 0);
        let scope = format!("{}={}", head(3), sha256::hex(&bytes(&empty(3, 2))));
        assert_eq!(verdict_of("expect-scope", &["--expect", &scope], "plan.json", &goldens()[0].2).1, 0, "a scope plan's plan digest is its own");
        let cases: Vec<(String, Vec<Value>, &str)> = vec![
            (format!("{}={}", head(1), "c".repeat(64)), goldens()[0].2.clone(), "the evidence"),
            (format!("{}={}", head(2), shard_plan()), vec![shard(1, 0, "pass", ".", &[])], "no evidence verifies it"),
            (format!("{}={}", head(7), shard_plan()), goldens()[0].2.clone(), "no head of the stack plan"),
        ];
        for (pair, evidence, why) in cases {
            let e = merged("expect", &["--expect", &pair], &plan_of("plan.json"), &evidence).expect_err(why);
            assert_eq!((e.kind, e.status()), (Kind::Refused, 2), "{}", e.message);
            assert!(e.message.contains(why) && e.message.contains(&pair[..40]), "{}: {}", why, e.message);
        }
    }

    // spec: evidence-kit/SPEC.md §The test stack — each evidence and plan rule at 3
    #[test]
    fn each_document_rule_is_an_input_fault() {
        let edit = |f: &dyn Fn(&mut Value), v: Value| {
            let mut v = v;
            f(&mut v);
            v
        };
        let cases: Vec<(Value, &str)> = vec![
            (edit(&|v| drop(v.as_object_mut().unwrap().remove("stage")), shard(1, 0, "pass", ".", &[])), "no `stage`"),
            (edit(&|v| v["stage"] = json!({"kind": "none"}), shard(1, 0, "pass", ".", &[])), "stage is none with no head"),
            (edit(&|v| v["stage"] = json!({"kind": "full"}), shard(1, 0, "pass", ".", &[])), "stage is full with no head"),
            (edit(&|v| v["head"] = json!(head(2)), shard(1, 0, "pass", ".", &[])), "other than its stage's head"),
            (edit(&|v| v["stages"] = json!([]), shard(1, 0, "pass", ".", &[])), "both"),
            (edit(&|v| v["stages"][0]["omitted"] = json!(["lock"]), empty(1, 0)), "something to run"),
            (edit(&|v| drop(v["stages"].as_array_mut().unwrap().pop()), empty(1, 0)), "exactly two stages"),
            (edit(&|v| v["inputs"]["metadata"] = json!("not-a-digest"), empty(1, 0)), "no `inputs.metadata`"),
            (edit(&|v| v["contract"] = json!("2.0.0"), shard(1, 0, "pass", ".", &[])), "no `contract` of major 1"),
        ];
        for (doc, rule) in cases {
            let e = merged("document", &[], &plan_of("plan.json"), &[doc]).err().unwrap_or_else(|| panic!("'{}' merged", rule));
            assert_eq!((e.kind, e.status()), (Kind::Input, 3), "{}: {}", rule, e.message);
            assert!(e.message.contains(rule), "wanted '{}' in: {}", rule, e.message);
        }
        let e = merged("bad-plan", &[], contract_file(PLAN, "malformed/chain-break.json").as_bytes(), &[shard(1, 0, "pass", ".", &[])]).expect_err("a chain break");
        assert_eq!(e.status(), 3, "{}", e.message);
        for (golden, key, evidence) in [("plan.json", "plan", shard(1, 0, "pass", ".", &[])), ("plan.json", "verdict", shard(1, 0, "pass", ".", &[])), ("derived.json", "verdict", shard(5, 4, "pass", ".", &[]))] {
            for bad in [json!(42), json!(null), json!({})] {
                let mut p = contract_json(PLAN, golden);
                p["base"][key] = bad.clone();
                let e = merged("base-digest", &[], &bytes(&p), std::slice::from_ref(&evidence)).err().unwrap_or_else(|| panic!("a {} base's `{}` of {} merged", golden, key, bad));
                assert_eq!((e.kind, e.status()), (Kind::Input, 3), "{} {} {}: {}", golden, key, bad, e.message);
                assert!(e.message.contains("not 64 lowercase hex digits"), "{}", e.message);
            }
        }
    }

    const FIRST_RULE: &str = "first names the head whose status is fail, and is null where none is";
    const ABOVE_RULE: &str = "every head above a fail head is unverified";
    const VERDICT_RULE: &str = "verdict is pass where land is the top head, fail where first names one, else incomplete";
    const LAND_FIRST: &str = "land is below the head whose status is fail";
    const LAND_COVERED: &str = "no head at or below land is covered";
    const LAND_UNOWNED: &str = "no head at or below land is unowned";
    const LAND_REFINED: &str = "no head at or below land is refined";
    const FULL_RULE: &str = "full names each unowned or refined head against the head below it, and no other";

    fn verdict_failures(schema: &Value, v: &Value) -> Vec<String> {
        let mut out = failures(schema, v);
        let heads: Vec<(Value, &str)> = v["heads"].as_array().map(|a| a.iter().map(|h| (h["head"].clone(), h["status"].as_str().unwrap_or(""))).collect()).unwrap_or_default();
        let at = |c: &Value| heads.iter().position(|(h, _)| h == c).map_or(0, |i| i + 1);
        let fail = heads.iter().position(|(_, s)| *s == "fail").map(|i| i + 1);
        if fail.map_or(Value::Null, |i| heads[i - 1].0.clone()) != v["first"] {
            out.push(FIRST_RULE.into());
        }
        if fail.is_some_and(|f| heads[f..].iter().any(|(_, s)| *s != "unverified")) {
            out.push(ABOVE_RULE.into());
        }
        let land = at(&v["land"]);
        let want = if land == heads.len() {
            "pass"
        } else if !v["first"].is_null() {
            "fail"
        } else {
            "incomplete"
        };
        if v["verdict"] != want {
            out.push(VERDICT_RULE.into());
        }
        if fail.is_some_and(|f| land >= f) {
            out.push(LAND_FIRST.into());
        }
        if heads[..land].iter().any(|(_, s)| *s == "covered") {
            out.push(LAND_COVERED.into());
        }
        if heads[..land].iter().any(|(_, s)| *s == "unowned") {
            out.push(LAND_UNOWNED.into());
        }
        if heads[..land].iter().any(|(_, s)| *s == "refined") {
            out.push(LAND_REFINED.into());
        }
        let below = |i: usize| if i == 0 { v["base"]["commit"].clone() } else { heads[i - 1].0.clone() };
        let owed: Vec<Value> = heads.iter().enumerate().filter(|(_, (_, s))| matches!(*s, "unowned" | "refined")).map(|(i, (h, _))| json!({"anchor": below(i), "head": h})).collect();
        if v["full"] != json!(owed) {
            out.push(FULL_RULE.into());
        }
        out
    }

    type Edit = fn(&mut Value);

    const MALFORMED: &[(&str, &str, &str, Edit)] = &[
        ("contract-major.json", "pass.json", "/properties/contract/pattern", |v| v["contract"] = json!("2.0.0")),
        ("pass-with-first.json", "pass.json", FIRST_RULE, |v| v["first"] = v["heads"][1]["head"].clone()),
        ("land-above-first.json", "fail.json", LAND_FIRST, |v| v["land"] = v["heads"][2]["head"].clone()),
        ("land-over-covered.json", "bisect.json", LAND_COVERED, |v| v["land"] = v["heads"][0]["head"].clone()),
        ("land-over-unowned.json", "unowned.json", LAND_UNOWNED, |v| v["land"] = v["heads"][1]["head"].clone()),
        ("unowned-without-full.json", "unowned.json", FULL_RULE, |v| v["full"] = json!([])),
        ("land-over-refined.json", "refined.json", LAND_REFINED, |v| v["land"] = v["heads"][1]["head"].clone()),
        ("refined-without-full.json", "refined.json", FULL_RULE, |v| v["full"] = json!([])),
    ];

    // spec: evidence-kit/SPEC.md §The test stack — the goldens break no rule, and each malformed
    // verdict is its golden with one break that breaks exactly that rule
    #[test]
    fn the_goldens_keep_every_rule_and_each_malformed_verdict_breaks_its_own() {
        let schema = contract_json(C, "schema.json");
        for (name, _, _) in goldens() {
            assert_eq!(verdict_failures(&schema, &contract_json(C, name)), Vec::<String>::new(), "{}", name);
        }
        let mut stale = Vec::new();
        for (name, golden, rule, edit) in MALFORMED {
            let mut v = contract_json(C, golden);
            edit(&mut v);
            let want = format!("{}\n", v);
            let at = format!("malformed/{}", name);
            if contract_file(C, &at) != want {
                stale.push(format!("docs/contracts/test-stack-verdict/v1/{} is stale; it is:\n{}", at, want));
            }
            let got = verdict_failures(&schema, &v);
            assert!(!got.is_empty() && got.iter().all(|l| l.starts_with(rule)), "{} breaks {:?}, not only {}", at, got, rule);
        }
        assert!(stale.is_empty(), "{}", stale.join("\n"));
    }

    fn keys(v: &Value) -> BTreeSet<String> {
        v.as_object().expect("an object").keys().cloned().collect()
    }

    fn required(s: &Value) -> BTreeSet<String> {
        s["required"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
    }

    // spec: evidence-kit/SPEC.md §The test stack — the schema names the fields the merge writes, and
    // its base is the stack plan schema's
    #[test]
    fn the_schema_names_the_fields_the_merge_writes() {
        let schema = contract_json(C, "schema.json");
        let (mut entry, mut entry_common): (BTreeSet<String>, Option<BTreeSet<String>>) = (BTreeSet::new(), None);
        let lifted = verdict_of("schema-keys", &["--scoped-refined"], "plan.json", &goldens()[4].2).0;
        assert_eq!(verdict_failures(&schema, &lifted), Vec::<String>::new(), "a verdict under --scoped-refined");
        assert_eq!(keys(&schema["properties"]), keys(&lifted), "every key, `refined` among them");
        for (name, _, _) in goldens() {
            let d = contract_json(C, name);
            assert_eq!(required(&schema), keys(&d), "{}", name);
            let h = &schema["properties"]["heads"]["items"];
            assert_eq!((keys(&h["properties"]), required(h)), (keys(&d["heads"][0]), keys(&d["heads"][0])), "a head");
            for e in d["heads"].as_array().unwrap().iter().flat_map(|h| h["evidence"].as_array().unwrap()) {
                entry.extend(keys(e));
                entry_common = Some(entry_common.map_or_else(|| keys(e), |c| c.intersection(&keys(e)).cloned().collect()));
            }
        }
        let e = &schema["properties"]["heads"]["items"]["properties"]["evidence"]["items"];
        assert_eq!((keys(&e["properties"]), required(e)), (entry, entry_common.unwrap_or_default()), "an evidence entry");
        let p = contract_json(PLAN, "schema.json");
        assert_eq!(schema["$defs"]["base"], p["$defs"]["base"], "the base is the stack plan's");
        assert_eq!(schema["$defs"]["probe"], p["$defs"]["probe"], "the probe is the stack plan's");
    }
}
