// spec: guard-kit/SPEC.md §The generic ruleset — the grants and the rules sharing their tests: an
// allow is given only where every clause of its test holds, and every other failure declines.
use super::reach::{interpreter_reach, refused, rm_tracked_reach};
use super::{
    allow, assigning_printf, block, command_read, escape_char, has_substitution, inert_value, is_banner, is_bare_allow, is_ro_segment, is_ro_xargs,
    held_values, lead_keyword, literal_call, live_dollar, noclobber, nulled_by_value, on_ro_roster, granted_read, past_keywords, past_wrappers, passed_words, pipe_members, plain_word, redirect_targets, redirect_values,
    ro_forms_clear, valued_targets, ro_forms_clear_except, ro_forms_kit, segment_core,
    shell_backgrounds, strip_redirect_op, unheredoc, unread, unredirected_words, xargs_command_index,
};
use crate::guard::allow_match;
use crate::guard::engine::{Cmd, Ctx, Decided, Fault};
use crate::guard::host::{self, Host, Ignore};
use crate::guard::reader::View::{Hdq, SqDqHd, SqHdq};
use crate::guard::reader::{Word, HD_MARK};
use crate::guard::text::{self, grep_q, head_word, trim, trim_start, unsentinel, words};

pub fn truncate_scratch(ctx: &Ctx) -> Decided {
    let cmd = ctx.view(ctx.cmd(), SqDqHd)?;
    if noclobber(&cmd) {
        return Ok(None);
    }
    if !text::matches(
        "^[[:blank:]]*:([[:blank:]]+[0-9]*>[>&]?[[:blank:]]*[^[:blank:]\n&|;<>]+)+[[:blank:]]*$",
        &cmd,
    ) {
        return Ok(None);
    }
    let mut all_ignored = true;
    for m in ctx.redirect_pairs(&cmd) {
        let tgt = strip_redirect_op(&m);
        if tgt.is_empty() {
            continue;
        }
        if tgt.starts_with('&') || grantable(ctx.host(), tgt).is_err() || through_link(ctx.host(), tgt) {
            all_ignored = false;
            break;
        }
    }
    if refused(ctx, ctx.cmd())? {
        return Ok(None);
    }
    if all_ignored {
        return allow("truncate gitignored scratch (shell-guard auto-allow)");
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `emitter_write`'s clause (d), read by it and by
// rule `append_scratch`: the substitution declines run on the `hdq` view, since a quoted-delimiter
// heredoc body cannot substitute while every other region can.
fn emitter_unmodelled(ctx: &Ctx, c: &Cmd) -> Result<bool, Fault> {
    let live = ctx.view(c, Hdq)?;
    Ok(grep_q(r"\$\(|<\(|>\(", &live) || live.contains('`'))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the single-statement test: a statement's pipe members,
// `members` of them, plus exactly the residue their own openers produce.
fn only_heredoc_residue(ctx: &Ctx, s: &str, members: usize) -> bool {
    let segs = ctx.segments(s);
    let Some(own) = segs.get(..members).filter(|own| !own.is_empty()) else { return false };
    let at = |i: usize| segs.get(i).map_or("", |s| trim_start(s));
    let mut i = members;
    for t in own.iter().flat_map(|seg| ctx.heredoc_terms(seg)) {
        let mut seg = at(i);
        if seg == HD_MARK {
            i += 1;
            seg = at(i);
        }
        if seg != t {
            return false;
        }
        i += 1;
    }
    i == segs.len()
}

// spec: guard-kit/SPEC.md §The generic ruleset — one emitter's targets by value: each that is no inert
// target, `None` where the command is no emitter or writes no file, `Err` naming a target the read
// cannot test (§The unread posture).
fn emitter_targets(ctx: &Ctx, lead: &str, targets: &[String]) -> Result<Option<Vec<String>>, String> {
    if !ctx.host().append_bins.iter().any(|b| b == lead) {
        return Ok(None);
    }
    let mut out = Vec::new();
    for tgt in targets {
        if inert_value(tgt) {
            continue;
        }
        if tgt.contains(['"', '\'']) {
            return Err(format!("the redirect target '{}', which carries a quote", tgt));
        }
        out.push(tgt.to_string());
    }
    Ok((!out.is_empty()).then_some(out))
}

// spec: guard-kit/SPEC.md §The generic ruleset — each statement's redirect-pair targets, an fd-dup
// dropped, every other target replaced in order by the call's value for it where the word read
// answers and pairs one for one; the skeleton's own where it does not.
fn statement_targets(ctx: &Ctx, stmts: &[String]) -> Result<Vec<Vec<String>>, Fault> {
    let each: Vec<Vec<String>> = stmts
        .iter()
        .map(|s| {
            ctx.redirect_pairs(s)
                .iter()
                .filter(|p| !p.is_empty())
                .map(|p| strip_redirect_op(p).to_string())
                .filter(|t| !t.starts_with('&'))
                .collect()
        })
        .collect();
    let files = each.iter().flatten().count();
    let read = ctx.word_read(ctx.cmd())?;
    let Some(values) = read.and_then(|r| redirect_values(&r, escape_char(ctx))).filter(|v| v.len() == files) else { return Ok(each) };
    let mut values = values.into_iter();
    Ok(each.into_iter().map(|ts| ts.into_iter().map(|t| values.next().unwrap_or(t)).collect()).collect())
}

// spec: guard-kit/SPEC.md §The generic ruleset — a statement's own line, ahead of its heredoc residue.
fn own_line(s: &str) -> &str {
    s.split('\n').next().unwrap_or("")
}

// spec: guard-kit/SPEC.md §The generic ruleset — a statement's lead word as the skeleton spells it.
fn statement_lead(s: &str) -> &str {
    head_word(trim_start(own_line(s)))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `emitter_write`'s lead by value: the dequoted
// command's first word past the matcher-stripped wrappers, cut at a redirect, escapes removed.
fn valued_lead(ctx: &Ctx, d: &str) -> String {
    let line = d.replace('\\', "");
    let word = head_word(ctx.harness_view(trim_start(&line)));
    unsentinel(&word[..word.find(['>', '<']).unwrap_or(word.len())])
}

pub fn append_scratch(ctx: &Ctx) -> Decided {
    if emitter_unmodelled(ctx, ctx.cmd())? {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    if noclobber(&s) {
        return Ok(None);
    }
    if shell_backgrounds(&s) || !only_heredoc_residue(ctx, &s, 1) {
        return Ok(None);
    }
    let valued = statement_targets(ctx, std::slice::from_ref(&s))?.concat();
    let Ok(Some(targets)) = emitter_targets(ctx, statement_lead(&s), &valued) else { return Ok(None) };
    if !targets.iter().all(|t| grantable(ctx.host(), t).is_ok() && !through_link(ctx.host(), t)) {
        return Ok(None);
    }
    if refused(ctx, ctx.cmd())? {
        return Ok(None);
    }
    allow("write to gitignored scratch (shell-guard auto-allow)")
}

pub fn ro_pipeline(ctx: &Ctx) -> Decided {
    let h = ctx.host();
    let raw = ctx.raw(ctx.cmd())?;
    if has_substitution(raw) {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    if shell_backgrounds(&s) || noclobber(&s) {
        return Ok(None);
    }
    for tgt in valued_targets(ctx, ctx.cmd())? {
        if !tgt.is_empty() && !inert_value(&tgt) {
            return Ok(None);
        }
    }
    let decorated = ctx.segments(&s).len() > 1;
    let members: Vec<Vec<(Option<String>, String)>> = match pipe_members(ctx, &s) {
        Some(ms) => {
            let passed = granted_read(ctx, ctx.cmd())?;
            ms.into_iter()
                .map(|stmt| stmt.into_iter().map(|(at, seg)| (passed.get(at).and_then(|ws| ws.first()).map(|w| w.value.clone()), seg)).collect())
                .collect()
        }
        None => ctx.statements(&s).iter().map(|stmt| ctx.pipes(stmt).into_iter().map(|seg| (None, seg)).collect()).collect(),
    };
    let assigning = assigning_printf(ctx, ctx.cmd())?;
    let mut reads = 0usize;
    for stmt in members {
        for (i, (valued, seg)) in stmt.iter().enumerate() {
            let seg = trim_start(seg);
            if seg.is_empty() || is_banner(seg, assigning) {
                continue;
            }
            let head = head_word(seg);
            let word = match valued {
                Some(v) if !lead_keyword(head) => v.as_str(),
                _ => head,
            };
            if word == "xargs" && !is_ro_xargs(h, &format!("{}{}", word, &seg[head.len()..])) {
                return Ok(None);
            }
            if !on_ro_roster(h, word) && !(i == 0 && decorated && !assigning && is_bare_allow(h, seg).0) {
                return Ok(None);
            }
            reads += 1;
        }
    }
    if reads == 0 || !ro_forms_clear(ctx, ctx.cmd())? || refused(ctx, ctx.cmd())? {
        return Ok(None);
    }
    allow("read-only search pipeline (shell-guard auto-allow)")
}

// spec: guard-kit/SPEC.md §The generic ruleset — the bounds test's clause (a): relative, not
// home-relative, and carrying no `..` and no `.git` component.
fn contained(word: &str) -> bool {
    !word.is_empty()
        && !host::rooted(word)
        && !word.starts_with('~')
        && !word.split('/').any(|c| c == ".." || c.eq_ignore_ascii_case(".git"))
}

fn components(p: &str) -> Vec<&str> {
    p.split('/').filter(|c| !c.is_empty() && *c != ".").collect()
}

// spec: guard-kit/SPEC.md §The generic ruleset — the `bounded_write` rule's bounds test on one
// target word, read as written.
pub(super) fn bounded(h: &Host, word: &str, removed: bool) -> bool {
    if !contained(word) {
        return false;
    }
    let path = components(word).join("/");
    let t = h.lexical(&path);
    let inside = h.scratch_dirs.iter().filter(|m| !host::rooted(m)).any(|m| {
        let home = h.anchored(m);
        t != home && host::under(&t, &home)
    });
    if !inside || !h.ignored(&path) || h.tracked(&path) || through_link(h, &path) {
        return false;
    }
    !removed || !h.live_run_paths().iter().any(|r| host::under(&h.anchored(r), &t))
}

// spec: guard-kit/SPEC.md §The rule roster — the link test, rule `bounded_write`'s bounds clause (e):
// an existing component of the path under `base`, the path included, is a link or cannot be read.
fn reaches_link(base: &std::path::Path, path: &str) -> bool {
    let mut p = base.to_path_buf();
    for c in std::path::Path::new(path).components() {
        p.push(c);
        match std::fs::symlink_metadata(&p) {
            Ok(m) if m.file_type().is_symlink() => return true,
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return false,
            Err(_) => return true,
        }
    }
    false
}

// spec: guard-kit/SPEC.md §The rule roster — the link test rules `truncate_scratch` and `append_scratch`
// and rule `bounded_wait`'s arm (B2) read, on a target as the working directory reads it.
pub(super) fn through_link(h: &Host, path: &str) -> bool {
    reaches_link(std::path::Path::new(&h.working_dir()), path)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the ignored-target test of rules `truncate_scratch`,
// `append_scratch` and `emitter_write`, `Err` the reason a block states: a target in another
// repository is granted only under an absolute scratch member and through no link.
fn grantable(h: &Host, t: &str) -> Result<(), String> {
    if t.contains('\0') {
        return Err("the guard cannot read its name, so git was not asked whether it is ignored".to_string());
    }
    let linked = || through_link(h, &crate::walk::msys_drive(t, cfg!(windows)));
    match h.ignore_state(t) {
        Ignore::Own => Ok(()),
        _ if t.starts_with('~') => Err("it starts with '~', which the guard does not expand".to_string()),
        Ignore::No => Err("git does not ignore it".to_string()),
        Ignore::OtherCheckout => Err("it is in another checkout of this repository".to_string()),
        Ignore::Failed(_) if linked() => Err("its path goes through a link, which no grant follows".to_string()),
        Ignore::Failed(e) => Err(format!("git could not say whether it is ignored ({})", e)),
        Ignore::NoRepository if h.in_absolute_scratch(t) => Err("it is in no repository, where no ignore rule covers it".to_string()),
        Ignore::NoRepository => {
            Err("it is in no repository and under no absolute GUARD_KIT_SCRATCH_DIRS member".to_string())
        }
        Ignore::Elsewhere if !h.in_absolute_scratch(t) => {
            Err("it is in another repository and under no absolute GUARD_KIT_SCRATCH_DIRS member".to_string())
        }
        Ignore::Elsewhere if linked() => Err("its path goes through a link, which no grant follows".to_string()),
        Ignore::Elsewhere => Ok(()),
    }
}

enum Redir {
    Out,
    Dup,
    In,
}

// spec: guard-kit/SPEC.md §The generic ruleset — a word's redirect operator and its length; `Err`
// on a heredoc or herestring opener and on an operator inside a word, which the rule declines.
fn redirect_op(w: &str) -> Result<Option<(usize, Redir)>, ()> {
    let d = w.bytes().take_while(u8::is_ascii_digit).count();
    let r = &w[d..];
    Ok(Some(if d == 0 && r.starts_with("&>>") {
        (3, Redir::Out)
    } else if d == 0 && r.starts_with("&>") {
        (2, Redir::Out)
    } else if r.starts_with("<<") {
        return Err(());
    } else if r.starts_with("<&") || r.starts_with(">&") {
        (d + 2, Redir::Dup)
    } else if r.starts_with("<>") || r.starts_with(">>") {
        (d + 2, Redir::Out)
    } else if r.starts_with('>') {
        (d + 1, Redir::Out)
    } else if r.starts_with('<') {
        (d + 1, Redir::In)
    } else if w.contains(['<', '>']) {
        return Err(());
    } else {
        return Ok(None);
    }))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `bounded_write`'s read of one segment: its command
// words and its output redirect targets, each by its value.
fn write_words(sw: &str, dw: &str, read: Option<&[Word]>) -> Option<(Vec<String>, Vec<String>)> {
    let (s, d) = (text::held_words(sw), words(dw));
    if s.len() != d.len() {
        return None;
    }
    // spec: guard-kit/SPEC.md §The rule roster — rule `bounded_write` reads each word by its value,
    // a backslash its quoting kept included; without a word read paired one for one, a word whose
    // backslash cannot be told kept from consumed is no value
    let read = read.filter(|r| r.len() == s.len());
    let value = |k: usize, n: usize| -> Option<String> {
        match read {
            Some(r) => r[k].value_after(n).map(String::from),
            None if d[k][n..].contains('\\') => None,
            None => Some(unsentinel(&d[k][n..])),
        }
    };
    let (mut cmd, mut out) = (Vec::new(), Vec::new());
    let mut k = 0usize;
    while k < s.len() {
        let Some((n, kind)) = redirect_op(s[k]).ok()? else {
            cmd.push(value(k, 0)?);
            k += 1;
            continue;
        };
        if !d[k].starts_with(&s[k][..n]) {
            return None;
        }
        let (held, at, skip) = if s[k].len() > n {
            (&s[k][n..], k, n)
        } else {
            k += 1;
            (*s.get(k)?, k, 0)
        };
        if held.contains(['<', '>', '&']) {
            return None;
        }
        k += 1;
        let tgt = value(at, skip)?;
        match kind {
            Redir::In => {}
            Redir::Dup if tgt == "-" || (!tgt.is_empty() && tgt.bytes().all(|b| b.is_ascii_digit())) => {}
            Redir::Dup => return None,
            Redir::Out if inert_value(&tgt) => {}
            Redir::Out => out.push(tgt),
        }
    }
    Some((cmd, out))
}

struct Grammar {
    flags: &'static [&'static str],
    valued: &'static [&'static str],
    optional: &'static [&'static str],
}

// spec: guard-kit/SPEC.md §The generic ruleset — the `bounded_write` rule's operand grammar, one row
// per write utility; `find` is read by its own walk.
fn grammar(bin: &str) -> Option<Grammar> {
    let g = |flags, valued, optional| Some(Grammar { flags, valued, optional });
    match bin {
        "mkdir" => g(&["-p", "-v", "--parents", "--verbose"], &["-m", "--mode"], &[]),
        "touch" => g(&["-a", "-c", "-h", "-m", "--no-create"], &["-d", "-t", "-r", "--date", "--reference"], &[]),
        "rm" => g(&["-f", "-r", "-R", "-d", "-v", "--force", "--recursive", "--dir", "--verbose"], &[], &[]),
        "rmdir" => g(&["-v", "--verbose", "--ignore-fail-on-non-empty"], &[], &[]),
        "mv" => g(
            &["-f", "-n", "-v", "-T", "-u", "--force", "--no-clobber", "--verbose", "--no-target-directory", "--update"],
            &[],
            &[],
        ),
        "cp" => g(
            &[
                "-r", "-R", "-a", "-p", "-P", "-f", "-n", "-v", "-T", "-u", "--recursive", "--archive",
                "--no-dereference", "--force", "--no-clobber", "--verbose", "--no-target-directory", "--update",
            ],
            &[],
            &["--preserve"],
        ),
        "tee" => g(&["-a", "-i", "--append", "--ignore-interrupts"], &[], &[]),
        _ => None,
    }
}

type Parsed = (Vec<(&'static str, Option<String>)>, Vec<String>);

// spec: guard-kit/SPEC.md §The generic ruleset — the option walk: a long option by its name or an
// unambiguous prefix, a short cluster of no-argument letters with a valued letter last, `--` ending
// the options; any other option word withholds.
fn parse_opts(g: &Grammar, ws: &[String]) -> Option<Parsed> {
    let (mut opts, mut ops) = (Vec::new(), Vec::new());
    let (mut i, mut ended) = (0usize, false);
    while i < ws.len() {
        let w = &ws[i];
        i += 1;
        if ended || w == "-" || !w.starts_with('-') {
            ops.push(w.clone());
            continue;
        }
        if w == "--" {
            ended = true;
            continue;
        }
        if let Some(long) = w.strip_prefix("--") {
            let (name, val) = match long.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (long, None),
            };
            let hits: Vec<&'static str> = g
                .flags
                .iter()
                .chain(g.valued)
                .chain(g.optional)
                .copied()
                .filter(|c| c.starts_with("--") && c[2..].starts_with(name))
                .collect();
            let opt = match hits.iter().find(|c| &c[2..] == name) {
                Some(e) => *e,
                None if hits.len() == 1 => hits[0],
                None => return None,
            };
            let val = if g.valued.contains(&opt) {
                match val {
                    Some(v) => Some(v),
                    None => {
                        i += 1;
                        Some(ws.get(i - 1)?.clone())
                    }
                }
            } else if g.optional.contains(&opt) || val.is_none() {
                val
            } else {
                return None;
            };
            opts.push((opt, val));
            continue;
        }
        let cluster = &w[1..];
        for (j, ch) in cluster.char_indices() {
            let f = format!("-{}", ch);
            if let Some(opt) = g.flags.iter().find(|x| **x == f) {
                opts.push((*opt, None));
                continue;
            }
            let opt = *g.valued.iter().find(|x| **x == f)?;
            let rest = &cluster[j + ch.len_utf8()..];
            let v = if rest.is_empty() {
                i += 1;
                ws.get(i - 1)?.clone()
            } else {
                rest.to_string()
            };
            opts.push((opt, Some(v)));
            break;
        }
    }
    Some((opts, ops))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the targets one write-utility segment names, each
// with whether it is removed; `None` where the member's grammar does not read the invocation.
fn write_targets(h: &Host, ws: &[String]) -> Option<Vec<(String, bool)>> {
    let (bin, args) = ws.split_first()?;
    if !h.write_bins.iter().any(|b| b == bin) {
        return None;
    }
    if bin == "find" {
        return find_targets(h, args);
    }
    let (_, mut ops) = parse_opts(&grammar(bin)?, args)?;
    let out: Vec<(String, bool)> = match bin.as_str() {
        "mkdir" | "touch" | "tee" => ops.into_iter().map(|w| (w, false)).collect(),
        "rm" | "rmdir" => ops.into_iter().map(|w| (w, true)).collect(),
        "mv" | "cp" => {
            let dest = ops.pop()?;
            if ops.is_empty() || std::fs::symlink_metadata(h.lexical(&dest)).is_ok_and(|m| m.is_dir()) {
                return None;
            }
            let removed = bin == "mv";
            let mut out: Vec<(String, bool)> =
                if removed { ops.into_iter().map(|w| (w, true)).collect() } else { Vec::new() };
            out.push((dest, false));
            out
        }
        _ => return None,
    };
    (!out.is_empty()).then_some(out)
}

// spec: guard-kit/SPEC.md §The generic ruleset — `find`'s row: a leading `-H` or `-P`, at least one
// start point, and an expression carrying `-delete` and no other declared write or execute form.
fn find_targets(h: &Host, args: &[String]) -> Option<Vec<(String, bool)>> {
    let lead = args.iter().take_while(|w| matches!(w.as_str(), "-H" | "-P")).count();
    let rest = &args[lead..];
    let at = rest
        .iter()
        .position(|w| w.starts_with('-') || matches!(w.as_str(), "(" | "!" | ","))
        .unwrap_or(rest.len());
    let (starts, expr) = rest.split_at(at);
    if starts.is_empty() || !expr.iter().any(|w| w == "-delete") || expr.iter().any(|w| w == "-files0-from") {
        return None;
    }
    let forms = match h.ro_forms.iter().find(|(k, _)| k == "find") {
        Some((_, v)) => v.clone(),
        None => ro_forms_kit("find")?.to_string(),
    };
    for tok in words(&forms) {
        if matches!(tok, "-delete" | "none") {
            continue;
        }
        if !(tok.len() > 2 && tok.starts_with('-') && !tok.starts_with("--")) || expr.iter().any(|w| w == tok) {
            return None;
        }
    }
    Some(starts.iter().map(|w| (w.clone(), true)).collect())
}

pub fn bounded_write(ctx: &Ctx) -> Decided {
    let h = ctx.host();
    if has_substitution(ctx.raw(ctx.cmd())?) || live_dollar(ctx, ctx.cmd(), &ctx.view(ctx.cmd(), SqHdq)?)? {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    if shell_backgrounds(&s) || s.contains(['\'', '"']) || s.contains("<<") || noclobber(&s) {
        return Ok(None);
    }
    let Some(v) = ctx.dequoted(ctx.cmd())? else { return Ok(None) };
    let (segs, dsegs) = (ctx.segments(&s), ctx.segments(&v));
    if segs.len() != dsegs.len() {
        return Ok(None);
    }
    let inners = h.allow_inners();
    let read = ctx.word_read(ctx.cmd())?.filter(|r| r.len() == segs.len());
    let assigning = assigning_printf(ctx, ctx.cmd())?;
    let (mut writes, mut skip) = (0usize, Vec::new());
    for (i, (seg, dseg)) in segs.iter().zip(&dsegs).enumerate() {
        let seg = trim_start(seg);
        if seg.is_empty() {
            continue;
        }
        let Some((ws, outs)) = write_words(seg, dseg, read.as_ref().map(|r| r[i].as_slice())) else { return Ok(None) };
        if !outs.iter().all(|t| bounded(h, t, false)) {
            return Ok(None);
        }
        writes += outs.len();
        if ws.first().is_some_and(|w| w == "xargs")
            && (xargs_command_index(&ws.join(" ")).is_err()
                || ws[1..].iter().any(|w| h.write_bins.iter().any(|b| b == w)))
        {
            return Ok(None);
        }
        if let Some(ts) = write_targets(h, &ws) {
            if ts.iter().all(|(t, removed)| bounded(h, t, *removed)) {
                writes += 1;
                skip.push(i);
                continue;
            }
        }
        if is_banner(seg, assigning) || is_ro_segment(h, seg) {
            continue;
        }
        if assigning || ws.is_empty() || !inners.iter().any(|p| allow_match(&ws.join(" "), p)) {
            return Ok(None);
        }
    }
    if writes == 0 || !ro_forms_clear_except(ctx, ctx.cmd(), &skip)? || refused(ctx, ctx.cmd())? {
        return Ok(None);
    }
    if !matches!(ctx.under("grant_path_slot", |g| slot_reach(g, ctx.cmd(), true))?, Reach::Clean)
        || ctx.under("rm_tracked", |r| rm_tracked_reach(r, ctx.cmd()))?.is_some()
        || ctx.under("script_interpreter", |r| interpreter_reach(r, ctx.cmd()))?.is_some()
    {
        return Ok(None);
    }
    allow("bounded write to gitignored scratch (shell-guard auto-allow)")
}

pub fn allowlist_chain(ctx: &Ctx) -> Decided {
    let h = ctx.host();
    let inners = h.allow_inners();
    if inners.is_empty() {
        return Ok(None);
    }
    let skel = ctx.view(ctx.cmd(), SqDqHd)?;
    let segs = ctx.segments(&skel);
    let lead = trim(&segs[0]).to_string();
    let (mut lead_core, (mut bare, mut via_star)) = (segment_core(&lead), is_bare_allow(h, &lead));
    let decorated = lead != lead_core;
    if !bare {
        let first = past_wrappers(ctx, granted_read(ctx, ctx.cmd())?.into_iter().next().unwrap_or_default());
        let valued = first.iter().map(|w| w.value.as_str()).collect::<Vec<_>>().join(" ");
        (bare, via_star) = is_bare_allow(h, &valued);
        lead_core = segment_core(&valued);
    }
    if !bare {
        return Ok(None);
    }
    if via_star && decorated && h.append_bins.iter().any(|e| head_word(&lead_core) == e) {
        return Ok(None);
    }
    let steer = format!("run '{}' bare — it's a statically allowlisted command, but the decoration (chaining or a redirect) leaves a segment nothing grants, so the whole call falls off the match path and costs an out-of-band permission decision. Run the allowlisted command on its own; issue the rest as separate calls.", lead_core);
    if decorated {
        return block(steer);
    }
    for seg in segs.iter().skip(1) {
        let seg = trim(seg);
        if seg.is_empty() {
            continue;
        }
        if shell_backgrounds(seg) || !inners.iter().any(|p| allow_match(seg, p)) {
            return block(steer);
        }
    }
    Ok(None)
}

pub enum Reach {
    Hit(String),
    Clean,
    Undecided,
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `grant_path_slot`'s test, a block for it and a
// predicate for rules `abs_script`, `brace_glyph` and `bounded_wait`; `predicate` reads a segment carrying
// a quoted separator whole, and leaves undecided a quote over lines, which the block reads off the word read.
pub fn slot_reach(ctx: &Ctx, c: &Cmd, predicate: bool) -> Result<Reach, Fault> {
    let live = ctx.view(c, SqHdq)?;
    if live_dollar(ctx, c, &live)? || live.contains("<(") || live.contains(">(") || ctx.raw(c)?.contains('`') {
        return Ok(Reach::Undecided);
    }
    let inners = ctx.host().allow_inners();
    if inners.is_empty() {
        return Ok(Reach::Clean);
    }
    let stripped = ctx.without_heredocs(c);
    let c = stripped.as_ref().unwrap_or(c);
    let s = ctx.view(c, SqDqHd)?;
    let segs = ctx.segments(&s);
    let dsegs = match ctx.dequoted(c)? {
        Some(v) => ctx.segments(&v),
        None if predicate => return Ok(Reach::Undecided),
        None => ctx.word_read(c)?.unwrap_or_default().iter().map(|ws| marked_values(ws)).collect(),
    };
    if segs.len() != dsegs.len() {
        return Ok(Reach::Undecided);
    }
    let mut undecided = false;
    for (seg, dseg) in segs.iter().zip(&dsegs) {
        let mut dseg = dseg.clone();
        if dseg.contains(['\x03', '\x04', '\x05']) {
            if !predicate {
                undecided = true;
                continue;
            }
            dseg = dseg.replace('\x03', ";").replace('\x04', "|").replace('\x05', "&");
        }
        match slot_segment(ctx, seg, &dseg, &inners) {
            Reach::Hit(m) => return Ok(Reach::Hit(m)),
            Reach::Undecided => undecided = true,
            Reach::Clean => {}
        }
    }
    Ok(if undecided { Reach::Undecided } else { Reach::Clean })
}

// spec: guard-kit/SPEC.md §The reader and its views — one segment's values, each statement separator the
// view's sentinel where a quote holds one.
fn marked_values(ws: &[Word]) -> String {
    let marks = |s: &str| s.matches([';', '|', '&']).count();
    let values = held_values(ws);
    if ws.iter().all(|w| marks(&w.value) == marks(&w.live)) {
        return values;
    }
    values.replace(';', "\x03").replace('|', "\x04").replace('&', "\x05")
}

fn slot_segment(ctx: &Ctx, sw: &str, dw: &str, inners: &[String]) -> Reach {
    let ws = match unredirected_words(sw, dw) {
        Ok(w) => w,
        Err(1) => return Reach::Clean,
        Err(_) => return Reach::Undecided,
    };
    let unescaped = past_keywords(sw, &ws).replace('\\', "");
    let sv = ctx.harness_view(&unescaped).to_string();
    let rv = sv.replace('\x01', " ").replace('\x02', "\t");
    for inner in inners {
        let pat = inner.replace(crate::hook::binding::PREFIX_IDIOM, "*");
        if !pat.contains('*') || pat.contains(['?', '[']) || !allow_match(&rv, &pat) {
            continue;
        }
        let pieces: Vec<&str> = pat.split('*').collect();
        let mut stars: Vec<(String, bool, bool, String)> = Vec::new();
        let mut j = 0usize;
        for piece in &pieces[..pieces.len() - 1] {
            j += piece.len();
            let left = pat[..j].rsplit([' ', '\t', '\n']).next().unwrap_or("");
            let right = head_word(&pat[j + 1..]);
            let token = format!("{}*{}", left, right);
            let slot = token.contains('/');
            let rlit = right.split('*').next().unwrap_or("").to_string();
            stars.push((token, slot, left.is_empty(), rlit));
            j += 1;
        }
        let Some(caps) = capture(&rv, &pieces) else { continue };
        let mut off = 0usize;
        for (g, (token, slot, start, rlit)) in stars.iter().enumerate() {
            off += pieces[g].len();
            let len = caps[g];
            if *slot {
                if let Some(reach) = slot_capture(&sv, off, len, token, *start, rlit) {
                    return Reach::Hit(format!(
                        "'Bash({})' matches this command only through a path slot that reaches {}",
                        inner, reach
                    ));
                }
            }
            off += len;
        }
    }
    Reach::Clean
}

// spec: guard-kit/SPEC.md §The generic ruleset — `^lit0(.*)lit1(.*)…$`, each group the longest it can
// be, left to right; the capture lengths, or `None` when the subject does not match.
fn capture(s: &str, lits: &[&str]) -> Option<Vec<usize>> {
    fn go(s: &[u8], at: usize, lits: &[&[u8]], out: &mut Vec<usize>) -> bool {
        let Some((next, more)) = lits.split_first() else {
            return at == s.len();
        };
        for end in (at..=s.len()).rev() {
            if s[end..].starts_with(next) {
                out.push(end - at);
                if go(s, end + next.len(), more, out) {
                    return true;
                }
                out.pop();
            }
        }
        false
    }
    let b = s.as_bytes();
    let lits: Vec<&[u8]> = lits.iter().map(|l| l.as_bytes()).collect();
    let (first, rest) = lits.split_first()?;
    if !b.starts_with(first) {
        return None;
    }
    let mut out = Vec::new();
    go(b, first.len(), rest, &mut out).then_some(out)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the cleanness test on one word: no `..` component,
// and the text opening the path is neither rooted nor home-relative.
fn unclean_word(full: &str, lead: &str) -> Option<String> {
    if format!("/{}/", full).contains("/../") {
        return Some(format!("'{}', which carries a '..' component", full));
    }
    if host::rooted(lead) {
        return Some(format!("'{}', an absolute path", full));
    }
    if lead.starts_with('~') {
        return Some(format!("'{}', a home-relative path", full));
    }
    None
}

// spec: guard-kit/SPEC.md §The generic ruleset — one path-slot capture: the first word tested in the
// full shell word carrying it, and every later non-option word re-matching the slot's own token.
fn slot_capture(sv: &str, off: usize, len: usize, token: &str, start: bool, right: &str) -> Option<String> {
    let b = sv.as_bytes();
    let cap = String::from_utf8_lossy(&b[off..off + len]).into_owned();
    let firstw = head_word(&cap).to_string();
    let pre_all = String::from_utf8_lossy(&b[..off]).into_owned();
    let pre = pre_all.rsplit([' ', '\t', '\n', '\x0b', '\x0c', '\r']).next().unwrap_or("").to_string();
    let post_all = String::from_utf8_lossy(&b[off..]).into_owned();
    let post = head_word(&post_all).to_string();
    let word = format!("{}{}", pre, post).replace('\x01', " ").replace('\x02', "\t");
    let lead = if firstw.is_empty() && start { right.to_string() } else { firstw.clone() };
    if let Some(r) = unclean_word(&word, &lead) {
        return Some(r);
    }
    let mut rest = cap[firstw.len()..].to_string();
    if rest.bytes().any(|c| !text::is_space(c)) && !rest.ends_with(|c: char| c.is_ascii_whitespace() || c == '\x0b') {
        let ext = String::from_utf8_lossy(&b[off + len..]).into_owned();
        rest.push_str(head_word(&ext));
    }
    for w in words(&rest) {
        if w.starts_with('-') {
            continue;
        }
        let w = w.replace('\x01', " ").replace('\x02', "\t");
        if !allow_match(&w, token) {
            return Some(format!("'{}', a second operand outside the slot", w));
        }
        if let Some(r) = unclean_word(&w, &w) {
            return Some(r);
        }
    }
    None
}

// spec: guard-kit/SPEC.md §The generic ruleset — the grant test on a rewritten command, rule
// `worktree_confinement`'s predicate first: no redirect names a file, every segment matches a
// committed allow pattern and rule `grant_path_slot`'s test finds no reach and can decide.
pub fn rewrite_granted(ctx: &Ctx, c: &Cmd) -> Result<bool, Fault> {
    if refused(ctx, c)? {
        return Ok(false);
    }
    let inners = ctx.host().allow_inners();
    if inners.is_empty() {
        return Ok(false);
    }
    let skel = ctx.view(c, SqDqHd)?;
    if noclobber(&skel) {
        return Ok(false);
    }
    let files = redirect_targets(&skel);
    if !ctx.redirect_pairs(&skel).is_empty() && !nulled_by_value(ctx, c, files.len())? {
        return Ok(false);
    }
    let Some(v) = ctx.dequoted(c)? else { return Ok(false) };
    for seg in ctx.segments(&v) {
        if shell_backgrounds(&seg) {
            return Ok(false);
        }
        let seg = unsentinel(&seg);
        let seg = trim(&seg);
        if seg.is_empty() {
            continue;
        }
        if !inners.iter().any(|i| allow_match(seg, i)) {
            return Ok(false);
        }
    }
    Ok(matches!(ctx.under("grant_path_slot", |g| slot_reach(g, c, true))?, Reach::Clean))
}

pub fn grant_path_slot(ctx: &Ctx) -> Decided {
    if !ctx.raw(ctx.cmd())?.contains('/') {
        return Ok(None);
    }
    match slot_reach(ctx, ctx.cmd(), false)? {
        Reach::Hit(reach) => block(format!("don't reach past a committed grant's path slot — {}. A Bash rule's '*' spans '/', '..' and whole words, so a grant written for one directory reaches paths its author never named. Spell the path inside the pattern's reach, or, if you genuinely need this command, run it yourself with !<command>.", reach)),
        _ => Ok(None),
    }
}

// spec: guard-kit/SPEC.md §The rule roster — a target rule `emitter_write` reads as a device: below
// `/dev/` as spelled and once folded, and not below `/dev/shm`, whose files are ordinary ones.
fn device(cwd: &str, target: &str) -> bool {
    let at = crate::guard::host::lexical_against(cwd, target);
    target.starts_with("/dev/") && crate::walk::at_or_under("/dev", &at) && !crate::walk::at_or_under("/dev/shm", &at)
}

// spec: guard-kit/SPEC.md §The rule roster — one command rule `emitter_write` reads: a pipe member of
// one statement, its lead read past the leading keywords, by value where the skeleton's is no emitter.
struct Emitter {
    lead: String,
    // spec: guard-kit/SPEC.md §The rule roster — it is its statement's one command, behind no keyword.
    alone: bool,
    // spec: guard-kit/SPEC.md §The rule roster — the rule's subject: neither backgrounded, a `>|`, nor
    // beside a residue it cannot attribute, nor a command that writes what a pipe hands it.
    subject: bool,
}

// spec: guard-kit/SPEC.md §The rule roster — a pipe member given no operand and no input redirect, or an
// operand naming its input, writes what the pipe hands it; `echo` and `printf` read no input. The words are the
// member's own where the read cannot pair them, and a quoted one there is an operand.
fn copies_pipe(ctx: &Ctx, lead: &str, text: &str, passed: Option<&Vec<Word>>) -> bool {
    if matches!(lead, "echo" | "printf") || text.contains('<') {
        return false;
    }
    let own = || passed_words(&text::all_words(text).into_iter().map(plain_word).collect::<Vec<Word>>(), escape_char(ctx));
    let ws = passed.cloned().unwrap_or_else(own);
    let input = |w: &Word| matches!(w.value.as_str(), "-" | "/dev/stdin");
    let named = |w: &Word| !w.value.starts_with('-');
    !ws.iter().skip(1).any(named) || ws.iter().skip(1).any(input)
}

// spec: guard-kit/SPEC.md §The rule roster — a segment that is more than blanks, the two marks of a `;;` holding none
fn holds(seg: &str) -> bool {
    !trim(seg).is_empty()
}

fn emitters(ctx: &Ctx, s: &str, stmts: &[String]) -> Result<(Vec<Emitter>, Vec<String>), Fault> {
    let bins = &ctx.host().append_bins;
    let dequoted = ctx.dequoted(ctx.cmd())?;
    let over_lines = dequoted.is_none() && ctx.word_read(ctx.cmd())?.is_some();
    let dstmts = dequoted.map(|d| ctx.residue_statements(&d)).filter(|d| d.len() == stmts.len());
    let by_read = over_lines || dstmts.is_none() && unheredoc(ctx, s).is_some();
    let read = command_read(ctx, ctx.cmd())?;
    let read: Vec<Vec<Word>> = ctx.segments(s).iter().zip(read).filter(|(seg, _)| holds(seg)).map(|(_, ws)| ws).collect();
    let paired = stmts.iter().map(|stmt| ctx.segments(stmt).iter().filter(|seg| holds(seg)).count()).sum::<usize>() == read.len();
    let mut at = 0usize;
    let (mut out, mut texts) = (Vec::new(), Vec::new());
    for (j, stmt) in stmts.iter().enumerate() {
        let own = ctx.segments(own_line(stmt));
        let dequoted = dstmts.as_ref().map(|d| ctx.segments(own_line(&d[j]))).filter(|d| d.len() == own.len());
        let read_as_one = !shell_backgrounds(stmt) && !noclobber(stmt) && only_heredoc_residue(ctx, stmt, own.len());
        for (k, text) in own.iter().enumerate() {
            let passed = read.get(at).filter(|_| paired && holds(text));
            at += usize::from(holds(text));
            let command = past_keywords(text, text);
            let skel = head_word(command);
            let valued = match &dequoted {
                Some(d) => Some(valued_lead(ctx, past_keywords(text, &d[k]))),
                None if by_read && paired => Some(passed.and_then(|ws| ws.first()).map_or(String::new(), |w| w.value.clone())),
                None => None,
            };
            let emits = |lead: &str| bins.iter().any(|b| b == lead);
            let lead = valued.filter(|_| !emits(skel)).unwrap_or_else(|| skel.to_string());
            let behind = passed.and_then(|ws| ws.first()).map(|w| w.value.clone()).filter(|w| !emits(&lead) && emits(w));
            let ahead = behind.is_some();
            let lead = behind.unwrap_or(lead);
            out.push(Emitter {
                alone: own.len() == 1 && !ahead && command.len() == trim_start(text).len(),
                subject: read_as_one && (k == 0 || !copies_pipe(ctx, &lead, text, passed)),
                lead,
            });
            texts.push(text.clone());
        }
        at += ctx.segments(stmt).iter().skip(own.len()).filter(|seg| holds(seg)).count();
    }
    Ok((out, texts))
}

pub fn emitter_write(ctx: &Ctx) -> Decided {
    if !ctx.raw(ctx.cmd())?.contains('>') || emitter_unmodelled(ctx, ctx.cmd())? {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    if shell_backgrounds(&s) {
        return Ok(None);
    }
    let h = ctx.host();
    let stmts = ctx.residue_statements(&s);
    let (emitters, texts) = emitters(ctx, &s, &stmts)?;
    let valued = statement_targets(ctx, &texts)?;
    let mut unmodelled = None;
    for ((Emitter { lead, alone, subject }, text), valued) in emitters.iter().zip(&texts).zip(&valued) {
        if !subject {
            continue;
        }
        let targets = match emitter_targets(ctx, lead, valued) {
            Ok(Some(targets)) => targets,
            Ok(None) => continue,
            Err(what) => {
                unmodelled.get_or_insert(what);
                continue;
            }
        };
        let withheld: Vec<(&String, String)> = targets.iter().filter_map(|t| grantable(h, t).err().map(|why| (t, why))).collect();
        if withheld.is_empty() {
            if stmts.len() == 1 || !alone || text.contains('\0') || !literal_call("append_scratch", text) {
                continue;
            }
            return block(format!("issue the '{}' write to '{}' as its own call, and the rest of this command as a separate one: alone, that write is granted with no permission decision, while compounded it makes the whole call one the harness decides out of band. If you genuinely need the compound, run it yourself with !<command>.", lead, targets.join(" ")));
        }
        if targets.iter().any(|t| device(&h.working_dir(), t)) {
            continue;
        }
        if stmts.len() == 1 {
            let (tgt, why) = &withheld[0];
            return block(format!("don't write {} through a redirect: {}, so no rule grants the write. Use the Write or Edit tool for a file, or the capture arm that owns the surface when the target is one — the tool is reviewable where a redirect is not, and the arm keeps the surface's grammar. If you genuinely need the redirect, run it yourself with !<command>.", shown(tgt), why));
        }
        let un: Vec<String> = withheld.iter().map(|(t, _)| shown(t)).collect();
        let why = match &withheld[..] {
            [(_, why), rest @ ..] if rest.iter().all(|(_, w)| w == why) => why.clone(),
            each => each.iter().map(|(t, why)| format!("{}: {}", shown(t), why)).collect::<Vec<_>>().join("; "),
        };
        return block(format!("write {} with the Write or Edit tool as its own call instead of the '{}' redirect, and issue the rest of this command as a separate one: {}, so no rule grants the write, and compounding it takes the whole call off the match path. If you genuinely need the compound, run it yourself with !<command>.", un.join(" "), lead, why));
    }
    unmodelled.map_or(Ok(None), unread)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `emitter_write`'s steer names a target by its value,
// and one the word read cannot give as the quoted target, never a placeholder's letters.
fn shown(t: &str) -> String {
    if t.contains('\0') {
        "the quoted target".to_string()
    } else {
        format!("'{}'", t)
    }
}

#[cfg(test)]
mod tests {
    use super::super::plain_word;
    use super::*;
    use crate::guard::reader::Word;

    fn strings(ws: &[&str]) -> Vec<String> {
        ws.iter().map(|w| w.to_string()).collect()
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `abs_script`'s redirect test by value
    #[test]
    fn a_redirect_target_is_read_by_its_value_and_an_fd_dup_drops_out() {
        use crate::guard::reader::WordAcc;
        let pieced = |pieces: &[(&str, &str, &str)]| {
            let mut acc = WordAcc::new();
            for (s, v, l) in pieces {
                acc.piece(s.as_bytes(), v.as_bytes(), l.as_bytes());
            }
            acc.finish().remove(0).remove(0)
        };
        let plain = |w: &str| Word::new(w, w, w);
        let values = |ws: Vec<Word>| redirect_values(&[ws], '\\');
        let dq_null = pieced(&[(">", ">", ">"), ("\"/dev/null\"", "/dev/null", "\0DQ")]);
        let sq_null = pieced(&[("2", "2", "2"), (">", ">", ">"), ("'/dev/null'", "/dev/null", "\0SQ")]);
        assert_eq!(values(vec![plain("x"), dq_null.clone(), sq_null]), Some(strings(&["/dev/null", "/dev/null"])));
        let part = pieced(&[("/dev/", "/dev/", "/dev/"), ("\"null\"", "null", "\0DQ")]);
        assert_eq!(values(vec![plain("x"), plain(">"), part, plain("2>&1"), plain(">&"), plain("2"), plain(">&-")]), Some(strings(&["/dev/null"])));
        let esc = pieced(&[(">", ">", ">"), ("\\/", "/", "\\/"), ("dev/null", "dev/null", "dev/null")]);
        assert_eq!(values(vec![plain("x"), esc, plain(">>out"), plain("&>both"), plain("<>rw"), plain(">&"), plain("f")]), Some(strings(&["/dev/null", "out", "both", "rw", "f"])));
        let second = pieced(&[(">", ">", ">"), ("\"/dev/null\"", "/dev/null", "\0DQ"), (">tracked.md", ">tracked.md", ">tracked.md")]);
        assert_eq!(values(vec![plain("x"), second]), None, "a second operator in the word");
        assert_eq!(values(vec![plain("x"), plain(">")]), None, "an operator with no word after it");
        let quoted = Word::new("'>'", ">", "\0SQ");
        let escaped = Word::new("\\>", ">", "\\>");
        assert_eq!(values(vec![plain("x"), quoted, escaped, plain("y")]), Some(Vec::new()), "a quoted or escaped '>' is text");
        assert_eq!(dq_null.value_after(1), Some("/dev/null"));
        assert_eq!(dq_null.value_after(2), None, "a cut inside a piece");
        let ps = |ws: Vec<Word>| redirect_values(&[ws], '`');
        let ps_sq = pieced(&[("2", "2", "2"), (">", ">", ">"), ("'op.err'", "op.err", "\0SQ")]);
        let ps_tick = pieced(&[("op.e", "op.e", "op.e"), ("`r", "r", "`r"), ("r", "r", "r")]);
        assert_eq!(ps(vec![plain("x"), plain("2>op.err"), plain("2>&1")]), Some(strings(&["op.err"])), "a bare target");
        assert_eq!(ps(vec![plain("x"), ps_sq]), Some(strings(&["op.err"])), "a quoted target");
        assert_eq!(ps(vec![plain("x"), plain("2>"), ps_tick]), Some(strings(&["op.err"])), "a backticked target");
        assert_eq!(ps(vec![plain("x"), Word::new("`>", ">", "`>"), plain("y")]), Some(Vec::new()), "a backticked '>' is text");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the bounds test's clause (a)
    #[test]
    fn a_contained_word_is_relative_and_never_reaches_up_or_into_git() {
        assert!(contained(".tmp/a.txt"));
        assert!(contained("./.tmp/a"));
        assert!(!contained("/tmp/x"));
        assert!(!contained("~/x"));
        assert!(!contained(".tmp/../x"));
        assert!(!contained(".tmp/.git/x"));
        assert!(!contained(".tmp/.GIT"));
        assert!(!contained(""));
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the bounds test's clause (e), on a temporary
    // directory; skipped where the host cannot create a link
    #[test]
    fn a_link_anywhere_on_the_path_is_seen() {
        let base = crate::scratch::temp(format!("checkwright-bounds-link.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("d/real")).unwrap();
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(base.join("d/real"), base.join("d/link")).is_ok();
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_dir(base.join("d/real"), base.join("d/link")).is_ok();
        std::fs::write(base.join("d/file"), "").unwrap();
        assert!(!reaches_link(&base, "d/real/x"));
        assert!(!reaches_link(&base, "d/absent/x"));
        #[cfg(unix)]
        assert!(reaches_link(&base, "d/file/x"), "a component that cannot be read withholds");
        if linked {
            assert!(reaches_link(&base, "d/link"));
            assert!(reaches_link(&base, "d/link/x"));
            assert!(reaches_link(&base, "./d/link"));
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a segment's words and its output targets
    #[test]
    fn the_redirects_split_from_the_words_and_an_unread_one_withholds() {
        let (w, o) = write_words("git status > .tmp/s 2>&1", "git status > .tmp/s 2>&1", None).unwrap();
        assert_eq!((w, o), (strings(&["git", "status"]), strings(&[".tmp/s"])));
        let (_, o) = write_words("grep x a >/dev/null <in", "grep x a >/dev/null <in", None).unwrap();
        assert!(o.is_empty());
        assert_eq!(write_words("echo x>.tmp/f", "echo x>.tmp/f", None), None);
        assert_eq!(write_words("ls >&out", "ls >&out", None), None);
        assert_eq!(write_words("cat <<EOF", "cat <<EOF", None), None);
        for glued in ["echo x >> .tmp/a>f", "echo x >.tmp/a>>f", "echo x > .tmp/a2>f", "echo x >.tmp/a&>f", "ls >.tmp/a<f"] {
            assert_eq!(write_words(glued, glued, None), None, "{}", glued);
        }
        let (_, o) = write_words("ls &>>.tmp/a", "ls &>>.tmp/a", None).unwrap();
        assert_eq!(o, strings(&[".tmp/a"]));
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `emitter_write` reads a file below `/dev/shm` as a
    // file, `..` folded either way
    #[test]
    fn a_file_below_the_memory_mount_is_no_device() {
        for yes in ["/dev/stdout", "/dev/stderr", "/dev/tty", "/dev/fd/2", "/dev/shmx", "/dev/shm/../tty"] {
            assert!(device("/r", yes), "{yes}");
        }
        for no in ["/dev/shm/a", "/dev/shm/a/b", "/dev/./shm//a", "/dev/x/../shm/a", "/dev/../srv/a", "dev/tty", "/devx/a"] {
            assert!(!device("/r", no), "{no}");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `bounded_write` reads each word by its value: a
    // backslash a quote keeps stays, one an unquoted word consumes goes, and without a paired word
    // read a word carrying one withholds
    #[test]
    fn a_word_is_read_by_its_value_and_a_kept_backslash_stays() {
        let kept = || Word::new("'\\.tmp/a'", "\\.tmp/a", "\0SQ");
        let read = [plain_word("touch"), kept()];
        assert_eq!(
            write_words("touch \0SQ", "touch \\.tmp/a", Some(&read)),
            Some((strings(&["touch", "\\.tmp/a"]), vec![]))
        );
        let read = [plain_word("printf"), plain_word("x"), plain_word(">"), kept()];
        assert_eq!(write_words("printf x > \0SQ", "printf x > \\.tmp/a", Some(&read)).map(|p| p.1), Some(strings(&["\\.tmp/a"])));
        let consumed = [plain_word("touch"), Word::new("\\.tmp/a", ".tmp/a", "\\.tmp/a")];
        assert_eq!(write_words("touch \\.tmp/a", "touch \\.tmp/a", Some(&consumed)).map(|p| p.0), Some(strings(&["touch", ".tmp/a"])));
        let spaced = [plain_word("touch"), Word::new(".tmp/a\\ b", ".tmp/a b", ".tmp/a\\ b")];
        assert_eq!(write_words("touch .tmp/a\\ b", "touch .tmp/a\\\x01b", Some(&spaced)).map(|p| p.0), Some(strings(&["touch", ".tmp/a b"])));
        assert_eq!(write_words("touch .tmp/a\\ b", "touch .tmp/a\\\x01b", None), None);
        assert_eq!(write_words("touch \0SQ", "touch \\.tmp/a", Some(&read[..1])), None, "an unpaired read is no read");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the operand grammar's option walk
    #[test]
    fn the_option_walk_reads_clusters_prefixes_and_values() {
        let rm = grammar("rm").unwrap();
        let (o, ops) = parse_opts(&rm, &strings(&["-rf", "--verb", "--", "-x"])).unwrap();
        assert_eq!(o.len(), 3);
        assert_eq!(ops, strings(&["-x"]));
        assert!(parse_opts(&rm, &strings(&["--no-preserve-root", "x"])).is_none());
        assert!(parse_opts(&rm, &strings(&["-rI", "x"])).is_none());
        let touch = grammar("touch").unwrap();
        let (o, ops) = parse_opts(&touch, &strings(&["-cd2020-01-01", ".tmp/a"])).unwrap();
        assert_eq!(o[1], ("-d", Some("2020-01-01".to_string())));
        assert_eq!(ops, strings(&[".tmp/a"]));
        let mv = grammar("mv").unwrap();
        for into in [&["-ft.tmp/d", "a"][..], &["-t", ".tmp/d", "a"], &["--target-directory=.tmp/d", "a"], &["--t", ".tmp/d", "a"]] {
            assert!(parse_opts(&mv, &strings(into)).is_none(), "{:?} names a directory to write into", into);
        }
        let cp = grammar("cp").unwrap();
        assert!(parse_opts(&cp, &strings(&["--preserve=mode", "a", "b"])).is_some());
        assert!(parse_opts(&cp, &strings(&["--parents", "a", "b"])).is_none());
        assert!(parse_opts(&cp, &strings(&["--pa", "a", "b"])).is_none());
        assert!(parse_opts(&cp, &strings(&["--force=1", "a", "b"])).is_none());
    }
}
