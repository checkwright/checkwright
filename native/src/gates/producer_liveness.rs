// spec: evidence-kit/SPEC.md §check-producer-liveness — a stage entry is refused while a producer
// named by the record, or by any '*.run' record in the directory, is still alive. On a non-unix
// build it is a wrapper through `evidence::pid_alive`, not by own text.
use crate::evidence::{self, LockRead, PidProbe};
use crate::{exit, walk};

const NAME: &str = "check-producer-liveness";

// spec: gate-sdk/SPEC.md §Fail-closed contract — the wrapper refusal this member owns text for,
// and the one member of the class where it is a deliberate divergence rather than parity: that
// section and evidence-kit/SPEC.md §check-producer-liveness own the reasoning and the cost.
#[cfg(not(unix))]
fn refuse_absent_ps() -> i32 {
    eprintln!("{}: ps not found on PATH — the gate cannot run.", NAME);
    eprintln!("  A gate that cannot run is not clean (fail-closed): without ps a PID that exists");
    eprintln!("  but cannot be signalled is indistinguishable from one that is gone.");
    exit::TOOL
}

// spec: evidence-kit/SPEC.md §check-producer-liveness — the per-record verdict, shared by both
// modes: set mode quantifies it and re-decides nothing else
enum Verdict {
    Corrupt,
    Free,
    Dead { pid: String, run_key: String },
    Live { pid: String, run_key: String, leg: &'static str },
}

fn verdict(path: &std::path::Path) -> Result<Verdict, PidProbe> {
    match evidence::lock_read(path) {
        LockRead::Corrupt => Ok(Verdict::Corrupt),
        LockRead::Absent => Ok(Verdict::Free),
        LockRead::Held { pid, run_key, .. } => {
            match evidence::pid_held_through(&pid)? {
                Some(leg) => Ok(Verdict::Live { pid, run_key, leg }),
                None => Ok(Verdict::Dead { pid, run_key }),
            }
        }
    }
}

// spec: evidence-kit/SPEC.md §check-producer-liveness — the red line's witness clause: a non-unix
// build has three legs over two pid namespaces, so it names the leg that answered and the reader
#[cfg(not(unix))]
fn witness(leg: &str) -> String {
    format!(" — read held through {} by reader pid {}", leg, std::process::id())
}

#[cfg(unix)]
fn witness(_leg: &str) -> String {
    String::new()
}

// spec: evidence-kit/SPEC.md §check-producer-liveness — a dead record naming the reader's own pid
// says so: that pid was recycled into this very read
fn dead_pid(pid: &str) -> String {
    if pid == std::process::id().to_string() {
        format!("this reader's own pid {}, a recycled id,", pid)
    } else {
        format!("dead pid {}", pid)
    }
}

fn probe_failed(e: PidProbe) -> i32 {
    match e {
        #[cfg(not(unix))]
        PidProbe::PsAbsent => refuse_absent_ps(),
        PidProbe::Unanswered(msg) => {
            eprintln!("{}: {}", NAME, msg);
            exit::TOOL
        }
    }
}

// spec: evidence-kit/SPEC.md §check-producer-liveness — set mode: the `*.run` glob quantifies the
// per-record verdict, and the aggregation is the mode's one new decision — exit 3 wins over red
// wins over green, so one corrupt record is never averaged away by clean ones.
fn set_mode(lock: &str) -> i32 {
    let records = match walk::glob_entries(&format!("{}/*.run", lock)) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}: {}", NAME, e);
            return exit::INPUT;
        }
    };
    let mut corrupt: Vec<String> = Vec::new();
    let mut blocking: Vec<String> = Vec::new();

    for rec in &records {
        match verdict(std::path::Path::new(rec)) {
            Err(e) => return probe_failed(e),
            Ok(Verdict::Corrupt) => corrupt.push(rec.clone()),
            Ok(Verdict::Free) | Ok(Verdict::Dead { .. }) => {}
            Ok(Verdict::Live { pid, run_key, leg }) => blocking.push(format!(
                "{}: {}: the producer for run key '{}' is still running (pid {}){}",
                NAME,
                rec,
                run_key,
                pid,
                witness(leg)
            )),
        }
    }

    if !corrupt.is_empty() {
        for rec in &corrupt {
            eprintln!(
                "{}: {} carries no readable 'pid=<n> run=<key>[ handoff=<path>]' record",
                NAME, rec
            );
        }
        return exit::INPUT;
    }

    if !blocking.is_empty() {
        for line in &blocking {
            println!("{}", line);
        }
        println!("  help: wait for each run named above on its own artifact, or on its pid with '{}' — it is still writing, so anything read now can change underneath you. The loop also ends at '<n>', your own limit in seconds, so run this check again after it. Where the pid is gone the record is a statement of fact that has become false, and deleting that .run file retracts it", evidence::WAIT_PID);
        return 1;
    }

    if records.is_empty() {
        println!(
            "PRODUCER-LIVENESS: clean (not applicable: no '*.run' record under {} — nothing in flight)",
            lock
        );
    } else {
        println!(
            "PRODUCER-LIVENESS: clean ({} '*.run' record(s) under {}, none naming a live pid — no producer in flight)",
            records.len(),
            lock
        );
    }
    0
}

