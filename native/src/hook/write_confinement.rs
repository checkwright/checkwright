// spec: guard-kit/SPEC.md §The declared confinement root — write-confinement-guard, the before-tool-call
// member holding the file-writing tools to rule `worktree_confinement`'s predicate.
use crate::guard::confinement::{self, Declaration};
use crate::guard::host::{self, Confinement, Held, Landing, Source};
use crate::hook::binding::{EDIT_TOOLS, TOOL_INPUT, TOOL_NAME, WORKING_DIR};
use crate::hook::{self, Payload};
use crate::walk;
use serde_json::Value;

pub const NAME: &str = "write-confinement-guard";
const KNOB: &str = "GUARD_KIT_SCRATCH_DIRS";
const UNREAD_KNOB: &str = "GUARD_KIT_UNREAD_ROOT";
const REACH_KNOB: &str = "GUARD_KIT_CONFINEMENT_REACH";

fn knob_fault(knob: &str, e: &str) -> String {
    format!("guard-kit could not read {}, so this write was not checked — {}. Repair the knob file", knob, e)
}

pub fn run(payload: &Payload) -> i32 {
    if let Some(code) = hook::decline_on_fault(NAME, payload.value()) {
        return code;
    }
    let Some(p) = payload.value() else { return 0 };
    let tool = p.get(TOOL_NAME).and_then(Value::as_str).unwrap_or("");
    let Some((_, key)) = EDIT_TOOLS.iter().find(|(t, _)| *t == tool) else { return 0 };
    let Some(path) = p.get(TOOL_INPUT).and_then(|i| i.get(*key)).and_then(Value::as_str).filter(|s| !s.is_empty())
    else {
        return 0;
    };
    let decl = confinement::read(p);
    let top = walk::cwd().unwrap_or_default();
    let cwd = working_dir(p, &top);
    let mut asked: Option<Result<String, String>> = None;
    let read = host::confinement_for(
        &decl,
        cwd,
        || {
            let r = host::tree_roots();
            (r.own, r.main)
        },
        || {
            let v = host::unread_root();
            asked = Some(v.clone());
            v
        },
    );
    let conf = match read {
        Ok(c) => c,
        Err(e) => return hook::decline(NAME, &knob_fault(UNREAD_KNOB, &e), payload.value()),
    };
    let unread = match unread_advice(&decl, &conf, asked, host::unread_root) {
        Ok(n) => n,
        Err(e) => return hook::decline(NAME, &knob_fault(UNREAD_KNOB, &e), payload.value()),
    };
    let own_root = match held_to_own_root(&decl, host::confinement_reach) {
        Ok(b) => b,
        Err(e) => return hook::decline(NAME, &knob_fault(REACH_KNOB, &e), payload.value()),
    };
    if conf.main.is_empty() && !own_root {
        return unread.map_or(0, |n| hook::advise(&n));
    }
    let conf = if own_root { rooted_at(&decl, conf) } else { conf };
    let scratch = match host::scratch_dirs() {
        Ok(s) => s,
        Err(e) => return hook::decline(NAME, &knob_fault(KNOB, &e), payload.value()),
    };
    let homes = host::scratch_homes_keyed(|| conf.home.clone(), &scratch);
    match judged(&conf, &homes, own_root, cwd, path) {
        Some(m) => hook::block(NAME, &m),
        None => unread.map_or(0, |n| hook::advise(&n)),
    }
}

// spec: guard-kit/SPEC.md §The declared confinement root — the payload's working directory where the
// rule's fold reads it as rooted, else the hook's own
pub(super) fn working_dir<'a>(p: &'a Value, top: &'a str) -> &'a str {
    p.get(WORKING_DIR).and_then(Value::as_str).filter(|c| host::rooted(c)).unwrap_or(top)
}

// spec: guard-kit/SPEC.md §The declared confinement root — `off` silences the note wherever the
// declaration went unread, so the selector is read here when a linked worktree answered first
fn unread_advice(
    decl: &Declaration,
    conf: &Confinement,
    asked: Option<Result<String, String>>,
    select: impl FnOnce() -> Result<String, String>,
) -> Result<Option<String>, String> {
    let Declaration::Unread(at) = decl else { return Ok(None) };
    if matches!(conf.source, Source::Unread(_)) {
        return Ok(None);
    }
    let s = asked.unwrap_or_else(select)?;
    Ok((s != "off").then(|| unread_note(at)))
}

// spec: guard-kit/SPEC.md §The declared confinement root — the reach selector, read only where a
// root was declared, well or badly
fn held_to_own_root(decl: &Declaration, select: impl FnOnce() -> Result<String, String>) -> Result<bool, String> {
    match decl {
        Declaration::Declared(_) | Declaration::Malformed(_) => Ok(select()? == "own-root"),
        Declaration::Absent | Declaration::Unread(_) => Ok(false),
    }
}

