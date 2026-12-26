// spec: guard-kit/SPEC.md §The generic ruleset — the spelling rules: a command form the matcher cannot
// resolve, steered to the one it can.
use super::grants::rewrite_granted;
use super::liveness::assigns;
use super::reach::{path_word, revision_route};
use super::{block, command_read, escape_char, literal_call, redirect_values, command_word, git_read, git_walk_of, names_command, passed_read, unread, GitWalk};
use crate::guard::engine::{Cmd, Ctx, Decided, Shell, Verdict};
use crate::guard::host::{knob_scalar_value, same_file};
use crate::guard::reader::View::{SqDqHd, SqDqHdq, SqHdq};
use crate::guard::reader::{DQ_MARK, SQ_MARK};
use crate::guard::text::{grep_q, head_word, trim, trim_end, trim_start, words};
use crate::walk;

// spec: guard-kit/SPEC.md §The generic ruleset — rule `cd_compound`'s PowerShell location commands,
// matched without regard to case; rule `git_mutation_under_producer` reads a call for them too.
pub(super) const PS_LOCATION: &[&str] =
    &["cd", "chdir", "sl", "set-location", "pushd", "push-location", "popd", "pop-location"];

pub fn cd_compound(ctx: &Ctx) -> Decided {
    let cmd = ctx.view(ctx.cmd(), SqDqHd)?;
    if ctx.shell() == Shell::PowerShell {
        let passed = passed_read(ctx, ctx.cmd())?;
        let segs: Vec<(usize, String)> =
            ctx.segments(&cmd).into_iter().enumerate().filter(|(_, s)| !trim(s).is_empty()).collect();
        let hit = segs
            .iter()
            .filter_map(|(i, _)| passed.get(*i).and_then(|ws| ws.first()))
            .find(|w| PS_LOCATION.contains(&w.value.to_ascii_lowercase().as_str()))
            .map(|w| w.spelling.clone());
        if let Some(w) = hit.filter(|_| segs.len() > 1) {
            return block(format!("don't use '{}' in a compound command (cwd drift, and the allowlist can't match the compound — the call costs an out-of-band permission decision). Pass absolute paths, or 'git -C <dir>' for git.", w));
        }
        return Ok(None);
    }
    if !grep_q("[;&|]", &cmd) {
        return Ok(None);
    }
    let named = command_read(ctx, ctx.cmd())?.iter().any(|ws| ws.first().is_some_and(|w| names_command(w, "cd")));
    if named || grep_q("(^|[;&|(])[[:space:]]*cd[[:space:]]", &cmd) {
        return block("don't use 'cd' in a compound command (cwd drift, and the allowlist can't match the compound — the call costs an out-of-band permission decision). Pass absolute paths, or 'git -C <dir>' for git.");
    }
    Ok(None)
}

