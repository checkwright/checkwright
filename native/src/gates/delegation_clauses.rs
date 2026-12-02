// spec: delegation-kit/SPEC.md §install-delegation — `check-delegation-clauses`, the arm's parity
// gate: every installed clause block holds its rendered clause or a well-formed trim
use crate::adopt;
use crate::emit::install_delegation::{KIT, SOURCE, TARGETS, TOKENS};
use crate::exit::Fault;
use std::path::Path;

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
        return Err(Fault::usage(format!("unknown argument: {} (the targets are {})", a, TARGETS)));
    }
    let targets = adopt::targets(TARGETS)?;
    if targets.is_empty() {
        println!("DELEGATION-CLAUSES: clean (not applicable: no target declared)");
        return Ok(0);
    }
    let clauses = adopt::rendered(KIT, SOURCE, TOKENS)?;
    let (mut findings, mut read, mut held, mut trims, mut unreachable) = (Vec::new(), 0, 0, 0, 0);
    for t in &targets {
        // spec: gate-sdk/SPEC.md §The adopt-arm contract — an absent target outside the tree is held
        // on the machine that has it; an absent one inside names nothing
        if !Path::new(t).is_file() {
            if adopt::outside(t) {
                unreachable += 1;
                continue;
            }
            return Err(Fault::refused(format!("target not found: {} ({} names nothing)", t, TARGETS)));
        }
        let bytes = std::fs::read(t).map_err(|e| Fault::input(format!("cannot read {}: {}", t, e)))?;
        let (f, h, tr) = adopt::parity(KIT, t, &String::from_utf8_lossy(&bytes), &clauses);
        findings.extend(f);
        held += h;
        trims += tr;
        read += 1;
    }
    for f in &findings {
        println!("{}", f);
    }
    if !findings.is_empty() {
        println!("  help: re-run --install-delegation to re-render each clause block; an edit inside a block is reverted, so decline a clause by trimming it");
        println!("  help: a trim is a block holding only <!-- {}-clause-trim: <reason> --> with the reason given", KIT);
        return Ok(1);
    }
    println!(
        "DELEGATION-CLAUSES: clean ({} target(s) read, {} unreachable; {} clause block(s), {} trimmed)",
        read, unreachable, held, trims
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
