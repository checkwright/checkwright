// spec: guard-kit/SPEC.md §The rule roster — rule `untrusted_bundle_read`: a bundle path reaching a
// program that may interpret its bytes, in its words, code text or input, through `find -exec` or
// `xargs`, in a handler's option or variable that names a program, or in a loader variable ahead of any.
use super::liveness::definition_len;
use super::exec::copy_destination;
use super::{block, escape_char, git_globals, git_words, lead_keyword, names_command, passed_read, passed_words, past_wrappers, pipe_members, plain_word, printf_assignment, Wrapped};
use crate::guard::shape::assigns;
use crate::guard::engine::{Cmd, Ctx, Decided, Fault, Shell};
use crate::guard::prior_art::Anchors;
use crate::guard::reader::{View::SqDqHd, Word};
use crate::guard::text;
use crate::guard::untrusted::{keyword_takes, loaded, message_words, refusal, Bundles, Carrier, Config, Hit, Row, Signed, Takes, PROSE_ARMS};

const FIND_DEPTH: usize = 8;
const FIND_ACTIONS: [&str; 4] = ["-exec", "-execdir", "-ok", "-okdir"];

// spec: guard-kit/SPEC.md §The rule roster — the builtins whose words set a variable of the shell itself.
const DECLARES: [&str; 5] = ["export", "declare", "typeset", "readonly", "local"];

// spec: guard-kit/SPEC.md §The rule roster — the launchers: each takes assignments ahead of the command
// it runs, past options of which these take a value of their own.
const LAUNCHERS: [&str; 4] = ["env", "sudo", "doas", "exec"];
const LAUNCHER_VALUES: &str = "uCghpTrtDRUac";
const LAUNCHER_LONG_VALUES: &str = " unset chdir user group host prompt close-from command-timeout role type chroot other-user login-class auth-type ";

// spec: guard-kit/SPEC.md §The rule roster — a launcher's long option that takes the next word, by its
// name or an opening of it; `--login` is a flag of its own.
fn takes_next(long: &str) -> bool {
    !matches!(long, "" | "login") && LAUNCHER_LONG_VALUES.contains(&format!(" {}", long))
}

fn launches(w: &Word) -> bool {
    LAUNCHERS.iter().any(|l| names_command(w, l))
}

// spec: guard-kit/SPEC.md §The rule roster — the words a launcher holds behind it: its assignments, and
// the index of the program they stand ahead of.
fn launched(ws: &[Word]) -> (Vec<&Word>, Option<usize>) {
    let mut set = Vec::new();
    let mut valued = false;
    for (k, w) in ws.iter().enumerate() {
        let v = w.value.as_str();
        if assigns(v) {
            set.push(w);
        } else if let Some(long) = v.strip_prefix("--") {
            valued = takes_next(long);
            continue;
        } else if v.starts_with('-') {
            valued = v.ends_with(|c| LAUNCHER_VALUES.contains(c));
            continue;
        } else if !valued {
            return (set, Some(k));
        }
        valued = false;
    }
    (set, None)
}

// spec: guard-kit/SPEC.md §The rule roster — the string an `env` splits into words of its own: the value of
// its `-S` or `--split-string`, apart, glued, behind `=`, or closing a cluster.
fn split_string(ws: &[Word]) -> Option<&str> {
    let mut words = ws.iter().map(|w| w.value.as_str());
    while let Some(v) = words.next() {
        if let Some(long) = v.strip_prefix("--") {
            match long.split_once('=') {
                Some(("split-string", value)) => return Some(value),
                None if long == "split-string" => return words.next(),
                None if takes_next(long) => drop(words.next()),
                _ => {}
            }
        } else if let Some(cluster) = v.strip_prefix('-') {
            match cluster.find(|c| c == 'S' || LAUNCHER_VALUES.contains(c)) {
                Some(at) if cluster[at..].starts_with('S') => {
                    return Some(&cluster[at + 1..]).filter(|glued| !glued.is_empty()).or_else(|| words.next());
                }
                Some(at) if at + 1 == cluster.len() => drop(words.next()),
                _ => {}
            }
        } else if !assigns(v) {
            return None;
        }
    }
    None
}

// spec: guard-kit/SPEC.md §The rule roster — the parentheses an array assignment's words leave open.
fn left_open(depth: usize, live: &str) -> usize {
    let mut held = false;
    live.chars().fold(depth, |depth, c| match c {
        _ if std::mem::take(&mut held) => depth,
        '\\' => {
            held = true;
            depth
        }
        '(' => depth + 1,
        ')' => depth.saturating_sub(1),
        _ => depth,
    })
}

// spec: guard-kit/SPEC.md §The rule roster — the assignments a segment opens with, past the words of an
// array value, `before` the word ahead of them, with the index of the word they end at.
fn leading<'w>(before: Option<&Word>, ws: &'w [Word]) -> (Vec<&'w Word>, usize) {
    let array = |w: &Word| if w.live.contains("=(") { left_open(0, &w.live) } else { 0 };
    let (mut set, mut depth) = (Vec::new(), before.map_or(0, array));
    for (k, w) in ws.iter().enumerate() {
        if depth > 0 {
            depth = left_open(depth, &w.live);
        } else if assigns(&w.value) {
            depth = array(w);
            set.push(w);
        } else {
            return (set, k);
        }
    }
    (set, ws.len())
}

// spec: guard-kit/SPEC.md §The rule roster — what a `printf` prints: its format with each conversion
// replaced by the next argument as it is spelled, the format used again while arguments remain.
fn printed(parts: &[Word]) -> String {
    let Some((format, args)) = parts.split_first() else { return String::new() };
    let mut args = args.iter().map(|w| w.value.as_str());
    let mut out = String::new();
    loop {
        let before = args.len();
        let mut chars = format.value.chars();
        while let Some(c) = chars.next() {
            if c != '%' {
                out.push(c);
                continue;
            }
            let mut conversion = chars.by_ref().skip_while(|c| {
                if *c == '*' {
                    args.next();
                }
                "-+ #0123456789.*'".contains(*c)
            });
            match conversion.next() {
                Some('%') => out.push('%'),
                Some(_) => out.push_str(args.next().unwrap_or("")),
                None => {}
            }
        }
        if args.len() == 0 || args.len() == before {
            return out;
        }
    }
}

