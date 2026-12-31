// spec: guard-kit/SPEC.md §Layout and configuration — guard-kit's static knob table and validator
use super::{indexed, keyed, removed_held, scalar, Kit, Resolve, Row, Shape, Value, Values, ABSENCE_MEANT, COMPARED, NO_PATH, WRITTEN};
use crate::guard::list::RULES;

fn under(resolve: Resolve, input: &str, base: &str) -> Result<Value, String> {
    resolve(input).map(|(d, _)| Value::Scalar(format!("{}/{}", d.wire(), base)))
}

fn log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "prompt-friction.log")
}

fn wakeup_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "wakeup-attempts.log")
}

fn prior_art_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "prior-art-hits.log")
}

const OFF: &str = "GUARD_KIT_OFF_RULES";

pub const KIT: Kit = Kit {
    root: "guard-kit",
    rows: &[
        Row::derived("GUARD_KIT_LOG", Shape::Scalar, log, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::derived("GUARD_KIT_WAKEUP_LOG", Shape::Scalar, wakeup_log, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::scalar("GUARD_KIT_SETTINGS", ".claude/settings.json").silent(ABSENCE_MEANT),
        Row::scalar("GUARD_KIT_SETTINGS_LOCAL", ".claude/settings.local.json").silent(ABSENCE_MEANT),
        Row::scalar("GUARD_KIT_SETTINGS_USER", "").silent(ABSENCE_MEANT),
        Row::indexed("GUARD_KIT_BREADTH_PROBES", &[]),
        Row::indexed("GUARD_KIT_DOOR_ROOTS", &[]).workflow_elements_at_root().silent(COMPARED),
        Row::keyed("GUARD_KIT_BREADTH_DECLARED", &[]),
        Row::indexed("GUARD_KIT_PRIOR_ART_ROOTS", &[]).silent(ABSENCE_MEANT),
        Row::keyed("GUARD_KIT_PRIOR_ART_MAP", &[]),
        Row::derived("GUARD_KIT_PRIOR_ART_LOG", Shape::Scalar, prior_art_log, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::indexed("GUARD_KIT_SCRATCH_DIRS", &[".tmp"]).silent(WRITTEN),
        Row::indexed(
            "GUARD_KIT_RO_BINS",
            &[
                "grep", "egrep", "fgrep", "rg", "head", "tail", "cat", "wc", "sort", "uniq", "cut", "tr", "nl",
                "rev", "tac", "paste", "comm", "column", "diff", "jq", "find", "ls", "xargs", "sed", "awk",
            ],
        ),
        Row::keyed("GUARD_KIT_RO_FORMS", &[]),
        Row::scalar("GUARD_KIT_SCRATCH_POWERSHELL", ""),
        Row::scalar("GUARD_KIT_UNREAD_POSTURE", "off").empty_takes_default(),
        Row::scalar("GUARD_KIT_UNREAD_ROOT", "advise").empty_takes_default().silent(NO_PATH),
        Row::scalar("GUARD_KIT_CONFINEMENT_REACH", "main-checkout").empty_takes_default().silent(NO_PATH),
        Row::indexed(OFF, &[]),
        Row::indexed("GUARD_KIT_UNTRUSTED_ROOTS", &[]).silent(COMPARED),
        Row::scalar("GUARD_KIT_UNTRUSTED_PREFIXES", "").words(),
        Row::scalar(
            "GUARD_KIT_UNTRUSTED_HANDLERS",
            "ls cp mv rm ln mkdir rmdir touch chmod stat du find xargs cd pushd test [ [[ echo printf realpath readlink basename dirname rsync cksum md5sum b2sum sha1sum sha224sum sha256sum sha384sum sha512sum shasum Get-ChildItem gci dir Copy-Item cpi copy Move-Item mi move Remove-Item ri del erase rd Rename-Item rni ren New-Item ni Get-Item gi Get-FileHash Test-Path Resolve-Path Split-Path Join-Path Set-Location sl chdir Push-Location Write-Output Write-Host Set-Content Add-Content Out-File Out-Null Out-String Select-Object Sort-Object Where-Object Measure-Object Format-Table Format-List",
        )
        .words(),
        Row::indexed("GUARD_KIT_CONSUMER_RULES_CMD", &[]).command(),
        Row::scalar("GUARD_KIT_CONSUMER_CASES", "").at_root().reader_refuses(),
        Row::indexed("GUARD_KIT_TOOL_RULES_CMD", &[]).command(),
        Row::scalar("GUARD_KIT_TOOL_CASES", "").at_root().reader_refuses(),
    ],
    validate: Some(("guard config", validate)),
    open_family: false,
    families: &[],
    retired: &[],
    removed: REMOVED,
    env_only: &[],
};

// spec: guard-kit/SPEC.md §Layout and configuration — each removed knob with the notice a configuration
// that still holds it is given
const REMOVED: &[(&str, &str)] = &[
    ("GUARD_KIT_GREP_BINARY_NOTE", "the note on a binary file's match count is gone"),
    ("GUARD_KIT_RO_SCRIPTS", "no script is granted by its name; an allow entry in the harness's settings grants one"),
    ("GUARD_KIT_NONPATH_ARGS", "no rule refuses a path for its spelling"),
    ("GUARD_KIT_APPEND_BINS", "the guard grants no program that writes, only a read-only pipeline, its output into the scratch directory among them"),
    ("GUARD_KIT_WRITE_BINS", "the guard grants no program that writes, only a read-only pipeline, its output into the scratch directory among them"),
    ("GUARD_KIT_SEARCH_TOOLS", "no rule refuses a search for its spelling"),
    ("GUARD_KIT_SCRIPT_INTERPRETERS", "no rule refuses an interpreter's script or inline program"),
    ("GUARD_KIT_WORKTREE_READS", "a confined session's reads are never judged, only its writes"),
    ("GUARD_KIT_EXEC_OVERWRITE", "no rule refuses a program that writes a file in place"),
    ("GUARD_KIT_INLINE_EVAL", "no rule refuses an inline program; GUARD_KIT_UNREAD_POSTURE = refuse takes one the guard cannot read"),
    ("GUARD_KIT_CHILD_ONLY_RULES", "no rule is held to children alone; every rule the list could name is gone"),
    ("GUARD_KIT_MONITOR", "a Monitor call's command meets the same list as any other"),
    ("GUARD_KIT_RECORD_TREE", "a launch with no record is not refused; a recorded one is held as before"),
    ("GUARD_KIT_UNREAD_LOG", "no unread call is logged"),
    ("GUARD_KIT_CONSUMER_VARIANT_LIMITS", "the guard's test runner derives no respelling of a consumer's rows"),
];

// spec: guard-kit/SPEC.md §Layout and configuration — the removed rules, which GUARD_KIT_OFF_RULES may
// still name
const GONE: &[&str] = &[
    "cd_compound", "git_c_root", "scratch_redirect", "abs_script", "abs_prefix", "expansion", "brace_glyph",
    "sed_file", "inline_eval", "find_glob", "find_exec", "cat_file", "git_grep", "pgrep_self_match", "bare_sleep",
    "background_no_record", "wait_no_producer", "git_stash", "exec_in_place_write", "watch_interval",
    "truncate_scratch", "append_scratch", "bounded_wait", "bounded_write", "allowlist_chain", "git_rewrite",
    "script_interpreter", "grant_path_slot", "emitter_write", "shell_wrapper",
];

// spec: guard-kit/SPEC.md §Layout and configuration — the notice: one line for each removed knob, each
// removed rule turned off, and the posture value that reads as another
pub fn notice() -> Result<String, String> {
    let mut lines: Vec<String> =
        removed_held(&KIT)?.into_iter().map(|(name, what)| format!("{} is removed and its line is skipped: {}", name, what)).collect();
    let crate::knobs::Value::Indexed(off) = super::resolve(OFF)?.0 else { return Err(format!("{} is not a list", OFF)) };
    lines.extend(off.iter().filter(|r| GONE.contains(&r.as_str())).map(|r| format!("{} names '{}', a removed rule: the guard refuses no call for it", OFF, r)));
    if super::resolve(POSTURE)?.0.wire() == "advise" {
        lines.push(format!("{} = advise reads as off: an unread call passes with nothing said", POSTURE));
    }
    Ok(lines.iter().map(|l| format!("guard-kit: {}. Take it out of the configuration.\n", l)).collect())
}

const POSTURE: &str = "GUARD_KIT_UNREAD_POSTURE";

// spec: guard-kit/SPEC.md §Layout and configuration — each selector and switch with the words it takes,
// an empty value passing where its row takes the default for one
const SELECTORS: &[(&str, &[&str])] = &[
    (POSTURE, &["off", "refuse", "advise"]),
    ("GUARD_KIT_UNREAD_ROOT", &["off", "advise", "refuse"]),
    ("GUARD_KIT_CONFINEMENT_REACH", &["main-checkout", "own-root"]),
];

// spec: guard-kit/SPEC.md §Layout and configuration — a selector or switch takes its own values only,
// so a misspelt `off` refuses; an untrusted prefix is one component; the PowerShell host is empty or
// a program named `pwsh` or `powershell`, read as `PATH` names it
fn validate(v: &Values) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    for (knob, words) in SELECTORS {
        let empty = KIT.row(knob).is_some_and(|r| r.empty_takes_default);
        if let Some(s) = scalar(v, knob).filter(|s| !words.contains(s) && !(empty && s.is_empty())) {
            errs.push(format!("{} must be {} (got '{}')", knob, words.join("|"), s));
        }
    }
    let prefixes = scalar(v, "GUARD_KIT_UNTRUSTED_PREFIXES").unwrap_or_default();
    if let Some(p) = prefixes.split_whitespace().find(|p| p.contains('/')) {
        errs.push(format!("GUARD_KIT_UNTRUSTED_PREFIXES members are component prefixes and hold no '/' (got '{}')", p));
    }
    let host = scalar(v, "GUARD_KIT_SCRATCH_POWERSHELL");
    errs.extend(host.and_then(|s| crate::substrate::host_refusal("GUARD_KIT_SCRATCH_POWERSHELL", s)));
    for (key, value) in keyed(v, "GUARD_KIT_PRIOR_ART_MAP").unwrap_or_default().iter() {
        errs.extend(map_refusal(key, value));
    }
    let off = indexed(v, OFF).unwrap_or_default().iter().filter(|r| !r.is_empty());
    errs.extend(off.filter(|r| !RULES.iter().any(|l| l.name == **r) && !GONE.contains(&r.as_str())).map(|r| {
        let names: Vec<&str> = RULES.iter().map(|l| l.name).collect();
        format!("{} members are the guard's rules, {} (got '{}')", OFF, names.join(", "), r)
    }));
    errs
}

// spec: guard-kit/SPEC.md §Layout and configuration — a prior-art map value names a file and a
// heading either side of its `§`
fn map_refusal(key: &str, value: &str) -> Option<String> {
    match value.split_once('§') {
        Some((file, heading)) if !file.trim().is_empty() && !heading.trim().is_empty() => None,
        _ => Some(format!(
            "GUARD_KIT_PRIOR_ART_MAP[{}] must be <file>§<heading>, a file and a heading either side of the § (got '{}')",
            key, value
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §Layout and configuration — a map value with no `§`, or an empty side
    #[test]
    fn a_prior_art_map_value_names_a_file_and_a_heading() {
        assert_eq!(map_refusal("release", "RELEASING.md§The procedure"), None);
        for bad in ["RELEASING.md", "§The procedure", "RELEASING.md§", " § "] {
            assert!(map_refusal("release", bad).is_some_and(|e| e.contains("release")), "{:?}", bad);
        }
    }

    // spec: guard-kit/SPEC.md §Layout and configuration — each selector is a scalar row whose default
    // it takes, and refuses an unlisted word naming the knob and the listed words; an empty value
    // passes exactly where the row takes the default for one
    #[test]
    fn every_selector_takes_its_listed_words_and_its_default() {
        for (knob, words) in SELECTORS {
            let row = KIT.row(knob).unwrap_or_else(|| panic!("{} has no row", knob));
            let crate::knobs::Default::Scalar(d) = row.default else { panic!("{} is no scalar row", knob) };
            assert!(words.contains(&d), "{} defaults to '{}', a word it refuses", knob, d);
            let errs = |s: &str| {
                let mut v = Values::new();
                v.insert(knob, (Value::Scalar(s.to_string()), crate::knobs::Origin::Tracked));
                validate(&v)
            };
            assert!(words.iter().all(|w| errs(w).is_empty()), "{}", knob);
            assert_eq!(errs("").is_empty(), row.empty_takes_default, "{}", knob);
            let e = errs("no-such-word");
            assert!(e.len() == 1 && e[0] == format!("{} must be {} (got 'no-such-word')", knob, words.join("|")), "{:?}", e);
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the off list takes every listed rule and every
    // removed one, and a name that was never a rule refuses
    #[test]
    fn an_off_member_is_a_listed_or_a_removed_rule() {
        let listed = |name: &str| {
            let mut v = Values::new();
            v.insert(OFF, (Value::Indexed(vec![name.to_string()]), crate::knobs::Origin::Tracked));
            validate(&v)
        };
        for ok in RULES.iter().map(|r| r.name).chain(GONE.iter().copied()) {
            assert!(listed(ok).is_empty(), "{}", ok);
        }
        assert!(GONE.iter().all(|g| !RULES.iter().any(|r| r.name == *g)));
        for bad in ["no_such_rule", "Expansion", " expansion"] {
            let e = listed(bad);
            assert!(e.len() == 1 && e[0].starts_with(OFF) && e[0].contains(&format!("'{}'", bad)), "{:?}", e);
        }
    }

    // spec: guard-kit/SPEC.md §Layout and configuration — a removed knob loads from a file in any form and
    // from the environment, and the notice says so once for each thing the configuration still holds
    #[test]
    fn the_notice_names_what_the_configuration_still_holds() {
        let env = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-guard-notice-{}", std::process::id()));
        std::fs::create_dir_all(&d).expect("scratch");
        let file = crate::walk::child(&d, "guard-config.knobs").display().to_string();
        let ask = |body: &str| {
            std::fs::write(&file, body).expect("write");
            crate::knobs::reset(&env);
            notice()
        };
        env.set("GUARD_KIT_KNOB_FILE", &file);
        assert_eq!(ask("GUARD_KIT_OFF_RULES[] = delete_root\n").as_deref(), Ok(""));
        let held = ask("GUARD_KIT_MONITOR = background\nGUARD_KIT_RO_SCRIPTS[] = a\nGUARD_KIT_RO_SCRIPTS[] = b\nGUARD_KIT_NONPATH_ARGS[x] = y\nGUARD_KIT_OFF_RULES[] = expansion\nGUARD_KIT_UNREAD_POSTURE = advise\n").expect("it loads");
        env.set("GUARD_KIT_CHILD_ONLY_RULES", "x");
        let exported = ask("");
        env.remove("GUARD_KIT_CHILD_ONLY_RULES");
        env.remove("GUARD_KIT_KNOB_FILE");
        crate::knobs::reset(&env);
        assert_eq!(held.lines().count(), 5, "{}", held);
        for part in ["GUARD_KIT_MONITOR is removed", "GUARD_KIT_RO_SCRIPTS", "GUARD_KIT_NONPATH_ARGS", "'expansion'", "reads as off"] {
            assert!(held.contains(part), "{} in {}", part, held);
        }
        assert!(exported.is_ok_and(|n| n.contains("GUARD_KIT_CHILD_ONLY_RULES")));
    }
}
