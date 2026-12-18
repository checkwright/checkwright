// spec: gate-sdk/SPEC.md §check-member-command — each declared member passes the consumer's command
// on its own
use crate::exit::Fault;
use crate::programs::Program;
use crate::{proc, walk};

const NAME: &str = "check-member-command";
const CMD: &str = "GATE_SDK_MEMBER_CMD";
const BUILD: &str = "GATE_SDK_MEMBER_BUILD_CMD";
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

pub(crate) struct Run {
    argv: Vec<String>,
    member: Option<String>,
}

// spec: gate-sdk/SPEC.md §check-member-command — the shared build once with no path appended, then
// each member with its path appended; nothing while the member command is empty
pub(crate) fn runs(build: &[String], argv: &[String], found: &[String]) -> Vec<Run> {
    if argv.is_empty() {
        return Vec::new();
    }
    let shared = (!build.is_empty()).then(|| Run { argv: build.to_vec(), member: None });
    let each = found.iter().map(|m| Run { argv: argv.iter().cloned().chain([m.clone()]).collect(), member: Some(m.clone()) });
    shared.into_iter().chain(each).collect()
}

// spec: gate-sdk/SPEC.md §check-member-command — a red shared build is the one finding and no member
// runs after it; the finding lines and the red count
pub(crate) fn judge(runs: &[Run], secs: u64, spawn: &mut dyn FnMut(&Run) -> Result<proc::Captured, Fault>) -> Result<(Vec<String>, usize), Fault> {
    let mut out = Vec::new();
    let mut failed = 0usize;
    for run in runs {
        let Some((why, lines)) = verdict(&spawn(run)?, secs) else { continue };
        out.push(match &run.member {
            Some(m) => format!("member failed: {} ({})", m, why),
            None => format!("member build failed: ({})", why),
        });
        out.extend(lines.iter().map(|l| format!("    {}", l)));
        let fix = if run.member.is_some() { "the member" } else { "the shared build" };
        out.push(format!(
            "  help: reproduce with `{}` from the toplevel, fix {}, then re-run (gate-sdk/SPEC.md §check-member-command)",
            run.argv.join(" "),
            fix
        ));
        failed += 1;
        if run.member.is_none() {
            break;
        }
    }
    Ok((out, failed))
}

fn spawn(run: &Run, secs: u64) -> Result<proc::Captured, Fault> {
    let (head, rest) = run.argv.split_first().ok_or_else(|| Fault::refused(format!("{} is empty", CMD)))?;
    let (knob, command) = match run.member {
        Some(_) => (CMD, Program::consumer("GATE_SDK_MEMBER_CMD", head.as_str())),
        None => (BUILD, Program::consumer("GATE_SDK_MEMBER_BUILD_CMD", head.as_str())),
    };
    let args: Vec<&str> = rest.iter().map(String::as_str).collect();
    proc::run_bounded_capture_err(&command, &args, secs).map_err(|e| {
        let at = run.member.as_deref().map(|m| format!(" for {}", m)).unwrap_or_default();
        Fault::tool(format!("{} ({}) could not be spawned{}: {}", knob, head, at, e))
    })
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
    let build = walk::knob_array(BUILD).map_err(Fault::refused)?;
    let secs = walk::knob_secs(TIMEOUT)?;
    let prune = walk::prune_dirs().map_err(Fault::refused)?;
    let tracked = crate::listing::tracked_files(None, &[]).map_err(|e| Fault::tool(e.text()))?;
    unmatched(&tracked, &globs, &prune)?;
    let found = members(&tracked, &globs, &prune);
    let (lines, failed) = judge(&runs(&build, &argv, &found), secs, &mut |r| spawn(r, secs))?;
    for l in &lines {
        println!("{}", l);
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

    fn scripted(build: Option<i32>, err: &'static [u8]) -> impl FnMut(&Run) -> Result<proc::Captured, Fault> {
        move |r: &Run| Ok(if r.member.is_none() { (build, Vec::new(), err.to_vec()) } else { (Some(0), Vec::new(), Vec::new()) })
    }

    // spec: gate-sdk/SPEC.md §check-member-command — the shared build runs once, with no path
    // appended, before every member, and not at all while the member command is empty
    #[test]
    fn the_shared_build_runs_once_before_every_member() {
        let found = s(&["a/m.txt", "b/m.txt"]);
        let plan = runs(&s(&["make", "all"]), &s(&["sh", "check.sh"]), &found);
        let seen: Vec<(Vec<String>, Option<String>)> = plan.iter().map(|r| (r.argv.clone(), r.member.clone())).collect();
        assert_eq!(
            seen,
            [
                (s(&["make", "all"]), None),
                (s(&["sh", "check.sh", "a/m.txt"]), Some("a/m.txt".to_string())),
                (s(&["sh", "check.sh", "b/m.txt"]), Some("b/m.txt".to_string())),
            ]
        );
        assert_eq!(runs(&[], &s(&["sh"]), &found).len(), 2, "no build knob, the members alone");
        assert!(runs(&s(&["make"]), &[], &found).is_empty(), "the build knob is ignored while the member command is empty");
        let mut order = Vec::new();
        let (lines, failed) = judge(&plan, 5, &mut |r| {
            order.push(r.member.clone());
            Ok((Some(0), Vec::new(), Vec::new()))
        })
        .unwrap();
        assert_eq!((lines.len(), failed), (0, 0));
        assert_eq!(order, [None, Some("a/m.txt".to_string()), Some("b/m.txt".to_string())]);
    }

    // spec: gate-sdk/SPEC.md §check-member-command — a red or timed-out shared build is the one
    // finding, with its stderr tail and a help line naming it, and no member runs after it
    #[test]
    fn a_red_shared_build_is_the_one_finding_and_no_member_runs() {
        let plan = runs(&s(&["make"]), &s(&["sh"]), &s(&["a/m.txt"]));
        let mut ran = 0;
        let mut red = scripted(Some(2), b"no linker\n");
        let (lines, failed) = judge(&plan, 5, &mut |r| {
            ran += 1;
            red(r)
        })
        .unwrap();
        assert_eq!((failed, ran), (1, 1));
        assert_eq!(lines[0], "member build failed: (exit 2)");
        assert_eq!(lines[1], "    no linker");
        assert!(lines[2].starts_with("  help: reproduce with `make` from the toplevel, fix the shared build"), "{}", lines[2]);
        let (lines, failed) = judge(&plan, 5, &mut scripted(None, b"")).unwrap();
        assert_eq!((lines[0].as_str(), failed), ("member build failed: (timed out after 5s)", 1));
        let refused = judge(&plan, 5, &mut |_| Err(Fault::tool("cannot spawn"))).expect_err("a spawn failure");
        assert_eq!(refused.status(), 3);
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
