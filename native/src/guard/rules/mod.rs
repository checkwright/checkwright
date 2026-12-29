// spec: guard-kit/SPEC.md §The generic ruleset — the rule table, in dispatch order, and the tests the
// rules share. A rule reaches a view only through its context.
use super::engine::{Cmd, Ctx, Decided, Fault, Outcome, Posture, Rule, Selector, Shell, Verdict};
use super::host::Host;
use super::reader::{View, Word};
use super::text::{self, grep_q, head_word, statement_amp, trim, trim_blank_start, trim_start, words};
use std::borrow::Cow;

mod bundle;
mod exec;
mod grants;
mod liveness;
mod reach;
mod spelling;
mod tools;

const BASH: &[Shell] = &[Shell::Bash];
const BOTH: &[Shell] = &[Shell::Bash, Shell::PowerShell];

use View::{Dequoted, Hdq, Raw, Sq, SqDqHd, SqDqHdq, SqHdq};

const SEEN: &[View] = &[Raw, SqDqHd, Dequoted];
const HDQ_SEEN: &[View] = &[Raw, Hdq, SqDqHd, Dequoted];
const NONE: Posture = Posture::None;
const DENY: Posture = Posture::Deny;
const ADVISE: Posture = Posture::Advise;

pub static TABLE: &[Rule] = &[
    Rule {
        name: "untrusted_bundle_read",
        shells: BOTH,
        views: &[Raw, SqDqHd, Dequoted, View::Body],
        posture: DENY,
        test: bundle::untrusted_bundle_read,
    },
    Rule { name: "cd_compound", shells: BOTH, views: SEEN, posture: ADVISE, test: spelling::cd_compound },
    Rule { name: "git_c_root", shells: BASH, views: SEEN, posture: ADVISE, test: spelling::git_c_root },
    Rule { name: "scratch_redirect", shells: BOTH, views: SEEN, posture: ADVISE, test: spelling::scratch_redirect },
    Rule { name: "abs_script", shells: BASH, views: SEEN, posture: NONE, test: spelling::abs_script },
    Rule { name: "abs_prefix", shells: BASH, views: SEEN, posture: ADVISE, test: spelling::abs_prefix },
    Rule { name: "expansion", shells: BASH, views: &[SqHdq, SqDqHdq], posture: ADVISE, test: spelling::expansion },
    Rule { name: "brace_glyph", shells: BASH, views: SEEN, posture: ADVISE, test: spelling::brace_glyph },
    Rule {
        name: "sed_file",
        shells: BASH,
        views: &[Raw, SqDqHd, Dequoted, View::Body],
        posture: ADVISE,
        test: tools::sed_file,
    },
    Rule {
        name: "inline_eval",
        shells: BASH,
        views: SEEN,
        posture: Posture::Selector(Selector::InlineEval),
        test: tools::inline_eval,
    },
    Rule { name: "find_glob", shells: BASH, views: SEEN, posture: ADVISE, test: tools::find_glob },
    Rule { name: "find_exec", shells: BASH, views: SEEN, posture: ADVISE, test: tools::find_exec },
    Rule { name: "cat_file", shells: BASH, views: SEEN, posture: ADVISE, test: tools::cat_file },
    Rule { name: "git_grep", shells: BOTH, views: SEEN, posture: ADVISE, test: tools::git_grep },
    Rule { name: "pgrep_self_match", shells: BASH, views: SEEN, posture: ADVISE, test: tools::pgrep_self_match },
    Rule { name: "bare_sleep", shells: BASH, views: SEEN, posture: ADVISE, test: tools::bare_sleep },
    Rule {
        name: "git_mutation_under_producer",
        shells: BOTH,
        views: &[Raw, SqHdq, SqDqHd, Dequoted],
        posture: DENY,
        test: liveness::git_mutation_under_producer,
    },
    Rule { name: "background_no_record", shells: BOTH, views: SEEN, posture: DENY, test: liveness::background_no_record },
    Rule { name: "wait_no_producer", shells: BASH, views: SEEN, posture: ADVISE, test: liveness::wait_no_producer },
    Rule {
        name: "commit_only_paths",
        shells: BOTH,
        views: &[Raw, SqHdq, SqDqHd, Dequoted],
        posture: DENY,
        test: reach::commit_only_paths,
    },
    Rule { name: "git_stash", shells: BOTH, views: HDQ_SEEN, posture: DENY, test: reach::git_stash },
    Rule {
        name: "exec_in_place_write",
        shells: BASH,
        views: SEEN,
        posture: Posture::Selector(Selector::ExecOverwrite),
        test: exec::exec_in_place_write,
    },
    Rule { name: "watch_interval", shells: BASH, views: SEEN, posture: ADVISE, test: tools::watch_interval },
    Rule { name: "truncate_scratch", shells: BASH, views: &[SqDqHd], posture: NONE, test: grants::truncate_scratch },
    Rule {
        name: "append_scratch",
        shells: BASH,
        views: &[Raw, Hdq, SqDqHd, Dequoted],
        posture: NONE,
        test: grants::append_scratch,
    },
    Rule { name: "ro_pipeline", shells: BASH, views: SEEN, posture: NONE, test: grants::ro_pipeline },
    Rule {
        name: "bounded_wait",
        shells: BOTH,
        views: &[Raw, Sq, SqDqHd, Dequoted],
        posture: NONE,
        test: liveness::bounded_wait,
    },
    Rule {
        name: "bounded_write",
        shells: BASH,
        views: &[Raw, SqHdq, SqDqHd, Dequoted],
        posture: NONE,
        test: grants::bounded_write,
    },
    Rule { name: "allowlist_chain", shells: BASH, views: SEEN, posture: ADVISE, test: grants::allowlist_chain },
    Rule { name: "git_rewrite", shells: BOTH, views: SEEN, posture: ADVISE, test: reach::git_rewrite },
    Rule { name: "rm_tracked", shells: BOTH, views: HDQ_SEEN, posture: DENY, test: reach::rm_tracked },
    Rule { name: "script_interpreter", shells: BOTH, views: HDQ_SEEN, posture: DENY, test: reach::script_interpreter },
    Rule {
        name: "grant_path_slot",
        shells: BASH,
        views: &[Raw, SqHdq, SqDqHd, Dequoted],
        posture: DENY,
        test: grants::grant_path_slot,
    },
    Rule {
        name: "emitter_write",
        shells: BASH,
        views: &[Raw, Hdq, SqDqHd, Dequoted],
        posture: ADVISE,
        test: grants::emitter_write,
    },
    Rule { name: "shell_wrapper", shells: BASH, views: SEEN, posture: DENY, test: reach::shell_wrapper },
    Rule {
        name: "worktree_confinement",
        shells: BOTH,
        views: &[Raw, SqHdq, SqDqHd, Dequoted],
        posture: DENY,
        test: reach::worktree_confinement,
    },
];

// spec: guard-kit/SPEC.md §The reader and its views — the rules left out of the walk over an ungrouped
// reading: each reads a group for itself, and what a `cd` or an `&` covers goes with its marks
pub static READS_GROUPS: &[&str] = &["untrusted_bundle_read", "background_no_record", "worktree_confinement"];

// spec: guard-kit/SPEC.md §The reader and its views — the one left out of it under PowerShell, where the harness
// runs the call in the background: the rule judged the whole call, and its wait loop is a block's mark
pub static READS_LOOPS: &[&str] = &["background_no_record"];

// spec: guard-kit/SPEC.md §The reader and its views — of those, the ones that read a group's redirect for
// themselves too, left out where a command is judged with that redirect on it
pub static READS_REDIRECTS: &[&str] = &["background_no_record", "worktree_confinement"];

// spec: guard-kit/SPEC.md §guard-primer — the most-hit refusals, most-hit first, each keyed to the
// roster rule that refuses its form
pub static PRIMER: &[(&str, &str, &str)] = &[
    ("expansion", "`$VAR`, `${…}`, `$(…)`, `<(…)` or `NAME=value`", "the literal value or path, inline"),
    ("sed_file", "`sed -n 'A,Bp' <file>`", "the Read tool with offset and limit"),
    ("sed_file", "`<cmd> | sed -n 'A,Bp'`", "`<cmd> | head -n B | tail -n +A`"),
    ("background_no_record", "`<cmd> &` with no liveness record", "launch it and write its `<key>.run` liveness record in the same call"),
    ("cat_file", "`cat <file>`", "the Read tool"),
    ("abs_prefix", "`<repo root>/<path>`", "the repo-relative path"),
    ("cd_compound", "`cd <dir> && <cmd>`", "`<cmd>` with its paths relative to the working directory, or `git -C <dir>`"),
    ("sed_file", "`awk 'NR>=A' <file>`", "the Read tool with offset and limit"),
];

