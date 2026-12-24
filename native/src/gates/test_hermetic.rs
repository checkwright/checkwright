// spec: gate-sdk/SPEC.md §check-test-hermetic — a bespoke test is pinned to kit defaults and a
// credential-managing smoke script cannot reach the ambient credential
use crate::exit;
use crate::shell_lines::{self, Options, Script, Word};
use crate::walk;
use std::collections::BTreeSet;
use std::path::Path;

const PIN: &str = "_CRED_FILE=";

// spec: gate-sdk/SPEC.md §check-test-hermetic — `^#[[:space:]]*hermetic-exempt:`, hand-written
// because the pattern is a kit literal the rule owns rather than a consumer-configured ERE the
// rule interprets
pub fn has_marker(text: &str, marker: &str) -> bool {
    text.lines().any(|l| {
        let Some(rest) = l.strip_prefix('#') else {
            return false;
        };
        rest.trim_start_matches([' ', '\t', '\r', '\x0b', '\x0c'])
            .starts_with(marker)
    })
}

struct Outcome {
    fail: bool,
    tests_total: usize,
    smoke_total: usize,
}

// assertion A: every bespoke gate-tests/*.test.sh sources lib/test-hermetic.sh or carries a
// `# hermetic-exempt:` marker
fn scan_tests(dirs: &[String], out: &mut Outcome) -> Result<(), i32> {
    let scan_dirs: Vec<String> = if !dirs.is_empty() {
        dirs.to_vec()
    } else {
        match walk::kit_roots_abs() {
            Ok(v) => v.into_iter().map(|k| format!("{}/gate-tests", k)).collect(),
            Err(e) => {
                eprintln!("check-test-hermetic: {}", e);
                return Err(exit::REFUSED);
            }
        }
    };

    let mut files: Vec<String> = Vec::new();
    for d in &scan_dirs {
        match walk::glob_files(Path::new(d), &["*.test.sh".to_string()]) {
            Ok(hits) => files.extend(hits.iter().map(|p| p.display().to_string())),
            Err(e) => {
                eprintln!(
                    "check-test-hermetic: {} — the check could not run; treating as failure (not clean)",
                    e
                );
                return Err(exit::INPUT);
            }
        }
    }
    if files.is_empty() {
        eprintln!(
            "check-test-hermetic: no *.test.sh under: {}",
            scan_dirs.join(" ")
        );
        return Err(exit::REFUSED);
    }

    let mut leaky: Vec<String> = Vec::new();
    for f in &files {
        out.tests_total += 1;
        let text = match std::fs::read(f) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => {
                eprintln!(
                    "check-test-hermetic: cannot read {} ({}) — the check could not run; treating as failure (not clean)",
                    f, e
                );
                return Err(exit::INPUT);
            }
        };
        if text.contains("lib/test-hermetic.sh") {
            continue;
        }
        if has_marker(&text, "hermetic-exempt:") {
            continue;
        }
        leaky.push(f.clone());
    }

    if !leaky.is_empty() {
        println!("check-test-hermetic: bespoke test(s) neither source lib/test-hermetic.sh nor");
        println!("carry a '# hermetic-exempt:' marker (gate-sdk/SPEC.md §check-test-hermetic — a");
        println!("test on the invoker's cwd config can green wrongly on the consumer's posture):");
        for f in &leaky {
            println!("  {}", f);
        }
        println!("  help: source the bootstrap as the test's first act —");
        println!("        source \"$(dirname \"${{BASH_SOURCE[0]}}\")/../../gate-sdk/lib/test-hermetic.sh\"");
        println!("  (per-case config overrides after the source still win by ordering), OR add a");
        println!("  '# hermetic-exempt: <reason>' line for a test that proves hermeticity otherwise.");
        out.fail = true;
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §check-test-hermetic — an arm reads a credential where its own row declares
// a `*_CRED_FILE` knob: an `--emit` call by the named emitter's row, a `--hook` call by the member's
fn reads_credential(arm: &str, operand: Option<&str>) -> bool {
    let knobs = match (arm, operand) {
        ("--hook", member) => member.and_then(crate::hook::knobs),
        ("--emit", Some(name)) => crate::emit::knobs(&format!("--emit-{}", name)),
        _ => crate::emit::knobs(arm),
    };
    knobs.is_some_and(|k| k.iter().any(|n| n.ends_with("_CRED_FILE")))
}

fn is_front_end(w: &Word) -> bool {
    w.value.rsplit(['/', '\\']).next().is_some_and(|base| crate::hook::FRONT_ENDS.contains(&base))
}

// spec: gate-sdk/SPEC.md §check-test-hermetic — the line of each own-kit bin call and each
// credential-reading front-end call whose logical line carries no pin
fn unpinned(text: &str, script: &Script) -> BTreeSet<usize> {
    let own_bin = text
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains("SMOKE_KIT_ROOT/bin/") && !l.contains(PIN))
        .map(|(n, _)| n + 1);
    let front_end = script.commands.iter().filter_map(|c| {
        let mut words = c.args().skip_while(|w| !is_front_end(w));
        let call = words.next()?;
        let arm = words.next()?;
        reads_credential(&arm.value, words.next().map(|w| w.value.as_str())).then_some(call.line)
    });
    let pinned = |line: usize| {
        script
            .logicals
            .iter()
            .any(|l| l.first <= line && line <= l.last && script.code(l.start, l.end).contains(PIN))
    };
    own_bin.chain(front_end).filter(|n| !pinned(*n)).collect()
}

