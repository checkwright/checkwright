// spec: guard-kit/SPEC.md §Untrusted downloads — the before-tool-call member holding the read,
// search and glob tools to the bundle path predicate the shell rule reads.
use crate::exit;
use crate::guard::host::home;
use crate::guard::prior_art::Anchors;
use crate::guard::untrusted::{message, Bundles, Config, Hit, ROOTS};
use crate::hook::binding::{SEARCH_PATH, SEARCH_PATTERN, TOOL_INPUT, WRITTEN_PATH};
use crate::hook::write_confinement::working_dir;
use crate::hook::{self, Payload};
use crate::sessions::HOME_VAR;
use crate::walk;
use serde_json::Value;

pub const NAME: &str = "untrusted-read-guard";

// spec: guard-kit/SPEC.md §Untrusted downloads — the knobs as the run takes them; under the
// tree-free mark a `~/`-led root resolves against the home and every root is then held to the
// mark's absolute rule, an unset home the fault.
pub fn inputs() -> Result<Config, String> {
    let cfg = Config::load().map_err(|e| format!("{}. Repair the knob file", e))?;
    if hook::tree_free() {
        let home = home();
        for r in &cfg.roots {
            marked_root(r, home.as_deref())?;
        }
    }
    Ok(cfg)
}

fn marked_root(root: &str, home: Option<&str>) -> Result<(), String> {
    let Some(rest) = root.strip_prefix("~/") else { return hook::tree_free_path(ROOTS, root) };
    let Some(h) = home else {
        return Err(format!(
            "{} is '{}', and {} is unset, so the root names no directory — set {} or make the root absolute",
            ROOTS, root, HOME_VAR, HOME_VAR
        ));
    };
    hook::tree_free_path(ROOTS, &format!("{}/{}", h, rest))
}

pub fn run(payload: &Payload) -> i32 {
    if let Some(code) = hook::decline_on_fault(NAME, payload.value()) {
        return code;
    }
    let Some(p) = payload.value() else { return 0 };
    let cfg = match inputs() {
        Ok(c) => c,
        Err(e) => return refused(&e, payload),
    };
    if cfg.off() {
        return 0;
    }
    let top = walk::cwd().unwrap_or_default();
    let home = home();
    let cwd = working_dir(p, &top);
    let b = Bundles::new(&cfg, Anchors { home: home.as_deref(), top: &top, cwd });
    match hit(&b, p.get(TOOL_INPUT), cwd) {
        Some((path, h)) => {
            eprintln!("{}", message(&path, &h, &cfg));
            exit::HOOK_BLOCK
        }
        None => 0,
    }
}

// spec: guard-kit/SPEC.md §Untrusted downloads — the fields the member reads: the read path, the
// search path or the working directory in its absence, and a glob pattern rooted or opening `~/`.
fn hit(b: &Bundles, input: Option<&Value>, cwd: &str) -> Option<(String, Hit)> {
    let judged = |v: &str| Some((v.to_string(), b.path(v, cwd)?));
    let field = |k: &str| input.and_then(|i| i.get(k)).and_then(Value::as_str);
    if let Some(f) = field(WRITTEN_PATH) {
        return judged(f);
    }
    let pattern = field(SEARCH_PATTERN).filter(|g| walk::path_root(g).is_some() || g.starts_with("~/"));
    judged(field(SEARCH_PATH).unwrap_or(cwd)).or_else(|| pattern.and_then(judged))
}

// spec: guard-kit/SPEC.md §Untrusted downloads — a refused knob read declines and never blocks, as
// the tool guard's does
fn refused(e: &str, payload: &Payload) -> i32 {
    hook::decline(
        NAME,
        &format!("guard-kit could not use its untrusted-download knobs, so this read was not checked — {}", e),
        payload.value(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: Anchors = Anchors { home: Some("/hm/u"), top: "/repo", cwd: "/repo" };

    fn judged(input: Value, cwd: &str) -> bool {
        let cfg = Config { roots: vec!["~/Downloads".into()], ..Config::default() };
        hit(&Bundles::new(&cfg, AT), Some(&input), cwd).is_some()
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — each field the member reads, the working
    // directory standing in for an absent search path
    #[test]
    fn each_read_field_is_judged() {
        let _knobs = crate::knobenv::lock();
        assert!(judged(serde_json::json!({"file_path": "/hm/u/Downloads/a.json"}), "/repo"));
        assert!(judged(serde_json::json!({"pattern": "x", "path": "~/Downloads/b"}), "/repo"));
        assert!(judged(serde_json::json!({"pattern": "/hm/u/Downloads/**/*.json"}), "/repo"));
        assert!(judged(serde_json::json!({"pattern": "x"}), "/hm/u/Downloads/b"));
        assert!(!judged(serde_json::json!({"file_path": "/repo/a.json"}), "/repo"));
        assert!(!judged(serde_json::json!({"pattern": "Downloads/*"}), "/repo"));
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — a pathless search is judged at the payload's working
    // directory where the fold roots it, so a backslash-led one is judged at the tree's top off Windows
    #[test]
    fn a_pathless_search_is_judged_where_the_fold_roots_the_working_directory() {
        let _knobs = crate::knobenv::lock();
        let at = |cwd: &str| {
            let payload = serde_json::json!({"cwd": cwd});
            judged(serde_json::json!({"pattern": "x"}), working_dir(&payload, "/repo"))
        };
        assert!(at("/hm/u/Downloads/b"));
        assert_eq!(at("\\hm\\u\\Downloads\\b"), cfg!(windows));
        assert!(!at("Downloads/b"));
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — under the tree-free mark a `~/` root resolves
    // against the home, and a relative root or an unset home is a fault naming the knob
    #[test]
    fn a_root_under_the_mark_resolves_against_the_home_or_faults() {
        let home = if cfg!(windows) { "C:/hm/u" } else { "/hm/u" };
        let m = crate::hook::Marked::new("untrusted-roots", Some(&format!("{}[] = drop\n", ROOTS)));
        let resolved = marked_root("~/Downloads", Some(home));
        let unset = marked_root("~/Downloads", None);
        let relative = inputs().map(drop);
        drop(m);
        assert_eq!(resolved, Ok(()));
        let e = unset.expect_err("an unset home under the mark");
        assert!(e.contains("GUARD_KIT_UNTRUSTED_ROOTS is '~/Downloads'") && e.contains("is unset"), "{}", e);
        let e = relative.expect_err("a relative root under the mark");
        assert!(e.contains("GUARD_KIT_UNTRUSTED_ROOTS is 'drop'") && e.contains("absolute paths only"), "{}", e);
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — with no repository and its own knob file the
    // member blocks a read under an absolute root
    #[test]
    fn a_tree_free_read_under_a_root_is_blocked() {
        let root = walk::child(&std::env::temp_dir(), "checkwright-untrusted-tf").display().to_string();
        let knobs = format!("{}[] = {}\n", ROOTS, root);
        let input = serde_json::json!({"tool_name": "Read", "tool_input": {"file_path": format!("{}/a.json", root)}});
        let payload = Payload { bytes: Vec::new(), value: Some(input) };
        let m = crate::hook::Marked::new("untrusted-tf", Some(&knobs));
        let rc = run(&payload);
        drop(m);
        assert_eq!(rc, exit::HOOK_BLOCK);
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — a call with no parseable payload exits 0 before
    // any knob is read
    #[test]
    fn a_missing_payload_is_let_through() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&Payload { bytes: Vec::new(), value: None }), 0);
    }
}
