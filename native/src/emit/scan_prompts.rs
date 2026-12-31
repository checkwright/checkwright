// spec: guard-kit/SPEC.md §scan-prompts — the ranker over the friction log, keyed by the plain read.
// A table member, because it reads three consumer knobs.
use crate::exit::Fault;
use crate::guard;
use crate::guard::plain::{Call, Segment, Shell};
use crate::walk;
use serde_json::Value;

// spec: guard-kit/SPEC.md §scan-prompts — the three guard-kit table rows the arm reads
pub const KNOBS: &[&str] = &[
    "GUARD_KIT_LOG",
    "GUARD_KIT_SETTINGS",
    "GUARD_KIT_SETTINGS_LOCAL",
];

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the usage a refusal prints, since the `-h`/
// `--help` half retires to the front-end and the shape half does not.
pub const USAGE: &str = "usage: --emit scan-prompts [--count] [--] [<log>]\n  ranks the friction log's prompting calls; \"--\" admits a log path beginning with \"-\"";

// spec: guard-kit/SPEC.md §scan-prompts — the harness's own built-in read-only auto-allows, a
// public and harness-wide vocabulary rather than any consumer's, so they are kit literals and
// mint no knob (§The generic ruleset).
const GIT_RO: &[&str] = &[
    "status", "log", "diff", "show", "blame", "branch", "tag", "remote", "ls-files", "ls-remote",
    "rev-parse", "describe", "shortlog", "cat-file", "for-each-ref", "worktree", "reflog",
];
const DOCKER_RO: &[&str] = &["ps", "images", "logs", "inspect", "version"];

// spec: guard-kit/SPEC.md §scan-prompts — the common multi-command binaries the ranking key
// sub-keys on: shell-substrate knowledge, naming no project's toolchain.
const MULTI_COMMAND: &[&str] = &[
    "git", "gh", "cargo", "docker", "npm", "bun", "yarn", "pnpm", "bash", "sh", "kubectl",
    "python", "python3",
];

// spec: guard-kit/SPEC.md §scan-prompts — the one group of the commands the plain read reports unread
pub const UNREAD: &str = "unread";
const SAMPLE_MAX: usize = 80;