// spec: guard-kit/SPEC.md §The rule roster — each name a `read` sets with its field of the first line of
// `text`, the last name taking the rest; `ifs` is the separator set the segment gives it, blanks where none.
fn read_fields(ws: &[Word], ifs: Option<&str>, text: &str) -> Vec<String> {
    let apart = |c: char| ifs.map_or(c.is_whitespace(), |s| s.contains(c));
    let mut words = ws.iter().map(|w| w.value.as_str()).peekable();
    while let Some(option) = words.next_if(|v| v.starts_with('-')) {
        if option == "--" {
            break;
        }
        if option.find(|c| "adinNptu".contains(c)) == Some(option.len() - 1) {
            words.next();
        }
    }
    let mut rest = text.lines().next().unwrap_or("").trim_matches(apart);
    let mut out = Vec::new();
    while let Some(name) = words.next() {
        let (field, after) = rest.split_at(rest.find(apart).filter(|_| words.peek().is_some()).unwrap_or(rest.len()));
        out.push(format!("{}={}", name, field));
        rest = after.trim_start_matches(apart);
    }
    out
}

// spec: guard-kit/SPEC.md §The rule roster — a segment's words cut into runs, each a command of its own, at
// every parenthesis that groups commands or closes a `case` pattern: one opening a word, and one closing
// none the segment opened inside a word.
fn runs_of(ws: &[Word], escape: char) -> Vec<Vec<Word>> {
    let (mut runs, mut run) = (Vec::new(), Vec::new());
    let (mut depth, mut cond) = (0usize, false);
    for w in ws {
        let part = |from: usize, to: usize| w.slice(from, to).unwrap_or_else(|| plain_word(&w.live[from..to]));
        let (mut from, mut held) = (0usize, false);
        for (at, c) in w.live.char_indices().filter(|_| !cond) {
            if std::mem::take(&mut held) {
                continue;
            }
            match c {
                _ if c == escape => held = true,
                '(' if at != from || depth > 0 => depth += 1,
                ')' if depth > 0 => depth -= 1,
                '(' | ')' => {
                    run.extend((from < at).then(|| part(from, at)));
                    runs.push(std::mem::take(&mut run));
                    from = at + 1;
                }
                _ => {}
            }
        }
        run.extend((from < w.live.len() || w.live.is_empty()).then(|| part(from, w.live.len())));
        cond = if cond { !w.live.starts_with("]]") } else { &w.live[from..] == "[[" };
    }
    runs.push(run);
    runs
}

// spec: guard-kit/SPEC.md §The rule roster — what a program makes of its words: a handler passes them,
// a hit fires, a reader's words are the caller's to judge, and a `find` is judged by what feeds it: the
// reader an action runs, and the program an action leaves the `find`'s own input to.
enum Judged {
    Passes,
    Fires(Hit),
    Reads(String),
    Found { reader: Option<String>, input: String },
}

impl Judged {
    // spec: guard-kit/SPEC.md §The rule roster — whether an `xargs` running it hands its words to a reader.
    fn takes_words(&self) -> bool {
        matches!(self, Judged::Reads(_) | Judged::Found { reader: Some(_), .. })
    }
}

// spec: guard-kit/SPEC.md §The rule roster — what a segment names, as the feed of a later one.
fn word_hit(b: &Bundles, ws: &[Word]) -> Option<Hit> {
    ws.iter().find_map(|w| b.word(&w.value))
}

// spec: guard-kit/SPEC.md §The rule roster — the `xargs` a segment runs: its own program, or the one the
// wrappers and launchers it opens with run. The word anywhere else is data.
fn xargs_run(ctx: &Ctx, ws: &[Word]) -> Option<usize> {
    past_launchers(ctx, ws, &Wrapped::new(ws), 0).filter(|&k| ctx.shell() == Shell::Bash && names_command(&ws[k], "xargs"))
}

// spec: guard-kit/SPEC.md §The rule roster — the word from `at` on that the wrappers and launchers ahead
// of it run, a bare `xargs`, which the harness view strips as a wrapper, among the answers.
fn past_launchers(ctx: &Ctx, ws: &[Word], wrapped: &Wrapped, mut at: usize) -> Option<usize> {
    loop {
        let called = ctx.shell() == Shell::PowerShell && ws.get(at)?.live == "&";
        let open = wrapped.past(ctx, at + usize::from(called));
        at = (at..open).find(|&k| ctx.shell() == Shell::Bash && names_command(&ws[k], "xargs")).unwrap_or(open);
        if !launches(ws.get(at)?) {
            return Some(at);
        }
        at += 1 + launched(&ws[at + 1..]).1?;
    }
}

// spec: guard-kit/SPEC.md §The rule roster — the program a segment's wrappers, launchers and `xargs` come
// down to.
fn program_at(ctx: &Ctx, ws: &[Word]) -> Option<usize> {
    let wrapped = Wrapped::new(ws);
    let mut at = past_launchers(ctx, ws, &wrapped, 0)?;
    while ctx.shell() == Shell::Bash && names_command(&ws[at], "xargs") {
        at = past_launchers(ctx, ws, &wrapped, xargs_runs(ws, at).ok()??)?;
    }
    Some(at)
}

// spec: guard-kit/SPEC.md §The rule roster — the indexes of the words that are prose to the program they
// are handed to: a git message, and the words of a gate-binary arm that files or journals text. A word the
// shell expands is none.
fn prose_words(ctx: &Ctx, ws: &[Word]) -> Vec<usize> {
    let found: Vec<usize> = if let Some(git) = git_words(ws, ctx.shell()) {
        let at = git_globals(&git).ok().flatten().map_or(git.len(), |(_, at)| at);
        message_words(&git[at..]).into_iter().map(|k| k + at).collect()
    } else {
        let values: Vec<&str> = ws.iter().map(|w| w.value.as_str()).collect();
        let arm = super::reach::gate_arm(ctx.host(), &values).filter(|(arm, _)| PROSE_ARMS.contains(&arm.as_str()));
        (arm.map_or(ws.len(), |(_, at)| at)..ws.len()).collect()
    };
    let literal = |w: &Word| !super::reach::expanded(&w.spelling, |c, _| matches!(c, '$' | '`'));
    found.into_iter().filter(|&k| ws.get(k).is_some_and(literal)).collect()
}

// spec: guard-kit/SPEC.md §The rule roster — each input redirect's target, read by value; a
// here-string's word is code text, and a heredoc opener or a process substitution names no file.
fn input_targets(ws: &[Word], escape: char) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut k = 0usize;
    while k < ws.len() {
        let w = &ws[k];
        k += 1;
        let Some(at) = super::bare_operator(&w.live, 0, &['<'], escape) else { continue };
        let rest = &w.live[at + 1..];
        let (skip, code) = if rest.starts_with("<<") {
            (3, true)
        } else if rest.starts_with(['<', '(']) {
            continue;
        } else if rest.starts_with(['&', '>']) {
            (2, false)
        } else {
            (1, false)
        };
        let end = at + skip;
        let value = if end >= w.live.len() {
            k += 1;
            match ws.get(k - 1) {
                Some(n) => n.value.clone(),
                None => continue,
            }
        } else {
            w.value_after(end).unwrap_or(&w.live[end..]).to_string()
        };
        if !(rest.starts_with('&') && super::fd_word(&value)) {
            out.push((value, code));
        }
    }
    out
}