// spec: guard-kit/SPEC.md §The generic ruleset — the literal test every grant and rewrite takes: the
// received call passes each word as spelled. Rule `bounded_wait` reads it with arm (B)'s record
// statement set aside and its tree statement unquoted.
pub fn literal_call(rule: &str, raw: &str) -> bool {
    let set_aside = match rule {
        "bounded_wait" => liveness::record_set_aside(raw),
        _ => None,
    };
    let call = set_aside.as_deref().unwrap_or(raw);
    if call.contains(['\'', '"', '\\', '$', '`', '(', ')', '*', '?', '\r']) || call.contains("<<") {
        return false;
    }
    call.split([' ', '\t', '\n', '|', '&', ';', '<', '>'])
        .all(|w| !w.starts_with('~') && (!w.contains('[') || matches!(w, "[" | "[[")))
}

// spec: guard-kit/SPEC.md §The shell guard — the raw-command carve-out every grant takes: a
// substitution in any spelling.
fn has_substitution(raw: &str) -> bool {
    grep_q(r"\$\(|<\(|>\(", raw) || raw.contains('`')
}

// spec: guard-kit/SPEC.md §The rule roster — a heredoc-bearing call read as its bare one.
struct Unheredoc {
    residue: Vec<bool>,
    bare: String,
}

// spec: guard-kit/SPEC.md §The rule roster — a line with each heredoc opener blanked.
fn unopened(ctx: &Ctx, line: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(line.len()), line);
    for o in ctx.heredoc_openers(line) {
        let Some((ahead, behind)) = rest.split_once(o.text.as_str()) else { continue };
        out.push_str(ahead);
        out.push(' ');
        rest = behind;
    }
    out + rest
}

// spec: guard-kit/SPEC.md §The rule roster — each compound-split segment flagged where it is heredoc
// residue, and the skeleton with that residue dropped and each opener blanked; `None` where the call
// carries no heredoc, a terminator line is missing, or the line and segment walks part.
fn unheredoc(ctx: &Ctx, s: &str) -> Option<Unheredoc> {
    let lines: Vec<&str> = s.split('\n').collect();
    let (mut residue, mut kept, mut any) = (Vec::new(), Vec::new(), false);
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        i += 1;
        kept.push(unopened(ctx, line));
        residue.extend(std::iter::repeat(false).take(ctx.segments(line).len()));
        if ctx.heredoc_openers(line).iter().any(|o| o.herestring) {
            return None;
        }
        for t in ctx.heredoc_terms(line) {
            any = true;
            if lines.get(i).is_some_and(|l| trim_start(l) == super::reader::HD_MARK) {
                residue.push(true);
                i += 1;
            }
            if !lines.get(i).is_some_and(|l| trim_start(l) == t) {
                return None;
            }
            residue.push(true);
            i += 1;
        }
    }
    (any && residue.len() == ctx.segments(s).len()).then(|| Unheredoc { residue, bare: kept.join("\n") })
}

// spec: guard-kit/SPEC.md §The rule roster — a heredoc read as no composition holds only where no word
// names the stdin it feeds.
fn names_stdin(read: &[Vec<Word>]) -> bool {
    read.iter().flatten().any(|w| w.value == "-" || w.value == "/dev/stdin")
}

// spec: guard-kit/SPEC.md §The generic ruleset — the wider decline: any expansion or substitution.
fn has_expansion(raw: &str) -> bool {
    grep_q(r"\$\(|<\(|>\(|\$\{|\$[A-Za-z_]", raw) || raw.contains('`')
}

fn shell_backgrounds(s: &str) -> bool {
    (0..s.len()).any(|i| statement_amp(s.as_bytes(), i))
}

// spec: guard-kit/SPEC.md §The reader and its views — a `$` live in the `sq hdq` view `live`: any but an
// ANSI-C piece's own, counted off the word read, and that one too where the read answers nothing or
// holds a word unresolved.
fn live_dollar(ctx: &Ctx, c: &Cmd, live: &str) -> Result<bool, Fault> {
    let n = live.matches('$').count();
    if n == 0 {
        return Ok(false);
    }
    Ok(match ctx.word_read(c)? {
        Some(r) => {
            let ws = || r.iter().flatten();
            ws().any(Word::unresolved) || ws().map(Word::ansi_c).sum::<usize>() != n
        }
        None => true,
    })
}

// spec: guard-kit/SPEC.md §The reader and its views — the noclobber operator live in a skeleton,
// which every grant withholds on.
fn noclobber(s: &str) -> bool {
    s.contains(">|")
}

// spec: guard-kit/SPEC.md §The generic ruleset — a literal echo/printf banner segment, a `printf` none
// where `assigning` holds.
fn is_banner(seg: &str, assigning: bool) -> bool {
    match head_word(trim_start(seg)) {
        "echo" => true,
        "printf" => !assigning,
        _ => false,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the assigning `printf`, its words read by value as bash
// reads its options: the name its last `-v` sets, apart or glued, and the words its value is built from.
pub(super) fn printf_assignment(ws: &[Word]) -> Option<(&str, &[Word])> {
    let (_, mut rest) = ws.split_first().filter(|(w, _)| w.value == "printf")?;
    let mut name = None;
    while let Some((w, after)) = rest.split_first() {
        let Some(glued) = w.value.strip_prefix("-v") else {
            rest = if w.value == "--" { after } else { rest };
            break;
        };
        (name, rest) = if glued.is_empty() {
            let (n, after) = after.split_first()?;
            (Some(n.value.as_str()), after)
        } else {
            (Some(glued), after)
        };
    }
    name.map(|n| (n, rest))
}

// spec: guard-kit/SPEC.md §The generic ruleset — whether a command of the call, cut at a bare `&` too, is
// an assigning `printf`: what one sets, the call's later commands read.
fn assigning_printf(ctx: &Ctx, c: &Cmd) -> Result<bool, Fault> {
    if !ctx.view(c, SqDqHd)?.contains("printf") {
        return Ok(false);
    }
    Ok(passed_read(ctx, c)?
        .into_iter()
        .flat_map(|ws| background_words(&ws).unwrap_or_else(|| vec![ws]))
        .any(|ws| printf_assignment(&past_wrappers(ctx, ws)).is_some()))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a leading shell keyword or negation does not change
// which binary a segment runs.
fn lead_keyword(tok: &str) -> bool {
    matches!(tok, "!" | "until" | "while" | "if" | "then" | "else" | "elif" | "do")
}

// spec: guard-kit/SPEC.md §The reader and its views — the command head: `text` past the words the
// skeleton spells as leading keywords, so a quoted one there is a word.
fn past_keywords<'a>(skel: &str, text: &'a str) -> &'a str {
    let (mut skel, mut text) = (trim_start(skel), trim_start(text));
    while lead_keyword(head_word(skel)) {
        skel = trim_start(&skel[head_word(skel).len()..]);
        text = trim_start(&text[head_word(text).len()..]);
    }
    text
}

fn command_word(seg: &str) -> String {
    text::chomp(past_keywords(seg, seg)).to_string()
}

#[derive(Clone, Copy)]
enum GitWalk {
    Globals,
    Args,
}

fn plain_word(w: &str) -> Word {
    Word::new(w, w, w)
}

// spec: guard-kit/SPEC.md §The reader and its views — the command read's words: what a segment passes
// its command, the shell's syntax ahead of it and every redirect with its target dropped, and a word glued
// ahead of a redirect cut at the operator.
fn passed_words(ws: &[Word], escape: char) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let mut target = false;
    for w in ws {
        if std::mem::take(&mut target) {
            continue;
        }
        let mut w = Cow::Borrowed(w);
        if out.is_empty() {
            match w.ahead() {
                Some(ahead) if ahead >= w.live.len() => continue,
                Some(ahead) if ahead > 0 => w = w.slice(ahead, w.live.len()).map_or(w, Cow::Owned),
                None if lead_keyword(&w.live) => continue,
                _ => {}
            }
        }
        let mut held = false;
        let at = w.live.char_indices().find(|&(_, ch)| {
            let bare = !std::mem::take(&mut held);
            held = bare && ch == escape;
            bare && matches!(ch, '>' | '<')
        });
        let Some((at, _)) = at else {
            out.push(w.into_owned());
            continue;
        };
        let (glued, redirect) = w.live.split_at(at);
        if !(descriptor(glued) || matches!(glued, "&" | "*")) {
            let value = w.value_before(at).unwrap_or(glued);
            out.push(Word::new(w.spelling_before(at).unwrap_or(value), value, glued).placed_as(&w));
        }
        target = matches!(redirect.trim_start_matches(['>', '<']), "" | "&");
    }
    out
}

// spec: guard-kit/SPEC.md §The reader and its views — what stands glued ahead of a redirect and names its
// descriptor, digits or a `{name}`
fn descriptor(glued: &str) -> bool {
    let name = |s: &str| !s.is_empty() && !s.starts_with(|c: char| c.is_ascii_digit()) && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    glued.bytes().all(|b| b.is_ascii_digit()) || glued.strip_prefix('{').and_then(|s| s.strip_suffix('}')).is_some_and(name)
}

