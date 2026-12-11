// spec: gate-sdk/SPEC.md §check-commit-subject — under the conventional grammar the subject line
// parses as <type>(<scope>)?!?: <summary> with <type> in the shared roster, or matches a
// git-generated carve-out; under either grammar setting each set width bound holds
use crate::exit;
use crate::fresh;
use crate::proc;
use crate::programs;
use crate::walk;
use std::path::Path;

// spec: gate-sdk/SPEC.md §check-commit-subject — the `(\([a-z0-9./-]+\))?!?: ` tail of the
// conventional grammar, read off the remainder a roster type already consumed: an optional
// parenthesised scope token, an optional `!` break marker, then `: ` and a non-empty summary
fn tail_parses(rest: &str) -> bool {
    let rest = match rest.strip_prefix('(') {
        Some(inner) => match inner.find(')') {
            Some(i) => {
                let token = &inner[..i];
                if token.is_empty()
                    || !token
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"./-".contains(&b))
                {
                    return false;
                }
                &inner[i + 1..]
            }
            None => return false,
        },
        None => rest,
    };
    let rest = rest.strip_prefix('!').unwrap_or(rest);
    match rest.strip_prefix(": ") {
        Some(summary) => !summary.is_empty(),
        None => false,
    }
}

// spec: lifecycle-kit/SPEC.md §check-stamp-subject — the scope token of a subject this grammar
// parses, the type being any lowercase run: roster membership stays check-commit-subject's to judge.
pub fn scope_token(subject: &str) -> Option<&str> {
    let open = subject.find('(')?;
    let ty = &subject[..open];
    if ty.is_empty() || !ty.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    let rest = &subject[open..];
    if !tail_parses(rest) {
        return None;
    }
    rest[1..].split(')').next()
}

// spec: gate-sdk/SPEC.md §check-commit-subject — the roster alternation, split on the single
// space the shell's `tr ' ' '|'` splits on, so a roster spelling reaches the same alternatives
// here as it reaches the shell form's ERE
fn parses(subject: &str, roster: &str) -> bool {
    for t in roster.split(' ') {
        if let Some(rest) = subject.strip_prefix(t) {
            if tail_parses(rest) {
                return true;
            }
        }
    }
    carve_out(subject)
}

// spec: gate-sdk/SPEC.md §check-commit-subject — the git-generated carve-outs: git authors
// these subjects itself, so rejecting them, by parse or by width, would red on commits no author wrote
fn carve_out(subject: &str) -> bool {
    ["Merge ", "Revert ", "fixup! ", "squash! "]
        .iter()
        .any(|c| subject.starts_with(c))
}

// spec: gate-sdk/SPEC.md §check-commit-subject — the help both modes print, naming the roster and
// never the subject
fn print_help(roster: &str) {
    println!("  help: open the subject with a roster type followed by ': ' and a summary");
    println!("        (e.g. 'feat(scope): …'); the roster is GATE_SDK_COMMIT_TYPES");
    println!("        (default: {}). git's own Merge/Revert/fixup!/squash! forms are", roster);
    println!("        carve-outs — do not reword them.");
}

fn print_width_help() {
    println!("  help: rewrap each named line within its bound; the bounds are");
    println!("        GATE_SDK_COMMIT_SUBJECT_WIDTH and GATE_SDK_COMMIT_BODY_WIDTH,");
    println!("        GATE_SDK_COMMIT_WIDTH_SPACELESS selects whether a line holding no space is judged,");
    println!("        and GATE_SDK_COMMIT_SUBJECT_GRAMMAR (conventional|off) whether the subject parse is.");
}

fn roster() -> Result<String, i32> {
    walk::knob_scalar("GATE_SDK_COMMIT_TYPES").map_err(|e| {
        eprintln!("check-commit-subject: {}", e);
        exit::REFUSED
    })
}

