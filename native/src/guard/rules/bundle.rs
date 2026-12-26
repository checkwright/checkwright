// spec: guard-kit/SPEC.md §The rule roster — rule `untrusted_bundle_read`: a bundle path reaching a
// program that may interpret its bytes, in its words, code text or input, through `find -exec` or
// `xargs`, in a handler's option or variable that names a program, or in a loader variable ahead of any.
use super::liveness::{assigns, definition_len};
use super::{block, escape_char, lead_keyword, names_command, passed_read, passed_words, past_wrappers, pipe_members, plain_word};
use crate::guard::engine::{Cmd, Ctx, Decided, Fault, Shell};
use crate::guard::prior_art::Anchors;
use crate::guard::reader::{View::SqDqHd, Word};
use crate::guard::text;
use crate::guard::untrusted::{keyword_takes, loaded, message, Bundles, Carrier, Config, Hit, Row, Takes};

const FIND_ACTIONS: [&str; 4] = ["-exec", "-execdir", "-ok", "-okdir"];

// spec: guard-kit/SPEC.md §The rule roster — the builtins whose words set a variable of the shell itself.
const DECLARES: [&str; 5] = ["export", "declare", "typeset", "readonly", "local"];

// spec: guard-kit/SPEC.md §The rule roster — the launchers: each takes assignments ahead of the command
// it runs, past options of which these take a value of their own.
const LAUNCHERS: [&str; 4] = ["env", "sudo", "doas", "exec"];
const LAUNCHER_VALUES: &str = "uCghpTrtDRUac";
const LAUNCHER_LONG_VALUES: &str = " unset chdir user group host prompt close-from command-timeout role type chroot other-user ";

fn launches(w: &Word) -> bool {
    LAUNCHERS.iter().any(|l| names_command(w, l))
}