// spec: guard-kit/SPEC.md §The reader and its views — the running reader's escape character.
fn escape_char(ctx: &Ctx) -> char {
    match ctx.shell() {
        Shell::Bash => '\\',
        Shell::PowerShell => '`',
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — the command read's first half: per segment, the
// words it passes, the skeleton's where the word read answers nothing.
fn passed_read(ctx: &Ctx, c: &Cmd) -> Result<Vec<Vec<Word>>, Fault> {
    let escape = escape_char(ctx);
    Ok(segment_words(ctx, c)?.iter().map(|ws| passed_words(ws, escape)).collect())
}

// spec: guard-kit/SPEC.md §The reader and its views — the same half as a rule that grants reads it: only the
// leading keywords are dropped, so a command behind any other syntax is granted nothing.
fn granted_read(ctx: &Ctx, c: &Cmd) -> Result<Vec<Vec<Word>>, Fault> {
    let escape = escape_char(ctx);
    let unplaced = |ws: Vec<Word>| ws.into_iter().map(Word::unplaced).collect::<Vec<Word>>();
    Ok(segment_words(ctx, c)?.into_iter().map(|ws| passed_words(&unplaced(ws), escape)).collect())
}

// spec: guard-kit/SPEC.md §The reader and its views — each segment's words, off the word read, else the skeleton's
// own, placed by the word read of the skeleton where it answers word for word.
fn segment_words(ctx: &Ctx, c: &Cmd) -> Result<Vec<Vec<Word>>, Fault> {
    let s = ctx.view(c, SqDqHd)?;
    let segs = ctx.segments(&s);
    let read = ctx.word_read(c)?;
    if let Some(read) = read.filter(|r| r.len() >= segs.len()) {
        return Ok(read.into_iter().take(segs.len()).collect());
    }
    let placed = ctx.word_read(&Cmd::new(s.clone()))?.filter(|r| r.len() == segs.len()).unwrap_or_default();
    let own = |(i, seg): (usize, &String)| {
        let ws: Vec<Word> = text::all_words(seg).into_iter().map(plain_word).collect();
        match placed.get(i).filter(|of| of.len() == ws.len()) {
            Some(of) => ws.into_iter().zip(of).map(|(w, of)| w.placed_as(of)).collect(),
            None => ws,
        }
    };
    Ok(segs.iter().enumerate().map(own).collect())
}

// spec: guard-kit/SPEC.md §The reader and its views — the command read: per segment, the words it
// passes its command, the wrappers the harness view strips dropped by their values.
fn command_read(ctx: &Ctx, c: &Cmd) -> Result<Vec<Vec<Word>>, Fault> {
    Ok(passed_read(ctx, c)?.into_iter().map(|passed| past_wrappers(ctx, passed)).collect())
}

// spec: guard-kit/SPEC.md §The reader and its views — the command read's second half: the wrappers
// the harness view strips dropped ahead of the command word, read off their values, and under
// PowerShell the call operator `&`, apart or glued.
fn past_wrappers(ctx: &Ctx, mut passed: Vec<Word>) -> Vec<Word> {
    if let Some(head) = passed.first().filter(|w| ctx.shell() == Shell::PowerShell && w.live.starts_with('&')) {
        match head.slice(1, head.live.len()).filter(|w| !w.live.is_empty()) {
            Some(glued) => passed[0] = glued,
            None => drop(passed.remove(0)),
        }
    }
    let at = Wrapped::new(&passed).past(ctx, 0);
    passed.drain(..at);
    passed
}

// spec: guard-kit/SPEC.md §The reader and its views — word values joined as the declared-forms reader
// takes a dequoted segment: a blank or a newline inside a value held as the view's sentinel.
fn held_values(ws: &[Word]) -> String {
    ws.iter().map(|w| w.value.replace([' ', '\n'], "\x01").replace('\t', "\x02")).collect::<Vec<_>>().join(" ")
}

// spec: guard-kit/SPEC.md §The reader and its views — a segment's words by their values as one text the
// harness view reads, so a strip from any word on reads only the words it strips.
struct Wrapped {
    text: String,
    starts: Vec<usize>,
    assigns: Vec<bool>,
}

impl Wrapped {
    fn new(ws: &[Word]) -> Wrapped {
        let (mut text, mut starts) = (String::new(), Vec::with_capacity(ws.len()));
        let assigns = ws.iter().map(Word::assigns).collect();
        for w in ws {
            starts.push(text.len());
            let value = if w.value.is_empty() { "\0" } else { w.value.as_str() };
            text.extend(value.chars().map(|c| if matches!(c, ' ' | '\t' | '\n') { '\x01' } else { c }));
            text.push(' ');
        }
        Wrapped { text, starts, assigns }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the index of the word the wrappers from `at` on wrap,
    // the assignments the tracker read among them: an element's, an array's and one whose value the view declines.
    fn past(&self, ctx: &Ctx, mut at: usize) -> usize {
        while let Some(&from) = self.starts.get(at) {
            let to = self.text.len() - ctx.harness_view(&self.text[from..]).len();
            at = self.starts.partition_point(|&start| start < to);
            let assigned = self.assigns[at.min(self.assigns.len())..].iter().take_while(|&&assigns| assigns).count();
            if assigned == 0 || at + assigned >= self.starts.len() {
                break;
            }
            at += assigned;
        }
        at.min(self.starts.len())
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — each statement's pipe members of a skeleton, each as
// its compound-split segment index, taken in order; `None` where the two splits yield different counts.
fn pipe_members(ctx: &Ctx, s: &str) -> Option<Vec<Vec<(usize, String)>>> {
    let mut at = 0usize;
    let members: Vec<Vec<(usize, String)>> = ctx
        .statements(s)
        .iter()
        .map(|stmt| {
            ctx.pipes(stmt)
                .into_iter()
                .map(|p| {
                    at += 1;
                    (at - 1, p)
                })
                .collect()
        })
        .collect();
    (at == ctx.segments(s).len()).then_some(members)
}

// spec: guard-kit/SPEC.md §The reader and its views — a command word names `name` by its value or by
// the value's last path component.
fn names_command(w: &Word, name: &str) -> bool {
    w.value.rsplit('/').next() == Some(name)
}

// spec: guard-kit/SPEC.md §The rule roster — the git read (rule `git_mutation_under_producer`): for
// each segment of the compound split, the values the command read answers, led by `git`, or none
// where its command word does not name git.
fn git_read(ctx: &Ctx, c: &Cmd) -> Result<Vec<Option<Vec<String>>>, Fault> {
    Ok(command_read(ctx, c)?
        .into_iter()
        .map(|ws| git_words(&ws, ctx.shell()).map(|ws| ws.into_iter().map(String::from).collect()))
        .collect())
}

// spec: guard-kit/SPEC.md §The rule roster — one segment of the git read, its words index for index
// with the command read's
fn git_words(ws: &[Word], shell: Shell) -> Option<Vec<&str>> {
    let (head, rest) = ws.split_first()?;
    names_git(&head.value, shell).then(|| std::iter::once("git").chain(rest.iter().map(|w| w.value.as_str())).collect())
}

// spec: guard-kit/SPEC.md §The rule roster — a command name is git by its last path component less a
// trailing `.exe`, under PowerShell split on `\` too and compared without regard to case
fn names_git(name: &str, shell: Shell) -> bool {
    let leaf = match shell {
        Shell::Bash => name.rsplit('/').next().unwrap_or("").to_string(),
        Shell::PowerShell => name.rsplit(['/', '\\']).next().unwrap_or("").to_ascii_lowercase(),
    };
    leaf.strip_suffix(".exe").unwrap_or(&leaf) == "git"
}

// spec: guard-kit/SPEC.md §The rule roster — a global option that moves the repository a git
// command reads, so the tree it names is not the session's.
fn moves_repository(global: &str) -> bool {
    matches!(global, "-C" | "--git-dir" | "--work-tree") || global.starts_with("--git-dir=") || global.starts_with("--work-tree=")
}

// spec: guard-kit/SPEC.md §The generic ruleset — git's global options consumed so the subcommand is
// reached, over the words the git read answers: `Ok(None)` on a call naming no subcommand, `Err`
// naming the global option the walk does not model (§The unread posture).
fn git_walk_of(words: &[String], mode: GitWalk) -> Result<Option<Vec<String>>, String> {
    git_scan(words.iter().map(String::as_str), mode)
}

// spec: guard-kit/SPEC.md §The unread posture — the unread outcome, carrying the construct.
fn unread(what: String) -> Decided {
    Ok(Some(Outcome::Unread(what)))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a rule's block decision, the one spelling every
// rule file returns it through.
fn block(m: impl Into<String>) -> Decided {
    Ok(Some(Verdict::Block(m.into()).into()))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a rule's grant decision, beside its block.
fn allow(m: impl Into<String>) -> Decided {
    Ok(Some(Verdict::Allow(m.into()).into()))
}

// spec: guard-kit/SPEC.md §The generic ruleset — one global option of a git call, with the index of the
// word it takes as its value where it takes the next one
struct Global<'a> {
    name: &'a str,
    value: Option<usize>,
}

// spec: guard-kit/SPEC.md §The generic ruleset — the global-option walk itself: the options in order and
// the index of the subcommand word
fn git_globals<'a>(words: &[&'a str]) -> Result<Option<(Vec<Global<'a>>, usize)>, String> {
    let mut globals: Vec<Global> = Vec::new();
    if words.first() != Some(&"git") {
        return Ok(None);
    }
    let mut at = 1usize;
    while let Some(&name) = words.get(at) {
        match name {
            "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace" | "--exec-path" | "--config-env" => {
                at += 1;
                globals.push(Global { name, value: Some(at) });
            }
            t if ["--git-dir=", "--work-tree=", "--namespace=", "--exec-path=", "--config-env="]
                .iter()
                .any(|p| t.starts_with(p)) =>
            {
                globals.push(Global { name, value: None })
            }
            "-p" | "-P" | "--paginate" | "--no-pager" | "--bare" | "--no-replace-objects"
            | "--literal-pathspecs" | "--no-literal-pathspecs" | "--glob-pathspecs"
            | "--noglob-pathspecs" | "--icase-pathspecs" | "--no-optional-locks" => globals.push(Global { name, value: None }),
            "--version" | "-v" | "--help" | "-h" | "--html-path" | "--man-path" | "--info-path" => return Ok(None),
            t if t.starts_with('-') => return Err(format!("the git global option '{}'", t)),
            _ => return Ok(Some((globals, at))),
        }
        at += 1;
    }
    Ok(None)
}

fn git_scan<'a>(words: impl Iterator<Item = &'a str>, mode: GitWalk) -> Result<Option<Vec<String>>, String> {
    let words: Vec<&str> = words.collect();
    Ok(git_globals(&words)?.map(|(globals, at)| match mode {
        GitWalk::Globals => globals.iter().map(|g| g.name.to_string()).collect(),
        GitWalk::Args => words[at..].iter().map(|w| w.to_string()).collect(),
    }))
}

// spec: guard-kit/SPEC.md §The generic ruleset — every redirect target in a skeleton that names a
// file, a `>&` onto one included; an fd-dup drops out.
fn redirect_targets(s: &str) -> Vec<String> {
    text::grep_o("[0-9]*>[>&]?[[:blank:]]*[^[:blank:]|;&]+", s)
        .into_iter()
        .map(|m| strip_redirect_op(&m).to_string())
        .filter(|t| !t.starts_with('&'))
        .collect()
}

// spec: guard-kit/SPEC.md §The generic ruleset — the word a `>&` dups onto: an fd number, with or
// without the closing `-`, or a bare `-`. Any other word is a file.
fn fd_word(w: &str) -> bool {
    let fd = w.strip_suffix('-').unwrap_or(w);
    w == "-" || (!fd.is_empty() && fd.bytes().all(|c| c.is_ascii_digit()))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a redirect pair's target: its fd digits and its
// operator dropped, then the blanks. An fd-dup keeps its `&`; a `>&` onto a file yields the file.
pub(super) fn strip_redirect_op(pair: &str) -> &str {
    let p = pair.trim_start_matches(|c: char| c.is_ascii_digit());
    let p = p.strip_prefix('>').unwrap_or(p);
    if let Some(word) = p.strip_prefix('&').map(trim_blank_start) {
        return if fd_word(word) { p } else { word };
    }
    let p = p.strip_prefix('>').unwrap_or(p);
    trim_blank_start(p)
}

// spec: guard-kit/SPEC.md §The reader and its views — an inert target read by value: `/dev/null`
// alone, since a live fd-dup never reaches a value and `&1` there names a file.
fn inert_value(t: &str) -> bool {
    t == "/dev/null"
}

// spec: guard-kit/SPEC.md §The generic ruleset — an inert target: `/dev/null` or an fd-dup.
fn inert_target(t: &str) -> bool {
    t == "/dev/null" || t.strip_prefix('&').is_some_and(|r| fd_word(trim_blank_start(r)))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `abs_script`'s redirect test by value, taken on
// every call carrying a redirect: every target the skeleton scan found, `n` of them, is `/dev/null`
// as the shell passes it.
pub(super) fn nulled_by_value(ctx: &Ctx, c: &Cmd, n: usize) -> Result<bool, Fault> {
    let Some(read) = ctx.word_read(c)? else { return Ok(false) };
    Ok(redirect_values(&read, '\\').is_some_and(|ts| ts.len() == n && ts.iter().all(|t| t == "/dev/null")))
}

// spec: guard-kit/SPEC.md §The reader and its views — the redirect pairs' targets by value: the
// word read's where it answers and pairs one for one with the skeleton's, else the skeleton's.
pub(super) fn valued_targets(ctx: &Ctx, c: &Cmd) -> Result<Vec<String>, Fault> {
    let skel = redirect_targets(&ctx.view(c, SqDqHd)?);
    let read = ctx.word_read(c)?;
    Ok(paired_targets(skel, read.as_deref(), escape_char(ctx)))
}

fn paired_targets(skel: Vec<String>, read: Option<&[Vec<Word>]>, escape: char) -> Vec<String> {
    match read.and_then(|r| redirect_values(r, escape)) {
        Some(values) if values.len() == skel.len() => values,
        _ => skel,
    }
}

// spec: guard-kit/SPEC.md §The rule roster — each output redirect's target by its value, an fd-dup
// dropped; `None` where a target is cut inside a piece, a word carries a second operator after its
// first, or an operator has no word after it.
pub(super) fn redirect_values(read: &[Vec<Word>], escape: char) -> Option<Vec<String>> {
    Some(redirects(read, escape)?.into_iter().map(|(_, value)| value).collect())
}

// spec: guard-kit/SPEC.md §The rule roster — the same targets, each told where its redirect takes the
// standard output: every one but behind another descriptor, and that one too beside a `>&` that moves it.
fn redirects(read: &[Vec<Word>], escape: char) -> Option<Vec<(bool, String)>> {
    let mut out: Vec<(bool, String)> = Vec::new();
    for ws in read {
        let mut k = 0usize;
        let (from, mut away) = (out.len(), false);
        while k < ws.len() {
            let w = &ws[k];
            k += 1;
            let Some(at) = bare_operator(&w.live, 0, &['>'], escape) else { continue };
            let more = w.live[at + 1..].chars().next().filter(|c| matches!(c, '>' | '&'));
            let end = at + 1 + more.map_or(0, char::len_utf8);
            if bare_operator(&w.live, end, &['>', '<'], escape).is_some() {
                return None;
            }
            let value = if end == w.live.len() {
                k += 1;
                ws.get(k - 1)?.value.clone()
            } else {
                w.value_after(end)?.to_string()
            };
            let ahead = &w.live[..at];
            let stdout = ahead.is_empty() || ahead.parse() == Ok(1u8) || !descriptor(ahead);
            if more == Some('&') && fd_word(&value) {
                away |= stdout && value != "1";
            } else {
                out.push((stdout, value));
            }
        }
        out[from..].iter_mut().for_each(|(stdout, _)| *stdout |= away);
    }
    Some(out)
}

// spec: guard-kit/SPEC.md §The reader and its views — the first character of `set` at or after `from`
// standing bare in a word's live text, not behind an escaping character.
fn bare_operator(live: &str, from: usize, set: &[char], escape: char) -> Option<usize> {
    let mut held = false;
    live.char_indices().find(|&(i, ch)| {
        let bare = !std::mem::take(&mut held);
        held = bare && ch == escape;
        bare && i >= from && set.contains(&ch)
    }).map(|(i, _)| i)
}

// spec: guard-kit/SPEC.md §The generic ruleset — a redirect pair spelled `>&` onto a named file.
fn dups_onto_file(pair: &str) -> bool {
    let p = pair.trim_start_matches(|c: char| c.is_ascii_digit());
    p.strip_prefix(">&").is_some_and(|r| !fd_word(trim_blank_start(r)))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a segment with its redirects removed and trimmed.
fn segment_core(seg: &str) -> String {
    let e = text::re(r"[[:blank:]]*[0-9]*(>>?|>&|<)[[:blank:]]*(&?[0-9-]+|[^[:blank:]]+)?");
    let mut lines: Vec<String> = Vec::new();
    for line in seg.split('\n') {
        let mut kept = String::new();
        let mut pos = 0usize;
        while pos <= line.len() {
            match e.find_from(line, pos) {
                Some((s, t)) if t > s => {
                    kept.push_str(&line[pos..s]);
                    pos = t;
                }
                _ => break,
            }
        }
        kept.push_str(line.get(pos..).unwrap_or(""));
        lines.push(kept);
    }
    trim(text::chomp(&lines.join("\n"))).to_string()
}

fn on_ro_roster(h: &Host, w: &str) -> bool {
    h.ro_bins.iter().any(|b| b == w)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the xargs option walk: the index of the word naming
// the command xargs runs, none for a bare xargs, `Err` on an option the walk does not recognize.
fn xargs_command_index(seg: &str) -> Result<Option<usize>, ()> {
    match words(seg).split_first() {
        Some((&"xargs", rest)) => Ok(xargs_program(rest.iter().copied())?.map(|i| i + 1)),
        _ => Err(()),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the same walk over the words behind the `xargs`, its
// index counted from the first of them.
fn xargs_program<'w>(behind: impl Iterator<Item = &'w str>) -> Result<Option<usize>, ()> {
    let mut want_arg = false;
    for (i, tok) in behind.enumerate() {
        if want_arg {
            want_arg = false;
            continue;
        }
        match tok {
            "-0" | "-t" | "-r" | "-x" | "-p" | "--null" | "--no-run-if-empty" | "--verbose" | "--exit"
            | "--interactive" | "--open-tty" => {}
            "-I" | "-L" | "-n" | "-P" | "-s" | "-E" | "-d" | "-a" => want_arg = true,
            t if t.len() >= 2 && t.starts_with('-') && b"0ILnPsEdae".contains(&t.as_bytes()[1]) => {}
            t if t.starts_with("--") && t[2..].contains('=') => {}
            t if t.starts_with('-') => return Err(()),
            _ => return Ok(Some(i)),
        }
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The generic ruleset — xargs runs a command, so the segment is read-only
// only when the command it runs is itself on the roster.
fn is_ro_xargs(h: &Host, seg: &str) -> bool {
    let seg = trim_start(seg);
    match xargs_command_index(seg) {
        Err(()) => false,
        Ok(None) => true,
        Ok(Some(i)) => {
            let t = words(seg)[i];
            match t {
                "xargs" => false,
                "echo" | "printf" => true,
                _ => on_ro_roster(h, t),
            }
        }
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the read-only-segment test, roster membership only.
fn is_ro_segment(h: &Host, seg: &str) -> bool {
    let seg = trim_start(seg);
    let first = head_word(seg);
    if first.is_empty() {
        return false;
    }
    if first == "xargs" && !is_ro_xargs(h, seg) {
        return false;
    }
    on_ro_roster(h, first)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the kit's declaration table for the default roster.
fn ro_forms_kit(bin: &str) -> Option<&'static str> {
    Some(match bin {
        "sort" => "-o --output --compress-program",
        "uniq" => "pos:2",
        "find" => "-delete -exec -execdir -ok -okdir -fprint -fprint0 -fprintf -fls",
        "sed" => "-i --in-place",
        "rg" => "--pre",
        "grep" | "egrep" | "fgrep" | "head" | "tail" | "cat" | "wc" | "cut" | "tr" | "nl" | "rev" | "tac"
        | "paste" | "comm" | "column" | "diff" | "jq" | "ls" | "xargs" | "awk" => "none",
        _ => return None,
    })
}

// spec: guard-kit/SPEC.md §The generic ruleset — the declaration lookup: the consumer's entry, else the
// kit table's, else none.
pub(super) fn ro_forms_declared<'a>(consumer: &'a [(String, String)], bin: &str) -> Option<&'a str> {
    match consumer.iter().find(|(k, _)| k == bin) {
        Some((_, v)) => Some(v),
        None => ro_forms_kit(bin),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the declared-forms test on one invocation: false on a matched form, an undeclared member, or `pos:N`
// under xargs. A value's line feed is held as a word character, so no word after it is cut away.
fn ro_invocation_clear(h: &Host, bin: &str, dwords: &str, skel_core: &str, xargs: bool) -> bool {
    let Some(forms) = ro_forms_declared(&h.ro_forms, bin) else { return false };
    let decl = words(forms);
    if decl.is_empty() {
        return false;
    }
    let unslashed = dwords.replace('\\', "").replace('\n', "\x01");
    let ws = words(&unslashed);
    let skel = words(skel_core);
    for tok in decl {
        if tok == "none" {
            continue;
        }
        if let Some(need) = tok.strip_prefix("pos:") {
            let valid = !need.is_empty() && !need.starts_with('0') && need.bytes().all(|b| b.is_ascii_digit());
            if !valid || xargs {
                return false;
            }
            let need: usize = need.parse().unwrap_or(usize::MAX);
            let pos = skel.iter().filter(|w| !(w.len() >= 2 && w.starts_with('-'))).count();
            if pos >= need {
                return false;
            }
        } else if tok.len() >= 3 && tok.starts_with("--") {
            for w in &ws {
                let w = w.split('=').next().unwrap_or("");
                if w.len() >= 3 && w.starts_with("--") && tok[2..].starts_with(&w[2..]) {
                    return false;
                }
            }
        } else if tok.len() == 2 && tok.starts_with('-') && tok.as_bytes()[1].is_ascii_alphanumeric() {
            for w in &ws {
                if w.len() >= 2 && w.starts_with('-') && !w[1..].starts_with('-') && w.contains(&tok[1..]) {
                    return false;
                }
            }
        } else if tok.len() >= 2 && tok.starts_with('-') {
            if ws.contains(&tok) {
                return false;
            }
        } else {
            return false;
        }
    }
    true
}

// spec: guard-kit/SPEC.md §The generic ruleset — the one declared-forms reader: each segment's member
// and words by their values, its program off the dequoted view aligned with the skeleton; withheld where
// the word read answers nothing, the two do not align, or a dequoted read meets an ANSI-C quoted word.
fn ro_forms_clear(ctx: &Ctx, c: &Cmd) -> Result<bool, Fault> {
    ro_forms_clear_except(ctx, c, &[])
}

// spec: guard-kit/SPEC.md §The generic ruleset — the same reader with the segments a caller has
// already read as writes, by their compound-split index, left out.
fn ro_forms_clear_except(ctx: &Ctx, c: &Cmd, skip: &[usize]) -> Result<bool, Fault> {
    ro_forms_read(ctx, c, skip, false)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `background_no_record`'s reading of the same
// reader: a segment the compound split leaves whole across a bare `&` is read statement by statement.
fn ro_forms_clear_statements(ctx: &Ctx, c: &Cmd) -> Result<bool, Fault> {
    ro_forms_read(ctx, c, &[], true)
}

// spec: guard-kit/SPEC.md §The generic ruleset — a segment cut at each statement-ending bare `&`.
fn background_statements(seg: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0usize;
    for i in (0..seg.len()).filter(|&i| statement_amp(seg.as_bytes(), i)) {
        out.push(&seg[from..i]);
        from = i + 1;
    }
    out.push(&seg[from..]);
    out
}

// spec: guard-kit/SPEC.md §The rule roster — rule `ro_pipeline`'s program discriminator, its option
// test: a word the shell passes dash-led whose dequoted token is not, or a segment whose word read
// does not align with its dequoted words.
fn masked_option(read: Option<&Vec<Word>>, dseg: &str) -> bool {
    let dw = words(dseg);
    match read {
        Some(ws) if ws.len() == dw.len() => {
            ws.iter().zip(dw).any(|(w, d)| w.value.starts_with('-') && !d.starts_with('-'))
        }
        _ => true,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — one segment's words cut where `background_statements`
// cuts its skeleton: at each statement-ending bare `&` a word's live text carries, the `&` dropped;
// `None` where that cut falls inside a piece.
fn background_words(ws: &[Word]) -> Option<Vec<Vec<Word>>> {
    let mut out: Vec<Vec<Word>> = vec![Vec::new()];
    for w in ws {
        let mut from = 0usize;
        for at in (0..w.live.len()).filter(|&i| statement_amp(w.live.as_bytes(), i)) {
            if at > from {
                out.last_mut()?.push(w.slice(from, at)?);
            }
            out.push(Vec::new());
            from = at + 1;
        }
        if from == 0 {
            out.last_mut()?.push(w.clone());
        } else if from < w.live.len() {
            out.last_mut()?.push(w.slice(from, w.live.len())?);
        }
    }
    Some(out)
}

fn ro_forms_read(ctx: &Ctx, c: &Cmd, skip: &[usize], statements: bool) -> Result<bool, Fault> {
    let h = ctx.host();
    let escape = escape_char(ctx);
    let Some(v) = ctx.dequoted(c)? else { return Ok(false) };
    let s = ctx.view(c, SqDqHd)?;
    let segs = ctx.segments(&s);
    let dsegs = ctx.segments(&v);
    let Some(read) = ctx.word_read(c)? else { return Ok(false) };
    if segs.len() != dsegs.len() || read.len() != segs.len() {
        return Ok(false);
    }
    let mut pairs: Vec<(&str, &str, Vec<Word>, bool, bool)> = Vec::new();
    for (i, ((seg, dseg), ws)) in segs.iter().zip(&dsegs).zip(&read).enumerate() {
        if skip.contains(&i) {
            continue;
        }
        let masked = masked_option(Some(ws), dseg);
        let unresolved = ws.iter().any(Word::unresolved);
        if !statements {
            pairs.push((seg, dseg, passed_words(ws, escape), masked, unresolved));
            continue;
        }
        let (cut, dcut) = (background_statements(seg), background_statements(dseg));
        let Some(wcut) = background_words(ws).filter(|w| w.len() == cut.len()) else { return Ok(false) };
        if cut.len() != dcut.len() {
            return Ok(false);
        }
        pairs.extend(cut.into_iter().zip(dcut).zip(wcut).map(|((s, d), w)| (s, d, passed_words(&w, escape), masked, unresolved)));
    }
    for (seg, dseg, passed, masked, unresolved) in pairs {
        let Some((head, args)) = passed.split_first() else { continue };
        let bin = head.value.as_str();
        if !on_ro_roster(h, bin) {
            continue;
        }
        let cw = command_word(seg);
        let dcw = command_word(dseg);
        let dhead = head_word(&dcw);
        let core = segment_core(&cw);
        let rest = |s: &str, head: &str| s.strip_prefix(head).unwrap_or(s).to_string();
        let values: Vec<&str> = args.iter().map(|w| w.value.as_str()).collect();
        if !ro_invocation_clear(h, bin, &values.join(" "), &rest(&core, head_word(&core)), false) {
            return Ok(false);
        }
        let program = format!("{}{}", bin, rest(&dcw, dhead));
        if matches!(bin, "sed" | "awk") && (masked || unresolved || !tools::program_clear(bin, &program)) {
            return Ok(false);
        }
        if bin != "xargs" {
            continue;
        }
        if unresolved {
            return Ok(false);
        }
        let idx = match xargs_command_index(&dcw) {
            Err(()) => return Ok(false),
            Ok(None) => continue,
            Ok(Some(i)) => i,
        };
        let dtoks = words(&dcw);
        let xcmd = dtoks[idx].replace('\\', "");
        if xcmd == "echo" || xcmd == "printf" || !on_ro_roster(h, &xcmd) {
            continue;
        }
        if !ro_invocation_clear(h, &xcmd, &dtoks[idx + 1..].join(" "), "", true) {
            return Ok(false);
        }
        if matches!(xcmd.as_str(), "sed" | "awk") && (masked || !tools::program_clear(&xcmd, &dtoks[idx..].join(" "))) {
            return Ok(false);
        }
    }
    Ok(true)
}

// spec: guard-kit/SPEC.md §The generic ruleset — true when a segment's core is the bare form of a
// committed allow entry; the second value says a closing ` *` granted it.
fn is_bare_allow(h: &Host, seg: &str) -> (bool, bool) {
    let core = segment_core(seg);
    if core.is_empty() {
        return (false, false);
    }
    let mut star = false;
    for bl in h.allow_inners() {
        if let Some(b) = bl.strip_suffix(" *") {
            if !b.contains('*') && core == b {
                star = true;
            }
        } else if bl.contains('*') {
        } else if core == bl {
            return (true, false);
        }
    }
    (star, star)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the ruleset's one shell-keyword walk: each token
// with its loop depth and whether it stands in command position, where alone a keyword is one;
// `None` on an unbalanced do/done.
fn loop_span(s: &str) -> Option<Vec<(i32, bool, String)>> {
    Some(loop_tokens(s)?.into_iter().map(|(depth, cmdpos, tok, _)| (depth, cmdpos, tok)).collect())
}

// spec: guard-kit/SPEC.md §The generic ruleset — each compound segment's loop depth at its first word in
// command position that is no keyword; `None` where the walk and the compound split part.
fn segment_depths(s: &str, n: usize) -> Option<Vec<Option<i32>>> {
    let mut out = vec![None; n];
    let mut k = 0usize;
    for (depth, cmdpos, tok, _) in loop_tokens(s)? {
        match tok.as_str() {
            ";" | "||" | "&&" | "|" => k += 1,
            "&" | "(" | ")" | "{" | "}" => {}
            "!" | "until" | "while" | "if" | "then" | "else" | "elif" | "for" | "do" | "done" if cmdpos => {}
            _ if cmdpos => {
                if let Some(slot) = out.get_mut(k).filter(|d| d.is_none()) {
                    *slot = Some(depth);
                }
            }
            _ => {}
        }
    }
    (k == n).then_some(out)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the same walk with each token's byte offset in the
// skeleton, for a reader that needs a span's text. A redirect operator, its `&` included, ends the
// word it is glued to, and neither its target nor a `for` loop's variable stands in command position.
fn loop_tokens(s: &str) -> Option<Vec<(i32, bool, String, usize)>> {
    let joined = format!("{};", s.replace('\n', ";"));
    let b = joined.as_bytes();
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let (mut i, mut open) = (0usize, None);
    while i < b.len() {
        let glyph = match b[i] {
            b'|' | b'&' if b.get(i + 1) == Some(&b[i]) => 2, // status-literal-exempt: the glyph width of a doubled operator
            b';' | b'|' | b'&' | b'(' | b')' | b'{' | b'}' => 1,
            b'>' | b'<' => {
                let run = b[i..].iter().take_while(|c| matches!(c, b'>' | b'<')).count();
                run + usize::from(b.get(i + run) == Some(&b'&'))
            }
            _ => 0,
        };
        if glyph == 0 && !matches!(b[i], b' ' | b'\t') {
            open.get_or_insert(i);
            i += 1;
            continue;
        }
        if let Some(st) = open.take() {
            cuts.push((st, i));
        }
        if glyph > 0 {
            cuts.push((i, i + glyph));
        }
        i += glyph.max(1);
    }
    let mut out = Vec::new();
    let (mut depth, mut cmdpos) = (0i32, true);
    for (at, end) in cuts {
        let tok = &joined[at..end];
        match tok {
            ";" | "|" | "||" | "&&" | "&" | "(" | ")" | "{" | "}" => {
                out.push((depth, cmdpos, tok.to_string(), at));
                cmdpos = true;
            }
            "!" | "until" | "while" | "if" | "then" | "else" | "elif" | "for" if cmdpos => {
                out.push((depth, cmdpos, tok.to_string(), at));
                cmdpos = tok != "for";
            }
            "do" if cmdpos => {
                depth += 1;
                out.push((depth, cmdpos, tok.to_string(), at));
            }
            "done" if cmdpos => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
                out.push((depth, cmdpos, tok.to_string(), at));
            }
            _ => {
                out.push((depth, cmdpos && !tok.starts_with(['>', '<']), tok.to_string(), at));
                cmdpos = false;
            }
        }
    }
    (depth == 0).then_some(out)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the words one segment keeps once its redirects are
// dropped: `Err(1)` when none remain, `Err(2)` when the views cannot be aligned or a heredoc opens.
fn unredirected_words(skel: &str, deq: &str) -> Result<String, u8> {
    let sw = text::held_words(skel);
    let dw = words(deq);
    if sw.len() != dw.len() {
        return Err(2);
    }
    let digit_op = |w: &str, op: &str| {
        w.len() == 1 + op.len() && w.as_bytes()[0].is_ascii_digit() && &w[1..] == op
    };
    let digit_glued = |w: &str, op: char| {
        w.len() >= 3 && w.as_bytes()[0].is_ascii_digit() && w[1..].starts_with(op)
    };
    let mut kept: Vec<&str> = Vec::new();
    let mut k = 0usize;
    while k < sw.len() {
        let w = sw[k];
        if matches!(w, "<<<" | ">" | ">>" | "<" | "&>" | "&>>" | ">&")
            || digit_op(w, ">")
            || digit_op(w, ">>")
            || digit_op(w, "<")
            || digit_op(w, ">&")
        {
            k += 2;
            continue;
        }
        if let Some(at) = w.find("<<") {
            if w.len() > at + 2 {
                if w.starts_with("<<<") && w.len() > 3 {
                    k += 1;
                    continue;
                }
                return Err(2);
            }
        }
        if (w.len() >= 2 && (w.starts_with('>') || w.starts_with('<')))
            || (w.len() >= 3 && w.starts_with("&>"))
            || digit_glued(w, '>')
            || digit_glued(w, '<')
        {
            k += 1;
            continue;
        }
        kept.push(dw[k]);
        k += 1;
    }
    if kept.is_empty() {
        return Err(1);
    }
    Ok(kept.join(" "))
}

// spec: guard-kit/SPEC.md §Layout and configuration — a program-bearing tool: the sed/awk/perl/python
// walker rows and every script interpreter.
fn program_bearing(h: &Host, b: &str) -> bool {
    let b = b.rsplit('/').next().unwrap_or(b);
    matches!(b, "sed" | "awk" | "perl" | "python" | "python3") || h.interpreters.iter().any(|i| i == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §The reader and its views — the command head: past every leading keyword the
    // skeleton spells, a quoted one or an argument staying a word
    #[test]
    fn the_command_head_stands_behind_every_leading_keyword() {
        for (seg, head) in [
            ("cat f", "cat f"),
            ("! cat f", "cat f"),
            (" if ! cat f", "cat f"),
            ("while\tcat f", "cat f"),
            ("do cat then f", "cat then f"),
            ("make if cat f", "make if cat f"),
            ("fi cat f", "fi cat f"),
            ("!cat f", "!cat f"),
            ("if", ""),
        ] {
            assert_eq!(past_keywords(seg, seg), head, "{seg}");
        }
        assert_eq!(past_keywords("\0SQ cat f", "if cat f"), "if cat f");
        assert_eq!(past_keywords("if \0SQ f", "if 'cat' f"), "'cat' f");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the table's names are distinct identifiers and
    // every declared view spells back to itself.
    #[test]
    fn the_table_rows_are_distinct_and_their_views_spell() {
        let mut names: Vec<&str> = TABLE.iter().map(|r| r.name).collect();
        assert_eq!(names.len(), 36);
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 36);
        for r in TABLE {
            let mut spelt: Vec<&str> = r.views.iter().map(|v| v.spelling()).collect();
            let n = spelt.len();
            spelt.sort();
            spelt.dedup();
            assert_eq!(spelt.len(), n, "{} declares a view twice", r.name);
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the normalizer is not visible to the rules module,
    // so a rule has no path to a view except its context.
    #[test]
    fn no_rule_source_names_the_reader() {
        for src in [
            include_str!("mod.rs"),
            include_str!("spelling.rs"),
            include_str!("tools.rs"),
            include_str!("liveness.rs"),
            include_str!("grants.rs"),
            include_str!("reach.rs"),
        ] {
            let needle = ["bash", "::"].concat();
            assert!(!src.contains(&needle), "a rule source names the bash reader");
            let needle = ["skeleton", "("].concat();
            assert!(!src.contains(&needle), "a rule source calls the normalizer");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — the git read takes each word by its value, a keyword
    // and a redirect by the live text, and a word glued ahead of a redirect by the value it holds
    #[test]
    fn the_passed_words_drop_keywords_and_redirects_by_live_text() {
        use crate::guard::reader::WordAcc;
        let word = |s: &str, v: &str, l: &str| Word::new(s, v, l);
        let got = |ws: &[Word]| passed_words(ws, '\\').into_iter().map(|w| w.value).collect::<Vec<String>>();
        assert_eq!(got(&[plain_word("if"), plain_word("git"), word("'stash'", "stash", "\0SQ")]), vec!["git", "stash"]);
        assert_eq!(got(&[plain_word("git"), plain_word("stash"), plain_word("2>&1"), plain_word(">"), plain_word("o"), plain_word("pop")]), vec!["git", "stash", "pop"]);
        assert_eq!(got(&[plain_word("git"), plain_word("stash>o"), plain_word("&>/dev/null")]), vec!["git", "stash"]);
        assert_eq!(got(&[plain_word("git"), word("'if'", "if", "\0SQ"), word("'>'", ">", "\0SQ"), word("a\\>b", "a>b", "a\\>b")]), vec!["git", "if", ">", "a>b"]);
        let pieced = |pieces: &[(&str, &str, &str)]| {
            let mut acc = WordAcc::new();
            for (s, v, l) in pieces {
                acc.piece(s.as_bytes(), v.as_bytes(), l.as_bytes());
            }
            acc.finish().remove(0).remove(0)
        };
        let quoted = pieced(&[("'stash'", "stash", "\0SQ"), (">", ">", ">"), ("/dev/null", "/dev/null", "/dev/null")]);
        let escaped = pieced(&[("st", "st", "st"), ("\\a", "a", "\\a"), ("sh", "sh", "sh"), (">", ">", ">"), ("o", "o", "o")]);
        assert_eq!(got(&[plain_word("git"), quoted.clone(), plain_word("push")]), vec!["git", "stash", "push"]);
        assert_eq!(passed_words(&[quoted], '\\')[0].spelling, "'stash'", "a glued word keeps its own spelling");
        assert_eq!(got(&[plain_word("git"), escaped]), vec!["git", "stash"]);
        assert_eq!(got(&[plain_word("git"), plain_word("stash"), plain_word("2>&"), plain_word("1"), plain_word("pop")]), vec!["git", "stash", "pop"]);
        assert_eq!(got(&[plain_word("git"), plain_word("stash"), plain_word(">&"), plain_word("out"), plain_word("pop")]), vec!["git", "stash", "pop"]);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the redirect pairs' targets by value, the
    // skeleton's standing where the word read answers nothing or the two counts part
    #[test]
    fn a_target_is_read_by_its_value_where_the_two_reads_pair() {
        use crate::guard::reader::WordAcc;
        let pieced = |pieces: &[(&str, &str, &str)]| {
            let mut acc = WordAcc::new();
            for (s, v, l) in pieces {
                acc.piece(s.as_bytes(), v.as_bytes(), l.as_bytes());
            }
            acc.finish().remove(0).remove(0)
        };
        let s = |ts: &[&str]| ts.iter().map(|t| t.to_string()).collect::<Vec<String>>();
        let paired = |skel: &[&str], ws: Vec<Word>| paired_targets(s(skel), Some(&[ws]), '\\');
        let null = s(&["/dev/null"]);
        assert_eq!(paired(&["/dev/null"], vec![plain_word("x"), plain_word("2>/dev/null")]), null, "bare");
        let dq = pieced(&[("2", "2", "2"), (">", ">", ">"), ("\"/dev/null\"", "/dev/null", "\0DQ")]);
        assert_eq!(paired(&["\0DQ"], vec![plain_word("x"), dq]), null, "quoted");
        let esc = pieced(&[(">", ">", ">"), ("\\/", "/", "\\/"), ("dev/null", "dev/null", "dev/null")]);
        assert_eq!(paired(&["\\/dev/null"], vec![plain_word("x"), esc]), null, "escaped");
        let apart = Word::new("'/dev/null'", "/dev/null", "\0SQ");
        assert_eq!(paired(&["\0SQ"], vec![plain_word("x"), plain_word(">"), apart]), null, "split apart");
        assert_eq!(paired(&[], vec![plain_word("x"), plain_word("2>&1")]), Vec::<String>::new(), "an fd-dup");
        let quoted = Word::new("\"out\"", "out", "\0DQ");
        assert_eq!(paired(&["\0DQ", "x"], vec![plain_word("y"), plain_word(">"), quoted]), s(&["\0DQ", "x"]), "a count mismatch falls back");
        assert_eq!(paired_targets(s(&["\0DQ"]), None, '\\'), s(&["\0DQ"]), "no word read falls back");
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `bounded_wait`'s record: which redirects take a statement's
    // standard output from the block's
    #[test]
    fn a_redirect_says_whether_it_takes_the_standard_output() {
        for (word, takes) in [
            (">f", Some(true)), (">>f", Some(true)), ("1>f", Some(true)), ("1>>f", Some(true)), ("&>f", Some(true)), ("&>>f", Some(true)),
            (">&f", Some(true)), ("2>f", Some(false)), ("2>>f", Some(false)), ("10>f", Some(false)), ("{v}>f", Some(false)),
            (">&2", None), ("2>&1", None), ("<f", None),
        ] {
            let read = redirects(&[vec![plain_word("echo"), plain_word("a"), plain_word(word)]], '\\').expect("the targets are read");
            assert_eq!(read, takes.map(|takes| (takes, "f".to_string())).into_iter().collect::<Vec<_>>(), "{word}");
        }
        for (words, takes) in [(["2>f", ">&2"], true), ([">&2", "2>f"], true), (["2>f", ">&-"], true), (["2>f", ">&1"], false), (["2>f", "3>&2"], false)] {
            let read = redirects(&[words.map(plain_word).to_vec()], '\\').expect("the targets are read");
            assert_eq!(read, [(takes, "f".to_string())], "{words:?}");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `ro_pipeline`'s program discriminator, its
    // option test: an escaped option is masked, a quoted backslash ahead of a dash is program text
    #[test]
    fn a_word_passed_dash_led_from_behind_an_escape_is_masked() {
        let word = |s: &str, v: &str, l: &str| Word::new(s, v, l);
        let sed = |w: Word| vec![plain_word("sed"), plain_word("-n"), w];
        assert!(masked_option(Some(&sed(word("\\-x-p", "-x-p", "\\-x-p"))), "sed -n \\-x-p"));
        assert!(!masked_option(Some(&sed(word("'\\-x-p'", "\\-x-p", "\0SQ"))), "sed -n \\-x-p"));
        assert!(!masked_option(Some(&sed(word("'-E'", "-E", "\0SQ"))), "sed -n -E"));
        assert!(masked_option(Some(&sed(plain_word("p"))), "sed -n p x"));
        assert!(masked_option(None, "sed -n p"));
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `background_no_record`'s statement cut on the
    // word read: a word ending in a statement-ending bare `&` closes its statement, the `&` dropped
    #[test]
    fn the_word_read_cuts_where_the_skeleton_cuts_at_a_bare_ampersand() {
        let values = |ws: &[Word]| {
            background_words(ws).map(|st| st.into_iter().map(|w| w.into_iter().map(|w| w.value).collect::<Vec<String>>()).collect::<Vec<_>>())
        };
        let ws = [plain_word("sleep"), plain_word("1"), plain_word("&"), plain_word("sort>/dev/null"), plain_word("-o"), plain_word("x")];
        assert_eq!(values(&ws), Some(vec![vec!["sleep".to_string(), "1".to_string()], vec!["sort>/dev/null".to_string(), "-o".to_string(), "x".to_string()]]));
        let glued = [plain_word("sleep"), plain_word("1&"), plain_word("ls")];
        assert_eq!(values(&glued), Some(vec![vec!["sleep".to_string(), "1".to_string()], vec!["ls".to_string()]]));
        let kept = [plain_word("ls"), plain_word("2>&"), plain_word("1"), Word::new("'&'", "&", "\0SQ")];
        assert_eq!(values(&kept).map(|st| st.len()), Some(1), "a dup operator and a quoted '&' cut nothing");
        let held = Word::new("'a'&", "a&", "\0SQ&");
        assert_eq!(values(&[plain_word("echo"), held]), None, "a cut inside a piece");
        let lead = [plain_word("ls"), plain_word("&touch"), plain_word("x")];
        assert_eq!(values(&lead), Some(vec![vec!["ls".to_string()], vec!["touch".to_string(), "x".to_string()]]));
        let mid = [plain_word("ls&touch&"), plain_word("x")];
        assert_eq!(values(&mid), Some(vec![vec!["ls".to_string()], vec!["touch".to_string()], vec!["x".to_string()]]));
        let ops = [plain_word("a&&b"), plain_word("&>o"), plain_word("<&3"), plain_word(">&2")];
        assert_eq!(values(&ops).map(|st| st.len()), Some(1), "`&&`, `&>`, `<&` and `>&` cut nothing");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a bare `&` glued to the next word ends its
    // statement as a spaced one does.
    #[test]
    fn a_glued_bare_ampersand_ends_a_statement() {
        for glued in ["ls &touch x", "ls&touch x", "ls &\0SQ", "(make &)", "a &;b", "grep x\\\\&y f"] {
            assert!(shell_backgrounds(glued), "{:?} backgrounds", glued);
        }
        for kept in ["a && b", "a &>o", "a &>>o", "a >&2", "a 2>&1", "a <&3", "a <& 3", "a |& b", "grep x\\&y f", "a \\& b"] {
            assert!(!shell_backgrounds(kept), "{:?} backgrounds nothing", kept);
        }
        assert_eq!(background_statements("grep -rn foo src &sort -o o t"), vec!["grep -rn foo src ", "sort -o o t"]);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the assigning `printf`: its options as bash reads them,
    // the last `-v` the one that counts, none past `--` or the format.
    #[test]
    fn an_assigning_printf_yields_its_name_and_value() {
        let read = |s: &str| {
            let ws: Vec<Word> = s.split(' ').map(plain_word).collect();
            printf_assignment(&ws).map(|(n, v)| (n.to_string(), v.iter().map(|w| w.value.clone()).collect::<Vec<_>>().join(" ")))
        };
        let set = |n: &str, v: &str| Some((n.to_string(), v.to_string()));
        assert_eq!(read("printf -v PATH d"), set("PATH", "d"));
        assert_eq!(read("printf -vPATH %s:%s a b"), set("PATH", "%s:%s a b"));
        assert_eq!(read("printf -v A -vB -- -v"), set("B", "-v"));
        for none in ["printf x", "printf x -v y", "printf -- -v x", "printf -v", "printf", "echo -v x y", "/usr/bin/printf -v x y"] {
            assert_eq!(read(none), None, "{none}");
        }
    }

    #[test]
    fn the_shared_walks_read_as_the_library_did() {
        assert_eq!(command_word("  while ! kill -0 1"), "kill -0 1");
        assert_eq!(segment_core(" grep x f > out 2>&1 < in "), "grep x f");
        let sub = |t: &str, mode| git_scan(text::all_words(t).into_iter(), mode);
        assert_eq!(
            sub("git -C . --no-pager commit -m x", GitWalk::Args),
            Ok(Some(vec!["commit".to_string(), "-m".to_string(), "x".to_string()]))
        );
        for mode in [GitWalk::Globals, GitWalk::Args] {
            assert_eq!(sub("git --frob commit", mode), Err("the git global option '--frob'".to_string()));
            assert_eq!(sub("git --version", mode), Ok(None));
        }
        assert_eq!(sub("git -c a=b log", GitWalk::Globals), Ok(Some(vec!["-c".to_string()])));
        assert_eq!(xargs_command_index("xargs -0 -n 1 grep x"), Ok(Some(4)));
        assert_eq!(xargs_command_index("xargs --bogus grep"), Err(()));
        assert!(loop_span("until x; do sleep 1; done").is_some());
        assert!(loop_span("done").is_none());
        let argued = loop_span("echo done; until grep -q do f; do sleep 1; done; echo for").unwrap();
        let keywords: Vec<&str> =
            argued.iter().filter(|(_, cmdpos, _)| *cmdpos).map(|(_, _, t)| t.as_str()).collect();
        assert_eq!(keywords, vec!["echo", "until", "grep", "do", "sleep", "done", ";", "echo"]);
        let toks = loop_tokens("until a&&b; do sleep 1|&x; done").unwrap();
        let read: Vec<(i32, &str, usize)> = toks.iter().map(|(d, _, t, at)| (*d, t.as_str(), *at)).collect();
        assert_eq!(
            read,
            vec![
                (0, "until", 0),
                (0, "a", 6),
                (0, "&&", 7),
                (0, "b", 9),
                (0, ";", 10),
                (1, "do", 12),
                (1, "sleep", 15),
                (1, "1", 21),
                (1, "|", 22),
                (1, "&", 23),
                (1, "x", 24),
                (1, ";", 25),
                (0, "done", 27),
                (0, ";", 31),
            ]
        );
        assert_eq!(
            segment_depths("echo a; until x; do sleep 1 |& cat; done", 5),
            Some(vec![Some(0), Some(0), Some(1), Some(1), None])
        );
        assert_eq!(segment_depths("a \\; b", 1), None, "an escaped separator parts the two splits");
        let glued = loop_span("until a; do sleep>o 1; done>o").unwrap();
        let keywords: Vec<&str> = glued.iter().filter(|(_, cmdpos, _)| *cmdpos).map(|(_, _, t)| t.as_str()).collect();
        assert_eq!(keywords, vec!["until", "a", "do", "sleep", "done"]);
        let argued = loop_span("for done in x; do sleep 1 >& done; done").unwrap();
        let keywords: Vec<&str> = argued.iter().filter(|(_, cmdpos, _)| *cmdpos).map(|(_, _, t)| t.as_str()).collect();
        assert_eq!(keywords, vec!["for", "do", "sleep", "done", ";"]);
        for inert in ["2>&1", ">&2", ">& 2", ">&-", "2>&3-", "> o", ">> o"] {
            assert!(!dups_onto_file(inert), "{} dups onto no file", inert);
        }
        for inert in ["2>&1", ">&2", ">& 2", ">&-", "2>&3-", "2>/dev/null", ">&/dev/null", ">& /dev/null"] {
            assert!(inert_target(strip_redirect_op(inert)), "{} is inert", inert);
        }
        for (write, file) in [(">& out", "out"), (">&out", "out"), ("2>&out", "out"), (">&2x", "2x"), (">&-x", "-x"), ("1>> o", "o")] {
            assert_eq!(strip_redirect_op(write), file);
            assert!(!inert_target(strip_redirect_op(write)), "{} writes a file", write);
            assert_eq!(dups_onto_file(write), write.contains('&'), "{}", write);
        }
        assert_eq!(redirect_targets("grep x f >& out 2>&1 >&2x 1>& 2 > o >&/dev/null"), vec!["out", "2x", "o", "/dev/null"]);
        assert_eq!(segment_core("grep x f >& out 2>& 1 >&o2"), "grep x f");
        assert_eq!(redirect_targets("grep x f >&2\rx >&\r2 >\r| head"), vec!["2\rx", "\r2", "\r"]);
        for write in [">&2\rx", ">&\r2", ">& \r2", "2>\r"] {
            assert!(!inert_target(strip_redirect_op(write)), "{:?} writes a file", write);
        }
        assert!(dups_onto_file(">&\r2"));
        assert_eq!(unredirected_words("grep x f > out", "grep x f > out"), Ok("grep x f".to_string()));
        assert_eq!(unredirected_words("> out", "> out"), Err(1));
        assert_eq!(unredirected_words("cat <<EOF", "cat <<EOF"), Err(2));
        assert_eq!(unredirected_words("rm .tmp/a\\ b > o", "rm .tmp/a\\\x01b > o"), Ok("rm .tmp/a\\\x01b".to_string()));
        assert!(shell_backgrounds("make &"));
        assert_eq!(background_statements(" done & sort -o a b 2>&1"), vec![" done ", " sort -o a b 2>&1"]);
        assert_eq!(background_statements("a && b |& c &> d"), vec!["a && b |& c &> d"]);
        assert!(!shell_backgrounds("a && b 2>&1"));
    }
}
