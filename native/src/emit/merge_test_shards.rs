// spec: evidence-kit/SPEC.md §The test shards — one plan and its shards' results judged into one
// verdict that every planned unit ran exactly once
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run` because 1 a failed run and 3 an
// unreadable result are different answers, which the `--emit-` collapse would merge
use super::test_shard_plan::{self as split, Unit, KINDS, MAX_SHARDS};
use crate::ere::Ere;
use crate::exit::{self, Fault};
use crate::{sha256, walk};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const KNOBS: &[&str] = &[];

pub const CONTRACT: &str = "1.1.0";

pub const USAGE: &str = "usage: --merge-test-shards <plan> <result>...";

// spec: gate-sdk/SPEC.md §run-gates — a reader refuses a contract major it does not know
const CONTRACT_MAJOR_1: &str = "^1\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)(-(0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)(\\.(0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*))*)?(\\+[0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?$";

pub fn run(args: &[String]) -> i32 {
    match merge(args) {
        Ok((verdict, findings)) => {
            for f in &findings {
                eprintln!("merge-test-shards: {}", f);
            }
            print!("{}", verdict);
            i32::from(!findings.is_empty())
        }
        Err(e) => {
            eprintln!("merge-test-shards: {}", e.message);
            print!("{}", exit::error_document(CONTRACT, e.kind));
            e.status()
        }
    }
}

type TargetId = (String, String, String);

struct Plan {
    shards: Vec<Vec<Unit>>,
    units: usize,
    stage: split::Stage,
}

struct Entry {
    unit: Unit,
    outcome: String,
}

struct ShardResult {
    name: String,
    plan: String,
    head: String,
    shard: u64,
    host: String,
    log: String,
    counts: [u64; 3],
    entries: Vec<Entry>,
}

impl ShardResult {
    // spec: evidence-kit/SPEC.md §The test shards — a finding names a result by where its log is,
    // which is what the caller opens, never by the path the merge was handed
    fn at(&self) -> String {
        format!("{}:{}", self.host, self.log)
    }
}

pub(crate) fn contract_ok(v: &Value) -> bool {
    v.get("contract").and_then(Value::as_str).is_some_and(|c| Ere::compile(CONTRACT_MAJOR_1).is_ok_and(|e| e.is_match(c)))
}

pub(crate) fn hex_of(s: &str, lens: &[usize]) -> bool {
    lens.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

// spec: evidence-kit/SPEC.md §The test shards — a count or id is any integral number the schema's
// `integer` admits, `1.0` among them, judged on the number's own text so no fraction rounds away
pub fn integral(v: &Value) -> Option<u64> {
    let text = v.as_number()?.as_str();
    let (digits, exp) = text.split_once(['e', 'E']).map_or((text, "0"), |(m, e)| (m, e));
    let exp: i64 = exp.strip_prefix('+').unwrap_or(exp).parse().ok()?;
    let (negative, digits) = digits.strip_prefix('-').map_or((false, digits), |d| (true, d));
    let (int, frac) = digits.split_once('.').unwrap_or((digits, ""));
    let mantissa = format!("{}{}", int, frac);
    let significant = mantissa.trim_end_matches('0');
    let scale = exp.checked_sub(frac.len() as i64)?.checked_add((mantissa.len() - significant.len()) as i64)?;
    let significant = significant.trim_start_matches('0');
    if significant.is_empty() {
        return Some(0);
    }
    if negative || scale < 0 {
        return None;
    }
    let base: u64 = significant.parse().ok()?;
    10u64.checked_pow(u32::try_from(scale).ok()?).and_then(|p| base.checked_mul(p))
}

fn name<'a>(o: &'a Map<String, Value>, k: &str) -> Result<&'a str, String> {
    match o.get(k) {
        Some(Value::String(s)) if !s.is_empty() => Ok(s),
        _ => Err(format!("gives no `{}` as a non-empty string", k)),
    }
}

// spec: evidence-kit/SPEC.md §The test shards — a host is dot-separated labels of lowercase ASCII
// letters, digits and inner hyphens, each 1 to 63 bytes, 253 bytes at most in all
pub fn host_ok(h: &str) -> bool {
    h.len() <= 253
        && h.split('.').all(|l| {
            let b = l.as_bytes();
            (1..=63).contains(&b.len())
                && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
                && b[0] != b'-'
                && b[b.len() - 1] != b'-'
        })
}

// spec: evidence-kit/SPEC.md §The test shards — the plan read strictly, its assignment recomputed
// from its own units rather than trusted
fn read_plan(bytes: &[u8]) -> Result<Plan, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("is not JSON: {}", e))?;
    let o = v.as_object().ok_or("is not one JSON object")?;
    if !contract_ok(&v) {
        return Err("carries no `contract` of major 1".into());
    }
    let inputs = o.get("inputs").and_then(Value::as_object).ok_or("has no `inputs` object")?;
    if !inputs.get("list").and_then(Value::as_str).is_some_and(|s| hex_of(s, &[64])) {
        return Err("gives no `inputs.list` of 64 lowercase hex digits".into());
    }
    let n = inputs.get("shards").and_then(integral).filter(|n| (1..=MAX_SHARDS).contains(n)).ok_or_else(|| {
        format!("gives no `inputs.shards` integer from 1 to {}", MAX_SHARDS)
    })?;
    // spec: evidence-kit/SPEC.md §The test shards — a `1.0.x` plan has no stage and reads as `none`;
    // from `1.1.0` the stage is read strictly
    let stage = match inputs.get("stage") {
        None if o.get("contract").and_then(Value::as_str).is_some_and(|c| c.starts_with("1.0.")) => split::read_stage(&serde_json::json!({"kind": "none"}))?,
        None => return Err("has no `inputs.stage`, which a plan from contract 1.1.0 on carries".into()),
        Some(st) => split::read_stage(st).map_err(|e| format!("gives an `inputs.stage` that {}", e))?,
    };
    let list = o.get("shards").and_then(Value::as_array).ok_or("has no `shards` array")?;
    if list.len() as u64 != n {
        return Err(format!("holds {} shard(s) where `inputs.shards` is {}", list.len(), n));
    }
    let mut shards: Vec<Vec<Unit>> = Vec::new();
    for (i, s) in list.iter().enumerate() {
        let at = format!("shard {}", i);
        let s = s.as_object().ok_or_else(|| format!("holds a {} that is not an object", at))?;
        if s.get("id").and_then(integral) != Some(i as u64) {
            return Err(format!("gives its {} an `id` other than {}", at, i));
        }
        let targets = s.get("targets").and_then(Value::as_array).ok_or_else(|| format!("gives {} no `targets` array", at))?;
        let mut units: Vec<Unit> = Vec::new();
        let mut last: Option<TargetId> = None;
        for t in targets {
            let t = t.as_object().ok_or_else(|| format!("holds a target of {} that is not an object", at))?;
            let field = |k: &str| name(t, k).map(str::to_string).map_err(|e| format!("{} holds a target that {}", at, e));
            let (package, kind, target) = (field("package")?, field("kind")?, field("target")?);
            if !KINDS.contains(&kind.as_str()) {
                return Err(format!("{} holds a target of kind '{}', none of {}", at, kind, KINDS.join(", ")));
            }
            let args: Vec<Value> = split::args_of(&package, &kind, &target).into_iter().map(Value::String).collect();
            if t.get("args") != Some(&Value::Array(args)) {
                return Err(format!("{} gives target {}/{}/{} `args` other than the split's", at, package, kind, target));
            }
            let id = (package.clone(), kind.clone(), target.clone());
            if last.as_ref().is_some_and(|l| *l >= id) {
                return Err(format!("{} lists target {}/{}/{} out of order or twice", at, package, kind, target));
            }
            last = Some(id);
            let tests: Vec<Option<String>> = if kind == "doc" {
                if t.contains_key("tests") {
                    return Err(format!("{} gives doc target {} a `tests` key", at, target));
                }
                vec![None]
            } else {
                let tests = t.get("tests").and_then(Value::as_array).filter(|a| !a.is_empty());
                let tests = tests.ok_or_else(|| format!("{} gives target {}/{}/{} no non-empty `tests` array", at, package, kind, target))?;
                let mut out: Vec<Option<String>> = Vec::new();
                for x in tests {
                    let x = x.as_str().filter(|x| !x.is_empty()).ok_or_else(|| format!("{} lists a test of {} that is no non-empty string", at, target))?;
                    if out.last().is_some_and(|l| l.as_deref() >= Some(x)) {
                        return Err(format!("{} lists the tests of {} out of byte order or twice", at, target));
                    }
                    out.push(Some(x.to_string()));
                }
                out
            };
            for test in tests {
                let u = Unit { package: package.clone(), kind: kind.clone(), target: target.clone(), test };
                if split::shard_of(&u.key(), n) != i as u64 {
                    return Err(format!("places {} in {}, where its key hashes to shard {}", u.key(), at, split::shard_of(&u.key(), n)));
                }
                units.push(u);
            }
        }
        shards.push(units);
    }
    let units = shards.iter().map(Vec::len).sum::<usize>();
    if o.get("units").and_then(integral) != Some(units as u64) {
        return Err(format!("gives a `units` other than the {} unit(s) it holds", units));
    }
    if units == 0 {
        return Err("holds no unit, where the schema's `units` is at least 1: a plan over nothing proves nothing ran".into());
    }
    Ok(Plan { shards, units, stage })
}

const TEST_OUTCOMES: &[&str] = &["fail", "ignore", "pass"];
const DOC_OUTCOMES: &[&str] = &["build-fail", "crash", "fail", "pass", "timeout"];
const TARGET_OUTCOMES: &[&str] = &["build-fail", "crash", "timeout"];
const COUNTS: [&str; 3] = ["passed", "failed", "ignored"];
const PASSED: usize = 0;
const FAILED: usize = 1;
const IGNORED: usize = 2;

// spec: evidence-kit/SPEC.md §The test shards — a shard result read strictly within what its
// contract names; a field it does not name is ignored
fn read_result(bytes: &[u8], file: &str) -> Result<ShardResult, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("is not JSON: {}", e))?;
    let o = v.as_object().ok_or("is not one JSON object")?;
    if !contract_ok(&v) {
        return Err("carries no `contract` of major 1".into());
    }
    let plan = o.get("plan").and_then(Value::as_str).filter(|s| hex_of(s, &[64])).ok_or("gives no `plan` digest of 64 lowercase hex digits")?;
    let head = o.get("head").and_then(Value::as_str).filter(|s| hex_of(s, &[40, 64])).ok_or("gives no `head` of 40 or 64 lowercase hex digits")?;
    let shard = o.get("shard").and_then(integral).ok_or("gives no `shard` as a non-negative integer")?;
    let host = o.get("host").and_then(Value::as_str).filter(|h| host_ok(h)).ok_or("gives no `host` as a name: dot-separated labels of lowercase letters, digits and inner hyphens")?;
    let log = o.get("log").and_then(Value::as_str).filter(|l| walk::path_root(l).is_some()).ok_or("gives no `log` as a rooted path")?;
    let counts = o.get("counts").and_then(Value::as_object).ok_or("has no `counts` object")?;
    let mut tally = [0u64; 3];
    for (i, k) in COUNTS.iter().enumerate() {
        tally[i] = counts.get(*k).and_then(integral).ok_or_else(|| format!("gives no `counts.{}` as a non-negative integer", k))?;
    }
    let results = o.get("results").and_then(Value::as_array).ok_or("has no `results` array")?;
    let mut entries = Vec::new();
    for (i, e) in results.iter().enumerate() {
        let at = format!("entry {}", i);
        let e = e.as_object().ok_or_else(|| format!("holds an {} that is not an object", at))?;
        let field = |k: &str| name(e, k).map(str::to_string).map_err(|m| format!("{} {}", at, m));
        let (package, kind, target, outcome) = (field("package")?, field("kind")?, field("target")?, field("outcome")?);
        if !KINDS.contains(&kind.as_str()) {
            return Err(format!("{} gives the kind '{}', none of {}", at, kind, KINDS.join(", ")));
        }
        let test = match e.get("test") {
            None => None,
            Some(Value::String(t)) if !t.is_empty() => Some(t.clone()),
            Some(_) => return Err(format!("{} gives a `test` that is no non-empty string", at)),
        };
        let allowed = match (&test, kind.as_str()) {
            (Some(_), "doc") => return Err(format!("{} is a test entry of kind doc — a doctest target is accounted for by a target entry", at)),
            (Some(_), _) => TEST_OUTCOMES,
            (None, "doc") => DOC_OUTCOMES,
            (None, _) => TARGET_OUTCOMES,
        };
        if !allowed.contains(&outcome.as_str()) {
            let shape = if test.is_some() { "a test entry".to_string() } else { format!("a {} target entry", kind) };
            return Err(format!("{} gives {} the outcome '{}', none of {}", at, shape, outcome, allowed.join(", ")));
        }
        entries.push(Entry { unit: Unit { package, kind, target, test }, outcome });
    }
    Ok(ShardResult {
        name: file.to_string(),
        plan: plan.into(),
        head: head.into(),
        shard,
        host: host.into(),
        log: log.into(),
        counts: tally,
        entries,
    })
}

struct Judged {
    status: &'static str,
    outcomes: Vec<(Unit, String)>,
    unassigned: Vec<Unit>,
    finding: Option<String>,
    from: Option<(String, String)>,
}

fn every(units: &[Unit], outcome: &str) -> Vec<(Unit, String)> {
    units.iter().map(|u| (u.clone(), outcome.to_string())).collect()
}

// spec: evidence-kit/SPEC.md §The test shards — each unit of a judged shard takes one outcome; a
// test entry outranks its target's entry, and a unit no entry or two entries account for is
// missing or duplicated
fn judge(id: usize, units: &[Unit], r: &ShardResult) -> Judged {
    let assigned: BTreeSet<&Unit> = units.iter().collect();
    let targets: BTreeSet<TargetId> = units.iter().filter(|u| u.kind != "doc").map(Unit::target_of).collect();
    let mut direct: BTreeMap<&Unit, Vec<&str>> = BTreeMap::new();
    let mut by_target: BTreeMap<TargetId, Vec<&str>> = BTreeMap::new();
    let mut unassigned: Vec<Unit> = Vec::new();
    let mut tally = [0u64; 3];
    for e in &r.entries {
        let counted = match (e.unit.test.is_some(), e.unit.kind == "doc", e.outcome.as_str()) {
            (true, _, "pass") | (false, true, "pass") => Some(PASSED),
            (true, _, "fail") | (false, true, _) => Some(FAILED),
            (true, _, "ignore") => Some(IGNORED),
            _ => None,
        };
        if let Some(i) = counted {
            tally[i] += 1;
        }
        if e.unit.test.is_some() || e.unit.kind == "doc" {
            match assigned.get(&e.unit) {
                Some(u) => direct.entry(u).or_default().push(&e.outcome),
                None => unassigned.push(e.unit.clone()),
            }
        } else if targets.contains(&e.unit.target_of()) {
            by_target.entry(e.unit.target_of()).or_default().push(&e.outcome);
        } else {
            unassigned.push(e.unit.clone());
        }
    }
    let mut outcomes = Vec::new();
    for u in units {
        let given = match direct.get(u) {
            Some(o) => o.as_slice(),
            None if u.kind != "doc" => by_target.get(&u.target_of()).map_or(&[][..], Vec::as_slice),
            None => &[][..],
        };
        let outcome = match given {
            [] => "missing",
            [one] => one,
            _ => "duplicated",
        };
        outcomes.push((u.clone(), outcome.to_string()));
    }
    let bad: Vec<&str> = outcomes.iter().map(|(_, o)| o.as_str()).filter(|o| *o != "pass" && *o != "ignore").collect();
    let mut causes: Vec<String> = Vec::new();
    if !bad.is_empty() {
        let mut by: BTreeMap<&str, usize> = BTreeMap::new();
        for o in &bad {
            *by.entry(o).or_default() += 1;
        }
        let parts: Vec<String> = by.iter().map(|(o, n)| format!("{} {}", n, o)).collect();
        causes.push(format!("{} unit(s) did not pass ({})", bad.len(), parts.join(", ")));
    }
    if !unassigned.is_empty() {
        causes.push(format!("{} entry(ies) name a unit the plan does not assign to it (unassigned)", unassigned.len()));
    }
    if tally != r.counts {
        causes.push(format!(
            "its counts disagree with its entries (count-mismatch): it writes passed {} failed {} ignored {}, its entries tally passed {} failed {} ignored {}",
            r.counts[0], r.counts[1], r.counts[2], tally[0], tally[1], tally[2]
        ));
    }
    let status = if causes.is_empty() { "pass" } else { "fail" };
    let finding = (!causes.is_empty()).then(|| format!("shard {}: fail — {}; its log is {}", id, causes.join("; "), r.at()));
    Judged { status, outcomes, unassigned, finding, from: Some((r.host.clone(), r.log.clone())) }
}

fn failure(u: &Unit, shard: usize, outcome: &str) -> Value {
    let mut o = u.object();
    o.insert("shard".into(), (shard as u64).into());
    o.insert("outcome".into(), outcome.into());
    Value::Object(o)
}

fn render(plan: &Plan, digest: &str, head: &str, judged: &[Judged]) -> (String, Vec<String>) {
    let (mut passed, mut ignored) = (0u64, 0u64);
    let mut unit_failures: Vec<(String, Value)> = Vec::new();
    let mut unassigned: Vec<Value> = Vec::new();
    let mut shards = Vec::new();
    let mut findings = Vec::new();
    for (id, j) in judged.iter().enumerate() {
        for (u, o) in &j.outcomes {
            match o.as_str() {
                "pass" => passed += 1,
                "ignore" => ignored += 1,
                _ => unit_failures.push((u.key(), failure(u, id, o))),
            }
        }
        let mut stray: Vec<&Unit> = j.unassigned.iter().collect();
        stray.sort_by_key(|u| u.key());
        unassigned.extend(stray.into_iter().map(|u| failure(u, id, "unassigned")));
        let mut s = Map::new();
        s.insert("id".into(), (id as u64).into());
        s.insert("status".into(), j.status.into());
        if let Some((host, log)) = &j.from {
            s.insert("host".into(), host.as_str().into());
            s.insert("log".into(), log.as_str().into());
        }
        shards.push(Value::Object(s));
        findings.extend(j.finding.clone());
    }
    unit_failures.sort_by(|a, b| a.0.cmp(&b.0));
    let mut failures: Vec<Value> = unit_failures.into_iter().map(|(_, v)| v).collect();
    failures.extend(unassigned);
    let mut counts = Map::new();
    counts.insert("failed".into(), (plan.units as u64 - passed - ignored).into());
    counts.insert("ignored".into(), ignored.into());
    counts.insert("passed".into(), passed.into());
    counts.insert("units".into(), (plan.units as u64).into());
    let mut doc = Map::new();
    doc.insert("contract".into(), split::contract_of(&plan.stage.value).into());
    doc.insert("verdict".into(), if findings.is_empty() { "pass" } else { "fail" }.into());
    doc.insert("plan".into(), digest.into());
    doc.insert("head".into(), head.into());
    doc.insert("stage".into(), plan.stage.value.clone());
    doc.insert("counts".into(), Value::Object(counts));
    doc.insert("shards".into(), Value::Array(shards));
    doc.insert("failures".into(), Value::Array(failures));
    doc.insert("findings".into(), Value::Array(findings.iter().map(|f| Value::String(f.clone())).collect()));
    (format!("{}\n", Value::Object(doc)), findings)
}

fn merge(args: &[String]) -> Result<(String, Vec<String>), Fault> {
    if let Some(a) = args.iter().find(|a| a.starts_with('-')) {
        return Err(Fault::usage(format!("unrecognized option: {}\n{}", a, USAGE)));
    }
    let (plan_file, result_files) = match args.split_first() {
        Some((p, rest)) if !rest.is_empty() => (p, rest),
        Some(_) => return Err(Fault::usage(format!("no result named — pass the plan and at least one result\n{}", USAGE))),
        None => return Err(Fault::usage(format!("no plan named\n{}", USAGE))),
    };
    let plan_bytes = split::read_capped(plan_file, "plan")?;
    let plan = read_plan(&plan_bytes).map_err(|e| Fault::input(format!("the plan {} {}", plan_file, e)))?;
    let digest = sha256::hex(&plan_bytes);
    let mut results = Vec::new();
    for f in result_files {
        let bytes = split::read_capped(f, "result")?;
        results.push(read_result(&bytes, f).map_err(|e| Fault::input(format!("the result {} {}", f, e)))?);
    }
    // spec: evidence-kit/SPEC.md §The test shards — the set refused after every file is read: a
    // result from another plan, results of two commits, a shard the plan has none for
    for r in &results {
        if r.plan != digest {
            return Err(Fault::refused(format!("the result {} was cut from another plan: it names {}, and {} is {}", r.name, r.plan, plan_file, digest)));
        }
        if r.shard >= plan.shards.len() as u64 {
            return Err(Fault::refused(format!("the result {} names shard {}, and the plan holds shards 0 to {}", r.name, r.shard, plan.shards.len() - 1)));
        }
    }
    let head = results[0].head.clone();
    if let Some(r) = results.iter().find(|r| r.head != head) {
        return Err(Fault::refused(format!("the results do not share one head: {} holds {}, {} holds {}", results[0].name, head, r.name, r.head)));
    }
    // spec: evidence-kit/SPEC.md §The test shards — a stage naming a head and the commit the shards
    // ran are one commit, or the set has no single run to judge
    if let Some(h) = plan.stage.head.as_ref().filter(|h| **h != head) {
        return Err(Fault::refused(format!("the plan {} declares a stage over the scope plan of head {}, and the results ran {}", plan_file, h, head)));
    }
    let mut judged = Vec::new();
    for (id, units) in plan.shards.iter().enumerate() {
        let naming: Vec<&ShardResult> = results.iter().filter(|r| r.shard == id as u64).collect();
        judged.push(match naming.as_slice() {
            [] => Judged {
                status: "missing",
                outcomes: every(units, "missing"),
                unassigned: Vec::new(),
                finding: Some(format!("shard {}: missing — no result names it, so its {} unit(s) merge as missing", id, units.len())),
                from: None,
            },
            [one] => judge(id, units, one),
            many => Judged {
                status: "duplicated",
                outcomes: every(units, "duplicated"),
                unassigned: Vec::new(),
                finding: Some(format!(
                    "shard {}: duplicated — {} results name it, their logs {}, so its {} unit(s) merge as duplicated",
                    id,
                    many.len(),
                    many.iter().map(|r| r.at()).collect::<Vec<String>>().join(", "),
                    units.len()
                )),
                from: None,
            },
        });
    }
    Ok(render(&plan, &digest, &head, &judged))
}

#[cfg(test)]
mod tests {
    use super::super::test_shard_plan::rules::{contract_file, contract_json, failures};
    use super::*;
    use serde_json::json;

    const PLAN: &str = "test-shard-plan";
    const RESULT: &str = "test-shard-result";
    const VERDICT: &str = "test-shard-verdict";
    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

    fn owned(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    fn plan_digest() -> String {
        sha256::hex(contract_file(PLAN, "plan.json").as_bytes())
    }

    fn entry(package: &str, kind: &str, target: &str, test: Option<&str>, outcome: &str) -> Value {
        let mut v = json!({"package": package, "kind": kind, "target": target, "outcome": outcome});
        if let Some(t) = test {
            v["test"] = json!(t);
        }
        v
    }

    fn result(shard: u64, entries: Vec<Value>, counts: [u64; 3]) -> Value {
        json!({
            "contract": "1.0.0",
            "plan": plan_digest(),
            "head": HEAD,
            "shard": shard,
            "host": format!("runner-{}.ci.example", shard),
            "log": format!("/var/log/shards/{}.log", shard),
            "counts": {"passed": counts[0], "failed": counts[1], "ignored": counts[2]},
            "results": entries,
        })
    }

    fn lib(test: &str, outcome: &str) -> Value {
        entry("core", "lib", "core", Some(test), outcome)
    }

    fn cli(test: &str, outcome: &str) -> Value {
        entry("cli", "test", "integration", Some(test), outcome)
    }

    fn doc(outcome: &str) -> Value {
        entry("core", "doc", "core", None, outcome)
    }

    struct Scratch(crate::scratch::Scratch);

    fn scratch(tag: &str) -> Scratch {
        let d = crate::scratch::temp(format!("cw-merge-shards-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Scratch(d)
    }

    fn put(s: &Scratch, name: &str, body: &[u8]) -> String {
        let p = s.0.join(name);
        std::fs::write(&p, body).unwrap();
        p.display().to_string()
    }

    fn merged(tag: &str, plan: &[u8], results: &[Vec<u8>]) -> Result<(String, Vec<String>), Fault> {
        let s = scratch(tag);
        let mut args = vec![put(&s, "plan.json", plan)];
        for (i, r) in results.iter().enumerate() {
            args.push(put(&s, &format!("result-{}.json", i), r));
        }
        merge(&args)
    }

    fn bytes(v: &Value) -> Vec<u8> {
        format!("{}\n", v).into_bytes()
    }

    fn golden_plan() -> Vec<u8> {
        contract_file(PLAN, "plan.json").into_bytes()
    }

    fn pass_results() -> Vec<Vec<u8>> {
        vec![
            bytes(&result(
                0,
                vec![lib("tests::parse_empty", "pass"), lib("tests::render_trailing", "pass"), lib("tests::round_trip", "ignore"), cli("cli::exits_zero", "pass"), doc("pass")],
                [4, 0, 1],
            )),
            bytes(&result(1, vec![lib("tests::parse_nested", "pass"), cli("api::splits", "pass")], [2, 0, 0])),
            bytes(&result(2, vec![], [0, 0, 0])),
        ]
    }

    fn fail_results() -> Vec<Vec<u8>> {
        vec![
            bytes(&result(
                0,
                vec![
                    lib("tests::parse_empty", "pass"),
                    lib("tests::render_trailing", "fail"),
                    cli("cli::exits_zero", "pass"),
                    doc("build-fail"),
                    lib("tests::parse_nested", "pass"),
                ],
                [3, 1, 0],
            )),
            bytes(&result(1, vec![lib("tests::parse_nested", "pass"), cli("api::splits", "pass")], [2, 0, 0])),
            bytes(&rerun(result(1, vec![lib("tests::parse_nested", "pass"), cli("api::splits", "pass")], [2, 0, 0]))),
        ]
    }

    fn rerun(mut r: Value) -> Value {
        r["host"] = json!("runner-3.ci.example");
        r["log"] = json!("/var/log/shards/1-rerun.log");
        r
    }

    // spec: evidence-kit/SPEC.md §The test shards — each verdict golden is the merge's bytes for its
    // fixed results, and a result from another plan is error.json at 2
    #[test]
    fn each_golden_is_the_renderers_bytes() {
        let (pass, findings) = merged("pass", &golden_plan(), &pass_results()).expect("a verdict");
        assert!(findings.is_empty(), "{:?}", findings);
        assert_eq!(pass, contract_file(VERDICT, "pass.json"), "docs/contracts/test-shard-verdict/v1/pass.json is stale; the merge now writes:\n{}", pass);
        let (fail, findings) = merged("fail", &golden_plan(), &fail_results()).expect("a verdict");
        assert_eq!(findings.len(), 3, "{:?}", findings);
        assert_eq!(fail, contract_file(VERDICT, "fail.json"), "docs/contracts/test-shard-verdict/v1/fail.json is stale; the merge now writes:\n{}", fail);
        let mut other = result(0, vec![], [0, 0, 0]);
        other["plan"] = json!("f".repeat(64));
        let e = merged("other-plan", &golden_plan(), &[bytes(&other)]).expect_err("another plan");
        assert_eq!((e.kind, e.status()), (exit::Kind::Refused, 2));
        assert_eq!(exit::error_document(CONTRACT, e.kind), contract_file(VERDICT, "error.json"));
        let s = scratch("result-golden");
        let r = put(&s, "result.json", contract_file(RESULT, "result.json").as_bytes());
        let (_, findings) = merge(&owned(&[&put(&s, "plan.json", &golden_plan()), &r])).expect("result.json reads against plan.json");
        assert!(findings.iter().any(|f| f.starts_with("shard 0: fail — 2 unit(s) did not pass (1 crash, 1 fail)")), "{:?}", findings);
        let full = contract_file(PLAN, "full.json").into_bytes();
        let (got, findings) = merged("full", &full, &against(&full, pass_results(), HEAD)).expect("a verdict");
        assert!(findings.is_empty(), "{:?}", findings);
        assert_eq!(got, contract_file(VERDICT, "full.json"), "docs/contracts/test-shard-verdict/v1/full.json is stale; the merge now writes:\n{}", got);
        let (got, findings) = refined_verdict();
        assert!(findings.is_empty(), "{:?}", findings);
        assert_eq!(got, contract_file(VERDICT, "refined.json"), "docs/contracts/test-shard-verdict/v1/refined.json is stale; the merge now writes:\n{}", got);
        assert_eq!(serde_json::from_str::<Value>(&got).unwrap()["stage"]["refined"], json!(["inner"]));
    }

    fn refined_verdict() -> (String, Vec<String>) {
        let plan = contract_file(PLAN, "refined.json").into_bytes();
        let head = serde_json::from_slice::<Value>(&plan).unwrap()["inputs"]["stage"]["head"].as_str().unwrap().to_string();
        merged("refined", &plan, &against(&plan, pass_results(), &head)).expect("a verdict")
    }

    fn against(plan: &[u8], results: Vec<Vec<u8>>, head: &str) -> Vec<Vec<u8>> {
        let digest = sha256::hex(plan);
        results
            .into_iter()
            .map(|r| {
                let mut r: Value = serde_json::from_slice(&r).unwrap();
                r["plan"] = json!(digest);
                r["head"] = json!(head);
                bytes(&r)
            })
            .collect()
    }

    // spec: evidence-kit/SPEC.md §The test shards — the plan's stage rides the verdict unchanged; a
    // stage naming a head the results did not run is refused at 2; a `1.0.x` plan reads as `none`,
    // and a `1.1.0` plan with no stage is refused at 3
    #[test]
    fn the_stage_rides_the_verdict_and_binds_its_head() {
        let scoped = contract_file(PLAN, "scoped.json").into_bytes();
        let stage = serde_json::from_slice::<Value>(&scoped).unwrap()["inputs"]["stage"].clone();
        let head = stage["head"].as_str().unwrap().to_string();
        let (v, findings) = merged("scoped", &scoped, &against(&scoped, pass_results(), &head)).expect("a verdict");
        assert!(findings.is_empty(), "{:?}", findings);
        let v: Value = serde_json::from_str(&v).unwrap();
        assert_eq!((v["stage"].clone(), v["head"].clone()), (stage, json!(head)));
        let e = merged("scoped-other-head", &scoped, &against(&scoped, pass_results(), HEAD)).expect_err("another head");
        assert_eq!((e.kind, e.status()), (exit::Kind::Refused, 2), "{}", e.message);
        assert!(e.contains(&format!("declares a stage over the scope plan of head {}, and the results ran {}", head, HEAD)), "{}", e.message);
        let mut old: Value = serde_json::from_slice(&golden_plan()).unwrap();
        old["contract"] = json!("1.0.0");
        old["inputs"].as_object_mut().unwrap().remove("stage");
        let old = bytes(&old);
        let (v, _) = merged("old-plan", &old, &against(&old, pass_results(), HEAD)).expect("a 1.0.0 plan merges");
        assert_eq!(serde_json::from_str::<Value>(&v).unwrap()["stage"], json!({"kind": "none"}));
        let mut bare: Value = serde_json::from_slice(&old).unwrap();
        bare["contract"] = json!("1.1.0");
        let bare = bytes(&bare);
        let e = merged("bare-plan", &bare, &against(&bare, pass_results(), HEAD)).expect_err("no stage");
        assert_eq!((e.kind, e.status()), (exit::Kind::Input, 3), "{}", e.message);
        assert!(e.contains("has no `inputs.stage`"), "{}", e.message);
    }

    // spec: evidence-kit/SPEC.md §The test shards — the argument vector refused at 2
    #[test]
    fn the_argument_grammar_exits_2() {
        for args in [&[][..], &["plan.json"][..], &["--json", "p", "r"][..], &["p", "-"][..]] {
            let e = merge(&owned(args)).expect_err("a refusal");
            assert_eq!((e.kind, e.status()), (exit::Kind::Usage, 2), "{:?}: {}", args, e.message);
            assert!(e.message.ends_with(USAGE), "{:?}: {}", args, e.message);
        }
    }

    // spec: evidence-kit/SPEC.md §The test shards — the set refusals at 2, and an unreadable file
    // read first at 3 whatever else is wrong with the set
    #[test]
    fn the_set_is_refused_at_2_after_every_file_is_read() {
        let plan = golden_plan();
        let ok = result(0, vec![], [0, 0, 0]);
        let mut other_head = result(1, vec![], [0, 0, 0]);
        other_head["head"] = json!("1".repeat(40));
        let e = merged("heads", &plan, &[bytes(&ok), bytes(&other_head)]).expect_err("two heads");
        assert_eq!(e.status(), 2);
        assert!(e.contains("do not share one head"), "{}", e.message);
        let e = merged("no-shard", &plan, &[bytes(&result(3, vec![], [0, 0, 0]))]).expect_err("no shard 3");
        assert_eq!(e.status(), 2);
        assert!(e.contains("names shard 3, and the plan holds shards 0 to 2"), "{}", e.message);
        let mut other_plan = ok.clone();
        other_plan["plan"] = json!("e".repeat(64));
        let e = merged("unreadable-last", &plan, &[bytes(&other_plan), b"not json".to_vec()]).expect_err("unreadable");
        assert_eq!((e.kind, e.status()), (exit::Kind::Input, 3), "{}", e.message);
        let s = scratch("absent");
        let e = merge(&owned(&[&put(&s, "plan.json", &plan), &walk::child(&s.0, "absent.json").display().to_string()])).expect_err("absent");
        assert_eq!(e.status(), 3);
    }

    // spec: evidence-kit/SPEC.md §The test shards — the read cap on the plan and on a result
    #[test]
    fn the_read_cap_holds_the_plan_and_each_result() {
        let mut big = golden_plan();
        big.truncate(big.len() - 1);
        big.extend(std::iter::repeat_n(b' ', split::CAP + 1 - big.len()));
        let e = merged("cap-plan", &big, &pass_results()).expect_err("over");
        assert_eq!(e.status(), 3);
        assert!(e.contains("the plan") && e.contains("over the 4194304-byte read cap"), "{}", e.message);
        let mut at = pass_results();
        let pad = split::CAP - at[0].len();
        at[0].extend(std::iter::repeat_n(b' ', pad));
        merged("cap-result-at", &golden_plan(), &at).expect("a result at the cap is read");
        at[0].push(b' ');
        let e = merged("cap-result-over", &golden_plan(), &at).expect_err("over");
        assert!(e.contains("the result") && e.contains("over the 4194304-byte read cap"), "{}", e.message);
    }

    fn verdict(results: Vec<Vec<u8>>) -> Value {
        let (doc, _) = merged("judge", &golden_plan(), &results).expect("a verdict");
        serde_json::from_str(&doc).unwrap()
    }

    fn outcomes(v: &Value) -> Vec<String> {
        v["failures"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| format!("{} {} {}", f["shard"], f.get("test").and_then(Value::as_str).unwrap_or("-"), f["outcome"].as_str().unwrap()))
            .collect()
    }

    // spec: evidence-kit/SPEC.md §The test shards — each shard status and unit outcome: an ignore
    // passes its shard and counts under ignored, a crash covers the target's unnamed tests, a test
    // entry outranks it, and a unit named twice or not at all fails
    #[test]
    fn each_status_and_outcome_merges_as_stated() {
        let pass = verdict(pass_results());
        assert_eq!(pass["verdict"], "pass");
        assert_eq!(pass["counts"], json!({"failed": 0, "ignored": 1, "passed": 6, "units": 7}));
        let mut r = pass_results();
        r[0] = bytes(&result(
            0,
            vec![lib("tests::parse_empty", "pass"), lib("tests::render_trailing", "pass"), entry("cli", "test", "integration", None, "crash"), lib("tests::round_trip", "pass"), doc("timeout")],
            [3, 1, 0],
        ));
        let v = verdict(r.clone());
        assert_eq!(v["verdict"], "fail");
        assert_eq!(outcomes(&v), ["0 - timeout", "0 cli::exits_zero crash"]);
        r[0] = bytes(&result(
            0,
            vec![
                lib("tests::parse_empty", "pass"),
                lib("tests::parse_empty", "fail"),
                cli("cli::exits_zero", "pass"),
                entry("cli", "test", "integration", None, "crash"),
                doc("pass"),
                entry("core", "lib", "core", None, "build-fail"),
                entry("core", "lib", "core", None, "timeout"),
            ],
            [3, 1, 0],
        ));
        let v = verdict(r.clone());
        assert_eq!(outcomes(&v), ["0 tests::parse_empty duplicated", "0 tests::render_trailing duplicated", "0 tests::round_trip duplicated"]);
        assert_eq!(v["shards"][0]["status"], "fail");
        assert_eq!(v["shards"][1], json!({"host": "runner-1.ci.example", "id": 1, "log": "/var/log/shards/1.log", "status": "pass"}));
        r[0] = bytes(&result(0, vec![doc("pass"), entry("cli", "bin", "elsewhere", None, "crash")], [1, 0, 0]));
        let v = verdict(r.clone());
        let got = outcomes(&v);
        assert_eq!(got.last().map(String::as_str), Some("0 - unassigned"), "{:?}", got);
        assert_eq!(got.iter().filter(|o| o.ends_with("missing")).count(), 4, "{:?}", got);
        r[0] = bytes(&result(0, vec![lib("tests::parse_empty", "pass")], [1, 0, 0]));
        r.push(r[1].clone());
        let v = verdict(r);
        assert_eq!(v["shards"][1], json!({"id": 1, "status": "duplicated"}));
        assert_eq!(v["counts"]["failed"].as_u64().unwrap() + v["counts"]["passed"].as_u64().unwrap() + v["counts"]["ignored"].as_u64().unwrap(), 7);
    }

    // spec: evidence-kit/SPEC.md §The test shards — each malformed plan and result is refused by the
    // merge's reader at 3
    #[test]
    fn each_malformed_document_is_refused_at_3() {
        for name in [
            "contract-major.json",
            "shard-count.json",
            "doc-with-tests.json",
            "misassigned.json",
            "list-digest.json",
            "stage-kind.json",
            "scoped-without-scope.json",
            "scoped-without-unowned.json",
            "refined-empty.json",
            "refined-on-full.json",
        ] {
            let plan = contract_file(PLAN, &format!("malformed/{}", name));
            let e = merged("bad-plan", plan.as_bytes(), &pass_results()).expect_err(name);
            assert_eq!((e.kind, e.status()), (exit::Kind::Input, 3), "malformed/{}: {}", name, e.message);
        }
        for (name, _) in RESULT_MALFORMED {
            let r = contract_file(RESULT, &format!("malformed/{}", name));
            let e = merged("bad-result", &golden_plan(), &[r.into_bytes()]).expect_err(name);
            assert_eq!((e.kind, e.status()), (exit::Kind::Input, 3), "malformed/{}: {}", name, e.message);
        }
        assert!(host_ok("a.b-c.d0") && !host_ok("A.b") && !host_ok("a..b") && !host_ok("-a") && !host_ok(&"a".repeat(64)));
        assert!(!host_ok(&format!("{}.{}.{}.{}", "a".repeat(63), "a".repeat(63), "a".repeat(63), "a".repeat(62))));
    }

    // spec: evidence-kit/SPEC.md §The test shards — a plan holding no unit is the schema break it is,
    // at 3, never a pass of nothing
    #[test]
    fn a_zero_unit_plan_is_refused_at_3() {
        let plan = json!({"contract": "1.0.0", "inputs": {"list": "a".repeat(64), "shards": 1}, "shards": [{"id": 0, "targets": []}], "units": 0});
        let plan = bytes(&plan);
        let mut r = result(0, vec![], [0, 0, 0]);
        r["plan"] = json!(sha256::hex(&plan));
        let e = merged("zero-units", &plan, &[bytes(&r)]).expect_err("no unit");
        assert_eq!((e.kind, e.status()), (exit::Kind::Input, 3), "{}", e.message);
        assert!(e.contains("holds no unit"), "{}", e.message);
    }

    // spec: evidence-kit/SPEC.md §The test shards — each count and id is read as any integral number
    // the schema's `integer` admits, and a fractional one is refused at 3
    #[test]
    fn an_integral_count_or_id_spelled_as_a_float_reads_as_its_integer() {
        let mut plan: Value = serde_json::from_slice(&golden_plan()).unwrap();
        plan["inputs"]["shards"] = json!(3.0);
        plan["units"] = json!(7.0);
        plan["shards"][1]["id"] = json!(1.0);
        let plan = bytes(&plan);
        assert!(String::from_utf8_lossy(&plan).contains("\"units\":7.0"), "the plan spells its counts as floats");
        let digest = sha256::hex(&plan);
        let floats = |r: Vec<u8>| {
            let mut r: Value = serde_json::from_slice(&r).unwrap();
            r["plan"] = json!(digest);
            r["shard"] = json!(r["shard"].as_u64().unwrap() as f64);
            for k in ["passed", "failed", "ignored"] {
                r["counts"][k] = json!(r["counts"][k].as_u64().unwrap() as f64);
            }
            bytes(&r)
        };
        let results: Vec<Vec<u8>> = pass_results().into_iter().map(floats).collect();
        let (v, findings) = merged("integral", &plan, &results).expect("an integral float reads");
        assert!(findings.is_empty(), "{:?}", findings);
        assert_eq!(serde_json::from_str::<Value>(&v).unwrap()["counts"]["units"], json!(7));
        let mut half = serde_json::from_slice::<Value>(&results[0]).unwrap();
        half["shard"] = json!(0.5);
        let e = merged("fractional", &plan, &[bytes(&half)]).expect_err("a fraction");
        assert_eq!((e.kind, e.status()), (exit::Kind::Input, 3), "{}", e.message);
        assert_eq!([integral(&json!(-1.0)), integral(&json!(2.5)), integral(&json!(4)), integral(&json!(4.0))], [None, None, Some(4), Some(4)]);
    }

    // spec: evidence-kit/SPEC.md §The test shards — the number's own text is judged, so a fraction
    // too small for a float to keep is still refused, and an exponent reaching an integer reads
    #[test]
    fn a_count_is_judged_on_its_text_not_its_float() {
        let read = |t: &str| integral(&serde_json::from_str::<Value>(t).unwrap());
        let cases = [
            ("1.00000000000000001", None),
            ("9007199254740993.5", None),
            ("1e-1", None),
            ("-1", None),
            ("-0", Some(0)),
            ("0.000", Some(0)),
            ("1e2", Some(100)),
            ("1.5E+1", Some(15)),
            ("250e-1", Some(25)),
            ("18446744073709551615", Some(u64::MAX)),
            ("18446744073709551616", None),
            ("1.8446744073709551616e19", None),
        ];
        for (text, want) in cases {
            assert_eq!(read(text), want, "{}", text);
        }
        let mut plan: Value = serde_json::from_slice(&golden_plan()).unwrap();
        plan["units"] = json!(0);
        let text = String::from_utf8(bytes(&plan)).unwrap().replace("\"units\":0", "\"units\":7.00000000000000001");
        let plan = text.into_bytes();
        let e = merged("lossy", &plan, &against(&plan, pass_results(), HEAD)).expect_err("a fraction a float rounds away");
        assert_eq!((e.kind, e.status()), (exit::Kind::Input, 3), "{}", e.message);
    }

    const RESULT_MALFORMED: &[(&str, &str)] = &[
        ("contract-major.json", "/properties/contract/pattern"),
        ("host-free-text.json", "/properties/host/pattern"),
        ("log-relative.json", "/properties/log/pattern"),
        ("doc-test-entry.json", "/properties/results/items/$ref/then/properties/kind/not"),
        ("target-pass.json", "/properties/results/items/$ref/else/else/properties/outcome/enum"),
        ("plan-digest.json", "/properties/plan/$ref/pattern"),
    ];

    const VERDICTS: &[&str] = &["pass.json", "fail.json", "full.json", "refined.json"];

    const TALLY_RULE: &str = "counts tallies the entries that are unit results";
    const SUM_RULE: &str = "counts.passed, ignored and failed sum to units";

    fn result_failures(schema: &Value, r: &Value) -> Vec<String> {
        let mut out = failures(schema, r);
        let mut tally = [0u64; 3];
        for e in r["results"].as_array().into_iter().flatten() {
            match (e.get("test").is_some(), e["kind"] == "doc", e["outcome"].as_str().unwrap_or("")) {
                (true, _, "pass") | (false, true, "pass") => tally[0] += 1,
                (true, _, "fail") | (false, true, _) => tally[1] += 1,
                (true, _, "ignore") => tally[2] += 1,
                _ => {}
            }
        }
        let c = &r["counts"];
        if [c["passed"].as_u64(), c["failed"].as_u64(), c["ignored"].as_u64()] != tally.map(Some) {
            out.push(TALLY_RULE.to_string());
        }
        out
    }

    fn verdict_failures(schema: &Value, v: &Value) -> Vec<String> {
        let mut out = failures(schema, v);
        let c = &v["counts"];
        let sum = ["passed", "ignored", "failed"].iter().map(|k| c[*k].as_u64().unwrap_or(0)).sum::<u64>();
        if Some(sum) != c["units"].as_u64() {
            out.push(SUM_RULE.to_string());
        }
        out
    }

    // spec: evidence-kit/SPEC.md §The test shards — the goldens break no rule, and each malformed
    // result breaks exactly the one its name says
    #[test]
    fn the_goldens_keep_every_rule_and_each_malformed_result_breaks_its_own() {
        let schema = contract_json(RESULT, "schema.json");
        assert_eq!(result_failures(&schema, &contract_json(RESULT, "result.json")), Vec::<String>::new());
        for (name, rule) in RESULT_MALFORMED {
            let got = result_failures(&schema, &contract_json(RESULT, &format!("malformed/{}", name)));
            assert!(!got.is_empty() && got.iter().all(|l| l.starts_with(rule)), "malformed/{} breaks {:?}, not only {}", name, got, rule);
        }
        let schema = contract_json(VERDICT, "schema.json");
        for name in VERDICTS {
            assert_eq!(verdict_failures(&schema, &contract_json(VERDICT, name)), Vec::<String>::new(), "{}", name);
        }
    }

    fn keys(v: &Value) -> BTreeSet<String> {
        v.as_object().expect("an object").keys().cloned().collect()
    }

    fn required(s: &Value) -> BTreeSet<String> {
        s["required"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
    }

    fn union_and_common<'a>(objs: impl Iterator<Item = &'a Value>) -> (BTreeSet<String>, BTreeSet<String>) {
        let (mut union, mut common): (BTreeSet<String>, Option<BTreeSet<String>>) = (BTreeSet::new(), None);
        for o in objs {
            union.extend(keys(o));
            common = Some(common.map_or_else(|| keys(o), |c| c.intersection(&keys(o)).cloned().collect()));
        }
        (union, common.unwrap_or_default())
    }

    // spec: evidence-kit/SPEC.md §The test shards — the verdict schema names the fields the merge
    // writes, and the result schema the fields its reader reads
    #[test]
    fn the_schemas_name_the_fields_written_and_read() {
        let schema = contract_json(VERDICT, "schema.json");
        let docs: Vec<Value> = VERDICTS.iter().map(|n| contract_json(VERDICT, n)).collect();
        for d in &docs {
            assert_eq!((keys(&schema["properties"]), required(&schema)), (keys(d), keys(d)), "the verdict's keys");
            let counts = &schema["properties"]["counts"];
            assert_eq!((keys(&counts["properties"]), required(counts)), (keys(&d["counts"]), keys(&d["counts"])), "counts");
        }
        let plan_stage = &contract_json(PLAN, "schema.json")["$defs"]["stage"];
        assert_eq!(&schema["$defs"]["stage"]["properties"], &plan_stage["properties"], "the verdict carries the plan's stage shape");
        assert_eq!(&schema["$defs"]["stage"]["then"], &plan_stage["then"], "the verdict carries the plan's stage shape");
        assert_eq!(&schema["$defs"]["stage"]["else"], &plan_stage["else"], "the verdict carries the plan's stage shape");
        let shards = docs.iter().flat_map(|d| d["shards"].as_array().unwrap().iter());
        let shard = &schema["properties"]["shards"]["items"];
        assert_eq!((keys(&shard["properties"]), required(shard)), union_and_common(shards), "a shard");
        let fails = docs.iter().flat_map(|d| d["failures"].as_array().unwrap().iter());
        let f = &schema["properties"]["failures"]["items"];
        assert_eq!((keys(&f["properties"]), required(f)), union_and_common(fails), "a failure");
        let outcomes: BTreeSet<String> = docs.iter().flat_map(|d| d["failures"].as_array().unwrap().iter()).map(|f| f["outcome"].as_str().unwrap().to_string()).collect();
        assert!(outcomes.contains("unassigned") && outcomes.contains("missing") && outcomes.contains("duplicated") && outcomes.contains("fail"), "{:?}", outcomes);

        let schema = contract_json(RESULT, "schema.json");
        let r = contract_json(RESULT, "result.json");
        let read = ["contract", "counts", "head", "host", "log", "plan", "results", "shard"];
        assert_eq!((keys(&schema["properties"]), required(&schema)), (read.iter().map(|s| s.to_string()).collect(), keys(&r)), "the result's keys");
        let counts = &schema["properties"]["counts"];
        assert_eq!((keys(&counts["properties"]), required(counts)), (keys(&r["counts"]), keys(&r["counts"])), "counts");
        let e = &schema["$defs"]["entry"];
        assert_eq!((keys(&e["properties"]), required(e)), union_and_common(r["results"].as_array().unwrap().iter()), "an entry");
    }
}
