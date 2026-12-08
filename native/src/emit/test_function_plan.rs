// spec: evidence-kit/SPEC.md §The test-function plan — the test functions a branch changed, as its
// consumer's lister names them, and the runner filter that selects them
use super::test_shard_plan::CAP;
use crate::exit::{self, Fault};
use crate::programs::Program;
use crate::since_base::{self, Base};
use crate::{proc, sha256, walk};
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::io::Write;

pub const KNOB: &str = "EVIDENCE_KIT_TEST_FUNCTIONS_CMD";

pub const KNOBS: &[&str] = &[since_base::KNOB, KNOB];

pub const CONTRACT: &str = "1.0.0";

pub const USAGE: &str = "usage: --test-function-plan [--base <ref>] [--head <rev>] [--filter libtest|regex]";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    None,
    Libtest,
    Regex,
}

// spec: evidence-kit/SPEC.md §The test-function plan — the filter forms, spelled once: `word` names a
// form, `named` reads one back, and the plan's writer, its flag parser and its verdict reader all
// go through them
impl Form {
    pub const ALL: [Form; 3] = [Form::None, Form::Libtest, Form::Regex];

    pub fn named(word: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.word() == word)
    }

    pub fn words() -> String {
        Form::ALL.map(Form::word).join(", ")
    }

    pub fn word(self) -> &'static str {
        match self {
            Form::None => "none",
            Form::Libtest => "libtest",
            Form::Regex => "regex",
        }
    }
}

struct Args {
    base: Option<String>,
    head: Option<String>,
    form: Form,
}

fn parse(args: &[String]) -> Result<Args, Fault> {
    let (mut base, mut head, mut filter) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() {
            "--base" => &mut base,
            "--head" => &mut head,
            "--filter" => &mut filter,
            s => return Err(Fault::usage(format!("unrecognized argument: {}\n{}", s, USAGE))),
        };
        match it.next() {
            Some(v) if slot.is_none() && !v.is_empty() => *slot = Some(v.clone()),
            _ => return Err(Fault::usage(format!("{} takes one non-empty value, once\n{}", a, USAGE))),
        }
    }
    let form = match filter.as_deref() {
        None => Form::None,
        Some(f) => match Form::named(f) {
            Some(form) if form != Form::None => form,
            _ => {
                let takes: Vec<&str> = Form::ALL.iter().filter(|x| **x != Form::None).map(|x| x.word()).collect();
                return Err(Fault::usage(format!("--filter takes {}, not '{}'\n{}", takes.join(" or "), f, USAGE)));
            }
        },
    };
    Ok(Args { base, head, form })
}

// spec: evidence-kit/SPEC.md §The test-function plan — the lister's stdout read strictly: under the
// read cap, UTF-8, one whitespace-free name a line; a repeated name listed once, in byte order
pub fn names(out: &[u8]) -> Result<Vec<String>, Fault> {
    if out.len() > CAP {
        return Err(Fault::input(format!("{}'s output is over the {}-byte read cap — no plan", KNOB, CAP)));
    }
    let text = std::str::from_utf8(out).map_err(|_| Fault::input(format!("{}'s output is not UTF-8 — no plan", KNOB)))?;
    let mut set = BTreeSet::new();
    for (n, raw) in text.split_inclusive('\n').enumerate() {
        let line = raw.strip_suffix('\n').map_or(raw, |l| l.strip_suffix('\r').unwrap_or(l));
        if line.is_empty() || line.chars().any(char::is_whitespace) {
            return Err(Fault::input(format!(
                "{}'s output line {} is empty or holds whitespace, and a test name is one whitespace-free field: '{}' — no plan",
                KNOB,
                n + 1,
                line
            )));
        }
        set.insert(line.to_string());
    }
    Ok(set.into_iter().collect())
}

const REGEX_META: &[char] = &['\\', '.', '+', '*', '?', '(', ')', '|', '[', ']', '{', '}', '^', '$'];

