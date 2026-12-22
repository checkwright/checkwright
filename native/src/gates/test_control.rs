// spec: evidence-kit/SPEC.md §check-test-control — (A) the declarations, (B) every new baseline pass
// row named by a control, (C) on a close cursor every control witnessed red by the current run
use crate::evidence;
use crate::exit::Fault;
use crate::stages;
use crate::walk;
use std::path::Path;

fn knob_or(args: &[String], at: usize, knob: &str) -> Result<String, String> {
    match args.get(at).filter(|a| !a.is_empty()) {
        Some(v) => Ok(v.clone()),
        None => walk::knob_scalar(knob),
    }
}

fn read_or_empty(path: &str) -> String {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-test-control: {}", e);
            e.status()
        }
    }
}

fn report(what: &str, findings: &[String], help: &str) -> i32 {
    println!("TEST-CONTROL: {} {}:", findings.len(), what);
    for f in findings {
        println!("  {}", f);
    }
    println!("  help: {}", help);
    1
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let names = walk::knob_array("EVIDENCE_KIT_CONTROLS").map_err(Fault::refused)?;
    if names.is_empty() {
        println!("TEST-CONTROL: clean (not applicable: EVIDENCE_KIT_CONTROLS is empty)");
        return Ok(0);
    }
    let family = walk::knob_prefix(evidence::CONTROL_PREFIX).map_err(Fault::refused)?;
    let suites = walk::knob_array("EVIDENCE_KIT_SUITES").map_err(Fault::refused)?;
    let baseline = knob_or(args, 0, "EVIDENCE_KIT_BASELINE_FILE").map_err(Fault::refused)?;
    let manifest = knob_or(args, 2, "EVIDENCE_KIT_MANIFEST_FILE").map_err(Fault::refused)?;
    let queue = knob_or(args, 3, "EVIDENCE_KIT_QUEUE_FILE").map_err(Fault::refused)?;
    let state = knob_or(args, 4, "EVIDENCE_KIT_STATE_FILE").map_err(Fault::refused)?;

    // assertion A: every declaration parses, and no two name one suite and scenario
    let (controls, mut decl) = evidence::controls(&names, &family, &suites);
    for (i, c) in controls.iter().enumerate() {
        if let Some(d) = controls[..i].iter().find(|d| d.suite == c.suite && d.scenario == c.scenario) {
            decl.push(format!("controls '{}' and '{}' both name {} {}", d.name, c.name, c.suite, c.scenario));
        }
    }
    if !decl.is_empty() {
        return Ok(report(
            "declaration issue(s)",
            &decl,
            "each EVIDENCE_KIT_CONTROL_<name> is '<suite> <scenario> <VAR>=<value> [...]', its suite in EVIDENCE_KIT_SUITES, one control per suite and scenario (evidence-kit/SPEC.md §Test controls)",
        ));
    }

    let mut findings: Vec<String> = Vec::new();
    let new_account = new_tests(args, &baseline, &state, &controls, &mut findings)?;
    let close_account = close_witness(&manifest, &queue, &state, &controls, &mut findings);
    if !findings.is_empty() {
        return Ok(report(
            "issue(s)",
            &findings,
            "declare a control for each newly baselined test, and run --run-validate so every control is witnessed red before the close entry (evidence-kit/SPEC.md §check-test-control)",
        ));
    }
    println!(
        "TEST-CONTROL: clean ({} control(s) declared; {}; {})",
        controls.len(),
        new_account,
        close_account
    );
    Ok(0)
}

// spec: evidence-kit/SPEC.md §Test controls — the mutation spawn's since commit as the subject tree
// resolves it: the iteration start, else EVIDENCE_KIT_CONTROL_SINCE, `None` where both are empty
pub(crate) fn since_commit(state: &str) -> Result<Option<(String, &'static str)>, Fault> {
    let start = stages::iteration_start(state);
    if !start.is_empty() {
        return Ok(Some((start, "the iteration start")));
    }
    control_since(".")
}

// spec: evidence-kit/SPEC.md §check-test-control — EVIDENCE_KIT_CONTROL_SINCE as the repository at
// `dir` resolves it, `None` where it is empty, and a refusal where it resolves to no commit there
fn control_since(dir: &str) -> Result<Option<(String, &'static str)>, Fault> {
    let rev = walk::knob_scalar("EVIDENCE_KIT_CONTROL_SINCE").map_err(Fault::refused)?;
    if rev.is_empty() {
        return Ok(None);
    }
    if !stages::commit_resolves_in(dir, &rev) {
        return Err(Fault::refused(format!(
            "EVIDENCE_KIT_CONTROL_SINCE '{}' resolves to no commit — the check could not run; treating as failure (not clean)",
            rev
        )));
    }
    Ok(Some((rev, "EVIDENCE_KIT_CONTROL_SINCE")))
}

