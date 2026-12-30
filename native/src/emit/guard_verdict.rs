// spec: guard-kit/SPEC.md §guard-verdict — the decision the shell guard returns for one typed
// command, asked of the running binary or the one `--bin` names, in the tree or in the decision
// table's sandbox, through `--run-guard-tests`' own builder, spawn and ladder.
use super::run_guard_tests::{self as table, Sandbox};
use crate::exit::{self, Fault};
use crate::guard::host::Session;
use crate::hook::binding::{TOOL_BASH, TOOL_MONITOR, TOOL_POWERSHELL};
use crate::{proc, walk};
use std::path::Path;

const TMP_KNOB: &str = "GATE_SDK_TMP_DIR";
const RUN_KNOB: &str = "GATE_SDK_RUN_SCRATCH_DIR";

// spec: guard-kit/SPEC.md §guard-verdict — the arm's own two reads and the guard's, which the child makes
pub const KNOBS: &[&str] = &{
    let mut out = [TMP_KNOB; 2 + crate::guard::host::KNOBS.len()];
    out[1] = RUN_KNOB;
    let mut i = 0;
    while i < crate::guard::host::KNOBS.len() {
        out[i + 2] = crate::guard::host::KNOBS[i];
        i += 1;
    }
    out
};

const USAGE: &str = "usage: checkwright-gates --guard-verdict [--sandbox] [--powershell | --monitor] [--background] [--child [--confinement-root <path>]] [--bin <binary>] (--stdin | [--] <command>)";

#[derive(Debug, Default, PartialEq)]
struct Ask {
    sandbox: bool,
    powershell: bool,
    monitor: bool,
    background: bool,
    child: bool,
    confinement_root: Option<String>,
    bin: Option<String>,
    stdin: bool,
    command: Option<String>,
}

#[derive(Debug, PartialEq)]
enum Parsed {
    Help,
    Ask(Ask),
}

pub fn run(args: &[String]) -> i32 {
    let ask = match parse(args) {
        Ok(Parsed::Help) => {
            println!("{}", USAGE);
            return 0;
        }
        Ok(Parsed::Ask(a)) => a,
        Err(e) => {
            eprintln!("checkwright-gates: --guard-verdict: {}", e);
            eprintln!("{}", USAGE);
            return exit::USAGE;
        }
    };
    match verdict(ask) {
        Ok((out, err)) => {
            print!("{}", out);
            eprint!("{}", err);
            0
        }
        Err(e) => {
            eprintln!("checkwright-gates: --guard-verdict: {}", e);
            e.status()
        }
    }
}

// spec: guard-kit/SPEC.md §guard-verdict — the grammar: `-h`/`--help` first, the flags, then one
// command operand, or `--stdin`; a leading `-` before `--` is an unknown option
fn parse(args: &[String]) -> Result<Parsed, String> {
    if matches!(args.first().map(String::as_str), Some("-h" | "--help")) {
        return Ok(Parsed::Help);
    }
    let mut ask = Ask::default();
    let mut operands: Vec<&str> = Vec::new();
    let mut escaped = false;
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            a if escaped => operands.push(a),
            "--" => escaped = true,
            "--sandbox" => ask.sandbox = true,
            "--powershell" => ask.powershell = true,
            "--monitor" => ask.monitor = true,
            "--background" => ask.background = true,
            "--child" => ask.child = true,
            "--stdin" => ask.stdin = true,
            "--confinement-root" => match rest.next() {
                Some(r) if !r.is_empty() && r != "--" => ask.confinement_root = Some(r.clone()),
                _ => return Err("--confinement-root needs the path the child declares".to_string()),
            },
            "--bin" => match rest.next() {
                Some(b) if !b.is_empty() => ask.bin = Some(b.clone()),
                _ => return Err("--bin needs the path of the binary to ask".to_string()),
            },
            a if a.starts_with('-') => return Err(format!("unknown option {} (a command leading with '-' follows --)", a)),
            a => operands.push(a),
        }
    }
    if ask.monitor && ask.powershell {
        return Err("--monitor beside --powershell (a call names one tool)".to_string());
    }
    if ask.monitor && ask.background {
        return Err("--monitor beside --background (a Monitor call is read as backgrounded by GUARD_KIT_MONITOR=background, never by a flag; set it in the environment)".to_string());
    }
    if ask.confinement_root.is_some() && !ask.child {
        return Err("--confinement-root without --child (only a dispatched child declares a root)".to_string());
    }
    match (operands.as_slice(), ask.stdin) {
        ([_, surplus, ..], _) => Err(format!("surplus operand {} (the command is one operand; quote it)", surplus)),
        ([_], true) => Err("a command operand beside --stdin (give one or the other)".to_string()),
        ([], false) => Err("no command (give it as the operand, or on stdin with --stdin)".to_string()),
        ([c], false) => {
            ask.command = Some(c.to_string());
            Ok(Parsed::Ask(ask))
        }
        ([], true) => Ok(Parsed::Ask(ask)),
    }
}

