// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the codified validate spine: the guards, the
// producer-liveness claim, then each suite run, parsed, diffed and batched, and one fold
// into the tracked manifest after the whole roster has run.
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run` because the exit contract is four-state
// and the difference is the product: 1 is the verdict a suite regressed, 2 a refused invocation, 3
// a run that could not start.
use crate::evidence::{self, LockRead, PidProbe};
use crate::exit::{self, Fault};
use crate::{proc, programs};
use crate::knobs::evidence_kit::REACH_PREFIX;
use crate::walk;
use std::io::Write;
use std::path::Path;

// spec: evidence-kit/SPEC.md §Layout and configuration — the declared roster, whose `*` names
// are prefix families: a hardcoded top-level flag has no row to declare them on, so the knob-file derivation
// could not see one of them, which is the forced-family test.
pub const KNOBS: &[&str] = &[
    "EVIDENCE_KIT_SUITES",
    "EVIDENCE_KIT_RUN_*",
    "EVIDENCE_KIT_PARSER",
    "EVIDENCE_KIT_PARSER_*",
    "EVIDENCE_KIT_BASELINE_FILE",
    "EVIDENCE_KIT_MANIFEST_FILE",
    "EVIDENCE_KIT_SKIP_FILE",
    "EVIDENCE_KIT_QUEUE_FILE",
    "EVIDENCE_KIT_TMP_DIR",
    "EVIDENCE_KIT_LOCK_FILE",
    "EVIDENCE_KIT_RUN_ID",
    "EVIDENCE_KIT_PRE_HOOK",
    "EVIDENCE_KIT_STATEMENT_FILE",
    "EVIDENCE_KIT_STATEMENT_WRITE_CMD",
    "EVIDENCE_KIT_TREE_UNTRACKED",
    "EVIDENCE_KIT_REUSE_SUITES",
    "EVIDENCE_KIT_REUSE_IGNORE",
    "EVIDENCE_KIT_REUSE_REACH_*",
    "EVIDENCE_KIT_REUSE_MAX_AGE_DAYS",
    "EVIDENCE_KIT_PARALLEL_SUITES",
    "EVIDENCE_KIT_JOBS",
    "EVIDENCE_KIT_STATE_FILE",
    "EVIDENCE_KIT_CONTROLS",
    "EVIDENCE_KIT_CONTROL_*",
    "EVIDENCE_KIT_TIME_BUDGET_*",
    "EVIDENCE_KIT_FLAKE_RUNS_*",
    "EVIDENCE_KIT_HYGIENE_ACTION",
    "EVIDENCE_KIT_MUTATION_CMD",
    "EVIDENCE_KIT_MUTATION_TIMEOUT",
    "GATE_SDK_KIT_DIRS",
];

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the non-zero exits kept apart by carrying the
// code with the message: a guard's 2 or 3 is a start-time verdict about the request or the world,
// the 1 is a result, and a refusal shape holding only text would have to guess which it was.
pub(crate) struct Refusal {
    pub(crate) code: i32,
    pub(crate) message: String,
}

pub(crate) fn guard(message: String) -> Refusal {
    Refusal { code: exit::REFUSED, message }
}

pub(crate) fn unreadable(message: String) -> Refusal {
    Refusal { code: exit::INPUT, message }
}

pub(crate) fn failed(message: String) -> Refusal {
    Refusal { code: exit::TOOL, message }
}

impl From<Fault> for Refusal {
    fn from(f: Fault) -> Self {
        Refusal { code: f.status(), message: f.message }
    }
}

pub fn run(args: &[String]) -> i32 {
    match dispatch(args) {
        Ok(code) => code,
        Err(r) => {
            eprintln!("run-validate: {}", r.message);
            r.code
        }
    }
}

struct Cfg {
    suites: Vec<String>,
    run_family: Vec<(String, String)>,
    parser: String,
    parser_family: Vec<(String, String)>,
    baseline: String,
    manifest: String,
    skip: String,
    queue: String,
    tmpdir: String,
    lock: String,
    run_id: String,
    pre_hook: String,
    statement: String,
    write_cmd: Vec<String>,
    untracked: String,
    reuse: Vec<String>,
    reuse_ignore: Vec<String>,
    reach_family: Vec<(String, String)>,
    reuse_max_age: i64,
    parallel: Vec<String>,
    jobs: usize,
    state: String,
    controls: Vec<String>,
    control_family: Vec<(String, String)>,
    budget_family: Vec<(String, String)>,
    flake_family: Vec<(String, String)>,
    action: String,
    mutation: Vec<String>,
    mutation_secs: u64,
}

fn config() -> Result<Cfg, Refusal> {
    let scalar = |k: &str| walk::knob_scalar(k).map_err(guard);
    Ok(Cfg {
        suites: walk::knob_array("EVIDENCE_KIT_SUITES").map_err(guard)?,
        run_family: walk::knob_prefix("EVIDENCE_KIT_RUN_").map_err(guard)?,
        parser: scalar("EVIDENCE_KIT_PARSER")?,
        parser_family: walk::knob_prefix("EVIDENCE_KIT_PARSER_").map_err(guard)?,
        baseline: scalar("EVIDENCE_KIT_BASELINE_FILE")?,
        manifest: scalar("EVIDENCE_KIT_MANIFEST_FILE")?,
        skip: scalar("EVIDENCE_KIT_SKIP_FILE")?,
        queue: scalar("EVIDENCE_KIT_QUEUE_FILE")?,
        tmpdir: scalar("EVIDENCE_KIT_TMP_DIR")?,
        lock: scalar("EVIDENCE_KIT_LOCK_FILE")?,
        run_id: scalar("EVIDENCE_KIT_RUN_ID")?,
        pre_hook: scalar("EVIDENCE_KIT_PRE_HOOK")?,
        statement: scalar("EVIDENCE_KIT_STATEMENT_FILE")?,
        write_cmd: walk::knob_array("EVIDENCE_KIT_STATEMENT_WRITE_CMD").map_err(guard)?,
        untracked: scalar("EVIDENCE_KIT_TREE_UNTRACKED")?,
        reuse: walk::knob_array("EVIDENCE_KIT_REUSE_SUITES").map_err(guard)?,
        reuse_ignore: walk::knob_array("EVIDENCE_KIT_REUSE_IGNORE").map_err(guard)?,
        reach_family: walk::knob_prefix(REACH_PREFIX).map_err(guard)?,
        reuse_max_age: {
            let v = scalar("EVIDENCE_KIT_REUSE_MAX_AGE_DAYS")?;
            crate::knobs::evidence_kit::non_negative_integer(&v).map(i64::from).ok_or_else(|| {
                guard(format!("EVIDENCE_KIT_REUSE_MAX_AGE_DAYS '{}' is not a non-negative decimal integer", v))
            })?
        },
        parallel: walk::knob_array("EVIDENCE_KIT_PARALLEL_SUITES").map_err(guard)?,
        jobs: {
            let v = scalar("EVIDENCE_KIT_JOBS")?;
            crate::knobs::gate_sdk::positive_of::<usize>(&v)
                .ok_or_else(|| guard(format!("EVIDENCE_KIT_JOBS '{}' is not a positive decimal integer", v)))?
        },
        state: scalar("EVIDENCE_KIT_STATE_FILE")?,
        controls: walk::knob_array("EVIDENCE_KIT_CONTROLS").map_err(guard)?,
        control_family: walk::knob_prefix(evidence::CONTROL_PREFIX).map_err(guard)?,
        budget_family: walk::knob_prefix(crate::knobs::evidence_kit::BUDGET_PREFIX).map_err(guard)?,
        flake_family: walk::knob_prefix(crate::knobs::evidence_kit::FLAKE_PREFIX).map_err(guard)?,
        action: scalar("EVIDENCE_KIT_HYGIENE_ACTION")?,
        mutation: walk::knob_array("EVIDENCE_KIT_MUTATION_CMD").map_err(guard)?,
        mutation_secs: {
            let v = scalar("EVIDENCE_KIT_MUTATION_TIMEOUT")?;
            crate::knobs::gate_sdk::positive_of::<u64>(&v)
                .ok_or_else(|| guard(format!("EVIDENCE_KIT_MUTATION_TIMEOUT '{}' is not a positive decimal integer", v)))?
        },
    })
}

// spec: evidence-kit/SPEC.md §Evidence manifest — the guard reads the header before the claim: a v1
// header is the fold's to rewrite, a v2 one is kept, and any other refuses with nothing run
pub(crate) fn manifest_guard(manifest: &str) -> Result<(), Refusal> {
    if !Path::new(manifest).is_file() {
        return Err(guard(format!(
            "manifest not found: {} (seed it with a '# contract: {}' header)",
            manifest,
            evidence::MANIFEST_CONTRACT
        )));
    }
    let text = std::fs::read(manifest)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| unreadable(format!("cannot read {}: {}", manifest, e)))?;
    match evidence::manifest_header(&text) {
        evidence::Header::V2 | evidence::Header::V1 => super::rewrite::writable(manifest)
            .map_err(|e| failed(format!("cannot write manifest {} (EVIDENCE_KIT_MANIFEST_FILE): {} — nothing run, nothing written", manifest, e))),
        evidence::Header::Unknown(found) => Err(unreadable(format!(
            "manifest {} {} — want '# contract: {}' (a legacy '# contract: {}' is rewritten at the fold); \
             nothing run, nothing written",
            manifest,
            if text.is_empty() {
                "is empty, with no header".to_string()
            } else {
                format!("opens with '{}', a header naming no major this writer knows", found)
            },
            evidence::MANIFEST_CONTRACT,
            evidence::MANIFEST_CONTRACT_V1
        ))),
    }
}

// spec: evidence-kit/SPEC.md §Evidence manifest — `commit=` and `tree=` for the suite about to run,
// `-` for both on an unborn branch; a worktree git could not read refuses rather than guessing
fn head_state(cfg: &Cfg) -> Result<(String, String), String> {
    let Some(commit) = crate::provenance::head() else {
        return Ok(("-".to_string(), "-".to_string()));
    };
    let clean = if cfg.untracked == "count" {
        counted_clean(&cfg.tmpdir, &cfg.statement)
    } else {
        crate::provenance::worktree_clean()
    };
    let tree = match clean {
        Some(true) => "clean",
        Some(false) => "modified",
        None => return Err("cannot read the worktree state (git status) — nothing recorded".to_string()),
    };
    Ok((commit, tree.to_string()))
}

// spec: evidence-kit/SPEC.md §Evidence manifest — the `count` read: every change and every untracked
// path the ignore rules leave, but the run's own writes, read against git's root-relative paths
fn counted_clean(tmpdir: &str, statement: &str) -> Option<bool> {
    let (here, top) = (walk::cwd().ok()?, walk::toplevel().ok()?);
    let fields = crate::listing::names(None, &["status", "--porcelain", "-z", "--untracked-files=all"]).ok()?;
    let tmp = walk::physical_against(&here, tmpdir);
    let stmt = (!statement.is_empty()).then(|| walk::physical_against(&here, statement));
    let mut fields = fields.into_iter();
    while let Some(entry) = fields.next() {
        let (code, path) = (entry.get(..2).unwrap_or(""), entry.get(3..).unwrap_or(""));
        if code.contains(['R', 'C']) {
            fields.next();
        }
        if code != "??" || !own_write(&entry_path(&top, path), &tmp, stmt.as_deref()) {
            return Some(false);
        }
    }
    Some(true)
}

// spec: evidence-kit/SPEC.md §Evidence manifest — the exemption is a directory-entry test: the parent
// resolves physically and the leaf stays as git names it, so a link is judged where it sits
fn entry_path(top: &str, path: &str) -> String {
    let path = path.trim_end_matches('/');
    let (parent, leaf) = path.rsplit_once('/').unwrap_or(("", path));
    let parent = if parent.is_empty() { walk::physical_against(top, ".") } else { walk::physical_against(top, parent) };
    format!("{}/{}", parent.trim_end_matches(['/', '\\']), leaf)
}

// spec: evidence-kit/SPEC.md §Evidence manifest — a path under the tmp dir, or the Statement's own,
// is the run's write, so counting it would dirty the tree the next run reads
fn own_write(path: &str, tmpdir: &str, statement: Option<&str>) -> bool {
    walk::under(tmpdir, path) || statement.is_some_and(|s| walk::at_or_under(s, path))
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the reuse read's inputs fixed for the run;
// `dir` is the directory the run's `.` and the ignored pathspecs read against, `floor` the
// earliest validate stamp's date assertion (A) reads, empty where the cursor yields none
struct Reuse<'a> {
    dir: &'a str,
    key: &'a str,
    today: &'a str,
    max_age: i64,
    floor: &'a str,
    ignore: &'a [String],
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the date condition: no later than the run's
// date, within the window, and not before the floor; an unreadable day is a condition unmet
fn in_window(r: &Reuse, date: &str) -> bool {
    use crate::emit::kpi::civil_days;
    let (Some(d), Some(t)) = (civil_days(date), civil_days(r.today)) else {
        return false;
    };
    let floor_ok = r.floor.is_empty() || civil_days(r.floor).is_some_and(|f| d >= f);
    d <= t && t - d <= r.max_age && floor_ok
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a suite a control names, or one carrying a budget
// or flake member: never reused, its control or readings wanting a run of its own, and never beside
// another suite
fn alone(controls: &[evidence::Control], hygiene: &[&str], suite: &str) -> bool {
    controls.iter().any(|c| c.suite == suite) || hygiene.contains(&suite)
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — only a suite the consumer names is asked
fn asked(reuse: &[String], controls: &[evidence::Control], hygiene: &[&str], suite: &str) -> bool {
    reuse.iter().any(|s| s == suite) && !alone(controls, hygiene, suite)
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: the roster cut into groups,
// neighbours that `named` holds and `lone` does not joining where more than one job is asked for. A
// repeated name opens a group of its own, since the two runs would share one log
fn groups<'a>(suites: &'a [String], named: &[String], lone: impl Fn(&str) -> bool, jobs: usize) -> Vec<Vec<&'a str>> {
    let mut out: Vec<Vec<&str>> = Vec::new();
    let mut open = false;
    for suite in suites {
        let joins = jobs > 1 && named.contains(suite) && !lone(suite);
        match out.last_mut() {
            Some(last) if open && joins && !last.contains(&suite.as_str()) => last.push(suite),
            _ => out.push(vec![suite]),
        }
        open = joins;
    }
    out
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the suites carrying a budget or flake member
fn hygiene_suites(cfg: &Cfg) -> Vec<&str> {
    cfg.suites
        .iter()
        .filter(|s| {
            walk::knob_in_family(&cfg.budget_family, s).is_some() || walk::knob_in_family(&cfg.flake_family, s).is_some()
        })
        .map(String::as_str)
        .collect()
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the time budget: each scenario over it, or the
// no-timing reading where no line carries a time
fn budget_readings(suite: &str, budget: &str, lines: &[String]) -> Vec<String> {
    let limit: f64 = budget.parse().unwrap_or(f64::INFINITY);
    let timed: Vec<(&str, &str)> = lines
        .iter()
        .filter_map(|l| Some((evidence::scenario_status(l)?.0, evidence::line_time(l)?)))
        .collect();
    if timed.is_empty() {
        return vec![format!("run-validate: {} no timing under {}{}", suite, crate::knobs::evidence_kit::BUDGET_PREFIX, suite)];
    }
    timed
        .into_iter()
        .filter(|(_, t)| t.parse::<f64>().is_ok_and(|t| t > limit))
        .map(|(sc, t)| format!("run-validate: {} {} over budget: {}s > {}s", suite, sc, t, budget))
        .collect()
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a re-run's log and parse beside its suite's
fn rerun_paths(tmpdir: &str, suite: &str, k: u32) -> (String, String) {
    let stem = format!("{}/validate-{}.rerun-{}", tmpdir, suite, k);
    (format!("{}.log", stem), format!("{}.parsed", stem))
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the pathspecs the reuse read reads for a suite:
// its reach member's words, else `.`; a member no read can take as a reach, or one naming a path git
// tracks none of, reads as the whole tree with its reason, never as a narrower reach
fn reach_of(r: &Reuse, member: Option<&str>) -> Result<(Vec<String>, Option<&'static str>), String> {
    let whole = vec![".".to_string()];
    let Some(member) = member else {
        return Ok((whole, None));
    };
    let Some(words) = crate::knobs::evidence_kit::reach_words(member) else {
        return Ok((whole, Some("holds no plain tree-relative pathspec")));
    };
    let mut argv = vec!["-C", r.dir, "ls-files", "--error-unmatch", "--"];
    argv.extend(words.iter().map(String::as_str));
    if proc::run(&programs::GIT, &argv)?.code() != Some(0) {
        return Ok((whole, Some("names a path git tracks none of")));
    }
    Ok((words, None))
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the reuse read: the short commit of the suite's
// line where every condition holds over its reach, `None` where one fails and the suite runs; a git
// that could not start is the run's exit 3, and a git answering non-zero is a condition unmet
fn reused(r: &Reuse, manifest_text: &str, suite: &str, cmd: &str, reach: &[String]) -> Result<Option<String>, String> {
    let mut grammar = Vec::new();
    let line = evidence::data_lines(manifest_text).into_iter().rev().find_map(|l| {
        crate::gates::evidence_manifest::suite_line(l, true, &mut grammar).filter(|f| f[0] == r.key && f[1] == suite)
    });
    let Some(f) = line else {
        return Ok(None);
    };
    let commit = f[8].strip_prefix("commit=").unwrap_or("");
    let judged = f[6] == "verdict=clean"
        && f[9] == "tree=clean"
        && f[10].strip_prefix("cmd=") == Some(cmd)
        && in_window(r, &f[7])
        && crate::provenance::object_id(commit);
    if !judged {
        return Ok(None);
    }
    let git = |args: &[&str]| {
        let mut argv = vec!["-C", r.dir];
        argv.extend_from_slice(args);
        proc::run(&programs::GIT, &argv)
    };
    if git(&["merge-base", "--is-ancestor", commit, "HEAD"])?.code() != Some(0) {
        return Ok(None);
    }
    let excludes: Vec<String> = r.ignore.iter().map(|p| format!(":(exclude){}", p)).collect();
    let mut diff = vec!["diff", "--quiet", "--no-ext-diff", commit, "HEAD", "--"];
    diff.extend(reach.iter().map(String::as_str));
    diff.extend(excludes.iter().map(String::as_str));
    if git(&diff)?.code() != Some(0) {
        return Ok(None);
    }
    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — the whole-tree read stays the whole worktree's,
    // since `.` would narrow it to a run started below the toplevel
    let mut clean = vec!["status", "--porcelain", "-z", "--untracked-files=no"];
    if reach != ["."] {
        clean.push("--");
        clean.extend(reach.iter().map(String::as_str));
    }
    let status = git(&clean)?;
    if !status.stdout().is_some_and(<[u8]>::is_empty) {
        return Ok(None);
    }
    Ok(Some(commit[..7].to_string()))
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the whole input arrives as knobs, so the
// member takes no argument and any word is refused before the lock is claimed: a `--help` read as
// nothing would start a full producer run.
fn dispatch(args: &[String]) -> Result<i32, Refusal> {
    if let Some(a) = args.first() {
        return Err(guard(format!(
            "takes no arguments (got: {}) — usage: --run-validate   (it takes no argument)",
            a
        )));
    }
    let cfg = config()?;

    if cfg.suites.is_empty() {
        return Err(guard(
            "no suites configured (EVIDENCE_KIT_SUITES) — nothing to run".to_string(),
        ));
    }
    let (controls, malformed) = evidence::controls(&cfg.controls, &cfg.control_family, &cfg.suites);
    if !malformed.is_empty() {
        return Err(guard(format!("{} — nothing run, nothing written", malformed.join("; "))));
    }
    let queue_text = std::fs::read(&cfg.queue)
        .ok()
        .map(|b| String::from_utf8_lossy(&b).into_owned());
    let Some(key) = evidence::run_key(queue_text.as_deref(), &cfg.run_id) else {
        return Err(guard(format!(
            "no evidence-line key — name the iteration in {} or set EVIDENCE_KIT_RUN_ID",
            cfg.queue
        )));
    };
    manifest_guard(&cfg.manifest)?;
    // spec: evidence-kit/SPEC.md §Test controls — the mutation command's since commit is read before
    // the claim, so a set command with none refuses with nothing run
    let since = if cfg.mutation.is_empty() {
        None
    } else {
        match crate::gates::test_control::since_commit(&cfg.state) {
            Ok(Some((commit, _))) => Some(commit),
            Ok(None) => {
                return Err(guard(
                    "EVIDENCE_KIT_MUTATION_CMD is set but there is no since commit: the state file carries no \
                     iteration start and EVIDENCE_KIT_CONTROL_SINCE is empty — set EVIDENCE_KIT_CONTROL_SINCE \
                     (nothing run, nothing written)"
                        .to_string(),
                ))
            }
            Err(f) => return Err(guard(format!("the mutation run's since commit: {}", f.message))),
        }
    };

    std::fs::create_dir_all(&cfg.tmpdir)
        .map_err(|e| failed(format!("cannot create {}: {}", cfg.tmpdir, e)))?;
    let today = date_today().map_err(failed)?;

    let mut claimed = claim(&cfg.tmpdir, &cfg.lock, &key)?;

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — the Statement's subject and provenance are
    // read once, after the claim; an unborn branch has no subject, so it writes none
    let attest = if !renders(&cfg.statement, &cfg.write_cmd) {
        None
    } else {
        let provenance = crate::provenance::collect(&walk::kit_roots().unwrap_or_default(), None);
        match provenance.commit.clone() {
            Some(subject) => Some((subject, provenance.block())),
            None => {
                eprintln!("run-validate: HEAD names no commit (an unborn branch) — no Statement written or stored");
                None
            }
        }
    };

    // spec: evidence-kit/SPEC.md §Evidence manifest — the batch joins the claim's own destructor, so
    // a run that dies between the last suite and the fold leaves no orphan under the scratch dir.
    let batch = format!(
        "{}/validate-evidence-batch.{}",
        cfg.tmpdir,
        std::process::id()
    );
    std::fs::write(&batch, b"")
        .map_err(|e| failed(format!("cannot create the batch file {}: {}", batch, e)))?;
    claimed.batch = Some(batch.clone());

    let baseline_text = read_or_empty(&cfg.baseline);
    let skip_text = if !cfg.skip.is_empty() && Path::new(&cfg.skip).is_file() {
        read_or_empty(&cfg.skip)
    } else {
        String::new()
    };
    let manifest_text = read_or_empty(&cfg.manifest);
    let here = walk::cwd().map_err(failed)?;
    let floor = queue_text
        .as_deref()
        .and_then(evidence::queue_iteration)
        .and_then(|iter| evidence::earliest_validate(&read_or_empty(&cfg.state), &iter))
        .unwrap_or_default();
    let reuse = Reuse { dir: &here, key: &key, today: &today, max_age: cfg.reuse_max_age, floor: &floor, ignore: &cfg.reuse_ignore };
    let hygiene = hygiene_suites(&cfg);
    let mut planned = groups(&cfg.suites, &cfg.parallel, |s| alone(&controls, &hygiene, s), cfg.jobs);
    if !cfg.pre_hook.is_empty() && planned.iter().any(|g| g.len() > 1) {
        eprintln!("run-validate: EVIDENCE_KIT_PRE_HOOK is set — every suite runs alone");
        planned = groups(&cfg.suites, &[], |_| true, 1);
    }
    let mut spine = Spine {
        cfg: &cfg,
        key: &key,
        today: &today,
        controls: &controls,
        hygiene: &hygiene,
        reuse,
        manifest_text: &manifest_text,
        baseline_text: &baseline_text,
        skip_text: &skip_text,
        subject: attest.as_ref().map(|(subject, _)| subject.as_str()),
        batch: &batch,
        overall: 0,
        readings: 0,
        rows: Vec::new(),
        control_lines: Vec::new(),
    };
    for group in &planned {
        spine.group(group)?;
    }
    let Spine { mut overall, readings, rows, control_lines, .. } = spine;

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — under `fail` a hygiene reading is the run's
    // verdict as a control witnessing no red is; under `report` it only prints
    if readings > 0 && cfg.action == "fail" {
        println!("run-validate: {} hygiene reading(s) under EVIDENCE_KIT_HYGIENE_ACTION=fail", readings);
        overall = 1;
    }

    let mutation = match &since {
        None => None,
        Some(since) => {
            let (line, code) = mutation_run(&cfg, &key, &today, since)?;
            overall = overall.max(code);
            Some(line)
        }
    };

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — a run whose every suite was reused ran
    // no suite: no Statement, and no fold but the mutation line's, so without one the manifest stays
    // byte for byte as it was
    if rows.is_empty() {
        match &mutation {
            None => eprintln!("run-validate: every suite reused — nothing ran, no Statement written or stored"),
            Some(m) => {
                eprintln!("run-validate: every suite reused — no suite ran, no Statement written or stored; the mutation line folds alone");
                fold(&cfg.manifest, &key, &[], &[], Some(m)).map_err(failed)?;
            }
        }
        return Ok(overall);
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — staged before the fold so a staging failure
    // writes nothing; the manifest publishes first and the Statement second, each by rename
    let staged = match &attest {
        None => None,
        Some((subject, block)) => {
            let target = Path::new(&cfg.statement);
            let parent = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
            if !cfg.statement.is_empty() && !parent.is_dir() {
                return Err(guard(format!(
                    "the Statement's directory {} does not exist — nothing recorded",
                    parent.display()
                )));
            }
            let body = evidence::statement(&key, subject, block.clone(), &rows) + "\n";
            let staged = stage_in(&cfg.tmpdir, "validate-statement", body.as_bytes())
                .map_err(|e| failed(format!("cannot stage the Statement: {} — nothing recorded", e)))?;
            claimed.statement = Some(staged.clone());
            Some(Staged { path: staged, body: body.into_bytes(), subject: subject.clone() })
        }
    };
    fold(&cfg.manifest, &key, &rows, &control_lines, mutation.as_ref()).map_err(failed)?;
    if let Some(staged) = staged {
        publish(&staged, &cfg.manifest, &cfg.statement, &cfg.write_cmd).map_err(failed)?;
    }
    Ok(overall)
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a suite about to run: its command, its effective
// parser and its log
struct Job {
    suite: String,
    cmd: String,
    parser: String,
    log: String,
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the reuse read's answer for one suite: the line a
// reused one prints, or the run it owes
enum Turn {
    Reused(String),
    Runs(Job),
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a suite that ran, parsed and diffed, with nothing
// of it printed or batched yet
struct Judged {
    row: evidence::SuiteLine,
    lines: Vec<String>,
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a pooled suite's end, held until its roster place:
// its non-zero exit's line and what it was judged
struct Ended {
    note: Option<String>,
    judged: Result<Judged, Refusal>,
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — what one run holds fixed, and what its suites add
struct Spine<'a> {
    cfg: &'a Cfg,
    key: &'a str,
    today: &'a str,
    controls: &'a [evidence::Control],
    hygiene: &'a [&'a str],
    reuse: Reuse<'a>,
    manifest_text: &'a str,
    baseline_text: &'a str,
    skip_text: &'a str,
    subject: Option<&'a str>,
    batch: &'a str,
    overall: i32,
    readings: usize,
    rows: Vec<evidence::SuiteLine>,
    control_lines: Vec<evidence::ControlLine>,
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the seconds a run's program has to stop its own work
// after an interrupt, above what a battery inside one gives its members (gate-sdk/SPEC.md §run-gates)
const RUN_STOP: proc::Stop = proc::Stop { grace: crate::runner::STALL_GRACE + 5 };

impl Spine<'_> {
    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: every member's reuse read
    // comes before the first start, so a group is the suites to run, and one left with a single suite
    // runs it alone
    fn group(&mut self, suites: &[&str]) -> Result<(), Refusal> {
        let turns = suites.iter().map(|s| self.turn(s)).collect::<Result<Vec<Turn>, Refusal>>()?;
        if turns.iter().filter(|t| matches!(t, Turn::Runs(_))).count() > 1 {
            return self.together(&turns);
        }
        for turn in &turns {
            match turn {
                Turn::Reused(line) => println!("{}", line),
                Turn::Runs(job) => self.by_itself(job)?,
            }
        }
        Ok(())
    }

    fn turn(&self, suite: &str) -> Result<Turn, Refusal> {
        let cfg = self.cfg;
        let cmd = evidence::suite_cmd(&cfg.run_family, suite);
        if cmd.trim().is_empty() {
            return Err(guard(format!(
                "suite '{}' has no EVIDENCE_KIT_RUN_{} command configured",
                suite, suite
            )));
        }
        let parser = evidence::parser_for(&cfg.parser_family, suite, &cfg.parser);

        // spec: evidence-kit/SPEC.md §bin/run-validate.sh — asked before the pre-hook, so a reused
        // suite runs nothing and adds no line
        if asked(&cfg.reuse, self.controls, self.hygiene, suite) {
            let digest = evidence::command_digest(&cmd, &parser);
            let member = walk::knob_in_family(&cfg.reach_family, suite);
            let (reach, widened) = reach_of(&self.reuse, member.as_deref()).map_err(failed)?;
            if let Some(why) = widened {
                eprintln!("run-validate: {}{} {} — {} is read over the whole tree", REACH_PREFIX, suite, why, suite);
            }
            if let Some(short) = reused(&self.reuse, self.manifest_text, suite, &digest, &reach).map_err(failed)? {
                let over = if member.is_some() && widened.is_none() { format!(" over {}{}", REACH_PREFIX, suite) } else { String::new() };
                return Ok(Turn::Reused(format!(
                    "run-validate: {} reused — clean at {}, content equal{} outside EVIDENCE_KIT_REUSE_IGNORE",
                    suite, short, over
                )));
            }
        }
        let log = format!("{}/validate-{}.log", cfg.tmpdir, suite);
        Ok(Turn::Runs(Job { suite: suite.to_string(), cmd, parser, log }))
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — a Statement never attests a suite at a
    // commit other than its subject, so a pre-hook that moved `HEAD` refuses the whole run
    fn opening(&self, job: &Job, mover: &str) -> Result<(String, String), Refusal> {
        let (commit, tree) = head_state(self.cfg).map_err(failed)?;
        match self.subject {
            Some(subject) if commit != subject => Err(guard(format!(
                "suite '{}' would run at {} but the Statement's subject is {} — {} moved HEAD; \
                 aborting (nothing folded, no Statement)",
                job.suite, commit, subject, mover
            ))),
            _ => Ok((commit, tree)),
        }
    }

    fn judged(&self, job: &Job, status: i32, commit: String, tree: String) -> Result<Judged, Refusal> {
        let suite = &job.suite;
        let lines = evidence::parse(suite, Path::new(&job.log), status, &job.parser, Some(RUN_STOP)).map_err(unreadable)?;
        let parsed = format!("{}/validate-{}.parsed", self.cfg.tmpdir, suite);
        write_lines(&parsed, &lines).map_err(failed)?;
        if lines.is_empty() {
            return Err(Refusal {
                code: 1,
                message: format!(
                    "parser '{}' produced no result for suite '{}' (log: {}) — a run failure, not an empty diff",
                    job.parser, suite, job.log
                ),
            });
        }

        let count = |want: &str| lines.iter().filter(|l| evidence::scenario_status(l).is_some_and(|(_, st)| st == want)).count() as u64;
        let observed = lines.join("\n") + "\n";
        let new_failure = evidence::diff(self.baseline_text, suite, &observed, self.skip_text).new_failure;
        let row = evidence::SuiteLine {
            key: self.key.to_string(),
            suite: suite.clone(),
            log: crate::sha256::file_hex(Path::new(&job.log)).map_err(unreadable)?,
            counts: (count("pass"), count("fail"), count("ignore")),
            verdict: if new_failure { NEW_FAILURES } else { "clean" }.to_string(),
            date: self.today.to_string(),
            commit,
            tree,
            cmd: evidence::command_digest(&job.cmd, &job.parser),
            origin: "local".to_string(),
        };
        Ok(Judged { row, lines })
    }

    fn record(&mut self, row: &evidence::SuiteLine) -> Result<(), Refusal> {
        append_line(self.batch, &row.render()).map_err(failed)?;
        let (npass, nfail, nignore) = row.counts;
        println!(
            "run-validate: {} -> {} (pass={} fail={} ignore={})",
            row.suite, row.verdict, npass, nfail, nignore
        );
        if row.verdict == NEW_FAILURES {
            self.overall = 1;
        }
        Ok(())
    }

    fn by_itself(&mut self, job: &Job) -> Result<(), Refusal> {
        let cfg = self.cfg;
        // spec: evidence-kit/SPEC.md §bin/run-validate.sh — a failing pre-hook aborts the run at
        // exit 3, a run that could not start, with no evidence appended, and that ordering is the contract: it is what
        // keeps a refused run from writing a line.
        if !cfg.pre_hook.is_empty() {
            let status = spawn("EVIDENCE_KIT_PRE_HOOK", &cfg.pre_hook, Some(&job.suite), &[], &proc::Sink::Inherit)
                .map_err(failed)?;
            if status != 0 {
                return Err(failed(format!(
                    "pre-hook failed for suite '{}' — aborting (no evidence appended)",
                    job.suite
                )));
            }
        }
        let (commit, tree) = self.opening(job, "its pre-hook")?;
        let status = spawn("EVIDENCE_KIT_RUN_*", &job.cmd, None, &[], &proc::Sink::File(job.log.clone().into()))
            .map_err(failed)?;
        if status != 0 {
            eprintln!("{}", exited(job, status));
        }
        let Judged { row, lines } = self.judged(job, status, commit, tree)?;
        self.record(&row)?;
        self.hygiene_readings(job, &lines)?;
        self.witness_controls(job, &row)?;
        self.rows.push(row);
        Ok(())
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: suites start in roster order
    // as places free, and each is judged as it ends and recorded at its roster place. An error that ends
    // the run starts nothing further and waits for what runs, and the first in roster order is the run's
    fn together(&mut self, turns: &[Turn]) -> Result<(), Refusal> {
        let jobs: Vec<(usize, &Job)> = turns
            .iter()
            .enumerate()
            .filter_map(|(at, t)| match t {
                Turn::Runs(job) => Some((at, job)),
                Turn::Reused(_) => None,
            })
            .collect();
        let names: Vec<&str> = jobs.iter().map(|(_, j)| j.suite.as_str()).collect();
        println!("run-validate: {} run side by side, at most {} at once", names.join(", "), self.cfg.jobs);

        let mut pool = proc::Pool::new(RUN_STOP.grace);
        let mut opened: Vec<Option<(String, String)>> = turns.iter().map(|_| None).collect();
        let mut ended: Vec<Option<Ended>> = turns.iter().map(|_| None).collect();
        let mut waiting = jobs.iter();
        let (mut shown, mut broken, mut fault) = (0, false, None);
        loop {
            while !broken && pool.running() < self.cfg.jobs {
                let Some((at, job)) = waiting.next() else { break };
                let begun = self
                    .opening(job, "a suite before it")
                    .and_then(|state| start(&mut pool, *at, job).map_err(failed).map(|()| state));
                match begun {
                    Ok(state) => opened[*at] = Some(state),
                    Err(r) => {
                        broken = true;
                        ended[*at] = Some(Ended { note: None, judged: Err(r) });
                    }
                }
            }
            if !broken {
                if let Err(r) = self.show(turns, &mut ended, &mut shown) {
                    (broken, fault) = (true, Some(r));
                }
            }
            let Some((at, status)) = pool.next() else {
                return match fault {
                    Some(r) => Err(r),
                    None => self.show(turns, &mut ended, &mut shown),
                };
            };
            let done = self.closing(&turns[at], opened[at].take(), status);
            broken |= done.judged.is_err();
            ended[at] = Some(done);
        }
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — the second tree read, taken once the suite has
    // ended: two reads that differ in commit, or either one modified, leave no claim to a clean tree
    fn closing(&self, turn: &Turn, opened: Option<(String, String)>, status: Result<i32, String>) -> Ended {
        let (Turn::Runs(job), Some((commit, tree))) = (turn, opened) else {
            return Ended { note: None, judged: Err(failed("a suite ended that never started".to_string())) };
        };
        let status = match status {
            Ok(status) => status,
            Err(e) => return Ended { note: None, judged: Err(failed(e)) },
        };
        let note = (status != 0).then(|| exited(job, status));
        let judged = head_state(self.cfg).map_err(failed).and_then(|(after, last)| {
            let tree = if after != commit || last == MODIFIED { MODIFIED.to_string() } else { tree };
            self.judged(job, status, commit, tree)
        });
        Ended { note, judged }
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — every line stands in roster order: each turn
    // whose result is held is printed and batched, up to the first still running
    fn show(&mut self, turns: &[Turn], ended: &mut [Option<Ended>], shown: &mut usize) -> Result<(), Refusal> {
        while *shown < turns.len() {
            match &turns[*shown] {
                Turn::Reused(line) => println!("{}", line),
                Turn::Runs(_) => {
                    let Some(done) = ended[*shown].take() else { return Ok(()) };
                    if let Some(note) = done.note {
                        eprintln!("{}", note);
                    }
                    let row = done.judged?.row;
                    self.record(&row)?;
                    self.rows.push(row);
                }
            }
            *shown += 1;
        }
        Ok(())
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — the hygiene readings observe and never
    // decide: the budget reads the first run's times, and each re-run is spawned as a control is,
    // its statuses read beside the first run's and never folded into the suite's line
    fn hygiene_readings(&mut self, job: &Job, lines: &[String]) -> Result<(), Refusal> {
        let suite = &job.suite;
        let mut found: Vec<String> = Vec::new();
        if let Some(budget) = walk::knob_in_family(&self.cfg.budget_family, suite) {
            found.extend(budget_readings(suite, &budget, lines));
        }
        let reruns: u32 = walk::knob_in_family(&self.cfg.flake_family, suite).and_then(|n| n.parse().ok()).unwrap_or(0);
        if reruns > 0 {
            let mut runs = vec![lines.to_vec()];
            for k in 1..=reruns {
                let (rlog, rparsed) = rerun_paths(&self.cfg.tmpdir, suite, k);
                let status = spawn("EVIDENCE_KIT_RUN_*", &job.cmd, None, &[], &proc::Sink::File(rlog.clone().into()))
                    .map_err(failed)?;
                let rlines = evidence::parse(suite, Path::new(&rlog), status, &job.parser, Some(RUN_STOP)).map_err(unreadable)?;
                write_lines(&rparsed, &rlines).map_err(failed)?;
                if rlines.is_empty() {
                    return Err(Refusal {
                        code: 1,
                        message: format!(
                            "parser '{}' produced no result for re-run {} of suite '{}' (log: {}) — a run failure, not an empty observation",
                            job.parser, k, suite, rlog
                        ),
                    });
                }
                runs.push(rlines);
            }
            for (sc, statuses) in evidence::flaky(&runs) {
                found.push(format!("run-validate: {} {} flaky: {}", suite, sc, statuses.join(",")));
            }
        }
        for r in &found {
            println!("{}", r);
        }
        self.readings += found.len();
        Ok(())
    }

    // spec: evidence-kit/SPEC.md §Test controls — each control re-spawns its suite's argv under
    // its assignments, on the tree the suite just ran on, so the pre-hook does not re-run
    fn witness_controls(&mut self, job: &Job, row: &evidence::SuiteLine) -> Result<(), Refusal> {
        let suite = &job.suite;
        for c in self.controls.iter().filter(|c| &c.suite == suite) {
            let (clog, cparsed) = control_paths(&self.cfg.tmpdir, suite, &c.name);
            let status = spawn("EVIDENCE_KIT_RUN_*", &job.cmd, None, &c.env, &proc::Sink::File(clog.clone().into()))
                .map_err(failed)?;
            let lines = evidence::parse(suite, Path::new(&clog), status, &job.parser, Some(RUN_STOP)).map_err(unreadable)?;
            write_lines(&cparsed, &lines).map_err(failed)?;
            if lines.is_empty() {
                return Err(Refusal {
                    code: 1,
                    message: format!(
                        "parser '{}' produced no result for control '{}' of suite '{}' (log: {}) — a run failure, not an empty witness",
                        job.parser, c.name, suite, clog
                    ),
                });
            }
            let witnessed = evidence::witness(&lines, &c.scenario);
            let line = evidence::ControlLine {
                key: self.key.to_string(),
                suite: suite.clone(),
                name: c.name.clone(),
                scenario: c.scenario.clone(),
                witnessed: witnessed.to_string(),
                date: self.today.to_string(),
                commit: row.commit.clone(),
                cmd: row.cmd.clone(),
                assign: evidence::assignments_digest(c),
            };
            append_line(self.batch, &line.render()).map_err(failed)?;
            if witnessed != "red" {
                self.overall = 1;
                println!(
                    "run-validate: control '{}' witnessed {} — {} {} did not fail under its assignments (log: {})",
                    c.name, witnessed, suite, c.scenario, clog
                );
            } else {
                println!("run-validate: control '{}' witnessed red", c.name);
            }
            self.control_lines.push(line);
        }
        Ok(())
    }
}

fn exited(job: &Job, status: i32) -> String {
    format!("run-validate: suite '{}' exited {} (log: {})", job.suite, status, job.log)
}

const NEW_FAILURES: &str = "new-failures";
const MODIFIED: &str = "modified";

struct Staged {
    path: String,
    body: Vec<u8>,
    subject: String,
}

// spec: evidence-kit/SPEC.md §Test controls — Surviving mutants: the command spawned once with the
// since commit appended under its bound, its stdout read as survivor lines and its stderr kept apart
// unread; the line is written in every case
fn mutation_run(cfg: &Cfg, key: &str, today: &str, since: &str) -> Result<(evidence::MutationLine, i32), Refusal> {
    let (commit, _) = head_state(cfg).map_err(failed)?;
    let log = format!("{}/validate-mutation.log", cfg.tmpdir);
    let err = format!("{}/validate-mutation.err", cfg.tmpdir);
    let program = programs::Program::consumer("EVIDENCE_KIT_MUTATION_CMD", cfg.mutation[0].as_str());
    let mut args: Vec<&str> = cfg.mutation[1..].iter().map(String::as_str).collect();
    args.push(since);
    let ended = proc::run_bounded_to_files(&program, &args, Path::new(&log), Path::new(&err), cfg.mutation_secs, proc::Stop { grace: 0 });
    let (outcome, code) = mutation_outcome(ended, || std::fs::read(&log), &log, &err, cfg.mutation_secs);
    let line = |outcome: &str, survivors: Option<usize>| evidence::MutationLine {
        key: key.to_string(),
        outcome: outcome.to_string(),
        survivors,
        date: today.to_string(),
        commit: commit.clone(),
        cmd: evidence::mutation_digest(&cfg.mutation),
    };
    Ok(match outcome {
        Err(cause) => {
            println!("run-validate: mutation run failed — {}", cause);
            (line("failed", None), code)
        }
        Ok(found) if found.is_empty() => {
            println!("run-validate: mutation -> clean (no surviving mutant since {})", since);
            (line("clean", Some(0)), code)
        }
        Ok(found) => {
            for s in &found {
                println!("missing control: {}", s);
            }
            println!("run-validate: mutation -> survivors ({} surviving mutant(s) since {})", found.len(), since);
            (line("survivors", Some(found.len())), code)
        }
    })
}

// spec: evidence-kit/SPEC.md §Test controls — the outcome: exit 3 for a command that never started,
// 1 for survivors and for every `failed` cause past the spawn, a log read error among them
fn mutation_outcome(
    ended: Result<proc::Waited, String>,
    read: impl FnOnce() -> std::io::Result<Vec<u8>>,
    log: &str,
    err: &str,
    secs: u64,
) -> (Result<Vec<String>, String>, i32) {
    let broke = |why: String| (Err(format!("EVIDENCE_KIT_MUTATION_CMD {} (log: {}, stderr: {})", why, log, err)), 1);
    match ended {
        Err(e) => (Err(format!("EVIDENCE_KIT_MUTATION_CMD could not be spawned: {}", e)), exit::TOOL),
        Ok(proc::Waited::TimedOut) => broke(format!("outlived its {}-second bound (EVIDENCE_KIT_MUTATION_TIMEOUT) and was killed", secs)),
        Ok(proc::Waited::Lost(why)) => broke(why),
        Ok(proc::Waited::Exited(status)) if status != 0 => broke(format!("exited {}", status)),
        Ok(proc::Waited::Exited(_)) => match read() {
            Err(e) => (Err(format!("EVIDENCE_KIT_MUTATION_CMD exited 0 but its log {} cannot be read: {}", log, e)), 1),
            Ok(bytes) => match survivors(&String::from_utf8_lossy(&bytes)) {
                Err(e) => broke(format!("printed {}", e)),
                Ok(found) => {
                    let n = found.len();
                    (Ok(found), i32::from(n > 0))
                }
            },
        },
    }
}

// spec: evidence-kit/SPEC.md §Test controls — every non-blank line one survivor; the first line the
// grammar does not parse is the failure, named with its number
fn survivors(text: &str) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for (i, l) in text.lines().enumerate() {
        if l.trim().is_empty() {
            continue;
        }
        if evidence::survivor(l).is_none() {
            return Err(format!("line {} the survivor grammar '<path>:<line>: <text>' does not parse: {}", i + 1, l));
        }
        found.push(l.to_string());
    }
    Ok(found)
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a Statement renders where either destination is set
fn renders(statement: &str, write_cmd: &[String]) -> bool {
    !statement.is_empty() || !write_cmd.is_empty()
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — after the manifest, the file by rename, then the
// store last, the one write that leaves the tree; a failure names each destination already published
fn publish(staged: &Staged, manifest: &str, statement: &str, write_cmd: &[String]) -> Result<(), String> {
    let mut published = vec![format!("the manifest {}", manifest)];
    if !statement.is_empty() {
        std::fs::rename(&staged.path, statement)
            .map_err(|e| format!("{} is published but the Statement {} is not: {}", published[0], statement, e))?;
        println!("run-validate: Statement written to {}", statement);
        published.push(format!("the Statement {}", statement));
    }
    let Some((head, rest)) = write_cmd.split_first() else {
        return Ok(());
    };
    let program = programs::Program::consumer("EVIDENCE_KIT_STATEMENT_WRITE_CMD", head.as_str());
    let mut args: Vec<&str> = rest.iter().map(String::as_str).collect();
    args.push(&staged.subject);
    let failed = |why: String| format!("{} — {} published, the store is not", why, published.join(" and "));
    let out = proc::run_streamed(&program, &args, &staged.body, proc::Stderr::Inherit).map_err(failed)?;
    if out.code() != 0 {
        return Err(failed(format!("EVIDENCE_KIT_STATEMENT_WRITE_CMD exited {}", out.code())));
    }
    println!("run-validate: Statement stored by EVIDENCE_KIT_STATEMENT_WRITE_CMD");
    Ok(())
}

// spec: evidence-kit/SPEC.md §Evidence manifest — the single fold, published by rename; a v1 file
// is rewritten at v2 with its v1 lines dropped, and a superseded suite's control lines go with it
pub(crate) fn fold(
    manifest: &str,
    key: &str,
    rows: &[evidence::SuiteLine],
    controls: &[evidence::ControlLine],
    mutation: Option<&evidence::MutationLine>,
) -> Result<(), String> {
    let mut superseded: Vec<&str> = rows.iter().map(|r| r.suite.as_str()).collect();
    if mutation.is_some() {
        superseded.push("-");
    }
    let text = read_or_empty(manifest);
    let legacy = match evidence::manifest_header(&text) {
        evidence::Header::V2 => false,
        evidence::Header::V1 => true,
        evidence::Header::Unknown(found) => {
            return Err(format!("manifest {} lost its header under the claim (found '{}')", manifest, found))
        }
    };
    let mut out = String::new();
    for (i, line) in text.lines().enumerate() {
        if legacy {
            if i == 0 {
                out.push_str(&format!("# contract: {}\n", evidence::MANIFEST_CONTRACT));
            } else if evidence::data_lines(line).is_empty() {
                out.push_str(line);
                out.push('\n');
            }
            continue;
        }
        let mut f = line.split_whitespace();
        let same_key = f.next() == Some(key);
        let covered = f.next().is_some_and(|s| superseded.contains(&s));
        if same_key && covered {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    for r in rows {
        out.push_str(&r.render());
        out.push('\n');
        for c in controls.iter().filter(|c| c.suite == r.suite) {
            out.push_str(&c.render());
            out.push('\n');
        }
    }
    if let Some(m) = mutation {
        out.push_str(&m.render());
        out.push('\n');
    }
    super::rewrite::write_over(manifest, out.as_bytes()).map_err(|e| format!("cannot publish {}: {}", manifest, e))
}

// spec: installer/SPEC.md §The install boundary — a staged file is the exclusive create, so a link
// standing at its name is unlinked, never written through, and a failed write leaves none behind
fn stage_in(tmpdir: &str, name: &str, body: &[u8]) -> Result<String, String> {
    let path = format!("{}/{}.{}", tmpdir, name, std::process::id());
    crate::install::stage_at(path.clone().into(), |f| f.write_all(body))?;
    Ok(path)
}

// spec: evidence-kit/SPEC.md §The producer-liveness lock — the claim sits after the guards and the
// scratch creation and before any evidence work; the record is built whole and hard-linked into
// place, the link being that section's asserted mechanism rather than one spelling of atomicity.
pub(crate) fn claim(tmpdir: &str, lock: &str, key: &str) -> Result<Claimed, Refusal> {
    let pid = std::process::id();
    let tmp = stage_in(tmpdir, "run-validate-lock", format!("pid={} run={}\n", pid, key).as_bytes())
        .map_err(|e| failed(format!("cannot stage the lock record: {}", e)))?;
    let refuse = |r: Refusal| {
        let _ = std::fs::remove_file(&tmp);
        r
    };

    let mut reclaimed = false;
    while std::fs::hard_link(&tmp, lock).is_err() {
        match evidence::lock_read(Path::new(lock)) {
            LockRead::Corrupt => {
                return Err(refuse(unreadable(format!(
                    "the lock {} carries no readable 'pid=<n> run=<key>[ handoff=<path>]' record — refusing to \
                     start; delete it if no producer is running",
                    lock
                ))))
            }
            LockRead::Held {
                pid: holder,
                run_key,
                ..
            } => match evidence::pid_alive(&holder) {
                Ok(true) => {
                    return Err(refuse(guard(format!(
                        "a producer is already running for run key '{}' (pid {}) — refusing to \
                         start; wait for that run to finish, '{}', then start again, or delete {} \
                         once pid {} is gone. {}",
                        run_key, holder, evidence::WAIT_PID.replace("<pid>", &holder), lock, holder, evidence::WAIT_LIMIT
                    ))))
                }
                Ok(false) => {}
                // spec: evidence-kit/SPEC.md §The producer-liveness lock — the writer takes the
                // readers' disposition rather than the shell form's: reclaiming a holder the probe
                // could not classify is the false *free* answer that section forbids.
                Err(e) => return Err(refuse(failed(probe_message(e, lock)))),
            },
            LockRead::Absent => {}
        }
        // spec: evidence-kit/SPEC.md §bin/run-validate.sh — a dead or vanished holder is reclaimed
        // exactly once; a second failed claim means the slot is not ours to take, so refusing beats
        // looping — both contenders may relink, exactly one wins, and the loser re-reads a live PID.
        if reclaimed {
            return Err(refuse(guard(format!(
                "could not claim {} after reclaiming a stale lock — refusing to start rather than \
                 retrying; another producer won the reclaim race, or that path is not writable",
                lock
            ))));
        }
        reclaimed = true;
        let _ = std::fs::remove_file(lock);
    }
    let _ = std::fs::remove_file(&tmp);
    Ok(Claimed {
        lock: lock.to_string(),
        batch: None,
        statement: None,
        pid: pid.to_string(),
    })
}

#[cfg_attr(unix, allow(unused_variables))]
fn probe_message(e: PidProbe, lock: &str) -> String {
    match e {
        #[cfg(not(unix))]
        PidProbe::PsAbsent => format!(
            "ps not found on PATH — the holder of {} cannot be classified, and a lock that cannot \
             be read as free must not be reclaimed; refusing to start",
            lock
        ),
        PidProbe::Unanswered(m) => m,
    }
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the reclaim-on-every-path property the shell
// form spelled as an `EXIT` trap, spelled here as the destructor `--enter-stage` already uses; the
// release stays conditional, because a freed slot may already carry a second producer's record.
pub(crate) struct Claimed {
    lock: String,
    batch: Option<String>,
    statement: Option<String>,
    pid: String,
}

impl Drop for Claimed {
    fn drop(&mut self) {
        for staged in [&self.batch, &self.statement].into_iter().flatten() {
            let _ = std::fs::remove_file(staged);
        }
        if let LockRead::Held { pid, .. } = evidence::lock_read(Path::new(&self.lock)) {
            if pid == self.pid {
                let _ = std::fs::remove_file(&self.lock);
            }
        }
    }
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: a suite's command handed to
// the pool, word-split as `spawn` splits it
fn start(pool: &mut proc::Pool, at: usize, job: &Job) -> Result<(), String> {
    let mut words = job.cmd.split_whitespace();
    let Some(program) = words.next() else {
        return Err(format!("EVIDENCE_KIT_RUN_{} holds no word — suite '{}' has nothing to run", job.suite, job.suite));
    };
    let program = programs::Program::consumer("EVIDENCE_KIT_RUN_*", program);
    pool.start(at, &program, &words.collect::<Vec<&str>>(), Path::new(&job.log))
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a configured command word-splits by design: the
// suite runner, the parser and the pre-hook are consumer seams the port may not narrow, so the
// value's words are the argv and this member's spawned-program set is the consumer's to widen.
fn spawn(
    ground: &'static str,
    command: &str,
    operand: Option<&str>,
    env: &[(String, String)],
    sink: &proc::Sink,
) -> Result<i32, String> {
    let mut words: Vec<&str> = command.split_whitespace().collect();
    if words.is_empty() {
        return Ok(0);
    }
    let program = programs::Program::consumer(ground, words.remove(0));
    if let Some(o) = operand {
        words.push(o);
    }
    proc::run_to_stopped(&program, &words, env, sink, RUN_STOP)
}

// spec: evidence-kit/SPEC.md §Test controls — a control's log and parse beside its suite's; a family
// suffix carries no `.`, so neither can collide with a suite's own
fn control_paths(tmpdir: &str, suite: &str, name: &str) -> (String, String) {
    let stem = format!("{}/validate-{}.control-{}", tmpdir, suite, name);
    (format!("{}.log", stem), format!("{}.parsed", stem))
}

fn date_today() -> Result<String, String> {
    let today = crate::emit::kpi::today_iso();
    if today.is_empty() {
        return Err("could not read today's date — nothing recorded.".to_string());
    }
    Ok(today)
}

fn read_or_empty(path: &str) -> String {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

fn write_lines(path: &str, lines: &[String]) -> Result<(), String> {
    let mut out = String::new();
    for l in lines {
        out.push_str(l);
        out.push('\n');
    }
    std::fs::write(path, out).map_err(|e| format!("cannot write {}: {}", path, e))
}

fn append_line(path: &str, line: &str) -> Result<(), String> {
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .open(path)
        .map_err(|e| format!("cannot append to {}: {}", path, e))?;
    writeln!(f, "{}", line).map_err(|e| format!("cannot append to {}: {}", path, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_argument_is_refused_before_any_config_is_read() {
        let _knobs = crate::knobenv::lock();
        for word in ["--help", "--nope", "suite"] {
            let err = dispatch(&[word.to_string()]).expect_err("an argument ran the spine");
            assert_eq!(err.code, 2);
            assert!(err.message.contains(word), "{}", err.message);
        }
    }

    // spec: evidence-kit/SPEC.md §Test controls — an unreadable log after a clean exit and a run
    // outliving its bound are each `failed` at exit 1, apart from a spawn failure's exit 3
    #[test]
    fn an_unreadable_log_and_an_expired_bound_are_each_failed() {
        let unreadable = || Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"));
        let (outcome, code) = mutation_outcome(Ok(proc::Waited::Exited(0)), unreadable, "t/m.log", "t/m.err", 5);
        assert_eq!(code, 1);
        assert!(matches!(&outcome, Err(c) if c.contains("t/m.log cannot be read: denied")), "{:?}", outcome);
        let never = || -> std::io::Result<Vec<u8>> { panic!("a timed-out run's log was read") };
        let (outcome, code) = mutation_outcome(Ok(proc::Waited::TimedOut), never, "t/m.log", "t/m.err", 5);
        assert_eq!(code, 1);
        assert!(matches!(&outcome, Err(c) if c.contains("5-second bound (EVIDENCE_KIT_MUTATION_TIMEOUT)")), "{:?}", outcome);
        let (outcome, code) = mutation_outcome(Err("cannot run m: absent".into()), never, "t/m.log", "t/m.err", 5);
        assert_eq!(code, exit::TOOL);
        assert!(outcome.is_err());
        let (outcome, code) = mutation_outcome(Ok(proc::Waited::Exited(0)), || Ok(b"\na.rs:3: m\n".to_vec()), "t/m.log", "t/m.err", 5);
        assert_eq!((outcome, code), (Ok(vec!["a.rs:3: m".to_string()]), 1));
        let (outcome, code) = mutation_outcome(Ok(proc::Waited::Exited(0)), || Ok(Vec::new()), "t/m.log", "t/m.err", 5);
        assert_eq!((outcome, code), (Ok(Vec::new()), 0));
    }

    // spec: evidence-kit/SPEC.md §Test controls — the live spawn: a command outliving a one-second
    // bound is killed and read as the bound expiring, its stderr kept out of the log
    #[test]
    fn a_mutation_command_outliving_its_bound_is_killed() {
        let dir = crate::scratch::temp(format!("cw-mutation-bound-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let (log, err) = (dir.join("validate-mutation.log"), dir.join("validate-mutation.err"));
        let bash = programs::Program::consumer("test", "bash");
        let script = "printf 'noise\\n' >&2; sleep 30";
        let ended = proc::run_bounded_to_files(&bash, &["-c", script, "since"], &log, &err, 1, proc::Stop { grace: 0 });
        let (outcome, code) = mutation_outcome(ended, || std::fs::read(&log), "l", "e", 1);
        assert_eq!(code, 1);
        assert!(matches!(&outcome, Err(c) if c.contains("1-second bound")), "{:?}", outcome);
        assert!(std::fs::read(&log).expect("the log").is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: only named neighbours that
    // may share the tree form a group, and one job, an unnamed suite or a repeated name ends it
    #[test]
    fn a_group_is_named_neighbours_and_everything_else_runs_alone() {
        let words = |s: &str| s.split_whitespace().map(str::to_string).collect::<Vec<String>>();
        let cut = |roster: &str, named: &str, lone: &str, jobs: usize| {
            let (roster, named, lone) = (words(roster), words(named), words(lone));
            let found = groups(&roster, &named, |s| lone.iter().any(|l| l == s), jobs);
            found.iter().map(|g| g.join("+")).collect::<Vec<String>>().join(" ")
        };
        assert_eq!(cut("a b c", "", "", 4), "a b c", "nothing named");
        assert_eq!(cut("a b c", "a b c", "", 1), "a b c", "one job");
        assert_eq!(cut("a b c", "c a b", "", 2), "a+b+c", "the roster's order, not the names'");
        assert_eq!(cut("a b c d", "a b d", "", 2), "a+b c d", "an unnamed suite between");
        assert_eq!(cut("a b c d", "a c d", "", 2), "a b c+d", "a single named suite before it");
        assert_eq!(cut("a b c", "a b c", "b", 2), "a b c", "a suite that runs alone between");
        assert_eq!(cut("a b", "a b z", "", 2), "a+b", "a name outside the roster");
        assert_eq!(cut("a b a", "a b", "", 2), "a+b a", "a repeated name");
    }

    fn git_in(dir: &Path, args: &[&str]) -> String {
        let mut full = vec!["-C", dir.to_str().unwrap(), "-c", "user.name=t", "-c", "user.email=t@e.test", "-c", "commit.gpgsign=false"];
        full.extend_from_slice(args);
        let done = proc::run(&programs::GIT, &full).expect("git did not run");
        let out = done.stdout().unwrap_or_else(|| panic!("git {:?}: {:?}", args, done.failure_report()));
        String::from_utf8_lossy(out).trim().to_string()
    }

    fn suite_row(commit: &str, verdict: &str, date: &str, tree: &str, cmd: &str) -> String {
        evidence::SuiteLine {
            key: "iter".into(),
            suite: "unit".into(),
            log: "a".repeat(64),
            counts: (1, 0, 0),
            verdict: verdict.into(),
            date: date.into(),
            commit: commit.into(),
            tree: tree.into(),
            cmd: cmd.into(),
            origin: "imported".into(),
        }
        .render()
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — the reuse read's cases over a scratch
    // repository: a clean line at HEAD, or behind it by a commit touching only an ignored path, is
    // reused; every other condition unmet runs the suite
    #[test]
    fn the_reuse_read_reuses_only_a_clean_line_on_equal_content() {
        let _knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-reuse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".workflow")).unwrap();
        git_in(&dir, &["init", "-q"]);
        std::fs::write(dir.join("src.txt"), "a\n").unwrap();
        std::fs::write(dir.join(".workflow/state"), "1\n").unwrap();
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "base"]);
        let base = git_in(&dir, &["rev-parse", "HEAD"]);
        let (cmd, today) = ("c".repeat(64), "2026-12-02");
        let ignore = vec![".workflow/".to_string()];
        let whole = vec![".".to_string()];
        let top = dir.display().to_string();
        let r = Reuse { dir: &top, key: "iter", today, max_age: 0, floor: "", ignore: &ignore };
        let ask = |line: &str| reused(&r, &format!("# contract: evidence-manifest v2\n{}\n", line), "unit", &cmd, &whole).unwrap();
        let short = Some(base[..7].to_string());

        let windowed = |max_age: i64, floor: &str, date: &str| {
            let r = Reuse { dir: &top, key: "iter", today, max_age, floor, ignore: &ignore };
            let text = format!("# contract: evidence-manifest v2\n{}\n", suite_row(&base, "clean", date, "clean", &cmd));
            reused(&r, &text, "unit", &cmd, &whole).unwrap()
        };
        assert_eq!(windowed(1, "", "2026-12-01"), short, "the day before, inside a one-day window");
        assert_eq!(windowed(1, "", "2026-11-30"), None, "two days before, outside a one-day window");
        assert_eq!(windowed(1, "", "2026-12-03"), None, "a date after the run's");
        assert_eq!(windowed(5, "2026-12-02", "2026-12-01"), None, "a date before the floor");
        assert_eq!(windowed(5, "2026-12-01", "2026-12-01"), short, "a date on the floor");
        assert_eq!(windowed(5, "", "2026-12-1"), None, "an unreadable date");

        assert_eq!(ask(&suite_row(&base, "clean", today, "clean", &cmd)), short, "a clean line at HEAD");
        assert_eq!(ask(&suite_row(&base, "clean", today, "clean", &"d".repeat(64))), None, "a cmd= mismatch");
        assert_eq!(ask(&suite_row(&base, "clean", today, "modified", &cmd)), None, "a tree=modified line");
        assert_eq!(ask(&suite_row(&base, "new-failures", today, "clean", &cmd)), None, "a new-failures line");
        assert_eq!(ask(&suite_row(&base, "clean", "2026-12-01", "clean", &cmd)), None, "the day before, at a zero window");
        assert_eq!(ask(&suite_row(&base, "clean", today, "clean", &cmd).replacen("iter", "other", 1)), None, "another key");
        assert_eq!(ask(&suite_row(&"e".repeat(40), "clean", today, "clean", &cmd)), None, "a commit not here");

        std::fs::write(dir.join(".workflow/state"), "2\n").unwrap();
        git_in(&dir, &["commit", "-q", "-am", "stamp"]);
        assert_eq!(ask(&suite_row(&base, "clean", today, "clean", &cmd)), short, "one commit behind, an ignored path");

        std::fs::write(dir.join("src.txt"), "b\n").unwrap();
        assert_eq!(ask(&suite_row(&base, "clean", today, "clean", &cmd)), None, "a dirty tracked worktree");
        git_in(&dir, &["commit", "-q", "-am", "edit"]);
        assert_eq!(ask(&suite_row(&base, "clean", today, "clean", &cmd)), None, "a commit touching another path");
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — a reach narrows both halves of the read: a
    // change outside it reuses, one inside it reruns unless an ignored path holds it, and a member no
    // read can take, or one naming no tracked path, reads the whole tree
    #[test]
    fn the_reuse_read_reads_a_declared_reach() {
        let _knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-reach-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src/.workflow")).unwrap();
        git_in(&dir, &["init", "-q"]);
        for (path, body) in [("src/a.txt", "a\n"), ("src/.workflow/s", "1\n"), ("other.txt", "o\n")] {
            std::fs::write(dir.join(path), body).unwrap();
        }
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "base"]);
        let base = git_in(&dir, &["rev-parse", "HEAD"]);
        let (cmd, today) = ("c".repeat(64), "2026-12-02");
        let ignore = vec!["src/.workflow/".to_string()];
        let top = dir.display().to_string();
        let r = Reuse { dir: &top, key: "iter", today, max_age: 0, floor: "", ignore: &ignore };
        let text = format!("# contract: evidence-manifest v2\n{}\n", suite_row(&base, "clean", today, "clean", &cmd));
        let ask = |member: Option<&str>| {
            let (reach, _) = reach_of(&r, member).unwrap();
            reused(&r, &text, "unit", &cmd, &reach).unwrap()
        };
        let short = Some(base[..7].to_string());

        assert_eq!(reach_of(&r, None).unwrap(), (vec![".".to_string()], None), "an unset reach reads the whole tree");
        assert_eq!(reach_of(&r, Some("src/")).unwrap(), (vec!["src/".to_string()], None));
        for (member, why) in [("", "holds no"), (":(glob)src", "holds no"), ("src/ gone/", "tracks none")] {
            let (reach, widened) = reach_of(&r, Some(member)).unwrap();
            assert!(reach == [".".to_string()] && widened.is_some_and(|w| w.contains(why)), "{:?}", member);
        }

        std::fs::write(dir.join("other.txt"), "dirty\n").unwrap();
        assert_eq!(ask(Some("src/")), short, "a dirty path outside the reach");
        assert_eq!(ask(None), None, "a dirty path, no reach set");
        git_in(&dir, &["commit", "-q", "-am", "outside"]);
        assert_eq!(ask(Some("src/")), short, "a commit outside the reach");
        assert_eq!(ask(None), None, "a commit anywhere, no reach set");
        assert_eq!(ask(Some("src/ gone/")), None, "a member naming no tracked path reads the whole tree");

        std::fs::write(dir.join("src/.workflow/s"), "2\n").unwrap();
        git_in(&dir, &["commit", "-q", "-am", "ignored"]);
        assert_eq!(ask(Some("src/")), short, "a commit inside the reach under an ignored path");

        std::fs::write(dir.join("src/a.txt"), "b\n").unwrap();
        assert_eq!(ask(Some("src/")), None, "a dirty path inside the reach");
        git_in(&dir, &["commit", "-q", "-am", "inside"]);
        assert_eq!(ask(Some("src/")), None, "a commit inside the reach");
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — a suite outside the reuse roster, or one a
    // control names, is never asked, and an empty roster asks no suite and reads no line
    #[test]
    fn only_a_named_uncontrolled_suite_is_asked() {
        let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let control = evidence::Control { name: "k".into(), suite: "b".into(), scenario: "s".into(), env: Vec::new() };
        assert!(asked(&names(&["a", "b"]), &[], &[], "a"));
        assert!(!asked(&names(&["a"]), &[], &[], "b"), "a suite outside the roster");
        assert!(!asked(&names(&["a", "b"]), &[control], &[], "b"), "a suite with a declared control");
        assert!(!asked(&names(&["a", "b"]), &[], &["a"], "a"), "a suite carrying a budget or flake member");
        assert!(asked(&names(&["a", "b"]), &[], &["a"], "b"), "a sibling of a hygiene suite");
        for s in ["a", "b", "c"] {
            assert!(!asked(&[], &[], &[], s), "an empty roster asks {}", s);
        }
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — a scenario over the budget is a reading, one at
    // or under it is not, an untimed line is skipped, and a run carrying no time at all reads no timing
    #[test]
    fn the_budget_reads_each_scenario_over_it_and_a_run_with_no_timing() {
        let lines = |s: &[&str]| s.iter().map(|l| l.to_string()).collect::<Vec<_>>();
        assert_eq!(
            budget_readings("unit", "1.5", &lines(&["a pass time=2", "b pass time=1.5", "c fail time=0.1", "d pass", "e fail time=12.25"])),
            vec!["run-validate: unit a over budget: 2s > 1.5s", "run-validate: unit e over budget: 12.25s > 1.5s"]
        );
        assert_eq!(
            budget_readings("unit", "1", &lines(&["a pass", "b fail time=x"])),
            vec!["run-validate: unit no timing under EVIDENCE_KIT_TIME_BUDGET_unit"]
        );
        assert!(budget_readings("unit", "5", &lines(&["a pass time=4.9"])).is_empty());
        assert_eq!(rerun_paths("t", "unit", 2), ("t/validate-unit.rerun-2.log".to_string(), "t/validate-unit.rerun-2.parsed".to_string()));
    }

    // spec: evidence-kit/SPEC.md §Evidence manifest — the fold's two halves, which no gate holds:
    // this iteration's prior line is dropped for a suite the run covered and kept for one it did
    // not, and another iteration's line for the same suite survives either way.
    fn row() -> evidence::SuiteLine {
        evidence::SuiteLine {
            key: "iter_a".into(),
            suite: "gates".into(),
            log: "new".into(),
            counts: (2, 0, 0),
            verdict: "clean".into(),
            date: "2026-02-02".into(),
            commit: "-".into(),
            tree: "-".into(),
            cmd: "c".into(),
            origin: "local".into(),
        }
    }

    fn folded(name: &str, before: &str) -> String {
        let dir = crate::scratch::temp(format!("cw-fold-{}-{}", name, std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let m = walk::child(&dir, "manifest").display().to_string();
        std::fs::write(&m, before).unwrap();
        fold(&m, "iter_a", &[row()], &[], None).unwrap();
        let got = std::fs::read_to_string(&m).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        got
    }

    #[test]
    fn the_fold_supersedes_by_key_and_suite_together() {
        let tail = "commit=- tree=- cmd=c origin=local";
        let got = folded(
            "v2",
            &format!(
                "# contract: evidence-manifest v2\n\
                 iter_a gates sha256=old pass=1 fail=0 ignore=0 verdict=clean 2026-01-01 {t}\n\
                 iter_a demo sha256=keep pass=1 fail=0 ignore=0 verdict=clean 2026-01-01 {t}\n\
                 iter_b gates sha256=other pass=1 fail=0 ignore=0 verdict=clean 2026-01-01 {t}\n",
                t = tail
            ),
        );
        assert_eq!(
            got,
            format!(
                "# contract: evidence-manifest v2\n\
                 iter_a demo sha256=keep pass=1 fail=0 ignore=0 verdict=clean 2026-01-01 {t}\n\
                 iter_b gates sha256=other pass=1 fail=0 ignore=0 verdict=clean 2026-01-01 {t}\n\
                 iter_a gates sha256=new pass=2 fail=0 ignore=0 verdict=clean 2026-02-02 {t}\n",
                t = tail
            )
        );
    }

    // spec: evidence-kit/SPEC.md §Evidence manifest — the migration: a v1 header is rewritten at v2
    // and every v1 data line dropped, the suite the run did not cover included; a comment survives
    #[test]
    fn the_fold_rewrites_a_v1_file_at_v2_dropping_its_lines() {
        let got = folded(
            "v1",
            "# contract: evidence-manifest v1\n\
             # a note\n\
             iter_a gates sha256=old pass=1 fail=0 ignore=0 verdict=clean 2026-01-01\n\
             iter_a demo sha256=keep pass=1 fail=0 ignore=0 verdict=clean 2026-01-01\n",
        );
        assert_eq!(
            got,
            "# contract: evidence-manifest v2\n\
             # a note\n\
             iter_a gates sha256=new pass=2 fail=0 ignore=0 verdict=clean 2026-02-02 commit=- tree=- cmd=c origin=local\n"
        );
    }

    // spec: evidence-kit/SPEC.md §Test controls — a control line folds directly after its suite's,
    // and the run's prior control lines for that suite go with the superseded suite line
    #[test]
    fn the_fold_places_controls_after_their_suite_and_supersedes_them_with_it() {
        let dir = crate::scratch::temp(format!("cw-fold-ctl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let m = walk::child(&dir, "manifest").display().to_string();
        let tail = "commit=- tree=- cmd=c origin=local";
        std::fs::write(
            &m,
            format!(
                "# contract: evidence-manifest v2\n\
                 iter_a gates sha256=old pass=1 fail=0 ignore=0 verdict=clean 2026-01-01 {}\n\
                 iter_a gates control=old scenario=s witnessed=red 2026-01-01 commit=- cmd=c\n",
                tail
            ),
        )
        .unwrap();
        let ctl = evidence::ControlLine {
            key: "iter_a".into(),
            suite: "gates".into(),
            name: "new".into(),
            scenario: "s".into(),
            witnessed: "green".into(),
            date: "2026-02-02".into(),
            commit: "-".into(),
            cmd: "c".into(),
            assign: "a".into(),
        };
        fold(&m, "iter_a", &[row()], &[ctl], None).unwrap();
        let got = std::fs::read_to_string(&m).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(
            got,
            format!(
                "# contract: evidence-manifest v2\n\
                 iter_a gates sha256=new pass=2 fail=0 ignore=0 verdict=clean 2026-02-02 {}\n\
                 iter_a gates control=new scenario=s witnessed=green 2026-02-02 commit=- cmd=c assign=a\n",
                tail
            )
        );
    }

    // spec: evidence-kit/SPEC.md §Evidence manifest — a run supersedes the key's prior mutation line
    // and appends its own after the suite lines, and folds it alone where no suite ran
    #[test]
    fn the_fold_supersedes_the_mutation_line_and_folds_it_alone() {
        let dir = crate::scratch::temp(format!("cw-fold-mut-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let m = walk::child(&dir, "manifest").display().to_string();
        let tail = "commit=- tree=- cmd=c origin=local";
        let suite = format!("iter_a gates sha256=old pass=1 fail=0 ignore=0 verdict=clean 2026-01-01 {}\n", tail);
        std::fs::write(
            &m,
            format!(
                "# contract: evidence-manifest v2\n{}iter_a - mutation=survivors survivors=2 2026-01-01 commit=- cmd=d\n",
                suite
            ),
        )
        .unwrap();
        let line = evidence::MutationLine {
            key: "iter_a".into(),
            outcome: "clean".into(),
            survivors: Some(0),
            date: "2026-02-02".into(),
            commit: "-".into(),
            cmd: "d".into(),
        };
        fold(&m, "iter_a", &[], &[], Some(&line)).unwrap();
        let alone = std::fs::read_to_string(&m).unwrap();
        fold(&m, "iter_a", &[row()], &[], Some(&line)).unwrap();
        let both = std::fs::read_to_string(&m).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        let mutation = "iter_a - mutation=clean survivors=0 2026-02-02 commit=- cmd=d\n";
        assert_eq!(alone, format!("# contract: evidence-manifest v2\n{}{}", suite, mutation));
        assert_eq!(
            both,
            format!(
                "# contract: evidence-manifest v2\n\
                 iter_a gates sha256=new pass=2 fail=0 ignore=0 verdict=clean 2026-02-02 {}\n{}",
                tail, mutation
            )
        );
    }

    // spec: evidence-kit/SPEC.md §Test controls — blank lines skip, each other line is a survivor,
    // and the first unparsed line fails the read with its number
    #[test]
    fn the_survivor_read_skips_blanks_and_names_the_first_unparsed_line() {
        assert_eq!(survivors("\n  \n"), Ok(vec![]));
        assert_eq!(survivors("a.rs:1: x\n\nb.rs:2: y\n"), Ok(vec!["a.rs:1: x".to_string(), "b.rs:2: y".to_string()]));
        let err = survivors("a.rs:1: x\nnoise\n").unwrap_err();
        assert!(err.starts_with("line 2 "), "{}", err);
    }

    // spec: evidence-kit/SPEC.md §Evidence manifest — under `count` a path under the tmp dir and the
    // Statement's own path are the run's writes, and any other untracked path is not
    #[test]
    fn the_runs_own_writes_are_excluded_from_the_count() {
        let (t, s) = ("/r/.tmp", Some("/r/out/statement.json"));
        assert!(own_write("/r/.tmp/nested/log", t, None), "a path under the tmp dir");
        assert!(own_write("/r/out/statement.json", t, s), "the Statement's path");
        assert!(!own_write("/r/out/statement.json", t, None), "the Statement's path with no Statement configured");
        assert!(!own_write("/r/other.txt", t, s), "another untracked path");
        assert!(!own_write("/r/.tmp-sibling", t, s), "a sibling sharing the tmp dir's name as a prefix");
        assert!(own_write("C:/r/.tmp/log", "C:\\r\\.tmp", None), "either separator spells the tmp dir");
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — either destination renders a Statement, and the
    // store runs last with the subject appended, a failure naming each destination already published
    #[test]
    fn the_store_runs_after_both_renames_and_names_them_when_it_fails() {
        let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(!renders("", &[]));
        assert!(renders("", &words(&["git", "notes"])), "the write command alone renders a Statement");
        assert!(renders("out.json", &[]));

        let dir = crate::scratch::temp(format!("cw-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let at = |f: &str| walk::child(&dir, f).display().to_string();
        let stage = || {
            std::fs::write(at("staged"), "{}\n").unwrap();
            Staged { path: at("staged"), body: b"{}\n".to_vec(), subject: "a".repeat(40) }
        };
        let stored = publish(&stage(), "m.txt", "", &words(&["git", "check-ref-format", "--allow-onelevel"]));
        assert_eq!(stored, Ok(()), "the subject reaches the command as its last argument");

        let err = publish(&stage(), "m.txt", &at("statement.json"), &words(&["git", "no-such-subcommand"])).unwrap_err();
        assert!(dir.join("statement.json").is_file(), "the file is renamed before the store runs");
        assert!(err.contains("EVIDENCE_KIT_STATEMENT_WRITE_CMD exited"), "{}", err);
        assert!(err.contains("the manifest m.txt and the Statement"), "{}", err);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_control_logs_and_parses_beside_its_suite() {
        assert_eq!(
            control_paths("t", "unit", "nullguard"),
            ("t/validate-unit.control-nullguard.log".to_string(), "t/validate-unit.control-nullguard.parsed".to_string())
        );
    }

    // spec: evidence-kit/SPEC.md §Evidence manifest — any header but the two majors refuses before
    // the claim, the file left as found
    #[test]
    fn the_guard_refuses_an_unknown_header_and_a_headerless_file() {
        let dir = crate::scratch::temp(format!("cw-guard-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let m = walk::child(&dir, "manifest").display().to_string();
        for (body, ok) in [
            ("# contract: evidence-manifest v2\n", true),
            ("# contract: evidence-manifest v1\n", true),
            ("# contract: evidence-manifest v3\n", false),
            ("k s sha256=x\n", false),
            ("", false),
        ] {
            std::fs::write(&m, body).unwrap();
            assert_eq!(manifest_guard(&m).is_ok(), ok, "{:?}", body);
            assert_eq!(std::fs::read_to_string(&m).unwrap(), body);
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: evidence-kit/SPEC.md §Evidence manifest — a manifest the fold could not write refuses
    // before the claim, so no suite runs for a result nothing would record
    #[test]
    fn the_guard_refuses_a_manifest_its_mode_denies() {
        let dir = crate::scratch::temp(format!("cw-guard-denied-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let m = walk::child(&dir, "manifest").display().to_string();
        std::fs::write(&m, "# contract: evidence-manifest v2\n").unwrap();
        let case = "the_guard_refuses_a_manifest_its_mode_denies";
        let Some(_held) = crate::emit::rewrite::tests::Denied::new(&m, case) else { return };
        let refused = manifest_guard(&m).expect_err("a denied manifest passes the guard");
        assert_eq!(refused.code, exit::TOOL);
        assert!(refused.message.contains("nothing run"), "{}", refused.message);
    }

    // spec: installer/SPEC.md §The install boundary — a hard link, or a symbolic one on unix, at the
    // lock record's or the Statement's staged name is unlinked and its file left whole
    #[test]
    fn a_link_at_a_staged_name_is_never_written_through() {
        let dir = crate::scratch::temp(format!("cw-stage-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let t = dir.display().to_string();
        let outside = dir.join("outside");
        std::fs::write(&outside, "not the run's\n").unwrap();
        let staged = |name: &str| dir.join(format!("{}.{}", name, std::process::id()));
        let names = ["run-validate-lock", "validate-statement"];
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut plants: Vec<fn(&Path, &Path) -> std::io::Result<()>> = vec![|v, t| std::fs::hard_link(v, t)];
        #[cfg(unix)]
        plants.push(|v, t| std::os::unix::fs::symlink(v, t));
        for plant in plants {
            for name in names {
                plant(&outside, &staged(name)).unwrap();
            }
            let lock = walk::child(&dir, "lock").display().to_string();
            let Ok(claimed) = claim(&t, &lock, "iter_a") else { panic!("the claim was refused") };
            assert!(std::fs::read_to_string(&lock).unwrap().starts_with("pid="), "the lock holds no record");
            drop(claimed);
            let m = walk::child(&dir, "manifest").display().to_string();
            std::fs::write(&m, "# contract: evidence-manifest v2\n").unwrap();
            fold(&m, "iter_a", &[row()], &[], None).unwrap();
            assert!(std::fs::read_to_string(&m).unwrap().contains("iter_a gates "), "the fold published no row");
            let statement = stage_in(&t, "validate-statement", b"{}\n").unwrap();
            assert_eq!(std::fs::read_to_string(&statement).unwrap(), "{}\n");
            std::fs::remove_file(&statement).unwrap();
            assert_eq!(std::fs::read_to_string(&outside).unwrap(), "not the run's\n");
            for name in names {
                assert!(std::fs::symlink_metadata(staged(name)).is_err(), "{} stayed", name);
            }
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}
