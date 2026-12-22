// spec: guard-kit/SPEC.md §The rule roster — rule `untrusted_bundle_read`: a bundle path reaching a
// program that may interpret its bytes, on the command line, in code text, through an input redirect,
// or through `find -exec` and `xargs`.
use super::{block, command_read, escape_char, names_command, passed_words, pipe_members, plain_word};
use crate::guard::engine::{Ctx, Decided, Shell};
use crate::guard::prior_art::Anchors;
use crate::guard::reader::{View::SqDqHd, Word};
use crate::guard::text;
use crate::guard::untrusted::{message, Bundles, Config, Hit};

const FIND_ACTIONS: [&str; 4] = ["-exec", "-execdir", "-ok", "-okdir"];

// spec: guard-kit/SPEC.md §Untrusted downloads — a program named by a path is a file run by that
// path; a bare name is looked up, never resolved against the working directory.
fn reader(cfg: &Config, b: &Bundles, program: &str) -> Option<Option<Hit>> {
    if program.contains('/') {
        if let Some(h) = b.path(program) {
            return Some(Some(h));
        }
    }
    (!cfg.handler(program, false)).then_some(None)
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

// spec: guard-kit/SPEC.md §The rule roster — the `find` form: with a start operand a bundle path,
// each execute action's program judged as a reader or a handler.
fn find_hit(cfg: &Config, b: &Bundles, rest: &[Word]) -> Option<Hit> {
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
    let start = if starts.is_empty() { b.path(".") } else { starts.iter().find_map(|s| b.path(s)) }?;
    rest.windows(2)
        .filter(|p| FIND_ACTIONS.contains(&p[0].value.as_str()))
        .find_map(|p| reader(cfg, b, &p[1].value).map(|own| own.unwrap_or_else(|| start.clone())))
}

// spec: guard-kit/SPEC.md §The rule roster — the program `xargs` runs: the option walk's command
// word, `echo` for a bare `xargs`, and a reader where the walk meets an option it does not know.
fn xargs_program(rest: &[Word]) -> Option<String> {
    let seg: Vec<String> = std::iter::once("xargs".to_string())
        .chain(rest.iter().map(|w| if w.value.is_empty() { "\x01".to_string() } else { w.value.replace([' ', '\t', '\n'], "\x01") }))
        .collect();
    match super::xargs_command_index(&seg.join(" ")) {
        Ok(Some(i)) => rest.get(i - 1).map(|w| w.value.clone()),
        Ok(None) => Some("echo".to_string()),
        Err(()) => None,
    }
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

fn names_find(program: &str) -> bool {
    program.rsplit('/').next() == Some("find")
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

// spec: guard-kit/SPEC.md §The rule roster — under PowerShell a word is read by the literal path
// its value spells, an expansion declined.
fn ps_word_hit(b: &Bundles, w: &Word) -> Option<Hit> {
    (!ps_expands(&w.spelling)).then(|| b.word(&w.value)).flatten()
}

// spec: guard-kit/SPEC.md §The rule roster — the PowerShell arm: each pipe member's program, past the
// call or dot-source operator, judged by its own path, its words, and its pipeline's earlier members.
fn powershell_read(ctx: &Ctx, cfg: &Config, b: &Bundles) -> Result<Option<Hit>, crate::guard::engine::Fault> {
    let c = ctx.cmd();
    let s = ctx.view(c, SqDqHd)?;
    let segs = ctx.segments(&s);
    let read = ctx.word_read(c)?;
    let passed: Vec<Vec<Word>> = segs
        .iter()
        .enumerate()
        .map(|(i, seg)| match read.as_ref().and_then(|r| r.get(i)) {
            Some(ws) => passed_words(ws, '`'),
            None => passed_words(&text::all_words(seg).into_iter().map(plain_word).collect::<Vec<Word>>(), '`'),
        })
        .collect();
    let members = pipe_members(ctx, &s);
    for (i, ws) in passed.iter().enumerate() {
        let lead = ws.first().is_some_and(|w| matches!(w.value.as_str(), "&" | "."));
        let Some((program, rest)) = ws[usize::from(lead)..].split_first() else { continue };
        let pathed = program.value.contains(['/', '\\']);
        if let Some(h) = pathed.then(|| ps_word_hit(b, program)).flatten() {
            return Ok(Some(h));
        }
        if cfg.handler(&program.value, true) {
            continue;
        }
        let hit = rest
            .iter()
            .find_map(|w| ps_word_hit(b, w))
            .or_else(|| upstream(&members, i).into_iter().find_map(|j| passed[j].iter().find_map(|w| ps_word_hit(b, w))));
        if hit.is_some() {
            return Ok(hit);
        }
    }
    Ok(None)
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
    if ctx.shell() == Shell::PowerShell {
        return powershell_read(ctx, cfg, &b)?.map_or(Ok(None), |h| block(message(&h, cfg)));
    }
    let c = ctx.cmd();
    let s = ctx.view(c, SqDqHd)?;
    let segs = ctx.segments(&s);
    let read = ctx.word_read(c)?;
    let escape = escape_char(ctx);
    let full: Vec<Vec<Word>> = segs
        .iter()
        .enumerate()
        .map(|(i, seg)| match read.as_ref().and_then(|r| r.get(i)) {
            Some(ws) => ws.clone(),
            None => text::all_words(seg).into_iter().map(plain_word).collect(),
        })
        .collect();
    let commands = command_read(ctx, c)?;
    let members = pipe_members(ctx, &s);
    let mut body = 0usize;
    for (i, seg) in segs.iter().enumerate() {
        let openers = ctx.heredoc_openers(seg).len();
        let first_body = body + 1;
        body += openers;
        let Some((head, rest)) = commands.get(i).and_then(|ws| ws.split_first()) else { continue };
        let passed = passed_words(&full[i], escape);
        let stripped = &passed[..passed.len().saturating_sub(rest.len() + 1)];
        let led = names_command(head, "xargs");
        let program = if led { xargs_program(rest) } else { Some(head.value.clone()) };
        let fed = led || stripped.iter().any(|w| names_command(w, "xargs"));
        let reaches = fed
            || program.as_deref().is_some_and(|p| interpreter(ctx, p))
            || !output_redirect(&full[i], escape);
        let hit = match program {
            Some(p) if names_find(&p) && cfg.handler(&p, false) => find_hit(cfg, &b, rest),
            p => match p.map_or(Some(None), |p| reader(cfg, &b, &p)) {
                None => None,
                Some(Some(h)) => Some(h),
                Some(None) => {
                    let mut hit = word_hit(&b, &passed);
                    for (t, code) in input_targets(&full[i], escape) {
                        if code && !reaches {
                            continue;
                        }
                        hit = hit.or_else(|| if code { b.text(&t) } else { b.word(&t) });
                    }
                    for k in first_body..first_body + openers {
                        if hit.is_none() && reaches {
                            hit = b.text(&ctx.body(c, k)?);
                        }
                    }
                    if fed {
                        hit = hit.or_else(|| upstream(&members, i).into_iter().find_map(|j| word_hit(&b, &full[j])));
                    }
                    hit
                }
            },
        };
        if let Some(h) = hit {
            return block(message(&h, cfg));
        }
    }
    Ok(None)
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
