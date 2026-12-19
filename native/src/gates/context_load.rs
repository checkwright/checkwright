// spec: context-kit/SPEC.md §The load limits — every role and authored piece within the limit its
// consumer binds; the hook piece counts at the brief budget, so no stage state is read
use crate::emit::context_load::{self, Piece, HOOK};
use crate::emit::footprint::Tally;
use crate::exit;
use crate::walk;

const NAME: &str = "check-context-load";

// spec: context-kit/SPEC.md §The load limits — the hook piece at the budget the brief folds under,
// none where the hook command is empty or the budget is off (the validator refuses a key that
// piece would leave unbounded)
fn hook_at_budget() -> Result<Option<Piece>, String> {
    if walk::knob_array("CONTEXT_KIT_HOOK_CMD")?.is_empty() {
        return Ok(None);
    }
    Ok(walk::knob_scalar("CONTEXT_KIT_BRIEF_BUDGET")?
        .parse::<usize>()
        .ok()
        .map(|n| Piece { name: HOOK.to_string(), size: Tally { cp: n, bytes: n } }))
}

pub fn run(_args: &[String]) -> i32 {
    let limits = match walk::knob_map("CONTEXT_KIT_LOAD_LIMITS") {
        Ok(l) => l,
        Err(e) => {
            eprintln!("{}: {}", NAME, e);
            return exit::REFUSED;
        }
    };
    if limits.is_empty() {
        println!("CONTEXT-LOAD: clean (not applicable: no limit bound in CONTEXT_KIT_LOAD_LIMITS)");
        return 0;
    }
    let hook = match hook_at_budget() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{}: {}", NAME, e);
            return exit::REFUSED;
        }
    };
    let load = match context_load::measure(hook) {
        Ok(l) => l,
        Err(f) => {
            eprintln!("{}: {}", NAME, f);
            return f.status();
        }
    };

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
        // first row carrying it; the hook body is no authored piece
        for p in role.pieces.iter().filter(|p| p.name != HOOK) {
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

    if !findings.is_empty() {
        println!("CONTEXT-LOAD: {} role(s) or piece(s) past their bound limit:", findings.iter().filter(|f| !f.starts_with(' ')).count());
        for f in &findings {
            println!("  {}", f);
        }
        println!(
            "  help: move a rule out of the role by doctrine-kit/DOCTRINE.md's Load-trigger residency, \
             or re-bind the limit in CONTEXT_KIT_LOAD_LIMITS in the same commit"
        );
        return 1;
    }
    let keys: Vec<&str> = limits.iter().map(|(k, _)| k.as_str()).collect();
    println!("CONTEXT-LOAD: clean ({} role(s) within the limits bound: {})", load.roles.len(), keys.join(", "));
    0
}
