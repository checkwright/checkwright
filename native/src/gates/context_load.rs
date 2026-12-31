// spec: context-kit/SPEC.md §The load limits — every role and authored piece within the limit its
// consumer binds, every carried rule reaching the roles it declares, and the reds no limit binds;
// each carrier counts at its budget, so no stage state is read and no configured command is run
use crate::emit::clear_verdict::{Posture, POSTURE_KNOB};
use crate::emit::context_load::{self, AgentBrief, Load, Piece, HOOK, SETTINGS_KNOB};
use crate::emit::instruction_imports;
use crate::exit::Fault;
use crate::hook::agent_context::{self, BUDGET_KNOB as AGENT_BUDGET_KNOB};
use crate::hook::binding::{HOOK_OUTPUT_LIMIT, START_SOURCE_CLEAR, START_SOURCE_COMPACT};
use crate::hook::{carry, session_context, shell_guard};
use crate::walk;

const NAME: &str = "check-context-load";
const BRIEF_BUDGET_KNOB: &str = "CONTEXT_KIT_BRIEF_BUDGET";
const BRIEF_COMMANDS_KNOB: &str = "CONTEXT_KIT_BRIEF_COMMANDS";
const SURFACES_KNOB: &str = "CONTEXT_KIT_SURFACES";
const PRIMER: [&str; 2] = ["--emit", "guard-primer"];
const PRIMER_HELD: &str = "the session brief owes no guard primer";
const PRIMER_HELP: &str = "add `--emit guard-primer` to CONTEXT_KIT_BRIEF_COMMANDS, so a cleared or compacted session holds the acts the guard refuses";
const IMPORT_HELP: &str = "point the import at a file in the tree, or put a mention in a code span";
const START_HELP: &str = "drop the matcher of the session-context group, or name both restart sources in it, so the brief comes back after a compaction and a clear";
const PRELOAD_HELP: &str = "drop the skill from the definition's `skills:`, or the `disable-model-invocation` key from the skill";

fn budget(knob: &str) -> Result<Option<usize>, Fault> {
    walk::knob_scalar(knob).and_then(|raw| session_context::budget_bytes(knob, &raw)).map_err(Fault::refused)
}

