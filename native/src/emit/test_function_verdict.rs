// spec: evidence-kit/SPEC.md §The test-function plan — the plan's names read against a run's
// scenario lines: each listed name with no result line is unrun
use super::merge_test_shards::{contract_ok, hex_of};
use super::test_function_plan::Form;
use super::test_shard_plan::read_capped;
use crate::exit::Fault;
use serde_json::Value;
use std::collections::BTreeMap;

pub const KNOBS: &[&str] = &[];

pub const USAGE: &str = "usage: --test-function-verdict <plan> (<scenarios> | -)";

const STATUSES: &[&str] = &["pass", "fail", "ignore"];

// spec: evidence-kit/SPEC.md §The test-function plan — a plan read strictly against the published
// schema's rules and the order it cannot state; a field the reader does not name is ignored
pub fn read_plan(bytes: &[u8]) -> Result<Vec<String>, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("is no JSON: {}", e))?;
    let o = v.as_object().ok_or("is not one JSON object")?;
    if !contract_ok(&v) {
        return Err(format!("is at contract {}, and this reader reads major 1", o.get("contract").unwrap_or(&Value::Null)));
    }
    let inputs = o.get("inputs").and_then(Value::as_object).ok_or("carries no `inputs` object")?;
    for (key, lens) in [("base", &[40, 64][..]), ("head", &[40, 64]), ("names", &[64])] {
        if !inputs.get(key).and_then(Value::as_str).is_some_and(|x| hex_of(x, lens)) {
            return Err(format!("carries no `inputs.{}` of {} lowercase hex digits", key, if lens.len() == 1 { "64" } else { "40 or 64" }));
        }
    }
    let raw = o.get("names").and_then(Value::as_array).ok_or("carries no `names` array")?;
    let mut names: Vec<String> = Vec::with_capacity(raw.len());
    for n in raw {
        let s = n.as_str().filter(|s| !s.is_empty() && !s.chars().any(char::is_whitespace)).ok_or("holds a name that is no whitespace-free string")?;
        if names.last().is_some_and(|prev| prev.as_str() >= s) {
            return Err(format!("lists '{}' out of byte order or twice", s));
        }
        names.push(s.to_string());
    }
    let filter = o.get("filter").and_then(Value::as_object).ok_or("carries no `filter` object")?;
    let form = filter.get("form").and_then(Value::as_str).and_then(Form::named).ok_or_else(|| format!("carries no `filter.form` of {}", Form::words()))?;
    let args = filter.get("args").and_then(Value::as_array).filter(|a| a.iter().all(Value::is_string)).ok_or("carries no `filter.args` array of strings")?;
    if !args.is_empty() && (form == Form::None || names.is_empty()) {
        return Err("carries filter arguments where its form is none or it lists no name".to_string());
    }
    Ok(names)
}

// spec: evidence-kit/SPEC.md §The test-function plan — a parser's `<scenario> <pass|fail|ignore>`
// lines, each scenario's statuses gathered; a blank line is skipped and any other shape is refused
pub fn read_scenarios(text: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut seen: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        let mut f = line.split_whitespace();
        let Some(scenario) = f.next() else { continue };
        match f.next() {
            Some(s) if STATUSES.contains(&s) => seen.entry(scenario.to_string()).or_default().push(s.to_string()),
            _ => return Err(format!("line {} is no `<scenario> <pass|fail|ignore>` line: '{}'", n + 1, line)),
        }
    }
    Ok(seen)
}

pub struct Verdict {
    pub unrun: Vec<String>,
    pub ignored: Vec<String>,
    pub ran: usize,
}

pub fn judge(names: &[String], seen: &BTreeMap<String, Vec<String>>) -> Verdict {
    let mut v = Verdict { unrun: Vec::new(), ignored: Vec::new(), ran: 0 };
    for n in names {
        match seen.get(n) {
            None => v.unrun.push(n.clone()),
            Some(s) if s.iter().all(|x| x == "ignore") => v.ignored.push(n.clone()),
            Some(_) => v.ran += 1,
        }
    }
    v
}

pub fn report(names: &[String], v: &Verdict) -> String {
    let mut out = String::new();
    for n in &v.unrun {
        out.push_str(&format!("unrun: {}\n", n));
    }
    for n in &v.ignored {
        out.push_str(&format!("ignored: {}\n", n));
    }
    out.push_str(&format!(
        "test-function-verdict: {} name(s), {} ran, {} ignored, {} unrun\n",
        names.len(),
        v.ran,
        v.ignored.len(),
        v.unrun.len()
    ));
    out
}

