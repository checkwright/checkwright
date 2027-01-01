// spec: drift-kit/SPEC.md §The overhead meter — the byte-proxy governance/task classifier over a
// session transcript: a fixed marker table, first match wins, whole-line classification, and one
// keyed line appended to the trend log per measured session.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member and not a hardcoded flag,
// because the meter reads consumer knobs a hardcoded flag would hide from the knob-file derivation; and
// `Arm::Emit` rather than `Arm::Run`, because exit is always 0 so no `1` is load-bearing.
use crate::exit::Fault;

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_METRIC_DIR",
    "DRIFT_KIT_OVERHEAD_LOG",
];

pub const USAGE: &str =
    "usage: --emit overhead-meter [transcript.jsonl | session8]\n  session8: a stamp's \
     eight-character session id, looked up under DRIFT_KIT_SESSIONS_DIR\n  bare: a top-level \
     session's own transcript; a delegated session must pass the operand";

// spec: drift-kit/SPEC.md §The overhead meter — the fixed marker table: kit-name and gate-output
// shapes only (mechanism, never a private vocabulary; the seam holds). Each row is an alternation
// of literal substrings, so the shell's awk patterns port as `contains` rather than as regexes.
const MARKERS: [(&str, &[&str]); 4] = [
    (
        "gate",
        &[
            "PASS: check-",
            "FAIL: check-",
            "===== check",
            ": clean (",
            "run-gate",
            crate::runner::SPEC_LINE_PREFIX,
        ],
    ),
    (
        "hook",
        &[
            "<system-reminder>",
            "PreToolUse",
            "PostToolUse",
            "SessionStart",
            "shell-guard",
            "hook error",
        ],
    ),
    (
        "stage",
        &[
            "lifecycle-kit/templates/stages",
            "enter-stage",
            "WORKFLOW-STATE",
            "Execute the template at",
        ],
    ),
    (
        "govdoc",
        &["SPEC.md", "SPEC-", "CLAUDE.md", "DOCTRINE.md", "BRIEF.local"],
    ),
];

#[derive(Default)]
pub struct Counts {
    pub total: u64,
    pub gate: u64,
    pub hook: u64,
    pub stage: u64,
    pub govdoc: u64,
}

impl Counts {
    pub fn gov(&self) -> u64 {
        self.gate + self.hook + self.stage + self.govdoc
    }
    pub fn task(&self) -> u64 {
        self.total - self.gov()
    }
}

// spec: drift-kit/SPEC.md §The overhead meter — the byte-proxy contract. `LC_ALL=C` was what made
// awk's `length()` count bytes; the raw slice's length needs no locale, so the shell's comment
// about it retires here.
// comment-tier-exempt: the lossy decode is a local hazard nothing above this line can state — it
// feeds *matching* only, and every marker is ASCII, which a lossy decode neither creates nor
// destroys, so an invalid byte can neither move a line between categories nor enter the count
pub fn classify(body: &[u8]) -> Counts {
    let mut c = Counts::default();
    for raw in body.split(|b| *b == b'\n') {
        let bytes = raw.len() as u64;
        c.total += bytes;
        let line = String::from_utf8_lossy(raw);
        for (name, pats) in MARKERS {
            if pats.iter().any(|p| line.contains(p)) {
                match name {
                    "gate" => c.gate += bytes,
                    "hook" => c.hook += bytes,
                    "stage" => c.stage += bytes,
                    _ => c.govdoc += bytes,
                }
                break;
            }
        }
    }
    c
}

// spec: drift-kit/SPEC.md §The overhead meter — the percentage is awk's integer half-up, ported as
// the same integer expression rather than through a float: the shell's arithmetic is exact in
// integers, and a float round-trip is the only way to disagree with the series already logged.
pub fn pct(part: u64, total: u64) -> u64 {
    if total == 0 {
        return 0;
    }
    (part * 100 + total / 2) / total
}

