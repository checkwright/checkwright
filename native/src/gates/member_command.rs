// spec: gate-sdk/SPEC.md §check-member-command — each declared member passes the consumer's command
// on its own
use crate::exit::Fault;
use crate::programs::Program;
use crate::{proc, walk};

const NAME: &str = "check-member-command";
const CMD: &str = "GATE_SDK_MEMBER_CMD";
const GLOB: &str = "GATE_SDK_MEMBER_GLOB";
const TIMEOUT: &str = "GATE_SDK_MEMBER_TIMEOUT";
const TAIL: usize = 20;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(code) => code,
        Err(fault) => {
            let fault = fault.prefixed(NAME);
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §check-member-command — a member is each tracked path a glob matches, as
// the config sweep matches, in path order
pub(crate) fn members(tracked: &[String], globs: &[String], prune: &walk::Prune) -> Vec<String> {
    let mut out: Vec<String> =
        tracked.iter().filter(|f| !walk::path_pruned(f, prune) && globs.iter().any(|g| walk::pattern_match(g, f))).cloned().collect();
    out.sort();
    out.dedup();
    out
}

// spec: gate-sdk/SPEC.md §check-member-command — a glob matching no unpruned tracked path is refused
// naming it, as a typo would check nothing
pub(crate) fn unmatched(tracked: &[String], globs: &[String], prune: &walk::Prune) -> Result<(), Fault> {
    let dead: Vec<&str> = globs
        .iter()
        .filter(|g| !tracked.iter().any(|f| !walk::path_pruned(f, prune) && walk::pattern_match(g, f)))
        .map(String::as_str)
        .collect();
    if dead.is_empty() {
        return Ok(());
    }
    Err(Fault::refused(format!("{} names {} matching no unpruned tracked path — correct or drop it", GLOB, dead.join(", "))))
}

// spec: gate-sdk/SPEC.md §check-member-command — a run exiting non-zero or outliving its bound is a
// finding, either one followed by the stderr tail the run wrote
pub(crate) fn verdict(ran: &proc::Captured, secs: u64) -> Option<(String, Vec<String>)> {
    match ran {
        (Some(0), _, _) => None,
        (Some(code), _, err) => Some((format!("exit {}", code), tail(err))),
        (None, _, err) => Some((format!("timed out after {}s", secs), tail(err))),
    }
}

pub(crate) fn tail(err: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(err);
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(TAIL)..].iter().map(|l| l.to_string()).collect()
}

