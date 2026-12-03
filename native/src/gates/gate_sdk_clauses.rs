// spec: gate-sdk/SPEC.md §install-gate-sdk — `check-gate-sdk-clauses`, the arm's parity gate:
// every installed clause block holds its rendered clause or a well-formed trim, and the practices
// file the block points at exists
use crate::adopt;
use crate::emit::install_gate_sdk::MEMBER;
use crate::exit::Fault;
use crate::knobs::{self, Origin};
use std::path::Path;

const PRACTICES: &str = "GATE_SDK_PRACTICES_FILE";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-gate-sdk-clauses: {}", e);
            e.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §install-gate-sdk — the red names where the path was set: the knob layer
// that set it, or the environment
fn set_in(origin: Origin) -> Result<String, Fault> {
    let layer = match origin {
        Origin::Env => return Ok("the environment".to_string()),
        Origin::Local => "local",
        Origin::Tracked => "tracked",
        Origin::Default | Origin::Placeholder => return Ok("the default".to_string()),
    };
    Ok(knobs::layer_files()
        .map_err(Fault::refused)?
        .into_iter()
        .find(|f| f.kit == "gate-sdk" && f.layer == layer)
        .map_or_else(|| format!("the {} knob file", layer), |f| f.path))
}

// spec: gate-sdk/SPEC.md §install-gate-sdk — a declared target's practices file must exist and
// hold bytes; the path is checked as written, a relative one from the repository root
fn practices_finding() -> Result<Option<String>, Fault> {
    let (value, origin) = knobs::resolve(PRACTICES).map_err(Fault::refused)?;
    let path = value.wire();
    let state = match std::fs::metadata(Path::new(&path)) {
        Ok(m) if m.is_file() && m.len() > 0 => return Ok(None),
        Ok(m) if m.is_file() => "is empty",
        _ => "names no file",
    };
    Ok(Some(format!("{}: the practices file {} {} (set in {})", path, PRACTICES, state, set_in(origin)?)))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    if let Some(a) = args.first() {
        return Err(Fault::usage(format!("unknown argument: {} (the targets are {})", a, MEMBER.targets)));
    }
    let targets = adopt::targets(MEMBER.targets)?;
    if targets.is_empty() {
        println!("GATE-SDK-CLAUSES: clean (not applicable: no target declared)");
        return Ok(0);
    }
    let p = MEMBER.parity(&targets)?;
    let missing = practices_finding()?;
    for f in p.findings.iter().chain(&missing) {
        println!("{}", f);
    }
    if !p.findings.is_empty() {
        println!("  help: re-run --install-gate-sdk to re-render each clause block; an edit inside a block is reverted, so decline a clause by trimming it");
        println!("  help: a trim is a block holding only <!-- {}-clause-trim: <reason> --> with the reason given", MEMBER.kit);
    }
    if missing.is_some() {
        println!("  help: copy the kit's templates/practices.md to the path {} names, or point the knob at the practices file you keep", PRACTICES);
    }
    if !p.findings.is_empty() || missing.is_some() {
        return Ok(1);
    }
    println!(
        "GATE-SDK-CLAUSES: clean ({} target(s) read, {} unreachable; {} clause block(s), {} trimmed)",
        p.read, p.unreachable, p.held, p.trims
    );
    Ok(0)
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
}
