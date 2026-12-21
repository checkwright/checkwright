// spec: delegation-kit/SPEC.md §install-delegation — `check-delegation-clauses`, the arm's parity
// gate: every installed clause block holds its rendered clause or a well-formed trim
use crate::adopt;
use crate::emit::agent_tiers::{self, VARIANT_OF};
use crate::emit::install_delegation::MEMBER;
use crate::exit::Fault;
use crate::gates::agent_tier_explicit::defined_type;
use crate::walk;
use std::path::Path;

const COVERAGE_KNOB: &str = "DELEGATION_KIT_CLAUSE_COVERAGE";
const EXEMPT_KNOB: &str = "DELEGATION_KIT_CLAUSE_EXEMPT";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-delegation-clauses: {}", e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    if let Some(a) = args.first() {
        return Err(Fault::usage(format!("unknown argument: {} (the targets are {})", a, MEMBER.targets)));
    }
    let targets = adopt::targets(MEMBER.targets)?;
    let cover = coverage(&targets)?;
    let state = match &cover {
        None => "coverage off".to_string(),
        Some(c) => format!("coverage on: {} definition(s) covered, {} exempt", c.covered, c.exempt),
    };
    let missing: Vec<String> = cover.map(|c| c.findings).unwrap_or_default();
    if targets.is_empty() {
        MEMBER.selection(&targets, &[])?;
        for f in &missing {
            println!("{}", f);
        }
        if !missing.is_empty() {
            coverage_help();
            return Ok(1);
        }
        println!("DELEGATION-CLAUSES: clean (not applicable: no target declared; {})", state);
        return Ok(0);
    }
    let p = MEMBER.parity(&targets)?;
    for f in p.findings.iter().chain(&missing) {
        println!("{}", f);
    }
    if !p.findings.is_empty() {
        println!("  help: re-run --install-delegation to re-render each clause block; an edit inside a block is reverted, so decline a clause by trimming it");
        println!(
            "  help: a block outside its target's {} selection is removed by a run naming its clause, a run with no --clauses naming every one",
            MEMBER.selection.unwrap_or_default()
        );
        println!("  help: a trim is a block holding only <!-- {}-clause-trim: <reason> --> with the reason given", MEMBER.kit);
    }
    if !missing.is_empty() {
        coverage_help();
    }
    if !p.findings.is_empty() || !missing.is_empty() {
        return Ok(1);
    }
    println!(
        "DELEGATION-CLAUSES: clean ({} target(s) read, {} unreachable; {} clause block(s), {} trimmed; {})",
        p.read, p.unreachable, p.held, p.trims, state
    );
    Ok(0)
}

fn coverage_help() {
    println!(
        "  help: declare an uncovered definition in {}, or key it in {}[<path>] with the reason it takes no clause",
        MEMBER.targets, EXEMPT_KNOB
    );
}

struct Coverage {
    findings: Vec<String>,
    covered: usize,
    exempt: usize,
}

// spec: delegation-kit/SPEC.md §install-delegation — coverage: every definition directly under the
// agent dir is a target, a variant of one, or exempt with a reason; none while the switch is off
fn coverage(targets: &[String]) -> Result<Option<Coverage>, Fault> {
    if walk::knob_scalar(COVERAGE_KNOB).map_err(Fault::refused)? != "on" {
        return Ok(None);
    }
    let dir = walk::knob_scalar("DELEGATION_KIT_AGENT_DIR").map_err(Fault::refused)?;
    let exempt = walk::knob_map(EXEMPT_KNOB).map_err(Fault::refused)?;
    let mut defs: Vec<(String, String, String)> = Vec::new();
    if Path::new(&dir).is_dir() {
        let mut names: Vec<String> = walk::list_dir(Path::new(&dir))
            .map_err(Fault::input)?
            .into_iter()
            .filter(|(n, is_dir)| !is_dir && n.ends_with(".md"))
            .map(|(n, _)| n)
            .collect();
        names.sort();
        for n in names {
            let path = walk::child(Path::new(&dir), &n).display().to_string();
            let text = std::fs::read_to_string(&path).map_err(|e| Fault::input(format!("cannot read {}: {}", path, e)))?;
            let ty = defined_type(&text, n.trim_end_matches(".md"));
            defs.push((path, text, ty));
        }
    }
    let same = |a: &str, b: &str| matches!((walk::canonicalize(a), walk::canonicalize(b)), (Some(x), Some(y)) if x == y);
    let is_target = |p: &str| targets.iter().any(|t| same(t, p));
    let mut c = Coverage { findings: Vec::new(), covered: 0, exempt: 0 };
    for (path, text, _) in &defs {
        let base = agent_tiers::field(text, VARIANT_OF);
        let via_base = base.is_some_and(|b| defs.iter().any(|(p, _, ty)| *ty == b && is_target(p)));
        if is_target(path) || via_base {
            c.covered += 1;
        } else if exempt.iter().any(|(k, _)| same(k, path)) {
            c.exempt += 1;
        } else {
            c.findings.push(format!(
                "{}: agent definition is no {} entry, no variant of one, and no {} key",
                path, MEMBER.targets, EXEMPT_KNOB
            ));
        }
    }
    for (k, reason) in &exempt {
        if !defs.iter().any(|(p, _, _)| same(k, p)) {
            c.findings.push(format!("{}[{}] names no agent definition directly under {}", EXEMPT_KNOB, k, dir));
        } else if reason.trim().is_empty() {
            c.findings.push(format!("{}[{}] gives no reason", EXEMPT_KNOB, k));
        }
    }
    Ok(Some(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_target_is_a_clean_skip_and_an_operand_refuses() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(rule(&[]).expect("skips"), 0);
        assert_eq!(rule(&["x.md".to_string()]).expect_err("refused").status(), 2);
    }

    // spec: delegation-kit/SPEC.md §install-delegation — coverage is off by default and reads nothing
    #[test]
    fn coverage_is_off_by_default() {
        let _knobs = crate::knobenv::lock();
        assert!(coverage(&[]).expect("reads").is_none());
    }
}
