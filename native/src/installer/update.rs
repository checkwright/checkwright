// spec: installer/SPEC.md §update — init with one added precondition and its argv forwarded
// verbatim: `checkwright.lock` must already exist, so a verb named update can manage an install but
// never perform the first one. Every init flag stays valid, `--dry-run` included.
use super::{lock, refuse, Refusal};
use crate::exit;

pub(super) const USAGE: &[&str] = &[
    "usage: checkwright update [--profile <name>] [--doctrine-only] [--doctrine-reference] [--recipe <name>]... [--no-recipe] [--with-kit <kit>]... [--without-kit <kit>]... [--with-gate <gate>]... [--without-gate <gate>]... [--without-seed <path>]... [--no-selection] [--replace-selection] [--binary <mode>] [--libc <pref>] [--dry-run] [--force] [--no-commit] [--personal] [--user]",
    "",
    "Runs checkwright init with the same arguments, refusing when there is no",
    "existing install for it to update. Every init flag is valid here — see",
    "'checkwright init --help' for what each one does.",
    "",
    "A run passing no selection flag (--with-kit, --without-kit, --with-gate,",
    "--without-gate, --without-seed) re-applies the selection checkwright.lock",
    "records, so you never repeat it; --no-selection clears it.",
];

pub fn run(args: &[String]) -> i32 {
    if super::user::routes(args) {
        return super::user::run("update", args);
    }
    // spec: installer/SPEC.md §The project install — a project install is no vendoring to update,
    // so `--project` is init's alone and never reaches init through this forward
    if super::init::project_routes(args) {
        return super::finish(
            "update",
            Err(refuse("unknown argument: --project", "--project is init's alone: run checkwright init --project <dir>.", exit::USAGE)),
        );
    }
    // spec: installer/SPEC.md §The verbs — `-h`/`--help` is intercepted first and answers on its
    // own, outside any repository precondition, exactly as every other verb's `--help` does.
    if args.iter().any(|a| a == "-h" || a == "--help") {
        for line in USAGE {
            println!("{}", line);
        }
        return 0;
    }
    if let Err(r) = precondition() {
        return super::finish("update", Err(r));
    }
    // spec: installer/SPEC.md §init — everything else, including --dry-run, --force and
    // --no-commit, is init's own contract, unrepeated here.
    super::init::run(args)
}

// spec: installer/SPEC.md §update — the one added precondition, and the whole behavioral
// difference from init. It checks existence only: every other precondition is init's own, one call
// away, and repeating one here would be a second copy that could drift.
// spec: installer/SPEC.md §update — an unresolvable root is not this verb's to own either, so it
// falls through to init's own refusal, which already names the accurate remedy.
fn precondition() -> Result<(), Refusal> {
    let Ok(Some(root)) = super::repo_root() else {
        return Ok(());
    };
    if lock::path(&root).is_file() {
        return Ok(());
    }
    Err(refuse(
        format!("no {} at {}", lock::FILE, root.display()),
        "update manages an install init already made; there isn't one yet. Run 'checkwright init' first.",
        exit::REFUSED,
    ))
}

#[cfg(test)]
mod tests {
    // spec: installer/SPEC.md §The verbs — `--help` answers on its own wherever it sits in argv,
    // which is what keeps it outside the added precondition.
    #[test]
    fn help_answers_from_any_position_and_before_the_precondition() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(super::run(&["--profile".to_string(), "starter".to_string(), "--help".to_string()]), 0);
    }

    // spec: installer/SPEC.md §Selecting kits and gates — the help states the recorded selection's
    // re-application, naming every selection flag and the lock that records it
    #[test]
    fn help_states_the_recorded_selection_is_re_applied() {
        let help = super::USAGE[1..].join(" ");
        for flag in ["--with-kit", "--without-kit", "--with-gate", "--without-gate", "--without-seed", "--no-selection"] {
            assert!(help.contains(flag), "help names no {}", flag);
        }
        assert!(help.contains("re-applies the selection checkwright.lock"), "{}", help);
    }
}
