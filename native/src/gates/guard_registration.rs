// spec: guard-kit/SPEC.md §check-guard-registration — the rule roster and the compiled rules are one
// set in one order, and every rule and the grant has its rows in the decision table
use crate::diff;
use crate::emit::run_guard_tests::{sectioned, Sectioned};
use crate::exit::Fault;
use crate::guard::{grant, list};
use crate::walk;

const NAME: &str = "check-guard-registration";
const SECTION: &str = "The rule roster";
const CASES: &str = "guard-tests/cases.tsv";
const QUOTES: &[char] = &['\'', '"'];

pub fn run(args: &[String]) -> i32 {
    crate::exit::finish(NAME, rule(args))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let given = |at: usize| args.get(at).filter(|a| !a.is_empty()).cloned();
    let kit = |file: &str| kit_root().map(|r| format!("{}/{}", r, file)).map_err(Fault::refused);
    let spec = given(0).map_or_else(|| kit("SPEC.md"), Ok)?;
    let cases = given(1).map_or_else(|| kit(CASES), Ok)?;
    let rules: Vec<String> = match given(2) {
        Some(f) => read(&f).map_err(Fault::input)?.lines().filter(|l| !l.trim().is_empty()).map(String::from).collect(),
        None => list::RULES.iter().map(|r| r.name.to_string()).collect(),
    };
    let listed = roster(&read(&spec).map_err(Fault::input)?, &spec).map_err(Fault::input)?;
    read(&cases).map_err(Fault::input)?;
    let rows = sectioned(&cases, 3)?;
    let mut findings = 0;

    if listed != rules {
        println!("{}: the roster's names in order differ from the compiled rules' (< roster, > crate):", spec);
        let (l, r): (Vec<&str>, Vec<&str>) = (listed.iter().map(String::as_str).collect(), rules.iter().map(String::as_str).collect());
        for d in diff::normal_diff(&l, &r) {
            println!("  {}", d);
        }
        println!("  help: open one item per rule in dispatch order with its backticked name in bold (guard-kit/SPEC.md §The rule roster)");
        findings += 1;
    }

    let mut lacking = false;
    for (name, decided) in rules.iter().map(|r| (r.as_str(), "block")).chain([(grant::NAME, "allow")]) {
        for want in missing(&rows, name, decided) {
            println!("{}: `{}` has no {}", cases, name, want);
            lacking = true;
            findings += 1;
        }
    }
    if lacking {
        println!("  help: under the name's section comment, hold one `block` or `allow` row, a passing row over a state that makes the act harmless, and a passing row that only quotes the act (guard-kit/SPEC.md §Testing)");
    }

    if findings > 0 {
        return Ok(1);
    }
    println!("GUARD-REGISTRATION: clean ({} rule(s): the roster, the crate and the decision table agree)", rules.len());
    Ok(0)
}

fn missing(rows: &[Sectioned], name: &str, decided: &str) -> Vec<String> {
    let own: Vec<&Vec<String>> = rows.iter().filter(|(s, _)| s.as_deref() == Some(name)).map(|(_, c)| c).collect();
    let passing: Vec<&&Vec<String>> = own.iter().filter(|c| c[0] == "pass").collect();
    let quoting = passing.iter().filter(|c| c[2].contains(QUOTES)).count();
    let mut out = Vec::new();
    if !own.iter().any(|c| c[0] == decided) {
        out.push(format!("`{}` row", decided));
    }
    if quoting == 0 {
        out.push("passing row that quotes the act".to_string());
    }
    if passing.len() < 2 {
        out.push("passing row beside the one that quotes the act".to_string());
    }
    out
}

fn kit_root() -> Result<String, String> {
    walk::kit_roots_abs()?
        .into_iter()
        .find(|r| r.rsplit('/').next() == Some("guard-kit"))
        .ok_or_else(|| "GATE_SDK_KIT_DIRS names no guard-kit root, so the rule roster cannot be found".to_string())
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| format!("cannot read {}: {}", path, e))
}

fn heading(line: &str) -> Option<&str> {
    let text = line.trim_start_matches('#');
    (text.len() < line.len()).then(|| text.strip_prefix(' ')).flatten().map(str::trim)
}

// spec: guard-kit/SPEC.md §The rule roster — an item opens `- **`<name>`**`
fn roster(text: &str, path: &str) -> Result<Vec<String>, String> {
    let mut fence = crate::spec::Fence::default();
    let mut inside = false;
    let mut found = false;
    let mut out = Vec::new();
    for line in text.lines() {
        fence.delimits(line);
        if fence.is_open() {
            continue;
        }
        if let Some(h) = heading(line) {
            inside = h == SECTION;
            found |= inside;
        } else if let Some(rest) = line.strip_prefix("- **`").filter(|_| inside) {
            if let Some((name, _)) = rest.split_once("`**") {
                out.push(name.to_string());
            }
        }
    }
    if !found {
        return Err(format!("{}: no \"{}\" section heading — the roster is unreadable", path, SECTION));
    }
    if out.is_empty() {
        return Err(format!("{}: §{} carries no rule item — the roster is unreadable", path, SECTION));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roster_is_the_named_items_of_its_own_section() {
        let spec = "### The rule roster\n\n- **`alpha`** — x\n  - **`inner`** y\n- **Weighed** z\n- **`beta`** — w\n## Next\n- **`gamma`** — z\n";
        assert_eq!(roster(spec, "s"), Ok(vec!["alpha".to_string(), "beta".to_string()]));
        assert!(roster("## Other\n- **`a`** x\n", "s").is_err());
        assert!(roster("## The rule roster\n\nprose\n", "s").is_err());
    }

    #[test]
    fn a_rule_owes_a_refused_a_harmless_and_a_quoting_row() {
        let row = |d: &str, cmd: &str| (Some("alpha".to_string()), vec![d.to_string(), "clean".to_string(), cmd.to_string()]);
        assert_eq!(missing(&[], "alpha", "block").len(), 3);
        let held = [row("block", "x"), row("pass", "y"), row("pass", "echo 'x'")];
        assert!(missing(&held, "alpha", "block").is_empty());
        assert_eq!(missing(&held[..2], "alpha", "block").len(), 2);
    }
}
