// spec: guard-kit/SPEC.md §The rule roster — rule `untrusted_bundle_read`: a bundle path reaching a
// program that may interpret its bytes, on the command line, in code text, through an input redirect,
// or through `find -exec` and `xargs`.
use super::{command_read, escape_char, names_command, passed_words, pipe_members, plain_word};
use crate::guard::engine::{Ctx, Decided, Verdict};
use crate::guard::prior_art::Anchors;
use crate::guard::reader::{View::SqDqHd, Word};
use crate::guard::text;
use crate::guard::untrusted::{message, Bundles, Config, Hit};
use crate::walk;

const FIND_ACTIONS: [&str; 4] = ["-exec", "-execdir", "-ok", "-okdir"];

// spec: guard-kit/SPEC.md §Untrusted downloads — a program named by a path is a file run by that
// path; a bare name is looked up, never resolved against the working directory.
fn reader(cfg: &Config, b: &Bundles, program: &str) -> Option<Option<Hit>> {
    if program.contains('/') {
        if let Some(h) = b.path(program) {
            return Some(Some(h));
        }
    }
    (!cfg.handler(program)).then_some(None)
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

pub fn untrusted_bundle_read(ctx: &Ctx) -> Decided {
    let host = ctx.host();
    let cfg = &host.untrusted;
    let top = host.roots().cwd.clone();
    let home = std::env::var(crate::sessions::HOME_VAR).ok();
    let cwd = host.payload_cwd.as_deref().filter(|c| walk::path_root(c).is_some()).unwrap_or(&top);
    let b = Bundles::new(cfg, &Anchors { home: home.as_deref(), top: &top, cwd });
    if b.off() {
        return Ok(None);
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
        let hit = match program {
            Some(p) if names_find(&p) && cfg.handler(&p) => find_hit(cfg, &b, rest),
            p => match p.map_or(Some(None), |p| reader(cfg, &b, &p)) {
                None => None,
                Some(Some(h)) => Some(h),
                Some(None) => {
                    let mut hit = word_hit(&b, &passed);
                    for (t, code) in input_targets(&full[i], escape) {
                        hit = hit.or_else(|| if code { b.text(&t) } else { b.word(&t) });
                    }
                    for k in first_body..first_body + openers {
                        if hit.is_none() {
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
            return Ok(Some(Verdict::Block(message(&h))));
        }
    }
    Ok(None)
}