// spec: guard-kit/SPEC.md §guard-verdict — standard input whole, one trailing newline dropped
fn from_stdin(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    text.strip_suffix('\n').unwrap_or(&text).to_string()
}

// spec: guard-kit/SPEC.md §guard-verdict — the class line and the child's stdout on stdout, the
// child's stderr on stderr, each stream verbatim
fn render(code: i32, out: &str, err: &str) -> (String, String) {
    let class = table::classify(code, out.trim_end_matches('\n'));
    (format!("{}\n{}", class, out), err.to_string())
}

fn verdict(ask: Ask) -> Result<(String, String), Fault> {
    let here = walk::cwd().map_err(Fault::tool)?;
    let bin = match &ask.bin {
        Some(b) => {
            let abs = walk::abs_against(&here, b);
            if !proc::is_executable(Path::new(&abs)) {
                return Err(Fault::refused(format!("--bin {} is not an executable file", b)));
            }
            abs
        }
        None => table::running_binary()?,
    };
    let raw = match ask.command {
        Some(c) => c,
        None => {
            use std::io::Read;
            let mut bytes = Vec::new();
            std::io::stdin()
                .read_to_end(&mut bytes)
                .map_err(|e| Fault::input(format!("cannot read the command from stdin: {}", e)))?;
            from_stdin(&bytes)
        }
    };
    let top = walk::toplevel_opt().map_err(Fault::tool)?;
    let base = top.clone().unwrap_or_else(|| here.clone());
    let tmp_dir = walk::knob_scalar(TMP_KNOB).map_err(Fault::refused)?;
    let tmp = walk::abs_against(&base, &tmp_dir);
    walk::make_scratch(&tmp)
        .map_err(|e| Fault::tool(format!("cannot create the scratch dir {}: {}", tmp, e)))?;
    let log = format!("{}/guard-verdict.{}.log", tmp, std::process::id());
    let held = if ask.sandbox {
        Some(crate::runner::run_scratch_in(&base)?)
    } else {
        None
    };
    let sandbox: Option<Sandbox> = match &held {
        Some(h) => Some(table::build_sandbox(h)?),
        None => None,
    };
    let root = match (&sandbox, top) {
        (Some(s), _) => s.root.clone(),
        (None, Some(t)) => t,
        (None, None) => return Err(Fault::refused("not inside a git repository; ask with --sandbox")),
    };
    let tool = match (ask.powershell, ask.monitor) {
        (true, _) => TOOL_POWERSHELL,
        (_, true) => TOOL_MONITOR,
        _ => TOOL_BASH,
    };
    let session = if ask.child { Session::Child } else { Session::Main };
    let declared = match &ask.confinement_root {
        Some(r) => {
            let at = format!("{}/guard-verdict.{}.jsonl", tmp, std::process::id());
            Some(table::Declared::write(at, &table::substitute(r, &root))?)
        }
        None => None,
    };
    let payload = table::payload(&table::substitute(&raw, &root), ask.background.then_some("true"), tool, session, declared.as_ref());
    let hits = format!("{}/guard-verdict.{}.prior-art.log", tmp, std::process::id());
    let answer = table::ask(&bin, &root, [&log, &hits], &payload, sandbox.is_some());
    let _ = std::fs::remove_file(&log);
    let _ = std::fs::remove_file(table::unread_log(&log));
    let _ = std::fs::remove_file(&hits);
    drop(declared);
    drop(sandbox);
    drop(held);
    let (code, out, err) = answer?;
    Ok(render(code, &out, &err))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    fn command(a: &[&str]) -> Option<String> {
        match parse(&args(a)) {
            Ok(Parsed::Ask(ask)) => ask.command,
            other => panic!("{:?} parsed as {:?}", a, other),
        }
    }

    // spec: guard-kit/SPEC.md §guard-verdict — help first, and each grammar refusal
    #[test]
    fn the_grammar_takes_one_command_and_refuses_the_rest() {
        assert_eq!(parse(&args(&["--help"])), Ok(Parsed::Help));
        assert_eq!(parse(&args(&["-h", "x"])), Ok(Parsed::Help));
        assert_eq!(command(&["--", "-x y"]), Some("-x y".to_string()));
        assert_eq!(command(&["git status"]), Some("git status".to_string()));
        assert_eq!(command(&["--sandbox", "--", "--help"]), Some("--help".to_string()));
        for refused in [
            &[][..],
            &["--sandbox"],
            &["a", "b"],
            &["--", "a", "b"],
            &["-x", "--", "a"],
            &["--stdin", "a"],
            &["--bin"],
            &["a", "--help"],
            &["--monitor", "--powershell", "a"],
            &["--monitor", "--background", "a"],
            &["--confinement-root", "/w", "a"],
            &["--child", "a", "--confinement-root"],
            &["--child", "--confinement-root", "", "a"],
            &["--child", "--confinement-root", "--", "a"],
        ] {
            assert!(parse(&args(refused)).is_err(), "{:?} must refuse", refused);
        }
        let Ok(Parsed::Ask(ask)) = parse(&args(&["--stdin", "--powershell", "--background", "--bin", "b"])) else {
            panic!("the flags must parse");
        };
        assert!(ask.stdin && ask.powershell && ask.background && ask.command.is_none());
        assert_eq!(ask.bin.as_deref(), Some("b"));
        assert!(!ask.child, "no flag asks as the main session");
        for beside in ["--sandbox", "--powershell", "--monitor", "--background"] {
            assert!(matches!(parse(&args(&["--child", beside, "a"])), Ok(Parsed::Ask(Ask { child: true, .. }))), "{}", beside);
        }
        for order in [["--child", "--confinement-root", "wt", "a"], ["--confinement-root", "wt", "--child", "a"]] {
            assert!(matches!(parse(&args(&order)), Ok(Parsed::Ask(Ask { child: true, confinement_root: Some(r), .. })) if r == "wt"), "{:?}", order);
        }
        assert!(matches!(parse(&args(&["--monitor", "--sandbox", "a"])), Ok(Parsed::Ask(Ask { monitor: true, .. }))));
    }

    // spec: guard-kit/SPEC.md §guard-verdict — exactly one trailing newline goes
    #[test]
    fn stdin_drops_one_trailing_newline() {
        assert_eq!(from_stdin(b"cd deploy && ls\n"), "cd deploy && ls");
        assert_eq!(from_stdin(b"a\n\n"), "a\n");
        assert_eq!(from_stdin(b"a"), "a");
    }

    // spec: guard-kit/SPEC.md §guard-verdict — `@ROOT@` names whichever root the mode asks from
    #[test]
    fn the_substitutions_name_the_modes_root() {
        for root in ["/tmp/checkwright-guard-tests.1", "/work/tree"] {
            assert_eq!(table::substitute("bash @ROOT@/x.sh@NL@y", root), format!("bash {}/x.sh\ny", root));
        }
    }

    // spec: guard-kit/SPEC.md §guard-verdict — the class line, then each stream as the hook wrote it
    #[test]
    fn the_class_line_precedes_both_streams() {
        assert_eq!(render(2, "", "shell-guard: no\n"), ("block\n".to_string(), "shell-guard: no\n".to_string()));
        assert_eq!(render(0, "", ""), ("fallthrough\n".to_string(), String::new()));
        let allow = r#"{"hookSpecificOutput":{"permissionDecision":"allow"}}"#;
        assert_eq!(render(0, &format!("{}\n", allow), "").0, format!("allow\n{}\n", allow));
        assert_eq!(render(7, "x", "y"), ("exit7\nx".to_string(), "y".to_string()));
    }

    // spec: guard-kit/SPEC.md §guard-verdict — the roster is the arm's two reads and the guard's
    #[test]
    fn the_roster_is_the_scratch_dirs_and_the_guards_knobs() {
        assert_eq!(KNOBS[..2], [TMP_KNOB, RUN_KNOB]);
        assert_eq!(&KNOBS[2..], crate::guard::host::KNOBS);
    }
}
