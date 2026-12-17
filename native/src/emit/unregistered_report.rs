// spec: gate-sdk/SPEC.md §unregistered-report — each member the registry declares `# unregistered:`
// run alone, its result read beside the stated reason; the measurement and the measured reason's one
// writer and one reader live here, and `init` measures a new member by the same functions
use crate::exit::{self, Fault};
use crate::{proc, programs, registry, sarif, walk};
use std::path::Path;

pub const USAGE: &str = "usage: --unregistered-report (takes no operand; run it at the repository's top level)";

const MEASURED: &str = "measured at v";
const NOT_STARTED: &str = "not measured: the gate binary did not start";
const NOT_MEASURED_EXIT: &str = "not measured: exit ";

// spec: installer/SPEC.md §Payload recipes — one member run alone through the sole-name door by the
// binary named, with no terminal: its kind and exit, else why it has none; the SARIF locator is
// blanked, so a measurement never overwrites a battery's log
pub fn measure(root: &Path, binary: &Path, gate: &str) -> String {
    let bin = programs::CHECKWRIGHT_GATES.at(binary.to_string_lossy().into_owned());
    let env = [(sarif::KNOB.to_string(), String::new())];
    match proc::run_with_env_in(&bin, &["--run", "--json", "--only", gate], &env, Some(root)) {
        Err(_) => NOT_STARTED.to_string(),
        Ok(out) => {
            member_result(out.streams().0, gate).unwrap_or_else(|| format!("{}{}", NOT_MEASURED_EXIT, out.reported_code()))
        }
    }
}

// spec: installer/SPEC.md §Payload recipes — the member's record in the run's JSON document
fn member_result(json: &[u8], gate: &str) -> Option<String> {
    let doc: serde_json::Value = serde_json::from_slice(json).ok()?;
    let member = doc.get("members")?.as_array()?.iter().find(|m| m.get("name").and_then(|n| n.as_str()) == Some(gate))?;
    Some(format!("{}, exit {}", member.get("kind")?.as_str()?, member.get("exit")?.as_i64()?))
}

// spec: installer/SPEC.md §Payload recipes — a member's record is `<kind>, exit <n>`
pub fn is_record(result: &str) -> bool {
    let Some((kind, code)) = result.split_once(", exit ") else { return false };
    !kind.is_empty() && kind.bytes().all(|b| b.is_ascii_alphabetic()) && is_code(code)
}

fn is_code(code: &str) -> bool {
    !code.is_empty() && code.bytes().all(|b| b.is_ascii_digit())
}

// spec: gate-sdk/SPEC.md §unregistered-report — every result `measure` returns, and nothing longer
fn is_result(result: &str) -> bool {
    is_record(result) || result == NOT_STARTED || result.strip_prefix(NOT_MEASURED_EXIT).is_some_and(is_code)
}

// spec: gate-sdk/SPEC.md §unregistered-report — the measured reason's one writer
pub fn measured_reason(version: &str, result: &str) -> String {
    format!("{}{}: {}", MEASURED, version, result)
}

// spec: gate-sdk/SPEC.md §unregistered-report — its one reader: the result a reason states, where the
// reason is the measured form and nothing else
pub fn stated_result(reason: &str) -> Option<&str> {
    let (version, result) = reason.strip_prefix(MEASURED)?.split_once(": ")?;
    (!version.is_empty() && !version.contains(char::is_whitespace) && is_result(result)).then_some(result)
}

// spec: gate-sdk/SPEC.md §unregistered-report — the three words a declaration can read
fn word(reason: &str, result: &str) -> &'static str {
    match stated_result(reason) {
        Some(stated) if stated == result => "holds",
        Some(_) => "moved",
        None => "review",
    }
}

fn report(list: &str, declared: &[(String, String)], measured: impl Fn(&str) -> String) -> (i32, String) {
    if declared.is_empty() {
        return (0, format!("unregistered-report: {} declares no member unregistered\n", list));
    }
    let (mut out, mut holds, mut moved, mut review) = (String::new(), 0, 0, 0);
    for (gate, reason) in declared {
        let result = measured(gate);
        let w = word(reason, &result);
        match w {
            "holds" => holds += 1,
            "moved" => moved += 1,
            _ => review += 1,
        }
        out.push_str(&format!("{} {} — {} — {}\n", w, gate, result, reason));
    }
    if moved > 0 {
        out.push_str(&format!(
            "  help: for each gate that moved, register it in {}, or replace its reason with the one that now holds\n",
            list
        ));
    }
    out.push_str(&format!("unregistered-report: {} holds, {} moved, {} review\n", holds, moved, review));
    (i32::from(moved > 0), out)
}

