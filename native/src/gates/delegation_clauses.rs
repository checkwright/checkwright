// spec: delegation-kit/SPEC.md §install-delegation — `check-delegation-clauses`, the arm's parity
// gate: every installed clause block holds its rendered clause or a well-formed trim
use crate::adopt;
use crate::emit::install_delegation::MEMBER;
use crate::exit::Fault;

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
    if targets.is_empty() {
        MEMBER.selection(&targets, &[])?;
        println!("DELEGATION-CLAUSES: clean (not applicable: no target declared)");
        return Ok(0);
    }
    let p = MEMBER.parity(&targets)?;
    for f in &p.findings {
        println!("{}", f);
    }
    if !p.findings.is_empty() {
        println!("  help: re-run --install-delegation to re-render each clause block; an edit inside a block is reverted, so decline a clause by trimming it");
        println!(
            "  help: a block outside its target's {} selection is removed by a run naming its clause, a run with no --clauses naming every one",
            MEMBER.selection.unwrap_or_default()
        );
        println!("  help: a trim is a block holding only <!-- {}-clause-trim: <reason> --> with the reason given", MEMBER.kit);
        return Ok(1);
    }
    println!(
        "DELEGATION-CLAUSES: clean ({} target(s) read, {} unreachable; {} clause block(s), {} trimmed)",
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
