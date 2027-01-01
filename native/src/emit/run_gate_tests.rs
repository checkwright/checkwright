// spec: gate-sdk/SPEC.md §run-gate-tests — the golden-fixture runner, an `Arm::Run`
// member: 0 clean, 1 a logic failure in a gate or a unit test, 2 a refused invocation, 3 a fixture
// tree or a case that could not be run — a grammar `Arm::Emit` cannot carry.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member rather than a hardcoded
// top-level flag, because the member is configured: a top-level flag has no row, so
// the knob-file derivation could not see the three knobs below.
use crate::output::clean_line;
use crate::{knobfile, knobs, proc, programs};
use crate::exit::{self, Fault};
use crate::walk;
use std::cell::Cell;
use std::path::Path;

pub const KNOBS: &[&str] = &[
    "GATE_SDK_TESTS_DIR",
    "GATE_SDK_TMP_DIR",
    "GATE_SDK_RUN_SCRATCH_DIR",
    "GATE_SDK_NATIVE_BIN",
];

const NAME: &str = "run-gate-tests";

const USAGE: &str = "usage: --run-gate-tests [--] [<tests-dir> [<checks-dir>...]]
  <tests-dir> defaults to GATE_SDK_TESTS_DIR; each <checks-dir> must exist, and the set replaces
  the resolved gate-declaration dirs. \"--\" ends option processing, so a path beginning with
  \"-\" is still reachable.";

// spec: gate-sdk/SPEC.md §run-gate-tests — the invoker-root resolutions, taken once before the
// pair loop: the gate-declaration dirs and the dispatch binary resolve here, while a case's knob
// *values* resolve inside the case dir.
struct Harness {
    sdk: String,
    bin: String,
    gate_dirs: Vec<String>,
    // spec: gate-sdk/SPEC.md §run-gate-tests — the absolutized binary is the shell form's
    // process-wide export: every child the runner spawns inherits it, so it rides both the case
    // invocation and the bespoke `*.test.sh` runs.
    exported: Vec<(String, String)>,
    case_tmp: String,
    case_run: String,
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — both positions are paths, so a dash-led one is
// a refusal printing the usage block and `--` admits one; the scan is the class's first member's.
pub fn run(args: &[String]) -> i32 {
    let args = match super::file_survey::positionals(args, "path") {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}: {}\n{}", NAME, e, USAGE);
            return exit::USAGE;
        }
    };
    let harness = match setup(args) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{}", e);
            return e.status();
        }
    };
    let tests_dir = match tests_dir(args) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{}", e);
            return exit::REFUSED;
        }
    };
    if !Path::new(&tests_dir).is_dir() {
        eprintln!("{}: no fixture tree at {}", NAME, tests_dir);
        return exit::REFUSED;
    }
    let scratch = match crate::runner::run_scratch() {
        Ok(s) => RunScratch { root: s, next: Cell::new(0) },
        Err(e) => {
            eprintln!("{}: {} — treating as failure (not clean)", NAME, e);
            return e.status();
        }
    };
    execute(&harness, &scratch, &tests_dir)
}

// spec: gate-sdk/SPEC.md §run-gate-tests — a case that could not be run, and a gate's own exit 2 or
// 3 on a case, are the runner's error rather than a gate's logic failure
const CASE_ERROR: i32 = exit::TOOL;

fn could_not_run(rc: i32) -> bool {
    rc == exit::REFUSED || rc == exit::TOOL
}

// spec: gate-sdk/SPEC.md §run-gate-tests — the runner's temporaries are a run scratch's: each case
// invocation and each bespoke test is handed its own private dir under it, with the ceiling
struct RunScratch {
    root: crate::runner::RunScratch,
    next: Cell<usize>,
}

impl RunScratch {
    fn child_env(&self) -> Result<Vec<(String, String)>, String> {
        let n = self.next.get();
        self.next.set(n + 1);
        let tmpdir = self.root.join(format!("t{}", n));
        std::fs::create_dir_all(&tmpdir).map_err(|e| {
            format!("cannot create the per-child scratch {}: {} — the check could not run", tmpdir.display(), e)
        })?;
        Ok(proc::scratch_env(&tmpdir, &self.root))
    }
}