fn here_strings(targets: &[(String, bool)]) -> Vec<&str> {
    targets.iter().filter(|(_, code)| *code).map(|(t, _)| t.as_str()).collect()
}

// spec: guard-kit/SPEC.md §The rule roster — the start operand of a `find` that is a bundle path, the
// working directory where it has none.
fn find_start(b: &Bundles, rest: &[Word]) -> Option<Hit> {
    let mut i = 0usize;
    while let Some(v) = rest.get(i).map(|w| w.value.as_str()) {
        match v {
            "-H" | "-L" | "-P" => i += 1,
            "-D" => i += 2,
            o if o.starts_with("-O") => i += 1,
            _ => break,
        }
    }
    let starts: Vec<&str> = rest
        .iter()
        .skip(i)
        .map(|w| w.value.as_str())
        .take_while(|v| !(v.starts_with('-') || matches!(*v, "(" | "!")))
        .collect();
    if starts.is_empty() { b.path(".") } else { starts.iter().find_map(|s| b.path(s)) }
}

// spec: guard-kit/SPEC.md §The rule roster — each execute action of a `find` with its words, up to its
// `;` or its `{} +`, `{}` standing for `found`.
fn find_actions(rest: &[Word], found: &str) -> Vec<(String, Vec<Word>)> {
    let mut out = Vec::new();
    let mut k = 0usize;
    while k < rest.len() {
        let action = rest[k].value.as_str();
        k += 1;
        if !FIND_ACTIONS.contains(&action) {
            continue;
        }
        let mut words = Vec::new();
        while let Some(w) = rest.get(k) {
            k += 1;
            if w.value == ";" || (w.value == "+" && k >= 2 && rest[k - 2].value == "{}") {
                break;
            }
            words.push(if w.value.contains("{}") { plain_word(&w.value.replace("{}", found)) } else { w.clone() });
        }
        out.push((action.to_string(), words));
    }
    out
}

// spec: guard-kit/SPEC.md §The rule roster — the index of the program the `xargs` at `at` runs: the option
// walk's command word, none for a bare `xargs`, and `Err` where the walk meets an option it does not know.
fn xargs_runs(ws: &[Word], at: usize) -> Result<Option<usize>, ()> {
    Ok(super::xargs_program(ws[at + 1..].iter().map(|w| w.value.as_str()))?.map(|i| at + 1 + i))
}

// spec: guard-kit/SPEC.md §The rule roster — the list file xargs' own `-a` or `--arg-file` names, apart,
// glued, behind `=`, or closing a cluster of flags; the last one given is the one xargs opens.
fn arg_file(options: &[Word]) -> Option<&str> {
    let mut found = None;
    let mut i = 0usize;
    while let Some(v) = options.get(i).map(|w| w.value.as_str()) {
        i += 1;
        if let Some(long) = v.strip_prefix("--") {
            let file = long.split_once('=').filter(|(name, _)| !name.is_empty() && "arg-file".starts_with(name));
            found = file.map(|(_, f)| f).or(found);
            continue;
        }
        let cluster = v.trim_start_matches('-').trim_start_matches(['0', 'o', 'p', 'r', 't', 'x']);
        let apart = if cluster.len() == 1 && "adEILnPs".contains(cluster) { options.get(i) } else { None };
        i += usize::from(apart.is_some());
        if let Some(glued) = cluster.strip_prefix('a') {
            found = Some(apart.map_or(glued, |w| w.value.as_str()));
        }
    }
    found.filter(|f| !f.is_empty())
}

// spec: guard-kit/SPEC.md §The rule roster — an interpreter: the shared program-bearing read, with
// the shell hosts, `source` and `.` layered over it here.
fn interpreter(ctx: &Ctx, program: &str) -> bool {
    let base = program.rsplit('/').next().unwrap_or(program);
    super::reach::wrapper_shell(program).is_some()
        || matches!(base, "source" | ".")
        || super::reach::powershell_host(ctx, program)
        || super::program_bearing(ctx.host(), program)
}

// spec: guard-kit/SPEC.md §The rule roster — the stream a descriptor-naming file target opens:
// `/dev/stdin`, `/dev/stdout`, `/dev/stderr`, `/dev/fd/<n>` and `/proc/self/fd/<n>`.
fn names_descriptor(target: &str) -> Option<u32> {
    match target {
        "/dev/stdin" => Some(0),
        "/dev/stdout" => Some(1),
        "/dev/stderr" => Some(2), // status-literal-exempt: descriptor 2's number
        t => t.strip_prefix("/dev/fd/").or_else(|| t.strip_prefix("/proc/self/fd/")).and_then(|n| n.parse().ok()),
    }
}

// spec: guard-kit/SPEC.md §The rule roster — the standard stream a copy or a move writes, by the device
// path its destination spells: what it writes there is read back, so the handler is a reader.
fn streams(program: &str, rest: &[Word]) -> Option<String> {
    let args: Vec<String> = rest.iter().map(|w| w.value.clone()).collect();
    copy_destination(program, &args).filter(|to| names_descriptor(to).is_some_and(|n| n <= 2))
}