// spec: gate-sdk/SPEC.md §check-member-command — the command empty is dormant, and the command set
// with the glob empty is refused naming the glob knob
fn armed(argv: &[String], globs: &[String]) -> Result<bool, Fault> {
    if argv.is_empty() {
        return Ok(false);
    }
    if globs.is_empty() {
        return Err(Fault::refused(format!("{} is set and {} is empty — name the members as indexed globs over tracked paths", CMD, GLOB)));
    }
    Ok(true)
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    if let Some(a) = args.first() {
        return Err(Fault::usage(format!("unexpected argument {} — usage: {}", a, NAME)));
    }
    let argv = walk::knob_array(CMD).map_err(Fault::refused)?;
    let globs = walk::knob_array(GLOB).map_err(Fault::refused)?;
    if !armed(&argv, &globs)? {
        println!("MEMBER-COMMAND: clean (not applicable: {} is empty, so no command runs and nothing was checked)", CMD);
        return Ok(0);
    }
    let secs = walk::knob_scalar(TIMEOUT)
        .map_err(Fault::refused)?
        .parse::<u64>()
        .ok()
        .filter(|s| *s > 0)
        .ok_or_else(|| Fault::refused(format!("{} is not a positive integer", TIMEOUT)))?;
    let prune = walk::prune_dirs().map_err(Fault::refused)?;
    let tracked = crate::listing::tracked_files(None, &[]).map_err(|e| Fault::tool(e.text()))?;
    unmatched(&tracked, &globs, &prune)?;
    let found = members(&tracked, &globs, &prune);
    let (program, rest) = argv.split_first().ok_or_else(|| Fault::refused(format!("{} is empty", CMD)))?;
    let command = Program::consumer("GATE_SDK_MEMBER_CMD", program.as_str());
    let mut failed = 0usize;
    for member in &found {
        let mut args: Vec<&str> = rest.iter().map(String::as_str).collect();
        args.push(member);
        let ran = proc::run_bounded_capture_err(&command, &args, secs)
            .map_err(|e| Fault::tool(format!("{} ({}) could not be spawned for {}: {}", CMD, program, member, e)))?;
        if let Some((why, lines)) = verdict(&ran, secs) {
            failed += 1;
            println!("member failed: {} ({})", member, why);
            for l in &lines {
                println!("    {}", l);
            }
            println!("  help: reproduce with `{} {}` from the toplevel, fix the member, then re-run (gate-sdk/SPEC.md §check-member-command)", argv.join(" "), member);
        }
    }
    if failed > 0 {
        return Ok(1);
    }
    println!("MEMBER-COMMAND: clean ({} member(s) passed {} on their own)", found.len(), CMD);
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn members_are_the_matched_tracked_paths_in_path_order_once_each() {
        let tracked = s(&["b/Cargo.toml", "a/Cargo.toml", "a/src/lib.rs", "target/x/Cargo.toml"]);
        assert_eq!(members(&tracked, &s(&["*/Cargo.toml", "a/Cargo.toml"]), &walk::Prune::names(s(&["target"]))), s(&["a/Cargo.toml", "b/Cargo.toml"]));
        assert!(members(&tracked, &s(&["none/*"]), &walk::Prune::default()).is_empty());
    }

    // spec: gate-sdk/SPEC.md §check-member-command — a glob matching only pruned paths or none is
    // refused at exit 2 naming it, which no fixture can hold since a `bad/` case exits 1
    #[test]
    fn a_glob_matching_no_unpruned_tracked_path_is_refused_naming_it() {
        let tracked = s(&["a/Cargo.toml", "target/x/Cargo.toml"]);
        assert!(unmatched(&tracked, &s(&["*/Cargo.toml"]), &walk::Prune::names(s(&["target"]))).is_ok());
        let refused = unmatched(&tracked, &s(&["*/Cargo.toml", "crates/*/Cargo.toml", "target/*/Cargo.toml"]), &walk::Prune::names(s(&["target"])))
            .expect_err("refused");
        assert_eq!(refused.status(), 2);
        let text = refused.to_string();
        assert!(text.contains("GATE_SDK_MEMBER_GLOB names crates/*/Cargo.toml, target/*/Cargo.toml matching"), "{}", text);
    }

    // spec: gate-sdk/SPEC.md §check-member-command — the timed-out finding carries its stderr tail as
    // the non-zero exit's does
    #[test]
    fn a_timed_out_run_reports_its_stderr_tail_like_a_failed_one() {
        assert_eq!(verdict(&(Some(0), b"out".to_vec(), b"noise\n".to_vec()), 5), None);
        let failed = verdict(&(Some(3), Vec::new(), b"broke\n".to_vec()), 5);
        assert_eq!(failed, Some(("exit 3".to_string(), s(&["broke"]))));
        let err: String = (1..=22).map(|n| format!("step {}\n", n)).collect();
        let (why, lines) = verdict(&(None, Vec::new(), err.into_bytes()), 5).expect("a timeout is a finding");
        assert_eq!(why, "timed out after 5s");
        assert_eq!(lines.len(), 20);
        assert_eq!(lines.last().map(String::as_str), Some("step 22"));
    }

    // spec: gate-sdk/SPEC.md §check-member-command — the dormant and refused arms, which no fixture
    // can hold since a `bad/` case exits 1
    #[test]
    fn an_empty_command_is_dormant_and_a_set_one_with_no_glob_is_refused() {
        assert!(matches!(armed(&[], &[]), Ok(false)));
        assert!(matches!(armed(&[], &s(&["*"])), Ok(false)));
        assert!(matches!(armed(&s(&["sh"]), &s(&["*"])), Ok(true)));
        let refused = armed(&s(&["sh"]), &[]).expect_err("refused");
        assert_eq!(refused.status(), 2);
        assert!(refused.to_string().contains(GLOB), "{}", refused);
    }

    #[test]
    fn the_tail_keeps_the_last_twenty_stderr_lines() {
        let err: String = (1..=25).map(|n| format!("line {}\n", n)).collect();
        let kept = tail(err.as_bytes());
        assert_eq!(kept.len(), 20);
        assert_eq!(kept.first().map(String::as_str), Some("line 6"));
        assert_eq!(kept.last().map(String::as_str), Some("line 25"));
        assert!(tail(b"").is_empty());
    }
}