fn tests_dir(args: &[String]) -> Result<String, String> {
    match args.first() {
        Some(a) => Ok(a.clone()),
        None => walk::knob_scalar("GATE_SDK_TESTS_DIR"),
    }
}

fn setup(args: &[String]) -> Result<Harness, Fault> {
    let here = walk::cwd().map_err(Fault::tool)?;
    let sdk = sdk_root().map_err(Fault::refused)?;
    // spec: gate-sdk/SPEC.md §run-gate-tests — the second position replaces the resolved default,
    // and a named member that is not a directory is a refusal, since dropping it empties the search
    // path with no line naming the argument
    let requested: Vec<String> = if args.len() > 1 {
        if let Some(absent) = args[1..].iter().find(|d| !Path::new(d.as_str()).is_dir()) {
            return Err(Fault::refused(format!(
                "{}: no checks dir at {} — a named gate-declaration dir must exist\n{}",
                NAME, absent, USAGE
            )));
        }
        args[1..].to_vec()
    } else {
        check_dirs(&sdk).map_err(Fault::tool)?
    };
    let gate_dirs: Vec<String> = requested
        .iter()
        .filter(|d| Path::new(d.as_str()).is_dir())
        .map(|d| walk::abs_against(&here, d))
        .collect();

    // spec: gate-sdk/SPEC.md §run-gate-tests — the binary is absolutized at the invoker's root,
    // because a case runs after a `cd` into its own dir and the knob's default is deliberately
    // repo-relative (§lib/gate.sh); the gate dirs above are absolutized for the same reason.
    let mut bin = walk::knob_scalar("GATE_SDK_NATIVE_BIN").map_err(Fault::refused)?;
    let mut exported: Vec<(String, String)> = vec![("GATE_SDK_ROOT".to_string(), sdk.clone())];
    let absolutized = walk::abs_against(&here, &bin);
    if absolutized != bin && Path::new(&bin).exists() {
        bin = absolutized;
        exported.push(("GATE_SDK_NATIVE_BIN".to_string(), bin.clone()));
    }

    // spec: gate-sdk/SPEC.md §run-gate-tests — the two scratch dirs absolutized for the mirror of that
    // reason, and pinned on the case invocation alone: the pin's scope is the pair loop and the
    // shell that resolves a case's argv, never this process.
    let case_tmp = walk::abs_against(&here, &walk::knob_refused("GATE_SDK_TMP_DIR")?);
    let case_run = walk::abs_against(&here, &walk::knob_refused("GATE_SDK_RUN_SCRATCH_DIR")?);

    Ok(Harness {
        sdk,
        bin,
        gate_dirs,
        exported,
        case_tmp,
        case_run,
    })
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the arm reaches gate-sdk's own library through
// the gate-sdk root locator, absolutized here because every case runs in another working directory
fn sdk_root() -> Result<String, String> {
    let root = walk::abs_against(&walk::cwd()?, walk::sdk_root().trim_end_matches('/'));
    if !walk::child(Path::new(&root), "lib/gate.sh").is_file() {
        return Err(format!(
            "{}: GATE_SDK_ROOT names {}, which holds no lib/gate.sh, so the shell library this \
             runner resolves each case's dispatch through cannot be found",
            NAME, root
        ));
    }
    Ok(root)
}

// spec: gate-sdk/SPEC.md §run-gate-tests — the default gate-declaration dir set is `gate_check_dirs`'
// own answer, read out of a bash that sources the unchanged library: the duplication-absent road
// §The non-gate arm records, so the crate learns the set and nothing about how it was derived.
fn check_dirs(sdk: &str) -> Result<Vec<String>, String> {
    let script = r#"source "$1/lib/gate.sh"; gate_check_dirs"#;
    let done = proc::run_streamed(&programs::BASH, &["-c", script, "bash", sdk], b"", proc::Stderr::Inherit)?;
    if done.code() != 0 {
        return Err(format!(
            "{}: the shell library could not resolve the gate-declaration dirs",
            NAME
        ));
    }
    Ok(String::from_utf8_lossy(done.stdout())
        .lines()
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect())
}

// spec: gate-sdk/SPEC.md §run-gate-tests — every subdirectory of a tests dir is read as a case
// pair and `<tests-dir>/*.test.sh` as a unit test; the runner exits 3 only when it holds
// **neither**, so a gateless kit's unit-test-only dir is a lawful tests dir printing `0 pairs`.
fn execute(h: &Harness, scratch: &RunScratch, tests_dir: &str) -> i32 {
    let (gate_dirs, unit_tests) = discover(tests_dir);
    if gate_dirs.is_empty() && unit_tests.is_empty() {
        eprintln!(
            "{}: no gate fixture dirs and no *.test.sh under {}",
            NAME, tests_dir
        );
        return exit::INPUT;
    }

    let mut pairs = 0;
    let mut logic_fail = 0;
    let mut harness_fail = 0;

    for gate in &gate_dirs {
        let dir = format!("{}/{}", tests_dir, gate);
        let good = format!("{}/good", dir);
        let bad = format!("{}/bad", dir);
        if !Path::new(&good).is_dir() || !Path::new(&bad).is_dir() {
            println!("  HARNESS: {} is missing a good/ or bad/ case dir", gate);
            harness_fail += 1;
            continue;
        }
        let bad_expect_path = format!("{}/expect.txt", bad);
        if !Path::new(&bad_expect_path).is_file() {
            println!(
                "  HARNESS: {} bad/ has no expect.txt (a rejection substring is required)",
                gate
            );
            harness_fail += 1;
            continue;
        }
        let good_expect = read_expect(&format!("{}/expect.txt", good));
        let bad_expect = read_expect(&bad_expect_path);

        pairs += 1;

        let gc = run_case(h, scratch, gate, &good, 0, &good_expect);
        let bc = run_case(h, scratch, gate, &bad, 1, &bad_expect);
        if gc == 1 || bc == 1 {
            logic_fail += 1;
        }
        if gc == CASE_ERROR || bc == CASE_ERROR {
            harness_fail += 1;
        }
    }

    let mut unit = 0;
    let mut unit_fail = 0;
    for t in &unit_tests {
        unit += 1;
        let path = format!("{}/{}", tests_dir, t);
        let env = scratch.child_env().map(|mut env| {
            env.extend(h.exported.iter().cloned());
            env
        });
        match env.and_then(|env| proc::run_merged_scrubbed(&programs::BASH, &[path.as_str()], &env, Path::new("."), &[walk::PROJECT_VAR])) {
            Ok(m) if m.succeeded() => {}
            Ok(m) => {
                println!("  FAIL: {}", t);
                report(&text(m.output()));
                unit_fail += 1;
            }
            Err(e) => {
                println!("  FAIL: {}", t);
                report(&e);
                unit_fail += 1;
            }
        }
    }

    println!();
    if harness_fail > 0 {
        println!(
            "GATE-TESTS: {} harness/fixture error(s) (malformed fixtures — could not test)",
            harness_fail
        );
        return exit::INPUT;
    }
    if logic_fail > 0 || unit_fail > 0 {
        println!(
            "GATE-TESTS: {} of {} gate(s) + {} of {} unit test(s) misbehaved",
            logic_fail, pairs, unit_fail, unit
        );
        return 1;
    }
    println!("GATE-TESTS: clean ({} pairs, {} unit tests)", pairs, unit);
    0
}

// spec: gate-sdk/SPEC.md §run-gate-tests — the two globs the shell form takes, in the order bash
// expands them: dotfiles excluded, sorted by name, and a `*/` match follows a symlinked directory.
fn discover(tests_dir: &str) -> (Vec<String>, Vec<String>) {
    let mut dirs: Vec<String> = Vec::new();
    let mut tests: Vec<String> = Vec::new();
    let Ok(entries) = walk::list_dir(Path::new(tests_dir)) else {
        return (dirs, tests);
    };
    for (name, _) in entries {
        if name.starts_with('.') {
            continue;
        }
        // spec: gate-sdk/SPEC.md §run-gate-tests — the classification follows a symlink, because
        // bash's own `*/` does: the entry's own type would read a symlinked case dir as a file.
        if Path::new(&format!("{}/{}", tests_dir, name)).is_dir() {
            dirs.push(name);
        } else if name.ends_with(".test.sh") {
            tests.push(name);
        }
    }
    dirs.sort();
    tests.sort();
    (dirs, tests)
}

fn read_expect(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

// spec: gate-sdk/SPEC.md §run-gate-tests — a captured child's output is the shell form's `$( … )`,
// which strips every trailing newline before the caller prints it.
fn text(out: &[u8]) -> String {
    String::from_utf8_lossy(out)
        .trim_end_matches('\n')
        .to_string()
}

// spec: gate-sdk/SPEC.md §run-gate-tests — the shell form's `printf '    %s\n' "$out"`: one format
// application over the whole capture, so the first line carries the indent and the rest print as
// the child wrote them.
fn report(out: &str) {
    println!("    {}", out);
}

fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

// spec: gate-sdk/SPEC.md §run-gate-tests — one case: resolve the dispatch inside the case dir, take
// the executable guard and the absolutization on its first element, then run it from inside the case
// dir with the scratch pin.
fn run_case(h: &Harness, scratch: &RunScratch, gate: &str, casedir: &str, want: i32, expect: &str) -> i32 {
    let names = match case_unset(casedir) {
        Ok(names) => names,
        Err(e) => { println!("  HARNESS: {}", e); return CASE_ERROR; }
    };
    let unset: Vec<&str> = names.iter().map(String::as_str).collect();
    let Some((pinned, mut argv)) = resolve_argv(h, gate, casedir, &unset) else {
        println!(
            "  HARNESS: {} resolves in none of: {}",
            gate,
            h.gate_dirs.join(" ")
        );
        return CASE_ERROR;
    };
    if argv.is_empty() {
        println!(
            "  HARNESS: {} resolves in none of: {}",
            gate,
            h.gate_dirs.join(" ")
        );
        return CASE_ERROR;
    }
    // spec: gate-sdk/SPEC.md §run-gate-tests — a path is guarded and absolutized, a bare host name
    // resolved, so the child started from the case dir reaches the program the resolution named
    if argv[0].chars().any(std::path::is_separator) {
        if !proc::is_executable(Path::new(&argv[0])) {
            println!("  HARNESS: {} is not executable", argv[0]);
            return CASE_ERROR;
        }
        let here = match walk::cwd() {
            Ok(c) => c,
            Err(e) => {
                println!("  HARNESS: {}", e);
                return CASE_ERROR;
            }
        };
        argv[0] = walk::abs_against(&here, &argv[0]);
    } else {
        match proc::which(&argv[0]) {
            Some(p) => argv[0] = p,
            None => {
                println!("  HARNESS: {} does not resolve on PATH", argv[0]);
                return CASE_ERROR;
            }
        }
    }

    // spec: gate-sdk/SPEC.md §run-gate-tests — `#` lines are stripped and the surviving text is
    // word-split on whitespace into argv, never taken one argument per line; the deliberate
    // narrowing recorded there is that this splits without the shell form's pathname expansion.
    let mut args: Vec<String> = Vec::new();
    if let Ok(body) = std::fs::read_to_string(format!("{}/args", casedir)) {
        for line in body.lines() {
            if line.starts_with('#') {
                continue;
            }
            args.extend(line.split_whitespace().map(String::from));
        }
    }

    // spec: gate-sdk/SPEC.md §run-gate-tests — a case pinning the binary in its own knob file keeps its pin,
    // since the environment outranks the file; every other case is handed the absolutized binary
    let mut env: Vec<(String, String)> =
        h.exported.iter().filter(|(k, _)| k != "GATE_SDK_NATIVE_BIN").cloned().collect();
    env.push(("GATE_SDK_NATIVE_BIN".to_string(), if pinned.is_empty() { h.bin.clone() } else { pinned }));
    env.push(("GATE_SDK_TMP_DIR".to_string(), h.case_tmp.clone()));
    env.push(("GATE_SDK_RUN_SCRATCH_DIR".to_string(), h.case_run.clone()));
    match scratch.child_env() {
        Ok(e) => env.extend(e),
        Err(e) => {
            println!("  HARNESS: {} {} could not run (malformed fixture):", gate, casedir);
            report(&e);
            return CASE_ERROR;
        }
    }
    // spec: gate-sdk/SPEC.md §run-gate-tests — a one-element `.sh` argv is a shell member, started
    // through the battery's own shell arm
    let (program, mut lead) = if argv.len() == 1 && argv[0].ends_with(".sh") {
        match crate::registry::shell_start(&argv[0]) {
            Ok(s) => s,
            Err(e) => {
                println!("  HARNESS: {} {} could not run (malformed fixture):", gate, casedir);
                report(&e);
                return CASE_ERROR;
            }
        }
    } else {
        (programs::Program::consumer(programs::GATE_DECLARATION, argv[0].as_str()), argv[1..].to_vec())
    };
    lead.extend(args);
    let spawn: Vec<&str> = lead.iter().map(String::as_str).collect();
    // spec: gate-sdk/SPEC.md §run-gate-tests — the working directory is set on the *child* rather
    // than entered by this process, so no code path can leave the harness in a case dir.
    let done = match proc::run_merged_scrubbed(&program, &spawn, &env, Path::new(casedir), &unset) {
        Ok(m) => m,
        Err(e) => {
            println!("  HARNESS: {} {} could not run (malformed fixture):", gate, casedir);
            report(&e);
            return CASE_ERROR;
        }
    };
    let out = text(done.output());
    let rc = done.reported_code();

    if could_not_run(rc) {
        println!(
            "  HARNESS: {} {} exited {} (gate could not run / malformed fixture):",
            gate, casedir, rc
        );
        report(&out);
        return CASE_ERROR;
    }
    if rc != want {
        println!(
            "  FAIL: {} {} expected exit {}, got {}",
            gate,
            basename(casedir),
            want,
            rc
        );
        report(&out);
        return 1;
    }
    // spec: gate-sdk/SPEC.md §run-gate-tests — an `expect.txt` is a conjunction: order-independent,
    // a blank line asserting nothing, and every missing line named rather than the first.
    let missing: Vec<&str> = expect
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter(|l| !contains_line(&out, l))
        .collect();
    if !missing.is_empty() {
        println!(
            "  FAIL: {} {} exit {} OK but output lacks expected line(s):",
            gate,
            basename(casedir),
            rc
        );
        for m in &missing {
            println!("        missing: {}", m);
        }
        report(&out);
        return 1;
    }

    // spec: gate-sdk/SPEC.md §Output contract — asserted at runtime, both cases: a `good/` case
    // must emit the canonical clean line and a `bad/` case a `help:` remedy line, on top of exit
    // code and `expect.txt`.
    if want == 0 {
        if !out.lines().any(clean_line) {
            println!(
                "  FAIL: {} {} exited 0 but emitted no '<NAME>: clean (…)' line",
                gate,
                basename(casedir)
            );
            report(&out);
            return 1;
        }
    } else if !out.lines().any(help_line) {
        println!(
            "  FAIL: {} {} reported a violation with no 'help:' remedy line",
            gate,
            basename(casedir)
        );
        report(&out);
        return 1;
    }
    0
}

// spec: gate-sdk/SPEC.md §run-gate-tests — strip the designation, file locators and scalars the case itself sets
fn case_unset(casedir: &str) -> Result<Vec<String>, String> {
    let mut names = vec!["GATE_SDK_GATES_DIR".to_string(), knobs::OVERLAYS_VAR.to_string(), walk::PROJECT_VAR.to_string()];
    for kit in knobs::STATIC_KITS {
        for suffix in ["KNOB_FILE", "LOCAL_KNOB_FILE", "CONFIG_FILE"] {
            names.push(format!("{}{}", kit.prefix(), suffix));
        }
        for suffix in ["", ".local"] {
            let file = format!("{}/scripts/{}-config{}.knobs", casedir, kit.stem(), suffix);
            let text = match std::fs::read_to_string(&file) {
                Ok(text) => text,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(format!("{}: {}", file, e)),
            };
            for (idx, line) in knobfile::lines(&text).enumerate() {
                if let Ok(Some(entry)) = knobfile::parse_line(line, &file, idx + 1) {
                    if entry.form == knobfile::Form::Scalar { names.push(entry.name); }
                }
            }
        }
    }
    Ok(names)
}

// spec: gate-sdk/SPEC.md §run-gate-tests — the dispatch resolution is `gate_command`'s own answer,
// read out of a bash that sources the unchanged `lib/gate.sh` with the `cd` on the shell side,
// before `gate_command` runs.
fn resolve_argv(h: &Harness, gate: &str, casedir: &str, unset: &[&str]) -> Option<(String, Vec<String>)> {
    // spec: gate-sdk/SPEC.md §run-gate-tests — the binary, the pinned scratch dirs and the gate-sdk root are
    // exported into the resolving shell, the shell form's process-wide export
    let script = r#"export GATE_SDK_NATIVE_BIN="$1"; export GATE_SDK_TMP_DIR="$3"; export GATE_SDK_RUN_SCRATCH_DIR="$4"; export GATE_SDK_ROOT="$2"; source "$2/lib/gate.sh"; shift 4; cd "$1" || exit 2; shift; printf '%s\n' "$(unset GATE_SDK_NATIVE_BIN; _gate_prebinary_knob GATE_SDK_NATIVE_BIN '')"; gate_command "$@""#;
    let mut argv: Vec<&str> = vec!["-c", script, "bash", &h.bin, &h.sdk, &h.case_tmp, &h.case_run, casedir, gate];
    argv.extend(h.gate_dirs.iter().map(String::as_str));
    // spec: gate-sdk/SPEC.md §run-gate-tests — a refusal is a status, not a parse: `gate_command`
    // names the refusal on stderr, which is inherited, and its status becomes the caller's
    // `HARNESS:` line.
    let done = proc::run_stdout_scrubbed(&programs::BASH, &argv, &[], Path::new("."), unset).ok()?;
    if done.code() != 0 {
        return None;
    }
    let mut lines: Vec<String> = String::from_utf8_lossy(done.stdout()).lines().map(String::from).collect();
    if lines.is_empty() {
        return None;
    }
    let pinned = lines.remove(0);
    Some((pinned, lines))
}

// spec: gate-sdk/SPEC.md §run-gate-tests — `grep -qF` over the combined output: a pin has no
// newline in it, so line-containment is the whole of the match.
pub fn contains_line(out: &str, want: &str) -> bool {
    out.lines().any(|l| l.contains(want))
}

// spec: gate-sdk/SPEC.md §Output contract — the remedy line, `(^|[[:space:]])help:`: a `help:` that
// opens a word, so a `--help:` spelling inside a word does not satisfy it.
pub fn help_line(l: &str) -> bool {
    let mut from = 0;
    while let Some(p) = l[from..].find("help:") {
        let at = from + p;
        if at == 0 || l[..at].ends_with(char::is_whitespace) {
            return true;
        }
        from = at + 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §run-gate-tests — a case's 2 or 3 is the runner's error, never a logic
    // failure, and the runner's own error exits 3 beside a refused invocation's 2
    #[test]
    fn a_case_exiting_2_or_3_could_not_run() {
        let _knobs = crate::knobenv::lock();
        assert!(could_not_run(2));
        assert!(could_not_run(3));
        assert!(!could_not_run(0));
        assert!(!could_not_run(1));
        assert_eq!(CASE_ERROR, 3);
        assert_eq!(run(&["-x".to_string()]), 2);
    }

    // spec: gate-sdk/SPEC.md §Output contract — the remedy line opens a word, so an embedded
    // spelling does not satisfy it and an indented one does.
    #[test]
    fn the_remedy_line_must_open_a_word() {
        assert!(help_line("help: do the thing"));
        assert!(help_line("  help: do the thing"));
        assert!(!help_line("--help: do the thing"));
        assert!(!help_line("nohelp: do the thing"));
    }

    // spec: gate-sdk/SPEC.md §run-gate-tests — the expect conjunction's per-line containment, and
    // the blank line that asserts nothing.
    #[test]
    fn an_expect_pin_matches_within_one_line() {
        let out = "alpha fired\nbeta fired";
        assert!(contains_line(out, "alpha fired"));
        assert!(contains_line(out, "eta fir"));
        assert!(
            !contains_line(out, "fired\nbeta"),
            "a pin spanning two lines would make grep -F read the file as alternatives"
        );
    }
}