// spec: guard-kit/SPEC.md §The rule roster — an output redirect: descriptor 1 left, after the
// segment's redirects in order, on a stream other than its own; a process substitution is a pipe.
fn output_redirect(ws: &[Word], escape: char) -> bool {
    let mut table: std::collections::BTreeMap<u32, Option<u32>> = std::collections::BTreeMap::new();
    let at_fd = |t: &std::collections::BTreeMap<u32, Option<u32>>, n: u32| t.get(&n).copied().unwrap_or(Some(n));
    for (k, w) in ws.iter().enumerate() {
        let live = w.live.as_str();
        let mut from = 0usize;
        while let Some(at) = super::bare_operator(live, from, &['<', '>'], escape) {
            let before = &live[..at];
            let rest = &live[at..];
            let both = before.ends_with('&') && rest.starts_with('>');
            let glued = before.rsplit(['<', '>', '&']).next().unwrap_or(before);
            let explicit = (!both && !glued.is_empty() && glued.bytes().all(|b| b.is_ascii_digit())).then(|| glued.parse::<u32>().ok()).flatten();
            let (op_len, dup, input) = if rest.starts_with("<<") || rest.starts_with("<(") || rest.starts_with(">(") {
                from = at + rest.len().min(3);
                continue;
            } else if let Some(r) = rest.strip_prefix('<') {
                if r.starts_with('&') { (2, true, true) } else if r.starts_with('>') { (2, false, true) } else { (1, false, true) }
            } else if rest.starts_with(">&") {
                (2, true, false)
            } else if rest.starts_with(">>") || rest.starts_with(">|") {
                (2, false, false)
            } else {
                (1, false, false)
            };
            from = at + op_len;
            let end = at + op_len;
            let (src, start) = match ws.get(k + 1) {
                Some(n) if end >= live.len() => (n, 0),
                _ => (w, end.min(live.len())),
            };
            let whole = src.value_after(start).unwrap_or(&src.live[start..]);
            if whole.starts_with("<(") || whole.starts_with(">(") {
                if !input && explicit.unwrap_or(1) == 1 {
                    table.insert(1, Some(1));
                }
                continue;
            }
            let stop = super::bare_operator(&src.live, start, &['<', '>'], escape).unwrap_or(src.live.len());
            let target = src.slice(start, stop).map_or_else(|| src.live[start..stop].to_string(), |t| t.value);
            let fd_target = dup && super::fd_word(&target);
            let fds: Vec<u32> = match explicit {
                Some(n) => vec![n],
                None if both || (dup && !input && !fd_target) => vec![1, 2],
                None => vec![if input { 0 } else { 1 }],
            };
            let dest = if fd_target {
                target.trim_end_matches('-').parse::<u32>().ok().and_then(|m| at_fd(&table, m))
            } else {
                names_descriptor(&target).and_then(|m| at_fd(&table, m))
            };
            for n in fds {
                table.insert(n, dest);
            }
        }
    }
    at_fd(&table, 1) != Some(1)
}

// spec: guard-kit/SPEC.md §The rule roster — the earlier members of segment `i`'s pipeline, every
// earlier segment where the two splits disagree.
fn upstream(members: &Option<Vec<Vec<(usize, String)>>>, i: usize) -> Vec<usize> {
    match members {
        Some(m) => m
            .iter()
            .find(|p| p.iter().any(|(j, _)| *j == i))
            .map_or_else(Vec::new, |p| p.iter().map(|(j, _)| *j).filter(|j| *j < i).collect()),
        None => (0..i).collect(),
    }
}

// spec: guard-kit/SPEC.md §The rule roster — under PowerShell a word holding an expansion is
// declined: a `$` outside a single-quoted span, unescaped; an apostrophe inside double quotes opens
// no span.
fn ps_expands(spelling: &str) -> bool {
    let b = spelling.as_bytes();
    let mut i = 0usize;
    let mut dq = false;
    while i < b.len() {
        match b[i] {
            b'`' => i += 2,
            b'"' if dq && b.get(i + 1) == Some(&b'"') => i += 2,
            b'"' => {
                dq = !dq;
                i += 1;
            }
            b'\'' if !dq => {
                i += 1;
                while i < b.len() && !(b[i] == b'\'' && b.get(i + 1) != Some(&b'\'')) {
                    i += if b[i] == b'\'' { 2 } else { 1 };
                }
                i += 1;
            }
            b'$' => return true,
            _ => i += 1,
        }
    }
    false
}

// spec: guard-kit/SPEC.md §The rule roster — the rule's read of one command under one shell. `named`
// marks a command a row's option or variable holds, where a row binds without the handler roster.
struct Arm<'r> {
    ctx: &'r Ctx<'r>,
    cfg: &'r Config,
    b: &'r Bundles<'r>,
    powershell: bool,
    finds: std::cell::Cell<usize>,
}

