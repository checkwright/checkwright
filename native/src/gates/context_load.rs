// spec: context-kit/SPEC.md §The load limits — every role and authored piece within the limit its
// consumer binds, and every carried rule reaching the roles it declares; each carrier counts at its
// budget, so no stage state is read and no command is run
use crate::emit::clear_verdict::{Posture, POSTURE_KNOB};
use crate::emit::context_load::{self, AgentBrief, Load, Piece, HOOK};
use crate::exit::{self, Fault};
use crate::hook::agent_context::BUDGET_KNOB as AGENT_BUDGET_KNOB;
use crate::hook::{carry, session_context, shell_guard};
use crate::walk;

const NAME: &str = "check-context-load";
const BRIEF_BUDGET_KNOB: &str = "CONTEXT_KIT_BRIEF_BUDGET";
const BRIEF_COMMANDS_KNOB: &str = "CONTEXT_KIT_BRIEF_COMMANDS";
const PRIMER: [&str; 2] = ["--emit", "guard-primer"];
const PRIMER_HELD: &str = "the session brief owes no guard primer";
const PRIMER_HELP: &str = "  help: add `--emit guard-primer` to CONTEXT_KIT_BRIEF_COMMANDS, so a cleared or compacted session holds the guard's spellings";

fn budget(knob: &str) -> Result<Option<usize>, String> {
    session_context::budget_bytes(knob, &walk::knob_scalar(knob)?)
}

// spec: context-kit/SPEC.md §The load limits — the hook piece at the budget the brief folds under,
// none where the hook command is empty or the budget is off (the validator refuses a key that
// piece would leave unbounded)
fn hook_at_budget() -> Result<Option<Piece>, String> {
    if walk::knob_array("CONTEXT_KIT_HOOK_CMD")?.is_empty() {
        return Ok(None);
    }
    Ok(budget(BRIEF_BUDGET_KNOB)?.map(|n| context_load::at_budget(HOOK, n)))
}

// spec: context-kit/SPEC.md §The load limits — the carried-rule reds: a declared role missed, a
// role's rules alone over their carrier's budget, a key naming no section, a section with no key
fn carry_findings(load: &Load, brief_budget: Option<usize>, agent_budget: Option<usize>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in load.reaches.iter().filter(|r| !r.missing.is_empty()) {
        out.push(format!("rule {} misses the role(s) it declares: {}", r.name, r.missing.join(", ")));
        out.push(format!("  {}", context_load::rule_line(r)));
    }
    let main = carry::print(&carry::for_main(&load.rules)).len();
    if let Some(b) = brief_budget.filter(|b| load.hook_set && main > *b) {
        out.push(format!("main's carried rules are {} bytes, above {} of {}", main, BRIEF_BUDGET_KNOB, b));
    }
    for t in load.roles.iter().filter_map(|r| r.name.strip_prefix("agent:")).filter(|t| load.reach.reaches(t)) {
        let n = carry::print(&carry::for_agent(&load.rules, t)).len();
        if let Some(b) = agent_budget.filter(|b| n > *b) {
            out.push(format!("agent:{}'s carried rules are {} bytes, above {} of {}", t, n, AGENT_BUDGET_KNOB, b));
        }
    }
    for (k, _) in load.keyed.iter().filter(|(k, _)| !load.rules.iter().any(|r| r.name == *k)) {
        out.push(format!("{}[{}] names no section of {}", carry::ROLES_KNOB, k, load.carry_file));
    }
    for r in load.rules.iter().filter(|r| !load.keyed.iter().any(|(k, _)| *k == r.name)) {
        out.push(format!("{} section '{}' has no {} key", load.carry_file, r.name, carry::ROLES_KNOB));
    }
    out
}

// spec: context-kit/SPEC.md §The load limits — under a posture, the guard registered with no brief
// command that prints its spellings; none where the posture is off, the guard is not registered or
// the primer is printed
fn primer_finding(posture: Posture) -> Result<Option<String>, Fault> {
    if posture == Posture::Off {
        return Ok(None);
    }
    let commands = walk::knob_array(BRIEF_COMMANDS_KNOB).map_err(Fault::refused)?;
    let primes = |c: &String| c.split_ascii_whitespace().collect::<Vec<_>>().windows(2).any(|w| w == PRIMER);
    if commands.iter().any(primes) {
        return Ok(None);
    }
    Ok(context_load::registers(shell_guard::NAME)?.map(|file| {
        format!(
            "{} registers --hook {} and {} is not off, and no {} element runs {}",
            file,
            shell_guard::NAME,
            POSTURE_KNOB,
            BRIEF_COMMANDS_KNOB,
            PRIMER.join(" ")
        )
    }))
}

fn refuse(e: impl std::fmt::Display) -> i32 {
    eprintln!("{}: {}", NAME, e);
    exit::REFUSED
}

fn fault(f: Fault) -> i32 {
    eprintln!("{}: {}", NAME, f);
    f.status()
}

