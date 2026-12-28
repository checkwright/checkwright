// spec: guard-kit/SPEC.md §The generic ruleset — the rules that judge what a command reaches: a
// history rewrite, a tracked deletion, a scratch body, a wrapped payload, the main checkout.
use super::{
    assigning_printf, block, command_read, command_word, escape_char, git_read, passed_read, git_walk_of, has_expansion, unread, inert_target, is_banner, is_ro_segment,
    lead_keyword, moves_repository, names_command, names_git, past_wrappers, pipe_members, plain_word, program_bearing, ro_forms_clear, ro_forms_declared, segment_core, shell_backgrounds, GitWalk,
};
use crate::guard::shape::assigns;
use crate::guard::engine::{Cmd, Ctx, Decided, Fault, Shell, Verdict};
use crate::guard::host::{rooted, under, Source};
use crate::guard::powershell;
use crate::guard::reader::View::{Hdq, SqDqHd, SqHdq};
use crate::guard::reader::{Word, DQ_MARK, SQ_MARK};
use crate::guard::text::{self, grep_q, head_word, trim_start, unsentinel, words};
use crate::guard::untrusted::{Row, Takes};
use super::bundle::option_of;
use std::borrow::Cow;

pub fn git_rewrite(ctx: &Ctx) -> Decided {
    let carries = |ws: &[String], opts: &[&str]| {
        ws.iter().any(|w| {
            opts.iter().any(|o| w.strip_prefix(o).is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')))
        })
    };
    let mut unmodelled = None;
    let rewrites = git_read(ctx, ctx.cmd())?.iter().flatten().any(|words| {
        let ws = match git_walk_of(words, GitWalk::Args) {
            Ok(ws) => ws.unwrap_or_default(),
            Err(what) => {
                if words.iter().any(|w| w == "commit" || w == "reset") {
                    unmodelled.get_or_insert(what);
                }
                return false;
            }
        };
        match ws.first().map(String::as_str) {
            Some("commit") => carries(&ws[1..], &["-F", "--file", "--amend"]),
            Some("reset") => carries(&ws[1..], &["--soft"]),
            _ => false,
        }
    });
    if (!rewrites && unmodelled.is_none()) || refused(ctx, ctx.cmd())? {
        return Ok(None);
    }
    if let (false, Some(what)) = (rewrites, unmodelled) {
        return unread(what);
    }
    Ok(Some(Verdict::Advise("re-verify volatile git state before this history rewrite (DOCTRINE.md: Re-verify volatile state before a git history rewrite): confirm HEAD with 'git log --oneline -3' before an amend or squash; after a 'git reset --soft' re-stage and verify staged content with 'git show :<path>' before committing (the soft reset keeps the old index snapshot); carry the message in the command ('-m', or '-F -' from a heredoc) — a scratch message file may be another session's, and a leftover lands the wrong message with exit 0; if you must use a file, write it in this same command and read the result back with 'git log -1 --format=%B'; and rewrite the message when amending so it states the combined change.".to_string()).into()))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `commit_only_paths`'s long options of `git commit`,
// each resolved by git's unambiguous-prefix rule; the first group takes a separate value.
const COMMIT_VALUED: &[&str] = &[
    "message",
    "file",
    "reuse-message",
    "reedit-message",
    "template",
    "author",
    "date",
    "fixup",
    "squash",
    "cleanup",
    "trailer",
    "pathspec-from-file",
];
const COMMIT_FLAGS: &[&str] = &[
    "all",
    "include",
    "only",
    "quiet",
    "verbose",
    "reset-author",
    "short",
    "branch",
    "porcelain",
    "long",
    "null",
    "signoff",
    "verify",
    "allow-empty",
    "allow-empty-message",
    "edit",
    "amend",
    "post-rewrite",
    "pathspec-file-nul",
    "untracked-files",
    "gpg-sign",
    "dry-run",
    "status",
    "patch",
    "interactive",
];

enum CommitLong {
    Valued(&'static str),
    Flag(&'static str),
}

fn commit_long(name: &str) -> Option<CommitLong> {
    let exact = COMMIT_VALUED.iter().map(|n| CommitLong::Valued(n)).chain(COMMIT_FLAGS.iter().map(|n| CommitLong::Flag(n)));
    let full = |o: &CommitLong| match o {
        CommitLong::Valued(n) | CommitLong::Flag(n) => *n,
    };
    let mut hits: Vec<CommitLong> = Vec::new();
    for o in exact {
        if full(&o) == name {
            return Some(o);
        }
        if full(&o).starts_with(name) {
            hits.push(o);
        }
    }
    (hits.len() == 1).then(|| hits.remove(0))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `commit_only_paths`'s test on a commit's words: true
// when it takes the whole index, the word where one cannot be read without guessing.
fn commits_whole_index(args: &[String]) -> Result<bool, String> {
    let (mut paths, mut whole, mut skip, mut ends) = (false, false, false, false);
    let mut i = 0usize;
    while i < args.len() {
        let w = args[i].as_str();
        i += 1;
        if std::mem::take(&mut skip) {
            continue;
        }
        if ends {
            paths = true;
            continue;
        }
        if w == "--" {
            ends = true;
            continue;
        }
        if let Some(long) = w.strip_prefix("--") {
            let (name, attached) = match long.split_once('=') {
                Some((n, _)) => (n, true),
                None => (long, false),
            };
            if name.starts_with("no-") {
                continue;
            }
            match commit_long(name).ok_or_else(|| format!("the git commit option '{}'", w))? {
                CommitLong::Valued(n) => {
                    if n == "pathspec-from-file" {
                        paths = true;
                    }
                    skip = !attached;
                }
                CommitLong::Flag("all" | "include") => whole = true,
                CommitLong::Flag(_) => {}
            }
            continue;
        }
        if let Some(bundle) = w.strip_prefix('-').filter(|b| !b.is_empty()) {
            for (k, letter) in bundle.char_indices() {
                match letter {
                    'a' | 'i' => whole = true,
                    'o' | 'q' | 'v' | 's' | 'n' | 'e' | 'z' | 'p' => {}
                    'u' | 'S' => break,
                    'm' | 'F' | 'C' | 'c' | 't' => {
                        skip = k + 1 == bundle.len();
                        break;
                    }
                    _ => return Err(format!("the git commit option '{}'", w)),
                }
            }
            continue;
        }
        paths = true;
    }
    Ok(whole || !paths)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `commit_only_paths`: a `git add` and, after it, a
// commit of the whole index, in one call.
pub fn commit_only_paths(ctx: &Ctx) -> Decided {
    let c = ctx.cmd();
    let live = ctx.view(c, SqHdq)?;
    let declines = match ctx.shell() {
        Shell::Bash => has_expansion(&live),
        Shell::PowerShell => live.contains('$'),
    };
    if declines {
        return Ok(None);
    }
    let mut added = false;
    let read = git_read(ctx, c)?;
    let gits: Vec<&Vec<String>> = read.iter().flatten().collect();
    let mut unmodelled = None;
    for words in &gits {
        let ws = match git_walk_of(words, GitWalk::Args) {
            Ok(Some(ws)) => ws,
            Ok(None) => continue,
            Err(what) => {
                if gits.len() > 1 && gits.iter().flat_map(|g| g.iter()).any(|w| w == "commit") {
                    unmodelled = unmodelled.or(Some(what));
                }
                continue;
            }
        };
        match ws.first().map(String::as_str) {
            Some("add") => added = true,
            Some("commit") if added => match commits_whole_index(&ws[1..]) {
                Ok(true) => {
                    return block("don't stage with 'git add' and then commit the whole index in one call — a pathless 'git commit', or one carrying -a or -i, commits everything staged, so a path a concurrent session staged in this shared index rides your commit under your message. Name the paths: 'git commit -o <path>… -m '<msg>'' commits exactly those paths whatever else is staged; a new file is 'git add'ed first, in this same call or its own. A lone pathless 'git commit' is untouched. If you genuinely mean the whole index, run it yourself with !<command>.");
                }
                Ok(false) => {}
                Err(what) => unmodelled = unmodelled.or(Some(what)),
            },
            _ => {}
        }
    }
    unmodelled.map_or(Ok(None), unread)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `git_stash`'s verb read: whether the word after
// `stash` names a form that rewrites the working tree or the index; `None` on a verb git's own set
// does not carry.
fn stash_rewrites(verb: Option<&str>) -> Option<bool> {
    match verb {
        None | Some("push" | "save" | "pop" | "apply" | "branch") => Some(true),
        Some(v) if v.starts_with('-') => Some(true),
        Some("list" | "show" | "create" | "store" | "drop" | "clear") => Some(false),
        Some(_) => None,
    }
}

// spec: guard-kit/SPEC.md §The rule roster — rule `git_stash`: a tree-rewriting stash where the
// session's working tree is the main checkout.
pub fn git_stash(ctx: &Ctx) -> Decided {
    let c = ctx.cmd();
    if ctx.expands(c, Hdq, has_expansion)? {
        return Ok(None);
    }
    let main = || ctx.host().roots().main.is_empty();
    let mut unmodelled = None;
    for passed in git_read(ctx, c)?.iter().flatten() {
        let globals = match git_walk_of(passed, GitWalk::Globals) {
            Ok(Some(globals)) => globals,
            Ok(None) => continue,
            Err(what) => {
                if passed.iter().any(|w| w == "stash") {
                    unmodelled = unmodelled.or(Some(what));
                }
                continue;
            }
        };
        if globals.iter().any(|g| moves_repository(g)) {
            continue;
        }
        let ws = git_walk_of(passed, GitWalk::Args).ok().flatten().unwrap_or_default();
        if ws.first().map(String::as_str) != Some("stash") {
            continue;
        }
        match stash_rewrites(ws.get(1).map(String::as_str)) {
            Some(true) => {}
            Some(false) => continue,
            None => {
                unmodelled = unmodelled.or_else(|| ws.get(1).map(|v| format!("the stash verb '{}'", v)));
                continue;
            }
        }
        let h = ctx.host();
        if !main() {
            return Ok(None);
        }
        let form = ws.get(1).filter(|v| !v.starts_with('-')).map_or("git stash".to_string(), |v| format!("git stash {}", v));
        return block(format!("don't run '{form}' on the main checkout — a stash rewrites the working tree and the index every session in this checkout stands on: it takes every uncommitted edit in the tree, a concurrent session's among them, out from under it and puts them back at a moment that session did not choose. Two exits: to read or build another revision, 'git worktree add {home}/<name> <rev>', removed with 'git worktree remove {home}/<name>' when done; to set your own edits aside, commit them, naming their paths ('git commit -o <path>… -m '<msg>''). 'git stash list', 'show', 'create', 'store', 'drop' and 'clear' are untouched, and so is every stash from a linked worktree, which has an index and files of its own. If you genuinely need the stash, run it yourself with !<command>.", form = form, home = h.first_scratch()));
    }
    match unmodelled {
        Some(what) if main() => unread(what),
        _ => Ok(None),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `rm_tracked`'s test, a block for it and a
// predicate for rule `bounded_wait`'s arm (B): the first refusal, or none.
pub fn rm_tracked_reach(ctx: &Ctx, c: &Cmd) -> Result<Option<String>, Fault> {
    rm_tracked_noting(ctx, c, &mut None)
}

// spec: guard-kit/SPEC.md §The unread posture — the walk, noting the first construct it could not
// read on a deletion it reached.
fn rm_tracked_noting(ctx: &Ctx, c: &Cmd, unmodelled: &mut Option<String>) -> Result<Option<String>, Fault> {
    if ctx.expands(c, Hdq, has_expansion)? {
        return Ok(None);
    }
    let s = ctx.view(c, SqDqHd)?;
    let gits = git_read(ctx, c)?;
    let commands = command_read(ctx, c)?;
    let words = ctx.word_read(c)?;
    for (i, seg) in ctx.segments(&s).iter().enumerate() {
        let seg = trim_start(seg);
        if let Some(passed) = gits.get(i).and_then(Option::as_ref) {
            let ws = match git_walk_of(passed, GitWalk::Args) {
                Ok(Some(ws)) => ws,
                Ok(None) => continue,
                Err(what) => {
                    if unmodelled.is_none() && passed.iter().any(|w| w == "rm") {
                        *unmodelled = Some(what);
                    }
                    continue;
                }
            };
            if ws.first().map(String::as_str) != Some("rm") {
                continue;
            }
            for w in &ws[1..] {
                if w == "--" {
                    break;
                }
                let force = matches!(w.as_str(), "--f" | "--fo" | "--for" | "--forc" | "--force")
                    || (w.len() >= 2 && w.starts_with('-') && !w[1..].starts_with('-') && w[1..].contains('f'));
                if force {
                    return Ok(Some(format!("don't force a 'git rm' with '{}' — the force flag is the one spelling of 'git rm' that destroys uncommitted work, silently when a committed grant matches it. Three exits: drop the flag, since 'git rm' refuses a file with local modifications and says so; use 'git rm --cached <path>' to untrack the file and keep it; or, where the loss is intended, run it yourself with !<command>.", w)));
                }
            }
            continue;
        }
        let ps = ctx.shell() == Shell::PowerShell;
        if !ps {
            let Some((head, args)) = commands.get(i).and_then(|ws| ws.split_first()) else { continue };
            if !names_command(head, "rm") {
                continue;
            }
            let args = args.iter().filter(|w| !w.value.starts_with('-'));
            let operands: Vec<Operand> = if words.is_some() {
                args.filter_map(|w| {
                    let o = bash_operand(w);
                    if o.is_none() && unmodelled.is_none() {
                        *unmodelled = Some(format!("the operand '{}'", w.spelling));
                    }
                    o
                })
                .collect()
            } else {
                args.map(|w| Operand { test: w.value.clone(), glob: false, value: w.value.clone(), spelling: w.value.clone() })
                    .collect()
            };
            if let Some(m) = first_tracked(ctx, operands, &head.value) {
                return Ok(Some(m));
            }
            continue;
        }
        let skel = head_word(seg);
        let read = words.as_ref().and_then(|w| w.get(i)).filter(|ws| ws.first().is_some_and(|w| w.live == skel));
        let word = read.and_then(|ws| ws.first()).map_or(skel, |w| w.spelling.as_str());
        let value = read.and_then(|ws| ws.first()).map_or(skel, |w| w.value.as_str());
        if !PS_DELETE.contains(&value.to_ascii_lowercase().as_str()) {
            continue;
        }
        let operands: Vec<Operand> = match read {
            Some(ws) => match ps_delete_paths(&ws[1..]) {
                Some(p) => p
                    .into_iter()
                    .map(|(path, spelling)| {
                        let value = path.replace('\\', "/");
                        Operand { test: format!(":(glob){}", value), glob: true, value, spelling }
                    })
                    .collect(),
                None => continue,
            },
            None => {
                let bare: Vec<Word> = text::all_words(&seg[word.len()..]).into_iter().map(plain_word).collect();
                match ps_delete_paths(&bare) {
                    Some(p) => p
                        .into_iter()
                        .map(|(path, spelling)| Operand { test: path.clone(), glob: false, value: path, spelling })
                        .collect(),
                    None => continue,
                }
            }
        };
        if let Some(m) = first_tracked(ctx, operands, word) {
            return Ok(Some(m));
        }
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `rm_tracked`'s steer for the first operand naming a
// tracked path, or a directory holding one.
fn first_tracked(ctx: &Ctx, operands: Vec<Operand>, word: &str) -> Option<String> {
    let h = ctx.host();
    for o in operands {
        let dir = if h.tracked(&o.test) {
            std::path::Path::new(&h.lexical(&o.value)).is_dir()
        } else if o.glob && h.tracked(&format!("{}/**", o.test)) {
            true
        } else {
            continue;
        };
        return Some(rm_steer(&o, word, dir));
    }
    None
}

// spec: guard-kit/SPEC.md §The rule roster — rule `rm_tracked`'s operand: the pathspec the tracked
// test takes, whether it is a glob, the path the shell passes and the word the steer prints.
struct Operand {
    test: String,
    glob: bool,
    value: String,
    spelling: String,
}

// spec: guard-kit/SPEC.md §The rule roster — rule `rm_tracked`'s bash operand: a literal one by its
// value, a bare glob as the shell expands it, and none for a mixed word or a literal git would read
// as a pattern.
fn bash_operand(w: &Word) -> Option<Operand> {
    const GLOB: [char; 3] = ['*', '?', '['];
    let mut live_glob = false;
    let mut held = false;
    for ch in w.live.chars() {
        if std::mem::take(&mut held) {
            continue;
        }
        held = ch == '\\';
        live_glob |= GLOB.contains(&ch);
    }
    let test = if !live_glob {
        if w.value.contains(GLOB) || w.value.starts_with(':') {
            return None;
        }
        format!(":(literal){}", w.value)
    } else if w.live.contains(['\0', '\\']) {
        return None;
    } else {
        format!(":(glob){}", w.value)
    };
    Some(Operand { test, glob: live_glob, value: w.value.clone(), spelling: w.spelling.clone() })
}

// spec: guard-kit/SPEC.md §The rule roster — rule `rm_tracked`'s steer prints the operand as the
// command spelled it; a directory takes `-r`, without which `git rm` refuses it.
fn rm_steer(o: &Operand, word: &str, dir: bool) -> String {
    let form = if dir { "git rm -q -r" } else { "git rm -q" };
    format!("don't delete the git-tracked path '{v}' with a bare '{w}' — use '{f} {a}': it removes the path and stages exactly that deletion in one motion, so no later 'git add -A' is needed to pick it up (which risks staging a concurrent session's foreign path). An '{w}' of an untracked or gitignored path is untouched. If you genuinely need {w}, run it yourself with !<command>.", v = o.value, a = o.spelling, w = word, f = form)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_git_base(ws: impl IntoIterator<Item = LocalWord>, shell: Shell) -> Vec<(String, Option<String>)> {
        with_arg_at(ws, shell).into_iter().map(|(w, base, _)| (w, base)).collect()
    }

    // spec: guard-kit/SPEC.md §The rule roster — a `GUARD_KIT_NONPATH_ARGS` token waives a word only
    // in its own shape: after its exact flag, as a declared `--long=` value, or at its position with no
    // `-`-led word ahead; a token of no listed shape, or another command word, waives nothing
    #[test]
    fn a_nonpath_declaration_waives_only_its_declared_places() {
        let decl = vec![("gh".to_string(), "--repo -R -xy pos:3 pos:0 repo".to_string())];
        let waived = |c: &str, w: &str| {
            let read = with_arg_at(c.split(' ').map(|x| LocalWord::new(x.to_string(), false, x, '\\')), Shell::Bash);
            let (_, _, at) = read.iter().find(|(x, _, _)| x == w).expect("the word is read");
            nonpath(&decl, at, w)
        };
        for (c, w) in [
            ("gh pr view --repo o/r", "o/r"),
            ("gh pr view --repo=o/r", "--repo=o/r"),
            ("gh pr list -R o/r", "o/r"),
            ("gh x -xy o/r", "o/r"),
            ("gh repo view o/r", "o/r"),
            ("GH_X=1 gh repo view o/r", "o/r"),
        ] {
            assert!(waived(c, w), "{}", c);
        }
        for (c, w) in [
            ("gh -q repo view o/r", "o/r"),
            ("gh pr view --rep o/r", "o/r"),
            ("gh pr view --repox=o/r", "--repox=o/r"),
            ("gh repo o/r", "o/r"),
            ("gh repo view x o/r", "o/r"),
            ("hub pr view --repo o/r", "o/r"),
            ("/usr/bin/gh pr view --repo o/r", "o/r"),
        ] {
            assert!(!waived(c, w), "{}", c);
        }
    }

    fn word(spelling: &str, value: &str, live: &str) -> Word {
        Word::new(spelling, value, live)
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — `-p` clusters and `--` still run the command,
    // `-v`, `-V` and any other option run nothing
    #[test]
    fn a_command_lead_passes_only_its_running_options() {
        let ws = |c: &str| c.split(' ').map(|w| word(w, w, w)).collect::<Vec<_>>();
        assert_eq!(command_head(&ws("bash -c x")), Some(0));
        assert_eq!(command_head(&ws("command -p bash -c x")), Some(2));
        assert_eq!(command_head(&ws("command -pp -- bash")), Some(3));
        assert_eq!(command_head(&ws("command -- -v")), Some(2));
        assert_eq!(command_head(&ws("command command -p bash")), Some(3));
        assert_eq!(command_head(&ws("command -v bash")), None);
        assert_eq!(command_head(&ws("command -pV bash")), None);
        assert_eq!(command_head(&ws("command -x bash")), None);
    }

    // spec: guard-kit/SPEC.md §The rule roster — the wrapper reader's head is the first word handed,
    // read by its last path component, and the `-c` operand only where `-c` is the next word
    #[test]
    fn the_wrapper_reader_heads_on_the_first_word_handed() {
        let ws = |c: &str| c.split(' ').map(|w| word(w, w, w)).collect::<Vec<_>>();
        let read = |c: &str| wrapper_c(&ws(c)).map(|(s, op)| (s.to_string(), op.map(|o| o.iter().map(|w| w.value.clone()).collect::<Vec<_>>())));
        assert_eq!(read("bash -c x y"), Some(("bash".to_string(), Some(vec!["x".to_string(), "y".to_string()]))));
        assert_eq!(read("/bin/sh -c"), Some(("sh".to_string(), Some(vec![]))));
        assert_eq!(read("bash -e -c x"), Some(("bash".to_string(), None)));
        assert_eq!(read("command bash -c x"), None);
        assert_eq!(read("zsh -c x"), None);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a word is cut at each redirect glued behind it, and a word that
    // opens with one is cut at the next alone
    #[test]
    fn a_word_is_cut_at_each_redirect_glued_behind_it() {
        for (live, parts) in [
            ("a", &["a"][..]),
            ("a>b", &["a", ">b"]),
            ("/r/a>>/dev/null", &["/r/a", ">>/dev/null"]),
            ("a>b<c", &["a", ">b", "<c"]),
            ("a&>b", &["a", "&>b"]),
            ("a>&2", &["a", ">&2"]),
            ("a>|b", &["a", ">|b"]),
            (">b", &[">b"]),
            ("2>b", &["2>b"]),
            ("2>&1", &["2>&1"]),
            ("*>b", &["*>b"]),
            (">b>c", &[">b", ">c"]),
            ("a\\>b", &["a\\>b"]),
            ("a>", &["a", ">"]),
            (">>", &[">>"]),
        ] {
            let at = glued_redirects(live, '\\');
            let ends = at.iter().copied().chain([live.len()]);
            let got: Vec<&str> = std::iter::once(0).chain(at.iter().copied()).zip(ends).map(|(from, to)| &live[from..to]).collect();
            assert_eq!(got, parts, "{live:?}");
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — after `git -C <dir>` a relative word resolves
    // against that dir, a redirect target against the shell's own directory, glued to its operator or
    // standing after a bare one
    #[test]
    fn a_redirect_target_keeps_the_shell_directory_after_git_c() {
        let read = |c: &str| {
            let mut t = Targets::default();
            with_git_base(c.split(' ').map(|w| {
                let cut = redirect_head(w);
                let target = t.next(cut, w.len());
                LocalWord::new(w[cut..].to_string(), target, w, '`')
            }), Shell::Bash)
        };
        let base = |c: &str, w: &str| read(c).into_iter().find(|(x, _)| x == w).map(|(_, b)| b);
        assert_eq!(base("git -C /m/t add sub/x", "sub/x"), Some(Some("/m/t".into())));
        assert_eq!(base("git -C /m/t status >docs/out", "docs/out"), Some(None));
        assert_eq!(base("git -C /m/t status > docs/out", "docs/out"), Some(None));
        assert_eq!(base("git -C /m/t log 2>>err/log", "err/log"), Some(None));
        assert_eq!(base("git -C /m/t apply <in/p", "in/p"), Some(None));
        assert_eq!(base("git -C /m/t status >docs/out sub/x", "sub/x"), Some(Some("/m/t".into())));
        assert_eq!(base("git -C /m/t -C u add sub/x", "sub/x"), Some(Some("/m/t/u".into())));
        assert_eq!(base("git.exe -C /m/t add sub/x", "sub/x"), Some(Some("/m/t".into())));
        assert_eq!(base("/usr/bin/git -C /m/t add sub/x", "sub/x"), Some(Some("/m/t".into())));
        assert_eq!(base("GIT -C /m/t add sub/x", "sub/x"), Some(None));
        assert_eq!(base("git -C /m/t add >|out sub/x", "sub/x"), Some(Some("/m/t".into())));
        assert_eq!(base("git -C /m/t add >| out sub/x", "sub/x"), Some(Some("/m/t".into())));
        assert_eq!(base("git -C /m/t add >| out sub/x", "out"), Some(None));
        for ended in [
            "git -C /m/t status ; touch sub/x", "git -C /m/t status; touch sub/x", "git -C /m/t status;touch sub/x",
            "git -C /m/t status ;touch sub/x", "git -C /m/t; touch sub/x", "git -C /m/t status&& touch sub/x",
            "git -C /m/t status| tee sub/x", "git -C /m/t log 2>&1; touch sub/x", "git -C /m/t log >/o; touch sub/x",
            "git -C /m/t log > /o; touch sub/x", "git; cp -C /m/t sub/x", "git -C /m/t a\\; touch sub/x",
        ] {
            assert_eq!(base(ended, "sub/x"), Some(None), "{}", ended);
        }
        for held in ["git -C /m/t add `; sub/x", "git -C /m/t add a`; sub/x", "git -C /m/t log 2>&1 sub/x", "cd /o;git -C /m/t add sub/x"] {
            assert_eq!(base(held, "sub/x"), Some(Some("/m/t".into())), "{}", held);
        }
        let ps = with_git_base("Git.EXE -C /m/t add sub/x".split(' ').map(|w| LocalWord::new(w.to_string(), false, w, '`')), Shell::PowerShell);
        assert_eq!(ps.last(), Some(&("sub/x".to_string(), Some("/m/t".to_string()))));
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a `cd` moves the shell for the commands it chains to
    // by `;` or `&&`, run on no condition, piped nowhere and in the foreground; an `env -C <dir>` in any
    // spelling moves its own command; each directory is read against the last
    #[test]
    fn a_cd_moves_the_commands_it_chains_to_and_env_c_its_own() {
        let base = |c: &str| {
            let mut t = Targets::default();
            let read = with_git_base(c.split(' ').map(|w| {
                let cut = redirect_head(w);
                let target = t.next(cut, w.len());
                LocalWord::new(w[cut..].to_string(), target, w, '`')
            }), Shell::Bash);
            read.into_iter().find(|(x, _)| x == "sub/x").and_then(|(_, b)| b)
        };
        for (moved, dir) in [
            ("cd /r; touch sub/x", "/r"), ("cd /r && touch sub/x", "/r"), ("cd /r;touch sub/x", "/r"),
            ("cd r && touch sub/x", "r"), ("cd /r && cd s && touch sub/x", "/r/s"), ("cd -P /r; touch sub/x", "/r"),
            ("cd -- /r; touch sub/x", "/r"), ("cd /r; ls; touch sub/x", "/r"), ("A=1 cd /r; touch sub/x", "/r"),
            ("cd /r; git -C s add sub/x", "/r/s"), ("true && cd /r && touch sub/x", "/r"),
            ("env -C /r sh sub/x", "/r"), ("env -C/r sh sub/x", "/r"), ("env --chdir=/r sh sub/x", "/r"),
            ("env --chdir /r sh sub/x", "/r"), ("env -i -C /r sh sub/x", "/r"), ("env -iC /r sh sub/x", "/r"),
            ("env -C /r A=1 sh sub/x", "/r"), ("/usr/bin/env -C /r sh sub/x", "/r"),
            ("env -C /r git -C s add sub/x", "/r/s"), ("cd /r; env -C s sh sub/x", "/r/s"),
            ("cd /r; git -C /m status >sub/x", "/r"),
        ] {
            assert_eq!(base(moved).as_deref(), Some(dir), "{}", moved);
        }
        for kept in [
            "cd /r | touch sub/x", "cd /r & touch sub/x", "cd /r& touch sub/x", "true | cd /r; touch sub/x",
            "cd /r || touch sub/x", "true && cd /r; touch sub/x", "false || cd /r; touch sub/x",
            "true && cd /r && ls; touch sub/x", "cd; touch sub/x", "cd -; touch sub/x", "cd ~; touch sub/x",
            "cd /r s; touch sub/x", "echo cd /r; touch sub/x", "env -u -C sh sub/x", "env -S -C /r sh sub/x",
            "env sh -C /r sub/x", "env -C /r sh a; touch sub/x", "env -C /r sh a >sub/x",
            "env A=1 -C /r sh sub/x",
        ] {
            assert_eq!(base(kept), None, "{}", kept);
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — where a word's operators stand and the text after
    // its last one, an escaped or redirecting one none, the escape read before the redirect
    #[test]
    fn a_live_operator_alone_ends_a_command() {
        let scan = |w: &str| {
            let (op, next, _) = operators(w, '\\');
            (op, next)
        };
        let end = |w: &str| operators(w, '\\').2;
        let after = |w: &str| scan(w).1;
        assert_eq!(after("x;"), Some("".into()));
        assert_eq!(after("x;y|git"), Some("git".into()));
        assert_eq!(after("&&"), Some("".into()));
        assert_eq!(after("2>&1&"), Some("".into()));
        assert_eq!(after("a\\;b"), None);
        assert_eq!(after("a\\\\;b"), Some("b".into()));
        assert_eq!(after("2>&1"), None);
        assert_eq!(after("&>f"), None);
        assert_eq!(after(">|f"), None);
        assert_eq!(after("x"), None);
        assert_eq!(scan("\\>&"), (Op::Tail, Some("".into())));
        assert_eq!(scan("\\>|x"), (Op::Inner, Some("x".into())));
        assert_eq!(scan("\\;"), (Op::Absent, None));
        assert_eq!(scan("x\\;"), (Op::Absent, None));
        assert_eq!(scan(";"), (Op::Lone, Some("".into())));
        assert_eq!(scan("&&"), (Op::Lone, Some("".into())));
        assert_eq!(scan("x;"), (Op::Tail, Some("".into())));
        assert_eq!(scan(";x"), (Op::Inner, Some("x".into())));
        assert_eq!(scan("x|&"), (Op::Tail, Some("".into())));
        assert_eq!(scan("x&&>f"), (Op::Inner, Some(">f".into())));
        assert_eq!(operators("x`;", '`').0, Op::Absent);
        assert_eq!(operators("x\\;", '`').0, Op::Tail);
        let ends = [("x;", End::Seq), ("&&", End::And), ("x||", End::Or), ("x|", End::Pipe), ("x|&", End::Pipe), ("x&", End::Back)];
        for (w, e) in ends {
            assert_eq!(end(w), e, "{}", w);
        }
        assert_eq!(end("x;y|git"), End::Back, "several commands end in one word");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — an operator ending a dropped remote command still
    // ends the walk of the words kept ahead of it
    #[test]
    fn a_dropped_remote_word_still_ends_its_command() {
        let words = "ssh git -C /m/t h1 uptime; touch sub/x".split(' ').map(|w| LocalWord::new(w.to_string(), false, w, '`'));
        let read = with_git_base(local_words(&|line: &str| line.to_string(), words), Shell::Bash);
        assert_eq!(read.last(), Some(&("sub/x".to_string(), None)));
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — an ssh at a segment's head keeps its options, their
    // arguments, its destination and its redirect targets, and drops its remote command, quoted or not
    #[test]
    fn an_ssh_remote_command_is_no_local_path_word() {
        let (reader, _) = crate::guard::reader_for(crate::hook::binding::TOOL_BASH).expect("the Bash tool has a reader");
        let strip = |line: &str| reader.harness_view(line).to_string();
        let read = |ws: &[(&str, &str)]| {
            let mut t = Targets::default();
            local_words(&strip, ws.iter().map(|(w, live)| {
                let cut = redirect_head(live);
                let target = t.next(cut, live.len());
                LocalWord::new(w[cut..].to_string(), target, live, '\\')
            }))
            .into_iter()
            .map(|w| w.text)
            .collect::<Vec<_>>()
        };
        let kept = |ws: &[&str]| read(&ws.iter().map(|w| (*w, if w.contains(' ') { "q" } else { *w })).collect::<Vec<_>>());
        assert_eq!(kept(&["ssh", "-n", "h1", "cd /var/log/app && tail -n 5 x.log"]), ["ssh", "-n", "h1"]);
        assert_eq!(kept(&["ssh", "-n", "h1", "tail -n 5 /var/log/app/x.log"]), ["ssh", "-n", "h1"]);
        assert_eq!(kept(&["ssh", "-n", "h1", "tail", "-n", "5", "/var/log/app/x.log"]), ["ssh", "-n", "h1"]);
        assert_eq!(kept(&["/usr/bin/ssh", "-oBatchMode=yes", "h1", "cat", "docs/x"]), ["/usr/bin/ssh", "-oBatchMode=yes", "h1"]);
        assert_eq!(kept(&["ssh", "-i", "keys/id", "h1", "tail", "docs/x"]), ["ssh", "-i", "keys/id", "h1"]);
        assert_eq!(kept(&["ssh", "-vF", "cfg/x", "h1", "uptime"]), ["ssh", "-vF", "cfg/x", "h1"]);
        assert_eq!(kept(&["ssh", "h1", "-p", "22", "-E", "logs/x", "tail", "docs/x"]), ["ssh", "h1", "-p", "22", "-E", "logs/x"]);
        assert_eq!(kept(&["ssh", "--", "h1", "-i", "docs/x"]), ["ssh", "--", "h1"]);
        assert!(kept(&["ssh", "h1", "tail docs/x", ">", "docs/out"]).contains(&"docs/out".to_string()));
        assert!(kept(&["ssh", "h1", "tail", ">docs/out", "docs/x"]).contains(&"docs/out".to_string()));
        assert!(!kept(&["ssh", "h1", "tail", ">docs/out", "docs/x"]).contains(&"docs/x".to_string()));
        assert_eq!(kept(&["ssh", "h1", "x", "&", "touch", "docs/y"]), ["ssh", "h1", "&", "touch", "docs/y"]);
        assert_eq!(kept(&["cp", "ssh", "h1", "../x"]), ["cp", "ssh", "h1", "../x"]);
        assert_eq!(kept(&["timeout", "55", "ssh", "-n", "h1", "cd /x && tail y"]), ["timeout", "55", "ssh", "-n", "h1"]);
        assert_eq!(kept(&["timeout", "-k", "5", "55", "ssh", "-n", "h1", "tail docs/y"]), ["timeout", "-k", "5", "55", "ssh", "-n", "h1"]);
        assert_eq!(kept(&["nice", "-n", "10", "ssh", "h1", "tail", "docs/y"]), ["nice", "-n", "10", "ssh", "h1"]);
        assert_eq!(kept(&["command", "ssh", "h1", "tail docs/y"]), ["command", "ssh", "h1"]);
        assert_eq!(kept(&["A=1", "time", "-p", "ssh", "h1", "tail docs/y"]), ["A=1", "time", "-p", "ssh", "h1"]);
        assert_eq!(kept(&["timeout", "55", "ssh", "-i", "docs/key", "h1", "x"]), ["timeout", "55", "ssh", "-i", "docs/key", "h1"]);
        assert_eq!(kept(&["timeout", "abc", "ssh", "h1", "docs/y"]), ["timeout", "abc", "ssh", "h1", "docs/y"]);
        assert_eq!(kept(&["command", "-v", "ssh", "h1", "docs/y"]), ["command", "-v", "ssh", "h1", "docs/y"]);
        assert_eq!(kept(&["nice -n 1", "ssh", "h1", "docs/y"]), ["nice -n 1", "ssh", "h1", "docs/y"]);
        assert_eq!(kept(&["ssh", "h1", "x;", "touch", "docs/y"]), ["ssh", "h1", "touch", "docs/y"]);
        assert_eq!(kept(&["ssh", "h1&", "touch", "docs/y", "docs/z"]), ["ssh", "h1&", "touch", "docs/y", "docs/z"]);
        assert_eq!(kept(&["ssh", "h1", "x", "2>&1&", "touch", "docs/y"]), ["ssh", "h1", "1&", "touch", "docs/y"]);
        assert_eq!(kept(&["ssh", "h1", "x;touch", "docs/y"]), ["ssh", "h1", "x;touch", "docs/y"]);
        assert_eq!(kept(&["ssh", "h1", "x", "2>&1", "docs/x"]), ["ssh", "h1", "1"]);
        assert_eq!(read(&[("cp", "cp"), ("&", "q"), ("ssh", "ssh"), ("h1", "h1"), ("docs/y", "docs/y")]), ["cp", "&", "ssh", "h1", "docs/y"]);
        assert_eq!(read(&[("cp", "cp"), (";", "\\;"), ("ssh", "ssh"), ("h1", "h1"), ("docs/y", "docs/y")]), ["cp", ";", "ssh", "h1", "docs/y"]);
        assert_eq!(read(&[("ssh", "ssh"), ("h1", "h1"), ("uptime", "uptime"), (">", "\\>&"), ("touch", "touch"), ("docs/y", "docs/y")]), ["ssh", "h1", "touch", "docs/y"]);
        assert_eq!(read(&[("ssh", "ssh"), ("h1", "h1"), ("echo", "echo"), (";", "\\;"), ("docs/y", "docs/y")]), ["ssh", "h1"]);
        assert_eq!(read(&[("ssh", "ssh"), ("h1", "h1"), ("find", "find"), (".", "."), ("-exec", "-exec"), ("rm", "rm"), ("{}", "{}"), (";", "\\;"), ("docs/y", "docs/y")]), ["ssh", "h1"]);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a remote copy's operands by their side, `R` remote
    // and `H` here, `.` standing for every word that is no operand of one
    #[test]
    fn a_remote_copy_operand_is_remote_by_its_colon() {
        let (reader, _) = crate::guard::reader_for(crate::hook::binding::TOOL_BASH).expect("the Bash tool has a reader");
        let strip = |line: &str| reader.harness_view(line).to_string();
        let sides = |c: &str, ps: bool| {
            let mut t = Targets::default();
            let ws = local_words(&strip, c.split(' ').map(|w| {
                let cut = redirect_head(w);
                let target = t.next(cut, w.len());
                LocalWord::new(w[cut..].to_string(), target, w, if ps { '`' } else { '\\' })
            }));
            let side = |s: Side| match s {
                Side::Remote => 'R',
                Side::Here => 'H',
                Side::Unsaid => '.',
            };
            copy_sides(&strip, ws, ps).iter().map(|w| side(w.side)).collect::<String>()
        };
        for (c, want) in [
            ("rsync -a host:/x out/", "..RH"),
            ("scp user@host:x .", ".RH"),
            ("rsync host::module .", ".RH"),
            ("rsync rsync://h/m/x .", ".RH"),
            ("scp README.md host:", ".HR"),
            ("rsync a:/b c:/d", if cfg!(windows) { "..." } else { ".RR" }),
            ("rsync a b", "..."),
            ("scp ./a:b host:/x", ".HR"),
            ("scp docs/a:b host:/x", ".HR"),
            ("rsync hh:a :b/c .", ".RHH"),
            ("rsync hh:/x . -av", ".RH."),
            ("rsync -- hh:/x -b", "..RH"),
            ("rsync hh:/x -", ".RH"),
            ("rsync -e ssh hh:/x .", "...RH"),
            ("rsync -avze ssh hh:/x .", "...RH"),
            ("rsync -essh hh:/x .", "..RH"),
            ("rsync --rsh ssh hh:/x .", "...RH"),
            ("rsync --rsh=ssh hh:/x .", "..RH"),
            ("rsync --log-file hh:/x a b", "....."),
            ("rsync --new hh:/x .", "..HH"),
            ("rsync --new x hh:/x", "..HR"),
            ("scp -i k hh:x .", "...RH"),
            ("scp -oUser=u hh:x .", "..RH"),
            ("timeout 5 scp hh:x .", "...RH"),
            ("A=1 /usr/bin/rsync hh:/x .", "..RH"),
            ("echo scp hh:x .", "...."),
            ("sftp hh:/x .", "..."),
            ("scp hh:x . >hh:y 2>&1", ".RH.."),
            ("scp hh:x a; scp b c; rsync hh:/x .", ".RH....RH"),
            ("scp hh:x a&& cp hh:x .", ".RH..."),
            ("ls;scp hh:x .", ".RH"),
            ("ssh h1 scp hh:x .", ".."),
            ("ssh h1 uptime; scp hh:x .", "...RH"),
        ] {
            assert_eq!(sides(c, false), want, "{}", c);
        }
        assert_eq!(sides("SCP.exe hh:x .;ls", true), ".RH");
        assert_eq!(sides("scp.exe hh:x .", false), "...");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a one-letter host is a drive on a Windows host alone
    #[test]
    fn a_one_letter_host_is_a_drive_on_windows() {
        for w in ["c:/x", "C:x", "c:"] {
            assert!(names_remote(w, false) && !names_remote(w, true), "{}", w);
        }
        for w in ["cc:/x", "1:x", "u@h:"] {
            assert!(names_remote(w, false) && names_remote(w, true), "{}", w);
        }
        for w in [":x", ":/x", "::m", "./a:b", "a/b:c", "/a:b", "a", "", "."] {
            assert!(!names_remote(w, false) && !names_remote(w, true), "{}", w);
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — only a live `~` or `~/` word resolves
    #[test]
    fn only_a_bare_or_slash_tilde_resolves_against_the_home() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(home_resolved("~user/x", "~user/x"), None);
        assert_eq!(home_resolved("'~'/x", "~/x"), None);
        assert_eq!(home_resolved("a~/x", "a~/x"), None);
        if let Some(h) = std::env::var(crate::sessions::HOME_VAR).ok().filter(|h| !h.is_empty()) {
            assert_eq!(home_resolved("~/x", "~/x"), Some(format!("{}/x", h)));
            assert_eq!(home_resolved("~", "~"), Some(h));
        }
    }

    #[test]
    fn the_rm_steer_carries_r_for_a_directory_only() {
        let o = |w: &str| bash_operand(&plain_word(w)).unwrap();
        assert!(rm_steer(&o("kit"), "rm", true).contains("use 'git rm -q -r kit'"));
        assert!(rm_steer(&o("a.md"), "rm", false).contains("use 'git rm -q a.md'"));
    }

    // spec: guard-kit/SPEC.md §The rule roster — the stash forms that rewrite, the ones that leave the
    // tree as it is, and a verb the read does not know
    #[test]
    fn the_stash_verb_read_splits_rewriting_from_inert() {
        for v in [None, Some("-u"), Some("push"), Some("save"), Some("pop"), Some("apply"), Some("branch")] {
            assert_eq!(stash_rewrites(v), Some(true), "{:?}", v);
        }
        for v in ["list", "show", "create", "store", "drop", "clear"] {
            assert_eq!(stash_rewrites(Some(v)), Some(false), "{}", v);
        }
        assert_eq!(stash_rewrites(Some("frobnicate")), None);
    }

    // spec: guard-kit/SPEC.md §The rule roster — the steer prints a quoted and a blank-bearing operand
    // as the command spelled it, and the tracked test takes the path the shell passes
    #[test]
    fn the_rm_steer_prints_the_operand_as_spelled() {
        let quoted = bash_operand(&word("'two words.md'", "two words.md", "\0SQ")).unwrap();
        assert_eq!(quoted.test, ":(literal)two words.md");
        assert!(rm_steer(&quoted, "rm", false).contains("use 'git rm -q 'two words.md''"));
        assert!(rm_steer(&quoted, "rm", false).contains("path 'two words.md' with"));
        let escaped = bash_operand(&word("two\\ words.md", "two words.md", "two\\ words.md")).unwrap();
        assert_eq!(escaped.test, ":(literal)two words.md");
        assert!(rm_steer(&escaped, "rm", false).contains("use 'git rm -q two\\ words.md'"));
    }

    // spec: guard-kit/SPEC.md §The rule roster — a bare glob is tested as a glob, and a mixed word, a
    // quoted glob character and a leading `:` are skipped
    #[test]
    fn the_bash_operand_splits_literal_glob_and_skipped() {
        let bare = bash_operand(&plain_word("*.md")).unwrap();
        assert_eq!((bare.test.as_str(), bare.glob), (":(glob)*.md", true));
        assert!(bash_operand(&word("'*.md'", "*.md", "\0SQ")).is_none());
        assert!(bash_operand(&word("\\*.md", "*.md", "\\*.md")).is_none());
        assert!(bash_operand(&word("'a'*.md", "a*.md", "\0SQ*.md")).is_none());
        assert!(bash_operand(&word("a\\ *.md", "a *.md", "a\\ *.md")).is_none());
        assert!(bash_operand(&plain_word(":x")).is_none());
    }

    // spec: guard-kit/SPEC.md §The rule roster — under PowerShell every path is a glob by its value,
    // `\` folded, and the steer prints a lone path's own word or a comma part quoted where it must be
    #[test]
    fn the_powershell_paths_are_globs_by_value() {
        let ps = ps_delete_paths(&[
            word("'docs\\a b.md'", "docs\\a b.md", "\0SQ"),
            word("x,'it''s'", "x,it's", "x,\0SQ"),
            plain_word("-Force"),
            plain_word("-Path:a,b"),
            word("\"-Path:c d\"", "-Path:c d", "\0DQ"),
        ])
        .unwrap();
        let got: Vec<(&str, &str)> = ps.iter().map(|(p, s)| (p.as_str(), s.as_str())).collect();
        assert_eq!(
            got,
            vec![("docs\\a b.md", "'docs\\a b.md'"), ("x", "x"), ("it's", "'it''s'"), ("a", "a"), ("b", "b"), ("c d", "'c d'")]
        );
        assert!(ps_delete_paths(&[plain_word("a"), plain_word("-wh")]).is_none());
        assert!(ps_delete_paths(&[plain_word("-Filter"), plain_word("a")]).unwrap().is_empty());
    }

    // spec: guard-kit/SPEC.md §The rule roster — only a comma standing bare parts a word into paths
    #[test]
    fn a_quoted_or_escaped_comma_parts_no_path() {
        let paths = |w: Word| ps_delete_paths(&[w]).unwrap().into_iter().map(|(p, _)| p).collect::<Vec<_>>();
        assert_eq!(paths(word("'a,b'", "a,b", "\0SQ")), vec!["a,b"]);
        assert_eq!(paths(word("a`,b", "a,b", "a`,b")), vec!["a,b"]);
        assert_eq!(paths(word("a,'b,c'", "a,b,c", "a,\0SQ")), vec!["a", "b,c"]);
        assert_eq!(paths(word("-Path:'a,b',c", "-Path:a,b,c", "-Path:\0SQ,c")), vec!["a,b", "c"]);
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `rm_tracked`'s PowerShell deletion commands,
// matched without regard to case.
const PS_DELETE: &[&str] = &["rm", "del", "erase", "ri", "rd", "rmdir", "remove-item"];

// spec: guard-kit/SPEC.md §The generic ruleset — the value-taking parameters whose value is no path.
const PS_VALUE_PARAMS: &[&str] = &[
    "filter",
    "include",
    "exclude",
    "stream",
    "credential",
    "erroraction",
    "errorvariable",
    "warningaction",
    "warningvariable",
    "informationaction",
    "informationvariable",
    "outvariable",
    "outbuffer",
    "pipelinevariable",
    "progressaction",
];

// spec: guard-kit/SPEC.md §The generic ruleset — the paths a PowerShell deletion names, each
// parameter read by its prefix off the word's value, and each path with the word a steer prints for
// it; `None` where a `-WhatIf` prefix makes the segment delete nothing.
fn ps_delete_paths(args: &[Word]) -> Option<Vec<(String, String)>> {
    let mut out = Vec::new();
    let mut skip = false;
    for w in args {
        if std::mem::take(&mut skip) {
            continue;
        }
        let mut parts = powershell::array_elements(&w.spelling).unwrap_or_else(|| vec![w.clone()]).into_iter();
        let Some(head) = parts.next() else { continue };
        let Some(param) = head.value.strip_prefix('-') else {
            out.extend(std::iter::once(head).chain(parts).map(|p| (p.value, p.spelling)));
            continue;
        };
        let (spelled, value) = match param.split_once(':') {
            Some((n, v)) => (n, Some(v)),
            None => (param, None),
        };
        let name = spelled.to_ascii_lowercase();
        if name.len() >= 2 && "whatif".starts_with(&name) {
            return None;
        }
        let valued = !name.is_empty() && PS_VALUE_PARAMS.iter().any(|p| p.starts_with(&name));
        match value {
            None => skip = valued,
            Some(v) if !valued => {
                let word = head.spelling.strip_prefix(&format!("-{}:", spelled)).map_or_else(|| ps_word(v), str::to_string);
                out.extend(std::iter::once((v.to_string(), word)).chain(parts.map(|p| (p.value, p.spelling))));
            }
            Some(_) => {}
        }
    }
    out.retain(|(path, _)| !path.is_empty());
    Some(out)
}

// spec: guard-kit/SPEC.md §The rule roster — a path as a PowerShell steer prints it where the command
// spelled no word for it alone: bare where PowerShell reads it as written, single-quoted otherwise.
fn ps_word(p: &str) -> String {
    if p.bytes().all(|b| b.is_ascii_alphanumeric() || b"_./\\:+%^~-".contains(&b)) {
        p.to_string()
    } else {
        format!("'{}'", p.replace('\'', "''"))
    }
}

pub fn rm_tracked(ctx: &Ctx) -> Decided {
    let mut unmodelled = None;
    match rm_tracked_noting(ctx, ctx.cmd(), &mut unmodelled)? {
        Some(m) => block(m),
        None => unmodelled.map_or(Ok(None), unread),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — a path word as the rule compares it: under
// PowerShell `\` folds to `/`, rule `worktree_confinement`'s precedent.
pub(super) fn path_word(ctx: &Ctx, w: &str) -> String {
    match ctx.shell() {
        Shell::PowerShell => w.replace('\\', "/"),
        Shell::Bash => w.to_string(),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the interpreter classification: arm (a) the bash/sh
// pair the runner serves, arm (b) the interpreter roster.
fn interpreter_arm(ctx: &Ctx, w: &str) -> Option<char> {
    if wrapper_shell(w).is_some() {
        return Some('a');
    }
    let w = w.rsplit('/').next().unwrap_or(w);
    ctx.host().interpreters.iter().any(|i| i == w).then_some('b')
}

// spec: guard-kit/SPEC.md §The rule roster — the wrapper shell: a word naming `bash` or `sh` by its
// value's last path component, `Some` with that name.
pub(super) fn wrapper_shell(w: &str) -> Option<&str> {
    let base = w.rsplit('/').next().unwrap_or(w);
    matches!(base, "bash" | "sh").then_some(base)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `shell_wrapper`'s one wrapper reader: words whose
// first is a wrapper shell, `Some` with its name and, where the next word's value is `-c`, the words
// after it. The head is the first word handed, so each arm hands the view it reads.
fn wrapper_c(ws: &[Word]) -> Option<(&str, Option<&[Word]>)> {
    let (head, args) = ws.split_first()?;
    let shell = wrapper_shell(&head.value)?;
    Some((shell, args.split_first().filter(|(c, _)| c.value == "-c").map(|(_, rest)| rest)))
}

// spec: guard-kit/SPEC.md §The rule roster — arm (c)'s host word: the final path component less a
// trailing `.exe`, compared without regard to case under PowerShell.
pub(super) fn powershell_host(ctx: &Ctx, w: &str) -> bool {
    let base = w.rsplit('/').next().unwrap_or(w);
    match ctx.shell() {
        Shell::PowerShell => {
            let b = base.to_ascii_lowercase();
            matches!(b.strip_suffix(".exe").unwrap_or(&b), "pwsh" | "powershell")
        }
        Shell::Bash => matches!(base.strip_suffix(".exe").unwrap_or(base), "pwsh" | "powershell"),
    }
}

enum Body {
    Inline,
    File(String),
    Stdin,
}

// spec: guard-kit/SPEC.md §The generic ruleset — a redirect word in either reader's grammar: `Some`
// with whether it stands alone and so takes the next word as its target.
pub(super) fn redirect_word(tok: &str) -> Option<bool> {
    let t = tok.trim_start_matches(|c: char| c.is_ascii_digit() || c == '*' || c == '&');
    let op = t.strip_prefix(">>").or_else(|| t.strip_prefix('>')).or_else(|| t.strip_prefix('<'));
    let lead = tok.len() - t.len();
    match op {
        Some(rest) if lead <= 1 || tok.starts_with("&>") => Some(rest.is_empty()),
        _ => None,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — an interpreter takes its program body from a -c/-e
// argument, its first bare operand, or stdin; `None` on an option the walk cannot size.
fn interpreter_body(toks: &[&str], arm: char) -> Result<Body, String> {
    let mut skip = false;
    for &tok in toks.iter().skip(1) {
        if skip {
            skip = false;
            continue;
        }
        match tok {
            "-c" | "--command" | "-m" | "--module" => return Ok(Body::Inline),
            "-e" | "--eval" => {
                if arm != 'a' {
                    return Ok(Body::Inline);
                }
            }
            "-" | "/dev/stdin" | "/dev/fd/0" => return Ok(Body::Stdin),
            "--" => {}
            _ if redirect_word(tok).is_some() => skip = redirect_word(tok) == Some(true),
            _ if tok.starts_with('-') => {
                let rest = &tok[1..];
                if rest.starts_with('-') || !rest.chars().all(|c| "BEIOilnstuvx".contains(c)) {
                    return Err(format!("the interpreter option '{}'", tok));
                }
            }
            _ => return Ok(Body::File(tok.to_string())),
        }
    }
    Ok(Body::Stdin)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `script_interpreter`'s `<` sources by value: a bare
// `<` opening no heredoc, herestring, descriptor dup or read-write open, its target glued or the next word.
fn input_sources(ws: &[Word]) -> Vec<String> {
    let mut out = Vec::new();
    for (k, w) in ws.iter().enumerate() {
        let mut held = false;
        let at = w.live.char_indices().find(|&(_, ch)| {
            let bare = !std::mem::take(&mut held);
            held = bare && ch == '\\';
            bare && ch == '<'
        });
        let Some((at, _)) = at else { continue };
        if w.live[at + 1..].starts_with(['<', '&', '>', '(']) {
            continue;
        }
        let src = if at + 1 == w.live.len() { ws.get(k + 1).map(|n| n.value.as_str()) } else { w.value_after(at + 1) };
        out.extend(src.map(str::to_string));
    }
    out
}

// spec: guard-kit/SPEC.md §The rule roster — a PowerShell host's options, each matched by a prefix
// of its name without regard to case; the first three carry the body, the valued ones skip their
// value, and the order settles a prefix two names share.
const PS_BODY_OPTS: &[&str] = &["file", "command", "encodedcommand"];
const PS_VALUED_OPTS: &[&str] = &[
    "executionpolicy",
    "workingdirectory",
    "windowstyle",
    "outputformat",
    "inputformat",
    "configurationname",
    "configurationfile",
    "custompipename",
    "settingsfile",
    "psconsolefile",
    "version",
];
const PS_SWITCHES: &[&str] = &[
    "noprofile",
    "nologo",
    "noninteractive",
    "noexit",
    "interactive",
    "login",
    "sta",
    "mta",
    "noprofileloadtime",
];

// spec: guard-kit/SPEC.md §The rule roster — the host's own CLI grammar: `-File`'s operand or the
// first bare word is the body, `-Command` and `-EncodedCommand` carry it inline, a `-` after `-File`
// or `-Command` or no body word at all is stdin, and any other option declines.
fn powershell_body(toks: &[&str]) -> Result<Body, String> {
    let mut i = 1usize;
    while i < toks.len() {
        let tok = toks[i];
        i += 1;
        if let Some(alone) = redirect_word(tok) {
            i += usize::from(alone);
            continue;
        }
        if tok == "-" {
            return Ok(Body::Stdin);
        }
        let Some(name) = tok.strip_prefix('-').map(str::to_ascii_lowercase) else {
            return Ok(Body::File(tok.to_string()));
        };
        let is = |full: &str| !name.is_empty() && full.starts_with(name.as_str());
        match PS_BODY_OPTS.iter().find(|o| is(o)) {
            Some(&"file") => {
                return match toks.get(i) {
                    Some(&"-") => Ok(Body::Stdin),
                    Some(w) => Ok(Body::File(w.to_string())),
                    None => Err(format!("the host option '{}' with no operand", tok)),
                }
            }
            Some(&"command") if toks.get(i) == Some(&"-") => return Ok(Body::Stdin),
            Some(_) => return Ok(Body::Inline),
            None => {}
        }
        if matches!(name.as_str(), "ep" | "wd") || PS_VALUED_OPTS.iter().any(|o| is(o)) {
            i += 1;
        } else if !PS_SWITCHES.iter().any(|o| is(o)) {
            return Err(format!("the host option '{}'", tok));
        }
    }
    Ok(Body::Stdin)
}

// spec: guard-kit/SPEC.md §The generic ruleset — where a body source sits: under the main checkout's
// scratch dir seen from a linked worktree, or under a scratch dir the runner here serves.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Home {
    Here,
    Main,
}

// spec: guard-kit/SPEC.md §The generic ruleset — the scratch-source test on one token: a member as
// written, and from a linked worktree a member of the main checkout or of the session's own
// worktree, each compared lexically with `..` folded.
fn scratch_home(ctx: &Ctx, p: &str) -> Option<Home> {
    let p = path_word(ctx, p);
    let h = ctx.host();
    let own = h.own_scratch_homes();
    if !own.is_empty() {
        let t = h.lexical(&p);
        let main_homes = h.scratch_homes();
        if main_homes.iter().zip(&own).any(|(m, o)| m != o && under(&t, &h.anchored(m))) {
            return Some(Home::Main);
        }
        if own.iter().any(|o| under(&t, o)) {
            return Some(Home::Here);
        }
    }
    h.scratch_prefixes()
        .iter()
        .any(|(bare, dotted)| p.starts_with(bare.as_str()) || p.starts_with(dotted.as_str()))
        .then_some(Home::Here)
}

fn names_scratch(ctx: &Ctx, s: &str) -> bool {
    let s = path_word(ctx, s);
    ctx.host().scratch_prefixes().iter().any(|(bare, _)| s.contains(bare.as_str()))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the bash expansion decline: a substitution is a
// body source this rule reads, so only the parameter and process forms decline.
fn declines_expansion(raw: &str) -> bool {
    grep_q(r"\$\{|<\(|>\(|\$[A-Za-z_]", raw)
}

pub type Reach = (char, String, String, Home);

// spec: guard-kit/SPEC.md §The rule roster — arm (c) case 2, the PowerShell invocation forms, none
// under a lead word opening on a quote: the call or dot-source operator before a scratch path, a
// scratch path in command position, and `Invoke-Expression` in a segment or behind a producer.
fn powershell_form(ctx: &Ctx, toks: &[&str], string_lead: bool, producers: &[Vec<&str>]) -> Option<Reach> {
    let word = *toks.first()?;
    let hit = |src: &str, home: Home| Some(('c', word.to_string(), src.to_string(), home));
    if string_lead {
        return None;
    }
    if matches!(word, "&" | ".") {
        let next = toks.get(1)?;
        return scratch_home(ctx, next).and_then(|home| hit(next, home));
    }
    if let Some(home) = scratch_home(ctx, word) {
        return hit(word, home);
    }
    if !matches!(word.to_ascii_lowercase().as_str(), "invoke-expression" | "iex") {
        return None;
    }
    let sources = toks[1..].iter().chain(producers.iter().flatten()).copied();
    for tok in sources {
        if let Some(home) = scratch_home(ctx, tok) {
            return hit(tok, home);
        }
    }
    None
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `script_interpreter`'s test, a block for it and
// a predicate for rule `bounded_wait`'s arm (B): the first interpreter taking its body from a scratch
// path, as its arm, its word and the body source.
pub fn interpreter_reach(ctx: &Ctx, c: &Cmd) -> Result<Option<Reach>, Fault> {
    interpreter_reach_noting(ctx, c, &mut None)
}

// spec: guard-kit/SPEC.md §The unread posture — the walk, noting the first option it could not size
// on an interpreter it reached.
fn interpreter_reach_noting(ctx: &Ctx, c: &Cmd, unmodelled: &mut Option<String>) -> Result<Option<Reach>, Fault> {
    let raw = ctx.raw(c)?;
    let ps = ctx.shell() == Shell::PowerShell;
    let read = ctx.word_read(c)?;
    let valued = read.iter().flatten().flatten().any(|w| names_scratch(ctx, &w.value));
    if !(names_scratch(ctx, raw) || valued) || ctx.expands(c, Hdq, declines_expansion)? {
        return Ok(None);
    }
    let s = ctx.view(c, SqDqHd)?;
    let members: Vec<Vec<String>> = ctx.statements(&s).iter().map(|stmt| ctx.pipes(stmt)).collect();
    let commands = Some(command_read(ctx, c)?).filter(|cr| cr.len() == members.iter().map(Vec::len).sum::<usize>());
    let mut at = 0usize;
    for pipes in &members {
        for (i, pipe) in pipes.iter().enumerate() {
            at += 1;
            let seg = command_word(pipe);
            let lifted = commands.as_ref().map(|cr| &cr[at - 1]);
            let toks: Vec<&str> = match lifted {
                Some(ws) => ws.iter().map(|w| w.value.as_str()).collect(),
                None => words(&seg),
            };
            let Some(&head) = toks.first() else { continue };
            let word = path_word(ctx, head);
            if word.is_empty() {
                continue;
            }
            if ps {
                let producers: Vec<Vec<&str>> = (0..i)
                    .map(|j| match commands.as_ref() {
                        Some(cr) => cr[at - 1 - i + j].iter().map(|w| w.value.as_str()).collect(),
                        None => words(&pipes[j]),
                    })
                    .collect();
                let string_lead = !seg.starts_with('&')
                    && lifted.and_then(|ws| ws.first()).is_some_and(|w| w.spelling.starts_with(['\'', '"']));
                if let Some(r) = powershell_form(ctx, &toks, string_lead, &producers) {
                    return Ok(Some(r));
                }
            }
            let (arm, body) = if powershell_host(ctx, &word) {
                ('c', powershell_body(&toks))
            } else {
                let Some(arm) = interpreter_arm(ctx, &word) else { continue };
                (arm, interpreter_body(&toks, arm))
            };
            let hit = |src: &str, home: Home| Some((arm, word.clone(), src.to_string(), home));
            let own = read.as_ref().filter(|_| lifted.is_some()).and_then(|r| r.get(at - 1));
            match body {
                Err(what) => {
                    let operand = toks.iter().enumerate().skip(1).any(|(k, t)| {
                        redirect_word(t).is_none() && redirect_word(toks[k - 1]) != Some(true) && names_scratch(ctx, t)
                    });
                    if operand {
                        unmodelled.get_or_insert(what);
                    }
                    continue;
                }
                Ok(Body::File(p)) => {
                    if let Some(home) = scratch_home(ctx, &p) {
                        return Ok(hit(&p, home));
                    }
                }
                Ok(Body::Stdin) => {
                    let sources: Vec<String> = match own {
                        Some(ws) => input_sources(ws),
                        None => text::grep_o("(^|[^<])<[[:blank:]]*[^[:blank:]\n<>|;&]+", pipe)
                            .iter()
                            .map(|m| {
                                let src = m.strip_prefix(|ch: char| ch != '<').unwrap_or(m);
                                text::trim_blank_start(src.strip_prefix('<').unwrap_or(src)).to_string()
                            })
                            .collect(),
                    };
                    for src in &sources {
                        if let Some(home) = scratch_home(ctx, src) {
                            return Ok(hit(src, home));
                        }
                    }
                    for (j, prev) in pipes[..i].iter().enumerate() {
                        let toks: Vec<String> = match own.and(read.as_ref().and_then(|r| r.get(at - 1 - i + j))) {
                            Some(ws) => ws.iter().map(|w| w.value.clone()).collect(),
                            None => words(prev).into_iter().map(str::to_string).collect(),
                        };
                        for tok in &toks {
                            if let Some(home) = scratch_home(ctx, tok) {
                                return Ok(hit(tok, home));
                            }
                        }
                    }
                }
                Ok(Body::Inline) if !ps => {
                    let subst = text::grep_o(r"`[^`]*`|\$\([^)]*\)", raw);
                    if subst.iter().any(|span| names_scratch(ctx, span)) {
                        return Ok(hit("a command substitution", Home::Here));
                    }
                }
                Ok(Body::Inline) => {}
            }
        }
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The shell guard — the steer door as the deciding reader's shell runs it:
// under PowerShell the call operator before the door single-quoted, any `'` doubled.
fn runner(ctx: &Ctx) -> String {
    let door = &ctx.host().door;
    match ctx.shell() {
        Shell::PowerShell => format!("& '{}' --scratch-run", door.replace('\'', "''")),
        Shell::Bash => format!("{} --scratch-run", door),
    }
}

pub fn script_interpreter(ctx: &Ctx) -> Decided {
    let mut unmodelled = None;
    let Some((arm, word, src, home)) = interpreter_reach_noting(ctx, ctx.cmd(), &mut unmodelled)? else {
        return unmodelled.map_or(Ok(None), unread);
    };
    let runner = runner(ctx);
    let host = &ctx.host().scratch_powershell;
    let ps_on = arm == 'c' && !host.is_empty();
    let inline = if arm == 'c' {
        "A body carried in the command string — a '-Command' argument, a here-string — is untouched"
    } else {
        "A body carried in the command string — a '-c' argument, a heredoc, a herestring — is untouched"
    };
    let off = if arm == 'c' && host.is_empty() {
        "the PowerShell scratch path is off in this project (GUARD_KIT_SCRATCH_POWERSHELL is empty; guard-kit/SPEC.md §scratch-run), and "
    } else {
        ""
    };
    if home == Home::Main {
        let own = ctx.host().own_scratch_homes().into_iter().next().unwrap_or_default();
        let lead = if arm == 'a' || ps_on {
            let script = if ps_on { "<script>.ps1" } else { "<script>" };
            format!("run a scratch script through the runner from this linked worktree: write it under the worktree's own scratch dir ({own}) and run '{runner} {script} [args…]' there, since the runner refuses a script under the main checkout's scratch dir from here (guard-kit/SPEC.md §scratch-run). This call takes the program body for '{word}' from '{src}'")
        } else if arm == 'c' {
            format!("{off}this call takes the program body for '{word}' from '{src}'. Write the body as a bash script under this linked worktree's own scratch dir ({own}) and run it through '{runner} <script> [args…]' there, since the runner refuses a script under the main checkout's scratch dir from here. The body sits")
        } else {
            format!("scratch execution runs in bash, or in PowerShell where the project names a host (guard-kit/SPEC.md §scratch-run), and '{word}' is neither: this call takes its program body from '{src}'. Write the body as a shell script under this linked worktree's own scratch dir ({own}) and run it through '{runner} <script> [args…]' there, since the runner refuses a script under the main checkout's scratch dir from here. The body sits")
        };
        return block(format!("{lead} in a scratch dir any session can rewrite, so the body reviewed at the permission decision need not be the body that runs; the runner echoes the body as it executes, which is the compensating control a direct run has none of. {inline}. If you genuinely need the direct form, run it yourself with !<command>."));
    }
    if arm == 'a' || ps_on {
        let (script, runs) = if ps_on {
            ("<script>.ps1", format!(", which echoes the body and runs it under the project's PowerShell host ({host})"))
        } else {
            ("<script>", String::new())
        };
        return block(format!("run a scratch script through the runner: '{runner} {script} [args…]'{runs} (guard-kit/SPEC.md §scratch-run). This call takes the program body for '{word}' from '{src}', which sits in a scratch dir any session can rewrite, so the body reviewed at the permission decision need not be the body that runs. The runner is allowlistable and echoes the body as it executes, which is the compensating control a direct run has none of. {inline}. If you genuinely need the direct form, run it yourself with !<command>."));
    }
    if arm == 'c' {
        return block(format!("{off}this call takes the program body for '{word}' from '{src}' under a scratch dir, where no compensating control reaches it. Write the body as a bash script under the scratch dir and run it through '{runner} <script> [args…]', which echoes the body as it executes. {inline}, because the approver and the friction log both see it verbatim. If you genuinely need the direct run, run it yourself with !<command>."));
    }
    block(format!("scratch execution runs in bash, or in PowerShell where the project names a host (guard-kit/SPEC.md §scratch-run), and '{word}' is neither: this call takes its program body from '{src}' under a scratch dir, where no compensating control reaches it. Write the body as a shell script and run it through '{runner} <script> [args…]', which echoes the body as it executes; a script whose shebang names a non-bash interpreter is refused there too. {inline}, because the approver and the friction log both see it verbatim. If you genuinely need the direct run, run it yourself with !<command>."))
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `shell_wrapper`'s command word past each
// `command` lead and its options: `-p` and `--` still run the command, while `-v`, `-V` or any other
// option runs nothing, so the segment has no head (`None`).
fn command_head(ws: &[Word]) -> Option<usize> {
    let mut at = 0usize;
    while ws.get(at).is_some_and(|w| w.value == "command") {
        at += 1;
        while let Some(w) = ws.get(at).map(|w| w.value.as_str()).filter(|v| v.len() > 1 && v.starts_with('-')) {
            at += 1;
            if w == "--" {
                break;
            }
            if !w[1..].bytes().all(|b| b == b'p') {
                return None;
            }
        }
    }
    Some(at)
}

pub fn shell_wrapper(ctx: &Ctx) -> Decided {
    let raw = ctx.raw(ctx.cmd())?;
    let dequoted = ctx.dequoted(ctx.cmd())?.unwrap_or_default();
    if !(raw.contains("sh") || dequoted.contains("sh")) {
        return Ok(None);
    }
    let mut unmodelled = None;
    for (ws, viewed) in passed_read(ctx, ctx.cmd())?.into_iter().zip(command_read(ctx, ctx.cmd())?) {
        if let Some(steer) = wrapped_wait(ctx, &viewed)? {
            return block(steer);
        }
        let Some(led) = command_head(&ws).and_then(|lead| ws.get(lead..)) else { continue };
        let Some((word, operand)) = wrapper_c(led) else { continue };
        if operand.is_none() {
            let args = &led[1..];
            let first = args.first().map_or("", |w| w.value.as_str());
            let carries_c = args.iter().any(|w| {
                let v = w.value.as_str();
                v.len() > 1 && v.starts_with('-') && !v.starts_with("--") && v[1..].contains('c')
            });
            if first.starts_with('-') && carries_c {
                unmodelled = unmodelled.or_else(|| Some(format!("the shell option '{}' ahead of '-c'", first)));
            }
            continue;
        }
        return block(format!("don't wrap a command in '{} -c': the payload sits inside one quoted argument, so neither the allowlist nor any guard rule can read what it runs. Run the payload as the command itself, or, for a body that needs a shell of its own, write it to a scratch script and run it through '{} --scratch-run <script>'. If you genuinely need the wrapper, run it yourself with !<command>.", word, ctx.host().door));
    }
    unmodelled.map_or(Ok(None), unread)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `shell_wrapper`'s wait reach: a segment whose
// harness view leads with `bash -c` or `sh -c` over an operand arm (A) holds a wait loop, as the wait
// steer spelling the operand's loop; `None` where the operand spells no loop it can cut out.
fn wrapped_wait(ctx: &Ctx, viewed: &[Word]) -> Result<Option<String>, Fault> {
    let Some((word, Some([operand, ..]))) = wrapper_c(viewed) else { return Ok(None) };
    let value = &ctx.judged(&operand.value);
    let Some(wait) = ctx.under("bounded_wait", |w| super::liveness::wait_loop(w, &Cmd::new(value.to_string())))? else {
        return Ok(None);
    };
    let after = wait.tail.strip_suffix(';').unwrap_or(&wait.tail);
    let cut = value.len().checked_sub(after.len()).filter(|&n| value.get(n..).is_some_and(|t| t.replace('\n', ";") == after));
    let lp = cut.and_then(|n| value.get(..n)).map_or("", str::trim);
    Ok((!lp.is_empty()).then(|| wait_steer(word, lp)))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `shell_wrapper`'s wait steer, the loop spelled as
// the wrapped operand writes it, with a time limit where its condition ends on none of its own
fn wait_steer(word: &str, lp: &str) -> String {
    let lp = limited(lp);
    let said = if lp.contains("<n>") { crate::evidence::WAIT_LIMIT } else { "The loop ends alike at that limit and on success, so test the condition again after it." };
    format!("don't wrap a wait loop in '{} -c': the wrapper hides the loop from the allowlist and from every guard rule, so each call costs a permission decision. Run the loop itself as the command, backgrounded with the harness's background flag, which rule bounded_wait grants as an in-turn wait: {}. Its time limit stands in the condition, in place of a 'timeout' ahead of the wrapper. {} {} Drop any statement after it, since the completion notification marks the wait's end. If you genuinely need the wrapper, run it yourself with !<command>.", word, lp, said, crate::evidence::WAIT_RECORD)
}

// spec: guard-kit/SPEC.md §The rule roster — the wait steer's time limit, set at the end of the loop's
// condition: arm (A) leaves nothing but `sleep` behind the last `do`. A limit the operand already
// ends on keeps its number, in the double brackets that read it
fn limited(lp: &str) -> String {
    let b = lp.as_bytes();
    let opens = |at: usize| at > 0 && matches!(b[at - 1], b';' | b' ' | b'\t' | b'\n') && b.get(at + 2).is_some_and(u8::is_ascii_whitespace);
    let Some(at) = lp.rmatch_indices("do").map(|(at, _)| at).find(|&at| opens(at)) else { return lp.to_string() };
    let cond = lp[..at].trim_end();
    let cond = cond.strip_suffix(';').unwrap_or(cond).trim_end();
    let until = lp.starts_with("until");
    if let Some((ahead, test)) = own_limit(cond, until) {
        return format!("{}{}; {}", ahead, test, &lp[at..]);
    }
    let limit = if until { "|| [[ SECONDS -ge <n> ]]" } else { "&& [[ SECONDS -lt <n> ]]" };
    format!("{} {}; {}", cond, limit, &lp[at..])
}

// spec: guard-kit/SPEC.md §The rule roster — the time limit a wait loop's condition ends on: a test of
// `SECONDS` against a number that alone ends the loop once the number is reached, as the text ahead of
// it and the test in double brackets
fn own_limit(cond: &str, until: bool) -> Option<(&str, String)> {
    let words: Vec<&str> = cond.split_whitespace().collect();
    let [head @ .., open, name, op, n, close] = words.as_slice() else { return None };
    let bare = |w: &str| w.trim_matches('"').to_string();
    let op = match (*open, *op, *close) {
        ("[[", op, "]]") | ("[", op, "]") => op,
        ("((", ">=", "))") => "-ge",
        ("((", ">", "))") => "-gt",
        ("((", "<=", "))") => "-le",
        ("((", "<", "))") => "-lt",
        _ => return None,
    };
    let (join, ends) = if until { ("||", ["-ge", "-gt"]) } else { ("&&", ["-lt", "-le"]) };
    let joined = head.len() == 1 || head.last() == Some(&join);
    let n = bare(n);
    let reads = ["SECONDS", "$SECONDS", "${SECONDS}"].contains(&bare(name).as_str());
    let counts = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    let from = (open.as_ptr() as usize).checked_sub(cond.as_ptr() as usize)?;
    (joined && reads && counts && ends.contains(&op)).then(|| (&cond[..from], format!("[[ SECONDS {op} {n} ]]")))
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `bounded_wait`'s refusal and rule `worktree_confinement`'s
// test as predicates, each under its rule's own views; from a linked worktree the second also refuses a word the
// dequoted view holds unresolved and, where the word read answers nothing, a quoted span behind a `$`.
pub fn refused(ctx: &Ctx, c: &Cmd) -> Result<bool, Fault> {
    if ctx.under("bounded_wait", |w| super::liveness::untaken_tree(w, c))?.is_some() {
        return Ok(true);
    }
    ctx.under("worktree_confinement", |w| {
        if !w.host().confinement().main.is_empty() && w.shell() == Shell::Bash {
            let carries = match w.word_read(c)? {
                Some(r) => r.iter().flatten().any(Word::unresolved),
                None => {
                    let s = w.view(c, SqDqHd)?;
                    [SQ_MARK, DQ_MARK].iter().any(|m| s.contains(&format!("${m}")))
                }
            };
            if carries {
                return Ok(true);
            }
        }
        Ok(worktree_refuses(w, c)?.is_some())
    })
}

// spec: guard-kit/SPEC.md §The rule roster — rule `worktree_confinement`'s path-word candidates, each
// with the directory a relative word resolves against: the word read's values under bash, each segment
// ended by its separator, else the dequoted view's words or the skeleton's, each line ended in sequence.
fn path_candidates(ctx: &Ctx, c: &Cmd, ps: bool, s: &str) -> Result<Vec<(String, Option<String>, ArgAt)>, Fault> {
    let strip = |line: &str| ctx.harness_view(line).to_string();
    let escape = escape_char(ctx);
    if !ps {
        if let Some(read) = ctx.word_read(c)? {
            let ends = ctx.segment_ends(s);
            let aligned = ends.len() + 1 == read.len();
            let mut segs: Vec<(Vec<Word>, Option<End>)> = Vec::new();
            for (k, seg) in read.into_iter().enumerate() {
                let end = ends.get(k).map(|e| if aligned { end_of(e) } else { End::Back });
                match segs.last_mut() {
                    Some((open, at)) if open.last().is_some_and(|w| clobber_cut(&w.live)) => {
                        open.extend(seg);
                        *at = end;
                    }
                    _ => segs.push((seg, end)),
                }
            }
            let mut objects: Vec<bool> = segs.iter().map(|(seg, _)| object_read(seg)).collect();
            if objects.contains(&true) && !(object_forms_open(ctx) && segs.iter().all(|(seg, _)| !sets_variable(seg))) {
                objects.fill(false);
            }
            let mut marks = GroupMarks::default();
            let ws: Vec<LocalWord> = segs
                .iter()
                .zip(objects)
                .flat_map(|((seg, end), object)| {
                    let mut targets = Targets::default();
                    marks.leads = true;
                    let ws = local_words(&strip, seg.iter().flat_map(|w| apart_from_redirects(w, escape)).map(|w| {
                        let cut = redirect_head(&w.live);
                        let value = w.value_after(cut).unwrap_or(&w.value);
                        let text = home_resolved(w.live.get(cut..).unwrap_or(""), value).unwrap_or_else(|| value.to_string());
                        let text = unclosed(text, marks.closes(&w.live, escape));
                        let target = targets.next(cut, w.live.len());
                        LocalWord { object, ..LocalWord::new(text, target, &w.live, escape) }
                    }));
                    ended(copy_sides(&strip, ws, ps), *end)
                })
                .collect();
            return Ok(with_arg_at(ws, ctx.shell()));
        }
    }
    let v = ctx.dequoted(c)?.unwrap_or_else(|| s.to_string());
    let skeleton: Vec<&str> = s.split('\n').collect();
    let mut marks = GroupMarks::default();
    let ws: Vec<LocalWord> = v
        .split('\n')
        .enumerate()
        .flat_map(|(n, line)| {
            let mut targets = Targets::default();
            let mut ws = words(line);
            let mut bare_line = skeleton.get(n).map(|l| words(l)).filter(|k| k.len() == ws.len());
            if let Some(sk) = bare_line.as_mut() {
                (ws, *sk) = ws.iter().zip(sk.iter()).flat_map(|(w, bare)| pairs_apart(w, bare, escape)).unzip();
            }
            let skel = bare_line.as_ref().filter(|_| ps);
            marks.leads = true;
            let ws = local_words(&strip, ws.into_iter().enumerate().map(|(k, live)| {
                let mut w = unsentinel(live);
                if ps {
                    w = w.replace('\\', "/");
                    if w.starts_with("*>") {
                        w.remove(0);
                    }
                }
                let bare = skel.as_ref().map_or(true, |sk| redirect_head(sk[k].strip_prefix('*').unwrap_or(sk[k])) > 0);
                let cut = if bare { redirect_head(&w) } else { 0 };
                let target = targets.next(cut, w.len());
                let closes = bare_line.as_ref().map_or(0, |sk| marks.closes(sk[k], escape));
                LocalWord::new(unclosed(w[cut..].to_string(), closes), target, live, escape)
            }));
            ended(copy_sides(&strip, ws, ps), Some(End::Seq))
        })
        .collect();
    Ok(with_arg_at(ws, ctx.shell()))
}

// spec: guard-kit/SPEC.md §The generic ruleset — where each redirect glued behind a word begins, the one the word
// opens with not among them
fn glued_redirects(live: &str, escape: char) -> Vec<usize> {
    if !live.contains(['<', '>']) {
        return Vec::new();
    }
    let ops = |c: char| matches!(c, '<' | '>');
    let head = redirect_head(live.strip_prefix('*').unwrap_or(live));
    let from = head + usize::from(head > 0 && live.starts_with('*'));
    let mut ahead = from + live[from..].chars().take_while(|&c| head > 0 && ops(c)).count();
    let mut at = Vec::new();
    let (mut held, mut before) = (false, None);
    for (i, c) in live.char_indices() {
        let bare = !std::mem::take(&mut held);
        held = bare && c == escape;
        if bare && ops(c) && i >= ahead {
            let from = if before == Some('&') { i - 1 } else { i };
            if from > 0 {
                at.push(from);
            }
            ahead = i + live[i..].chars().take_while(|&c| ops(c) || matches!(c, '&' | '|')).count();
        }
        before = bare.then_some(c);
    }
    at
}

// spec: guard-kit/SPEC.md §The generic ruleset — a word and each redirect glued behind it, as the words they are to
// the shell
fn apart_from_redirects(w: &Word, escape: char) -> Vec<Cow<'_, Word>> {
    let mut parts = Vec::new();
    let mut from = 0;
    for to in glued_redirects(&w.live, escape).into_iter().chain([w.live.len()]) {
        if let Some(part) = w.slice(from, to).filter(|_| from > 0 || to < w.live.len()) {
            parts.push(Cow::Owned(part));
            from = to;
        }
    }
    if from < w.live.len() || parts.is_empty() {
        return vec![Cow::Borrowed(w)];
    }
    parts
}

// spec: guard-kit/SPEC.md §The generic ruleset — the same parts of a dequoted word beside its skeleton, cut where
// the text ahead of the redirects or behind them is unquoted
fn pairs_apart<'a>(w: &'a str, bare: &'a str, escape: char) -> Vec<(&'a str, &'a str)> {
    let mut parts = Vec::new();
    let (mut w, mut bare, mut cut) = (w, bare, 0);
    for at in glued_redirects(bare, escape) {
        let (ahead, behind) = bare.split_at(at - cut);
        let Some(to) = w.strip_suffix(behind).map(str::len).or_else(|| w.starts_with(ahead).then_some(ahead.len())) else { break };
        parts.push((&w[..to], ahead));
        (w, bare, cut) = (&w[to..], behind, at);
    }
    parts.push((w, bare));
    parts
}

// spec: guard-kit/SPEC.md §The generic ruleset — the groups open where the walk stands, and the `case`s, whose
// patterns' parentheses close none; `leads` where the next word may be a command's first
#[derive(Default)]
struct GroupMarks {
    open: Vec<bool>,
    leads: bool,
}

impl GroupMarks {
    // spec: guard-kit/SPEC.md §The generic ruleset — how many closing marks of open groups end a word, read
    // off its unquoted text
    fn closes(&mut self, live: &str, escape: char) -> usize {
        let marked = live.trim_start_matches('!');
        let word = marked.trim_start_matches('(');
        self.open.extend(std::iter::repeat(true).take(marked.len() - word.len()));
        let text = word.trim_end_matches(OPS);
        if self.leads && text == "case" {
            self.open.push(false);
        }
        if self.leads && text.trim_end_matches(')') == "esac" && self.open.last() == Some(&false) {
            self.open.pop();
        }
        self.leads = matches!(word, "" | "{") || lead_keyword(word);
        let kept = text.trim_end_matches(')');
        let escaped = kept.chars().rev().take_while(|&c| c == escape).count() % 2;
        let marks = (text.len() - kept.len()).saturating_sub(escaped + kept.matches('(').count());
        let closed = marks.min(self.open.iter().rev().take_while(|&&group| group).count());
        self.open.truncate(self.open.len() - closed);
        closed
    }
}

const OPS: &[char] = &[';', '&', '|'];

// spec: guard-kit/SPEC.md §The generic ruleset — a word's text without the closing marks glued to its end,
// a separator behind them kept; a word that is marks alone keeps them
fn unclosed(text: String, closes: usize) -> String {
    let word = text.trim_end_matches(OPS);
    match word.len().checked_sub(closes).filter(|&n| closes > 0 && n > 0 && word.as_bytes()[n..].iter().all(|&b| b == b')')) {
        Some(n) => format!("{}{}", &word[..n], &text[word.len()..]),
        None => text,
    }
}

fn ended(mut ws: Vec<LocalWord>, end: Option<End>) -> Vec<LocalWord> {
    if let Some(last) = ws.last_mut() {
        last.seg_end = end;
    }
    ws
}

// spec: guard-kit/SPEC.md §The generic ruleset — a segment the compound split ends right behind a bare
// `>` was cut at the `|` of a `>|` redirect, since a pipe there is no bash syntax
pub(super) fn clobber_cut(live: &str) -> bool {
    live.strip_suffix('>').is_some_and(|head| head.bytes().rev().take_while(|&b| b == b'\\').count() % 2 == 0)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the ssh option letters taking an argument, OpenSSH's
const SSH_ARG_OPTS: &str = "BDEFIJLOPQRSWbceilmopw";

// spec: guard-kit/SPEC.md §The generic ruleset — where a word's unquoted text holds a control operator:
// nowhere, alone, at its tail, or with text after it
#[derive(Clone, Copy, PartialEq, Debug)]
enum Op {
    Absent,
    Lone,
    Tail,
    Inner,
}

// spec: guard-kit/SPEC.md §The generic ruleset — a path-word candidate, whether a redirect writes or
// reads it, where its unquoted text holds a control operator, and where a command ends inside it or
// right behind it, the text opening the next one
struct LocalWord {
    text: String,
    target: bool,
    op: Op,
    next: Option<String>,
    end: End,
    seg_end: Option<End>,
    side: Side,
    object: bool,
}

impl LocalWord {
    fn new(text: String, target: bool, live: &str, escape: char) -> Self {
        let (op, next, end) = operators(live, escape);
        LocalWord { text, target, op, next, end, seg_end: None, side: Side::Unsaid, object: false }
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — which host an operand of a remote copy names a path
// of; `Unsaid` is every other word
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Side {
    #[default]
    Unsaid,
    Here,
    Remote,
}

// spec: guard-kit/SPEC.md §The generic ruleset — how a command ends: in sequence at a `;` or a newline,
// on success at `&&`, on failure at `||`, into a pipe, or in the background, as several in one word do
#[derive(Clone, Copy, PartialEq, Debug)]
enum End {
    Seq,
    And,
    Or,
    Pipe,
    Back,
}

fn end_of(op: &str) -> End {
    match op {
        ";" | "
" => End::Seq,
        "&&" => End::And,
        "||" => End::Or,
        "|" | "|&" => End::Pipe,
        _ => End::Back,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — one scan of a word's unquoted text, escapes first:
// where its control operators stand, the text after the last one, and how the command ends
fn operators(live: &str, escape: char) -> (Op, Option<String>, End) {
    let cs: Vec<(usize, char)> = live.char_indices().collect();
    let (mut ops, mut text): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    let mut ends: Vec<End> = Vec::new();
    let (mut held, mut angle) = (false, false);
    let mut k = 0;
    while k < cs.len() {
        let (at, ch) = cs[k];
        let ahead = cs.get(k + 1).map(|&(_, c)| c);
        let was_angle = std::mem::take(&mut angle);
        if std::mem::take(&mut held) {
            text.push(at);
        } else if ch == escape {
            held = true;
            text.push(at);
        } else if (ch == '&' && (was_angle || ahead == Some('>'))) || (ch == '|' && was_angle) {
            text.push(at);
        } else if matches!(ch, ';' | '|' | '&') {
            ops.push(at);
            let doubled = ahead == Some(ch) || (ch == '|' && ahead == Some('&'));
            if doubled {
                k += 1;
                ops.push(cs[k].0);
            }
            ends.push(end_of(&live[at..cs.get(k + 1).map_or(live.len(), |&(i, _)| i)]));
        } else {
            angle = matches!(ch, '>' | '<');
            text.push(at);
        }
        k += 1;
    }
    let Some(&last) = ops.last() else {
        return (Op::Absent, None, End::Back);
    };
    let op = match text.last() {
        None => Op::Lone,
        Some(&t) if t > ops[0] => Op::Inner,
        Some(_) => Op::Tail,
    };
    let end = if ends.len() == 1 { ends[0] } else { End::Back };
    (op, Some(live[last + 1..].to_string()), end)
}

// spec: guard-kit/SPEC.md §The generic ruleset — where the walk of an ssh at a segment's head stands;
// `Shut` follows an operator inside a word, where every word is kept
#[derive(Clone, Copy, PartialEq)]
enum SshAt {
    Lead,
    Opts { dest: bool },
    Arg { dest: bool },
    DestOnly,
    Remote,
    Shut,
}

// spec: guard-kit/SPEC.md §The generic ruleset — the words naming local paths: all but an ssh's remote
// command, which ends at an unquoted control operator
fn local_words(strip: &dyn Fn(&str) -> String, ws: impl Iterator<Item = LocalWord>) -> Vec<LocalWord> {
    let mut out: Vec<LocalWord> = Vec::new();
    let mut at = SshAt::Lead;
    let mut lead: Vec<String> = Vec::new();
    for word in ws {
        let (w, target, op) = (&word.text, word.target, word.op);
        let mut keep = true;
        if !target && op != Op::Lone {
            at = match at {
                SshAt::Lead if ssh_heads(strip, &lead, w) => SshAt::Opts { dest: false },
                SshAt::Lead => {
                    lead.push(w.clone());
                    SshAt::Lead
                }
                SshAt::Arg { dest } => SshAt::Opts { dest },
                SshAt::Opts { dest: true } if w == "--" => SshAt::Remote,
                SshAt::Opts { dest: false } if w == "--" => SshAt::DestOnly,
                SshAt::Opts { dest } if w.len() > 1 && w.starts_with('-') => {
                    let cluster = &w[1..];
                    match cluster.find(|ch| SSH_ARG_OPTS.contains(ch)) {
                        Some(i) if i + 1 == cluster.len() => SshAt::Arg { dest },
                        _ => SshAt::Opts { dest },
                    }
                }
                SshAt::Opts { dest: false } => SshAt::Opts { dest: true },
                SshAt::DestOnly => SshAt::Remote,
                SshAt::Opts { dest: true } | SshAt::Remote => {
                    keep = false;
                    SshAt::Remote
                }
                SshAt::Shut => SshAt::Shut,
            };
        }
        match op {
            Op::Absent => {}
            Op::Lone | Op::Tail => {
                at = SshAt::Lead;
                lead.clear();
            }
            Op::Inner => {
                at = SshAt::Shut;
                keep = true;
            }
        }
        if keep {
            out.push(word);
        } else if let (Some(last), true) = (out.last_mut(), word.next.is_some()) {
            (last.next, last.end) = (word.next, word.end);
        }
    }
    out
}

// spec: guard-kit/SPEC.md §The generic ruleset — where the walk of an rsync or scp at a command's head
// stands: ahead of its options, at an option's value, behind an option the table does not list, or
// behind `--`
#[derive(Clone, Copy, PartialEq)]
enum CopyAt {
    Opts,
    Value,
    Behind,
    Operands,
}

// spec: guard-kit/SPEC.md §The generic ruleset — an operand is remote where a colon stands ahead of its
// first slash; one opening with the colon is local, and on a Windows host one a drive letter opens
fn names_remote(w: &str, windows: bool) -> bool {
    let colon = w.split('/').next().and_then(|head| head.find(':'));
    colon.is_some_and(|at| at > 0 && !(windows && at == 1 && w.as_bytes()[0].is_ascii_alphabetic()))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the side of each operand of an rsync or scp at a
// command's head, in a call with a remote one: the option table finds the operands, and the word behind
// an option it does not list is local, though one shaped as remote makes the call a remote copy
fn copy_sides(strip: &dyn Fn(&str) -> String, mut ws: Vec<LocalWord>, powershell: bool) -> Vec<LocalWord> {
    let ops: &[char] = &[';', '&', '|'];
    let (mut lead, mut row, mut at): (Vec<String>, Option<&Row>, CopyAt) = (Vec::new(), None, CopyAt::Opts);
    let mut operands: Vec<(usize, Side)> = Vec::new();
    let mut remote = false;
    for k in 0..ws.len() {
        let word = &ws[k];
        let plain = !word.target && word.op != Op::Lone;
        let w = match word.op {
            Op::Tail => word.text.trim_end_matches(ops),
            Op::Inner => word.text.split(ops).next().unwrap_or(""),
            _ => &word.text,
        };
        match row.filter(|_| plain) {
            None if plain => {
                row = Row::of(w, powershell).filter(|r| r.copies_remotely() && heads(strip, &lead, w));
                lead.push(w.to_string());
            }
            None => {}
            Some(r) => {
                let was = at;
                if was != CopyAt::Operands {
                    at = CopyAt::Opts;
                }
                match was {
                    CopyAt::Value => {}
                    CopyAt::Opts | CopyAt::Behind if w == "--" => at = CopyAt::Operands,
                    CopyAt::Opts | CopyAt::Behind if w.len() > 1 && w.starts_with('-') => {
                        at = match option_of(r, w) {
                            (_, None, _) => CopyAt::Behind,
                            (_, Some(Takes::Nothing), _) | (_, _, Some(_)) => CopyAt::Opts,
                            _ => CopyAt::Value,
                        };
                    }
                    _ => {
                        let elsewhere = names_remote(w, cfg!(windows));
                        remote = remote || elsewhere;
                        let sure = elsewhere && was != CopyAt::Behind && word.op != Op::Inner;
                        operands.push((k, if sure { Side::Remote } else { Side::Here }));
                    }
                }
            }
        }
        let next = ws[k].next.clone();
        if next.is_some() || k + 1 == ws.len() {
            for (i, side) in std::mem::take(&mut operands) {
                if remote {
                    ws[i].side = side;
                }
            }
            lead = next.filter(|n| !n.is_empty()).into_iter().collect();
            row = lead.first().and_then(|w| Row::of(w, powershell)).filter(|r| r.copies_remotely());
            (at, remote) = (CopyAt::Opts, false);
        }
    }
    ws
}

// spec: guard-kit/SPEC.md §The generic ruleset — `w` names ssh and leads its segment
fn ssh_heads(strip: &dyn Fn(&str) -> String, lead: &[String], w: &str) -> bool {
    (w == "ssh" || w.ends_with("/ssh")) && heads(strip, lead, w)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the words before `w` in its segment are wrappers the
// harness view strips whole; a word that is empty or holds a blank is no wrapper word
fn heads(strip: &dyn Fn(&str) -> String, lead: &[String], w: &str) -> bool {
    if lead.iter().any(|l| l.is_empty() || l.chars().any(char::is_whitespace)) {
        return false;
    }
    lead.is_empty() || strip(&format!("{} {}", lead.join(" "), w)) == w
}

// spec: guard-kit/SPEC.md §The generic ruleset — which words are redirect targets: a word a redirect
// operator heads with text after it, and the word after an operator standing bare
#[derive(Default)]
struct Targets {
    pending: bool,
}

impl Targets {
    fn next(&mut self, cut: usize, len: usize) -> bool {
        let target = self.pending || cut > 0;
        self.pending = cut > 0 && cut == len;
        target
    }
}

// spec: guard-kit/SPEC.md §The rule roster — a word's place in its command: the command word, the
// word before it, its count among the words past the command word no `-`-led word precedes, its side in
// a remote copy, and whether the command is an object read
#[derive(Default, Clone)]
struct ArgAt {
    program: Option<String>,
    prev: Option<String>,
    pos: Option<usize>,
    side: Side,
    object: bool,
}

// spec: guard-kit/SPEC.md §The generic ruleset — the directory each word resolves against: the shell's,
// moved by a `cd` for the commands it chains to, then by an `env -C` and a `git -C`, each read against
// the last; a redirect target keeps the shell's own, and a word an operator ends is read without it
fn with_arg_at(ws: impl IntoIterator<Item = LocalWord>, shell: Shell) -> Vec<(String, Option<String>, ArgAt)> {
    let mut out = Vec::new();
    let mut dirs = Dirs::default();
    let mut cmd = Unit::start(None, "", shell);
    for LocalWord { text: w, target, op, next, end, seg_end, side, object } in ws {
        let w = if op == Op::Tail { w.trim_end_matches(OPS).to_string() } else { w };
        if target {
            out.push((w, cmd.shell_dir.clone(), ArgAt::default()));
        } else {
            out.push((w.clone(), cmd.base.clone(), ArgAt { side, object, ..cmd.arg_at(&w) }));
            match op {
                Op::Lone => {}
                Op::Inner => cmd.read(w.split(OPS).next().unwrap_or(""), shell),
                _ => cmd.read(&w, shell),
            }
        }
        if let Some(next) = next {
            cmd = dirs.end(cmd, end, &next, shell);
        }
        if let Some(e) = seg_end {
            cmd = dirs.end(cmd, e, "", shell);
        }
    }
    out
}

// spec: guard-kit/SPEC.md §The generic ruleset — the shell's directory a `cd` moved it to, and the one a
// `cd` run behind `&&` or `||` holds for its `&&` chain alone; whether the next command is piped into
// or runs on a condition
#[derive(Default)]
struct Dirs {
    shell: Option<String>,
    chain: Option<String>,
    piped: bool,
    cond: bool,
}

impl Dirs {
    fn end(&mut self, cmd: Unit, e: End, next: &str, shell: Shell) -> Unit {
        if let Some(dir) = cmd.cd.filter(|_| !self.piped && matches!(e, End::Seq | End::And)) {
            if !self.cond {
                self.shell = dir;
            } else if e == End::And {
                self.chain = dir;
            }
        }
        if e != End::And {
            self.chain = None;
        }
        (self.piped, self.cond) = (e == End::Pipe, matches!(e, End::And | End::Or));
        Unit::start(self.chain.clone().or_else(|| self.shell.clone()), next, shell)
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — where the walk of one command stands: its head, the
// options of an `env` at its head, their arguments and the assignments ending them, a `cd`'s
// directory and the words past it
#[derive(Clone, Copy, PartialEq)]
enum At {
    Head,
    Env,
    EnvDir,
    EnvSkip,
    EnvVars,
    Cd,
    CdPast,
    Args,
}

struct Unit {
    shell_dir: Option<String>,
    base: Option<String>,
    at: At,
    cd: Option<Option<String>>,
    git: bool,
    takes_dir: bool,
    arg: ArgAt,
}

impl Unit {
    fn start(shell_dir: Option<String>, next: &str, shell: Shell) -> Unit {
        let mut cmd =
            Unit { base: shell_dir.clone(), shell_dir, at: At::Head, cd: None, git: false, takes_dir: false, arg: ArgAt::default() };
        if !next.is_empty() {
            cmd.read(next, shell);
        }
        cmd
    }

    fn moved(&self, w: &str) -> String {
        match &self.base {
            Some(b) if !rooted(w) => format!("{}/{}", b, w),
            _ => w.to_string(),
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — the place the next word takes in this command; none
    // before its command word
    fn arg_at(&self, w: &str) -> ArgAt {
        if self.arg.program.is_none() {
            return ArgAt::default();
        }
        let pos = self.arg.pos.filter(|_| !w.starts_with('-')).map(|n| n + 1);
        ArgAt { pos, ..self.arg.clone() }
    }

    fn read(&mut self, w: &str, shell: Shell) {
        if self.arg.program.is_some() {
            self.arg = self.arg_at(w);
            self.arg.prev = Some(w.to_string());
        }
        self.track(w, shell);
        if self.arg.program.is_none() && self.at == At::Args {
            self.arg = ArgAt { program: Some(w.to_string()), prev: Some(w.to_string()), pos: Some(0), ..ArgAt::default() };
        }
    }

    fn track(&mut self, w: &str, shell: Shell) {
        let cd = if shell == Shell::PowerShell { w.eq_ignore_ascii_case("cd") } else { w == "cd" };
        self.at = match self.at {
            At::Head if w == "env" || w.ends_with("/env") => At::Env,
            At::Head if cd => {
                self.cd = Some(None);
                At::Cd
            }
            At::Head if assigns(w) => At::Head,
            At::Env => self.env_option(w),
            At::EnvDir => {
                self.base = Some(self.moved(w));
                At::Env
            }
            At::EnvSkip => At::Env,
            At::EnvVars if assigns(w) => At::EnvVars,
            At::Cd if w == "--" || (w.len() > 1 && w.starts_with('-') && w[1..].chars().all(|c| "LPe@".contains(c))) => At::Cd,
            At::Cd => {
                self.cd = Some((w != "-" && !w.starts_with('~')).then(|| self.moved(w)));
                At::CdPast
            }
            At::CdPast => {
                self.cd = Some(None);
                At::CdPast
            }
            _ => At::Args,
        };
        if self.takes_dir {
            self.takes_dir = false;
            self.base = Some(self.moved(w));
        } else if self.git && w == "-C" {
            self.takes_dir = true;
        } else if names_git(w, shell) {
            self.git = true;
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — an `env` option: `-C`, `--chdir` and their glued
    // forms move the command, `-u` and `--unset` take an argument, and `-S` or an assignment ends them
    fn env_option(&mut self, w: &str) -> At {
        if w == "--chdir" {
            return At::EnvDir;
        }
        if let Some(dir) = w.strip_prefix("--chdir=") {
            self.base = Some(self.moved(dir));
            return At::Env;
        }
        if w == "--unset" {
            return At::EnvSkip;
        }
        if w.starts_with("--split-string") {
            return At::Args;
        }
        if assigns(w) {
            return At::EnvVars;
        }
        if w == "-" || w.starts_with("--") {
            return At::Env;
        }
        let Some(cluster) = w.strip_prefix('-').filter(|c| !c.is_empty()) else { return At::Args };
        for (i, c) in cluster.char_indices() {
            let rest = &cluster[i + c.len_utf8()..];
            match c {
                'C' if rest.is_empty() => return At::EnvDir,
                'C' => {
                    self.base = Some(self.moved(rest));
                    return At::Env;
                }
                'u' if rest.is_empty() => return At::EnvSkip,
                'u' => return At::Env,
                'S' => return At::Args,
                _ => {}
            }
        }
        At::Env
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — a word whose skeleton spelling `live` opens with an
// unquoted `~` or `~/`, its value resolved against the hook's home, as the shell resolves it; `None`
// for any other word, a `~user` one among them, or with the home unset or empty.
fn home_resolved(live: &str, value: &str) -> Option<String> {
    if live != "~" && !live.starts_with("~/") {
        return None;
    }
    let home = std::env::var(crate::sessions::HOME_VAR).ok().filter(|h| !h.is_empty())?;
    value.strip_prefix('~').map(|rest| format!("{}{}", home, rest))
}

// spec: guard-kit/SPEC.md §The rule roster — the length of a redirect operator, with its descriptor
// digits, heading a word; zero where none does.
fn redirect_head(w: &str) -> usize {
    let digits = w.bytes().take_while(u8::is_ascii_digit).count();
    let after = &w[digits..];
    match [">>", ">&", ">|", "&>", ">", "<"].iter().find(|o| after.starts_with(*o)) {
        Some(op) => digits + op.len(),
        None => 0,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `worktree_confinement`'s test: from a linked
// worktree or under a declared root, the first path word resolving into the main checkout outside
// its scratch dirs, unless the command is the admitted read.
pub fn worktree_refuses(ctx: &Ctx, c: &Cmd) -> Result<Option<(String, String)>, Fault> {
    let Some(hit) = main_words(ctx, c)?.into_iter().next() else { return Ok(None) };
    if ctx.shell() == Shell::Bash && worktree_admitted(ctx, c)? {
        return Ok(None);
    }
    Ok(Some((hit.word, hit.path)))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a path word resolving into the main checkout outside its
// scratch dirs, and whether a `cd` or an option moved the directory its command reads from
struct MainWord {
    word: String,
    path: String,
    moved: bool,
}

// spec: guard-kit/SPEC.md §The generic ruleset — every such word of a call the path read does not decline
fn main_words(ctx: &Ctx, c: &Cmd) -> Result<Vec<MainWord>, Fault> {
    let h = ctx.host();
    let conf = h.confinement();
    let mut found = Vec::new();
    if conf.main.is_empty() {
        return Ok(found);
    }
    let declared = matches!(conf.source, Source::Declared | Source::Malformed(_) | Source::Unread(_));
    let ps = ctx.shell() == Shell::PowerShell;
    let live = ctx.view(c, SqHdq)?;
    let declines = if ps {
        live.contains('$')
    } else {
        grep_q(r"\$\{|\$\(|<\(|>\(|\$[A-Za-z_]", &live) || ctx.raw(c)?.contains('`')
    };
    if declines {
        return Ok(found);
    }
    let s = ctx.view(c, SqDqHd)?;
    for (mut w, base, arg) in path_candidates(ctx, c, ps, &s)? {
        if arg.side == Side::Remote {
            continue;
        }
        let waived = declared && nonpath(&h.nonpath_args, &arg, &w);
        let operand = !waived && arg.side == Side::Here;
        let long_option = w.starts_with("--") && w.len() > 3 && w.as_bytes()[3..].contains(&b'=');
        if (long_option || assigns(&w)) && (!operand || w.contains('/')) {
            w = w.split_once('=').map_or(w.clone(), |(_, r)| r.to_string());
        }
        let relative = !rooted(&w);
        if relative {
            let dotdot = w == ".." || w.starts_with("../") || w.ends_with("/..") || w.contains("/../");
            let slashed = declared && !waived && !arg.object && w.contains('/') && !w.starts_with('-') && !w.contains("://");
            if !dotdot && !slashed && !operand {
                continue;
            }
        }
        let moved = base.is_some();
        let t = match base.filter(|_| relative) {
            Some(b) => h.lexical(&format!("{}/{}", b, w)),
            None => h.lexical(&w),
        };
        if !h.confined(&t) || h.in_scratch(&t) {
            continue;
        }
        found.push(MainWord { word: w, path: t, moved });
    }
    Ok(found)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the options of the object forms, one declaration for the
// form reader and the corrective: grep's letters, its letters taking a number, and the ref listing's names
const GREP_LETTERS: &str = "niwvlLchHEFGPoqaI";
const GREP_NUMBERED: &str = "ABCm";
const REF_OPTIONS: &[&str] = &["--contains", "--no-contains", "--merged", "--no-merged", "--points-at", "--count"];

// spec: guard-kit/SPEC.md §The generic ruleset — the object forms' conditions that hold for a whole
// session: the selector, the shell, a root declared well, and another repository or none holding it
fn object_forms_open(ctx: &Ctx) -> bool {
    let h = ctx.host();
    let conf = h.confinement();
    h.worktree_reads == "read-only" && ctx.shell() == Shell::Bash && conf.source == Source::Declared && !root_shares_repository(ctx)
}

// spec: guard-kit/SPEC.md §The generic ruleset — one repository holds the root and the working directory
fn root_shares_repository(ctx: &Ctx) -> bool {
    let conf = ctx.host().confinement();
    conf.main == conf.home && crate::walk::main_working_tree_in(&conf.own).is_some()
}

// spec: guard-kit/SPEC.md §The generic ruleset — whether a segment is one of the three object forms
fn object_read(seg: &[Word]) -> bool {
    let mut targets = Targets::default();
    let mut ws: Vec<&Word> = Vec::new();
    for w in seg {
        let cut = redirect_head(&w.live);
        let target = targets.next(cut, w.live.len());
        if unquoted(&w.live[cut..], "<>&;|()") || w.live.starts_with('#') || w.ansi_c() > 0 {
            return false;
        }
        if !target {
            ws.push(w);
        }
    }
    let globals = 1 + usize::from(ws.get(1).is_some_and(|w| w.value == "--no-pager"));
    let (Some(sub), true) = (ws.get(globals), ws.first().is_some_and(|w| w.spelling == "git")) else { return false };
    let args = &ws[globals + 1..];
    let cut = args.iter().position(|w| w.value == "--");
    let ahead = &args[..cut.unwrap_or(args.len())];
    if ahead.iter().any(|w| unquoted(&w.live, "*?[{") || positional(&w.spelling)) {
        return false;
    }
    let ahead: Vec<&str> = ahead.iter().map(|w| w.value.as_str()).collect();
    match sub.value.as_str() {
        "show" => cut.is_none() && !ahead.is_empty() && ahead.iter().all(|w| names_object(w)),
        "grep" => cut.is_some() && greps_revision(&ahead),
        "for-each-ref" => cut.is_none() && lists_refs(&ahead),
        _ => false,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — a word's unquoted, unescaped text holds one of `set`
fn unquoted(live: &str, set: &str) -> bool {
    let mut held = false;
    live.chars().any(|c| !std::mem::take(&mut held) && (set.contains(c) || { held = c == '\\'; false }))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a word the shell expands a positional or special
// parameter in, which the path read does not decline
fn positional(spelling: &str) -> bool {
    expanded(spelling, |c, next| c == '$' && next.is_some_and(|n| n.is_ascii_digit() || "@*#?$!-".contains(n)))
}

// spec: guard-kit/SPEC.md §The reader and its views — whether a character of a bash word outside its single
// quotes and behind no backslash answers `hit`, given the one after it
pub(super) fn expanded(spelling: &str, hit: impl Fn(char, Option<char>) -> bool) -> bool {
    let (mut held, mut single, mut double) = (false, false, false);
    let mut cs = spelling.chars().peekable();
    while let Some(c) = cs.next() {
        match c {
            _ if std::mem::take(&mut held) => {}
            '\'' if !double => single = !single,
            _ if single => {}
            '\\' => held = true,
            '"' => double = !double,
            _ if hit(c, cs.peek().copied()) => return true,
            _ => {}
        }
    }
    false
}

// spec: guard-kit/SPEC.md §The generic ruleset — `<rev>:<path>`, the colon outside a `{…}` as git finds
// it, and no `..` in either half, since git reads one in the path half as a range too
fn names_object(w: &str) -> bool {
    let mut depth = 0usize;
    let colon = w.find(|c: char| {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == ':' && depth == 0
    });
    colon.is_some_and(|at| at > 0) && !w.starts_with(['-', '^']) && !w.contains("..")
}

// spec: guard-kit/SPEC.md §The generic ruleset — the words between `git grep` and its `--`: listed
// options, a pattern and a revision at least
fn greps_revision(ahead: &[&str]) -> bool {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (mut rest, mut pattern) = (ahead, false);
    while let Some((cluster, after)) = rest.split_first().and_then(|(w, after)| Some((w.strip_prefix('-')?, after))) {
        rest = after;
        if cluster == "e" || (cluster.len() == 1 && GREP_NUMBERED.contains(cluster)) {
            let Some((value, after)) = rest.split_first() else { return false };
            if cluster != "e" && !number(value) {
                return false;
            }
            (rest, pattern) = (after, pattern || cluster == "e");
        } else if !(cluster.starts_with(|c| GREP_NUMBERED.contains(c)) && number(&cluster[1..]))
            && (cluster.is_empty() || !cluster.chars().all(|c| GREP_LETTERS.contains(c)))
        {
            return false;
        }
    }
    rest.len() > usize::from(!pattern) && rest.iter().all(|w| !w.starts_with('-'))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the words behind `git for-each-ref`: listed options,
// each with its value, then patterns
fn lists_refs(args: &[&str]) -> bool {
    let mut rest = args;
    while let Some((w, after)) = rest.split_first().filter(|(w, _)| w.starts_with('-')) {
        let (name, glued) = w.split_once('=').map_or((*w, false), |(name, _)| (name, true));
        if !REF_OPTIONS.contains(&name) {
            return false;
        }
        rest = after;
        if !glued {
            match rest.split_first() {
                Some((value, after)) if !value.starts_with('-') => rest = after,
                _ => return false,
            }
        }
    }
    rest.iter().all(|w| !w.starts_with('-'))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the command words after which a later command can read
// a variable set, a name redefined, or text evaluated that does either
const SETTERS: &[&str] = &[
    "export", "declare", "typeset", "local", "readonly", "unset", "set", "read", "mapfile", "readarray", "getopts", "let",
    "eval", "source", ".", "trap", "alias", "hash", "enable", "for", "select", "function", "coproc", "[[",
];

// spec: guard-kit/SPEC.md §The generic ruleset — whether a command of a segment can set a variable a
// later one reads, each word a command can open at tested; a shape the walk cannot place counts as one
fn sets_variable(seg: &[Word]) -> bool {
    let (mut opens, mut target) = (true, false);
    for (k, w) in seg.iter().enumerate() {
        let live = w.live.as_str();
        let cut = redirect_head(live);
        let body = live[cut..].trim_start_matches('(').trim_end_matches(['&', ')']);
        if named_descriptor(live) || unquoted(body, "&()") || (!opens && live.starts_with('(')) || live.starts_with("((") {
            return true;
        }
        let aimed = std::mem::take(&mut target);
        if cut > 0 {
            target = live[cut..].trim_start_matches(['<', '>', '-']).is_empty();
        } else if opens {
            let name = w.value.trim_start_matches('(');
            let flagged = |flag: &str| seg[k + 1..].iter().any(|w| w.value.starts_with(flag));
            if SETTERS.contains(&name)
                || assigns(body)
                || w.unresolved()
                || (unquoted(body, "*?[{<>") && !matches!(body, "[" | "{"))
                || (name == "printf" && flagged("-v"))
                || (name == "wait" && flagged("-"))
            {
                return true;
            }
            let passes = body.is_empty() || lead_keyword(body) || matches!(body, "{" | "time") || matches!(name, "builtin" | "command");
            opens = aimed || passes || name.starts_with('-');
        }
        opens |= live.ends_with(['&', ')']);
    }
    false
}

// spec: guard-kit/SPEC.md §The generic ruleset — a redirect whose descriptor bash stores in a variable,
// `{NAME}>`
fn named_descriptor(live: &str) -> bool {
    let name = live.strip_prefix('{').and_then(|r| r.split_once('}')).filter(|(_, r)| r.starts_with(['<', '>']));
    name.is_some_and(|(n, _)| assigns(&format!("{n}=")))
}

// spec: guard-kit/SPEC.md §The rule roster — a word `GUARD_KIT_NONPATH_ARGS` declares no path for its
// command word: after a declared flag, the value of a declared `--long=`, or at a declared `pos:N`; a
// token of no listed shape waives nothing
fn nonpath(declared: &[(String, String)], arg: &ArgAt, w: &str) -> bool {
    let Some(program) = arg.program.as_deref() else { return false };
    let Some((_, decl)) = declared.iter().find(|(k, _)| k == program) else { return false };
    let letters = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphabetic());
    decl.split_whitespace().any(|t| {
        if let Some(n) = t.strip_prefix("pos:") {
            return n.parse::<usize>().ok().filter(|&n| n > 0).is_some_and(|n| arg.pos == Some(n));
        }
        let long = t.strip_prefix("--").is_some_and(|l| l.starts_with(|c: char| c.is_ascii_alphanumeric()) && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        let short = t.strip_prefix('-').is_some_and(letters);
        (long || short) && (arg.prev.as_deref() == Some(t) || (long && w.strip_prefix(t).is_some_and(|r| r.starts_with('='))))
    })
}

// spec: guard-kit/SPEC.md §The rule roster — rule `worktree_confinement`'s second admitted form: the
// gate binary, or the front end under bash, running a read-only arm.
fn read_only_arm(h: &crate::guard::host::Host, cw: &str) -> bool {
    gate_arm(h, &words(cw)).is_some_and(|(arm, _)| crate::emit::READ_ONLY_ARMS.contains(&arm.as_str()))
}

// spec: guard-kit/SPEC.md §The rule roster — the arm the gate binary, or the front end under bash, is
// handed, `--emit <name>` normalized to `--emit-<name>` as the binary normalizes it, and the index of the
// word behind it.
pub(super) fn gate_arm(h: &crate::guard::host::Host, ws: &[&str]) -> Option<(String, usize)> {
    let r = h.confinement();
    let at = |w: &str, rel: &str| {
        let rel = rel.strip_prefix("./").unwrap_or(rel);
        let t = h.lexical(w);
        t == h.anchored(rel) || (!r.home.is_empty() && t == h.anchored(&format!("{}/{}", r.home, rel)))
    };
    let arm_at = match ws.first() {
        Some(&w) if w == h.door || (!rooted(&h.door) && at(w, &h.door)) => 1,
        Some(&"bash") if ws.get(1).is_some_and(|w| at(w, "gate-sdk/bin/run-gates.sh")) => 2, // status-literal-exempt: the argv index of the arm word after `bash <script>`
        _ => return None,
    };
    match *ws.get(arm_at)? {
        "--emit" => ws.get(arm_at + 1).map(|name| (format!("--emit-{}", name), arm_at + 1 + 1)),
        arm => Some((arm.to_string(), arm_at + 1)),
    }
}

// spec: guard-kit/SPEC.md §The rule roster — the read-only arms as a steer prints them, on the door.
fn read_only_arm_spellings(h: &crate::guard::host::Host) -> String {
    crate::emit::READ_ONLY_ARMS
        .iter()
        .map(|a| format!("'{} {}'", h.door, a.replacen("--emit-", "--emit ", 1)))
        .collect::<Vec<_>>()
        .join(", ")
}

// spec: guard-kit/SPEC.md §The generic ruleset — a command word an unquoted parenthesis follows names a
// function, whatever its body
fn opens_definition(cw: &str) -> bool {
    trim_start(&cw[head_word(cw).len()..]).starts_with('(')
}

// spec: guard-kit/SPEC.md §The generic ruleset — the admitted read: every segment a roster read in
// none of its declared write and execute forms, none led by a program-bearing tool, and every
// redirect target inert, in the own worktree or under a main-checkout scratch dir.
fn worktree_admitted(ctx: &Ctx, c: &Cmd) -> Result<bool, Fault> {
    Ok(admitted_reads(ctx, c)?.is_some_and(|reads| reads > 0))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the reads of a call whose every segment the admission
// takes, zero where banners are all it holds; `None` where it refuses one
fn admitted_reads(ctx: &Ctx, c: &Cmd) -> Result<Option<usize>, Fault> {
    let h = ctx.host();
    let s = &ctx.view(c, SqDqHd)?;
    if h.worktree_reads != "read-only" || shell_backgrounds(s) {
        return Ok(None);
    }
    let assigning = assigning_printf(ctx, c)?;
    let mut reads = 0usize;
    for seg in ctx.segments(s) {
        let seg = trim_start(&seg);
        if seg.is_empty() {
            continue;
        }
        let cw = command_word(&segment_core(seg));
        if opens_definition(&cw) {
            return Ok(None);
        }
        if is_banner(seg, assigning) {
            continue;
        }
        if read_only_arm(h, &cw) {
            reads += 1;
            continue;
        }
        if program_bearing(h, head_word(&cw)) || !is_ro_segment(h, &cw) {
            return Ok(None);
        }
        reads += 1;
    }
    for pair in ctx.redirect_pairs(s) {
        if pair.is_empty() {
            continue;
        }
        let tgt = super::strip_redirect_op(&pair);
        if inert_target(tgt) {
            continue;
        }
        let t = h.lexical(&home_resolved(tgt, tgt).unwrap_or_else(|| tgt.to_string()));
        let own = &h.confinement().own;
        if (!own.is_empty() && under(&t, own)) || (h.confined(&t) && h.in_scratch(&t)) {
            continue;
        }
        return Ok(None);
    }
    Ok(ro_forms_clear(ctx, c)?.then_some(reads))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the neighbour a refused read stands beside, where every
// statement naming the main checkout is the admitted read as a call of its own and another is not; a
// heredoc's body is no statement
fn read_neighbour(ctx: &Ctx) -> Result<Option<String>, Fault> {
    if ctx.shell() != Shell::Bash || main_words(ctx, ctx.cmd())?.iter().any(|w| w.moved) {
        return Ok(None);
    }
    let cut = ctx.without_heredocs(ctx.cmd());
    let c = cut.as_ref().unwrap_or(ctx.cmd());
    let s = ctx.view(c, SqDqHd)?;
    let (Some(read), Some(statements)) = (ctx.word_read(c)?, pipe_members(ctx, &s)) else { return Ok(None) };
    if shell_backgrounds(&s) || statements.iter().flatten().count() != read.len() {
        return Ok(None);
    }
    let mut named = false;
    let mut neighbour: Option<Vec<Cmd>> = None;
    for members in &statements {
        let spelled: Vec<String> = members
            .iter()
            .map(|&(k, _)| read[k].iter().map(|w| w.spelling.as_str()).collect::<Vec<_>>().join(" "))
            .collect();
        if spelled.iter().all(String::is_empty) {
            continue;
        }
        let statement = Cmd::new(spelled.join("| "));
        match (admitted_reads(ctx, &statement)?, main_words(ctx, &statement)?.is_empty()) {
            (None | Some(0), false) => return Ok(None),
            (Some(_), false) => named = true,
            (Some(_), true) => {}
            (None, true) => {
                neighbour.get_or_insert_with(|| spelled.into_iter().map(Cmd::new).collect());
            }
        }
    }
    let Some(members) = neighbour.filter(|_| named) else { return Ok(None) };
    let mut odd = &members[0];
    for m in &members {
        if admitted_reads(ctx, m)?.is_none() {
            odd = m;
            break;
        }
    }
    shown_command(ctx, odd)
}

// spec: guard-kit/SPEC.md §The generic ruleset — a segment's command word as a message shows it, past
// keywords, openings, assignments and wrappers, and its first word where nothing stands behind them
fn shown_command(ctx: &Ctx, c: &Cmd) -> Result<Option<String>, Fault> {
    let mut ws = command_read(ctx, c)?.concat();
    let first = ws.first().map(|w| w.value.clone());
    while ws.first().is_some_and(|w| lead_keyword(&w.live) || matches!(w.live.as_str(), "(" | "{") || assigns(&w.value)) {
        ws.remove(0);
        ws = past_wrappers(ctx, ws);
    }
    let command = ws.first().map(|w| w.value.trim_start_matches('(').to_string()).filter(|w| !w.is_empty());
    Ok(command.or(first))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the open spelling of a git command under a declared
// root: from inside the root the bare one, since rule `git_c_root` refuses `git -C <root>` there
fn git_route(ctx: &Ctx) -> String {
    let h = ctx.host();
    let own = &h.confinement().own;
    if under(&h.working_dir(), own) {
        "the bare 'git <subcommand>'".to_string()
    } else {
        format!("'git -C {own}'")
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the working directory is itself confined under a declared
// root, so a relative word holding a `/` is refused there
fn slashed_refused(ctx: &Ctx) -> bool {
    let h = ctx.host();
    let bare = h.lexical("<rev>:<path>/");
    h.confinement().source == Source::Declared && h.confined(&bare) && !h.in_scratch(&bare)
}

// spec: guard-kit/SPEC.md §The generic ruleset — a declared root's git clause: the root's own spelling,
// and the object forms where they hold, else the revision route
fn git_clause(ctx: &Ctx) -> String {
    let git = git_route(ctx);
    if !slashed_refused(ctx) || !object_forms_open(ctx) {
        return format!("{git} for a git command, which also carries a slashed ref such as origin/main, since any relative word holding a '/' is read here as a path.{}", revision_route(ctx));
    }
    let letters = |set: &str| set.chars().map(|c| format!("-{c}")).collect::<Vec<_>>().join(" ");
    format!(
        "{git} for a git command on the root's own tree. A read of the objects of the repository at the working directory passes in three forms, with nothing added: 'git show <rev>:<path>...'; 'git grep [options] <pattern> <rev>... -- [<pathspec>...]', options {}, {} with a number, and -e; and 'git for-each-ref [<pattern>...]' with {}. Any other relative word holding a '/' is read here as a path, a slashed ref such as origin/main included.",
        letters(GREP_LETTERS),
        letters(GREP_NUMBERED),
        REF_OPTIONS.join(" ")
    )
}

// spec: guard-kit/SPEC.md §The generic ruleset — the open form of a read at a revision under a declared
// root, for this rule's corrective and rule `git_c_root`'s arm (a): empty where the bare form passes
pub(super) fn revision_route(ctx: &Ctx) -> String {
    if !slashed_refused(ctx) || object_forms_open(ctx) {
        return String::new();
    }
    let conf = ctx.host().confinement();
    let (own, main, home) = (&conf.own, &conf.main, &conf.home);
    let held = crate::walk::main_working_tree_in(own).is_some();
    let open = if root_shares_repository(ctx) {
        format!("run 'git -C {own} show <rev>:<path>'")
    } else {
        let beyond = if main == home { String::new() } else { format!(" and {main}") };
        let session = if held && !under(home, main) {
            format!(", or have your dispatcher start the session in {own}, where 'git -C {home} show <rev>:<path>' passes")
        } else {
            String::new()
        };
        format!("run 'git -C <dir> show <rev>:<path>', <dir> being a linked worktree of {home} that stands outside {home}{beyond}{session}")
    };
    format!(" A read at a revision, '<rev>:<path>', is refused in its bare form here where that word holds a '/': {open}.")
}

pub fn worktree_confinement(ctx: &Ctx) -> Decided {
    let h = ctx.host();
    let Some((word, path)) = worktree_refuses(ctx, ctx.cmd())? else { return Ok(None) };
    if let Some(neighbour) = read_neighbour(ctx)? {
        return block(format!("'{word}' reaches the main checkout ({path}). The read naming it is admitted as a call of its own, and '{neighbour}' beside it is not: a statement can change what a later reader's name runs, so the call is refused whole. Issue the read as its own call."));
    }
    let reads = if h.worktree_reads == "read-only" && ctx.shell() == Shell::Bash {
        // spec: guard-kit/SPEC.md §The generic ruleset — a member no declaration covers is withheld, so
        // the refusal names it as that and never as an admissible reader
        let (roster, undeclared): (Vec<&str>, Vec<&str>) = h
            .ro_bins
            .iter()
            .map(String::as_str)
            .filter(|b| !program_bearing(h, b))
            .partition(|b| ro_forms_declared(&h.ro_forms, b).is_some_and(|f| !words(f).is_empty()));
        let withheld = if undeclared.is_empty() {
            String::new()
        } else {
            format!("; withheld until a GUARD_KIT_RO_FORMS[<member>] line declares its write and execute forms: {}", undeclared.join(" "))
        };
        format!(" a search or read of it as a read-only pipeline, every segment led by one of the GUARD_KIT_RO_BINS roster ({}{withheld}) in none of its write or execute forms and no segment led by sed, awk or an interpreter, redirecting only to /dev/null, your own worktree or the main checkout's scratch dir; a read-only arm of the gate binary ({});", roster.join(" "), read_only_arm_spellings(h))
    } else {
        String::new()
    };
    let conf = h.confinement();
    let scratch = h.first_scratch();
    match &conf.source {
        Source::Declared => block(format!("'{word}' reaches the main checkout ({path}) outside the root this session's dispatch declared ({own}), and a shell command naming the main checkout outside that root and its scratch dir is refused here: a confined session never alters the work tree it was confined from. Name the root's own copy: a path resolving under {own}, a relative word resolving against the working directory ({cwd}) and never the root, or {git} A tool argument that is no path, such as a repository slug, the project declares with a GUARD_KIT_NONPATH_ARGS[<program>] line naming its position or flag. A word naming an executable, or a directory beside the root, is a path word too: the project can let one through with an absolute GUARD_KIT_SCRATCH_DIRS member, or, for a read-only tool, an absolute-path GUARD_KIT_RO_BINS member whose write and execute forms GUARD_KIT_RO_FORMS declares. Lawful routes besides: the Read tool for a named file;{reads} and your journal, appended by shell under the main checkout's {scratch} dir. If the command is genuinely needed in the main checkout, return and have your dispatcher run it.", own = conf.own, cwd = h.working_dir(), git = git_clause(ctx))),
        Source::Malformed(m) => block(format!("'{word}' reaches the main checkout ({path}), and this session's dispatch declares its confinement root malformed: {m}. A malformed declaration confines every write, so a shell command naming the main checkout outside its scratch dir is refused here. Lawful routes: the Read tool for a named file;{reads} and your journal, appended by shell under the main checkout's {scratch} dir. Return and have your dispatcher re-dispatch with one 'confinement-root: <absolute path>' line (guard-kit/SPEC.md §The declared confinement root).")),
        Source::Unread(at) => block(format!("'{word}' reaches the main checkout ({path}), and this call carries a child id whose dispatch prompt could not be read at {at}, which this project refuses (GUARD_KIT_UNREAD_ROOT=refuse): an unread declaration confines every write, so a shell command naming the main checkout outside its scratch dir is refused here. Lawful routes: the Read tool for a named file;{reads} and your journal, appended by shell under the main checkout's {scratch} dir. Return and have your dispatcher re-dispatch, so the harness writes a transcript the read reaches, or isolate you in a linked worktree; or the consumer sets GUARD_KIT_UNREAD_ROOT to advise (guard-kit/SPEC.md §The declared confinement root).")),
        _ => block(format!("'{word}' reaches the main checkout ({path}) from this linked worktree, and a shell command naming the main checkout outside its scratch dir is refused here: an isolated session never alters the work tree it was isolated from. Lawful routes: the Read tool for a named file;{reads} a gate or an arm of the gate binary run from your own worktree, through the front end 'bash gate-sdk/bin/run-gates.sh <arm>' where your worktree carries it, else through the door its tree spells ('{door}'), which reaches the main checkout's binary where the two source stamps agree and otherwise says so, and where it cannot run, name what could not run and return, never build it; a history read (git log, git show) in your own worktree, which shares the main checkout's refs and objects; and your journal, appended by shell under the main checkout's {scratch} dir. If the command is genuinely needed, return and have your dispatcher run it in the main checkout.", door = h.door)),
    }
}