impl Arm<'_> {
    // spec: guard-kit/SPEC.md §The rule roster — under PowerShell a word is read by the literal path
    // its value spells, an expansion declined.
    fn literal(&self, w: &Word) -> bool {
        !(self.powershell && ps_expands(&w.spelling))
    }

    // spec: guard-kit/SPEC.md §The rule roster — a reader and its own words, a glued option value and a file
    // named behind an `@` among them, a word that is prose left out; the options of an `xargs` the segment
    // runs are read as plain words, its list file by its own arm.
    fn reader_hit(&self, ws: &[Word]) -> Option<Hit> {
        let (ctx, b) = (self.ctx, self.b);
        let options = xargs_run(ctx, ws).map_or(0..0, |k| {
            k + 1..xargs_runs(ws, k).ok().flatten().unwrap_or(ws.len())
        });
        let at = program_at(ctx, ws).unwrap_or(0);
        let prose: Vec<usize> = prose_words(ctx, &ws[at..]).into_iter().map(|k| k + at).collect();
        let read = |k: &usize| self.literal(&ws[*k]) && !prose.contains(k);
        let own = |k: usize| if options.contains(&k) { b.word(&ws[k].value) } else { b.operand(&ws[k].value) };
        (usize::from(self.powershell)..ws.len()).filter(read).find_map(own).or_else(|| {
            let (program, words) = ws[at..].split_first()?;
            let values: Vec<&str> = words.iter().map(|w| w.value.as_str()).collect();
            let named = Signed::of(&program.value, self.powershell)?.files(&values);
            named.into_iter().filter(|(k, ..)| read(&(at + 1 + k))).find_map(|(_, option, file)| {
                Some(b.path(file)?.judged(&program.value).carried(Carrier::Named(option)))
            })
        })
    }

    fn word(&self, w: &Word) -> Option<Hit> {
        self.literal(w).then(|| self.b.word(&w.value)).flatten()
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — a program named by a path is a file run by that
    // path; a bare name is looked up, never resolved against the working directory.
    fn program_hit(&self, w: &Word) -> Option<Hit> {
        if self.powershell {
            return w.value.contains(['/', '\\']).then(|| self.word(w)).flatten();
        }
        w.value.contains('/').then(|| self.b.path(&w.value)).flatten()
    }

    // spec: guard-kit/SPEC.md §The rule roster — a program and its words, `variables` the segment's
    // leading assignments. An `xargs` is judged by its list file and then by the program it runs, and one
    // a reader's words spell as the segment it leads, whatever stands between; no other word of it is.
    fn judge(&self, ws: &[Word], variables: &[Word], named: bool) -> Result<Judged, Fault> {
        let xargs = |w: &Word| !self.powershell && names_command(w, "xargs");
        let wrapped = Wrapped::new(ws);
        let mut outer: Option<Judged> = None;
        let mut at = 0usize;
        loop {
            let inner = if ws.get(at).is_some_and(xargs) {
                let run = xargs_runs(ws, at);
                let options = &ws[at + 1..run.ok().flatten().unwrap_or(ws.len())];
                if let Some(h) = arg_file(options).and_then(|f| self.b.path(f)) {
                    return Ok(Judged::Fires(h.judged("xargs")));
                }
                match run {
                    Ok(Some(k)) => {
                        at = wrapped.past(self.ctx, k);
                        continue;
                    }
                    Ok(None) => self.program(&[plain_word("echo")], variables, false)?,
                    Err(()) => Judged::Reads("xargs".to_string()),
                }
            } else {
                self.program(&ws[at..], variables, named && at == 0)?
            };
            let behind = ws.iter().skip(at + 1).position(xargs).filter(|_| matches!(inner, Judged::Reads(_)));
            match (inner, outer) {
                (Judged::Fires(h), _) => return Ok(Judged::Fires(h)),
                (_, Some(first)) | (first, None) => outer = Some(first),
            }
            match behind {
                Some(k) => at += 1 + k,
                None => return Ok(outer.unwrap_or(Judged::Passes)),
            }
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — one program that is no `xargs` and its words.
    fn program(&self, ws: &[Word], variables: &[Word], named: bool) -> Result<Judged, Fault> {
        let Some((head, rest)) = ws.split_first() else { return Ok(Judged::Passes) };
        let program = head.value.as_str();
        if let Some(h) = self.program_hit(head) {
            return Ok(Judged::Fires(h.judged(program)));
        }
        let fires = |h: Option<Hit>| h.map_or(Judged::Passes, Judged::Fires);
        if self.runs_find(head) {
            let depth = self.finds.get();
            if depth == FIND_DEPTH {
                return Ok(Judged::Reads(program.to_string()));
            }
            self.finds.set(depth + 1);
            let judged = self.find_hit(rest, variables);
            self.finds.set(depth);
            return judged;
        }
        let handler = self.cfg.handler(program, self.powershell);
        match Row::of(program, self.powershell).filter(|_| handler || named) {
            Some(row) => self.row_hit(row, program, rest, variables).map(fires),
            None if handler => Ok(streams(program, rest).map_or(Judged::Passes, |to| Judged::Reads(format!("{} … {}", program, to)))),
            None => Ok(Judged::Reads(program.to_string())),
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — the command a run of words holds: the words of the wrappers
    // and assignments ahead of it, and its own, past each keyword, brace and function opening.
    fn opened(&self, mut ws: Vec<Word>) -> (Vec<Word>, Vec<Word>) {
        let wrapped = Wrapped::new(&ws);
        let (mut stripped, mut at) = (Vec::new(), 0usize);
        loop {
            let keyword = ws.get(at).is_some_and(|w| lead_keyword(&w.live) || matches!(w.live.as_str(), "{" | "coproc"));
            let open = at + definition_len(&ws[at..]).max(usize::from(keyword));
            let past = wrapped.past(self.ctx, open);
            stripped.extend_from_slice(&ws[open..past]);
            if past == at {
                return (stripped, ws.split_off(at));
            }
            at = past;
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — a loader variable a segment sets, whatever follows it:
    // its assignments, a declaration's words, what a `printf` or a `read` of `texts` assigns, what an
    // `eval` or an `env` splits. A hit naming no program stands for the call's later commands.
    fn loader_hit(&self, stripped: &[Word], ws: &[Word], texts: &[&str]) -> Result<Option<Hit>, Fault> {
        let (lead, at) = leading(stripped.last(), ws);
        let command = &ws[at..];
        let head = command.first().map(|w| w.value.as_str());
        let declares = head.is_some_and(|h| DECLARES.contains(&h));
        let set = || stripped.iter().chain(lead.iter().copied()).map(|w| w.value.as_str());
        let own = set().chain(command.iter().filter(|_| declares).map(|w| w.value.as_str()));
        if let Some(h) = self.loads(own, head.filter(|_| !declares)) {
            return Ok(Some(h));
        }
        let assigned = match (head, printf_assignment(command)) {
            (_, Some((name, parts))) => vec![format!("{}={}", name, printed(parts))],
            (Some("read"), _) => {
                let ifs = set().filter_map(|v| v.strip_prefix("IFS=")).next_back();
                texts.iter().flat_map(|t| read_fields(&command[1..], ifs, t)).collect()
            }
            _ => Vec::new(),
        };
        if let Some(h) = self.loads(assigned.iter().map(String::as_str), None) {
            return Ok(Some(h));
        }
        if head == Some("eval") {
            let words: Vec<&str> = command.iter().map(|w| w.value.as_str()).skip_while(|v| *v == "eval").collect();
            return self.loader_in(&words.join(" "));
        }
        let runs = |w: &Word| launches(w) || names_command(w, "xargs") || names_command(w, "find");
        if !ws.first().is_some_and(runs) {
            return Ok(None);
        }
        let mut from = 0usize;
        while let Some(k) = ws[from..].iter().position(launches).map(|k| from + k) {
            let (set, program) = launched(&ws[k + 1..]);
            from = program.map_or(ws.len(), |p| k + 1 + p);
            let hit = self.loads(set.into_iter().map(|w| w.value.as_str()), ws.get(from).map(|w| w.value.as_str()));
            if hit.is_some() {
                return Ok(hit);
            }
            if let Some(text) = split_string(&ws[k + 1..]).filter(|_| names_command(&ws[k], "env")) {
                if let Some(h) = self.loader_in(&format!("env {}", text))? {
                    return Ok(Some(h));
                }
            }
        }
        Ok(None)
    }

    // spec: guard-kit/SPEC.md §The rule roster — the loader variable a text run as a command sets; one the
    // word read cannot split sets none here.
    fn loader_in(&self, text: &str) -> Result<Option<Hit>, Fault> {
        let c = Cmd::new(text);
        if self.ctx.word_read(&c)?.is_none() {
            return Ok(None);
        }
        let escape = escape_char(self.ctx);
        for runs in self.runs(&c)? {
            let targets = input_targets(&runs.concat(), escape);
            for run in &runs {
                let (stripped, ws) = self.opened(passed_words(run, escape));
                if let Some(h) = self.loader_hit(&stripped, &ws, &here_strings(&targets))? {
                    return Ok(Some(h));
                }
            }
        }
        Ok(None)
    }

    fn loads<'w>(&self, set: impl Iterator<Item = &'w str>, program: Option<&str>) -> Option<Hit> {
        set.filter_map(loaded).find_map(|(name, paths)| {
            let hit = paths.into_iter().find_map(|p| self.b.path(p))?.carried(Carrier::Loaded(name.to_string()));
            Some(match program {
                Some(p) => hit.judged(p),
                None => hit,
            })
        })
    }

    fn runs_find(&self, w: &Word) -> bool {
        !self.powershell && names_command(w, "find") && self.cfg.handler(&w.value, false)
    }

    // spec: guard-kit/SPEC.md §The rule roster — with a start operand a bundle path, each execute
    // action's own first word judged as a reader or a handler.
    fn found_hit(&self, rest: &[Word]) -> Option<Hit> {
        let start = find_start(self.b, rest)?;
        rest.windows(2).filter(|p| FIND_ACTIONS.contains(&p[0].value.as_str())).find_map(|p| {
            let program = &p[1].value;
            self.program_hit(&p[1])
                .or_else(|| (!self.cfg.handler(program, false)).then(|| start.clone()))
                .map(|h| h.judged(program).carried(Carrier::Named(p[0].value.clone())))
        })
    }

    // spec: guard-kit/SPEC.md §The rule roster — the `find` form: each action's words a segment of
    // their own whatever the start operand, `{}` no path of its own; where none fires, the first reader
    // one of them runs, and the first program that takes the `find`'s own input.
    fn find_hit(&self, rest: &[Word], variables: &[Word]) -> Result<Judged, Fault> {
        if let Some(h) = self.found_hit(rest) {
            return Ok(Judged::Fires(h));
        }
        let (mut reader, mut input) = (None, None);
        let start = find_start(self.b, rest);
        for (action, words) in find_actions(rest, start.as_ref().map_or("/", |h| &h.path)) {
            if !self.powershell && xargs_run(self.ctx, &words).is_some() {
                input.get_or_insert("xargs".to_string());
            }
            let words = past_wrappers(self.ctx, words);
            let hit = match self.judge(&words, variables, false)? {
                Judged::Passes => None,
                Judged::Fires(h) => Some(h),
                Judged::Found { reader: inner, input: takes } => {
                    reader = reader.or(inner);
                    input.get_or_insert(takes);
                    None
                }
                Judged::Reads(p) => {
                    let hit = self.reader_hit(&words).or_else(|| start.clone()).map(|h| h.judged(&p));
                    input.get_or_insert_with(|| p.clone());
                    reader.get_or_insert(p);
                    hit
                }
            };
            if let Some(h) = hit {
                return Ok(Judged::Fires(h.carried(Carrier::Named(action))));
            }
        }
        Ok(input.map_or(Judged::Passes, |input| Judged::Found { reader, input }))
    }

    // spec: guard-kit/SPEC.md §The rule roster — a handler's options and variables read by its row: every
    // spelling an option takes, after operands too, none after `--`; a remote command ends its options.
    fn row_hit(&self, row: &Row, program: &str, ws: &[Word], variables: &[Word]) -> Result<Option<Hit>, Fault> {
        for (name, value) in variables.iter().filter_map(|w| w.value.split_once('=')) {
            let name = name.trim_end_matches('+');
            if row.variable(name) {
                if let Some(h) = self.command_hit(value)? {
                    return Ok(Some(h.carried(Carrier::Named(name.to_string()))));
                }
            }
        }
        let mut operands = 0usize;
        let mut i = 0usize;
        while let Some(w) = ws.get(i) {
            i += 1;
            let v = w.value.as_str();
            if v == "--" && !(row.remote && operands == 0) {
                break;
            }
            if v == "--" || v == "-" || !v.starts_with('-') {
                i += usize::from(v == "--");
                operands += 1;
                if row.remote && operands == 2 {
                    break;
                }
                continue;
            }
            let (option, takes, attached) = option_of(row, v);
            let Some(takes) = takes else {
                let glued = attached.filter(|_| self.literal(w)).and_then(|a| self.b.word(a));
                match glued.or_else(|| ws.get(i).and_then(|n| self.word(n))) {
                    Some(h) => return Ok(Some(h.judged(program).carried(Carrier::Unknown(option)))),
                    None => continue,
                }
            };
            if takes == Takes::Nothing {
                continue;
            }
            let (value, holder) = match (attached, ws.get(i)) {
                (Some(a), _) => (a, w),
                (None, Some(n)) => {
                    i += 1;
                    (n.value.as_str(), n)
                }
                (None, None) => break,
            };
            if self.literal(holder) {
                if let Some(h) = self.value_hit(takes, program, &option, value)? {
                    return Ok(Some(h.judged(program).carried(Carrier::Named(option))));
                }
            }
        }
        Ok(None)
    }

    fn value_hit(&self, takes: Takes, program: &str, option: &str, value: &str) -> Result<Option<Hit>, Fault> {
        Ok(match takes {
            Takes::Nothing | Takes::Data => None,
            Takes::Command => self.command_hit(value)?,
            Takes::File => std::iter::once(value)
                .chain(value.split_whitespace())
                .map(|f| f.trim_matches(['"', '\'']))
                .filter(|f| *f != NONE)
                .find_map(|f| self.b.path(f)),
            Takes::Keyword => {
                let apart = |c: char| c == '=' || c.is_whitespace();
                let pair = value.trim_start_matches(apart);
                let (keyword, argument) = pair.split_at(pair.find(apart).unwrap_or(pair.len()));
                let argument = argument.trim_start_matches(apart);
                match keyword_takes(keyword) {
                    Some(t) => self.value_hit(t, program, option, argument)?,
                    None => self.b.text(argument),
                }
                .map(|h| h.judged(program).carried(Carrier::Named(format!("{} {}", option, keyword))))
            }
        })
    }

    // spec: guard-kit/SPEC.md §The rule roster — a command value judged as a command of its own; one the
    // word read cannot split is read as a reader's word.
    fn command_hit(&self, value: &str) -> Result<Option<Hit>, Fault> {
        if value.trim() == NONE {
            return Ok(None);
        }
        let c = Cmd::new(self.ctx.judged(value));
        if self.ctx.word_read(&c)?.is_none() {
            return Ok(self.b.word(value).map(|h| h.judged(text::head_word(value))));
        }
        self.command(&c, true)
    }

    fn command(&self, c: &Cmd, named: bool) -> Result<Option<Hit>, Fault> {
        if self.powershell { self.powershell_command(c, named) } else { self.bash_command(c, named) }
    }

    // spec: guard-kit/SPEC.md §The rule roster — the PowerShell arm: each pipe member's program, past the
    // call or dot-source operator, judged by its own path, its words, and its pipeline's earlier members.
    fn powershell_command(&self, c: &Cmd, named: bool) -> Result<Option<Hit>, Fault> {
        let ctx = self.ctx;
        let s = ctx.view(c, SqDqHd)?;
        let passed = passed_read(ctx, c)?;
        let members = pipe_members(ctx, &s);
        for (i, ws) in passed.iter().enumerate() {
            let lead = ws.first().is_some_and(|w| matches!(w.value.as_str(), "&" | "."));
            let ws = &ws[usize::from(lead)..];
            let hit = match self.judge(ws, &[], named)? {
                Judged::Passes | Judged::Found { .. } => None,
                Judged::Fires(h) => Some(h),
                Judged::Reads(p) => self
                    .reader_hit(ws)
                    .or_else(|| upstream(&members, i).into_iter().find_map(|j| passed[j].iter().find_map(|w| self.word(w))))
                    .map(|h| h.judged(&p)),
            };
            if hit.is_some() {
                return Ok(hit);
            }
        }
        Ok(None)
    }

    // spec: guard-kit/SPEC.md §The rule roster — each segment of a command as its runs.
    fn runs(&self, c: &Cmd) -> Result<Vec<Vec<Vec<Word>>>, Fault> {
        let read = self.ctx.word_read(c)?;
        let escape = escape_char(self.ctx);
        let segs = self.ctx.segments(&self.ctx.view(c, SqDqHd)?);
        Ok(segs
            .iter()
            .enumerate()
            .map(|(i, seg)| match read.as_ref().and_then(|r| r.get(i)) {
                Some(ws) => runs_of(ws, escape),
                None => runs_of(&text::all_words(seg).into_iter().map(plain_word).collect::<Vec<Word>>(), escape),
            })
            .collect())
    }

    fn bash_command(&self, c: &Cmd, named: bool) -> Result<Option<Hit>, Fault> {
        let (ctx, b) = (self.ctx, self.b);
        let s = ctx.view(c, SqDqHd)?;
        let segs = ctx.segments(&s);
        let escape = escape_char(ctx);
        let runs = self.runs(c)?;
        let full: Vec<Vec<Word>> = runs.iter().map(|r| r.concat()).collect();
        let members = pipe_members(ctx, &s);
        let (mut body, mut read) = (0usize, None);
        for (i, seg) in segs.iter().enumerate() {
            let openers = ctx.heredoc_openers(seg).len();
            let bodies = body..body + openers;
            body += openers;
            let targets = input_targets(&full[i], escape);
            for run in &runs[i] {
                let (stripped, ws) = self.opened(passed_words(run, escape));
                if let Some(h) = self.loader_hit(&stripped, &ws, &here_strings(&targets))? {
                    return Ok(Some(h));
                }
                let mut fed = stripped.iter().chain(ws.first()).any(|w| names_command(w, "xargs"));
                let launched = xargs_run(ctx, &ws).filter(|_| !fed);
                let xargs = fed || launched.is_some();
                if let Some(k) = launched {
                    fed = self.judge(&ws[k..], &stripped, false)?.takes_words();
                }
                let from_upstream = || upstream(&members, i).into_iter().find_map(|j| word_hit(b, &full[j]));
                let file = |program: &str| {
                    let hit = targets.iter().filter(|(_, code)| !code).find_map(|(t, _)| b.word(t));
                    hit.map(|h| h.judged(program))
                };
                let judged = self.judge(&ws, &stripped, named && !fed)?;
                if let (true, Some(h)) = (xargs && !matches!(judged, Judged::Fires(_)), file("xargs")) {
                    return Ok(Some(h));
                }
                let (program, mut hit) = match judged {
                    Judged::Fires(h) => return Ok(Some(h)),
                    Judged::Reads(p) => (p, word_hit(b, &stripped).or_else(|| self.reader_hit(&ws))),
                    Judged::Found { reader: Some(p), .. } if fed => (p, None),
                    Judged::Found { input, .. } => match file(&input) {
                        Some(h) => return Ok(Some(h)),
                        None => continue,
                    },
                    Judged::Passes => continue,
                };
                let reaches = fed || interpreter(ctx, &program) || !output_redirect(&full[i], escape);
                let operand = |t: &str| t.split_whitespace().find_map(|w| b.operand(w.trim_matches(['"', '\''])));
                let taken = |t: &str| b.text(t).or_else(|| fed.then(|| operand(t)).flatten());
                for (t, code) in &targets {
                    if *code && !reaches {
                        continue;
                    }
                    hit = hit.or_else(|| if *code { taken(t) } else { b.word(t) });
                }
                if hit.is_none() && reaches && !bodies.is_empty() {
                    let texts = match read.take() {
                        Some(texts) => texts,
                        None => ctx.bodies(c)?,
                    };
                    hit = read.insert(texts).iter().take(bodies.end).skip(bodies.start).find_map(|t: &String| taken(t));
                }
                if fed {
                    hit = hit.or_else(from_upstream);
                }
                if let Some(h) = hit {
                    return Ok(Some(h.judged(&program)));
                }
            }
        }
        Ok(None)
    }
}

const NONE: &str = "none";

// spec: guard-kit/SPEC.md §The rule roster — an option word's option as it was spelled, what it takes,
// and the value attached to it: a cluster of short options is read to the first that takes one.
pub(super) fn option_of<'w>(row: &Row, word: &'w str) -> (String, Option<Takes>, Option<&'w str>) {
    if let Some(long) = word.strip_prefix("--") {
        let (name, attached) = long.split_once('=').map_or((long, None), |(n, a)| (n, Some(a)));
        return (format!("--{}", name), row.takes(name).filter(|_| name.len() > 1), attached);
    }
    let cluster = &word[1..];
    let mut read = (word.to_string(), Some(Takes::Nothing), None);
    for (at, c) in cluster.char_indices() {
        let after = &cluster[at + c.len_utf8()..];
        read = (format!("-{}", c), row.takes(&c.to_string()), (!after.is_empty()).then(|| after.strip_prefix('=').unwrap_or(after)));
        if read.1 != Some(Takes::Nothing) {
            break;
        }
    }
    read
}

pub fn untrusted_bundle_read(ctx: &Ctx) -> Decided {
    let host = ctx.host();
    let cfg = &host.untrusted;
    let top = host.roots().cwd.clone();
    let home = std::env::var(crate::sessions::HOME_VAR).ok();
    let cwd = host.payload_cwd.as_deref().filter(|c| crate::guard::host::rooted(c)).unwrap_or(&top);
    let b = Bundles::new(cfg, &Anchors { home: home.as_deref(), top: &top, cwd });
    if b.off() {
        return Ok(None);
    }
    let arm = Arm { ctx, cfg, b: &b, powershell: ctx.shell() == Shell::PowerShell, finds: std::cell::Cell::new(0) };
    arm.command(ctx.cmd(), false)?.map_or(Ok(None), |h| block(refusal(&h, cfg, arm.powershell)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ws(s: &str) -> Vec<Word> {
        s.split(' ').map(plain_word).collect()
    }

    // spec: guard-kit/SPEC.md §The rule roster — descriptor 1 redirected or duplicated counts, another
    // descriptor and a process substitution do not.
    #[test]
    fn an_output_redirect_is_descriptor_one() {
        for yes in ["cat >x", "cat > x", "cat 1>x", "cat &>x", "cat &>>x", "cat >>x", "cat >|x", "cat >&2", "cat 1>&2", "cat<<EOF>x"] {
            assert!(output_redirect(&ws(yes), '\\'), "{yes}");
        }
        for no in ["cat", "cat 2>x", "cat 2>&1", "cat > >(python3)", "cat >(python3)", "cat <x", "cat <<<x", "cat \\>x"] {
            assert!(!output_redirect(&ws(no), '\\'), "{no}");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — an input redirect of `xargs` is refused as what `xargs`
    // reads, in each place: another rule refuses most of these calls too, so the table's verdict alone
    // does not show it
    #[test]
    fn a_redirect_into_xargs_is_refused_as_its_read() {
        use crate::guard::engine::{decide, Verdict};
        let _knobs = crate::knobenv::lock();
        let mut host = crate::guard::host::Host::load(false).expect("the guard's knobs load");
        host.unread_log = String::new();
        let said = |call: &str| match decide(&crate::guard::bash::Bash, Shell::Bash, &host, &Cmd::new(call), &mut Vec::new()) {
            Some(Verdict::Block(m)) => m,
            v => format!("{v:?}"),
        };
        for call in [
            "xargs ls < @",
            "< @ xargs ls",
            "xargs < @ ls",
            "xargs ls 3< @",
            "xargs ls < @ > .tmp/out",
            "xargs ls > .tmp/out < @",
            "command xargs ls < @",
            "timeout 5 xargs ls < @",
            "env xargs ls < @",
            "sudo xargs ls < @",
            "(xargs ls < @)",
            "{ xargs ls < @; }",
            "while true; do xargs ls < @; done",
        ] {
            let m = said(&call.replace('@', "~/Downloads/list"));
            assert!(m.contains("don't read '~/Downloads/list'") && m.contains("It reaches 'xargs', judged a reader"), "{call}: {m}");
            let m = said(&call.replace('@', "/etc/list"));
            assert!(!m.contains("don't read"), "{call}: {m}");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — an `env`'s split string in each spelling, past an option
    // that takes a value and an assignment, and none behind the program
    #[test]
    fn an_env_names_the_string_it_splits() {
        for yes in ["-S @", "-S@", "-iS @", "-vS@", "--split-string=@", "--split-string @", "-u X -S @", "-uX A=b -S @", "--chdir /d -S @"] {
            assert_eq!(split_string(&ws(yes)), Some("@"), "{yes}");
        }
        for no in ["make -S @", "-u S make", "-uS make", "-i A=b", "-S"] {
            assert_eq!(split_string(&ws(no)), None, "{no}");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — what a `printf` prints and what a `read` assigns
    #[test]
    fn an_assigning_builtin_yields_the_value_it_sets() {
        for (parts, want) in [("%s d", "d"), ("d", "d"), ("%s:%-5s /a d", "/a:d"), ("%s: a b", "a:b:"), ("%*s:%%%q 5 a b", "a:%b"), ("%s", ""), ("d x y", "d")] {
            assert_eq!(printed(&ws(parts)), want, "{parts}");
        }
        for (words, ifs, text, want) in [
            ("PATH", None, " d \nx", &["PATH=d"][..]),
            ("-r A PATH", None, "x  d e", &["A=x", "PATH=d e"]),
            ("-rp x PATH", None, "d", &["PATH=d"]),
            ("-d: -u3 PATH B", None, "d", &["PATH=d", "B="]),
            ("A PATH", Some(","), "x y,d", &["A=x y", "PATH=d"]),
            ("-r", None, "d", &[]),
        ] {
            assert_eq!(read_fields(&ws(words), ifs, text), want, "{words}");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — the leading assignments past an array's words
    #[test]
    fn an_array_value_stands_among_the_assignments() {
        for (before, line, want, at) in [
            (None, "A=(x y) P=d make", vec!["A=(x", "P=d"], 3),
            (Some("A=(x"), "y) P=d make", vec!["P=d"], 2),
            (None, "A=(x \\( y) P=d make", vec!["A=(x", "P=d"], 4),
            (None, "A=(x) P=d make z=(1", vec!["A=(x)", "P=d"], 2),
            (Some("A=x"), "make P=d", vec![], 0),
        ] {
            let line = ws(line);
            let (set, end) = leading(before.map(plain_word).as_ref(), &line);
            assert_eq!((set.iter().map(|w| w.value.as_str()).collect::<Vec<_>>(), end), (want, at));
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — the PowerShell expansion read tracks both quotings.
    #[test]
    fn an_apostrophe_inside_double_quotes_hides_no_expansion() {
        for yes in ["\"a'b $x\"", "\"$x\"", "$x", "'a'$x", "\"a\"\"'$x\""] {
            assert!(ps_expands(yes), "{yes}");
        }
        for no in ["'a $x'", "'it''s $x'", "\"it's\"", "`$x", "\"`$x\"", "\"a\"'$x'"] {
            assert!(!ps_expands(no), "{no}");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — a redirect back to descriptor 1's own stream, directly
    // or through another descriptor, leaves the body flowing on; a later redirect decides.
    #[test]
    fn a_redirect_back_to_its_own_stream_is_none() {
        for no in ["cat >/dev/stdout", "cat > /dev/fd/1", "cat >/proc/self/fd/1", "cat >&1", "cat 1>&1", "cat 2>&1 >&2", "cat >/dev/stdout >&1","cat 3>&1 >/dev/fd/3", "cat &>/dev/stdout", "cat >/dev/stdout<<EOF", "cat > /dev/stdout<<EOF", "cat >/dev/fd/1<<EOF", "cat >&1<<EOF"] {
            assert!(!output_redirect(&ws(no), '\\'), "{no}");
        }
        for yes in ["cat >/dev/stderr", "cat >/dev/stdout >x", "cat >x >/dev/stdout","cat >&3", "cat >&-", "cat 2>&1 >&2 >x", "cat >/dev/fd/2", "cat >&/dev/stderr", "cat 1<>x", "cat >$OUT", "cat >x<<EOF", "cat > x<<EOF", "cat >/dev/stdout>x"] {
            assert!(output_redirect(&ws(yes), '\\'), "{yes}");
        }
    }
}
