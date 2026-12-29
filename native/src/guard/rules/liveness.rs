// spec: guard-kit/SPEC.md §The generic ruleset — the producer rules: a git write under a live
// recorded producer, a launch that records nothing, a wait no producer can end, and the two waits
// granted outright.
use super::grants::{slot_reach, through_link, Reach};
use super::reach::{clobber_cut, interpreter_reach, refused, rm_tracked_reach};
use super::{
    allow, assigning_printf, background_statements, background_words, block, command_word, dups_onto_file, git_globals, git_words, lead_keyword, names_git, passed_read, passed_words, past_wrappers, unread, granted_read, has_expansion, has_substitution, inert_target, inert_value, is_banner, is_ro_segment,
    noclobber,
    loop_tokens, redirect_targets, redirects, ro_forms_clear, ro_forms_clear_statements, segment_core,
    shell_backgrounds, strip_redirect_op, unredirected_words, valued_targets, Global,
};
use super::spelling::PS_LOCATION;
use crate::guard::allow_match;
use crate::guard::shape::assigns;
use crate::guard::engine::{Cmd, Ctx, Decided, Fault, Shell};
use crate::guard::reader::View::{Raw, Sq, SqDqHd, SqHdq};
use crate::evidence::{RecordTree, WAIT_LIMIT, WAIT_PID};
use crate::guard::confinement::Declaration;
use crate::guard::host::{apart, distinct, same_file, LiveRun};
use crate::guard::powershell::{write_tokens, Token};
use crate::guard::reader::{Word, DQ_MARK, SQ_MARK};
use crate::guard::text::{self, grep_q, head_word, trim, trim_start, unsentinel, words};
use crate::walk::{self, work_tree_at, WorkTree};

// spec: guard-kit/SPEC.md §The generic ruleset — how a mutation from a tree containing another's
// reaches the nested tree: never, forced twice, unless the containing checkout sets it aside, or always
#[derive(Clone, Copy)]
enum Nest {
    Spares,
    ForcedTwice,
    UnlessSetAside,
    Held,
}

// spec: guard-kit/SPEC.md §The generic ruleset — the act set, each verb with its nest class
const ACT_SET: &[(&str, Nest)] = &[
    ("add", Nest::Spares),
    ("commit", Nest::Spares),
    ("stash", Nest::Spares),
    ("clean", Nest::ForcedTwice),
    ("checkout", Nest::UnlessSetAside),
    ("switch", Nest::UnlessSetAside),
    ("reset", Nest::UnlessSetAside),
    ("restore", Nest::UnlessSetAside),
    ("merge", Nest::UnlessSetAside),
    ("rebase", Nest::UnlessSetAside),
    ("cherry-pick", Nest::UnlessSetAside),
    ("revert", Nest::UnlessSetAside),
    ("rm", Nest::UnlessSetAside),
    ("mv", Nest::Held),
    ("apply", Nest::Held),
    ("am", Nest::Held),
];