// assertion B: a credential-managing smoke script (one that assigns *_CRED_FILE) must pin every
// own-kit bin call ("$SMOKE_KIT_ROOT/bin/*") and every front-end call whose arm reads a credential
// to a *_CRED_FILE path, else the call resolves its credential file from the ambient ~/.claude
fn scan_smoke(dirs: &[String], out: &mut Outcome) -> Result<(), i32> {
    let smoke_dirs: Vec<String> = if !dirs.is_empty() {
        dirs.to_vec()
    } else {
        match walk::kit_roots_abs() {
            Ok(v) => v
                .into_iter()
                .map(|k| format!("{}/smoke", k))
                .filter(|d| Path::new(d).is_dir())
                .collect(),
            Err(e) => {
                eprintln!("check-test-hermetic: {}", e);
                return Err(exit::REFUSED);
            }
        }
    };

    let mut leaky: Vec<String> = Vec::new();
    let mut unparsed: Vec<String> = Vec::new();
    for d in &smoke_dirs {
        for name in ["install.sh", "violation.sh"] {
            let f = format!("{}/{}", d, name);
            if !Path::new(&f).exists() {
                continue;
            }
            let text = match std::fs::read(&f) {
                Ok(b) => String::from_utf8_lossy(&b).into_owned(),
                Err(_) => {
                    eprintln!("check-test-hermetic: unreadable smoke script: {}", f);
                    return Err(exit::INPUT);
                }
            };
            out.smoke_total += 1;
            if has_marker(&text, "hermetic-exempt:") {
                continue;
            }
            if !text.contains(PIN) {
                continue;
            }
            match shell_lines::read(&text, &Options { body: &[], pipefail: false }) {
                Ok(script) => leaky.extend(unpinned(&text, &script).iter().map(|n| format!("{}:{}", f, n))),
                Err(e) => unparsed.push(format!("{}:{}: [LINT-PARSE] unparseable span", f, e.line)),
            }
        }
    }

    if !leaky.is_empty() {
        println!("check-test-hermetic: credential-managing smoke script(s) invoke an own-kit bin");
        println!("($SMOKE_KIT_ROOT/bin/…) or a run-gates arm that reads a credential");
        println!("with no *_CRED_FILE= pin on the line — the call resolves its credential file");
        println!("from the ambient $HOME/.claude, so the smoke reads live credential state");
        println!("(gate-sdk/SPEC.md §check-test-hermetic):");
        for f in &leaky {
            println!("  {}", f);
        }
        println!("  help: prefix the invocation with a hermetic pin to an absent path, e.g.");
        println!("        <KIT>_CRED_FILE=\"$pp/absent.json\" bash \"$SMOKE_KIT_ROOT/bin/…\" …");
        println!("  (an absent path zeroes the login timestamp so no ambient auth event leaks in),");
        println!("  OR add a '# hermetic-exempt: <reason>' line for a script hermetic otherwise.");
        out.fail = true;
    }
    if !unparsed.is_empty() {
        for r in &unparsed {
            println!("{}", r);
        }
        eprintln!(
            "check-test-hermetic: {} smoke script(s) could not be parsed — the check could not run; treating as failure (not clean)",
            unparsed.len()
        );
        return Err(exit::INPUT);
    }
    Ok(())
}

