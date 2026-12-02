// spec: delegation-kit/SPEC.md §install-delegation — delegation-kit's adopt arm over
// `crate::adopt`, an `Arm::Run` writing marked clause blocks into the files its knob names
use crate::adopt;
use crate::exit::Fault;

pub const KIT: &str = "delegation-kit";
pub const SOURCE: &str = "templates/clauses.md";
pub const TARGETS: &str = "DELEGATION_KIT_CLAUSE_TARGETS";
pub const TOKENS: &[&str] = &["GATE_SDK_TMP_DIR"];

// spec: gate-sdk/SPEC.md §The non-gate arm — the declared roster: the target knob, the token knob a
// clause carries, and the locator the clause source is found through
pub const KNOBS: &[&str] = &["DELEGATION_KIT_CLAUSE_TARGETS", "GATE_SDK_TMP_DIR", "GATE_SDK_KIT_DIRS"];

pub fn run(args: &[String]) -> i32 {
    match dispatch(args) {
        Ok(lines) => {
            for l in &lines {
                println!("install-delegation: {}", l);
            }
            0
        }
        Err(e) => {
            eprintln!("install-delegation: {}", e);
            e.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — `--install-<kit> [--clauses <name>[,<name>…]]
// [--remove]`
fn dispatch(args: &[String]) -> Result<Vec<String>, Fault> {
    let (mut removing, mut picked): (bool, Option<String>) = (false, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--remove" => removing = true,
            "--clauses" => {
                picked = Some(it.next().cloned().ok_or_else(|| Fault::usage("--clauses takes a comma-separated clause list"))?)
            }
            other => return Err(Fault::usage(format!("unknown argument: {}", other))),
        }
    }
    let clauses = adopt::rendered(KIT, SOURCE, TOKENS)?;
    let names = adopt::select(&clauses, picked.as_deref())?;
    let targets = adopt::targets(TARGETS)?;
    if targets.is_empty() {
        return Err(Fault::refused(format!("no target declared — set {} to the files the clauses go into", TARGETS)));
    }
    if removing {
        let narrowed = picked.as_ref().map(|_| names.as_slice());
        return Ok(adopt::remove(KIT, &targets, narrowed)?
            .into_iter()
            .filter(|(_, n)| *n > 0)
            .map(|(t, n)| format!("removed {} clause block(s) from {}", n, t))
            .collect());
    }
    Ok(adopt::install(KIT, &targets, &clauses, &names)?
        .into_iter()
        .map(|w| {
            format!(
                "wrote {} clause block(s) into {} ({} appended, {} trim(s) carried)",
                w.blocks, w.target, w.appended, w.trims
            )
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn an_unknown_argument_and_a_bare_clauses_flag_are_usage_errors() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(dispatch(&argv(&["--force"])).unwrap_err().status(), 2);
        assert_eq!(dispatch(&argv(&["--clauses"])).unwrap_err().status(), 2);
    }

    #[test]
    fn the_declared_roster_names_the_target_knob_and_every_token() {
        assert!(KNOBS.contains(&TARGETS));
        assert!(TOKENS.iter().all(|t| KNOBS.contains(t)));
    }
}