fn verdict(args: &[String]) -> Result<(String, bool), Fault> {
    let (plan, scenarios) = match args {
        [p, s] if !p.starts_with('-') && (s == "-" || !s.starts_with('-')) => (p, s),
        _ => return Err(Fault::usage(format!("takes a plan and a scenario file, or - for stdin\n{}", USAGE))),
    };
    let names = read_plan(&read_capped(plan, "plan")?).map_err(|e| Fault::input(format!("the plan {} {}", plan, e)))?;
    let bytes = read_capped(scenarios, "scenario lines")?;
    let text = std::str::from_utf8(&bytes).map_err(|_| Fault::input(format!("the scenario lines {} are not UTF-8", scenarios)))?;
    let seen = read_scenarios(text).map_err(|e| Fault::input(format!("the scenario lines {}: {}", scenarios, e)))?;
    let v = judge(&names, &seen);
    Ok((report(&names, &v), !v.unrun.is_empty()))
}

pub fn run(args: &[String]) -> i32 {
    match verdict(args) {
        Ok((out, unrun)) => {
            print!("{}", out);
            i32::from(unrun)
        }
        Err(e) => {
            eprintln!("test-function-verdict: {}", e.message);
            e.status()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_shard_plan::rules::contract_file;
    use super::*;

    const C: &str = "test-function-plan";

    fn plan(name: &str) -> Vec<String> {
        read_plan(contract_file(C, name).as_bytes()).unwrap_or_else(|e| panic!("{}: {}", name, e))
    }

    // spec: evidence-kit/SPEC.md §The test-function plan — the goldens read as plans, and every
    // malformed plan is refused
    #[test]
    fn the_reader_takes_each_golden_and_refuses_each_malformed_plan() {
        assert_eq!(plan("plan.json"), vec!["cli::refuses_empty", "config::v1.2_loads", "parse::reads_a_line"]);
        assert_eq!(plan("regex.json"), plan("libtest.json"));
        assert!(plan("empty.json").is_empty());
        for name in ["contract-major", "names-unsorted", "names-duplicate", "form-unknown", "args-without-names"] {
            let got = read_plan(contract_file(C, &format!("malformed/{}.json", name)).as_bytes());
            assert!(got.is_err(), "malformed/{}.json was read as a plan", name);
        }
    }

    // spec: evidence-kit/SPEC.md §The test-function plan — present ran, only `ignore` ignored, absent
    // unrun; the groups print in byte order before the summary
    #[test]
    fn a_name_is_ran_ignored_or_unrun() {
        let names = plan("plan.json");
        let seen = read_scenarios("cli::refuses_empty pass time=0.1\n\nconfig::v1.2_loads ignore\nother fail\n").unwrap();
        let v = judge(&names, &seen);
        assert_eq!(
            report(&names, &v),
            "unrun: parse::reads_a_line\nignored: config::v1.2_loads\ntest-function-verdict: 3 name(s), 1 ran, 1 ignored, 1 unrun\n"
        );
        let seen = read_scenarios("config::v1.2_loads ignore\nconfig::v1.2_loads fail\n").unwrap();
        assert_eq!(judge(&names[1..2], &seen).ran, 1);
        let none = judge(&[], &seen);
        assert_eq!(report(&[], &none), "test-function-verdict: 0 name(s), 0 ran, 0 ignored, 0 unrun\n");
    }

    // spec: evidence-kit/SPEC.md §The test-function plan — a line of another shape is refused, never
    // read as a result
    #[test]
    fn a_scenario_line_of_another_shape_is_refused() {
        assert!(read_scenarios("a pass\nb\n").unwrap_err().contains("line 2"));
        assert!(read_scenarios("a passed\n").is_err());
    }

    #[test]
    fn the_argument_grammar_refuses_at_exit_2() {
        let owned = |a: &[&str]| -> Vec<String> { a.iter().map(|s| s.to_string()).collect() };
        for shape in [&[][..], &["p"], &["p", "s", "t"], &["--x", "s"], &["p", "--y"]] {
            assert_eq!(verdict(&owned(shape)).err().map(|e| e.status()), Some(2), "{:?}", shape);
        }
    }
}