// spec: drift-kit/SPEC.md §The overhead meter — `session8` is the dedup key the meter reads on
// append: re-measuring a session replaces its line rather than double-counting it. The owner doc
// rules this read-filter-rewrite; the crate's append-only doctrine governs *capture* logs instead.
// comment-tier-exempt: the concurrency limit is this implementation's own and no section asserts
// otherwise — two meters finishing at once can lose one row, which is what the shell did too, so
// the port narrows nothing and closing it is not this member's work
fn rewrite_keyed(path: &std::path::Path, session8: &str, line: &str) -> Result<(), Fault> {
    let at = path.display().to_string();
    let marker = format!(" {} total=", session8);
    let mut kept = String::new();
    for l in super::stage_economics::kept_lines(&at, "overhead log")? {
        if !l.contains(&marker) {
            kept.push_str(&l);
            kept.push('\n');
        }
    }
    kept.push_str(line);
    kept.push('\n');
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    super::rewrite::write_over(&at, kept.as_bytes()).map_err(|e| Fault::tool(format!("cannot write {}: {}", at, e)))
}

pub(crate) fn inputs() -> Result<crate::sessions::Inputs, Fault> {
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    let pwd = var("PWD");
    let here = if pwd.is_empty() {
        crate::walk::cwd().map_err(Fault::tool)?
    } else {
        pwd
    };
    Ok(crate::sessions::Inputs {
        session_id: String::new(),
        harness_id: var(crate::hook::binding::SESSION_ID_VAR),
        child: var(crate::hook::binding::CHILD_SESSION_VAR),
        sessions_dir: crate::walk::knob_scalar("DRIFT_KIT_SESSIONS_DIR").map_err(Fault::refused)?,
        config_home: var(crate::hook::binding::CONFIG_DIR_VAR),
        home: var(crate::sessions::HOME_VAR),
        here,
    })
}

// spec: drift-kit/SPEC.md §The typed-turn census — a sessions dir that is not there, said, so its
// empty count is never read as sessions that held nothing
pub(crate) fn no_sessions_dir(i: &crate::sessions::Inputs) -> Option<String> {
    let dir = crate::sessions::sessions_dir(i);
    (!std::path::Path::new(&dir).is_dir()).then(|| format!("no sessions dir {} — set DRIFT_KIT_SESSIONS_DIR", dir))
}

// spec: drift-kit/SPEC.md §The compaction census — the last line an `--all` prints where that dir is not there
pub(crate) fn absent_dir_line(name: &str) -> Result<Option<String>, Fault> {
    Ok(no_sessions_dir(&inputs()?).map(|notice| format!("{}: {}\n", name, notice)))
}

const DELEGATED: &str = "overhead-meter: a delegated session cannot identify its own transcript \
     — pass it: --emit overhead-meter <transcript.jsonl | session8>\n  help: the usual operand \
     is this session's own stage stamp id.\n";