// spec: context-kit/SPEC.md §The load limits — the hook piece at the budget the brief folds under,
// none where the hook command is empty or the budget is off (the validator refuses a key that
// piece would leave unbounded)
fn hook_at_budget() -> Result<Option<Piece>, Fault> {
    if walk::knob_array("CONTEXT_KIT_HOOK_CMD").map_err(Fault::refused)?.is_empty() {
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

// spec: context-kit/SPEC.md §The load limits — what holds with no limit bound: each red with the
// line that says how to clear it, and what the clean line names
#[derive(Default)]
struct Loading {
    reds: Vec<(String, String)>,
    held: Vec<String>,
    unread: Vec<String>,
}

// spec: context-kit/SPEC.md §The load limits — a registered brief whose budget is off or above the
// harness's output limit
fn unbounded(member: &str, knob: &str) -> Result<Option<(String, String)>, Fault> {
    let over = match budget(knob)? {
        Some(n) if n <= HOOK_OUTPUT_LIMIT => return Ok(None),
        Some(n) => format!("{} is {}, above the harness's {}-character output limit", knob, n, HOOK_OUTPUT_LIMIT),
        None => format!("{} is off, and the harness cuts a hook's output at {} characters", knob, HOOK_OUTPUT_LIMIT),
    };
    Ok(context_load::registers(member)?.map(|file| {
        let help = format!("set {} to {} or less, so the brief folds or names its largest piece before the harness cuts it", knob, HOOK_OUTPUT_LIMIT);
        (format!("{} registers --hook {} and {}", file, member, over), help)
    }))
}

fn loading(posture: Posture) -> Result<Loading, Fault> {
    let mut out = Loading::default();
    let imports = instruction_imports::scan(&walk::knob_array(SURFACES_KNOB).map_err(Fault::refused)?)?;
    for u in &imports.unresolved {
        out.reds.push((format!("{}:{}: the import @{} names no file", u.file, u.line, u.path), IMPORT_HELP.to_string()));
    }
    out.reds.extend(unbounded(session_context::NAME, BRIEF_BUDGET_KNOB)?);
    out.reds.extend(unbounded(agent_context::NAME, AGENT_BUDGET_KNOB)?);
    if let Some((file, reach)) = context_load::start_reach(&mut out.unread)? {
        let missed: Vec<&str> = [START_SOURCE_COMPACT, START_SOURCE_CLEAR].into_iter().filter(|s| !reach.reaches(s)).collect();
        if !missed.is_empty() {
            let red = format!("{} registers --hook {} at a session start and reaches no {} start", file, session_context::NAME, missed.join(" and no "));
            out.reds.push((red, START_HELP.to_string()));
        }
    }
    out.reds.extend(context_load::blocked_preloads()?.into_iter().map(|red| (red, PRELOAD_HELP.to_string())));
    if let Some(red) = primer_finding(posture)? {
        out.reds.push((red, PRIMER_HELP.to_string()));
    }
    if imports.surfaces > 0 {
        out.held.push(format!("{} import(s) resolved", imports.resolved));
    }
    let mut read: Vec<&str> = Vec::new();
    for member in [session_context::NAME, agent_context::NAME, shell_guard::NAME] {
        if (member != shell_guard::NAME || posture != Posture::Off) && context_load::registers(member)?.is_some() {
            read.push(member);
        }
    }
    if !read.is_empty() {
        out.held.push(format!("registrations read: {}", read.join(", ")));
    }
    Ok(out)
}

// spec: context-kit/SPEC.md §The load limits — each role and authored piece against the limits bound,
// a finding followed by its role's row
fn limit_findings(load: &Load, limits: &[(String, String)]) -> Vec<String> {
    let surface = limits.iter().find(|(k, _)| k == "surface").and_then(|(_, n)| n.parse::<usize>().ok());
    let mut findings: Vec<String> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for role in &load.roles {
        let mut lines: Vec<String> = Vec::new();
        if let Some((key, n)) = context_load::limit(role, limits) {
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
            findings.push(format!("  {}", context_load::row(role, limits)));
        }
    }
    // spec: context-kit/SPEC.md §The load limits — a key naming no role is a stale binding
    for (k, _) in limits {
        let names = |r: &context_load::Role| r.name == *k || r.class() == k;
        if k != "surface" && !load.roles.iter().any(names) {
            findings.push(format!("CONTEXT_KIT_LOAD_LIMITS[{}] names no role", k));
        }
    }
    findings
}

struct Report {
    findings: Vec<String>,
    helps: Vec<String>,
    held: Vec<String>,
}

fn judge() -> Result<Report, Fault> {
    let limits = walk::knob_map("CONTEXT_KIT_LOAD_LIMITS").map_err(Fault::refused)?;
    let carry_file = walk::knob_scalar(carry::FILE_KNOB).map_err(Fault::refused)?;
    let posture = walk::knob_scalar(POSTURE_KNOB).and_then(|p| Posture::parse(&p)).map_err(Fault::refused)?;
    let mut out = Report { findings: Vec::new(), helps: Vec::new(), held: Vec::new() };
    if !limits.is_empty() || !carry_file.is_empty() {
        let (brief_budget, agent_budget) = (budget(BRIEF_BUDGET_KNOB)?, budget(AGENT_BUDGET_KNOB)?);
        let load = context_load::measure(hook_at_budget()?, AgentBrief::AtBudget(agent_budget))?;
        // spec: context-kit/SPEC.md §The load limits — an agent key bound while the registered agent
        // brief has no budget leaves that piece unbounded
        if agent_budget.is_none() && load.reach.any() {
            if let Some((k, _)) = limits.iter().find(|(k, _)| k == "agent" || k.starts_with("agent:")) {
                return Err(Fault::refused(format!(
                    "CONTEXT_KIT_LOAD_LIMITS[{}] bounds a role carrying the agent brief, which has no bound while {} is off \u{2014} set a budget, or drop the key",
                    k, AGENT_BUDGET_KNOB
                )));
            }
        }
        out.findings = limit_findings(&load, &limits);
        let carried = carry_findings(&load, brief_budget, agent_budget);
        if !out.findings.is_empty() || !carried.is_empty() {
            out.helps.push(
                "move a rule out of the role by doctrine-kit/DOCTRINE.md's Load-trigger residency, \
                 or re-bind the limit in CONTEXT_KIT_LOAD_LIMITS in the same commit"
                    .to_string(),
            );
        }
        if !carried.is_empty() {
            out.helps.push(format!(
                "pair each {} section with a {} key, and reach each declared role through its carrier or a piece it loads; `--emit context-load` prints every rule's reach",
                carry::FILE_KNOB,
                carry::ROLES_KNOB
            ));
        }
        out.findings.extend(carried);
        if !limits.is_empty() {
            let keys: Vec<&str> = limits.iter().map(|(k, _)| k.as_str()).collect();
            out.held.push(format!("{} role(s) within the limits bound: {}", load.roles.len(), keys.join(", ")));
        }
        if !carry_file.is_empty() {
            out.held.push(format!("{} carried rule(s) reaching their declared roles", load.rules.len()));
        }
    }
    let loading = loading(posture)?;
    for (red, help) in loading.reds {
        out.findings.push(red);
        if !out.helps.contains(&help) {
            out.helps.push(help);
        }
    }
    if posture != Posture::Off {
        out.held.push(PRIMER_HELD.to_string());
    }
    out.held.extend(loading.held);
    // spec: context-kit/SPEC.md §The load limits — an unread matcher decides nothing and is printed
    // on either verdict
    if !out.findings.is_empty() {
        out.findings.extend(loading.unread.iter().map(|u| format!("  {}", u)));
    }
    out.held.extend(loading.unread);
    Ok(out)
}

pub fn run(_args: &[String]) -> i32 {
    let out = match judge() {
        Ok(r) => r,
        Err(f) => {
            eprintln!("{}: {}", NAME, f);
            return f.status();
        }
    };
    if !out.findings.is_empty() {
        println!("CONTEXT-LOAD: {} finding(s):", out.findings.iter().filter(|f| !f.starts_with(' ')).count());
        for f in &out.findings {
            println!("  {}", f);
        }
        for h in &out.helps {
            println!("  help: {}", h);
        }
        return 1;
    }
    match out.held.is_empty() {
        true => println!(
            "CONTEXT-LOAD: clean (not applicable: no {} file, and {} registers no hook this gate reads)",
            SURFACES_KNOB, SETTINGS_KNOB
        ),
        false => println!("CONTEXT-LOAD: clean ({})", out.held.join("; ")),
    }
    0
}
