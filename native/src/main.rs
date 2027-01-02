// spec: gate-sdk/SPEC.md §lib/gate.sh — the multi-call binary gate_command dispatches
// a .gate-declared registry member to; `--list` reports the subcommand roster
// check-gate-substrate-parity assertion B compares against the descriptors on disk

// spec: gate-sdk/SPEC.md §The non-gate arm — the two print macros are shadowed ahead of every
// module, so each print site in the crate takes the departed-reader rule with no edit of its own.
// A test build keeps the standard pair, whose output the test harness captures.
#[cfg(not(test))]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::print_dropping_departed_reader(format_args!($($arg)*))
    };
}
#[cfg(not(test))]
macro_rules! println {
    () => {
        $crate::print_dropping_departed_reader(format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::print_dropping_departed_reader(format_args!("{}\n", format_args!($($arg)*)))
    };
}

mod actions;
mod actions_run;
mod adopt;
mod bashscan;
mod cargo_workspace;
mod count_baseline;
mod declaration;
mod deny_terms;
mod diff;
mod doctrine;
mod elf;
mod emit;
mod enforcement_catalog;
mod ere;
mod evidence;
mod exit;
mod fresh;
mod graph_vocab;
mod gates;
mod guard;
mod gzip;
mod history;
mod hook;
mod install;
mod installer;
mod json;
mod knobenv;
mod knobfile;
mod knobs;
mod ledger;
mod leftovers;
mod lexicon;
mod listing;
mod literals;
#[cfg(all(test, unix))]
mod locked_file;
mod marker;
mod nav;
mod output;
mod pool;
mod proc;
mod programs;
mod provenance;
mod queue;
mod registry;
mod release_body;
mod release_decl;
mod remote_host;
mod release_sections;
mod rule_blocks;
mod release_stamp;
mod rust_code;
mod runner;
mod sarif;
mod scratch;
mod section;
mod session_state;
mod sessions;
mod sha256;
mod shell_lines;
mod since_base;
mod spec;
mod stages;
mod substrate;
mod tier;
mod test_paths;
mod toml_line;
mod toolfloor;
#[cfg(test)]
mod usage_tests;
mod verdict_store;
mod walk;
mod walkthrough;

use std::process::exit;

// spec: gate-sdk/SPEC.md §The non-gate arm — a write whose reader has gone is dropped with every
// later one; any other stdout failure keeps the standard macro's panic
#[cfg(not(test))]
static STDOUT_READER_GONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(not(test))]
pub(crate) fn print_dropping_departed_reader(args: std::fmt::Arguments) {
    use std::io::Write;
    use std::sync::atomic::Ordering;
    if STDOUT_READER_GONE.load(Ordering::Relaxed) {
        return;
    }
    if let Err(e) = std::io::stdout().lock().write_fmt(args) {
        if !departed_reader(&e) {
            panic!("failed printing to stdout: {}", e);
        }
        STDOUT_READER_GONE.store(true, Ordering::Relaxed);
    }
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the one predicate for a departed reader, shared by
// the print path and the direct stdout handles
pub(crate) fn departed_reader(e: &std::io::Error) -> bool {
    e.kind() == std::io::ErrorKind::BrokenPipe
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — an unknown subcommand is a refusal at exit 2,
// never a pass; `--reads` refuses through the same help so a descriptor naming a subcommand
// the binary does not carry cannot read as "reads nothing".
fn no_such_gate(name: &str) -> ! {
    eprintln!(
        "checkwright-gates: no such gate subcommand: {} — the check could not run; treating as failure (not clean)",
        name
    );
    if let Some(help) = verb_word_help(name) {
        eprintln!("  help: {}", help);
        exit(exit::REFUSED);
    }
    let carried: Vec<&str> = gates::names_with_owners().iter().map(|(n, _)| *n).collect();
    eprintln!("  help: this binary carries: {}", carried.join(", "));
    exit(exit::REFUSED);
}

// spec: installer/SPEC.md §The verbs — a dashless verb word reaches this binary only when it is run
// directly, since the bootstrap adds the dashes; the refusal names the flag it takes
fn verb_word_help(name: &str) -> Option<String> {
    let flag = format!("--{}", name);
    installer::VERBS.iter().any(|(f, _)| *f == flag).then(|| {
        format!(
            "{} is an adopter verb, which this binary takes as {}; the checkwright bootstrap adds the dashes, run directly add them yourself",
            name, flag
        )
    })
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the emit path's own miss. The binary holds two
// rosters and a mistyped arm reaching the gate one is handed the roster that cannot contain what
// it meant; this prints the emit family off the table, no gate name, and cites the arm contract.
fn no_such_arm(arm: &str) -> ! {
    eprintln!(
        "checkwright-gates: no such --emit arm: {} — the arm could not run; treating as failure (not clean)",
        arm
    );
    if let Some(hint) = arm.strip_prefix("--emit-").and_then(emit::bare_flag_hint) {
        eprintln!("  help: {}", hint);
    }
    eprintln!("  help: this binary carries: {}", emit::emit_names().join(", "));
    eprintln!("  help: gate-sdk/SPEC.md §The non-gate arm owns the arm contract");
    exit(exit::USAGE);
}

// spec: gate-sdk/SPEC.md §run-gates — the arms that live in `main` rather than in either lookup
// table, rostered because the normalization below must know an arm name when it sees one.
const TOP_LEVEL_FLAGS: &[&str] = &[
    "--help",
    "-h",
    "--source-stamp",
    "--list",
    "--guard-json",
    "--install",
    "--init",
    "--doctor",
    "--diff",
    "--update",
    "--uninstall",
    "--demo",
    "--prove",
    "--impact",
    "--reads",
    "--needs",
];

// spec: gate-sdk/SPEC.md §The harness-integration arm — the arms whose own `--project` token outranks
// the environment and the marker, so each resolves the designation after its parse
const DESIGNATING_ARMS: &[&str] = &["--hook", "--install-hooks"];

fn known_arm(name: &str) -> bool {
    TOP_LEVEL_FLAGS.contains(&name) || emit::lookup(name).is_some() || gates::lookup(name).is_some()
}

// spec: gate-sdk/SPEC.md §run-gates — the front-end's spelling normalized to the arm table's. A
// dashless leading token is left alone: only the front-end can tell a gates-dir from a gate name.
fn normalize(argv: Vec<String>) -> Vec<String> {
    let Some(first) = argv.first().cloned() else {
        return argv;
    };
    if first == "--emit" {
        if let Some(name) = argv.get(1) {
            let arm = format!("--emit-{}", name);
            // spec: gate-sdk/SPEC.md §The non-gate arm — the miss is routed here rather than left
            // to the registry fallback: this is the one point that still knows the argv opened
            // with `--emit`, so no state is added to carry the fact forward.
            if emit::lookup(&arm).is_none() {
                no_such_arm(&arm);
            }
            let mut out = vec![arm];
            out.extend_from_slice(&argv[2..]);
            return out;
        }
    }
    if known_arm(&first) {
        return argv;
    }
    if first.starts_with('-') {
        let mut out = vec!["--run".to_string()];
        out.extend(argv);
        return out;
    }
    argv
}

// spec: installer/SPEC.md §The verbs — the roster is read off the verb table rather than restated.
// The harness roster sits beside it because one binary answers to both audiences: the adopter who
// reached it through the bootstrap, and the battery dispatching a registry member through it.
fn adopter_usage() -> String {
    let mut out = String::from("usage: checkwright <verb> [args...]          through the bootstrap\n");
    out.push_str("       checkwright-gates --<verb> [args...]  the binary run directly\n\n");
    out.push_str("Vendors pinned Checkwright kit source into your repository and commits it.\n");
    out.push_str("Nothing is fetched after this package itself.\n\n");
    out.push_str("verbs (the bootstrap also takes each without its dashes):\n");
    for (flag, _) in installer::VERBS {
        out.push_str(&format!("  {}\n", flag));
    }
    out.push_str(&format!("{}: {}\n", HOOK_POINTER.0, HOOK_POINTER.1));
    out.push_str("\ngate harness:\n");
    out.push_str(&harness_roster());
    out.push_str("\nhttps://checkwright.dev\n");
    out
}

const HARNESS_USAGE: &str = "checkwright-gates --list | --reads <gate-name> | --needs <gate-name> | --source-stamp | --guard-json <mode> <arg>... | --install <op> [--<key> <value>]... | --run [--gates-dir <dir>] [--only <name>... | --for <path>...] | --hook <member> [--observe] [--binding <name>] [--knobs <absolute file>] [--project <absolute dir>] | --emit-<arm> | <gate-name> [args...]";

// spec: gate-sdk/SPEC.md §The non-gate arm — the one renderer `--help` and the no-subcommand
// refusal both print, so the two rosters cannot part
fn harness_roster() -> String {
    let verbs = installer::VERBS.iter().map(|(f, _)| f.trim_start_matches('-')).collect::<Vec<_>>().join(", ");
    let mut out = format!("  adopter verbs: {}\n", verbs);
    out.push_str(&format!("  usage: {}\n", HARNESS_USAGE));
    out.push_str(&format!("  arms: {}\n", emit::arms().join(", ")));
    for (what, arm) in POINTERS {
        out.push_str(&format!("  {}: {}\n", what, arm));
    }
    out
}

// spec: gate-sdk/SPEC.md §The non-gate arm — each pointer names an arm the roster also lists
const POINTERS: &[(&str, &str)] = &[
    ("every gate this binary carries; the registered ones are the lines of your gates.list", "--list"),
    ("knobs, each with its default", "--emit knob-roster"),
    ("every shipped feature, with its state in this tree", "--emit feature-roster"),
];

// spec: gate-sdk/SPEC.md §install-hooks — the one arm an adopter runs beside the verbs, pointed to
// from the verb block, where an adopter stops reading
const HOOK_POINTER: (&str, &str) = ("git hooks, placed per clone by the binary run directly", "--install-hooks");

fn no_subcommand_refusal() -> String {
    format!("checkwright-gates: no subcommand given\n{}", harness_roster())
}

// spec: gate-sdk/SPEC.md §The crate's crosser — an argument with no UTF-8 spelling, the start name
// included, is refused before any arm is chosen, naming its position and escaped bytes; under a git
// hook's start name the refusal adds the remedies for a clone hooked before this rule
fn utf8_args(raw: Vec<std::ffi::OsString>) -> Result<Vec<String>, String> {
    let Some((at, bad)) = raw.iter().enumerate().find(|(_, a)| a.to_str().is_none()) else {
        return Ok(raw.into_iter().filter_map(|a| a.into_string().ok()).collect());
    };
    let start = raw.first().map(std::path::Path::new);
    let hook = match start.and_then(|s| s.to_str()) {
        Some(s) => emit::hook_launcher::served(s).is_some() || emit::hook_launcher::forward(s).is_some(),
        None => start
            .and_then(std::path::Path::file_name)
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(emit::hook_launcher::git_hook_named),
    };
    let mut text = format!(
        "checkwright-gates: argument {} is '{}', which is not UTF-8, and this binary reads its arguments in UTF-8 alone — nothing ran",
        at,
        walk::escaped_os(bad)
    );
    if hook {
        text.push_str("\n  help: git started this binary as a hook; bypass once with 'git commit --no-verify', or unset core.hooksPath at the scope that set it ('git config --show-origin --get core.hooksPath' names it)");
    }
    Err(text)
}

fn main() {
    proc::restore_caller_locale();
    // spec: gate-sdk/SPEC.md §git-hook — the start name is read ahead of the argument parse: under
    // a served hook's name the process is that hook's launcher and git's operands are not arms, and
    // under any other git hook's name with the chain record beside it a forwarding hook
    let all = match utf8_args(std::env::args_os().collect()) {
        Ok(a) => a,
        Err(refusal) => {
            eprintln!("{}", refusal);
            exit(exit::USAGE);
        }
    };
    let mut started = all.clone().into_iter();
    let start_name = started.next().unwrap_or_default();
    if let Some(hook) = emit::hook_launcher::served(&start_name) {
        exit(emit::hook_launcher::launch(hook, &start_name, &started.collect::<Vec<String>>()));
    }
    if let Some(hook) = emit::hook_launcher::forward(&start_name) {
        exit(emit::hook_launcher::forward_run(hook, &start_name, &started.collect::<Vec<String>>()));
    }

    let argv: Vec<String> = normalize(all.into_iter().skip(1).collect());

    let first = match argv.first() {
        Some(a) => a.as_str(),
        None => {
            eprint!("{}", no_subcommand_refusal());
            exit(exit::USAGE);
        }
    };

    // spec: installer/SPEC.md §The verbs — the adopter's help, answered here because the roster's
    // owner is the binary: the bootstrap forwards `--help` unchanged under its one argv rule, so
    // this arm is what keeps it from promising a verb the artifact does not carry.
    if first == "--help" || first == "-h" {
        print!("{}", adopter_usage());
        exit(0);
    }

    // spec: gate-sdk/SPEC.md §check-gate-binary-fresh — the baked stamp's only reader. A top-
    // level flag, never a registry member: check-gate-substrate-parity assertion B equates the
    // descriptor set with the `--list` roster, so a stamp arm inside that roster would read as a
    if first == "--source-stamp" {
        println!("{}", env!("CHECKWRIGHT_SOURCE_STAMP"));
        exit(0);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — two tab-separated columns,
    // `<subcommand>\t<owning-kit>`; a column rather than a fifth flag, because a column an
    // older binary does not print degrades where an unknown flag exits 2.
    if first == "--list" {
        for (n, owner) in gates::names_with_owners() {
            println!("{}\t{}", n, owner);
        }
        exit(0);
    }

    // spec: guard-kit/SPEC.md §scan-prompts — a hardcoded top-level flag, measured rather than
    // assumed: table membership turns on whether the arm resolves a `GUARD_KIT_*` knob, and it
    // resolves none. A top-level flag, like the arms around it.
    if first == "--guard-json" {
        exit(guard::json_arm(&argv[1..]));
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a designation naming no directory refuses
    // before any reader resolves a path against it; the two arms taking `--project` read it themselves
    if !DESIGNATING_ARMS.contains(&first) {
        if let Err(refusal) = walk::designation() {
            eprintln!("checkwright-gates: {}", refusal);
            exit(exit::REFUSED);
        }
    }

    // spec: installer/SPEC.md §The install boundary — the install seam both bootstraps call,
    // resolved here before the registry lookup and absent from `--list` like the arms around it.
    if first == "--install" {
        exit(install::run(&argv[1..]));
    }

    // spec: installer/SPEC.md §The verbs — the adopter verbs, resolved before the registry
    // lookup and absent from `--list` like the arms around them. Each takes its options as argv,
    // never a shell variable: the caller is the bootstrap, not assumed to be a POSIX shell.
    if let Some(verb) = installer::VERBS.iter().find(|(flag, _)| *flag == first) {
        exit(verb.1(&argv[1..]));
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — one line per walk root and nothing else: a
    // repo-relative directory optionally followed by its filter and prune, or `?` followed by a tab
    // and its ground. No count line, because the count is derivable from the lines.
    if first == "--reads" {
        let name = match argv.get(1) {
            Some(n) => n.as_str(),
            None => {
                eprintln!("checkwright-gates: --reads needs a gate name — the read set could not be reported; treating as failure (not clean)");
                eprintln!("  usage: checkwright-gates --reads <gate-name>");
                exit(exit::USAGE);
            }
        };
        match gates::roots(name) {
            Some(roots) => {
                // spec: gate-sdk/SPEC.md §check-reads-couples — a trailing empty field is omitted,
                // so a root with no filter prints one column and a root with no declared prune
                // prints two: every pre-existing line is byte-identical.
                for (r, filter, prune, ground) in roots {
                    let mut line = r.to_string();
                    if !ground.is_empty() {
                        line.push('\t');
                        line.push_str(ground);
                    }
                    if !filter.is_empty() || !prune.is_empty() {
                        line.push('\t');
                        line.push_str(filter);
                    }
                    if !prune.is_empty() {
                        line.push('\t');
                        line.push_str(prune);
                    }
                    println!("{}", line);
                }
                exit(0);
            }
            None => no_such_gate(name),
        }
    }

    // spec: gate-sdk/SPEC.md §The `# graph:` manifest — one line per requirement and nothing
    // else: a program name, or `?` and a tab and the knob whose resolved value's command word is
    // the requirement, or `?` alone. No count line, because the count is derivable from the lines.
    if first == "--needs" {
        let name = match argv.get(1) {
            Some(n) => n.as_str(),
            None => {
                eprintln!("checkwright-gates: --needs needs a gate name — the requirement set could not be reported; treating as failure (not clean)");
                eprintln!("  usage: checkwright-gates --needs <gate-name>");
                exit(exit::USAGE);
            }
        };
        match gates::needs(name) {
            Some(reqs) => {
                for (program, knob) in reqs {
                    if knob.is_empty() {
                        println!("{}", program);
                    } else {
                        println!("{}\t{}", program, knob);
                    }
                }
                exit(0);
            }
            None => no_such_gate(name),
        }
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — the arm table, resolved before the registry
    // lookup and absent from `--list`. A thin wrapper by construction: the emission is a library
    // function, so the comparator and the rollup join call it in-process rather than through this.
    if let Some(arm) = emit::lookup(first) {
        match arm {
            emit::Arm::Emit(f, grammar) => match emit::dispatch(first, *f, grammar, &argv[1..]) {
                Ok(doc) => {
                    print!("{}", doc);
                    exit(0);
                }
                Err(e) => {
                    if let Some(line) = &e.stdout {
                        println!("{}", line);
                    }
                    eprintln!("checkwright-gates: {}", e);
                    // spec: gate-sdk/SPEC.md §The knob file — a locator left unset is named beside the
                    // failure its defaults can cause
                    if matches!(e.kind, exit::Kind::Refused | exit::Kind::Input) {
                        if let Some(help) = knobs::gates_dir_help() {
                            eprintln!("{}", help);
                        }
                    }
                    exit(e.status());
                }
            },
            emit::Arm::Run(f) => exit(f(&argv[1..])),
        }
    }

    match gates::lookup(first) {
        Some(f) => {
            if let Some(refusal) = gates::kit_root_refusal(first) {
                eprintln!("{}: {}", first, refusal);
                exit(exit::REFUSED);
            }
            // spec: gate-sdk/SPEC.md §The knob file — a set path that names nothing, refused or
            // reported before the gate runs
            match knobs::dead_path::at_dispatch(first, gates::spelled(first)) {
                Err(refusal) => {
                    eprintln!("{}", refusal);
                    exit(exit::REFUSED);
                }
                Ok(notes) => notes.iter().for_each(|n| println!("{}", n)),
            }
            exit(f(&argv[1..]))
        }
        None => no_such_gate(first),
    }
}

#[cfg(test)]
mod tests {
    // spec: installer/SPEC.md §The verbs — a dashless verb word is refused with a help naming its
    // flag, a gate-name miss keeps the roster help, and `--help` lists each verb as its flag under
    // both usages
    #[test]
    fn a_verb_word_names_its_flag_and_the_help_names_both_spellings() {
        for (flag, _) in super::installer::VERBS {
            let word = flag.trim_start_matches('-');
            let help = super::verb_word_help(word).unwrap_or_else(|| panic!("{} got no verb help", word));
            assert!(help.contains(&format!("takes as {};", flag)), "{}", help);
        }
        assert_eq!(super::verb_word_help("check-no-such-gate"), None);
        assert_eq!(super::verb_word_help("--prove"), None);
        let usage = super::adopter_usage();
        assert!(usage.contains("checkwright <verb>") && usage.contains("checkwright-gates --<verb>"), "{}", usage);
        for (flag, _) in super::installer::VERBS {
            assert!(usage.lines().any(|l| l.trim() == *flag), "{} not listed: {}", flag, usage);
        }
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — the hand-written usage line spells every hardcoded
    // flag, and `--help` carries the no-subcommand roster byte for byte
    #[test]
    fn the_help_carries_the_whole_roster_the_refusal_prints() {
        let tokens: Vec<&str> = super::HARNESS_USAGE.split_whitespace().collect();
        for flag in super::TOP_LEVEL_FLAGS {
            if *flag == "-h" || *flag == "--help" || super::installer::VERBS.iter().any(|(v, _)| v == flag) {
                continue;
            }
            assert!(tokens.contains(flag), "{} is a top-level flag the usage line does not spell", flag);
        }
        let usage = super::adopter_usage();
        for arm in super::emit::arms() {
            assert!(usage.contains(&format!(" {},", arm)) || usage.contains(&format!(" {}\n", arm)), "{} not in the help", arm);
        }
        for (_, pointer) in super::POINTERS {
            assert!(usage.lines().any(|l| l.ends_with(&format!(": {}", pointer))), "{} not pointed to: {}", pointer, usage);
            let argv: Vec<String> = pointer.split(' ').map(String::from).collect();
            assert!(super::known_arm(&super::normalize(argv)[0]), "{} points at no arm", pointer);
        }
        let block = usage.split_once("\ngate harness:\n").map(|(b, _)| b).expect("the help heads its roster");
        let last = super::installer::VERBS.last().expect("a verb").0;
        let after = block.split_once(&format!("  {}\n", last)).map(|(_, a)| a).expect("the block lists the last verb");
        assert_eq!(after, format!("{}: {}\n", super::HOOK_POINTER.0, super::HOOK_POINTER.1), "the verb block does not close on the hook pointer");
        assert!(super::emit::lookup(super::HOOK_POINTER.1).is_some(), "the hook pointer names no arm-table row");
        let refusal = super::no_subcommand_refusal();
        let (head, roster) = refusal.split_once('\n').expect("the refusal has a roster after its line");
        assert_eq!(head, "checkwright-gates: no subcommand given");
        let carried = usage.split_once("\ngate harness:\n").map(|(_, r)| r).expect("the help heads its roster");
        assert!(carried.starts_with(roster), "the help's roster differs from the refusal's:\n{}\n---\n{}", carried, roster);
        assert_eq!(&carried[roster.len()..], "\nhttps://checkwright.dev\n");
    }

    // spec: gate-sdk/SPEC.md §check-gate-binary-fresh — the executed cross-substrate
    // coupling for the stamp, the shape check-knob-default-coupling's disposition sets:
    // the baked constant against the shell library's computation of the same thing
    #[test]
    fn source_stamp_agrees_with_the_shell_library() {
        let _knobs = crate::knobenv::lock();
        // spec: gate-sdk/SPEC.md §The path-dialect contract — recorded verdict: cargo's build-time
        // constant reaches only directory-consuming APIs here, `walk::toplevel_in`'s `-C` and
        // `Command::current_dir`, and is never composed, so it is owed no crossing
        let crate_dir = env!("CARGO_MANIFEST_DIR");
        let root = crate::walk::toplevel_in(crate_dir).expect("cannot resolve the repo toplevel");

        let out = crate::proc::run_with_env_in(
            &crate::programs::BASH,
            &["-c", "source gate-sdk/lib/gate.sh; gate_native_source_stamp"],
            &[("GATE_SDK_NATIVE_CRATE".to_string(), crate_dir.to_string())],
            Some(std::path::Path::new(&root)),
        )
        .expect("cannot run the shell stamp computation");
        let stdout = out.stdout().unwrap_or_else(|| {
            panic!("gate_native_source_stamp failed: {}", out.failure_report().unwrap_or_default())
        });
        let shell = String::from_utf8_lossy(stdout).trim().to_string();
        assert!(!shell.is_empty(), "gate_native_source_stamp emitted nothing");
        assert_eq!(
            env!("CHECKWRIGHT_SOURCE_STAMP"),
            shell,
            "the baked source stamp and gate-sdk/lib/gate.sh's computation of it have \
             diverged — one side's git invocation is no longer the other's, which is \
             exactly the canonicalization drift git-as-hasher exists to prevent"
        );
    }
}
