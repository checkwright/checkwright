// spec: guard-kit/SPEC.md §Layout and configuration — guard-kit's static knob table and validator
use super::{indexed, keyed, scalar, Kit, Resolve, Row, Shape, Value, Values, ABSENCE_MEANT, COMPARED, NO_PATH, WRITTEN};
use crate::guard::engine::Posture;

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

fn unread_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "unread-calls.log")
}

const CHILD_ONLY: &str = "GUARD_KIT_CHILD_ONLY_RULES";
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
        Row::scalar("GUARD_KIT_GREP_BINARY_NOTE", "on").empty_takes_default(),
        Row::indexed("GUARD_KIT_RO_SCRIPTS", &["check-*.sh"]).silent(COMPARED),
        Row::indexed("GUARD_KIT_SCRATCH_DIRS", &[".tmp"]).silent(WRITTEN),
        Row::indexed(
            "GUARD_KIT_RO_BINS",
            &[
                "grep", "egrep", "fgrep", "rg", "head", "tail", "cat", "wc", "sort", "uniq", "cut", "tr", "nl",
                "rev", "tac", "paste", "comm", "column", "diff", "jq", "find", "ls", "xargs", "sed", "awk",
            ],
        ),
        Row::keyed("GUARD_KIT_RO_FORMS", &[]),
        Row::keyed("GUARD_KIT_NONPATH_ARGS", &[]),
        Row::indexed("GUARD_KIT_APPEND_BINS", &["cat", "printf", "echo"]),
        Row::indexed("GUARD_KIT_WRITE_BINS", &["mkdir", "touch", "rm", "rmdir", "mv", "cp", "tee", "find"]),
        Row::indexed("GUARD_KIT_SEARCH_TOOLS", &["Glob", "Grep"]),
        Row::indexed(
            "GUARD_KIT_SCRIPT_INTERPRETERS",
            &["python", "python3", "node", "deno", "ruby", "perl", "php", "zsh"],
        ),
        Row::scalar("GUARD_KIT_WORKTREE_READS", "read-only"),
        Row::scalar("GUARD_KIT_SCRATCH_POWERSHELL", ""),
        Row::scalar("GUARD_KIT_EXEC_OVERWRITE", "block").empty_takes_default(),
        Row::scalar("GUARD_KIT_INLINE_EVAL", "block").empty_takes_default(),
        Row::scalar("GUARD_KIT_UNREAD_POSTURE", "off").empty_takes_default(),
        Row::scalar("GUARD_KIT_UNREAD_ROOT", "advise").empty_takes_default().silent(NO_PATH),
        Row::scalar("GUARD_KIT_CONFINEMENT_REACH", "main-checkout").empty_takes_default().silent(NO_PATH),
        Row::indexed(CHILD_ONLY, &[]),
        Row::indexed(OFF, &[]),
        Row::scalar("GUARD_KIT_MONITOR", "foreground").empty_takes_default(),
        Row::scalar("GUARD_KIT_RECORD_TREE", "optional").empty_takes_default(),
        Row::derived("GUARD_KIT_UNREAD_LOG", Shape::Scalar, unread_log, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::indexed("GUARD_KIT_UNTRUSTED_ROOTS", &["~/Downloads"]).silent(COMPARED),
        Row::scalar("GUARD_KIT_UNTRUSTED_PREFIXES", "").words(),
        Row::scalar(
            "GUARD_KIT_UNTRUSTED_HANDLERS",
            "ls cp mv rm ln mkdir rmdir touch chmod stat du find xargs cd pushd test [ [[ echo printf realpath readlink basename dirname rsync cksum md5sum b2sum sha1sum sha224sum sha256sum sha384sum sha512sum shasum Get-ChildItem gci dir Copy-Item cpi copy Move-Item mi move Remove-Item ri del erase rd Rename-Item rni ren New-Item ni Get-Item gi Get-FileHash Test-Path Resolve-Path Split-Path Join-Path Set-Location sl chdir Push-Location Write-Output Write-Host Set-Content Add-Content Out-File Out-Null Out-String Select-Object Sort-Object Where-Object Measure-Object Format-Table Format-List",
        )
        .words(),
        Row::indexed("GUARD_KIT_CONSUMER_RULES_CMD", &[]).command(),
        Row::scalar("GUARD_KIT_CONSUMER_CASES", "").reader_refuses(),
        Row::scalar("GUARD_KIT_CONSUMER_VARIANT_LIMITS", "").reader_refuses(),
        Row::indexed("GUARD_KIT_TOOL_RULES_CMD", &[]).command(),
        Row::scalar("GUARD_KIT_TOOL_CASES", "").reader_refuses(),
    ],
    validate: Some(("guard config", validate)),
    open_family: false,
    families: &[],
    retired: &[],
    env_only: &[],
};