// spec: evidence-kit/SPEC.md §check-producer-liveness — the single-path mode, left exactly as it
// is: one path, one writer, and the two modes told apart by the argument being a directory
fn path_mode(lock: &str) -> i32 {
    match verdict(std::path::Path::new(lock)) {
        Err(e) => probe_failed(e),
        Ok(Verdict::Corrupt) => {
            eprintln!(
                "{}: {} carries no readable 'pid=<n> run=<key>[ handoff=<path>]' record",
                NAME, lock
            );
            exit::INPUT
        }
        Ok(Verdict::Free) => {
            println!(
                "PRODUCER-LIVENESS: clean (not applicable: no producer lock at {} — nothing in flight)",
                lock
            );
            0
        }
        Ok(Verdict::Live { pid, run_key, leg }) => {
            println!(
                "{}: {}: the evidence producer for run key '{}' is still running (pid {}){}",
                NAME,
                lock,
                run_key,
                pid,
                witness(leg)
            );
            println!("  help: wait for that --run-validate run to finish, '{}' — it is still writing the evidence manifest, so anything read now can change underneath you. The loop also ends at '<n>', your own limit in seconds, so run this check again after it. If pid {} is gone, the lock is stale and deleting {} clears it", evidence::WAIT_PID.replace("<pid>", &pid), pid, lock);
            1
        }
        Ok(Verdict::Dead { pid, run_key }) => {
            println!(
                "PRODUCER-LIVENESS: clean (lock at {} names {} for run key '{}' — no producer in flight)",
                lock,
                dead_pid(&pid),
                run_key
            );
            0
        }
    }
}