// spec: evidence-kit/SPEC.md §check-test-control — (B): the since baseline from the positional, else
// the baseline at the iteration start, else at EVIDENCE_KIT_CONTROL_SINCE, else disarmed
fn new_tests(
    args: &[String],
    baseline: &str,
    state: &str,
    controls: &[evidence::Control],
    findings: &mut Vec<String>,
) -> Result<String, Fault> {
    let (since_text, label) = match args.get(1).filter(|a| !a.is_empty()) {
        Some(file) => (read_or_empty(file), format!("the since baseline {}", file)),
        None => {
            // spec: gate-sdk/SPEC.md §Layout and configuration — the baseline is read at the start
            // the repository holding the state file resolves, else at the revision its own holder does
            let since = match stages::iteration_start_held(state).map_err(Fault::tool)? {
                Some((_, c)) => Some((c, "the iteration start")),
                None => control_since(&evidence::baseline_held(baseline).map_err(Fault::tool)?.0)?,
            };
            let Some((commit, what)) = since else {
                return Ok("new-test check off: no iteration-start commit and EVIDENCE_KIT_CONTROL_SINCE is empty".to_string());
            };
            (
                evidence::baseline_at(&commit, what, baseline).map_err(Fault::tool)?,
                format!("{} {}", what, commit),
            )
        }
    };
    let held: Vec<(String, String)> = evidence::data_lines(&since_text)
        .iter()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            Some((f.next()?.to_string(), f.next()?.to_string()))
        })
        .collect();
    let mut fresh = 0;
    for line in evidence::data_lines(&read_or_empty(baseline)) {
        let f: Vec<&str> = line.split_whitespace().collect();
        let (Some(suite), Some(scenario), Some(&"pass")) = (f.first(), f.get(1), f.get(2)) else {
            continue;
        };
        if held.iter().any(|(s, sc)| s == suite && sc == scenario) {
            continue;
        }
        fresh += 1;
        if !controls.iter().any(|c| c.suite == *suite && c.scenario == *scenario) {
            findings.push(format!(
                "new test '{} {}' (baselined pass since {}) is named by no control",
                suite, scenario, label
            ));
        }
    }
    Ok(format!("{} new test(s) judged against {}", fresh, label))
}