// spec: gate-sdk/SPEC.md §check-commit-subject — the grammar setting, read before any line is
// judged: `Some(roster)` under `conventional`, `None` under `off`, which reads no roster
fn grammar() -> Result<Option<String>, i32> {
    let raw = walk::knob_scalar("GATE_SDK_COMMIT_SUBJECT_GRAMMAR").map_err(|e| {
        eprintln!("check-commit-subject: {}", e);
        exit::REFUSED
    })?;
    match grammar_value(&raw) {
        Ok(true) => roster().map(Some),
        Ok(false) => Ok(None),
        Err(v) => {
            eprintln!("check-commit-subject: GATE_SDK_COMMIT_SUBJECT_GRAMMAR must be conventional or off, not '{}'", v);
            Err(exit::REFUSED)
        }
    }
}

fn grammar_value(raw: &str) -> Result<bool, &str> {
    match raw.trim() {
        "conventional" => Ok(true),
        "off" => Ok(false),
        v => Err(v),
    }
}

// spec: gate-sdk/SPEC.md §check-commit-subject — a subject passes the grammar when no grammar is
// judged, so the `off` setting refuses on width alone
fn subject_ok(subject: &str, roster: Option<&str>) -> bool {
    roster.map_or(true, |r| parses(subject, r))
}

// spec: gate-sdk/SPEC.md §check-commit-subject — what a clean line says was judged, so a reader
// never takes the `off` setting's clean for a parse
fn clean_judged(roster: Option<&str>) -> String {
    match roster {
        Some(r) => format!("parse against the {} roster or a git-generated carve-out", r.replace(' ', ", ")),
        None => "judged for width alone, no subject grammar (GATE_SDK_COMMIT_SUBJECT_GRAMMAR=off)".to_string(),
    }
}

// spec: gate-sdk/SPEC.md §check-commit-subject — the two width bounds, `None` where unset, and
// whether the body bound judges a line holding no space
#[derive(Clone, Copy, Default)]
struct Bounds {
    subject: Option<usize>,
    body: Option<usize>,
    judge_spaceless: bool,
}

impl Bounds {
    fn read() -> Result<Self, i32> {
        Ok(Bounds {
            subject: width_knob("GATE_SDK_COMMIT_SUBJECT_WIDTH")?,
            body: width_knob("GATE_SDK_COMMIT_BODY_WIDTH")?,
            judge_spaceless: spaceless_knob()?,
        })
    }

    fn clean_note(&self) -> String {
        let mut parts = Vec::new();
        if let Some(w) = self.subject {
            parts.push(format!("subject width {}", w));
        }
        if let Some(w) = self.body {
            parts.push(format!("body width {}", w));
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!("; within the {}", parts.join(" and the "))
        }
    }
}

struct TrailerBan {
    permitted: Vec<String>,
    separators: String,
}

// spec: gate-sdk/SPEC.md §check-commit-subject — the trailer setting: `None` under `any`, which
// never asks git, else the permitted keys, ASCII-lowercased as git compares them, and the
// separators git reads a trailer line by
fn trailer_setting() -> Result<Option<TrailerBan>, i32> {
    let knob_err = |e: String| {
        eprintln!("check-commit-subject: {}", e);
        exit::REFUSED
    };
    let raw = walk::knob_scalar("GATE_SDK_COMMIT_TRAILERS").map_err(knob_err)?;
    match raw.trim() {
        "any" => Ok(None),
        "ban" => Ok(Some(TrailerBan {
            permitted: walk::knob_words("GATE_SDK_COMMIT_TRAILER_KEYS")
                .map_err(knob_err)?
                .iter()
                .map(|k| k.to_ascii_lowercase())
                .collect(),
            separators: trailer_separators()?,
        })),
        v => {
            eprintln!("check-commit-subject: GATE_SDK_COMMIT_TRAILERS must be any or ban, not '{}'", v);
            Err(exit::REFUSED)
        }
    }
}