pub fn git_c_root(ctx: &Ctx) -> Decided {
    let raw = ctx.raw(ctx.cmd())?;
    let cmd = ctx.view(ctx.cmd(), SqDqHd)?;
    let gits = git_read(ctx, ctx.cmd())?;
    let moved = |ws: &Vec<String>| ws.len() > 3 && ws[1] == "-C";
    let root = (cmd.contains("-C") || gits.iter().flatten().any(moved)).then(|| ctx.host().shell_root()).flatten();
    if let Some(pwd) = root {
        let needle = format!("git -C {} ", pwd);
        if cmd.split('\n').any(|l| l.contains(&needle)) || gits.iter().flatten().any(|ws| moved(ws) && ws[2] == pwd) {
            return block(format!("drop 'git -C {} ' — cwd is the repo root, so the bare 'git <subcommand>' form is allowlisted and resolves on the match; the absolute '-C' spelling matches nothing and costs an out-of-band permission decision. Reserve 'git -C <dir>' for a different repo.{}", pwd, revision_route(ctx)));
        }
    }
    let passed = passed_read(ctx, ctx.cmd())?;
    let commands = command_read(ctx, ctx.cmd())?;
    let mut unmodelled = None;
    for (i, seg) in ctx.segments(&cmd).iter().enumerate() {
        if seg.contains('=') {
            if let Some(v) = knob_echo(raw, words(seg).into_iter().map(str::to_string).collect()) {
                return Ok(Some(v.into()));
            }
            let ws = passed.get(i).map_or(&[][..], |ws| ws.as_slice());
            let ws = &ws[ws.iter().take_while(|w| w.value == "command").count()..];
            if let Some((first, rest)) = ws.split_first() {
                let shape = if matches!(first.value.as_str(), "export" | "env") { &first.value } else { &first.live };
                let lifted = std::iter::once(shape.clone()).chain(rest.iter().map(|w| w.live.clone())).collect();
                if let Some(v) = knob_echo(raw, lifted) {
                    return Ok(Some(v.into()));
                }
            }
        }
        let cmdseg = command_word(seg);
        let head = commands.get(i).and_then(|ws| ws.first()).map(|w| w.value.as_str()).filter(|v| v.contains('/'));
        let w = head.unwrap_or_else(|| head_word(&cmdseg));
        if let Some(words) = gits.get(i).and_then(Option::as_ref) {
            match git_walk_of(words, GitWalk::Globals) {
                Ok(Some(globals)) if globals.iter().any(|g| g == "-c") => {
                    return block("drop the 'git -c <key>=<value>' override and run the bare 'git <subcommand>' — a pager or color override has no effect without a terminal, and the bare form is allowlisted and resolves on the match. A '-c' form is never granted: a '-c' key can name a program the subcommand runs (core.pager, core.fsmonitor, core.sshCommand, alias.*), which is also why the harness's matcher does not see through it. If you genuinely need the config override, run it yourself with !<command>.");
                }
                Err(what) if words.iter().any(|w| w == "-c") => unmodelled = unmodelled.or(Some(what)),
                _ => {}
            }
        }
        if !w.contains('/') {
            continue;
        }
        let base = w.rsplit('/').next().unwrap_or(w);
        if matches!(base, "time" | "timeout" | "nice" | "nohup" | "stdbuf") {
            return block(format!("use the bare wrapper name '{b}' rather than '{w}' — the harness's matcher strips a bare '{b}' before it matches, so the wrapped command resolves on its own allowlist entry, while an absolute spelling is matched as itself and costs an out-of-band permission decision. A format option only the binary takes ('/usr/bin/time -f') has no stripped spelling; if you genuinely need it, run it yourself with !<command>.", b = base, w = w));
        }
    }
    unmodelled.map_or(Ok(None), unread)
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `git_c_root`'s arm (d), one skeleton segment at
// a time: the raw command is read only to spell the corrective.
fn knob_echo(raw: &str, ws: Vec<String>) -> Option<Verdict> {
    let mut ws: Vec<&str> = ws.iter().map(String::as_str).collect();
    let mut shape = "lead";
    match ws.first().copied() {
        Some("export") => {
            shape = "export";
            ws.remove(0);
        }
        Some("env") => {
            shape = "env";
            ws.remove(0);
        }
        _ => {}
    }
    let asg: Vec<&str> = ws.iter().copied().take_while(|w| assigns(w)).collect();
    if asg.is_empty() {
        return None;
    }
    let i = asg.len();
    match shape {
        "export" if i != ws.len() => return None,
        "lead" if i >= ws.len() => return None,
        _ => {}
    }
    for w0 in &asg {
        let (name, val) = w0.split_once('=').unwrap_or((w0, ""));
        if [SQ_MARK, DQ_MARK, "$", "`", "\\"].iter().any(|n| val.contains(n)) {
            continue;
        }
        let Some(resolved) = knob_scalar_value(name) else { continue };
        if val != resolved && !(std::path::Path::new(val).exists() && same_file(val, &resolved)) {
            continue;
        }
        // spec: guard-kit/SPEC.md §The generic ruleset — the corrective spells the command back only
        // where the prefix stands in it once: which of two occurrences matched is not known here
        let once = raw.matches(*w0).count() == 1;
        let (mut pre, mut post) = raw.split_once(*w0).map_or_else(
            || (raw.to_string(), String::new()),
            |(a, b)| (a.to_string(), trim_start(b).to_string()),
        );
        let mut w = w0.to_string();
        if shape != "lead" && asg.len() == 1 {
            let tail = trim_end(&pre);
            let cut = tail.rfind([' ', '\t']).map_or(0, |i| i + 1);
            if shape == "export" {
                w = format!("{} {}", &tail[cut..], w0);
                let p = post.strip_prefix("&&").or_else(|| post.strip_prefix(';')).unwrap_or(&post);
                post = trim_start(p).to_string();
            }
            pre = tail[..cut].to_string();
        }
        if post.is_empty() {
            let p = trim_end(&pre);
            let p = p.strip_suffix("&&").unwrap_or(p);
            let p = p.strip_suffix(';').unwrap_or(p);
            pre = trim_end(p).to_string();
        }
        let run = match (once, format!("{pre}{post}")) {
            (true, left) if left.is_empty() => "Nothing is left without it, so drop the call.".to_string(),
            (true, left) => format!("Run it without the prefix: {left}"),
            _ => "Run the same command without that prefix.".to_string(),
        };
        return Some(Verdict::Block(format!("drop the '{w}' prefix — {name} already resolves to '{resolved}', so the prefix buys nothing, and the matcher cannot see past an assignment or an export, so it costs an out-of-band permission decision. {run}")));
    }
    None
}

pub fn scratch_redirect(ctx: &Ctx) -> Decided {
    let cmd = ctx.view(ctx.cmd(), SqDqHd)?;
    let by_value = ctx
        .word_read(ctx.cmd())?
        .and_then(|r| redirect_values(&r, escape_char(ctx)))
        .is_some_and(|ts| ts.iter().any(|t| scratch_name(&path_word(ctx, t))));
    let bare = by_value
        || match ctx.shell() {
            Shell::Bash => {
                grep_q("(^|[[:space:]])([0-9]*|&)>[>&]?[[:space:]]*[^[:space:]/|&]+\\.(err|out|log)([[:space:]]|$)", &cmd)
            }
            // spec: guard-kit/SPEC.md §The generic ruleset — PowerShell's `*` stream operator, and a `\`
            // in the target a path separator.
            Shell::PowerShell => grep_q(
                "(^|[[:space:]])([0-9]*|&|[*])>>?[[:space:]]*[^[:space:]/|&]+\\.(err|out|log)([[:space:]]|$)",
                &cmd.replace('\\', "/"),
            ),
        };
    if bare {
        return block(format!("don't redirect scratch to a bare repo-root filename (e.g. 2> op.err) — it pollutes cwd and risks a 'git add -A'. Send it to a gitignored scratch dir (e.g. {}/<name>.err).", ctx.host().first_scratch()));
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `scratch_redirect`'s bare name, read by value: no
// `/`, and a name ahead of an `.err`, `.out` or `.log` suffix.
fn scratch_name(t: &str) -> bool {
    !t.contains('/') && [".err", ".out", ".log"].iter().any(|s| t.len() > s.len() && t.ends_with(s))
}

pub fn abs_script(ctx: &Ctx) -> Decided {
    let raw = ctx.raw(ctx.cmd())?;
    let cmd = ctx.view(ctx.cmd(), SqDqHd)?;
    let pre = ctx.host().pwd_prefix();
    let bash_pre = format!("bash {}", pre);
    let rest = if let Some(r) = cmd.strip_prefix(&bash_pre) {
        r
    } else if let Some(r) = cmd.strip_prefix(&pre) {
        r
    } else {
        return Ok(None);
    };
    let rest = head_word(rest);
    if !rest.ends_with(".sh") {
        return Ok(None);
    }
    let base = rest.rsplit('/').next().unwrap_or(rest);
    let relcmd = respelled(ctx, raw, &pre);
    for g in &ctx.host().ro_scripts {
        if walk::glob_match(g, base) || walk::glob_match(g, rest) {
            if literal_call("abs_script", raw) && rewrite_granted(ctx, &Cmd::new(relcmd.clone()))? {
                return Ok(Some(Verdict::Rewrite(
                    relcmd,
                    "abs repo read-only script normalized to relative (shell-guard)".to_string(),
                ).into()));
            }
            break;
        }
    }
    if let Some(text) = elsewhere(ctx, rest) {
        return block(text);
    }
    block(format!("use the repo-relative form '{}' (cwd is the repo root) — an allowlist entry is written against the relative spelling, so it is the one that can resolve on the match; the absolute spelling matches nothing and costs an out-of-band permission decision. If you truly need the absolute path, run it yourself with !<command>.", rest))
}

pub fn abs_prefix(ctx: &Ctx) -> Decided {
    let pwd = &ctx.host().pwd;
    let cmd = ctx.view(ctx.cmd(), SqDqHd)?;
    if cmd.starts_with("git ") {
        return Ok(None);
    }
    let needle = ctx.host().pwd_prefix();
    let Some((_, tail)) = cmd.split_once(&needle) else { return Ok(None) };
    if let Some(text) = elsewhere(ctx, path_head(tail)) {
        return block(text);
    }
    block(format!("drop the repo-root absolute prefix '{}/' — cwd is the repo root, so the repo-relative path is allowlisted and resolves on the match; the absolute spelling matches nothing and costs an out-of-band permission decision. If you truly need the absolute path, run it yourself with !<command>.", pwd))
}

// spec: guard-kit/SPEC.md §The rule roster — a path below `$PWD/` as the shell's directory reaches it,
// for rules `abs_script` and `abs_prefix`; both ends are read physically, as a program resolves a `..`
enum Away {
    Root,
    Relative { here: String, rel: String },
    Longer { here: String },
}

fn away(ctx: &Ctx, rest: &str) -> Away {
    let physical = |p: &str| walk::physical_against("", p);
    let (here, root) = (physical(&ctx.host().working_dir()), physical(&ctx.host().pwd));
    if here == root {
        return Away::Root;
    }
    let rel = below_from(&here, &root, rest);
    if rel.len() < ctx.host().pwd_prefix().len() + rest.len() {
        Away::Relative { here, rel }
    } else {
        Away::Longer { here }
    }
}

// spec: guard-kit/SPEC.md §The rule roster — the relative spelling itself: the path as written past the
// directories it shares with `here`, a bare name led by the `./` that runs it as a program
fn below_from(here: &str, root: &str, rest: &str) -> String {
    let (mut up, mut rest) = (walk::relative_to(here, root), rest.trim_start_matches('/'));
    if let Some(below) = walk::rel_under(root, here) {
        let mut dirs: Vec<&str> = below.split('/').collect();
        while let Some(tail) = dirs.first().and_then(|d| rest.strip_prefix(d)).and_then(|r| r.strip_prefix('/')) {
            dirs.remove(0);
            rest = tail.trim_start_matches('/');
        }
        up = vec![".."; dirs.len()].join("/");
    }
    match (up.is_empty(), rest.contains('/')) {
        (true, true) => rest.to_string(),
        (true, false) => format!("./{}", rest),
        _ => format!("{}/{}", up, rest),
    }
}

// spec: guard-kit/SPEC.md §The rule roster — rule `abs_script`'s command with the root's prefix gone, or
// away from the root with each word it opens respelled; a word no relative path shortens stays
fn respelled(ctx: &Ctx, raw: &str, pre: &str) -> String {
    let (mut out, mut left) = (String::new(), raw);
    while let Some((head, tail)) = left.split_once(pre) {
        out.push_str(head);
        let rest = path_head(tail);
        let opens = !out.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'));
        match away(ctx, rest) {
            Away::Root => return raw.replace(pre, ""),
            Away::Relative { rel, .. } if opens => out.push_str(&rel),
            _ => out.extend([pre, rest]),
        }
        left = &tail[rest.len()..];
    }
    out + left
}

// spec: guard-kit/SPEC.md §The rule roster — a path word's text, up to a blank, a quoted span or an
// operator
fn path_head(s: &str) -> &str {
    let ends = |c: char| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '`' | ';' | '|' | '&' | '<' | '>' | '(' | ')');
    &s[..s.find(ends).unwrap_or(s.len())]
}

// spec: guard-kit/SPEC.md §The rule roster — the corrective away from the root, and none at it
fn elsewhere(ctx: &Ctx, rest: &str) -> Option<String> {
    let abs = format!("{}{}", ctx.host().pwd_prefix(), rest);
    match away(ctx, rest) {
        Away::Root => None,
        Away::Relative { here, rel } => Some(format!("use '{rel}' in place of '{abs}' — it is the path relative to the working directory '{here}', where the repo-relative one does not resolve; the absolute spelling matches no allowlist entry and costs an out-of-band permission decision. If you truly need the absolute path, run it yourself with !<command>.")),
        Away::Longer { here } => Some(format!("the path '{abs}' matches no allowlist entry and costs an out-of-band permission decision, and no relative path from the working directory '{here}' is shorter — keep it and run the command yourself with !<command>, or issue the command from the repo root as '{rest}'.")),
    }
}

pub fn expansion(ctx: &Ctx) -> Decided {
    let sqexp = ctx.view(ctx.cmd(), SqHdq)?;
    if grep_q(r"\$\{|\$\(|<\(|\$[A-Za-z_]", &sqexp) {
        return block("avoid shell variables/expansions ($VAR, ${...}, $(...), <(...)) — the harness's matcher refuses every expansion, so no allowlist entry can match the command and it costs an out-of-band permission decision. Inline the literal path, use a relative path, or 'git -C <dir>'. If you genuinely need the expansion, run it yourself with !<command>.");
    }
    let expn = ctx.view(ctx.cmd(), SqDqHdq)?;
    let expn: Vec<String> = expn.split('\n').map(|l| super::unopened(ctx, l)).collect();
    let expn = expn.join("\n");
    if grep_q(
        "(^|[;(]|&&|\\|\\|)[[:space:]]*[A-Za-z_][A-Za-z0-9_]*=[^[:space:];|&]*[[:space:]]*($|;)",
        &expn,
    ) {
        return block("avoid shell variable assignments (NAME=value; ... $NAME) — they defeat allowlist matching, so the call costs an out-of-band permission decision no allowlist entry can pre-empt. Inline the literal value/path at each use site, or 'git -C <dir>'. If you genuinely need it, run it yourself with !<command>.");
    }
    Ok(None)
}

pub fn brace_glyph(ctx: &Ctx) -> Decided {
    let raw = ctx.raw(ctx.cmd())?;
    let sq = ctx.view(ctx.cmd(), SqDqHd)?;
    if !sq.contains('{') {
        return Ok(None);
    }
    let resid = sq.replace("{}", "");
    if !resid.contains('{') && !resid.contains('}') {
        let rw = raw.replace("{}", "'{}'");
        if literal_call("brace_glyph", raw) && rewrite_granted(ctx, &Cmd::new(rw.clone()))? {
            return Ok(Some(Verdict::Rewrite(
                rw,
                "bare {} placeholder single-quoted so the harness matcher passes it (shell-guard)".to_string(),
            ).into()));
        }
        return block("quote each bare {} placeholder yourself, spelling it '{}' — the harness's matcher refuses a bare '{' glyph, and this guard rewrites the placeholder silently only when the rewritten command is allowlisted and stays inside its grant's path slots, which this one does not. The quoted spelling passes the same literal {} to the command, and the call then reaches the harness's own permission decision. If you genuinely need the bare form, run it yourself with !<command>.");
    }
    if sq.split('\n').any(|l| l.contains("@{")) {
        return block("spell out the git-ref shorthand '@{...}' — the harness's matcher refuses the '{' glyph, so the call costs an out-of-band permission decision. Use 'origin/<branch>..HEAD' for '@{u}..', or the resolved ref/hash for a reflog form.");
    }
    if grep_q(r"\{[^}]*(,|\.\.)[^}]*\}", &sq) {
        return block("write out the brace expansion '{a,b}'/'{a..b}' — the harness's matcher refuses the '{' glyph and no allowlist entry can match around it, so the call costs an out-of-band permission decision. Spell the members (e.g. 'mkdir -p a/b a/c') or use a loop for a long range.");
    }
    block("quote the '{' if it's literal (an unquoted awk/sed program), or write it out if it expands — the harness's matcher refuses every bare '{' glyph before allowlist matching, so the call is decided out of band. A brace inside quotes of either kind, or in a heredoc body, is already inert and never reaches this block.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_spelled_from_the_directory_the_shell_stands_in() {
        for (here, rest, want) in [
            ("/r/sub", "scripts/x.sh", "../scripts/x.sh"),
            ("/r/sub", "sub/scripts/x.sh", "scripts/x.sh"),
            ("/r/sub", "sub//scripts/x.sh", "scripts/x.sh"),
            ("/r/sub", "sub/x.sh", "./x.sh"),
            ("/r/sub/deep", "sub/x.sh", "../x.sh"),
            ("/r/sub/deep", "x.sh", "../../x.sh"),
            ("/r/sub", "subway/x.sh", "../subway/x.sh"),
            ("/r/sub", "sub", "../sub"),
            ("/r/sub", "", "../"),
            ("/r/sub", "/x.sh", "../x.sh"),
            ("/other/sub", "x.sh", "../../r/x.sh"),
        ] {
            assert_eq!(below_from(here, "/r", rest), want, "{here} {rest}");
        }
    }

    #[test]
    fn a_path_word_ends_at_a_blank_a_quote_or_an_operator() {
        for (s, want) in [("a/b.md c", "a/b.md"), ("a\"", "a"), ("a;b", "a"), ("a\u{1}b", "a"), ("a|b", "a"), ("a", "a"), ("", "")] {
            assert_eq!(path_head(s), want, "{s:?}");
        }
    }
}