// spec: evidence-kit/SPEC.md §check-test-control — (C): a control line counts only while it follows
// its suite's current line, so a later suite line, an import's among them, leaves it unwitnessed
fn close_witness(
    manifest: &str,
    queue: &str,
    state: &str,
    controls: &[evidence::Control],
    findings: &mut Vec<String>,
) -> String {
    let iter = evidence::queue_iteration(&read_or_empty(queue)).unwrap_or_default();
    let stext = read_or_empty(state);
    let stage = evidence::state_stage(&stext).unwrap_or_default();
    if iter.is_empty() || !Path::new(state).is_file() || stage.is_empty() {
        return "no lifecycle state — close-entry witness disarmed".to_string();
    }
    if stage != "close" {
        return format!("close-entry witness not due at stage '{}'", stage);
    }
    let earliest = evidence::earliest_validate(&stext, &iter).unwrap_or_default();
    let mut current: Vec<(String, String, String)> = Vec::new();
    let mut witnessed: Vec<(String, Vec<String>, (String, String))> = Vec::new();
    for line in evidence::data_lines(&read_or_empty(manifest)) {
        let f: Vec<String> = line.split_whitespace().map(String::from).collect();
        if f.len() < 3 || f[0] != iter {
            continue;
        }
        let field = |i: usize, key: &str| f.get(i).and_then(|v| v.strip_prefix(key)).unwrap_or("").to_string();
        if f[2].starts_with("sha256=") {
            current.retain(|(s, _, _)| *s != f[1]);
            current.push((f[1].clone(), field(8, "commit="), field(10, "cmd=")));
            witnessed.retain(|(_, w, _)| w[1] != f[1]);
        } else if let Some(name) = f[2].strip_prefix("control=") {
            let Some((_, commit, cmd)) = current.iter().find(|(s, _, _)| *s == f[1]) else {
                continue;
            };
            witnessed.retain(|(n, _, _)| n != name);
            witnessed.push((name.to_string(), f.clone(), (commit.clone(), cmd.clone())));
        }
    }
    for c in controls {
        let Some((_, f, (commit, cmd))) = witnessed.iter().find(|(n, w, _)| *n == c.name && w[1] == c.suite) else {
            findings.push(format!(
                "close entry: control '{}' has no witness under suite '{}''s current line for '{}'",
                c.name, c.suite, iter
            ));
            continue;
        };
        let get = |i: usize| f.get(i).map(String::as_str).unwrap_or("");
        if get(3) != format!("scenario={}", c.scenario) {
            findings.push(format!("close entry: control '{}' witnessed '{}', not its declared scenario {}", c.name, get(3), c.scenario));
        }
        if get(4) != "witnessed=red" {
            findings.push(format!("close entry: control '{}' {} — {} {} did not fail under its assignments", c.name, get(4), c.suite, c.scenario));
        }
        if get(6) != format!("commit={}", commit) || get(7) != format!("cmd={}", cmd) {
            findings.push(format!(
                "close entry: control '{}' names {} {}, not the commit and command of the suite line it follows",
                c.name,
                get(6),
                get(7)
            ));
        }
        if get(8) != format!("assign={}", evidence::assignments_digest(c)) {
            findings.push(format!(
                "close entry: control '{}' was witnessed under other assignments than its declaration's — re-run --run-validate",
                c.name
            ));
        }
        if !earliest.is_empty() && get(5) < earliest.as_str() {
            findings.push(format!(
                "close entry: control '{}' is dated {}, before the earliest validate stamp {} — stale evidence",
                c.name,
                get(5),
                earliest
            ));
        }
    }
    format!("every control witnessed red for '{}' at stage 'close'", iter)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §Layout and configuration — under a split layout the since baseline is
    // the designated repository's baseline at that repository's start, so a test added since is
    // judged new there rather than the check switching off
    #[test]
    fn a_split_layout_reads_the_since_baseline_at_the_holders_iteration_start() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "control-held", |s| {
            let baseline = walk::knob_scalar("EVIDENCE_KIT_BASELINE_FILE").expect("the baseline");
            let state = walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE").expect("the state file");
            s.write(&baseline[s.root.len() + 1..], "# baseline\n---\nu a pass\n");
            let head = crate::stages::tests::seed_split_state(s);
            s.write(&baseline[s.root.len() + 1..], "# baseline\n---\nu a pass\nu b pass\n");
            let mut findings = Vec::new();
            let account = new_tests(&[], &baseline, &state, &[], &mut findings).expect("the judgment runs");
            assert_eq!(account, format!("1 new test(s) judged against the iteration start {}", head));
            assert_eq!(findings.len(), 1, "{:?}", findings);
            assert!(findings[0].contains("'u b'"), "{}", findings[0]);
        });
    }

    // spec: evidence-kit/SPEC.md §check-test-control — with no iteration start the since revision
    // resolves in the repository the baseline is read from, so the holder's commit judges and the
    // subject's refuses
    #[test]
    fn a_split_layout_resolves_the_since_revision_in_the_baselines_repository() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "control-since", |s| {
            const SINCE: &str = "EVIDENCE_KIT_CONTROL_SINCE";
            let baseline = walk::knob_scalar("EVIDENCE_KIT_BASELINE_FILE").expect("the baseline");
            let rel = &baseline[s.root.len() + 1..];
            s.write(rel, "# baseline\n---\nu a pass\n");
            let head = s.commit_all("baseline");
            s.write(rel, "# baseline\n---\nu a pass\nu b pass\n");
            env.set(SINCE, &head);
            crate::knobs::reset(&env);
            let judged = new_tests(&[], &baseline, "no-state", &[], &mut Vec::new());
            let subject = crate::proc::run(&crate::programs::GIT, &["rev-parse", "HEAD"]).expect("git");
            let other = String::from_utf8_lossy(subject.stdout().expect("the subject's HEAD")).trim().to_string();
            env.set(SINCE, &other);
            crate::knobs::reset(&env);
            let refused = new_tests(&[], &baseline, "no-state", &[], &mut Vec::new());
            env.remove(SINCE);
            assert_eq!(judged.expect("the judgment runs"), format!("1 new test(s) judged against {} {}", SINCE, head));
            assert!(refused.expect_err("the subject's commit must refuse").message.contains("resolves to no commit"));
        });
    }

    // spec: evidence-kit/SPEC.md §check-test-control — a suite line after a control line leaves the
    // control unwitnessed, which is how an imported suite line fails (C)
    #[test]
    fn a_later_suite_line_unwitnesses_the_controls_above_it() {
        let dir = crate::scratch::temp(format!("cw-test-control-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = |n: &str| walk::child(&dir, n).display().to_string();
        let h = "a".repeat(64);
        let suite = |origin: &str| {
            format!(
                "it unit sha256={h} pass=1 fail=0 ignore=0 verdict=clean 2026-01-02 commit=- tree=- cmd={h} origin={origin}\n"
            )
        };
        std::fs::write(p("queue"), "## Iteration: it\n").unwrap();
        std::fs::write(p("state"), "h\n---\nit validate s 2026-01-01 x\nit close s 2026-01-03 x\n").unwrap();
        let ctl = vec![evidence::Control {
            name: "c".into(),
            suite: "unit".into(),
            scenario: "t".into(),
            env: vec![("BREAK".into(), "1".into())],
        }];
        let control = format!(
            "it unit control=c scenario=t witnessed=red 2026-01-02 commit=- cmd={h} assign={}\n",
            evidence::assignments_digest(&ctl[0])
        );
        let judge = |body: String| {
            std::fs::write(p("manifest"), format!("# contract: evidence-manifest v2\n{}", body)).unwrap();
            let mut f = Vec::new();
            close_witness(&p("manifest"), &p("queue"), &p("state"), &ctl, &mut f);
            f
        };
        assert!(judge(format!("{}{}", suite("local"), control)).is_empty());
        let after = judge(format!("{}{}{}", suite("local"), control, suite("imported")));
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(after.len(), 1, "{:?}", after);
        assert!(after[0].contains("has no witness"), "{:?}", after);
    }
}