fn git_fault(what: &str) -> i32 {
    eprintln!("check-commit-subject: {}", what);
    eprintln!("COMMIT-SUBJECT: {}", fresh::fail_closed("git", Some(exit::INPUT)));
    exit::INPUT
}

// spec: gate-sdk/SPEC.md §check-commit-subject — the repository's `trailer.separators`, `:` where
// it is unset, git's own default
fn trailer_separators() -> Result<String, i32> {
    let done = proc::run_with_stdin_in(
        &programs::GIT,
        &["config", "--get", "trailer.separators"],
        b"",
        &proc::ChildEnv::default(),
    )
    .map_err(|e| git_fault(&e))?;
    match (done.stdout(), done.code()) {
        (Some(out), _) => Ok(String::from_utf8_lossy(out).trim_end_matches(['\n', '\r']).to_string()),
        (None, Some(1)) => Ok(":".to_string()),
        (None, _) => Err(git_fault(&format!(
            "git config failed ({})",
            done.failure_report().unwrap_or_default()
        ))),
    }
}

// spec: gate-sdk/SPEC.md §check-commit-subject — a trailer key as git reads one, the leading run
// of letters, digits and hyphens before its separator
fn trailer_key(line: &str) -> &str {
    let end = line.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(line.len());
    &line[..end]
}

// spec: gate-sdk/SPEC.md §check-commit-subject — a line git opens a trailer at: unindented, a key,
// optional blanks, then one of the separators
fn opens_trailer(line: &str, separators: &str) -> bool {
    let key = trailer_key(line);
    !key.is_empty()
        && line[key.len()..].trim_start_matches([' ', '\t']).chars().next().is_some_and(|c| separators.contains(c))
}

// spec: gate-sdk/SPEC.md §check-commit-subject — the kept-line span of the message's last
// paragraph as git bounds it: ended at a `---` divider line, trailing blank and `#` lines dropped
fn final_paragraph(kept: &[(usize, &str)]) -> std::ops::Range<usize> {
    let divider = |l: &str| l.strip_prefix("---").is_some_and(|v| v.chars().next().map_or(true, char::is_whitespace));
    let mut end = kept.iter().position(|(_, l)| divider(l)).unwrap_or(kept.len());
    while end > 0 && (kept[end - 1].1.trim().is_empty() || kept[end - 1].1.starts_with('#')) {
        end -= 1;
    }
    let start = kept[..end].iter().rposition(|(_, l)| l.trim().is_empty()).map_or(0, |p| p + 1);
    start..end
}

// spec: gate-sdk/SPEC.md §check-commit-subject — the lines git's cleanup keeps in hook mode, with
// their 1-based numbers in the message file; the range and records modes keep every line
fn kept_lines(text: &str, hook: bool) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if hook && line == SCISSORS {
            break;
        }
        if hook && line.starts_with('#') {
            continue;
        }
        out.push((i + 1, line));
    }
    out
}

// spec: gate-sdk/SPEC.md §check-commit-subject — each trailer of the block `git interpret-trailers
// --parse` reads whose key is not permitted, as `(line, key)` under git's key, each trailer paired
// by place with a line of the final paragraph that opens one, never by key
fn trailer_findings(text: &str, hook: bool, ban: &TrailerBan) -> Result<Vec<(usize, String)>, i32> {
    let kept = kept_lines(text, hook);
    let mut body: String = kept.iter().map(|(_, l)| *l).collect::<Vec<_>>().join("\n");
    body.push('\n');
    let done = proc::run_with_stdin_in(
        &programs::GIT,
        &["interpret-trailers", "--parse"],
        body.as_bytes(),
        &proc::ChildEnv::default(),
    )
    .map_err(|e| git_fault(&e))?;
    let Some(out) = done.stdout() else {
        return Err(git_fault(&format!(
            "git interpret-trailers failed ({})",
            done.failure_report().unwrap_or_default()
        )));
    };
    let keys: Vec<String> = String::from_utf8_lossy(out).lines().map(|l| trailer_key(l).to_string()).collect();
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let lines: Vec<usize> = kept[final_paragraph(&kept)]
        .iter()
        .filter(|(_, l)| opens_trailer(l, &ban.separators))
        .map(|(n, _)| *n)
        .collect();
    if lines.len() != keys.len() {
        return Err(git_fault(&format!(
            "git read {} trailer(s) where the final paragraph opens {}; the block cannot be located line by line",
            keys.len(),
            lines.len()
        )));
    }
    Ok(lines
        .into_iter()
        .zip(keys)
        .filter(|(_, key)| !ban.permitted.iter().any(|p| p.eq_ignore_ascii_case(key)))
        .collect())
}