// spec: guard-kit/SPEC.md §The declared confinement root — a declaration no repository answers for
// holds no main checkout, and under `own-root` still holds the child to its root
fn rooted_at(decl: &Declaration, conf: Confinement) -> Confinement {
    match decl {
        Declaration::Declared(root) if conf.main.is_empty() => Confinement::new(root.clone(), String::new(), Source::Declared),
        Declaration::Malformed(m) if conf.main.is_empty() => Confinement::new(String::new(), String::new(), Source::Malformed(m.clone())),
        _ => conf,
    }
}

fn unread_note(at: &str) -> String {
    format!(
        "{}: this call carries a child id, but its dispatch prompt could not be read at {}, so any confinement-root: line it declares went unenforced on this write and only a linked worktree's roots applied (guard-kit/SPEC.md §The declared confinement root).",
        NAME, at
    )
}

// spec: guard-kit/SPEC.md §The declared confinement root — what a write is refused by, a main
// checkout with the path that lies in it
enum Refused {
    Main { at: String, main: String },
    Outside,
    Endless,
}

// spec: guard-kit/SPEC.md §The declared confinement root — the predicate, asked of the path as spelled
// and of the one it lands at, an unknown landing leaving the spelled one to decide
fn refusal(held: &Held, own_root: bool, spelled: &str, landing: &Landing) -> Option<Refused> {
    let in_main = |t: &str| held.main_holding(t).map(|m| Refused::Main { at: t.to_string(), main: m.to_string() });
    if let Some(r) = in_main(spelled) {
        return Some(r);
    }
    let lands = match landing {
        Landing::At(p) => p,
        Landing::Unknown => spelled,
        Landing::Endless => return Some(Refused::Endless),
    };
    in_main(lands).or_else(|| (own_root && !held.inside(lands)).then_some(Refused::Outside))
}

// spec: guard-kit/SPEC.md §The declared confinement root — the own root's copy of a file in that
// root's main checkout, named only where a write to it would pass
fn twin(conf: &Confinement, held: &Held, own_root: bool, at: &str) -> Option<String> {
    if conf.own.is_empty() {
        return None;
    }
    let mains = host::spellings(&conf.main);
    let twin = host::lexical_against(&conf.own, mains.iter().find_map(|m| host::rel_under(m, at))?);
    refusal(held, own_root, &twin, &host::landing(&twin)).is_none().then_some(twin)
}