pub fn run(args: &[String]) -> i32 {
    // spec: gate-sdk/SPEC.md §check-test-hermetic — `--smoke` selects assertion B, any other
    // positional selects assertion A over the named dirs, and no argument runs both
    let (smoke_mode, tests_mode, rest): (bool, bool, Vec<String>) =
        match args.first().map(String::as_str) {
            Some("--smoke") => (true, false, args[1..].to_vec()),
            Some(_) => (false, true, args.to_vec()),
            None => (false, false, Vec::new()),
        };

    let mut out = Outcome {
        fail: false,
        tests_total: 0,
        smoke_total: 0,
    };

    if smoke_mode {
        if let Err(rc) = scan_smoke(&rest, &mut out) {
            return rc;
        }
    } else if tests_mode {
        if let Err(rc) = scan_tests(&rest, &mut out) {
            return rc;
        }
    } else {
        if let Err(rc) = scan_tests(&[], &mut out) {
            return rc;
        }
        if let Err(rc) = scan_smoke(&[], &mut out) {
            return rc;
        }
    }

    if out.fail {
        return 1;
    }
    println!(
        "TEST-HERMETIC: clean ({} bespoke test(s) pinned to kit defaults; {} smoke script(s) checked for ambient-credential leaks)",
        out.tests_total, out.smoke_total
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<usize> {
        let script = shell_lines::read(text, &Options { body: &[], pipefail: false }).expect("reads");
        unpinned(text, &script).into_iter().collect()
    }

    // spec: gate-sdk/SPEC.md §check-test-hermetic — the arm's own row decides, a hook member's by the
    // member and never by the union, and either front end's spelling is read
    #[test]
    fn a_front_end_call_is_held_by_its_own_arm_s_row() {
        for held in [
            "bash \"$SDK/bin/run-gates.sh\" --usage-verdict x",
            "bash gate-sdk/bin/run-gates.sh '--usage-poll'",
            "pwsh -File \"$SDK/bin/run-gates.ps1\" --statusline",
            "bash \"$SDK/bin/run-gates.sh\" --hook agent-budget-guard --observe",
            "v=\"$(cd x && bash \"$SDK/bin/run-gates.sh\" --usage-verdict)\"",
            "A_CRED_FILE=x true\nbash run-gates.sh --usage-poll",
        ] {
            assert_eq!(lines(held), [held.lines().count()], "{}", held);
        }
        for free in [
            "bash \"$SDK/bin/run-gates.sh\" --hook subagent-stop-liveness",
            "bash \"$SDK/bin/run-gates.sh\" --emit graph",
            "bash \"$SDK/bin/run-gates.sh\" \"$@\"",
            "bash \"$SDK/bin/run-gates.sh\" --hook \"$m\"",
            "bash \"$SDK/bin/run-gates.sh\"",
            "# bash run-gates.sh --usage-poll",
            "cat <<EOF\nbash run-gates.sh --usage-poll\nEOF",
            "A_CRED_FILE=x bash run-gates.sh --usage-poll",
            "A_CRED_FILE=x \\\n  B=y \\\n  bash run-gates.sh --usage-poll",
            "A_CRED_FILE=x \\\n  bash \"$SMOKE_KIT_ROOT/bin/poller.sh\"",
        ] {
            assert!(lines(free).is_empty(), "{}", free);
        }
        assert_eq!(lines("true\nbash \"$SMOKE_KIT_ROOT/bin/poller.sh\""), [2]);
    }

    #[test]
    fn the_marker_is_a_comment_leader_then_optional_space_then_the_token() {
        assert!(has_marker("# hermetic-exempt: reason\n", "hermetic-exempt:"));
        assert!(has_marker("#hermetic-exempt: reason\n", "hermetic-exempt:"));
        assert!(has_marker(
            "set -e\n#\thermetic-exempt: reason\n",
            "hermetic-exempt:"
        ));
        assert!(!has_marker(
            "  # hermetic-exempt: reason\n",
            "hermetic-exempt:"
        ));
        assert!(!has_marker(
            "echo hermetic-exempt: nope\n",
            "hermetic-exempt:"
        ));
    }
}