fn print_trailer_help() {
    println!("  help: remove each named trailer, or rewrite a closing paragraph git reads as a trailer");
    println!("        block; GATE_SDK_COMMIT_TRAILERS=ban refuses every trailer whose key");
    println!("        GATE_SDK_COMMIT_TRAILER_KEYS does not permit.");
}

// spec: gate-sdk/SPEC.md §check-commit-subject — every setting a message is judged under, read
// once before any message
struct Settings {
    roster: Option<String>,
    bounds: Bounds,
    trailers: Option<TrailerBan>,
}

impl Settings {
    fn read() -> Result<Self, i32> {
        let roster = grammar()?;
        let bounds = Bounds::read()?;
        let trailers = trailer_setting()?;
        Ok(Settings { roster, bounds, trailers })
    }

    fn clean_note(&self) -> String {
        let mut note = self.bounds.clean_note();
        if let Some(ban) = &self.trailers {
            note.push_str(&format!("; no trailer outside the {} permitted key(s)", ban.permitted.len()));
        }
        note
    }
}

fn width_knob(name: &str) -> Result<Option<usize>, i32> {
    let raw = walk::knob_scalar(name).map_err(|e| {
        eprintln!("check-commit-subject: {}", e);
        exit::REFUSED
    })?;
    width_value(&raw).map_err(|v| {
        eprintln!("check-commit-subject: {} must be a positive integer or empty, not '{}'", name, v);
        exit::REFUSED
    })
}

fn spaceless_knob() -> Result<bool, i32> {
    let raw = walk::knob_scalar("GATE_SDK_COMMIT_WIDTH_SPACELESS").map_err(|e| {
        eprintln!("check-commit-subject: {}", e);
        exit::REFUSED
    })?;
    spaceless_value(&raw).map_err(|v| {
        eprintln!("check-commit-subject: GATE_SDK_COMMIT_WIDTH_SPACELESS must be skip or judge, not '{}'", v);
        exit::REFUSED
    })
}

fn spaceless_value(raw: &str) -> Result<bool, &str> {
    match raw.trim() {
        "skip" => Ok(false),
        "judge" => Ok(true),
        v => Err(v),
    }
}

fn width_value(raw: &str) -> Result<Option<usize>, &str> {
    let v = raw.trim();
    if v.is_empty() {
        return Ok(None);
    }
    match v.parse::<usize>() {
        Ok(n) if n > 0 && v.bytes().all(|b| b.is_ascii_digit()) => Ok(Some(n)),
        _ => Err(v),
    }
}

const SCISSORS: &str = "# ------------------------ >8 ------------------------";

// spec: gate-sdk/SPEC.md §check-commit-subject — a trailer-shaped line, `<Token>: <value>`
fn trailer_shaped(line: &str) -> bool {
    match line.split_once(": ") {
        Some((token, value)) => {
            !value.is_empty()
                && token.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
                && token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        }
        None => false,
    }
}