pub(crate) enum Target {
    Measure(String, &'static str),
    Absent(String),
    Delegated,
}

// spec: drift-kit/SPEC.md §The overhead meter — a bare invocation measures only a transcript it
// can identify, on the shared delegation verdict; an operand is a path, else a `session8`.
// spec: drift-kit/SPEC.md §The compaction census — its bare form identifies a session this way
pub(crate) fn target(given: Option<&str>, i: &crate::sessions::Inputs) -> Target {
    use crate::sessions::{delegation, find, is_session8, newest, sessions_dir, top_level, Delegation};
    if let Some(op) = given {
        if std::path::Path::new(op).is_file() {
            return Target::Measure(op.to_string(), "");
        }
        let found = Some(op).filter(|k| is_session8(k)).and_then(|k| find(i, k));
        return match found {
            Some(path) => Target::Measure(path, ""),
            None => Target::Absent(op.to_string()),
        };
    }
    match delegation(i) {
        Delegation::TopLevel(id) => {
            let path = top_level(&sessions_dir(i), &id);
            if std::path::Path::new(&path).is_file() {
                Target::Measure(path, "")
            } else {
                Target::Absent(path)
            }
        }
        Delegation::Delegated(_) => Target::Delegated,
        Delegation::Undetermined => {
            let why = if i.harness_id.is_empty() {
                "  (resolved by newest transcript — no harness session id)"
            } else {
                "  (resolved by newest transcript — the harness session id has no transcript here)"
            };
            match newest(i) {
                Some(path) => Target::Measure(path, why),
                None => Target::Absent(String::new()),
            }
        }
    }
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let given = super::file_survey::positionals(args, "transcript")
        .map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    if given.len() > 1 {
        return Err(Fault::usage(USAGE));
    }
    let log = crate::walk::knob_scalar("DRIFT_KIT_OVERHEAD_LOG").map_err(Fault::refused)?;
    measure(target(given.first().map(String::as_str), &inputs()?), &log)
}

fn measure(target: Target, log: &str) -> Result<String, Fault> {
    let (transcript, marker) = match target {
        Target::Measure(path, marker) => (path, marker),
        Target::Delegated => return Ok(DELEGATED.to_string()),
        // spec: drift-kit/SPEC.md §The overhead meter — advisory by construction: a missing
        // transcript is a notice at exit 0, never a refusal, so it is the arm's document.
        Target::Absent(named) => {
            return Ok(format!(
                "overhead-meter: no transcript to measure{}\n  help: pass a transcript path or a \
                 session8, or set DRIFT_KIT_SESSIONS_DIR to the agent transcript dir.\n",
                if named.is_empty() {
                    String::new()
                } else {
                    format!(": {}", named)
                }
            ))
        }
    };
    let body = std::fs::read(&transcript)
        .map_err(|e| Fault::input(format!("cannot read the transcript {}: {}", transcript, e)))?;
    let c = classify(&body);
    let (gov, task) = (c.gov(), c.task());
    let (p, tp) = (pct(gov, c.total), pct(task, c.total));

    let session8 = crate::sessions::key(&transcript);
    let today = super::kpi::today_iso();
    let line = format!(
        "{} {} total={} gov={} gate={} pct={}",
        today, session8, c.total, gov, c.gate, p
    );
    rewrite_keyed(std::path::Path::new(&crate::walk::capture_path(log)), &session8, &line)?;

    Ok(format!(
        "overhead-meter: {} {}{}\n  total={} bytes\n  governance={} ({}%)  [gate={} hook={} \
         stage={} govdoc={}]\n  task={} ({}%)\n  (byte-proxy at line granularity — a proportion \
         across same-shape sessions, not tokens; drift-kit/SPEC.md §The overhead meter)\n  \
         logged: {}\n",
        today, session8, marker, c.total, gov, p, c.gate, c.hook, c.stage, c.govdoc, task, tp, log
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §The overhead meter — the marker table is first-match-wins over the
    // whole line, so a line carrying two categories' markers scores once, to the earlier row.
    #[test]
    fn the_first_matching_row_wins_and_an_unmatched_line_falls_to_task() {
        let body = b"PASS: check-x and SPEC.md\n<system-reminder>\nordinary work\n" as &[u8];
        let c = classify(body);
        assert_eq!(c.gate, 25, "the gate row must claim the line SPEC.md also matched");
        assert_eq!(c.govdoc, 0);
        assert_eq!(c.hook, 17);
        assert_eq!(c.total, 25 + 17 + 13);
        assert_eq!(c.task(), 13, "the unmatched line is task, and only it");
    }

    // spec: drift-kit/SPEC.md §The overhead meter — the runner's per-`FAIL` invariant line is a
    // gate-verdict shape whichever way `GATE_SDK_SPEC_BASE_URL` renders its location
    #[test]
    fn the_runner_invariant_line_is_gate_output_under_both_link_settings() {
        for located in [
            "gate-sdk/SPEC.md §run-gates — the rule it holds",
            "https://example.org/gate-sdk/SPEC#run-gates — the rule it holds",
        ] {
            let line = format!("{}{}\n", crate::runner::SPEC_LINE_PREFIX, located);
            let c = classify(line.as_bytes());
            assert_eq!(c.gate, c.total, "{:?} scored outside the gate row", line);
        }
    }

    // spec: drift-kit/SPEC.md §The overhead meter — the byte-proxy contract counts *bytes*, so a
    // multi-byte character contributes its encoded width and not one character.
    #[test]
    fn the_count_is_bytes_rather_than_characters() {
        assert_eq!(classify("é\n".as_bytes()).total, 2);
        assert_eq!(classify(b"ab" as &[u8]).total, 2, "a final line with no newline is counted");
    }

    // spec: drift-kit/SPEC.md §The overhead meter — awk's integer half-up, which rounds .5 away
    // from zero where truncation would not.
    #[test]
    fn the_percentage_is_integer_half_up() {
        assert_eq!(pct(1, 8), 13, "12.5% rounds up where truncation would report 12");
        assert_eq!(pct(1, 3), 33);
        assert_eq!(pct(2, 3), 67);
        assert_eq!(pct(0, 0), 0, "an empty transcript reports zero rather than dividing");
    }

    // spec: drift-kit/SPEC.md §The overhead meter — the dedup key is `session8` and the filter is
    // over ` <session8> total=`, so a re-measure replaces exactly its own line and leaves every
    // other session's standing.
    #[test]
    fn a_re_measure_replaces_its_own_line_and_keeps_the_others() {
        let dir = crate::scratch::temp(format!("checkwright-ovh.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let log = dir.join("overhead-log.txt");
        rewrite_keyed(&log, "aaaabbbb", "2026-01-01 aaaabbbb total=1 gov=0 gate=0 pct=0")
            .expect("the first append must create the log");
        rewrite_keyed(&log, "ccccdddd", "2026-01-01 ccccdddd total=2 gov=0 gate=0 pct=0")
            .expect("a second session must append");
        rewrite_keyed(&log, "aaaabbbb", "2026-01-02 aaaabbbb total=9 gov=0 gate=0 pct=0")
            .expect("a re-measure must rewrite");
        let text = std::fs::read_to_string(&log).expect("the log must be readable");
        assert_eq!(text.lines().count(), 2, "the re-measure doubled a session: {}", text);
        assert!(text.contains("2026-01-02 aaaabbbb total=9"), "{}", text);
        assert!(text.contains("2026-01-01 ccccdddd total=2"), "{}", text);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn scratch(tag: &str) -> (String, crate::scratch::Scratch) {
        let dir = crate::scratch::temp(format!("checkwright-ovh.{}.{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the scratch sessions dir must be creatable");
        (dir.display().to_string(), dir)
    }

    fn transcript(path: &str, epoch: u64) {
        let p = std::path::Path::new(path);
        std::fs::create_dir_all(p.parent().expect("a transcript has a parent"))
            .expect("the transcript's directory must be creatable");
        std::fs::write(p, "ordinary work\n").expect("the transcript must be writable");
        let status = std::process::Command::new("touch")
            .arg("-d")
            .arg(format!("@{}", epoch))
            .arg(path)
            .status()
            .expect("touch must be spawnable");
        assert!(status.success(), "touch could not set the mtime on {}", path);
    }

    fn inputs(dir: &str, harness: &str, child: &str) -> crate::sessions::Inputs {
        crate::sessions::Inputs {
            session_id: String::new(),
            harness_id: harness.to_string(),
            child: child.to_string(),
            sessions_dir: dir.to_string(),
            config_home: String::new(),
            home: String::new(),
            here: String::new(),
        }
    }

    fn run(given: Option<&str>, i: &crate::sessions::Inputs, log: &str) -> String {
        measure(target(given, i), log).expect("the meter is advisory and never refuses here")
    }

    const LEAD: &str = "11112222-3333-4444-5555-666677778888";

    // spec: drift-kit/SPEC.md §The overhead meter — a top-level session measures its own transcript
    // exactly, however many newer candidates its descendants wrote, and an absent one is the notice
    #[test]
    fn a_top_level_session_measures_its_own_transcript_not_the_newest() {
        let _knobs = crate::knobenv::lock();
        let (dir, _scratch) = scratch("top");
        let log = format!("{}/log.txt", dir);
        transcript(&format!("{}/{}.jsonl", dir, LEAD), 1_000);
        transcript(&format!("{}/{}/subagents/agent-aaaabbbb00.jsonl", dir, LEAD), 9_000);
        let out = run(None, &inputs(&dir, LEAD, ""), &log);
        assert!(out.contains(" 11112222\n"), "{}", out);
        assert!(!out.contains("resolved by newest"), "{}", out);

        let absent = "99998888-0000";
        let out = run(None, &inputs(&dir, absent, ""), &log);
        assert!(
            out.contains("no transcript to measure") && out.contains(&format!("{}.jsonl", absent)),
            "{}",
            out
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: drift-kit/SPEC.md §The overhead meter — a delegated session measures nothing and logs
    // nothing, and a spurious child flag is the top-level verdict rather than a refusal
    #[test]
    fn a_delegated_session_prints_the_notice_and_writes_no_log_line() {
        let _knobs = crate::knobenv::lock();
        let (dir, _scratch) = scratch("delegated");
        let log = format!("{}/log.txt", dir);
        transcript(&format!("{}/{}/subagents/agent-aaaabbbb00.jsonl", dir, LEAD), 1_000);
        let out = run(None, &inputs(&dir, LEAD, "1"), &log);
        assert_eq!(out, DELEGATED);
        assert!(!std::path::Path::new(&log).exists(), "a delegated bare invocation logged");

        let spur = "ccccdddd-1111";
        transcript(&format!("{}/{}.jsonl", dir, spur), 1_000);
        let out = run(None, &inputs(&dir, spur, "1"), &log);
        assert!(out.contains(" ccccdddd\n"), "{}", out);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: drift-kit/SPEC.md §The overhead meter — with no harness id the newest-candidate scan
    // stands, and the reading says it was taken that way
    #[test]
    fn an_undetermined_session_takes_the_newest_and_says_so() {
        let _knobs = crate::knobenv::lock();
        let (dir, _scratch) = scratch("undetermined");
        let log = format!("{}/log.txt", dir);
        transcript(&format!("{}/{}.jsonl", dir, LEAD), 1_000);
        transcript(&format!("{}/{}/subagents/agent-aaaabbbb00.jsonl", dir, LEAD), 9_000);
        let out = run(None, &inputs(&dir, "", ""), &log);
        let first = out.lines().next().unwrap_or_default();
        assert!(
            first.contains(" aaaabbbb")
                && first.contains("(resolved by newest transcript — no harness session id)"),
            "{}",
            out
        );
        let out = run(None, &inputs(&dir, "no-such-uuid", "1"), &log);
        assert!(out.contains("the harness session id has no transcript here"), "{}", out);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: drift-kit/SPEC.md §The overhead meter — the operand is a path, else an eight-character
    // `session8` normalized against each candidate, else the notice naming it
    #[test]
    fn the_operand_takes_a_path_or_a_session8_and_names_an_unmatched_one() {
        let _knobs = crate::knobenv::lock();
        let (dir, _scratch) = scratch("operand");
        let log = format!("{}/log.txt", dir);
        let child = format!("{}/{}/subagents/agent-aaaabbbb00.jsonl", dir, LEAD);
        transcript(&child, 1_000);
        let i = inputs(&dir, LEAD, "1");
        assert!(run(Some(&child), &i, &log).contains(" aaaabbbb\n"));
        assert!(run(Some("aaaabbbb"), &i, &log).contains(" aaaabbbb\n"));
        for key in ["eeeeffff", "aaaabbbb00"] {
            let out = run(Some(key), &i, &log);
            assert!(
                out.contains(&format!("no transcript to measure: {}", key)),
                "{}",
                out
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