// spec: guard-kit/SPEC.md §The declared confinement root — the refusal one path earns, outside the
// scratch homes rule `worktree_confinement` takes
fn judged(conf: &Confinement, homes: &[String], own_root: bool, cwd: &str, path: &str) -> Option<String> {
    let held = Held::new(conf, homes);
    let t = host::lexical_against(cwd, path);
    let landing = host::landing(&t);
    let refused = refusal(&held, own_root, &t, &landing)?;
    let resolves = match &landing {
        Landing::At(l) if *l != t => format!("{}, which lands on disk at {}", t, l),
        _ => t.clone(),
    };
    let whence = match &conf.source {
        Source::Declared => format!("Your own root is {}, the confinement-root: line of this session's dispatch", conf.own),
        Source::Malformed(m) => format!(
            "This session's dispatch declares its confinement root malformed: {}, so it has no own root and every write {} is refused. Have your dispatcher re-dispatch with one 'confinement-root: <absolute path>' line",
            m,
            if own_root { "outside the scratch dirs" } else { "into the main checkout outside its scratch dir" }
        ),
        Source::Unread(at) => format!(
            "This call carries a child id, but its dispatch prompt could not be read at {}, and this project refuses an unread declaration ({}=refuse), so it has no own root and every write into the main checkout outside its scratch dir is refused. Have your dispatcher re-dispatch, so the harness writes a transcript the read reaches, or isolate you in a linked worktree; or the consumer sets {} to advise",
            at, UNREAD_KNOB, UNREAD_KNOB
        ),
        _ => format!("Your own root is {}, the linked worktree this session runs in", conf.own),
    };
    Some(match refused {
        Refused::Main { at, main } => {
            let instead = twin(conf, &held, own_root, &at).map_or(String::new(), |s| format!("the same file under your own root, {}, or ", s));
            let journal = homes.first().map_or("the main checkout's scratch dir", String::as_str);
            format!(
                "'{}' resolves to {}, in the main checkout ({}) and outside your own root, so this write is refused: a confined session never alters the work tree it was confined from. {}. Write {}your journal under {} instead. If the write is genuinely needed in the main checkout, return and have your dispatcher make it (guard-kit/SPEC.md §The declared confinement root).",
                path, resolves, main, whence, instead, journal
            )
        }
        Refused::Outside => {
            let open: Vec<&str> = std::iter::once(&conf.own).chain(homes).filter(|r| host::rooted(r)).map(String::as_str).collect();
            let instead = if open.is_empty() { String::new() } else { format!(" Write under {} instead.", open.join(" or ")) };
            format!(
                "'{}' resolves to {}, outside your own root and the scratch dirs, so this write is refused: this project holds a child that declares a confinement root to that root ({}=own-root). {}.{} If the write is genuinely needed there, return and have your dispatcher make it, or have the project name the directory as an absolute {} member (guard-kit/SPEC.md §The declared confinement root).",
                path, resolves, REACH_KNOB, whence, instead, KNOB
            )
        }
        Refused::Endless => format!(
            "'{}' resolves to {}, a path of more than {} links, so where it lands is not known and this write is refused. {}. Write to the file itself instead (guard-kit/SPEC.md §The declared confinement root).",
            path, resolves, host::LINK_HOPS, whence
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conf(own: &str, source: Source) -> Confinement {
        Confinement::new(own.into(), "/m".into(), source)
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — the predicate: under the main root and
    // outside the own root and the main checkout's scratch members, lexical with `..` folded
    #[test]
    fn a_main_checkout_write_outside_the_own_root_is_refused() {
        let homes = vec!["/m/.tmp".to_string()];
        let declared = conf("/m/wt/t", Source::Declared);
        let block = |c: &Confinement, cwd: &str, p: &str| judged(c, &homes, false, cwd, p);
        let m = block(&declared, "/m", "/m/docs/x.md").expect("a main-checkout write is refused");
        assert!(m.contains("/m/wt/t/docs/x.md") && m.contains("confined from. Your own root is /m/wt/t,") && m.contains("/m/.tmp"), "{}", m);
        assert!(block(&declared, "/m", "docs/x.md").is_some(), "a relative path resolves against the working directory");
        assert!(block(&declared, "/m/wt/t", "../../a").is_some(), "a `..` traversal folds into the main checkout");
        assert!(block(&declared, "/m", "/m/wt/t/a").is_none(), "under the own root");
        assert!(block(&declared, "/m", "/m/.tmp/j.md").is_none(), "under the main checkout's scratch dir");
        assert!(block(&declared, "/m", "/elsewhere/a").is_none(), "outside the main checkout");
        assert!(block(&conf("/m", Source::Declared), "/m", "/m/a").is_none(), "the main checkout declared");
        let bad = conf("", Source::Malformed("'confinement-root: x' names no absolute path".into()));
        let m = block(&bad, "/m", "/m/wt/t/a").expect("a malformed declaration refuses every main-checkout write");
        assert!(m.contains("confined from. This session's dispatch declares its confinement root malformed") && !m.contains("the same file"), "{}", m);
        assert!(block(&bad, "/m", "/m/.tmp/j.md").is_none());
        let unread = conf("", Source::Unread("/s/agent-c.jsonl".into()));
        let m = block(&unread, "/m", "/m/wt/t/a").expect("a refused unread declaration refuses every main-checkout write");
        assert!(m.contains("could not be read at /s/agent-c.jsonl") && m.contains("GUARD_KIT_UNREAD_ROOT=refuse") && m.contains("linked worktree") && !m.contains("the same file"), "{}", m);
        assert!(block(&unread, "/m", "/m/.tmp/j.md").is_none());
        if !cfg!(windows) {
            let m = block(&declared, "/m", "/m/x\\..\\..\\wt\\t\\y").expect("a backslash is a filename byte off Windows");
            assert!(m.contains("resolves to /m/x\\..\\..\\wt\\t\\y,"), "{}", m);
            assert!(block(&declared, "/m", "/m/wt/t\\outside").is_some(), "a backslash beside the own root is the main checkout's");
            assert!(block(&declared, "/m", "/m/.tmp\\j.md").is_some(), "a backslash beside the scratch dir is no scratch path");
        }
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — under `own-root` every write outside the
    // own root and the scratch members is refused, with a main checkout or without one, and a malformed
    // declaration leaves the scratch members alone open
    #[test]
    fn the_own_root_reach_refuses_every_write_outside_the_root_and_the_scratch_members() {
        let homes = vec!["/m/.tmp".to_string(), "/reports".to_string()];
        let block = |c: &Confinement, p: &str| judged(c, &homes, true, "/m", p);
        let declared = conf("/m/wt/t", Source::Declared);
        for p in ["/m/wt/t/a", "/m/.tmp/j.md", "/reports/r.md"] {
            assert!(block(&declared, p).is_none(), "{}", p);
        }
        for p in ["/elsewhere/a", "/m/wt/u/a", "/m/wt/t2", "/reports2/r.md"] {
            assert!(block(&declared, p).is_some(), "{}", p);
        }
        let m = block(&declared, "/elsewhere/a").expect("outside the root");
        assert!(m.contains("GUARD_KIT_CONFINEMENT_REACH=own-root") && m.contains("Write under /m/wt/t or /m/.tmp or /reports instead"), "{}", m);
        let m = block(&declared, "/m/a").expect("the main checkout");
        assert!(m.contains("in the main checkout (/m)") && m.contains("the same file under your own root, /m/wt/t/a"), "{}", m);
        let none = || Confinement::new(String::new(), String::new(), Source::None);
        let bad = rooted_at(&Declaration::Malformed("'confinement-root: x' names no absolute path".into()), none());
        let m = judged(&bad, &[".tmp".to_string(), "/reports".to_string()], true, "/m", "/elsewhere/a").expect("no own root");
        assert!(m.contains("every write outside the scratch dirs is refused") && m.contains("Write under /reports instead"), "{}", m);
        assert!(block(&bad, "/reports/r.md").is_none());
        let unhoused = rooted_at(&Declaration::Declared("/data/t".into()), none());
        assert!(block(&unhoused, "/data/t/a").is_none() && block(&unhoused, "/data/a").is_some());
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — the reach is read for a declaration
    // alone, so a fault in it never stops an undeclared session's repair
    #[test]
    fn the_reach_is_read_only_where_a_root_was_declared() {
        let unasked = || -> Result<String, String> { panic!("no declaration was read") };
        assert_eq!(held_to_own_root(&Declaration::Absent, unasked), Ok(false));
        assert_eq!(held_to_own_root(&Declaration::Unread("/s/agent-c.jsonl".into()), unasked), Ok(false));
        for decl in [Declaration::Declared("/m/t".into()), Declaration::Malformed("x".into())] {
            assert_eq!(held_to_own_root(&decl, || Ok("own-root".into())), Ok(true));
            assert_eq!(held_to_own_root(&decl, || Ok("main-checkout".into())), Ok(false));
            assert_eq!(held_to_own_root(&decl, || Err("bad value".into())), Err("bad value".into()));
        }
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — the payload's working directory is
    // taken where the fold reads it rooted, so a backslash-led one off Windows is the hook's own
    #[test]
    fn a_payload_cwd_is_taken_where_the_fold_roots_it() {
        let at = |c: &str| serde_json::json!({"cwd": c});
        assert_eq!(working_dir(&at("/m/wt"), "/top"), "/m/wt");
        assert_eq!(working_dir(&at("wt"), "/top"), "/top");
        assert_eq!(working_dir(&serde_json::json!({}), "/top"), "/top");
        if !cfg!(windows) {
            assert_eq!(working_dir(&at("\\m\\wt"), "/top"), "/top", "a backslash roots nothing off Windows");
        }
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — `off` silences the note in a linked
    // worktree too, where the confinement never asked the selector, and a refused read is the caller's
    #[test]
    fn off_silences_the_unread_note_whether_or_not_a_worktree_answered() {
        let unread = Declaration::Unread("/s/agent-c.jsonl".into());
        let wt = Confinement::new("/m/wt".into(), "/m".into(), Source::Worktree);
        let outside = Confinement::new(String::new(), String::new(), Source::None);
        let unasked = || -> Result<String, String> { panic!("the selector was already read") };
        assert_eq!(unread_advice(&unread, &wt, None, || Ok("off".into())), Ok(None));
        assert!(unread_advice(&unread, &wt, None, || Ok("advise".into())).is_ok_and(|n| n.is_some_and(|n| n.contains("could not be read at /s/agent-c.jsonl"))));
        assert_eq!(unread_advice(&unread, &wt, None, || Err("bad value".into())), Err("bad value".into()));
        assert_eq!(unread_advice(&unread, &outside, Some(Ok("off".into())), unasked), Ok(None));
        assert!(unread_advice(&unread, &outside, Some(Ok("advise".into())), unasked).is_ok_and(|n| n.is_some()));
        let refused = Confinement::new(String::new(), "/m".into(), Source::Unread("/s/agent-c.jsonl".into()));
        assert_eq!(unread_advice(&unread, &refused, Some(Ok("refuse".into())), unasked), Ok(None));
        assert_eq!(unread_advice(&Declaration::Absent, &wt, None, unasked), Ok(None));
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — a call with no parseable payload, a
    // tool off the roster or an empty path exits 0
    #[test]
    fn a_call_the_member_does_not_read_is_let_through() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&Payload { bytes: Vec::new(), value: None }), 0);
        let read = serde_json::json!({"tool_name": "Read", "tool_input": {"file_path": "/m/a"}});
        assert_eq!(run(&Payload { bytes: Vec::new(), value: Some(read) }), 0);
    }
}