// spec: gate-sdk/SPEC.md §check-commit-subject — each line over its bound, as `(line, width, kind,
// bound)`; `hook` is the hook mode, whose `#` lines and scissors cut git's cleanup strips later
fn width_findings(text: &str, b: Bounds, hook: bool) -> Vec<(usize, usize, &'static str, usize)> {
    let mut out = Vec::new();
    let lines: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let Some(subject) = lines.first() else { return out };
    if let Some(w) = b.subject {
        let n = subject.chars().count();
        if n > w && !carve_out(subject) {
            out.push((1, n, "subject", w));
        }
    }
    let Some(w) = b.body else { return out };
    let mut judged: Vec<(usize, &str)> = Vec::new();
    let mut in_body = false;
    for (i, line) in lines.iter().enumerate().skip(1) {
        if hook && *line == SCISSORS {
            break;
        }
        if hook && line.starts_with('#') {
            continue;
        }
        if !in_body {
            in_body = line.trim().is_empty();
            continue;
        }
        judged.push((i + 1, line));
    }
    while judged.last().is_some_and(|(_, l)| l.trim().is_empty()) {
        judged.pop();
    }
    let trailers_from = judged.iter().rposition(|(_, l)| l.trim().is_empty()).map_or(0, |p| p + 1);
    for (k, (no, line)) in judged.iter().enumerate() {
        let n = line.chars().count();
        if n <= w || (!b.judge_spaceless && !line.contains(' ')) || (k >= trailers_from && trailer_shaped(line)) {
            continue;
        }
        out.push((*no, n, "body", w));
    }
    out
}