// spec: guard-kit/SPEC.md §scan-prompts — the committed `Bash(...)` allow inners, parsed in-crate:
// the member carries no external-program dependency an absent `jq` could take, which is what keeps
// an unreadable allowlist from reading as an empty one on a machine that merely lacks a tool.
pub fn allow_inners(text: &str) -> Vec<String> {
    let doc: Value = match serde_json::from_str(text) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    crate::hook::binding::allow_array(&doc)
        .map(|a| {
            a.iter()
                .filter_map(|e| e.as_str())
                .filter_map(crate::hook::binding::shell_rule_open)
                .map(|s| s.strip_suffix(')').unwrap_or(s).to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn read_allow(path: &str) -> Vec<String> {
    std::fs::read(path)
        .map(|b| allow_inners(&String::from_utf8_lossy(&b)))
        .unwrap_or_default()
}

// spec: guard-kit/SPEC.md §scan-prompts — the match core is `guard::allow_match`, spelled nowhere
// here: this member and `--emit-compare-settings-allow` compute the same predicate, so one holder
// is what keeps an edit from changing one member's verdicts while the other's stay right.
fn granted_by(c: &str, pats: &[String]) -> bool {
    pats.iter()
        .filter(|p| !p.is_empty())
        .any(|p| guard::allow_match(c, p))
}

fn read(line: &str, shell: Shell) -> Call {
    Call::read(line, shell, "/", guard::host::home().as_deref())
}

// spec: guard-kit/SPEC.md §scan-prompts — one segment covered by an allow entry or by a harness
// read-only git/docker built-in
fn covered(seg: &Segment, pats: &[&[String]]) -> bool {
    let word = |i: usize| seg.words.get(i).map_or("", |w| w.value.as_str());
    match word(0) {
        "git" if GIT_RO.contains(&word(1)) => true,
        "docker" if DOCKER_RO.contains(&word(1)) => true,
        _ => pats.iter().any(|p| granted_by(&seg.text, p)),
    }
}

fn granted(call: &Call, pats: &[&[String]]) -> bool {
    call.whole() && call.segments.iter().all(|s| covered(s, pats))
}

// spec: guard-kit/SPEC.md §The shell guard — the member's fall-through log encoding, reversed
pub fn decode(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.peek() {
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                _ => {
                    out.push('\\');
                    continue;
                }
            }
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

// spec: guard-kit/SPEC.md §scan-prompts — the key: the first segment's program, and its first word
// where the program takes subcommands
fn key(call: &Call) -> String {
    if !call.whole() {
        return UNREAD.to_string();
    }
    let Some(seg) = call.segments.first() else { return String::new() };
    match seg.args().first() {
        Some(w) if MULTI_COMMAND.contains(&seg.program.as_str()) => format!("{} {}", seg.program, w.value),
        _ => seg.program.clone(),
    }
}

pub fn ranking_key(line: &str) -> String {
    key(&read(line, Shell::Bash))
}

// spec: guard-kit/SPEC.md §scan-prompts — the split over the Bash lines: the prompting share, the
// overlay-covered share and the logged denominator; the PowerShell lines are counted apart.
#[derive(Default)]
pub struct Tally {
    pub prompting: Vec<(String, u64)>,
    pub overlay: Vec<(String, u64)>,
    pub powershell: Vec<(String, u64)>,
    pub sample: Option<String>,
    pub total: u64,
    pub overlay_total: u64,
    pub logged: u64,
}

// spec: guard-kit/SPEC.md §scan-prompts — a PowerShell line's key: its first program, lowercased
// because PowerShell command names ignore case.
pub fn powershell_key(line: &str) -> String {
    let call = read(line, Shell::PowerShell);
    if !call.whole() {
        return UNREAD.to_string();
    }
    call.segments.first().map(|s| s.program.to_lowercase()).unwrap_or_default()
}

fn bump(into: &mut Vec<(String, u64)>, key: &str) {
    match into.iter_mut().find(|(k, _)| k == key) {
        Some(e) => e.1 += 1,
        None => into.push((key.to_string(), 1)),
    }
}

// spec: guard-kit/SPEC.md §scan-prompts — the ranking's order: occurrences descending, and a tie
// broken by descending key bytes, which is what the holder's `sort -rn` last-resort comparison
// under `-r` produces.
fn ranked(rows: &[(String, u64)]) -> Vec<&(String, u64)> {
    let mut out: Vec<&(String, u64)> = rows.iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    out
}

pub fn tally(log_text: &str, allow: &[String], overlay: &[String]) -> Tally {
    let mut t = Tally {
        logged: log_text.bytes().filter(|b| *b == b'\n').count() as u64,
        ..Tally::default()
    };
    // spec: guard-kit/SPEC.md §scan-prompts — the reader is `while IFS= read -r line`, which
    // assigns an unterminated final line and returns non-zero, so the loop body never sees it.
    let mut lines: Vec<&str> = log_text.split('\n').collect();
    if !log_text.ends_with('\n') {
        lines.pop();
    }
    for raw in lines {
        // spec: guard-kit/SPEC.md §scan-prompts — a raw tab marks a PowerShell line, which the grant
        // test cannot read, so it is keyed apart and on no Bash count.
        if let Some((crate::hook::binding::TOOL_POWERSHELL, cmd)) = raw.split_once('\t') {
            let key = powershell_key(&decode(cmd));
            if !key.is_empty() {
                bump(&mut t.powershell, &key);
            }
            t.logged -= 1;
            continue;
        }
        if raw.is_empty() {
            continue;
        }
        let line = decode(raw);
        let call = read(&line, Shell::Bash);
        let key = key(&call);
        if key.is_empty() || granted(&call, &[allow]) {
            continue;
        }
        if granted(&call, &[allow, overlay]) {
            bump(&mut t.overlay, &key);
            t.overlay_total += 1;
            continue;
        }
        if key == UNREAD && t.sample.is_none() {
            t.sample = Some(line.lines().next().unwrap_or_default().chars().take(SAMPLE_MAX).collect());
        }
        bump(&mut t.prompting, &key);
        t.total += 1;
    }
    t
}

fn scan(log: &str, settings: &str, settings_local: &str) -> Tally {
    let text = std::fs::read(log)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    tally(&text, &read_allow(settings), &read_allow(settings_local))
}

// spec: drift-kit/SPEC.md §Bundled KPIs — the two integers `kpi-prompt-friction` reads, handed
// over in-crate: distinct prompting patterns and prompting calls, overlay-covered excluded.
pub fn count(log: &str, settings: &str, settings_local: &str) -> (u64, u64) {
    let t = scan(log, settings, settings_local);
    (t.prompting.len() as u64, t.total)
}

fn rank_section(rows: &[(String, u64)], out: &mut String) {
    for (key, n) in ranked(rows) {
        out.push_str(&format!("{:>5}x  {}\n", n, key));
    }
}

// spec: guard-kit/SPEC.md §scan-prompts — the overlay-covered share: a separate, visibly-advisory
// section below the headline, never mixed into it, and absent entirely when it is empty.
fn overlay_section(t: &Tally, settings_local: &str, out: &mut String) {
    if t.overlay.is_empty() {
        return;
    }
    out.push('\n');
    out.push_str("--- Overlay-covered (advisory — did NOT prompt; granted only by the uncommitted\n");
    out.push_str(&format!(
        "    local overlay {}). Promote the recurring-safe patterns to the\n",
        settings_local
    ));
    out.push_str("    committed allowlist or prune the one-offs (guard-kit/SPEC.md §The triage criterion): ---\n");
    out.push_str(&format!(
        "{} call(s) across {} pattern(s).\n",
        t.overlay_total,
        t.overlay.len()
    ));
    rank_section(&t.overlay, out);
}

// spec: guard-kit/SPEC.md §scan-prompts — the PowerShell fall-throughs: after every other section,
// keyed by command word and never ranked against the allowlist, and absent when there are none.
fn powershell_section(rows: &[(String, u64)], out: &mut String) {
    if rows.is_empty() {
        return;
    }
    let p: u64 = rows.iter().map(|(_, n)| n).sum();
    out.push_str(&format!("\n--- {} PowerShell fall-through(s), not ranked against the allowlist: ---\n", p));
    rank_section(rows, out);
}

fn render(log: &str, settings: &str, settings_local: &str, count_only: bool) -> String {
    // spec: guard-kit/SPEC.md §scan-prompts — an absent or empty log is not a clean tree with a
    // ranking of nothing: the count mode answers `0/0` and the report says the log is empty.
    let empty = std::fs::metadata(log).map(|m| m.len() == 0).unwrap_or(true);
    if empty {
        return if count_only {
            "0/0\n".to_string()
        } else {
            "PROMPT-FRICTION: clean (no fall-through commands logged this iteration)\n".to_string()
        };
    }
    let t = scan(log, settings, settings_local);
    if count_only {
        return format!("{}/{}\n", t.prompting.len(), t.total);
    }
    let mut out = String::new();
    if t.prompting.is_empty() {
        out.push_str(&format!(
            "PROMPT-FRICTION: clean ({} fall-through(s) logged, all allowlisted / auto-allowed)\n",
            t.logged
        ));
        overlay_section(&t, settings_local, &mut out);
        powershell_section(&t.powershell, &mut out);
        return out;
    }
    out.push_str("=== Prompt friction (advisory — triage at close, not a gate) ===\n");
    out.push_str(&format!(
        "{} prompting call(s) across {} pattern(s), from {} logged fall-through(s).\n",
        t.total,
        t.prompting.len(),
        t.logged
    ));
    out.push_str(&format!("log: {}\n\n", log));
    rank_section(&t.prompting, &mut out);
    if let Some(s) = &t.sample {
        out.push_str(&format!("  {}: a command the plain read does not open, such as: {}\n", UNREAD, s));
    }
    out.push_str("\nTriage each by the criterion (guard-kit/SPEC.md §The triage criterion):\n");
    out.push_str("  (a) allowlist entry — safe & already in the form to reinforce,\n");
    out.push_str("  (b) guard rule — a harmful act the kit does not list, or logic a glob can't express,\n");
    out.push_str("  (c) habit change — a true one-off.\n");
    overlay_section(&t, settings_local, &mut out);
    powershell_section(&t.powershell, &mut out);
    out.push_str(&closing_line(log));
    out
}

// spec: gate-sdk/SPEC.md §The workflow directory — a read log drains by rotation, so the closing
// line names the drain's removal after a drain was ranked, and the drain itself otherwise
fn closing_line(log: &str) -> String {
    match log.strip_suffix(".drain") {
        Some(stem) => format!("\nThen remove the drained log:  --emit capture-drain --done {}\n", stem),
        None => format!("\nDrain the log before triaging it:  --emit capture-drain {}\n", log),
    }
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the log positional selects the rule's input corpus
// rather than resolved config, so it composes with `--count` in either order; an unrecognized
// `-`-prefixed positional is a refusal and `--` ends option processing.
fn parse(args: &[String]) -> Result<(bool, Option<&str>), Fault> {
    let mut count_only = false;
    let mut log_arg: Option<&str> = None;
    let mut options = true;
    for a in args {
        if options {
            if a == "--" {
                options = false;
                continue;
            }
            if a == "--count" {
                count_only = true;
                continue;
            }
            if a.starts_with('-') {
                return Err(Fault::usage(format!("unrecognized option: {}\n{}", a, USAGE)));
            }
        }
        if a.is_empty() {
            continue;
        }
        log_arg = Some(a);
    }
    Ok((count_only, log_arg))
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let (count_only, log_arg) = parse(args)?;
    let log = match log_arg {
        Some(l) => l.to_string(),
        None => walk::knob_scalar("GUARD_KIT_LOG").map_err(Fault::refused)?,
    };
    let settings = walk::knob_scalar("GUARD_KIT_SETTINGS").map_err(Fault::refused)?;
    let settings_local = walk::knob_scalar("GUARD_KIT_SETTINGS_LOCAL").map_err(Fault::refused)?;
    Ok(render(&log, &settings, &settings_local, count_only))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    // spec: gate-sdk/SPEC.md §The workflow directory — the closing line never names a truncate
    #[test]
    fn the_closing_line_names_the_drain_never_a_truncate() {
        assert_eq!(
            closing_line(".workflow/p.log.drain"),
            "\nThen remove the drained log:  --emit capture-drain --done .workflow/p.log\n"
        );
        assert_eq!(
            closing_line(".workflow/p.log"),
            "\nDrain the log before triaging it:  --emit capture-drain .workflow/p.log\n"
        );
    }

    fn covers(line: &str, allow: &[&str]) -> bool {
        granted(&read(line, Shell::Bash), &[&argv(allow)])
    }

    // spec: guard-kit/SPEC.md §scan-prompts — program and first word of the first segment, one group
    // for a command with an unread segment
    #[test]
    fn the_key_is_the_program_and_a_subcommand_and_an_unread_command_is_one_group() {
        for (line, want) in [
            ("git status --short", "git status"),
            ("make build", "make"),
            ("timeout 30 git log", "git log"),
            ("mkdir -p .tmp && cat > .tmp/c.md", "mkdir"),
            ("f() { ls; }; f", UNREAD),
        ] {
            assert_eq!(ranking_key(line), want, "{:?}", line);
        }
        let t = tally("make x\nf() { ls; }; f\ng() { ls; }; g\n", &[], &[]);
        assert_eq!((t.prompting.len(), t.total), (2, 3));
        assert!(t.sample.is_some_and(|s| s.starts_with("f() {")));
    }

    // spec: guard-kit/SPEC.md §scan-prompts — covered only where EVERY segment is
    #[test]
    fn an_entry_covers_a_command_only_where_it_covers_each_segment() {
        assert!(covers("git status && ls", &["ls"]));
        assert!(!covers("git status && rm -rf x", &["git status*", "ls"]));
        assert!(covers("git diff", &[]), "a harness built-in did not cover");
        assert!(!covers("git push", &[]));
        assert!(covers("echo 'a;b'", &["echo *"]));
    }

    // spec: guard-kit/SPEC.md §scan-prompts — the overlay share is excluded from the headline, so
    // the count is a true prompt count rather than an upper bound
    #[test]
    fn an_overlay_only_grant_is_off_the_headline_and_on_the_advisory_ranking() {
        let allow = vec!["git status:*".to_string(), "ls".to_string()];
        let overlay = vec!["npm test".to_string()];
        let log = "npm test\ngit status && rm -rf x\ngit status && ls\nmake build\n";
        let t = tally(log, &allow, &overlay);
        assert_eq!((t.prompting.len(), t.total), (2, 2));
        assert_eq!((t.overlay.len(), t.overlay_total), (1, 1));
        assert_eq!(t.overlay[0].0, "npm test");
        assert_eq!(t.logged, 4);
    }

    // spec: guard-kit/SPEC.md §scan-prompts — a tab-marked line is a PowerShell call: keyed by its
    // lowercased command word, and on no Bash count
    #[test]
    fn a_powershell_line_is_counted_apart_and_moves_no_bash_count() {
        let bash = "make build\ngit status && rm -rf x\n";
        let mixed = "PowerShell\tGet-ChildItem -Recurse\nmake build\nPowerShell\tget-childitem | Select-Object -First 3\nPowerShell\tgit log `; x\ngit status && rm -rf x\n";
        let (b, m) = (tally(bash, &[], &[]), tally(mixed, &[], &[]));
        assert_eq!((m.prompting.clone(), m.total, m.logged), (b.prompting.clone(), b.total, b.logged));
        assert_eq!(m.powershell, vec![("get-childitem".to_string(), 2), ("git".to_string(), 1)]);
        assert_eq!(powershell_key("Remove-Item x\\ny"), "rm");
    }

    // spec: guard-kit/SPEC.md §The shell guard — the three pairs decode; any other backslash, a
    // trailing lone one included, stays literal
    #[test]
    fn the_decode_reverses_the_three_pairs_and_leaves_any_other_backslash_literal() {
        assert_eq!(decode("a\\nb\\tc\\\\d"), "a\nb\tc\\d");
        assert_eq!(decode("grep \\$x \\"), "grep \\$x \\");
        assert_eq!(decode("\\\\n"), "\\n");
    }

    // spec: guard-kit/SPEC.md §scan-prompts — occurrences descending, a tie broken by descending
    // key bytes, which is what the holder's `sort -rn` produced
    #[test]
    fn the_ranking_orders_by_occurrences_then_by_descending_key_bytes() {
        let rows = vec![
            ("alpha".to_string(), 3),
            ("Mixed".to_string(), 3),
            ("mid".to_string(), 5),
            ("zebra".to_string(), 3),
        ];
        let order: Vec<&str> = ranked(&rows).iter().map(|r| r.0.as_str()).collect();
        assert_eq!(order, vec!["mid", "zebra", "alpha", "Mixed"]);
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — the shape refusal crosses the port and the
    // `--` escape is what keeps it a fix rather than a capability loss
    #[test]
    fn an_unrecognized_dash_argument_is_refused_and_a_separator_admits_it() {
        let err = parse(&argv(&["--count", "--nonsense"]))
            .expect_err("a typo of the tool's own flag was absorbed as a log path");
        assert!(err.contains("--nonsense"), "the refusal named no offender: {}", err);
        for flag in ["-h", "--help"] {
            assert!(parse(&argv(&[flag])).is_err(), "{} was taken as a log path", flag);
        }
        assert_eq!(
            parse(&argv(&["--", "-dash.log"])).expect("the separator did not end option processing"),
            (false, Some("-dash.log"))
        );
    }

    // spec: guard-kit/SPEC.md §scan-prompts — the log positional and `--count` compose in either
    // order, which is what the single-argument parse this replaced silently broke
    #[test]
    fn the_log_positional_and_the_count_flag_compose_in_either_order() {
        for order in [["--count", "x.log"], ["x.log", "--count"]] {
            assert_eq!(
                parse(&argv(&order)).expect("a legitimate argv pair was refused"),
                (true, Some("x.log")),
                "the pair did not compose in the order {:?}",
                order
            );
        }
    }

    // spec: guard-kit/SPEC.md §scan-prompts — `--count` emits `<patterns>/<occurrences>`, and an
    // absent log answers `0/0` rather than a report of nothing
    #[test]
    fn the_count_mode_emits_the_two_integers_and_an_absent_log_is_zero_over_zero() {
        let dir = crate::scratch::temp(format!("cw-scan-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        let log = dir.join("friction.log");
        std::fs::write(&log, "make build\nmake build\n").expect("cannot write the fixture log");
        let p = log.display().to_string();
        let settings = walk::child(&dir, "settings.json").display().to_string();
        assert_eq!(count(&p, &settings, &settings), (1, 2));
        assert_eq!(render(&p, &settings, &settings, true), "1/2\n");
        let absent = walk::child(&dir, "nothing.log").display().to_string();
        assert_eq!(render(&absent, &settings, &settings, true), "0/0\n");
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: guard-kit/SPEC.md §scan-prompts — the allow inners are parsed in-crate, so a document
    // no parser can read is an empty allowlist rather than a machine-wide dependency
    #[test]
    fn the_allow_inners_are_the_bash_grants_stripped_of_their_wrapper() {
        assert_eq!(
            allow_inners(r#"{"permissions":{"allow":["Bash(ls)","Read(x)","Bash(git status:*)"]}}"#),
            vec!["ls".to_string(), "git status:*".to_string()]
        );
        assert!(allow_inners("{not json").is_empty());
        assert!(allow_inners(r#"{"permissions":{}}"#).is_empty());
    }
}
