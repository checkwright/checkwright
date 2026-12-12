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
pub(crate) fn members(tracked: &[String], globs: &[String], prune: &[String]) -> Vec<String> {
    let mut out: Vec<String> =
        tracked.iter().filter(|f| !walk::path_pruned(f, prune) && globs.iter().any(|g| walk::pattern_match(g, f))).cloned().collect();
    out.sort();
    out.dedup();
    out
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
    let found = members(&tracked, &globs, &prune);
    let (program, rest) = argv.split_first().ok_or_else(|| Fault::refused(format!("{} is empty", CMD)))?;
    let command = Program::consumer("GATE_SDK_MEMBER_CMD", program.as_str());
    let mut failed = 0usize;
    for member in &found {
        let mut args: Vec<&str> = rest.iter().map(String::as_str).collect();
        args.push(member);
        let verdict = match proc::run_bounded_capture_err(&command, &args, secs) {
            Err(e) => return Err(Fault::tool(format!("{} ({}) could not be spawned for {}: {}", CMD, program, member, e))),
            Ok(None) => Some((format!("timed out after {}s", secs), Vec::new())),
            Ok(Some((0, _, _))) => None,
            Ok(Some((code, _, err))) => Some((format!("exit {}", code), tail(&err))),
        };
        if let Some((why, lines)) = verdict {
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
        assert_eq!(members(&tracked, &s(&["*/Cargo.toml", "a/Cargo.toml"]), &s(&["target"])), s(&["a/Cargo.toml", "b/Cargo.toml"]));
        assert!(members(&tracked, &s(&["none/*"]), &[]).is_empty());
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