fn width_record(at: &str, f: &(usize, usize, &str, usize)) -> String {
    format!("{}:{}: {} characters, over the {} width {}", at, f.0, f.1, f.2, f.3)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the range mode, judged by this gate's own rule
fn run_range(args: &[String]) -> i32 {
    use super::commit_msg::{range_value, read_range};
    let range = match range_value("check-commit-subject", args) {
        Ok(r) => r,
        Err(code) => return code,
    };
    let settings = match Settings::read() {
        Ok(s) => s,
        Err(code) => return code,
    };
    let commits = match read_range("check-commit-subject", "COMMIT-SUBJECT", range) {
        Ok(c) => c,
        Err(code) => return code,
    };
    judge_commits(&commits, range, &settings)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the no-argument run under the records knob
fn run_records(file: &str, commits: &[super::commit_msg::Commit]) -> i32 {
    if commits.is_empty() {
        println!("COMMIT-SUBJECT: clean (not applicable: 0 records in {})", file);
        return 0;
    }
    match Settings::read() {
        Ok(s) => judge_commits(commits, file, &s),
        Err(code) => code,
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — each stored message of a commit list, judged as the
// range mode judges a commit and reported in its redacted records; `source` names the list
fn judge_commits(commits: &[super::commit_msg::Commit], source: &str, s: &Settings) -> i32 {
    if commits.is_empty() {
        println!("COMMIT-SUBJECT: clean (not applicable: 0 commits in {})", source);
        return 0;
    }
    let (mut records, mut unparsed, mut wide, mut trailed) = (Vec::new(), false, false, false);
    for c in commits {
        if !subject_ok(c.message.split('\n').next().unwrap_or(""), s.roster.as_deref()) {
            unparsed = true;
            records.push(format!("{}: the subject does not parse as <type>(<scope>)?!?: <summary>", c.short));
        }
        for f in width_findings(&c.message, s.bounds, false) {
            wide = true;
            records.push(width_record(&c.short, &f));
        }
        if let Some(ban) = &s.trailers {
            match trailer_findings(&c.message, false, ban) {
                Ok(found) => {
                    for (line, _) in found {
                        trailed = true;
                        records.push(format!("{}:{}: a trailer outside the permitted keys", c.short, line));
                    }
                }
                Err(code) => return code,
            }
        }
    }
    if records.is_empty() {
        println!(
            "COMMIT-SUBJECT: clean ({} subject(s) in {} {}{})",
            commits.len(),
            source,
            clean_judged(s.roster.as_deref()),
            s.clean_note()
        );
        return 0;
    }
    println!("check-commit-subject: a commit message in {} breaks the message-shape rule:", source);
    for r in &records {
        println!("{}", r);
    }
    if let (true, Some(r)) = (unparsed, s.roster.as_deref()) {
        print_help(r);
    }
    if wide {
        print_width_help();
    }
    if trailed {
        print_trailer_help();
    }
    super::commit_msg::print_rewrite_remedy(super::commit_msg::Rewrite::Reword);
    1
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(String::as_str) == Some(super::commit_msg::RANGE_FLAG) {
        return run_range(&args[1..]);
    }
    // spec: gate-sdk/SPEC.md §check-commit-subject — no-arg is a clean skip unless the records knob
    // names a file: the message is not a whole-tree surface, and the full battery runs the gate
    // with no argument
    let Some(msg) = args.first() else {
        match super::commit_msg::read_records("check-commit-subject", "COMMIT-SUBJECT") {
            Ok(Some((file, commits))) => return run_records(&file, &commits),
            Ok(None) => {}
            Err(code) => return code,
        }
        println!("COMMIT-SUBJECT: clean (not applicable: no message file argument — the commit-msg hook surface is not a whole-tree target; skipped)");
        return 0;
    };
    if let Err(f) = exit::present(Path::new(msg), "message file") {
        eprintln!("check-commit-subject: {}", f);
        return f.status();
    }

    let s = match Settings::read() {
        Ok(s) => s,
        Err(code) => return code,
    };

    let bytes = match std::fs::read(msg) {
        Ok(b) => b,
        Err(e) => {
            eprintln!(
                "check-commit-subject: cannot read {} ({}) — the check could not run; treating as failure (not clean)",
                msg, e
            );
            return exit::INPUT;
        }
    };
    let text = String::from_utf8_lossy(&bytes).into_owned();
    // spec: gate-sdk/SPEC.md §check-commit-subject — the first line as `sed -n '1p'` yields it:
    // split on the newline alone, since a `lines()` that also strips a trailing CR would hand the
    // grammar a shorter summary than the shell form reads
    let subject = text.split('\n').next().unwrap_or("");
    let parsed = subject_ok(subject, s.roster.as_deref());
    let wide = width_findings(&text, s.bounds, true);
    let trailed = match &s.trailers {
        Some(ban) => match trailer_findings(&text, true, ban) {
            Ok(found) => found,
            Err(code) => return code,
        },
        None => Vec::new(),
    };

    if parsed && wide.is_empty() && trailed.is_empty() {
        println!("COMMIT-SUBJECT: clean (subject {}{})", clean_judged(s.roster.as_deref()), s.clean_note());
        return 0;
    }

    if let (false, Some(r)) = (parsed, s.roster.as_deref()) {
        println!("check-commit-subject: subject line does not parse as <type>(<scope>)?!?: <summary>:");
        println!("  {}", subject);
        print_help(r);
    }
    if !wide.is_empty() {
        println!("check-commit-subject: the message is over its width bound:");
        for f in &wide {
            println!("{}", width_record(msg, f));
        }
        print_width_help();
    }
    if !trailed.is_empty() {
        println!("check-commit-subject: the message carries a trailer outside the permitted keys:");
        for (line, key) in &trailed {
            println!("{}:{}: trailer {} is not permitted", msg, line, key);
        }
        print_trailer_help();
    }
    // spec: gate-sdk/SPEC.md §check-commit-msg — the sibling exports the remedy rather than this
    // module re-deriving it, the same cannot-drift-apart ground as the pattern-file resolver
    super::commit_msg::print_reissue_remedy();
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROSTER: &str = "feat fix refactor perf docs test build ci chore style";

    // spec: gate-sdk/SPEC.md §check-commit-subject — the message operand takes §check-commit-msg's
    // configured-file split
    #[cfg(unix)]
    #[test]
    fn an_unreached_message_file_is_input_and_an_absent_one_refused() {
        let _knobs = crate::knobenv::lock();
        let s = crate::exit::sealed::Sealed::new("commit-subject");
        assert_eq!(run(&[s.absent()]), exit::REFUSED);
        if let Some(behind) = s.behind() {
            assert_eq!(run(&[behind]), exit::INPUT);
        }
    }

    #[test]
    fn the_conventional_shapes_parse_and_the_malformed_ones_do_not() {
        assert!(parses("docs: fix a typo", ROSTER));
        assert!(parses("feat(gate-sdk): add a gate", ROSTER));
        assert!(parses("refactor(a.b/c-d): rename", ROSTER));
        assert!(parses("fix!: breaking change", ROSTER));
        assert!(!parses("feat add a thing", ROSTER));
        assert!(!parses("feat: ", ROSTER));
        assert!(!parses("chore(scope) no colon", ROSTER));
        assert!(!parses("epic: land the milestone", ROSTER));
        assert!(!parses("feat(UPPER): shouted scope", ROSTER));
    }

    // spec: gate-sdk/SPEC.md §check-commit-subject — the carve-outs pass whatever the roster is,
    // which is what keeps a narrowed roster from rejecting a subject git wrote
    #[test]
    fn the_git_generated_carve_outs_pass_under_any_roster() {
        for s in [
            "Merge branch feature into master",
            "Revert \"feat: add a thing\"",
            "fixup! feat: add a thing",
            "squash! feat: add a thing",
        ] {
            assert!(parses(s, "fix"), "carve-out rejected: {}", s);
        }
    }

    // spec: gate-sdk/SPEC.md §check-commit-subject — the roster is the config surface, so a
    // widened one admits its new type and a narrowed one rejects a stock type
    #[test]
    fn the_roster_selects_which_types_parse() {
        assert!(parses("epic: land the milestone", "feat fix epic"));
        assert!(!parses("feat: add a thing", "fix"));
    }

    const AT_10: Bounds = Bounds { subject: Some(10), body: Some(10), judge_spaceless: false };

    fn lines_over(text: &str, hook: bool) -> Vec<(usize, &'static str)> {
        width_findings(text, AT_10, hook).into_iter().map(|f| (f.0, f.2)).collect()
    }

    // spec: gate-sdk/SPEC.md §check-commit-subject — a width is scalar values, never bytes, and a
    // carriage return is no character of the line
    #[test]
    fn a_width_counts_scalar_values_and_excludes_the_carriage_return() {
        assert!(lines_over("fix: ééééé\r\n\nab cd éfgh\r\n", true).is_empty());
        assert_eq!(lines_over("fix: éééééé\n\nab cd éfghi\n", true), vec![(1, "subject"), (3, "body")]);
    }

    #[test]
    fn the_four_carve_outs_pass_the_subject_bound() {
        for s in ["Merge branch 'long-name'", "Revert \"fix: x y z\"", "fixup! fix: a long one", "squash! fix: a long one"] {
            assert!(lines_over(s, true).is_empty(), "carve-out over the bound: {}", s);
        }
        assert_eq!(lines_over("fix: a long one", true), vec![(1, "subject")]);
    }

    // spec: gate-sdk/SPEC.md §check-commit-subject — the skipped kinds: a spaceless line under
    // `skip`, a trailer after the body's last blank line, and the hook mode's `#` lines
    #[test]
    fn each_skipped_kind_of_line_is_not_judged() {
        let msg = "fix: a\n\nhttps://example.com/a/long/path\n\nSigned-off-by: A Long Name\n";
        assert!(lines_over(msg, false).is_empty());
        let judged: Vec<usize> =
            width_findings(msg, Bounds { judge_spaceless: true, ..AT_10 }, false).into_iter().map(|f| f.0).collect();
        assert_eq!(judged, vec![3]);
        assert!(lines_over("fix: a\n\nSigned-off-by: A Long Name\n\nmore text here\n", false)
            .contains(&(3, "body")));
        assert!(lines_over("fix: a\n\n# a long comment line\n", true).is_empty());
    }

    #[test]
    fn a_comment_line_over_the_bound_is_judged_in_the_range_mode() {
        assert_eq!(lines_over("fix: a\n\n# a long comment line\n", false), vec![(3, "body")]);
    }

    #[test]
    fn the_scissors_cut_is_the_hook_modes_alone() {
        let msg = format!("fix: a\n\nshort\n{}\ndiff --git a b over\n", SCISSORS);
        assert!(lines_over(&msg, true).is_empty());
        assert!(lines_over(&msg, false).contains(&(5, "body")));
    }

    #[test]
    fn an_unset_bound_judges_nothing() {
        let msg = "fix: a subject far over any bound\n\na body line far over any bound\n";
        assert!(width_findings(msg, Bounds::default(), true).is_empty());
    }

    #[test]
    fn a_width_knob_refuses_zero_and_a_non_integer() {
        assert_eq!(width_value("0"), Err("0"));
        assert_eq!(width_value("x"), Err("x"));
        assert_eq!(width_value("+7"), Err("+7"));
        assert_eq!(width_value(" 72 "), Ok(Some(72)));
        assert_eq!(width_value(""), Ok(None));
        assert_eq!(spaceless_value(" judge "), Ok(true));
        assert_eq!(spaceless_value("skip"), Ok(false));
        assert_eq!(spaceless_value("x"), Err("x"));
        assert_eq!(grammar_value(" conventional "), Ok(true));
        assert_eq!(grammar_value("off"), Ok(false));
        assert_eq!(grammar_value("x"), Err("x"));
    }

    // spec: gate-sdk/SPEC.md §check-commit-subject — under `off` no subject is refused for its
    // shape, while the width bounds hold exactly as under `conventional`
    #[test]
    fn the_off_grammar_refuses_no_shape_and_keeps_the_bounds() {
        assert!(subject_ok("ci.sh: x", None));
        assert!(!subject_ok("ci.sh: x", Some(ROSTER)));
        assert_eq!(lines_over("ci.sh: a long one", true), vec![(1, "subject")]);
        assert!(clean_judged(None).contains("no subject grammar"));
    }

    // spec: gate-sdk/SPEC.md §check-commit-subject — a key is the leading run git reads, and hook
    // mode hands git the message its cleanup keeps, numbered as the file numbers it
    #[test]
    fn trailer_keys_and_kept_lines_follow_git() {
        assert_eq!(trailer_key("Reviewed-by: B"), "Reviewed-by");
        assert_eq!(trailer_key("Note : x"), "Note");
        let text = format!("fix: a
# comment

Signed-off-by: A
{}
Reviewed-by: B
", SCISSORS);
        assert_eq!(kept_lines(&text, true), vec![(1, "fix: a"), (3, ""), (4, "Signed-off-by: A")]);
        assert_eq!(kept_lines("a
# b", false).len(), 2);
    }

    // spec: gate-sdk/SPEC.md §check-commit-subject — a trailer's line is found by its place in the
    // final paragraph: a separator-less line, a continuation, a `---` divider and its tail open none
    #[test]
    fn trailer_lines_are_placed_in_the_final_paragraph() {
        assert!(opens_trailer("foo: value", ":"));
        assert!(opens_trailer("Note : x", ":"));
        assert!(opens_trailer("bar# x", ":#"));
        assert!(!opens_trailer("bar# x", ":"));
        assert!(!opens_trailer("foo value", ":"));
        assert!(!opens_trailer(" cont: x", ":"));
        let kept = kept_lines("fix: a\n\nbody: one\n\nfoo: v\n more\nSigned-off-by: A\n\n---\nx: y\n", false);
        let span = final_paragraph(&kept);
        let opened: Vec<usize> =
            kept[span].iter().filter(|(_, l)| opens_trailer(l, ":")).map(|(n, _)| *n).collect();
        assert_eq!(opened, vec![5, 7]);
    }
}