pub fn run(_args: &[String]) -> i32 {
    let (limits, carry_file) = match (walk::knob_map("CONTEXT_KIT_LOAD_LIMITS"), walk::knob_scalar(carry::FILE_KNOB)) {
        (Ok(l), Ok(c)) => (l, c),
        (Err(e), _) | (_, Err(e)) => return refuse(e),
    };
    let posture = match walk::knob_scalar(POSTURE_KNOB).and_then(|p| Posture::parse(&p)) {
        Ok(p) => p,
        Err(e) => return refuse(e),
    };
    let primer = match primer_finding(posture) {
        Ok(p) => p,
        Err(f) => return fault(f),
    };
    if limits.is_empty() && carry_file.is_empty() {
        if let Some(finding) = primer {
            println!("CONTEXT-LOAD: 1 finding(s):\n  {}\n{}", finding, PRIMER_HELP);
            return 1;
        }
        if posture != Posture::Off {
            println!("CONTEXT-LOAD: clean ({})", PRIMER_HELD);
            return 0;
        }
        println!(
            "CONTEXT-LOAD: clean (not applicable: no limit bound in CONTEXT_KIT_LOAD_LIMITS, no {}, and {} is off)",
            carry::FILE_KNOB,
            POSTURE_KNOB
        );
        return 0;
    }
    let (hook, brief_budget, agent_budget) = match (hook_at_budget(), budget(BRIEF_BUDGET_KNOB), budget(AGENT_BUDGET_KNOB)) {
        (Ok(h), Ok(b), Ok(a)) => (h, b, a),
        (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => return refuse(e),
    };
    let load = match context_load::measure(hook, AgentBrief::AtBudget(agent_budget)) {
        Ok(l) => l,
        Err(f) => return fault(f),
    };
    // spec: context-kit/SPEC.md §The load limits — an agent key bound while the registered agent
    // brief has no budget leaves that piece unbounded
    if agent_budget.is_none() && load.reach.any() {
        if let Some((k, _)) = limits.iter().find(|(k, _)| k == "agent" || k.starts_with("agent:")) {
            return refuse(format!(
                "CONTEXT_KIT_LOAD_LIMITS[{}] bounds a role carrying the agent brief, which has no bound while {} is off \u{2014} set a budget, or drop the key",
                k, AGENT_BUDGET_KNOB
            ));
        }
    }

    let surface = limits.iter().find(|(k, _)| k == "surface").and_then(|(_, n)| n.parse::<usize>().ok());
    let mut findings: Vec<String> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for role in &load.roles {
        let mut lines: Vec<String> = Vec::new();
        if let Some((key, n)) = context_load::limit(role, &limits) {
            let total = role.total().cp;
            if total > n {
                lines.push(format!("{} carries {}cp, above its limit of {}cp ({})", role.name, total, n, key));
            }
        }
        // spec: context-kit/SPEC.md §The load limits — a shared piece is reported once, under the
        // first row carrying it; a carrier is no authored piece
        for p in role.pieces.iter().filter(|p| !p.carrier()) {
            if surface.is_some_and(|n| p.size.cp > n) && !seen.contains(&p.name.as_str()) {
                seen.push(&p.name);
                lines.push(format!("{} is {}cp, above the surface limit of {}cp", p.name, p.size.cp, surface.unwrap_or(0)));
            }
        }
        if !lines.is_empty() {
            findings.extend(lines);
            findings.push(format!("  {}", context_load::row(role, &limits)));
        }
    }
    // spec: context-kit/SPEC.md §The load limits — a key naming no role is a stale binding
    for (k, _) in &limits {
        let names = |r: &context_load::Role| r.name == *k || r.class() == k;
        if k != "surface" && !load.roles.iter().any(names) {
            findings.push(format!("CONTEXT_KIT_LOAD_LIMITS[{}] names no role", k));
        }
    }
    let carried = carry_findings(&load, brief_budget, agent_budget);
    let carry_red = !carried.is_empty();
    findings.extend(carried);
    let load_red = !findings.is_empty();
    let primer_red = primer.is_some();
    findings.extend(primer);

    if !findings.is_empty() {
        println!("CONTEXT-LOAD: {} finding(s):", findings.iter().filter(|f| !f.starts_with(' ')).count());
        for f in &findings {
            println!("  {}", f);
        }
        if load_red {
            println!(
                "  help: move a rule out of the role by doctrine-kit/DOCTRINE.md's Load-trigger residency, \
                 or re-bind the limit in CONTEXT_KIT_LOAD_LIMITS in the same commit"
            );
        }
        if carry_red {
            println!(
                "  help: pair each {} section with a {} key, and reach each declared role through its carrier or a piece it loads; `--emit context-load` prints every rule's reach",
                carry::FILE_KNOB,
                carry::ROLES_KNOB
            );
        }
        if primer_red {
            println!("{}", PRIMER_HELP);
        }
        return 1;
    }
    let mut held: Vec<String> = Vec::new();
    if !limits.is_empty() {
        let keys: Vec<&str> = limits.iter().map(|(k, _)| k.as_str()).collect();
        held.push(format!("{} role(s) within the limits bound: {}", load.roles.len(), keys.join(", ")));
    }
    if !carry_file.is_empty() {
        held.push(format!("{} carried rule(s) reaching their declared roles", load.rules.len()));
    }
    if posture != Posture::Off {
        held.push(PRIMER_HELD.to_string());
    }
    println!("CONTEXT-LOAD: clean ({})", held.join("; "));
    0
}
