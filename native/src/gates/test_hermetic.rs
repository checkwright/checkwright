// spec: gate-sdk/SPEC.md §check-test-hermetic — a bespoke test is pinned to kit defaults and a
// credential-managing smoke script cannot reach the ambient credential
use crate::exit;
use crate::shell_lines::{self, Command, Options, ParseError, Word};
use crate::walk;
use std::collections::BTreeSet;
use std::path::Path;

const PIN: &str = "_CRED_FILE=";
const OWN_BIN: &str = "SMOKE_KIT_ROOT/bin/";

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

// spec: gate-sdk/SPEC.md §check-test-hermetic — a named directory is an operand the scan owes a
// verdict on: absent it is refused, unreached it is input
fn named_dir(d: &str) -> Result<(), i32> {
    match std::fs::metadata(d) {
        Ok(m) if m.is_dir() => Ok(()),
        Err(e) if !exit::names_nothing(&e) => {
            eprintln!(
                "check-test-hermetic: cannot reach the named directory {} ({}) — the check could not run; treating as failure (not clean)",
                d, e
            );
            Err(exit::INPUT)
        }
        _ => {
            eprintln!("check-test-hermetic: no such directory: {}", d);
            Err(exit::REFUSED)
        }
    }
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

    for d in dirs {
        named_dir(d)?;
    }
    let mut files: Vec<String> = Vec::new();
    for d in &scan_dirs {
        match walk::glob_files(Path::new(d), &["*.test.sh".to_string()]) {
            Ok(hits) if hits.is_empty() && !dirs.is_empty() => {
                eprintln!("check-test-hermetic: no *.test.sh under: {}", d);
                return Err(exit::REFUSED);
            }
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

fn base(w: &Word) -> &str {
    w.value.rsplit(['/', '\\']).next().unwrap_or_default()
}

fn is_pin(assignment: &str) -> bool {
    assignment.split_once('=').is_some_and(|(name, _)| name.ends_with("_CRED_FILE"))
}

// spec: gate-sdk/SPEC.md §check-test-hermetic — the pin reaches the call from its own command alone:
// the assignment prefix, or an assignment word of an `env` in front of the call
fn pinned(c: &Command, call: &Word) -> bool {
    let front: Vec<&Word> = c.args().filter(|w| w.start < call.start).collect();
    let by_env = |at: usize| {
        let mut words = front[at + 1..].iter().map(|w| w.value.as_str());
        while let Some(w) = words.next() {
            match w {
                "-u" | "--unset" | "-C" | "--chdir" => {
                    words.next();
                }
                _ if is_pin(w) => return true,
                _ if w.starts_with('-') || w.contains('=') => {}
                _ => return false,
            }
        }
        false
    };
    c.prefix().any(|w| is_pin(&w.raw)) || (0..front.len()).any(|i| base(front[i]) == "env" && by_env(i))
}

// spec: gate-sdk/SPEC.md §check-test-hermetic — the line of each command naming an own-kit bin and
// each credential-reading front-end call with no pin; a substitution's call is its own command, which
// no outer pin reaches, and a backtick span is read as a script of its own
fn unpinned(text: &str, first: usize) -> Result<BTreeSet<usize>, ParseError> {
    let at_line = |n: usize| first + n - 1;
    let script = shell_lines::read(text, &Options { body: &[], pipefail: false })
        .map_err(|e| ParseError { line: at_line(e.line) })?;
    let mut out = BTreeSet::new();
    for c in &script.commands {
        let mut words = c.args().skip_while(|w| crate::hook::FRONT_ENDS.iter().all(|f| *f != base(w)));
        let (Some(call), Some(arm)) = (words.next(), words.next()) else { continue };
        if reads_credential(&arm.value, words.next().map(|w| w.value.as_str())) && !pinned(c, call) {
            out.insert(at_line(call.line));
        }
    }
    for (at, _) in text.match_indices(OWN_BIN) {
        if script.ticks.iter().any(|t| t.start <= at && at < t.end) {
            continue;
        }
        let owner = script
            .commands
            .iter()
            .flat_map(|c| c.words.iter().map(move |w| (c, w)))
            .filter(|(_, w)| w.start <= at && at < w.end)
            .min_by_key(|(_, w)| w.end - w.start);
        // spec: gate-sdk/SPEC.md §check-test-hermetic — a mention that is no word of a command, and one
        // inside a quoted script, is held by a pin on its physical line
        let mut span = text[..at].rfind('\n').map_or(0, |n| n + 1)..text[at..].find('\n').map_or(text.len(), |n| at + n);
        if let Some((_, w)) = owner {
            span = span.start.max(w.start)..span.end.min(w.end);
        }
        let by_text = owner.map_or(true, |(_, w)| w.whole_quote) && text[span].contains(PIN);
        if !by_text && !owner.is_some_and(|(c, w)| pinned(c, w)) {
            out.insert(at_line(1 + text[..at].matches('\n').count()));
        }
    }
    for t in &script.ticks {
        out.extend(unpinned(&t.text, at_line(t.line))?);
    }
    Ok(out)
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
    for d in dirs {
        named_dir(d)?;
    }
    for d in &smoke_dirs {
        let before = out.smoke_total;
        for name in ["install.sh", "violation.sh"] {
            let f = format!("{}/{}", d, name);
            if matches!(exit::lookup(Path::new(&f)), exit::Lookup::Absent) {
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
            match unpinned(&text, 1) {
                Ok(lines) => leaky.extend(lines.iter().map(|n| format!("{}:{}", f, n))),
                Err(e) => unparsed.push(format!("{}:{}: [LINT-PARSE] unparseable span", f, e.line)),
            }
        }
        if !dirs.is_empty() && out.smoke_total == before {
            eprintln!("check-test-hermetic: neither install.sh nor violation.sh in: {}", d);
            return Err(exit::REFUSED);
        }
    }

    if !leaky.is_empty() {
        println!("check-test-hermetic: credential-managing smoke script(s) invoke an own-kit bin");
        println!("($SMOKE_KIT_ROOT/bin/…) or a run-gates arm that reads a credential");
        println!("with no *_CRED_FILE= pin on the call's own command — the call resolves its");
        println!("credential file from the ambient $HOME/.claude, so the smoke reads live");
        println!("credential state (gate-sdk/SPEC.md §check-test-hermetic):");
        for f in &leaky {
            println!("  {}", f);
        }
        println!("  help: prefix the invocation with a hermetic pin to an absent path, e.g.");
        println!("        <KIT>_CRED_FILE=\"$pp/absent.json\" bash \"$SMOKE_KIT_ROOT/bin/…\" …");
        println!("  (an absent path zeroes the login timestamp so no ambient auth event leaks in;");
        println!("  a pin on another command of the line, or outside a call's $( ), does not reach it),");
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

    // spec: gate-sdk/SPEC.md §check-test-hermetic — a named directory with nothing to judge is never
    // clean, alone or beside one that has something
    #[test]
    fn a_named_directory_with_nothing_to_judge_is_refused() {
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("cw-hermetic-named-{}", std::process::id()));
        let at = |n: &str| walk::child(&base, n).display().to_string();
        for d in ["empty", "smoke", "tests"] {
            std::fs::create_dir_all(base.join(d)).expect("cannot make the fixture dir");
        }
        std::fs::write(base.join("smoke/install.sh"), "true\n").expect("cannot write the smoke script");
        std::fs::write(base.join("tests/a.test.sh"), "# hermetic-exempt: x\n").expect("cannot write the test");
        let smoke = |dirs: &[&str]| {
            let args: Vec<String> = std::iter::once("--smoke".to_string()).chain(dirs.iter().map(|d| at(d))).collect();
            run(&args)
        };
        let tests = |dirs: &[&str]| run(&dirs.iter().map(|d| at(d)).collect::<Vec<_>>());
        assert_eq!(smoke(&["smoke"]), 0);
        assert_eq!(tests(&["tests"]), 0);
        for dirs in [&["gone"][..], &["empty"], &["smoke/install.sh"], &["smoke", "gone"], &["smoke", "empty"]] {
            assert_eq!(smoke(dirs), exit::REFUSED, "{:?}", dirs);
        }
        for dirs in [&["gone"][..], &["empty"], &["tests", "gone"], &["tests", "empty"]] {
            assert_eq!(tests(dirs), exit::REFUSED, "{:?}", dirs);
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("loop", base.join("loop")).expect("cannot link the fixture");
            assert_eq!(smoke(&["loop"]), exit::INPUT);
            assert_eq!(tests(&["loop"]), exit::INPUT);
        }
        std::fs::remove_dir_all(&base).ok();
    }

    fn lines(text: &str) -> Vec<usize> {
        unpinned(text, 1).expect("reads").into_iter().collect()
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
        ] {
            assert!(lines(free).is_empty(), "{}", free);
        }
    }

    // spec: gate-sdk/SPEC.md §check-test-hermetic — the pin sits on the call's own command, for either
    // call form; `@` stands for each form's call
    #[test]
    fn a_pin_reaches_its_own_command_alone() {
        for call in ["bash \"$SDK/bin/run-gates.sh\" --usage-poll", "bash \"$SMOKE_KIT_ROOT/bin/poller.sh\""] {
            for (shape, red) in [
                ("KIT_CRED_FILE=/nonexistent true; @", 1),
                ("DELEGATION_KIT_CRED_FILE=/nonexistent bash run-gates.sh --usage-verdict |\n  @", 2),
                ("DELEGATION_KIT_CRED_FILE=\"$p/none\" true &&\n  @", 2),
                ("A_CRED_FILE=x; @", 1),
                ("@ A_CRED_FILE=x", 1),
                ("'A_CRED_FILE=x' @", 1),
                ("B=\"A_CRED_FILE=x\" @", 1),
                ("env B=1 true A_CRED_FILE=x @", 1),
                ("env -u A_CRED_FILE=x @", 1),
                ("A_CRED_FILE=x echo \"$(@)\"", 1),
                ("env A_CRED_FILE=x echo $(@)", 1),
                ("A_CRED_FILE=x v=$(@)", 1),
                ("A_CRED_FILE=x cat <(@)", 1),
                ("A_CRED_FILE=x echo `@`", 1),
                ("true\nv=`\n@`", 3),
            ] {
                let text = shape.replace('@', call);
                assert_eq!(lines(&text), [red], "{}", text);
            }
            for shape in [
                "A_CRED_FILE=x @",
                "B=1 A_CRED_FILE=\"$p/none\" C=2 @",
                "if ! A_CRED_FILE=x @; then :; fi",
                "A_CRED_FILE=x timeout 5 @",
                "A_CRED_FILE=x \\\n  B=y \\\n  @",
                "env A_CRED_FILE=x @",
                "timeout 5 /usr/bin/env -i -u B C=1 \"A_CRED_FILE=$p\" \\\n  @",
                "v=\"$(A_CRED_FILE=x @)\"",
                "v=`A_CRED_FILE=x @`",
                "true; (A_CRED_FILE=x @ | cat)",
            ] {
                let text = shape.replace('@', call);
                assert!(lines(&text).is_empty(), "{}", text);
            }
        }
    }

    // spec: gate-sdk/SPEC.md §check-test-hermetic — a quoted script is one word, held by its command's
    // pin or by one on the mention's own line inside it, and a mention outside every command by its line
    #[test]
    fn a_mention_in_a_quoted_script_or_outside_a_command_is_held_by_line() {
        for (text, red) in [
            ("bash -c 'bash $SMOKE_KIT_ROOT/bin/p'", 1),
            ("A_CRED_FILE=x true; bash -c 'bash $SMOKE_KIT_ROOT/bin/p'", 1),
            ("bash -c 'A_CRED_FILE=x true\nbash $SMOKE_KIT_ROOT/bin/p'", 2),
            ("bash <<EOF\nbash $SMOKE_KIT_ROOT/bin/p\nEOF", 2),
        ] {
            assert_eq!(lines(text), [red], "{}", text);
        }
        for text in [
            "A_CRED_FILE=x bash -c 'true\nbash $SMOKE_KIT_ROOT/bin/p'",
            "bash -c 'A_CRED_FILE=x bash $SMOKE_KIT_ROOT/bin/p'",
            "bash <<EOF\nA_CRED_FILE=x bash $SMOKE_KIT_ROOT/bin/p\nEOF",
        ] {
            assert!(lines(text).is_empty(), "{}", text);
        }
        assert_eq!(unpinned("true\nv=`echo \\'`\nw=`\necho 'open`", 1).err(), Some(ParseError { line: 4 }));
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