pub fn run(args: &[String]) -> i32 {
    // spec: evidence-kit/SPEC.md §check-producer-liveness — the `[lock-file]` positional over the
    // knob; every argument past the first is ignored, so the entry hook's trailing `<queue> <state>`
    // passes through
    let lock = match args.first().filter(|a| !a.is_empty()) {
        Some(a) => a.clone(),
        None => match walk::knob_scalar("EVIDENCE_KIT_LOCK_FILE") {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{}: {}", NAME, e);
                return exit::REFUSED;
            }
        },
    };

    if std::path::Path::new(&lock).is_dir() {
        set_mode(&lock)
    } else {
        path_mode(&lock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence::lock_read;

    fn scratch(name: &str) -> crate::scratch::Scratch {
        let d = crate::scratch::temp(format!(
            "checkwright-liveness.{}.{}",
            std::process::id(),
            name
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("cannot make the scratch dir");
        d
    }

    // spec: evidence-kit/SPEC.md §The producer-liveness lock — the record grammar's negative arms
    #[test]
    fn the_record_grammar_admits_only_a_whole_well_formed_line() {
        let d = scratch("grammar");
        let cases: &[(&str, &str, bool)] = &[
            ("ok", "pid=1234 run=alpha\n", true),
            ("no-newline", "pid=1234 run=alpha", false),
            ("empty", "", false),
            ("garbage", "garbage\n", false),
            ("zero-pid", "pid=0 run=alpha\n", false),
            ("leading-zero", "pid=0123 run=alpha\n", false),
            ("two-spaces", "pid=1234  run=alpha\n", false),
            ("no-run-field", "pid=1234 alpha\n", false),
            ("empty-run-key", "pid=1234 run=\n", false),
            ("trailing-space", "pid=1234 run=alpha \n", false),
            ("carriage-return", "pid=1234 run=alpha\r\n", false),
            ("handoff-relative", "pid=1234 run=alpha handoff=h\n", false),
            ("handoff-empty", "pid=1234 run=alpha handoff=\n", false),
        ];
        let abs = d.join("h");
        let abs = abs.to_str().expect("the scratch dir is not UTF-8");
        let handoff = format!("pid=1234 run=alpha handoff={}\n", abs);
        let unterminated = format!("pid=1234 run=alpha handoff={}", abs);
        let owned: Vec<(&str, &str, bool)> = vec![
            ("handoff-absolute", handoff.as_str(), true),
            ("handoff-unterminated", unterminated.as_str(), false),
        ];
        let cases: Vec<&(&str, &str, bool)> = cases.iter().chain(owned.iter()).collect();
        for (name, body, wellformed) in cases {
            let p = d.join(name);
            std::fs::write(&p, body).expect("cannot write the case");
            let held = matches!(lock_read(&p), LockRead::Held { .. });
            assert_eq!(
                held, *wellformed,
                "the record grammar read '{}' as {} — a record read wrong is a lock treated as \
                 free or a free slot treated as corruption",
                name, held
            );
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: evidence-kit/SPEC.md §check-producer-liveness — an absent lock is green, never the
    // exit 3 an unreadable or unparseable one takes
    #[test]
    fn an_absent_lock_is_free_and_never_corruption() {
        let d = scratch("absent");
        assert!(matches!(lock_read(&d.join("nope")), LockRead::Absent));
        assert!(matches!(lock_read(&d), LockRead::Absent));
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: evidence-kit/SPEC.md §The producer-liveness lock — a pid that is not a positive decimal
    // reads gone before any leg is asked
    #[test]
    fn a_pid_that_is_not_a_pid_is_dead_without_a_spawn() {
        for bad in ["", "0", "01", "12x", " 12", "abc", "-1"] {
            assert!(
                !evidence::pid_alive(bad).unwrap_or(true),
                "the pid predicate accepted {:?}, so a malformed record would probe a process",
                bad
            );
        }
    }

    // spec: evidence-kit/SPEC.md §check-producer-liveness — the liveness leg answers for a process
    // this test owns, the arm the fixture pair can only reach as init; it asks as another reader,
    // since a reader's own pid is never held
    #[test]
    fn the_liveness_leg_answers_for_a_live_process_and_a_dead_one() {
        let own = std::process::id();
        assert!(
            evidence::pid_held_for_reader(&own.to_string(), own.wrapping_add(1))
                .expect("the pid probe could not answer")
                .is_some(),
            "the probe read this very process as dead to another reader"
        );
        assert!(
            !evidence::pid_alive("2147483646").expect("the pid probe could not answer"),
            "the probe read a pid past the system maximum as alive"
        );
    }

    // spec: evidence-kit/SPEC.md §The producer-liveness lock — a record naming the reader's own pid
    // is a recycled id and reads gone, where the same pid reads held to any other reader
    #[cfg(unix)]
    #[test]
    fn the_readers_own_pid_is_never_a_held_reading() {
        let own = std::process::id().to_string();
        assert!(
            !evidence::pid_alive(&own).expect("the pid probe could not answer"),
            "the probe read its own reader as a live producer"
        );
        assert_eq!(dead_pid(&own), format!("this reader's own pid {}, a recycled id,", own));
        assert_eq!(dead_pid("2147483646"), "dead pid 2147483646");
    }

    // spec: evidence-kit/SPEC.md §The producer-liveness lock — EPERM is held: init exists under
    // any uid, so an unprivileged run reaches it only through that reading
    #[cfg(unix)]
    #[test]
    fn a_process_that_is_not_ours_reads_alive() {
        assert!(
            evidence::pid_alive("1").expect("the pid probe could not answer"),
            "the probe read init as dead, so a producer under another uid would read free"
        );
    }

    // spec: evidence-kit/SPEC.md §The producer-liveness lock — a pid past the pid type's width reads
    // gone unprobed
    #[cfg(unix)]
    #[test]
    fn a_pid_past_the_pid_width_is_dead() {
        assert!(!evidence::pid_alive("99999999999").unwrap_or(true));
    }
}