fn nest_class(verb: &str) -> Option<Nest> {
    ACT_SET.iter().find(|(v, _)| *v == verb).map(|(_, n)| *n)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the variables that locate a repository or set git's
// configuration, each matched as a variable word of the call's text, a `GIT_CONFIG_` name among them
const GIT_LOCATORS: &[&str] = &[
    "GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR", "GIT_INDEX_FILE", "GIT_OBJECT_DIRECTORY", "GIT_NAMESPACE",
    "GIT_CEILING_DIRECTORIES", "GIT_DISCOVERY_ACROSS_FILESYSTEM", "GIT_CONFIG",
];

// spec: guard-kit/SPEC.md §The generic ruleset — the builtins and loop words that set or unset a
// variable, or run a string as shell; `printf` joins them under its `-v`
const SETS_VARIABLE: &[&str] = &[
    "export", "declare", "typeset", "readonly", "local", "read", "mapfile", "readarray", "getopts", "unset", "let", "for",
    "select", "eval", "trap",
];

// spec: guard-kit/SPEC.md §The generic ruleset — the assignments that keep no block: an editor that
// answers without running anything
const INERT_EDITORS: &[&str] =
    &["GIT_EDITOR=true", "GIT_EDITOR=:", "GIT_SEQUENCE_EDITOR=true", "GIT_SEQUENCE_EDITOR=:"];

// spec: guard-kit/SPEC.md §The generic ruleset — one mutation of the act set, with the `-C` values that
// move it; `None` where its global options move it in a way the rule does not read
struct Mutation {
    verb: String,
    moves: Option<Vec<String>>,
    args: Vec<String>,
}

pub fn git_mutation_under_producer(ctx: &Ctx) -> Decided {
    if ctx.expands(ctx.cmd(), SqHdq, has_expansion)? {
        return Ok(None);
    }
    let mut writes: Vec<Mutation> = Vec::new();
    let mut unmodelled = None;
    let mutates = |w: &str| nest_class(w).is_some();
    let read: Vec<Vec<Word>> = passed_read(ctx, ctx.cmd())?.into_iter().map(|passed| past_assignments(ctx, passed)).collect();
    for ws in &read {
        let Some(words) = git_words(ws, ctx.shell()) else { continue };
        match git_globals(&words) {
            Ok(Some((globals, at))) if mutates(words[at]) && !stash_read(&words[at..]) => {
                writes.push(Mutation {
                    verb: words[at].to_string(),
                    moves: git_moves(ws, &globals),
                    args: words[at + 1..].iter().map(|w| w.to_string()).collect(),
                })
            }
            Err(what) if words.iter().any(|w| mutates(w)) => unmodelled = unmodelled.or(Some(what)),
            _ => {}
        }
    }
    if writes.is_empty() && unmodelled.is_none() {
        return Ok(None);
    }
    let runs: Vec<LiveRun> = ctx.host().live_runs().into_iter().filter(|r| r.tree != RecordTree::Untouched).collect();
    if runs.is_empty() {
        return Ok(None);
    }
    if let (true, Some(what)) = (writes.is_empty(), &unmodelled) {
        return unread(what.clone());
    }
    let treed = unmodelled.is_none() && runs.iter().any(|r| r.tree.work().is_some());
    let located = treed && directory_holds(ctx, &read)?;
    if treed && !located && ctx.expands(ctx.cmd(), Raw, has_expansion)? && first_held(ctx, &writes, &runs, true).is_none() {
        return Ok(None);
    }
    let Some((verb, held, nested)) = first_held(ctx, &writes, &runs, located) else { return Ok(None) };
    let statement = held.iter().find(|r| r.tree == RecordTree::WholeClone).map(|r| {
        let tree = session_tree(ctx).unwrap_or_else(|| "<work tree>".to_string());
        format!(" Its launch names it with the tree statement after the record statement: '{}', this work tree filled in.", tree_statement(&tree, &r.record))
    });
    let treed = format!(" A third is the record writer's: where the run depends on one work tree alone, its record names that tree and the clone's other trees are free; the rule reads which tree a mutation is in from the session's working directory and a plain 'git -C <tree> …', spelled from the root.{}", statement.unwrap_or_default());
    let held: Vec<String> = held.iter().map(|r| r.named()).collect();
    let around = if nested {
        format!(" This work tree contains the producer's, and 'git {}' can write inside it: run the command from a work tree that does not contain the producer's, or with 'git -C <that work tree> …'. From here 'git add', 'git commit', 'git stash' and a clean forced once pass, and so do a checkout, switch, reset, restore, merge, rebase, cherry-pick, revert or rm where this checkout ignores the producer's tree and its index tracks nothing there.", verb)
    } else {
        String::new()
    };
    block(format!("don't run 'git {}' while a producer you recorded is still running — {} names a live pid, and a tracked-tree mutation under a live producer is what the wait rule exists to prevent: the run is still writing, so a commit taken now dirties the worktree underneath it and its verdict has to be discarded and re-run. Two exits, both cheap: wait for that producer on its own artifact (loop on the recorded pid's liveness, '{WAIT_PID}', backgrounded so its completion notifies you), or — if the producer has already exited — delete its .run file, which is not a workaround but the statement of fact becoming false and being retracted. {WAIT_LIMIT}{}{} Read-only git ('status', 'log', 'diff', 'show') is untouched. If you genuinely need this mutation now, run it yourself with !<command>.", verb, held.join("; "), treed, around))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the two stash forms of the act set that only read
fn stash_read(sub: &[&str]) -> bool {
    matches!(sub, ["stash", "list" | "show", ..])
}

// spec: guard-kit/SPEC.md §The generic ruleset — the first mutation a live record holds, with every
// record holding it and whether one names a tree inside the mutation's own; git is asked only where a
// record names a tree and the directory can be read
fn first_held<'r>(ctx: &Ctx, writes: &[Mutation], runs: &'r [LiveRun], located: bool) -> Option<(String, Vec<&'r LiveRun>, bool)> {
    let trees: Vec<Option<WorkTree>> =
        runs.iter().map(|r| r.tree.work().filter(|_| located).and_then(|t| work_tree_at(t, &[]))).collect();
    writes.iter().find_map(|m| {
        let cwd = ctx.host().payload_cwd.as_deref().filter(|_| trees.iter().any(Option::is_some));
        let acting = cwd.zip(m.moves.as_ref()).and_then(|(cwd, moves)| {
            work_tree_at(cwd, &moves.iter().map(String::as_str).collect::<Vec<&str>>())
        });
        let mut nested = false;
        let held: Vec<&LiveRun> = runs
            .iter()
            .zip(&trees)
            .filter(|(_, tree)| match (&acting, tree) {
                (Some(here), Some(tree)) => {
                    let reached = holds(m, here, tree);
                    nested |= reached == Some(true);
                    reached.is_some()
                }
                _ => true,
            })
            .map(|(r, _)| r)
            .collect();
        (!held.is_empty()).then(|| (m.verb.clone(), held, nested))
    })
}

// spec: guard-kit/SPEC.md §The generic ruleset — `None` where a record's tree passes a mutation acting in
// `here`, else whether `here` contains that tree; held unless the two are told apart on disk as two
// trees of one repository or as unrelated trees of two
fn holds(m: &Mutation, here: &WorkTree, tree: &WorkTree) -> Option<bool> {
    let two = distinct(&here.common, &tree.common) && placed(here) && placed(tree);
    if !(apart(here, tree) || two) || !distinct(&here.top, &tree.top) {
        return Some(false);
    }
    if contains(here, tree) {
        return reaches_nest(m, here, tree).then_some(true);
    }
    (two && contains(tree, here)).then_some(false)
}

// spec: guard-kit/SPEC.md §The generic ruleset — whether a mutation from a containing tree can write
// inside the work tree nested in it
fn reaches_nest(m: &Mutation, here: &WorkTree, tree: &WorkTree) -> bool {
    match nest_class(&m.verb) {
        Some(Nest::Spares) => false,
        Some(Nest::ForcedTwice) => forced_twice(&m.args),
        Some(Nest::UnlessSetAside) => !walk::nest_set_aside(&here.top, &tree.top),
        Some(Nest::Held) | None => true,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — a clean's force count reaches two, by each `f` of a
// short-option cluster and each `--force` under any abbreviation git takes, up to a `--`
fn forced_twice(args: &[String]) -> bool {
    let mut n = 0;
    for a in args.iter().take_while(|a| *a != "--") {
        n += match (a.strip_prefix("--"), a.strip_prefix('-')) {
            (Some(long), _) => usize::from(!long.is_empty() && "force".starts_with(long)),
            (None, Some(short)) => short.matches('f').count(),
            _ => 0,
        };
    }
    n >= 2
}

fn placed(t: &WorkTree) -> bool {
    same_file(&t.top, &t.top)
}

fn contains(outer: &WorkTree, inner: &WorkTree) -> bool {
    std::path::Path::new(&inner.top).ancestors().any(|d| same_file(d, &outer.top))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a mutation's `-C` values in order; `None` under any
// other option that takes a value, under `--bare`, or where the shell would still expand a value
fn git_moves(ws: &[Word], globals: &[Global]) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for g in globals {
        match (g.name, g.value.and_then(|at| ws.get(at))) {
            ("-C", Some(w)) if !w.live.starts_with('~') && !w.value.starts_with('~') && !w.live.contains(['*', '?', '[', '{']) => {
                out.push(w.value.clone())
            }
            (name, None) if name != "--bare" && !name.contains('=') => {}
            _ => return None,
        }
    }
    Some(out)
}

// spec: guard-kit/SPEC.md §The generic ruleset — whether each mutation of the call acts where the payload
// and its own `-C` values state: no word changes directory, sources a file, sets a variable, configures
// git, names a git the read does not reach or lets a verb leave its tree, or names a locating variable
fn directory_holds(ctx: &Ctx, read: &[Vec<Word>]) -> Result<bool, Fault> {
    let plain = ctx.raw(ctx.cmd())?.replace("\\\n", "").replace("`\n", "").replace(['\'', '"', '\\', '`'], "");
    if names_locator(&plain) {
        return Ok(false);
    }
    let valued = ctx.word_read(ctx.cmd())?.is_some();
    let segments = granted_read(ctx, ctx.cmd())?;
    if defines_git(&segments, ctx.shell()) {
        return Ok(false);
    }
    for (passed, command) in segments.iter().zip(read) {
        let head = passed.len().saturating_sub(command.len());
        let led = git_words(command, ctx.shell()).is_some();
        let sub = git_words(command, ctx.shell()).and_then(|ws| git_globals(&ws).ok().flatten()).map(|(_, at)| at + head);
        if configures_git(command, ctx.shell()) || (led && sets_alias(command)) || sets_variable(ctx.shell(), passed, head, led) {
            return Ok(false);
        }
        for (i, w) in passed.iter().enumerate() {
            let masked = w.value.contains(SQ_MARK) || w.value.contains(DQ_MARK) || w.value.contains('\\');
            let opaque = !valued && masked && sub.map_or(true, |sub| i <= sub);
            if opaque || w.unresolved() || names_locator(&w.value) || (!led && leads_elsewhere(&w.value, i + 1 == passed.len())) {
                return Ok(false);
            }
            if sub.is_some_and(|sub| i > sub && leaves_tree(&passed[sub].value, &w.value, !valued && masked)) {
                return Ok(false);
            }
            for name in named_commands(w, led) {
                if changes_directory(&name) || (!led && name == "source") || (names_git(&name, ctx.shell()) && !(led && i == head)) {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

// spec: guard-kit/SPEC.md §The generic ruleset — a locating variable named in any case as a variable
// word: assigned, expanded, on an `env:` drive, after `-u`, or a word of its own; a fragment of another
fn names_locator(text: &str) -> bool {
    let t = text.to_ascii_uppercase();
    let b = t.as_bytes();
    let id = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
    let bound = |c: Option<&u8>| c.map_or(true, |c| c.is_ascii_whitespace() || b";&|(),".contains(c));
    GIT_LOCATORS.iter().any(|v| {
        t.match_indices(v).any(|(i, _)| {
            let end = i + b[i..].iter().take_while(|c| id(c)).count();
            let ident = &t[i..end];
            let prev = i.checked_sub(1).map(|p| &b[p]);
            let after_u = t[..i].ends_with("-U") && bound(i.checked_sub(3).map(|p| &b[p]));
            if (ident != *v && !ident.starts_with(&format!("{v}_"))) || (prev.is_some_and(id) && !after_u) {
                return false;
            }
            let assigned = t[end..].starts_with('=') || t[end..].starts_with("+=");
            let expanded = prev.is_some_and(|c| b"${%:!#".contains(c));
            let alone = (bound(prev) || after_u || prev == Some(&b'=')) && bound(b.get(end));
            assigned || expanded || alone
        })
    })
}

// spec: guard-kit/SPEC.md §The generic ruleset — a git alias set in the call, by `-c` apart or glued or by
// `--config-env`, its key in any case
fn sets_alias(command: &[Word]) -> bool {
    let values: Vec<String> = command.iter().map(|w| w.value.to_ascii_lowercase()).collect();
    values.iter().enumerate().any(|(i, v)| {
        let valued = i > 0 && matches!(values[i - 1].as_str(), "-c" | "--config-env");
        (valued && v.starts_with("alias.")) || v.starts_with("-calias.") || v.starts_with("--config-env=alias.")
    })
}

// spec: guard-kit/SPEC.md §The generic ruleset — a function definition whose body, from its opening brace or
// parenthesis to its close, names git
fn defines_git(segments: &[Vec<Word>], shell: Shell) -> bool {
    let mut depth = 0usize;
    for ws in segments {
        let open = definition_len(ws);
        depth += usize::from(open > 0);
        let body = &ws[open..];
        if depth > 0 && body.iter().any(|w| named_commands(w, false).iter().any(|n| names_git(n, shell))) {
            return true;
        }
        for w in body {
            match w.live.as_str() {
                "{" | "(" if depth > 0 => depth += 1,
                "}" | ")" => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    false
}

// spec: guard-kit/SPEC.md §The generic ruleset — the words opening a function definition through its
// opening brace or parenthesis, none where the segment opens none
pub(super) fn definition_len(ws: &[Word]) -> usize {
    let live = |i: usize| ws.get(i).map_or("", |w| w.live.as_str());
    let keyword = live(0) == "function";
    let mut at = usize::from(keyword);
    let glued = live(at).len() > 2 && live(at).ends_with("()");
    at += 1;
    let paren = glued
        || match (live(at), live(at + 1)) {
            ("()", _) => {
                at += 1;
                true
            }
            ("(", ")") => {
                at += 2;
                true
            }
            _ => false,
        };
    if (keyword || paren) && matches!(live(at), "{" | "(") {
        at + 1
    } else {
        0
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the command read past every leading assignment, one the
// harness view does not strip among them, a value holding a quote or a subscripted name, and past a function
// definition's opening, so its body's first command is read as a command of its own
fn past_assignments(ctx: &Ctx, passed: Vec<Word>) -> Vec<Word> {
    let mut command = past_wrappers(ctx, passed);
    loop {
        let open = definition_len(&command);
        if open > 0 {
            command.drain(..open);
        } else if ctx.shell() == Shell::Bash && command.first().is_some_and(|w| assigns(&w.value)) {
            command.remove(0);
        } else {
            return command;
        }
        command = past_wrappers(ctx, command);
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — a `git config`, whatever key it names; under a global
// option the walk cannot place, any word spelled `config`
fn configures_git(command: &[Word], shell: Shell) -> bool {
    let Some(words) = git_words(command, shell) else { return false };
    match git_globals(&words) {
        Ok(found) => found.is_some_and(|(_, at)| words[at] == "config"),
        Err(_) => words.contains(&"config"),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — an assignment ahead of a command, or a builtin that sets
// a variable, read where a command may start: past the wrappers, and after an opener or a bare `&`;
// in a PowerShell statement git does not lead, a word naming the environment or a computed word
fn sets_variable(shell: Shell, passed: &[Word], head: usize, led: bool) -> bool {
    if shell == Shell::PowerShell && !led {
        let names_environment = |w: &Word| {
            let v = w.value.to_ascii_lowercase();
            v.contains("env:") || v.contains("environment")
        };
        let computed = |w: &Word| w.live.starts_with(['(', '{']) || w.live.starts_with("@(");
        if passed.iter().any(|w| names_environment(w) || computed(w)) {
            return true;
        }
    }
    let inert = |w: &Word| INERT_EDITORS.contains(&w.value.as_str());
    let mut starts = true;
    for (i, w) in passed.iter().enumerate() {
        let glued = w.live.contains('&');
        let word = if glued { w.value.rsplit('&').next().unwrap_or("") } else { w.value.as_str() };
        let word = word.trim_start_matches('(');
        if starts || glued || i <= head {
            let rest = &passed[i + 1..];
            let sets = match word {
                "export" => rest.is_empty() || !rest.iter().all(inert),
                "printf" => rest.iter().any(|w| w.value.starts_with("-v")),
                _ => SETS_VARIABLE.contains(&word) || (assigns(word) && !inert(w)),
            };
            if sets && (shell == Shell::Bash || assigns(word)) {
                return true;
            }
        }
        starts = w.live.ends_with(['(', ')', '{', '&']) || lead_keyword(&w.live) || assigns(word);
    }
    false
}

// spec: guard-kit/SPEC.md §The generic ruleset — an option that lets a verb act outside its work tree,
// under any abbreviation git takes: `apply --unsafe-paths`, and `rebase --exec` or its `-x`
fn leaves_tree(verb: &str, arg: &str, opaque: bool) -> bool {
    match verb {
        "apply" => opaque || arg.starts_with("--uns"),
        "rebase" => opaque || arg.starts_with("--ex") || (arg.starts_with('-') && !arg.starts_with("--") && arg.contains('x')),
        _ => false,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the command names a word may hold, folded to lower case:
// in a segment git leads its pieces between the operators it holds unquoted, and elsewhere its pieces
// between operators and blanks however quoted, each with its last path component beside it
fn named_commands(w: &Word, led: bool) -> Vec<String> {
    const OPERATORS: &str = ";&|(){}<>,=!`";
    let split = !led || w.live.contains(|c| OPERATORS.contains(c));
    w.value
        .split(|c: char| split && (OPERATORS.contains(c) || (!led && c.is_whitespace())))
        .filter(|p| !p.is_empty())
        .flat_map(|p| {
            let p = p.to_ascii_lowercase();
            let leaf = p.rsplit(['/', '\\']).next().unwrap_or("").to_string();
            if led || leaf == p { vec![p] } else { vec![p, leaf] }
        })
        .collect()
}

// spec: guard-kit/SPEC.md §The generic ruleset — a directory-changing command by name, PowerShell's glued
// `cd..`, `cd\` and `cd~` among them
fn changes_directory(name: &str) -> bool {
    PS_LOCATION.contains(&name) || name.strip_prefix("cd").is_some_and(|r| !r.is_empty() && r.chars().all(|c| "./\\~".contains(c)))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a word that may change the directory under no command
// name: the dot that sources the file after it, a PowerShell script, or PowerShell's bare drive
fn leads_elsewhere(word: &str, last: bool) -> bool {
    let word = word.trim_start_matches(['(', '{']).to_ascii_lowercase();
    let b = word.as_bytes();
    (word == "." && !last) || word.ends_with(".ps1") || (b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':')
}

// spec: guard-kit/SPEC.md §The generic ruleset — a child that writes nothing has nothing for a later
// commit to corrupt, so it owes no record; read statement by statement across a bare `&`.
fn is_ro_background(ctx: &Ctx, s: &str) -> Result<bool, Fault> {
    let h = ctx.host();
    if !valued_targets(ctx, ctx.cmd())?.iter().all(|t| inert_value(t)) {
        return Ok(false);
    }
    let assigning = assigning_printf(ctx, ctx.cmd())?;
    let mut reads = 0usize;
    for seg in ctx.segments(s) {
        for statement in background_statements(&seg) {
            let statement = trim_start(statement);
            if statement.is_empty() || is_banner(statement, assigning) {
                continue;
            }
            if !is_ro_segment(h, statement) {
                return Ok(false);
            }
            reads += 1;
        }
    }
    Ok(reads >= 1 && ro_forms_clear_statements(ctx, ctx.cmd())?)
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `background_no_record`'s PowerShell shell form: a
// segment led by `Start-Process` or an alias, carrying no `-Wait` and no `-WhatIf` by any prefix.
fn ps_detaches(seg: &str, valued: Option<&str>) -> bool {
    let ws = words(trim_start(seg));
    let Some(head) = valued.or(ws.first().copied()) else { return false };
    if !["start-process", "saps", "start"].contains(&head.to_ascii_lowercase().as_str()) {
        return false;
    }
    !ws[1..].iter().any(|w| {
        let Some(p) = w.strip_prefix('-') else { return false };
        let (name, value) = match p.split_once(':') {
            Some((n, v)) => (n.to_ascii_lowercase(), Some(v)),
            None => (p.to_ascii_lowercase(), None),
        };
        let wait = name.len() >= 2 && "wait".starts_with(&name) && !value.is_some_and(|v| v.eq_ignore_ascii_case("$false"));
        wait || (name.len() >= 2 && "whatif".starts_with(&name))
    })
}

struct PsWrite {
    expands: bool,
    canonical: bool,
    treed: bool,
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `background_no_record`'s PowerShell exemption (1):
// `Set-Content -NoNewline`, a literal scratch `.run` path and an expandable value, and nothing else;
// `None` on a segment that is no `Set-Content`.
fn ps_record_write(ctx: &Ctx, seg: &str, raw_segs: &[String]) -> Option<PsWrite> {
    let seg = trim(seg);
    let ws = words(seg);
    if !ws.first()?.eq_ignore_ascii_case("set-content") {
        return None;
    }
    let (mut nonewline, mut path, mut value, mut positional) = (false, None, None, Vec::new());
    let mut canonical = true;
    let mut i = 1usize;
    while i < ws.len() {
        let w = ws[i];
        i += 1;
        let Some(p) = w.strip_prefix('-') else {
            positional.push(w);
            continue;
        };
        let name = p.to_ascii_lowercase();
        if !name.is_empty() && "nonewline".starts_with(&name) {
            nonewline = true;
        } else if name == "path" || name == "literalpath" {
            path = ws.get(i).copied();
            i += 1;
        } else if name == "value" {
            value = ws.get(i).copied();
            i += 1;
        } else {
            canonical = false;
        }
    }
    let mut positional = positional.into_iter();
    let path = path.or_else(|| positional.next());
    let value = value.or_else(|| positional.next());
    if positional.next().is_some() {
        canonical = false;
    }
    let path = path.map(|p| p.replace('\\', "/"));
    let expands = path.as_deref().is_some_and(|p| p.contains('$'));
    let h = ctx.host();
    let literal = path.as_deref().is_some_and(|p| {
        !p.contains(SQ_MARK) && !p.contains(DQ_MARK) && !p.contains(['$', '"', '\'', '`']) && p.ends_with(".run") && h.in_scratch(p)
    });
    let text = (value == Some(DQ_MARK)).then(|| raw_segs.iter().filter_map(|r| ps_value(r, seg)).find(|v| v.ends_with("`n"))).flatten();
    canonical = canonical && nonewline && literal && text.is_some();
    let treed = text.is_some_and(ps_value_states_tree);
    Some(PsWrite { expands, canonical, treed })
}

// spec: guard-kit/SPEC.md §The generic ruleset — the canonical write's value, read off the raw
// segment that masks to the skeleton's: one expandable string.
fn ps_value<'r>(raw_seg: &'r str, skel_seg: &str) -> Option<&'r str> {
    let r = trim(raw_seg);
    let (open, close) = (r.find('"')?, r.rfind('"')?);
    if close <= open || r[open + 1..close].contains('"') {
        return None;
    }
    let masked = format!("{}{}{}", &r[..open], DQ_MARK, &r[close + 1..]);
    (masked == skel_seg).then(|| &r[open + 1..close])
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `background_no_record`'s PowerShell exemption (2):
// the whole skeleton is one `while (<cond>) { <sleep> }`, `do { <sleep> } while (<cond>)` or
// `do { <sleep> } until (<cond>)`, its body one statement led by `Start-Sleep` or `sleep`.
fn ps_wait_loop(ctx: &Ctx, s: &str) -> bool {
    let s = trim(s);
    let b = s.as_bytes();
    let closing = |from: usize, open: u8, close: u8| -> Option<usize> {
        let mut depth = 0i32;
        for (k, &c) in b.iter().enumerate().skip(from) {
            if c == open {
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
        }
        None
    };
    let keyword = |at: usize, kw: &str| -> Option<usize> {
        let end = at + kw.len();
        (s.get(at..end)?.eq_ignore_ascii_case(kw) && b.get(end).is_some_and(|c| text::is_space(*c) || matches!(c, b'(' | b'{')))
            .then_some(end)
    };
    let skip = |mut at: usize| {
        while at < b.len() && text::is_space(b[at]) {
            at += 1;
        }
        at
    };
    let sleeps = |body: &str| {
        let segs: Vec<String> = ctx.segments(body).into_iter().filter(|g| !trim(g).is_empty()).collect();
        segs.len() == 1 && {
            let head = head_word(trim(&segs[0])).to_ascii_lowercase();
            head == "start-sleep" || head == "sleep"
        }
    };
    if let Some(at) = keyword(0, "while") {
        let open = skip(at);
        if b.get(open) != Some(&b'(') {
            return false;
        }
        let Some(cond_end) = closing(open, b'(', b')') else { return false };
        let body_open = skip(cond_end + 1);
        if b.get(body_open) != Some(&b'{') {
            return false;
        }
        return closing(body_open, b'{', b'}') == Some(b.len() - 1) && sleeps(&s[body_open + 1..b.len() - 1]);
    }
    let Some(at) = keyword(0, "do") else { return false };
    let body_open = skip(at);
    if b.get(body_open) != Some(&b'{') {
        return false;
    }
    let Some(body_close) = closing(body_open, b'{', b'}') else { return false };
    let tail = skip(body_close + 1);
    let Some(after) = keyword(tail, "while").or_else(|| keyword(tail, "until")) else { return false };
    let open = skip(after);
    b.get(open) == Some(&b'(')
        && closing(open, b'(', b')') == Some(b.len() - 1)
        && sleeps(&s[body_open + 1..body_close])
}

fn ps_background_no_record(ctx: &Ctx) -> Decided {
    let h = ctx.host();
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    let segs = ctx.segments(&s);
    let read = ctx.word_read(ctx.cmd())?;
    let head = |i: usize| read.as_ref().and_then(|r| r.get(i)).and_then(|ws| ws.first()).map(|w| w.value.as_str());
    if !(h.background || segs.iter().enumerate().any(|(i, g)| ps_detaches(g, head(i)))) {
        return Ok(None);
    }
    let raw_segs = ctx.segments(ctx.raw(ctx.cmd())?);
    let (mut recorded, mut treed) = (false, false);
    for g in &segs {
        if let Some(w) = ps_record_write(ctx, g, &raw_segs) {
            if w.expands {
                return Ok(None);
            }
            recorded |= w.canonical;
            treed |= w.canonical && w.treed;
        }
    }
    if (recorded && (treed || !h.tree_required())) || ps_wait_loop(ctx, &s) {
        return Ok(None);
    }
    let session = session_tree(ctx);
    if recorded && session.is_none() {
        return Ok(None);
    }
    let home = h.scratch_homes().into_iter().next().unwrap_or_default();
    let tree = session.filter(|t| !t.contains(['$', '`', '"']));
    let line = tree.as_deref().map(|t| format!("tree={t}`n")).unwrap_or_default();
    let lead = if recorded { "writes a liveness record whose value states no tree" } else { "backgrounds a process and writes no liveness record" };
    block(format!("this PowerShell call {lead} — re-issue it with the record written first, in this spelling: 'Set-Content -NoNewline -Path {h}/<key>.run -Value \"pid=$PID run=<key>`n{line}\"; try {{ <command> }} finally {{ Remove-Item {h}/<key>.run }}'.{n} $PID is the process running the command, so the record reads held exactly while the command runs, and the -NoNewline with each line's trailing `n is what makes the record parse: a plain Set-Content or a '>' writes a CRLF record, which reads as corrupt. Give a Start-Process launch -Wait inside that spelling rather than leaving it detached. The record is what gives the tracked-tree-mutation rule its reach, so a commit taken while this process is still writing is refused rather than silently taken. An inline wait loop owes no record; give it a deadline in its condition, 'while ((<cond>) -and (Get-Date) -lt '<yyyy-MM-dd HH:mm>') {{ Start-Sleep 5 }}', and test the condition again after it, since the loop ends alike at the deadline and on success. No guard grant applies under PowerShell, so the spelling costs one permission decision. If you genuinely need an unrecorded launch, run it yourself with !<command>.", h = home, n = tree_note(h.tree_required(), &tree, ps_statement)))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `wait_no_producer`'s clause (b) body test, which rule
// `background_no_record`'s exemption (2) takes: `sleep` statements and nothing else.
fn only_sleeps(ctx: &Ctx, body: &str) -> bool {
    let steps: Vec<String> = ctx.segments(body).into_iter().filter(|g| !trim(g).is_empty()).collect();
    !steps.is_empty() && steps.iter().all(|g| head_word(trim(g)) == "sleep")
}

struct LoopSpan {
    start: usize,
    cond: usize,
    open: usize,
    close: usize,
    commands: bool,
}

// spec: guard-kit/SPEC.md §The rule roster — rule `background_no_record`'s bash exemption (2): the
// call does no work its text shows, in a body, a condition or a statement outside a loop.
fn waits_only(ctx: &Ctx, s: &str, toks: &[(i32, bool, String, usize)]) -> Result<bool, Fault> {
    let mut loops: Vec<LoopSpan> = Vec::new();
    let (mut keyword, mut opened, mut nested) = (None, None, false);
    for (depth, _, tok, at) in toks.iter().filter(|t| t.1) {
        match tok.as_str() {
            "until" | "while" | "for" if *depth == 0 && keyword.is_none() => {
                keyword = Some((*at, at + tok.len(), tok != "for"))
            }
            "do" if *depth == 1 => {
                let (start, cond, commands) = keyword.take().unwrap_or((*at, *at, false));
                opened = Some(LoopSpan { start, cond, open: *at, close: *at, commands });
            }
            "do" => nested = true,
            "done" if *depth == 0 => {
                if let Some(span) = opened.take() {
                    loops.push(LoopSpan { close: *at, ..span });
                }
            }
            _ => {}
        }
    }
    if loops.is_empty() || nested {
        return Ok(false);
    }
    let text = |a: usize, b: usize| s.get(a.min(s.len())..b.min(s.len())).unwrap_or("");
    let stated = |t: &str| ctx.segments(t).into_iter().filter(|g| !trim(g).is_empty()).collect::<Vec<String>>();
    let shows_write = |g: &String| shell_backgrounds(g) || !wait_redirects_inert(ctx, g);
    for span in &loops {
        let body = text(span.open + 2, span.close);
        if !only_sleeps(ctx, body) || stated(body).iter().any(shows_write) {
            return Ok(false);
        }
        if span.commands && stated(text(span.cond, span.open)).iter().any(shows_write) {
            return Ok(false);
        }
    }
    let assigning = assigning_printf(ctx, ctx.cmd())?;
    let outside = |piece: &str| wait_statements_clear(ctx, piece, assigning);
    if !outside(text(0, loops[0].start)) {
        return Ok(false);
    }
    for (k, span) in loops.iter().enumerate() {
        let piece = text(span.close + 4, loops.get(k + 1).map_or(s.len(), |next| next.start));
        let (own, redirects) = (trim_start(piece), background_statements(piece)[0]);
        let inert = ctx.segments(redirects).len() == 1 && segment_core(redirects).is_empty() && wait_redirects_inert(ctx, redirects);
        let piece = if own.starts_with('&') && !own.starts_with("&&") {
            &own[1..]
        } else if redirects.len() < piece.len() && inert {
            &piece[redirects.len() + 1..]
        } else {
            piece
        };
        if !outside(piece) {
            return Ok(false);
        }
    }
    ro_forms_clear_statements(ctx, ctx.cmd())
}

pub fn background_no_record(ctx: &Ctx) -> Decided {
    if ctx.shell() == Shell::PowerShell {
        return ps_background_no_record(ctx);
    }
    let h = ctx.host();
    if has_expansion(ctx.raw(ctx.cmd())?) {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    if !(h.background || shell_backgrounds(&s)) {
        return Ok(None);
    }
    let home = h.scratch_homes().into_iter().next().unwrap_or_default();
    let records: Vec<String> = redirect_targets(&s).into_iter().filter(|t| t.ends_with(".run") && h.in_scratch(t)).collect();
    if !records.is_empty() {
        if !h.tree_required() || states_tree(ctx.raw(ctx.cmd())?, &records) {
            return Ok(None);
        }
        let Some(tree) = session_tree(ctx) else { return Ok(None) };
        let spelling = record_spelling(&home, Some(&tree));
        return block(format!("this call writes a liveness record that states no tree — re-issue it with the tree statement after the record's write, in this spelling: '{}'.{}", spelling, bash_note(ctx, &Some(tree))));
    }
    let tree = session_tree(ctx);
    let spelling = record_spelling(&home, tree.as_deref());
    let note = bash_note(ctx, &tree);
    let Some(toks) = loop_tokens(&s) else {
        if holds_loop(&s) {
            return unread(format!("a do/done the loop walk cannot balance; the form it decides is this call with the record written at the launch: '{}'{}", spelling, note));
        }
        return Ok(None);
    };
    if waits_only(ctx, &s, &toks)? || is_ro_background(ctx, &s)? {
        return Ok(None);
    }
    block(format!("this call backgrounds a child and writes no liveness record — re-issue it with the record written at the launch, in this spelling: '{}'.{} The 'wait' keeps the call alive until the child exits, so a backgrounded call's completion notification means the producer finished, and the trailing 'rm -f' retracts the record at exactly that moment. That spelling of an allowlisted command is granted outright, so complying costs no permission decision. The record buys two things nothing else does: it is what gives the tracked-tree-mutation rule its reach, so a commit taken while this child is still writing is refused rather than silently taken; and it is what lets the next arrival tell whether the producer is still writing instead of guessing at a process table. An inline wait loop and a read-only pipeline owe no record; a wait behind a script name cannot be read here and takes the record like any launch. If you genuinely need an unrecorded launch, run it yourself with !<command>.", spelling, note))
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `wait_no_producer`'s clause (c): a shell test,
// read past a leading `!`.
fn is_shell_test(seg: &str) -> bool {
    matches!(head_word(&command_word(&segment_core(seg))), "[" | "[[" | "test")
}

// spec: guard-kit/SPEC.md §The unread posture — whether any line of the skeleton holds a wait loop's word
fn holds_loop(s: &str) -> bool {
    s.split('\n').any(|line| words(line).iter().any(|w| matches!(*w, "until" | "while")))
}

pub fn wait_no_producer(ctx: &Ctx) -> Decided {
    let h = ctx.host();
    if has_expansion(ctx.raw(ctx.cmd())?) {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    if !(h.background || shell_backgrounds(&s)) {
        return Ok(None);
    }
    let Some((lead, cond, body, _)) = lone_loop(&s) else {
        if loop_tokens(&s).is_none() && holds_loop(&s) {
            return unread("a do/done the loop walk cannot balance".to_string());
        }
        return Ok(None);
    };
    if !wait_statements_clear(ctx, &lead, assigning_printf(ctx, ctx.cmd())?) {
        return Ok(None);
    }
    let stated = |t: &str| ctx.segments(t).into_iter().filter(|g| !trim(g).is_empty()).collect::<Vec<String>>();
    let conds = stated(&cond);
    if conds.is_empty() || !conds.iter().all(|g| is_shell_test(g)) || !only_sleeps(ctx, &body) {
        return Ok(None);
    }
    if !h.live_run_records().is_empty() {
        return Ok(None);
    }
    let home = h.scratch_homes().into_iter().next().unwrap_or_default();
    let tree = session_tree(ctx);
    block(format!("this call backgrounds a wait on a file condition while no liveness record names a live producer — nothing this session is entitled to wait on can make that condition true, so the loop would hold the turn open for nothing, to its time limit or until someone kills it. A wait launched to hold a turn open is the finding itself. Three lawful exits: (1) a shell producer is launched first, with its liveness record under {h}/ ('{s}'), and the wait then passes — or wait on that recorded pid's liveness instead ('{WAIT_PID}'), which ends with the producer; (2) an Agent child is awaited by its completion notification, which needs no wait loop at all — where your harness delivers your report through a handback call, end the turn without that call and the child's handback arrives as your next turn; (3) a question to your caller is asked and the turn ended, never waited on. {WAIT_LIMIT}{n} If you genuinely need this wait, run it yourself with !<command>.", h = home, s = record_spelling(&home, tree.as_deref()), n = bash_note(ctx, &tree)))
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `background_no_record`'s canonical bash spelling,
// the recorded launch every steer to a record names
// with the tree statement filled in where git answers the session's own work tree
fn record_spelling(home: &str, tree: Option<&str>) -> String {
    let stated = tree.map(|t| tree_statement(t, &format!("{}/<key>.run", home))).map(|s| s + "; ").unwrap_or_default();
    format!("<command> [<redirects>] & echo \"pid=$! run=<key>\" > {h}/<key>.run; {s}wait; rm -f {h}/<key>.run", h = home, s = stated)
}

fn tree_statement(tree: &str, record: &str) -> String {
    format!("echo \"tree={}\" >> {}", tree, record)
}

// spec: guard-kit/SPEC.md §The rule roster — the toplevel git answers for the payload's rooted working
// directory
fn session_tree(ctx: &Ctx) -> Option<String> {
    let cwd = ctx.host().payload_cwd.as_deref().filter(|c| walk::path_root(c).is_some())?;
    work_tree_at(cwd, &[]).map(|w| w.top)
}

// spec: guard-kit/SPEC.md §The rule roster — the corrective's word on the tree statement, where it names
// one: the whole-clone and the none statements under both values, `statement` spelling each by its
// value, and the owed statement under `required`.
fn tree_note(required: bool, tree: &Option<String>, statement: impl Fn(&str) -> String) -> String {
    let Some(_) = tree else { return String::new() };
    let owed = if required { " GUARD_KIT_RECORD_TREE=required owes one of the three on a recorded launch from inside a work tree." } else { "" };
    format!(" The 'tree=' line is for a run that depends on this work tree alone: it frees the clone's other trees from the tracked-tree-mutation rule. A run that depends on more writes it empty, {}, which holds the whole clone. A run that touches no tracked path, ref or stash in any tree writes {}, which holds nothing and costs one permission decision at launch.{}", statement(""), statement("none"), owed)
}

// spec: guard-kit/SPEC.md §The rule roster — the tree note in bash, its statements written under the
// first scratch home
fn bash_note(ctx: &Ctx, tree: &Option<String>) -> String {
    let h = ctx.host();
    tree_note(h.tree_required(), tree, bash_statement(&h.scratch_homes().into_iter().next().unwrap_or_default()))
}

fn bash_statement(home: &str) -> impl Fn(&str) -> String + '_ {
    move |v| format!("'{}'", tree_statement(v, &format!("{}/<key>.run", home)))
}

fn ps_statement(v: &str) -> String {
    format!("'tree={v}`n' as the value's second line")
}

// spec: guard-kit/SPEC.md §The rule roster — arm (B0)'s tree statement: a rooted path git answers one
// work tree for, the payload's working directory's or a declared root's, the same by git dir and toplevel
fn launch_tree(ctx: &Ctx, tree: &str) -> bool {
    let h = ctx.host();
    let cwd = h.payload_cwd.as_deref().filter(|c| walk::path_root(c).is_some());
    if walk::path_root(tree).is_none() {
        return false;
    }
    let Some(a) = work_tree_at(tree, &[]) else { return false };
    let declared = match &h.declaration {
        Declaration::Declared(root) => Some(root.as_str()),
        _ => None,
    };
    [cwd, declared]
        .into_iter()
        .flatten()
        .filter_map(|c| work_tree_at(c, &[]))
        .any(|b| same_file(&a.git_dir, &b.git_dir) && same_file(&a.top, &b.top))
}

fn wait_redirects_inert(ctx: &Ctx, seg: &str) -> bool {
    ctx.redirect_pairs(seg).iter().filter(|p| !p.is_empty()).all(|p| inert_target(strip_redirect_op(p)))
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `bounded_wait`'s clause (c): the loop condition
// is held to the read-only segment test plus the shell tests and `kill -0`.
fn is_wait_condition_segment(ctx: &Ctx, seg: &str, inert: bool) -> bool {
    if !inert {
        return false;
    }
    let cw = command_word(&segment_core(seg));
    match head_word(&cw) {
        "[" | "[[" | "test" => true,
        "kill" => grep_q("(^|[[:space:]])-0([[:space:]]|$)", &cw),
        _ => is_ro_segment(ctx.host(), &cw),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `bounded_wait`'s clause (d): every segment
// after the loop, a statement or a piped reader, meets rule `ro_pipeline`'s own test.
fn is_wait_tail_segment(ctx: &Ctx, seg: &str, inert: bool, assigning: bool) -> bool {
    if !inert {
        return false;
    }
    let core = segment_core(seg);
    let core = trim_start(&core);
    core.is_empty() || is_banner(core, assigning) || is_ro_segment(ctx.host(), core)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `background_no_record`'s exemption (2) statement
// test, which rule `wait_no_producer`'s clause (b) takes for a lead: every statement of the piece
// passes the tail's test and none ends in a bare `&`.
fn wait_statements_clear(ctx: &Ctx, piece: &str, assigning: bool) -> bool {
    ctx.segments(piece)
        .iter()
        .filter(|g| !trim(g).is_empty())
        .all(|g| !shell_backgrounds(g) && is_wait_tail_segment(ctx, trim(g), wait_redirects_inert(ctx, g), assigning))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a skeleton carrying a `while`/`until` loop with
// exactly one balanced `do … done` span: what stands ahead of it, its condition, its body and what
// follows it, cut at the walk's own keywords.
fn lone_loop(s: &str) -> Option<(String, String, String, String)> {
    let toks = loop_tokens(s)?;
    let keyword = |w: &str| toks.iter().filter(|t| t.1 && t.2 == w).map(|t| t.3).collect::<Vec<usize>>();
    let (opens, closes) = (keyword("do"), keyword("done"));
    if opens.len() != 1 || closes.len() != 1 {
        return None;
    }
    let (open, close) = (opens[0], closes[0]);
    let (_, _, first, at) = toks.iter().find(|t| t.1 && matches!(t.2.as_str(), "until" | "while" | "for"))?;
    if first == "for" || *at > open {
        return None;
    }
    let joined = format!("{};", s.replace('\n', ";"));
    let part = |a: usize, b: usize| joined.get(a..b).unwrap_or("").to_string();
    Some((part(0, *at), part(at + first.len(), open), part(open + 2, close), part(close + 4, joined.len())))
}

// spec: guard-kit/SPEC.md §The rule roster — the key, the record path, the removed path and the
// tree statement's path, empty under the `dq` placeholder
type Tail = (String, String, String, Option<String>);

// spec: guard-kit/SPEC.md §The rule roster — rule `bounded_wait`'s arm (B) template match on the
// tail after the launch's `&`: the record statement byte for byte, then optionally the tree
// statement on the same record path, each argument its quoted literal or the `dq` placeholder.
fn launch_tail(t: &str, placeholder: bool) -> Option<Tail> {
    let b = t.as_bytes();
    let mut i = 0usize;
    let ws = |i: &mut usize| {
        let s = *i;
        while *i < b.len() && text::is_space(b[*i]) {
            *i += 1;
        }
        *i > s
    };
    let lit = |i: &mut usize, l: &str| {
        if t[*i..].starts_with(l) {
            *i += l.len();
            true
        } else {
            false
        }
    };
    let word = |i: &mut usize| -> Option<String> {
        let s = *i;
        while *i < b.len() && !text::is_space(b[*i]) && !b";&|<>\"'`$\\".contains(&b[*i]) {
            *i += 1;
        }
        (*i > s).then(|| t[s..*i].to_string())
    };
    let sep = |i: &mut usize| {
        ws(i);
        if *i < b.len() && (b[*i] == b';' || b[*i] == b'\n') {
            *i += 1;
            ws(i);
            true
        } else {
            false
        }
    };
    if !ws(&mut i) || !lit(&mut i, "echo ") {
        return None;
    }
    let key = if placeholder {
        if !lit(&mut i, DQ_MARK) {
            return None;
        }
        String::new()
    } else {
        if !lit(&mut i, "\"pid=$! run=") {
            return None;
        }
        let s = i;
        while i < b.len() && (b[i].is_ascii_alphanumeric() || b"._-".contains(&b[i])) {
            i += 1;
        }
        if i == s {
            return None;
        }
        let k = t[s..i].to_string();
        if !lit(&mut i, "\"") {
            return None;
        }
        k
    };
    if !lit(&mut i, " > ") {
        return None;
    }
    let path = word(&mut i)?;
    let mut tree = None;
    let mut j = i;
    if sep(&mut j) {
        let stated = if placeholder {
            (lit(&mut j, "echo ") && lit(&mut j, DQ_MARK) && lit(&mut j, " >> ")).then(|| word(&mut j)).flatten().map(|p| (String::new(), p))
        } else {
            tree_stated(&t[j..]).map(|(v, p, n)| {
                j += n;
                (v, p)
            })
        };
        if let Some((v, _)) = stated.filter(|(_, p)| *p == path) {
            tree = Some(v);
            i = j;
        }
    }
    if !sep(&mut i) || !lit(&mut i, "wait") {
        return None;
    }
    ws(&mut i);
    let finish = |mut j: usize| {
        if j < b.len() && b[j] == b';' {
            j += 1;
        }
        while j < b.len() && text::is_space(b[j]) {
            j += 1;
        }
        j == b.len()
    };
    let mut j = i;
    if sep(&mut j) && lit(&mut j, "rm") && ws(&mut j) && lit(&mut j, "-f") && ws(&mut j) {
        if let Some(rm) = word(&mut j) {
            ws(&mut j);
            if finish(j) {
                return Some((key, path, rm, tree));
            }
        }
    }
    finish(i).then(|| (key, path, String::new(), tree))
}

// spec: guard-kit/SPEC.md §The rule roster — the one reader of arm (B0)'s tree statement, at the head of
// `t`: its value, free of quote, `$`, backquote, escape and newline, its path and the length read.
fn tree_stated(t: &str) -> Option<(String, String, usize)> {
    let rest = t.strip_prefix("echo \"tree=")?;
    let n = rest.find(['"', '$', '`', '\\', '\n'])?;
    let tail = rest[n..].strip_prefix("\" >> ")?;
    let p = tail.find(|c: char| c.is_whitespace() || ";&|<>\"'`$\\".contains(c)).unwrap_or(tail.len());
    (p > 0).then(|| (rest[..n].to_string(), tail[..p].to_string(), t.len() - tail.len() + p))
}

// spec: guard-kit/SPEC.md §The rule roster — arm (B0)'s tree statement's value: rooted, empty or the
// word `none`, in both the bash and the PowerShell arm
fn tree_value_ok(v: &str) -> bool {
    v.is_empty() || v == "none" || walk::path_root(v).is_some()
}

fn ps_value_states_tree(value: &str) -> bool {
    value.split("`n").nth(1).and_then(|l| l.strip_prefix("tree=")).is_some_and(tree_value_ok)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `background_no_record`'s exemption (1) under
// `required`: a rooted, empty or none tree statement standing alone after the write of a record the
// call makes.
fn states_tree(raw: &str, records: &[String]) -> bool {
    raw.match_indices("echo \"tree=").any(|(at, _)| {
        let Some((v, path, n)) = tree_stated(&raw[at..]) else { return false };
        let before = raw[..at].trim_end_matches([' ', '\t']);
        let after = raw[at + n..].trim_start_matches([' ', '\t']);
        before.ends_with([';', '\n'])
            && (after.is_empty() || after.starts_with([';', '\n']))
            && tree_value_ok(&v)
            && records.contains(&path)
            && redirect_targets(&raw[..at]).contains(&path)
    })
}

// spec: guard-kit/SPEC.md §The generic ruleset — `^(.*[^&>])&<tail>`: the rightmost `&` that leaves
// a launch ending in neither `&` nor `>` and a tail that parses.
fn split_launch(s: &str, placeholder: bool) -> Option<(String, Tail)> {
    let b = s.as_bytes();
    for at in (1..b.len()).rev() {
        if b[at] != b'&' || matches!(b[at - 1], b'&' | b'>') {
            continue;
        }
        if let Some(t) = launch_tail(&s[at + 1..], placeholder) {
            return Some((s[..at].to_string(), t));
        }
    }
    None
}

// spec: guard-kit/SPEC.md §The generic ruleset — the literal test's one exemption: the call with arm
// (B)'s template statement set aside and its tree statement read without its quote pair, `None` where
// no statement matches the template.
pub(super) fn record_set_aside(raw: &str) -> Option<String> {
    let (launch, (key, path, _, tree)) = split_launch(raw, false)?;
    let tail = &raw[launch.len() + 1..];
    let template = format!("echo \"pid=$! run={}\" > {}", key, path);
    let at = tail.find(&template)?;
    let rest = &tail[at + template.len()..];
    let rest = match tree {
        Some(t) => rest.replacen(&tree_statement(&t, &path), &format!("echo tree={} >> {}", t, path), 1),
        None => rest.to_string(),
    };
    Some(format!("{}&{}{}", launch, &tail[..at], rest))
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `bounded_wait`'s arm (B), the recorded launch:
// exactly the canonical launch-record-wait spelling, its launched command granted, bounded and
// writing only gitignored or inert targets.
fn recorded_launch(ctx: &Ctx) -> Result<bool, Fault> {
    let h = ctx.host();
    let raw = ctx.raw(ctx.cmd())?;
    match raw.find("run=") {
        Some(i) if raw[i + 4..].contains(".run") => {}
        _ => return Ok(false),
    }
    let Some((launch, (key, path, rmpath, tree))) = split_launch(raw, false) else { return Ok(false) };
    if !rmpath.is_empty() && rmpath != path {
        return Ok(false);
    }
    let want = h.lexical(&path);
    let record = format!("{}.run", key);
    if !h.scratch_homes().iter().any(|d| h.anchored(d) + "/" + &record == want) {
        return Ok(false);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    if s.contains(['\'', '"']) {
        return Ok(false);
    }
    let Some((slaunch, (_, spath, _, stree))) = split_launch(&s, true) else { return Ok(false) };
    let launch_cmd = Cmd::new(launch);
    let ls = ctx.view(&launch_cmd, SqDqHd)?;
    if slaunch != ls || spath != path || stree.is_some() != tree.is_some() {
        return Ok(false);
    }
    if tree.as_deref().is_some_and(|t| !t.is_empty() && !launch_tree(ctx, t)) {
        return Ok(false);
    }
    if ctx.view(ctx.cmd(), Sq)?.matches('$').count() != 1 {
        return Ok(false);
    }
    if ls.contains([';', '|', '\n']) || ls.contains("<<") || ls.contains("&&") || shell_backgrounds(&ls) {
        return Ok(false);
    }
    if ctx.redirect_pairs(&ls).iter().any(|p| dups_onto_file(p)) {
        return Ok(false);
    }
    let Some(lv) = ctx.dequoted(&launch_cmd)? else { return Ok(false) };
    let Ok(ws) = unredirected_words(&ls, &lv) else { return Ok(false) };
    let ws = unsentinel(&ws);
    if !h.allow_inners().iter().any(|i| allow_match(&ws, i)) {
        return Ok(false);
    }
    if !matches!(ctx.under("grant_path_slot", |g| slot_reach(g, &launch_cmd, true))?, Reach::Clean) {
        return Ok(false);
    }
    if ctx.under("rm_tracked", |r| rm_tracked_reach(r, ctx.cmd()))?.is_some() {
        return Ok(false);
    }
    if ctx.under("script_interpreter", |r| interpreter_reach(r, ctx.cmd()))?.is_some() {
        return Ok(false);
    }
    let mut targets: Vec<String> = Vec::new();
    for tgt in valued_targets(ctx, &launch_cmd)? {
        if inert_value(&tgt) {
            continue;
        }
        if tgt.contains(SQ_MARK) || tgt.contains(DQ_MARK) {
            return Ok(false);
        }
        targets.push(tgt);
    }
    targets.push(path);
    Ok(targets.iter().all(|t| h.ignored(t) && !through_link(h, t)))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the same refusal under PowerShell, on a `Set-Content`, an
// `Add-Content` or a redirect of a literal text; an operand another operator works out is not read
fn ps_untaken_tree(ctx: &Ctx, c: &Cmd) -> Result<Option<(String, String)>, Fault> {
    let tokens = write_tokens(ctx.raw(c)?).unwrap_or_default();
    let record = |v: &str| Some(v.replace('\\', "/")).filter(|p| p.ends_with(".run") && ctx.host().in_scratch(p));
    for pipeline in tokens.split(|t| *t == Token::End) {
        let (mut written, mut stated) = (None, None);
        for command in pipeline.split(|t| *t == Token::Pipe) {
            let mut head = None;
            let mut texts = Vec::new();
            let mut worked_out = false;
            for (k, t) in command.iter().enumerate() {
                let Token::Word { value, quoted } = t else { continue };
                let named = value.to_ascii_lowercase();
                let sets = head.get_or_insert(match named.as_str() {
                    _ if *quoted => Some(false),
                    "set-content" | "add-content" | "sc" | "ac" => Some(true),
                    "echo" | "write-output" | "write" => Some(false),
                    _ => None,
                });
                let value = value.strip_prefix('-').filter(|_| !quoted).and_then(|p| p.split_once(':')).map_or(value.as_str(), |(_, v)| v);
                worked_out |= !quoted && (named == "-f" || named.starts_with('-') && named.ends_with("replace") || named.starts_with(".replace"));
                if k > 0 && command[k - 1] == Token::Redirect || *sets == Some(true) {
                    written = written.or_else(|| record(value));
                }
                texts.push(value);
            }
            if head.flatten().is_some() && !worked_out {
                let lines = texts.iter().flat_map(|v| v.split('\n')).filter_map(|l| l.trim_end_matches('\r').strip_prefix("tree="));
                stated = stated.or_else(|| lines.filter(|v| !v.contains(['$', '`'])).find(|v| !tree_value_ok(v)));
            }
        }
        if let (Some(record), Some(v)) = (written, stated) {
            return Ok(Some((v.to_string(), record)));
        }
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `bounded_wait`'s one refusal: the value of a tree
// statement an `echo` or a `printf` writes to a record, and that record's path, where no reader takes the
// value; one the shell or the format fills in is not read
pub(super) fn untaken_tree(ctx: &Ctx, c: &Cmd) -> Result<Option<(String, String)>, Fault> {
    if !ctx.raw(c)?.contains("tree=") {
        return Ok(None);
    }
    if ctx.shell() == Shell::PowerShell {
        return ps_untaken_tree(ctx, c);
    }
    let mut open = Compounds::default();
    for statement in written_statements(ctx.word_read(c)?.unwrap_or_default()) {
        let targets = redirects(std::slice::from_ref(&statement), '\\').unwrap_or_default();
        let record = targets.iter().map(|(_, t)| t).find(|t| t.ends_with(".run") && ctx.host().in_scratch(t));
        let elsewhere = targets.iter().any(|&(stdout, _)| stdout);
        let inside = open.step(&statement, elsewhere || record.is_some());
        let run = past_wrappers(ctx, passed_words(&statement, '\\'));
        let found = stated_tree(&run).or(inside);
        match (found, record) {
            (Some(v), Some(record)) => return Ok(Some((v, record.clone()))),
            (Some(v), None) if !elsewhere => open.stated.push(v),
            _ => {}
        }
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the word read's segments, one cut at the `|` of a `>|`
// joined again and one a bare `&` ends inside cut there
fn written_statements(read: Vec<Vec<Word>>) -> Vec<Vec<Word>> {
    let mut joined: Vec<Vec<Word>> = Vec::new();
    for ws in read {
        match joined.last_mut().filter(|open| open.last().is_some_and(|w| clobber_cut(&w.live))) {
            Some(open) => open.extend(ws),
            None => joined.push(ws),
        }
    }
    joined.into_iter().flat_map(|ws| background_words(&ws).unwrap_or_else(|| vec![ws])).collect()
}

// spec: guard-kit/SPEC.md §The generic ruleset — the first tree value no reader takes that an `echo` or a
// `printf` states at the start of a word or of a line inside one
fn stated_tree(run: &[Word]) -> Option<String> {
    let (head, args) = run.split_first()?;
    let options = args.iter().map_while(|w| w.value.strip_prefix('-').filter(|o| !o.is_empty() && o.bytes().all(|c| b"neE".contains(&c))));
    let escapes = match head.value.as_str() {
        "echo" => options.flat_map(str::chars).filter(|c| *c != 'n').last() == Some('e'),
        "printf" => true,
        _ => return None,
    };
    args.iter().filter(|w| !w.live.contains('~')).find_map(|w| {
        let lines = w.value.split('\n').flat_map(|l| l.split(if escapes { "\\n" } else { "\n" }));
        let mut stated = lines.filter_map(|l| l.strip_prefix("tree=")).filter(|v| !v.contains(['$', '`', '%']));
        stated.find(|v| !tree_value_ok(v)).map(str::to_string)
    })
}

// spec: guard-kit/SPEC.md §The generic ruleset — the statements a loop, an `if`, a `case` or a `{` holds
// open, each with the count of values stated ahead of it, so the redirect behind its last word reaches those inside
#[derive(Default)]
struct Compounds {
    open: Vec<(bool, usize)>,
    stated: Vec<String>,
}

impl Compounds {
    // spec: guard-kit/SPEC.md §The generic ruleset — the first value stated inside the statement this one ends,
    // where this one carries a redirect
    fn step(&mut self, statement: &[Word], redirected: bool) -> Option<String> {
        let mut ws = statement.iter();
        while let Some(w) = ws.next() {
            let word = w.live.split(['>', '<']).next().unwrap_or("").trim_start_matches('(');
            let opens = |case| (case, self.stated.len());
            match word.trim_end_matches(')') {
                "if" | "while" | "until" | "{" => self.open.push(opens(false)),
                "for" | "select" => {
                    self.open.push(opens(false));
                    return None;
                }
                "case" => {
                    self.open.push(opens(true));
                    ws.nth(1);
                }
                "then" | "do" | "else" | "elif" | "!" | "time" | "" => {}
                "fi" | "done" | "esac" | "}" => {
                    let (_, from) = self.open.pop()?;
                    let inside = self.stated.get(from).filter(|_| redirected).cloned();
                    if redirected {
                        self.stated.truncate(from);
                    }
                    return inside;
                }
                _ if word.ends_with(')') && self.open.last().is_some_and(|&(case, _)| case) => {}
                _ => return None,
            }
        }
        None
    }
}

pub fn bounded_wait(ctx: &Ctx) -> Decided {
    if let Some((value, record)) = untaken_tree(ctx, ctx.cmd())? {
        let cwd = ctx.host().payload_cwd.as_deref().filter(|c| walk::path_root(c).is_some());
        let named = cwd.and_then(|c| work_tree_at(&format!("{c}/{value}"), &[])).map(|w| w.top).or_else(|| session_tree(ctx));
        let rooted = named.as_deref().unwrap_or("<the work tree's rooted path>");
        let ps = ctx.shell() == Shell::PowerShell;
        let spelling = if ps { format!("tree={rooted}`n") } else { tree_statement(rooted, &record) };
        let note = if ps { tree_note(ctx.host().tree_required(), &named, ps_statement) } else { bash_note(ctx, &named) };
        return block(format!("this call writes 'tree={value}' to the liveness record {record}, and no reader takes that value, so the record would hold the whole clone without saying so — the value is a rooted path, empty, or the word none. For a run that depends on one work tree, re-issue the call with the tree statement in this spelling: '{spelling}'.{note} A record is ended by removing it, which this rule does not read."));
    }
    if ctx.shell() == Shell::PowerShell {
        return Ok(None);
    }
    let raw = ctx.raw(ctx.cmd())?;
    if has_substitution(raw) || noclobber(&ctx.view(ctx.cmd(), SqDqHd)?) || refused(ctx, ctx.cmd())? {
        return Ok(None);
    }
    if recorded_launch(ctx)? {
        return allow("recorded launch of an allowlisted command (shell-guard auto-allow)");
    }
    let Some(wait) = wait_loop(ctx, ctx.cmd())? else { return Ok(None) };
    let assigning = assigning_printf(ctx, ctx.cmd())?;
    for seg in ctx.segments(&wait.tail) {
        let seg = trim_start(&seg);
        if !seg.is_empty() && !is_wait_tail_segment(ctx, seg, wait.inert, assigning) {
            return Ok(None);
        }
    }
    allow("bounded in-turn wait (shell-guard auto-allow)")
}

// spec: guard-kit/SPEC.md §The rule roster — what arm (A)'s loop test leaves of a command: the
// statements after its loop in the `sq dq hd` view, and whether every redirect target is inert
pub(super) struct WaitLoop {
    pub tail: String,
    pub inert: bool,
}

// spec: guard-kit/SPEC.md §The rule roster — rule `bounded_wait`'s arm (A) loop test over a command,
// clauses (0) and (a) to (c) with clause (e)'s surviving-quote decline and the declared-forms reader;
// arm (A) holds the tail to clause (d), and rule `shell_wrapper` reads a wrapped operand with it.
pub(super) fn wait_loop(ctx: &Ctx, c: &Cmd) -> Result<Option<WaitLoop>, Fault> {
    let s = ctx.view(c, SqDqHd)?;
    if s.contains(['\'', '"']) || shell_backgrounds(&s) {
        return Ok(None);
    }
    let Some((lead, cond, body, tail)) = lone_loop(&s) else { return Ok(None) };
    if !trim(&lead).is_empty() {
        return Ok(None);
    }
    let inert = valued_targets(ctx, c)?.iter().all(|t| inert_value(t));
    let mut sleeps = 0usize;
    for seg in ctx.segments(&body) {
        let seg = trim(&seg);
        if seg.is_empty() {
            continue;
        }
        let bt = words(seg);
        if bt.len() != 2 || bt[0] != "sleep" || !bt[1].chars().all(|c| c.is_ascii_digit() || c == '.') {
            return Ok(None);
        }
        sleeps += 1;
    }
    if sleeps == 0 {
        return Ok(None);
    }
    let mut conds = 0usize;
    for seg in ctx.segments(&cond) {
        let seg = trim_start(&seg);
        if seg.is_empty() {
            continue;
        }
        if !is_wait_condition_segment(ctx, seg, inert) {
            return Ok(None);
        }
        conds += 1;
    }
    if conds == 0 || !ro_forms_clear(ctx, c)? {
        return Ok(None);
    }
    Ok(Some(WaitLoop { tail, inert }))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §The rule roster — a locating variable keeps the block only as a variable
    // word, never as a fragment of a message, a path or another name
    #[test]
    fn a_locator_holds_as_a_variable_word_and_never_as_a_fragment() {
        let held = [
            "GIT_DIR=/o git commit",
            "env GIT_WORK_TREE=/o git commit",
            "export GIT_CONFIG_COUNT=1; git commit",
            "git commit -m $GIT_DIR",
            "git commit -m ${git_dir}",
            "$env:GIT_DIR+=1; git commit",
            "Remove-Item env:GIT_INDEX_FILE",
            "env -u GIT_DIR git commit",
            "env -uGIT_DIR git commit",
            "env --unset=GIT_DIR git commit",
            "unset GIT_CEILING_DIRECTORIES; git commit",
            "[Environment]::SetEnvironmentVariable(GIT_DIR, x)",
        ];
        for c in held {
            assert!(names_locator(c), "{c} should name a locator");
        }
        let free = [
            "git commit -m fix git_dirs read",
            "git commit -- src/git_config.rs",
            "git add MYGIT_DIR=1 notes/git_namespace.md",
            "git commit -m GIT_DIRS",
        ];
        for c in free {
            assert!(!names_locator(c), "{c} should name no locator");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — arm (B0)'s one tree-statement reader takes a rooted
    // value and the empty whole-clone one, and nothing it cannot read literally
    #[test]
    fn the_tree_statement_reader_takes_a_rooted_or_empty_value() {
        assert_eq!(tree_stated("echo \"tree=/r/w\" >> .tmp/k.run; wait"), Some(("/r/w".into(), ".tmp/k.run".into(), 30)));
        assert_eq!(tree_stated("echo \"tree=\" >> .tmp/k.run"), Some((String::new(), ".tmp/k.run".into(), 26)));
        for off in ["echo \"tree=/r/$w\" >> .tmp/k.run", "echo 'tree=/r/w' >> .tmp/k.run", "echo \"tree=/r/w\" > .tmp/k.run", "printf 'tree=\\n' >> .tmp/k.run"] {
            assert_eq!(tree_stated(off), None, "{:?}", off);
        }
        let tail = |t: &str| launch_tail(t, false).and_then(|(_, _, _, tree)| tree);
        assert_eq!(tail(" echo \"pid=$! run=k\" > .tmp/k.run; echo \"tree=\" >> .tmp/k.run; wait; rm -f .tmp/k.run"), Some(String::new()));
        assert_eq!(tail(" echo \"pid=$! run=k\" > .tmp/k.run; echo \"tree=/r/w\" >> .tmp/k.run; wait"), Some("/r/w".into()));
    }

    // spec: guard-kit/SPEC.md §The rule roster — exemption (1)'s value under `required`, in the bash
    // statement and the PowerShell record's value alike: rooted, empty or the word `none`
    #[test]
    fn a_stated_tree_value_is_rooted_empty_or_none() {
        for ok in ["", "none", "/r/w", "C:/r/w"] {
            assert!(tree_value_ok(ok), "{ok:?}");
        }
        for off in ["None", " none", "none ", "r/w", "~/w"] {
            assert!(!tree_value_ok(off), "{off:?}");
        }
        assert!(ps_value_states_tree("pid=$PID run=b`ntree=none`n"));
        assert!(!ps_value_states_tree("pid=$PID run=b`ntree=None`n"));
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `background_no_record`'s exemption (1) under
    // `required`: a rooted, empty or none statement standing alone after the write of the call's record
    #[test]
    fn a_required_record_states_its_tree_after_its_write() {
        let records = vec![".tmp/k.run".to_string()];
        let head = "make > .tmp/k.log 2>&1 & echo \"pid=$! run=k\" > .tmp/k.run; ";
        for stated in [
            "echo \"tree=/r/w\" >> .tmp/k.run; wait",
            "echo \"tree=\" >> .tmp/k.run; wait",
            "echo \"tree=C:/r/w\" >> .tmp/k.run",
            "echo \"tree=none\" >> .tmp/k.run; wait",
        ] {
            assert!(states_tree(&format!("{}{}", head, stated), &records), "{:?}", stated);
        }
        for off in [
            "echo \"tree=r/w\" >> .tmp/k.run; wait",
            "echo \"tree=None\" >> .tmp/k.run; wait",
            "echo \"tree=/r/w\" >> .tmp/j.run; wait",
            "printf 'tree=/r/w\\n' >> .tmp/k.run; wait",
            "echo \"tree=/r/w\" >> .tmp/k.run && wait",
            "wait",
        ] {
            assert!(!states_tree(&format!("{}{}", head, off), &records), "{:?}", off);
        }
        assert!(!states_tree("true; echo \"tree=/r/w\" >> .tmp/k.run; make & echo \"pid=$! run=k\" > .tmp/k.run", &records), "the statement follows the record's write");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the act set, each verb once with the nest class its
    // bullet names, and a read-only verb outside it
    #[test]
    fn each_act_set_verb_takes_the_nest_class_its_spec_bullet_names() {
        let class = |v: &str| nest_class(v).map(|n| n as u8);
        let classes = [
            (Nest::Spares, &["add", "commit", "stash"][..]),
            (Nest::ForcedTwice, &["clean"][..]),
            (
                Nest::UnlessSetAside,
                &["checkout", "switch", "reset", "restore", "merge", "rebase", "cherry-pick", "revert", "rm"][..],
            ),
            (Nest::Held, &["mv", "apply", "am"][..]),
        ];
        let mut seen = 0;
        for (n, verbs) in classes {
            for v in verbs {
                assert_eq!(class(v), Some(n as u8), "{}", v);
                seen += 1;
            }
        }
        assert_eq!(seen, ACT_SET.len(), "the act set holds a verb no class names");
        let mut verbs: Vec<&str> = ACT_SET.iter().map(|(v, _)| *v).collect();
        verbs.sort_unstable();
        verbs.dedup();
        assert_eq!(verbs.len(), ACT_SET.len(), "a verb is listed twice");
        for v in ["status", "log", "diff", "show", "fetch"] {
            assert_eq!(class(v), None, "{}", v);
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — the corrective names the whole-clone and the none
    // statements under both values, the owed statement under `required` alone, and nothing outside a
    // work tree
    #[test]
    fn the_tree_note_names_the_empty_and_none_statements_and_the_owed_one() {
        let tree = Some("/r/w".to_string());
        let empty = "'echo \"tree=\" >> .tmp/<key>.run'";
        let none = "'echo \"tree=none\" >> .tmp/<key>.run'";
        let optional = tree_note(false, &tree, bash_statement(".tmp"));
        assert!(optional.contains(empty) && optional.contains(none) && !optional.contains("required"), "{optional}");
        assert!(tree_note(true, &tree, bash_statement(".tmp")).contains("GUARD_KIT_RECORD_TREE=required owes one of the three"));
        assert!(tree_note(false, &tree, ps_statement).contains("'tree=none`n' as the value's second line"));
        assert_eq!(tree_note(true, &None, bash_statement(".tmp")), "");
    }
}
