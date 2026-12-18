// spec: guard-kit/SPEC.md §The declared confinement root — write-confinement-guard, the before-tool-call
// member holding the file-writing tools to rule `worktree_confinement`'s predicate.
use crate::guard::confinement::{self, Declaration};
use crate::guard::host::{self, Confinement, Source};
use crate::hook::binding::{EDIT_TOOLS, TOOL_INPUT, TOOL_NAME, WORKING_DIR};
use crate::hook::{self, Payload};
use crate::walk;
use serde_json::Value;

pub const NAME: &str = "write-confinement-guard";
const KNOB: &str = "GUARD_KIT_SCRATCH_DIRS";
const UNREAD_KNOB: &str = "GUARD_KIT_UNREAD_ROOT";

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
    let mut selected: Option<String> = None;
    let read = host::confinement_for(
        &decl,
        || {
            let r = host::tree_roots();
            (r.own, r.main)
        },
        || {
            let v = host::unread_root();
            selected = v.as_ref().ok().cloned();
            v
        },
    );
    let conf = match read {
        Ok(c) => c,
        Err(e) => return hook::decline(NAME, &knob_fault(UNREAD_KNOB, &e), payload.value()),
    };
    let unread = match (&decl, selected.as_deref()) {
        (Declaration::Unread(at), s) if s != Some("off") && !matches!(conf.source, Source::Unread(_)) => Some(unread_note(at)),
        _ => None,
    };
    if conf.main.is_empty() {
        return unread.map_or(0, |n| hook::advise(&n));
    }
    let scratch = match host::scratch_dirs() {
        Ok(s) => s,
        Err(e) => return hook::decline(NAME, &knob_fault(KNOB, &e), payload.value()),
    };
    let top = walk::cwd().unwrap_or_default();
    match judged(&conf, &scratch, working_dir(p, &top), path) {
        Some(m) => hook::block(NAME, &m),
        None => unread.map_or(0, |n| hook::advise(&n)),
    }
}

// spec: guard-kit/SPEC.md §The declared confinement root — the payload's working directory where the
// rule's fold reads it as rooted, else the hook's own
fn working_dir<'a>(p: &'a Value, top: &'a str) -> &'a str {
    p.get(WORKING_DIR).and_then(Value::as_str).filter(|c| host::rooted(c)).unwrap_or(top)
}

fn unread_note(at: &str) -> String {
    format!(
        "{}: this call carries a child id, but its dispatch prompt could not be read at {}, so any confinement-root: line it declares went unenforced on this write and only a linked worktree's roots applied (guard-kit/SPEC.md §The declared confinement root).",
        NAME, at
    )
}

// spec: guard-kit/SPEC.md §The declared confinement root — the predicate on one path, and the
// refusal it earns
fn judged(conf: &Confinement, scratch: &[String], cwd: &str, path: &str) -> Option<String> {
    let t = host::lexical_against(cwd, path);
    if !conf.reaches(&t) {
        return None;
    }
    let homes = host::homes_under(&conf.main, scratch);
    if homes.iter().any(|h| host::under(&t, h)) {
        return None;
    }
    let journal = homes.first().map_or_else(|| "the main checkout's scratch dir".to_string(), |h| h.clone());
    let same = host::rel_under(&conf.main, &t).filter(|_| !conf.own.is_empty()).map(|r| host::lexical_against(&conf.own, r));
    let instead = same.map_or(String::new(), |s| format!("the same file under your own root, {}, or ", s));
    let whence = match &conf.source {
        Source::Declared => format!("Your own root is {}, the confinement-root: line of this session's dispatch", conf.own),
        Source::Malformed(m) => format!(
            "This session's dispatch declares its confinement root malformed: {}, so it has no own root and every write into the main checkout outside its scratch dir is refused. Have your dispatcher re-dispatch with one 'confinement-root: <absolute path>' line",
            m
        ),
        Source::Unread(at) => format!(
            "This call carries a child id, but its dispatch prompt could not be read at {}, and this project refuses an unread declaration ({}=refuse), so it has no own root and every write into the main checkout outside its scratch dir is refused. Have your dispatcher re-dispatch, so the harness writes a transcript the read reaches, or isolate you in a linked worktree; or the consumer sets {} to advise",
            at, UNREAD_KNOB, UNREAD_KNOB
        ),
        _ => format!("Your own root is {}, the linked worktree this session runs in", conf.own),
    };
    Some(format!(
        "'{}' resolves to {}, in the main checkout ({}) and outside your own root, so this write is refused: a confined session never alters the work tree it was confined from. {}. Write {}your journal under {} instead. If the write is genuinely needed in the main checkout, return and have your dispatcher make it (guard-kit/SPEC.md §The declared confinement root).",
        path, t, conf.main, whence, instead, journal
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conf(own: &str, source: Source) -> Confinement {
        Confinement { own: own.into(), main: "/m".into(), source }
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — the predicate: under the main root and
    // outside the own root and the main checkout's scratch members, lexical with `..` folded
    #[test]
    fn a_main_checkout_write_outside_the_own_root_is_refused() {
        let scratch = vec![".tmp".to_string()];
        let declared = conf("/m/wt/t", Source::Declared);
        let block = |c: &Confinement, cwd: &str, p: &str| judged(c, &scratch, cwd, p);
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