pub fn escaped(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if REGEX_META.contains(&c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

// spec: evidence-kit/SPEC.md §The test-function plan — a filter over no names would select every
// test, so its arguments are empty whatever the form
pub fn filter_args(form: Form, names: &[String]) -> Vec<String> {
    if names.is_empty() {
        return Vec::new();
    }
    match form {
        Form::None => Vec::new(),
        Form::Libtest => std::iter::once("--exact".to_string()).chain(names.iter().cloned()).collect(),
        Form::Regex => vec![format!("^({})$", names.iter().map(|n| escaped(n)).collect::<Vec<_>>().join("|"))],
    }
}

fn strings(v: &[String]) -> Value {
    Value::Array(v.iter().cloned().map(Value::String).collect())
}

pub fn render(base: &str, head: &str, out: &[u8], names: &[String], form: Form) -> String {
    let mut inputs = Map::new();
    inputs.insert("base".into(), Value::String(base.to_string()));
    inputs.insert("head".into(), Value::String(head.to_string()));
    inputs.insert("names".into(), Value::String(sha256::hex(out)));
    let mut filter = Map::new();
    filter.insert("form".into(), Value::String(form.word().to_string()));
    filter.insert("args".into(), strings(&filter_args(form, names)));
    let mut doc = Map::new();
    doc.insert("contract".into(), Value::String(CONTRACT.to_string()));
    doc.insert("inputs".into(), Value::Object(inputs));
    doc.insert("names".into(), strings(names));
    doc.insert("filter".into(), Value::Object(filter));
    format!("{}\n", Value::Object(doc))
}

// spec: evidence-kit/SPEC.md §The test-function plan — the lister spawned from the repository's top
// with no shell, the merge base and the head appended; any exit but 0 fails the plan closed
fn listed(cmd: &[String], base: &Base, head: &str) -> Result<Vec<u8>, Fault> {
    let program = Program::consumer("EVIDENCE_KIT_TEST_FUNCTIONS_CMD", cmd[0].as_str());
    let mut argv: Vec<&str> = cmd[1..].iter().map(String::as_str).collect();
    argv.push(&base.commit);
    argv.push(head);
    let out = proc::run_with_env_in(&program, &argv, &[], Some(std::path::Path::new(&base.top))).map_err(Fault::tool)?;
    let (stdout, stderr) = out.streams();
    let _ = std::io::stderr().write_all(stderr);
    match out.code() {
        Some(0) => Ok(stdout.to_vec()),
        Some(n) => Err(Fault::tool(format!("{} exited {}, so it may have listed too few names — no plan", KNOB, n))),
        None => Err(Fault::tool(format!("{} was killed by a signal — no plan", KNOB))),
    }
}

fn plan(args: &[String]) -> Result<String, Fault> {
    let a = parse(args)?;
    let cmd = walk::knob_array(KNOB).map_err(Fault::refused)?;
    if cmd.is_empty() {
        return Err(Fault::refused(format!(
            "{} is empty — name the command that lists the test functions a branch changed (evidence-kit/SPEC.md §The test-function plan)",
            KNOB
        )));
    }
    let base = since_base::resolve(a.base.as_deref(), Some(a.head.as_deref().unwrap_or("HEAD")))?;
    let head = base.head.clone().unwrap_or_default();
    let out = listed(&cmd, &base, &head)?;
    let names = names(&out)?;
    Ok(render(&base.commit, &head, &out, &names, a.form))
}

pub fn run(args: &[String]) -> i32 {
    match plan(args) {
        Ok(doc) => {
            print!("{}", doc);
            0
        }
        Err(e) => {
            eprintln!("test-function-plan: {}", e.message);
            print!("{}", exit::error_document(CONTRACT, e.kind));
            e.status()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_shard_plan::rules::{contract_file, contract_json, failures};
    use super::*;
    use crate::exit::Kind;

    const C: &str = "test-function-plan";

    // spec: evidence-kit/SPEC.md §The test-function plan — the goldens' one fixed lister output: a
    // repeated name, a `::` path and a `.` so that the regex escaping shows
    const LISTED: &str = "parse::reads_a_line\ncli::refuses_empty\nconfig::v1.2_loads\nparse::reads_a_line\n";

    const GOLDENS: &[(&str, &str, Form)] = &[
        ("plan.json", LISTED, Form::None),
        ("libtest.json", LISTED, Form::Libtest),
        ("regex.json", LISTED, Form::Regex),
        ("empty.json", "", Form::Libtest),
    ];

    const ORDER_RULE: &str = "names ascend in byte order";

    const MALFORMED: &[(&str, &str)] = &[
        ("contract-major.json", "/properties/contract/pattern"),
        ("names-unsorted.json", ORDER_RULE),
        ("names-duplicate.json", "/properties/names/uniqueItems"),
        ("form-unknown.json", "/properties/filter/$ref/properties/form/enum"),
        ("args-without-names.json", "/then/properties/filter/properties/args/maxItems"),
    ];

    fn rendered(out: &str, form: Form) -> String {
        render(&"1".repeat(40), &"2".repeat(40), out.as_bytes(), &names(out.as_bytes()).unwrap(), form)
    }

    fn broken(plan: &Value) -> Vec<String> {
        let mut out = failures(&contract_json(C, "schema.json"), plan);
        let listed: Vec<&str> = plan["names"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        if listed.windows(2).any(|w| w[0] > w[1]) {
            out.push(ORDER_RULE.to_string());
        }
        out
    }

    // spec: evidence-kit/SPEC.md §The test-function plan — each golden is the renderer's bytes for
    // the fixed lister output, and a lister exiting non-zero prints error.json
    #[test]
    fn each_golden_is_the_renderers_bytes() {
        for (name, out, form) in GOLDENS {
            let got = rendered(out, *form);
            assert_eq!(got, contract_file(C, name), "docs/contracts/{}/v1/{} is stale; the renderer now writes:\n{}", C, name, got);
        }
        assert_eq!(exit::error_document(CONTRACT, Kind::Tool), contract_file(C, "error.json"));
    }

    // spec: evidence-kit/SPEC.md §The test-function plan — the schema's property names and
    // `required` sets are the keys the renderer writes
    #[test]
    fn the_schema_names_the_fields_the_renderer_writes() {
        let schema = contract_json(C, "schema.json");
        let doc: Value = serde_json::from_str(&rendered(LISTED, Form::Libtest)).unwrap();
        let keys = |v: &Value| -> Vec<String> { v.as_object().unwrap().keys().cloned().collect() };
        let both = |s: &Value| -> (Vec<String>, Vec<String>) {
            let mut req: Vec<String> = s["required"].as_array().unwrap().iter().map(|r| r.as_str().unwrap().to_string()).collect();
            req.sort();
            (keys(&s["properties"]), req)
        };
        assert_eq!(both(&schema), (keys(&doc), keys(&doc)), "the plan's keys");
        assert_eq!(both(&schema["properties"]["inputs"]), (keys(&doc["inputs"]), keys(&doc["inputs"])), "inputs");
        assert_eq!(both(&schema["$defs"]["filter"]), (keys(&doc["filter"]), keys(&doc["filter"])), "filter");
    }

    // spec: evidence-kit/SPEC.md §The test-function plan — the goldens keep every rule, and each
    // malformed plan breaks exactly the one its name says
    #[test]
    fn the_goldens_keep_every_rule_and_each_malformed_plan_breaks_its_own() {
        for (name, _, _) in GOLDENS {
            assert_eq!(broken(&contract_json(C, name)), Vec::<String>::new(), "{}", name);
        }
        for (name, rule) in MALFORMED {
            assert_eq!(broken(&contract_json(C, &format!("malformed/{}", name))), vec![rule.to_string()], "malformed/{}", name);
        }
    }

    // spec: evidence-kit/SPEC.md §The test-function plan — each metacharacter is escaped, and
    // nothing else is
    #[test]
    fn the_regex_form_escapes_every_metacharacter() {
        let all: String = REGEX_META.iter().collect();
        assert_eq!(escaped(&all), "\\\\\\.\\+\\*\\?\\(\\)\\|\\[\\]\\{\\}\\^\\$");
        assert_eq!(escaped("a::b_c-1"), "a::b_c-1");
        let n = vec!["a.b".to_string(), "c".to_string()];
        assert_eq!(filter_args(Form::Regex, &n), vec!["^(a\\.b|c)$".to_string()]);
        assert_eq!(filter_args(Form::Libtest, &n), vec!["--exact", "a.b", "c"]);
        assert_eq!(filter_args(Form::None, &n), Vec::<String>::new());
    }

    // spec: evidence-kit/SPEC.md §The test-function plan — the lister's output read strictly
    #[test]
    fn the_listers_output_is_read_strictly() {
        assert_eq!(names(b"b\r\na\nb").unwrap(), vec!["a", "b"]);
        assert_eq!(names(b"").unwrap(), Vec::<String>::new());
        for bad in [&b"a\n\nb\n"[..], b"a b\n", b" a\n", b"a\t\n", b"\xff\n"] {
            assert_eq!(names(bad).map_err(|e| e.kind), Err(Kind::Input), "{:?}", bad);
        }
        let over = vec![b'a'; CAP + 1];
        assert_eq!(names(&over).map_err(|e| e.kind), Err(Kind::Input));
        assert!(names(b"a\n b\n").unwrap_err().message.contains("line 2"));
    }

    // spec: evidence-kit/SPEC.md §The test-function plan — a malformed argument vector and a
    // `--filter` outside the two forms refuse at exit 2
    #[test]
    fn the_argument_grammar_refuses_at_exit_2() {
        let owned = |a: &[&str]| -> Vec<String> { a.iter().map(|s| s.to_string()).collect() };
        for shape in [&["--filter", "none"][..], &["--filter"], &["--base", "a", "--base", "b"], &["extra"], &["--head", ""]] {
            assert_eq!(parse(&owned(shape)).err().map(|e| e.kind), Some(Kind::Usage), "{:?}", shape);
        }
        assert_eq!(parse(&owned(&["--filter", "regex", "--head", "x"])).unwrap().form, Form::Regex);
        assert_eq!(parse(&[]).unwrap().form, Form::None);
        for form in Form::ALL {
            assert_eq!(Form::named(form.word()), Some(form), "{:?}", form);
            let plan = rendered(LISTED, form);
            assert!(super::super::test_function_verdict::read_plan(plan.as_bytes()).is_ok(), "{:?}: {}", form, plan);
        }
        assert_eq!(Form::named("glob"), None);
        assert!(parse(&owned(&["--filter", "none"])).is_err_and(|f| f.contains("libtest or regex")));
    }
}