// spec: guard-kit/SPEC.md §The rule roster — the words a launcher holds behind it: its assignments, and
// the program they stand ahead of.
fn launched(ws: &[Word]) -> (Vec<&Word>, Option<&Word>) {
    let mut set = Vec::new();
    let mut valued = false;
    for w in ws {
        let v = w.value.as_str();
        if assigns(v) {
            set.push(w);
        } else if let Some(long) = v.strip_prefix("--") {
            valued = !long.is_empty() && LAUNCHER_LONG_VALUES.contains(&format!(" {} ", long));
            continue;
        } else if v.starts_with('-') {
            valued = v.ends_with(|c| LAUNCHER_VALUES.contains(c));
            continue;
        } else if !valued {
            return (set, Some(w));
        }
        valued = false;
    }
    (set, None)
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
// a hit fires, a reader's words are the caller's to judge, and a `find` whose action runs a reader is
// judged by what feeds it.
enum Judged {
    Passes,
    Fires(Hit),
    Reads(String),
    Found(String),
}

fn word_hit(b: &Bundles, ws: &[Word]) -> Option<Hit> {
    ws.iter().find_map(|w| b.word(&w.value))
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

// spec: guard-kit/SPEC.md §The rule roster — the program `xargs` runs and its words: the option walk's
// command word on, `echo` for a bare `xargs`, and none where the walk meets an option it does not know.
fn xargs_words(rest: &[Word]) -> Option<Vec<Word>> {
    let seg: Vec<String> = std::iter::once("xargs".to_string())
        .chain(rest.iter().map(|w| if w.value.is_empty() { "\x01".to_string() } else { w.value.replace([' ', '\t', '\n'], "\x01") }))
        .collect();
    match super::xargs_command_index(&seg.join(" ")) {
        Ok(Some(i)) => Some(rest[i - 1..].to_vec()),
        Ok(None) => Some(vec![plain_word("echo")]),
        Err(()) => None,
    }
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
}

impl Arm<'_> {
    // spec: guard-kit/SPEC.md §The rule roster — under PowerShell a word is read by the literal path
    // its value spells, an expansion declined.
    fn literal(&self, w: &Word) -> bool {
        !(self.powershell && ps_expands(&w.spelling))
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
    // leading assignments.
    fn judge(&self, ws: &[Word], variables: &[Word], named: bool) -> Result<Judged, Fault> {
        let Some((head, rest)) = ws.split_first() else { return Ok(Judged::Passes) };
        if !self.powershell && names_command(head, "xargs") {
            let run = xargs_words(rest);
            let options = &rest[..rest.len().saturating_sub(run.as_ref().map_or(0, Vec::len))];
            let list = arg_file(options).and_then(|f| self.b.path(f));
            let judged = match run {
                Some(run) => self.judge(&past_wrappers(self.ctx, run), variables, false)?,
                None => Judged::Reads("xargs".to_string()),
            };
            return Ok(match (judged, list) {
                (Judged::Found(p) | Judged::Reads(p), Some(h)) => Judged::Fires(h.judged(&p)),
                (judged, _) => judged,
            });
        }
        let program = head.value.as_str();
        if let Some(h) = self.program_hit(head) {
            return Ok(Judged::Fires(h.judged(program)));
        }
        let fires = |h: Option<Hit>| h.map_or(Judged::Passes, Judged::Fires);
        if self.runs_find(head) {
            return self.find_hit(rest, variables);
        }
        let handler = self.cfg.handler(program, self.powershell);
        match Row::of(program, self.powershell).filter(|_| handler || named) {
            Some(row) => self.row_hit(row, program, rest, variables).map(fires),
            None if handler => Ok(Judged::Passes),
            None => Ok(match self.inner_xargs(rest, variables)? {
                Some(Judged::Fires(h)) => Judged::Fires(h),
                _ => Judged::Reads(program.to_string()),
            }),
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — an `xargs` a reader's words spell, judged as the segment it
    // leads, whatever stands between: the first one, which reads any behind it.
    fn inner_xargs(&self, rest: &[Word], variables: &[Word]) -> Result<Option<Judged>, Fault> {
        let at = rest.iter().position(|w| names_command(w, "xargs")).filter(|_| !self.powershell);
        at.map(|k| self.judge(&rest[k..], variables, false)).transpose()
    }

    // spec: guard-kit/SPEC.md §The rule roster — the command a run of words holds: the words of the wrappers
    // and assignments ahead of it, and its own, past each keyword, brace and function opening.
    fn opened(&self, passed: Vec<Word>) -> (Vec<Word>, Vec<Word>) {
        let (mut stripped, mut ws) = (Vec::new(), passed);
        loop {
            let keyword = ws.first().is_some_and(|w| lead_keyword(&w.live) || matches!(w.live.as_str(), "{" | "coproc"));
            let open = definition_len(&ws).max(usize::from(keyword));
            ws.drain(..open);
            let gone = ws.len() - past_wrappers(self.ctx, ws.clone()).len();
            stripped.extend(ws.drain(..gone));
            if open + gone == 0 {
                return (stripped, ws);
            }
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — a loader variable a segment sets, whatever follows it:
    // the words the harness view strips, the assignments it leaves, and a declaration builtin's words. A
    // hit with no program is one that stands for the call's later commands.
    fn loader_hit(&self, stripped: &[Word], ws: &[Word]) -> Option<Hit> {
        let left = ws.iter().take_while(|w| assigns(&w.value)).count();
        let declares = ws.get(left).is_some_and(|w| DECLARES.contains(&w.value.as_str()));
        let program = ws.get(left).filter(|_| !declares).map(|w| w.value.as_str());
        let set = if declares { ws } else { &ws[..left] };
        let runs = |w: &Word| launches(w) || names_command(w, "xargs") || names_command(w, "find");
        let launchers = if ws.first().is_some_and(runs) { ws } else { &[] };
        let behind = launchers.iter().enumerate().filter(|(_, w)| launches(w)).map(|(k, _)| launched(&ws[k + 1..]));
        self.loads(stripped.iter().chain(set), program)
            .or_else(|| behind.into_iter().find_map(|(set, program)| self.loads(set.into_iter(), program.map(|w| w.value.as_str()))))
    }

    fn loads<'w>(&self, set: impl Iterator<Item = &'w Word>, program: Option<&str>) -> Option<Hit> {
        set.filter_map(|w| loaded(&w.value)).find_map(|(name, paths)| {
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
    // one of them runs.
    fn find_hit(&self, rest: &[Word], variables: &[Word]) -> Result<Judged, Fault> {
        if let Some(h) = self.found_hit(rest) {
            return Ok(Judged::Fires(h));
        }
        let mut reader = None;
        let start = find_start(self.b, rest);
        for (action, words) in find_actions(rest, start.as_ref().map_or("/", |h| &h.path)) {
            let words = past_wrappers(self.ctx, words);
            let hit = match self.judge(&words, variables, false)? {
                Judged::Passes => None,
                Judged::Fires(h) => Some(h),
                Judged::Found(p) => {
                    reader.get_or_insert(p);
                    None
                }
                Judged::Reads(p) => {
                    let hit = word_hit(self.b, &words).or_else(|| start.clone()).map(|h| h.judged(&p));
                    reader.get_or_insert(p);
                    hit
                }
            };
            if let Some(h) = hit {
                return Ok(Judged::Fires(h.carried(Carrier::Named(action))));
            }
        }
        Ok(reader.map_or(Judged::Passes, Judged::Found))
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
        let c = Cmd::new(value);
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
                Judged::Passes | Judged::Found(_) => None,
                Judged::Fires(h) => Some(h),
                Judged::Reads(p) => ws[1..]
                    .iter()
                    .find_map(|w| self.word(w))
                    .or_else(|| upstream(&members, i).into_iter().find_map(|j| passed[j].iter().find_map(|w| self.word(w))))
                    .map(|h| h.judged(&p)),
            };
            if hit.is_some() {
                return Ok(hit);
            }
        }
        Ok(None)
    }

    fn bash_command(&self, c: &Cmd, named: bool) -> Result<Option<Hit>, Fault> {
        let (ctx, b) = (self.ctx, self.b);
        let s = ctx.view(c, SqDqHd)?;
        let segs = ctx.segments(&s);
        let read = ctx.word_read(c)?;
        let escape = escape_char(ctx);
        let runs: Vec<Vec<Vec<Word>>> = segs
            .iter()
            .enumerate()
            .map(|(i, seg)| match read.as_ref().and_then(|r| r.get(i)) {
                Some(ws) => runs_of(ws, escape),
                None => runs_of(&text::all_words(seg).into_iter().map(plain_word).collect::<Vec<Word>>(), escape),
            })
            .collect();
        let full: Vec<Vec<Word>> = runs.iter().map(|r| r.concat()).collect();
        let members = pipe_members(ctx, &s);
        let mut body = 0usize;
        for (i, seg) in segs.iter().enumerate() {
            let openers = ctx.heredoc_openers(seg).len();
            let bodies = body..body + openers;
            body += openers;
            for run in &runs[i] {
                let (stripped, ws) = self.opened(passed_words(run, escape));
                if let Some(h) = self.loader_hit(&stripped, &ws) {
                    return Ok(Some(h));
                }
                let mut fed = stripped.iter().chain(ws.first()).any(|w| names_command(w, "xargs"));
                if ws.first().is_some_and(launches) {
                    fed = fed || matches!(self.inner_xargs(&ws[1..], &stripped)?, Some(Judged::Reads(_) | Judged::Found(_)));
                }
                let from_upstream = || upstream(&members, i).into_iter().find_map(|j| word_hit(b, &full[j]));
                let (program, mut hit) = match self.judge(&ws, &stripped, named && !fed)? {
                    Judged::Found(p) if fed => (p, None),
                    Judged::Passes | Judged::Found(_) => continue,
                    Judged::Fires(h) => return Ok(Some(h)),
                    Judged::Reads(p) => (p, word_hit(b, &stripped).or_else(|| word_hit(b, &ws))),
                };
                let reaches = fed || interpreter(ctx, &program) || !output_redirect(&full[i], escape);
                for (t, code) in input_targets(&full[i], escape) {
                    if code && !reaches {
                        continue;
                    }
                    hit = hit.or_else(|| if code { b.text(&t) } else { b.word(&t) });
                }
                for k in bodies.clone() {
                    if hit.is_none() && reaches {
                        hit = b.text(&ctx.body(c, k + 1)?);
                    }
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
    let arm = Arm { ctx, cfg, b: &b, powershell: ctx.shell() == Shell::PowerShell };
    arm.command(ctx.cmd(), false)?.map_or(Ok(None), |h| block(message(&h, cfg)))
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