fn read() -> Result<(i32, String), Fault> {
    walk::toplevel_opt().map_err(Fault::tool)?.ok_or_else(|| Fault::input("not inside a git repository"))?;
    let list = registry::list_path(&walk::knob_refused("GATE_SDK_GATES_DIR")?);
    let text =
        std::fs::read_to_string(&list).map_err(|e| Fault::input(format!("cannot read the registry {}: {}", list, e)))?;
    let image = proc::self_image().map_err(|e| Fault::tool(format!("cannot name the running binary: {}", e)))?;
    Ok(report(&list, &registry::unregistered_declarations(&text), |g| measure(Path::new("."), &image, g)))
}

pub fn run(args: &[String]) -> i32 {
    if let Some(a) = args.first() {
        eprintln!("unregistered-report: unexpected operand '{}'\n{}", a, USAGE);
        return exit::USAGE;
    }
    match read() {
        Ok((code, out)) => {
            print!("{}", out);
            code
        }
        Err(e) => {
            eprintln!("unregistered-report: {} — nothing was run", e);
            e.status()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_member_record_is_read_from_the_run_document() {
        let doc = br#"{"members":[{"exit":1,"kind":"fail","name":"check-added"}]}"#;
        assert_eq!(member_result(doc, "check-added").as_deref(), Some("fail, exit 1"));
        assert_eq!(member_result(doc, "check-other"), None);
        assert_eq!(member_result(br#"{"error":"refused"}"#, "check-added"), None);
    }

    #[test]
    fn only_a_member_record_is_a_measured_result() {
        assert!(is_record("pass, exit 0"));
        assert!(is_record("notApplicable, exit 0"));
        assert!(is_record("fail, exit 1"));
        assert!(!is_record("not measured: exit 3"));
        assert!(!is_record(NOT_STARTED));
        assert!(!is_record(""));
        assert!(!is_record("measured fine"));
        assert!(!is_record("fail, exit"));
        assert!(!is_record(", exit 1"));
        assert!(!is_record("fail, exit 1 and more"));
    }

    // spec: gate-sdk/SPEC.md §unregistered-report — whatever the writer writes the reader reads back,
    // and one added word leaves it a reason for a person
    #[test]
    fn the_reader_takes_back_what_the_writer_wrote_and_nothing_longer() {
        for result in ["pass, exit 0", "fail, exit 1", "not measured: exit 3", NOT_STARTED] {
            let reason = measured_reason("1.2.3", result);
            assert_eq!(stated_result(&reason), Some(result));
            assert_eq!(stated_result(&format!("{}, and we keep it out", reason)), None);
            assert_eq!(stated_result(&format!("we keep it out, {}", reason)), None);
        }
        assert_eq!(stated_result("measured at v: pass, exit 0"), None);
        assert_eq!(stated_result("measured at v1.2.3 pass, exit 0"), None);
        assert_eq!(stated_result("measured at v1.2.3 by hand: pass, exit 0"), None);
        assert_eq!(stated_result("not measured: exit "), None);
    }

    #[test]
    fn each_declaration_reads_one_word_and_only_a_moved_one_is_a_one() {
        let d = |g: &str, r: &str| (g.to_string(), r.to_string());
        let same = [d("check-a", "measured at v1.0.0: pass, exit 0"), d("check-b", "ours")];
        let (code, out) = report("g/gates.list", &same, |_| "pass, exit 0".to_string());
        assert_eq!(code, 0);
        assert_eq!(
            out,
            "holds check-a — pass, exit 0 — measured at v1.0.0: pass, exit 0\nreview check-b — pass, exit 0 — ours\nunregistered-report: 1 holds, 0 moved, 1 review\n"
        );
        let (code, out) = report("g/gates.list", &same, |_| "fail, exit 1".to_string());
        assert_eq!(code, 1);
        assert!(out.starts_with("moved check-a — fail, exit 1 — measured at v1.0.0: pass, exit 0\nreview check-b"), "{}", out);
        assert!(out.ends_with("unregistered-report: 0 holds, 1 moved, 1 review\n"), "{}", out);
        let (code, out) = report("g/gates.list", &[], |_| unreachable!("nothing is declared"));
        assert_eq!((code, out.as_str()), (0, "unregistered-report: g/gates.list declares no member unregistered\n"));
    }
}