// spec: guard-kit/SPEC.md §Layout and configuration — each selector and switch with the words it takes,
// an empty value passing where its row takes the default for one
const SELECTORS: &[(&str, &[&str])] = &[
    ("GUARD_KIT_WORKTREE_READS", &["read-only", "off"]),
    ("GUARD_KIT_EXEC_OVERWRITE", &["block", "advise", "off"]),
    ("GUARD_KIT_INLINE_EVAL", &["block", "advise", "off"]),
    ("GUARD_KIT_UNREAD_POSTURE", &["off", "advise", "refuse"]),
    ("GUARD_KIT_UNREAD_ROOT", &["off", "advise", "refuse"]),
    ("GUARD_KIT_CONFINEMENT_REACH", &["main-checkout", "own-root"]),
    ("GUARD_KIT_MONITOR", &["off", "foreground", "background"]),
    ("GUARD_KIT_RECORD_TREE", &["optional", "required"]),
    ("GUARD_KIT_GREP_BINARY_NOTE", &["on", "off"]),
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
    let (scoped, off) = (indexed(v, CHILD_ONLY).unwrap_or_default(), indexed(v, OFF).unwrap_or_default());
    for (knob, list) in [(CHILD_ONLY, &scoped), (OFF, &off)] {
        errs.extend(list.iter().filter(|r| !r.is_empty()).filter_map(|r| steer_refusal(knob, r)));
    }
    let both = off.iter().filter(|r| !r.is_empty() && scoped.contains(r));
    errs.extend(both.map(|r| format!("{} and {} both name '{}', and disagree about a child's call — keep one", OFF, CHILD_ONLY, r)));
    errs
}

// spec: guard-kit/SPEC.md §The session scope — only a rule whose posture row reads `advise` is
// listed on either knob, since a `deny` rule is its act's one gate in every session
fn steer_refusal(knob: &str, name: &str) -> Option<String> {
    let why = match crate::guard::rule_table().iter().find(|r| r.name == name).map(|r| r.posture) {
        Some(Posture::Advise) => return None,
        Some(Posture::Deny) => "its row reads deny, so the guard is the only gate on that act in every session".to_string(),
        Some(Posture::Selector(s)) => format!("{} calibrates it", s.knob()),
        Some(Posture::None) => "it grants or rewrites, and steers nothing".to_string(),
        None => "no generic rule has that name".to_string(),
    };
    Some(format!(
        "{} members are generic rules whose row in the unread posture table reads advise (got '{}': {})",
        knob, name, why
    ))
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

    // spec: guard-kit/SPEC.md §Layout and configuration — the Monitor selector takes its three values
    // and an empty one, and refuses any other
    #[test]
    fn the_monitor_selector_takes_its_own_values_only() {
        let errs = |s: &str| {
            let mut v = Values::new();
            v.insert("GUARD_KIT_MONITOR", (Value::Scalar(s.to_string()), crate::knobs::Origin::Tracked));
            validate(&v)
        };
        for ok in ["off", "foreground", "background", ""] {
            assert!(errs(ok).is_empty(), "{:?}", ok);
        }
        assert!(errs("bg").iter().any(|e| e.contains("GUARD_KIT_MONITOR") && e.contains("'bg'")));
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

    fn listed(lists: &[(&'static str, &[&str])]) -> Vec<String> {
        let mut v = Values::new();
        for (knob, names) in lists {
            let members = names.iter().map(|s| s.to_string()).collect();
            v.insert(*knob, (Value::Indexed(members), crate::knobs::Origin::Tracked));
        }
        validate(&v)
    }

    // spec: guard-kit/SPEC.md §The session scope — over the whole rule table, either list takes every
    // `advise` rule and no other, and an unknown name refuses, naming the knob and the member
    #[test]
    fn a_listed_member_is_a_rule_with_an_advise_row() {
        for knob in [CHILD_ONLY, OFF] {
            assert!(listed(&[(knob, &[])]).is_empty());
            let table = crate::guard::rule_table().iter().map(|r| (r.name, matches!(r.posture, Posture::Advise)));
            for (name, ok) in table.chain([("no_such_rule", false), ("Expansion", false), (" expansion", false)]) {
                let e = listed(&[(knob, &["expansion", name])]);
                assert_eq!(e.len(), usize::from(!ok), "{} {}: {:?}", knob, name, e);
                assert!(ok || e[0].starts_with(knob) && e[0].contains(&format!("'{}'", name)), "{:?}", e);
            }
        }
    }

    // spec: guard-kit/SPEC.md §The session scope — a rule named on both lists refuses, naming both knobs
    // and the member, and two lists sharing none load
    #[test]
    fn a_rule_is_named_on_one_list_only() {
        assert!(listed(&[(CHILD_ONLY, &["expansion"]), (OFF, &["cd_compound", "find_glob"])]).is_empty());
        let e = listed(&[(CHILD_ONLY, &["expansion", "cd_compound"]), (OFF, &["find_glob", "cd_compound"])]);
        assert_eq!(e.len(), 1, "{:?}", e);
        assert!([CHILD_ONLY, OFF, "'cd_compound'"].iter().all(|t| e[0].contains(t)), "{:?}", e);
    }
}
