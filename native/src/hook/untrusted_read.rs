// spec: guard-kit/SPEC.md §Untrusted downloads — the before-tool-call member holding the read,
// search and glob tools to the bundle path predicate the shell rule reads.
use crate::exit;
use crate::guard::prior_art::Anchors;
use crate::guard::untrusted::{message, Bundles, Config, Hit};
use crate::hook::binding::{SEARCH_PATH, SEARCH_PATTERN, TOOL_INPUT, WORKING_DIR, WRITTEN_PATH};
use crate::hook::{self, Payload};
use crate::walk;
use serde_json::Value;

const NAME: &str = "untrusted-read-guard";

pub fn run(payload: &Payload) -> i32 {
    let Some(p) = payload.value() else { return 0 };
    let cfg = match Config::load() {
        Ok(c) => c,
        Err(e) => return refused(&e, payload),
    };
    let top = walk::cwd().unwrap_or_default();
    let home = std::env::var(crate::sessions::HOME_VAR).ok();
    let cwd = p.get(WORKING_DIR).and_then(Value::as_str).filter(|c| walk::path_root(c).is_some()).unwrap_or(&top);
    let b = Bundles::new(&cfg, &Anchors { home: home.as_deref(), top: &top, cwd });
    if b.off() {
        return 0;
    }
    match hit(&b, p.get(TOOL_INPUT), cwd) {
        Some(h) => {
            eprintln!("{}", message(&h));
            exit::HOOK_BLOCK
        }
        None => 0,
    }
}

// spec: guard-kit/SPEC.md §Untrusted downloads — the fields the member reads: the read path, the
// search path or the working directory in its absence, and a glob pattern rooted or opening `~/`.
fn hit(b: &Bundles, input: Option<&Value>, cwd: &str) -> Option<Hit> {
    let field = |k: &str| input.and_then(|i| i.get(k)).and_then(Value::as_str);
    if let Some(f) = field(WRITTEN_PATH) {
        return b.path(f);
    }
    let pattern = field(SEARCH_PATTERN).filter(|g| walk::path_root(g).is_some() || g.starts_with("~/"));
    b.path(field(SEARCH_PATH).unwrap_or(cwd)).or_else(|| pattern.and_then(|g| b.path(g)))
}

// spec: guard-kit/SPEC.md §Untrusted downloads — a refused knob read declines and never blocks, as
// the tool guard's does
fn refused(e: &str, payload: &Payload) -> i32 {
    hook::decline(
        NAME,
        &format!("guard-kit could not read its untrusted-download knobs, so this read was not checked — {}. Repair the knob file", e),
        payload.value(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: Anchors = Anchors { home: Some("/hm/u"), top: "/repo", cwd: "/repo" };

    fn judged(input: Value, cwd: &str) -> bool {
        let cfg = Config { roots: vec!["~/Downloads".into()], ..Config::default() };
        hit(&Bundles::new(&cfg, &AT), Some(&input), cwd).is_some()
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — each field the member reads, the working
    // directory standing in for an absent search path
    #[test]
    fn each_read_field_is_judged() {
        assert!(judged(serde_json::json!({"file_path": "/hm/u/Downloads/a.json"}), "/repo"));
        assert!(judged(serde_json::json!({"pattern": "x", "path": "~/Downloads/b"}), "/repo"));
        assert!(judged(serde_json::json!({"pattern": "/hm/u/Downloads/**/*.json"}), "/repo"));
        assert!(judged(serde_json::json!({"pattern": "x"}), "/hm/u/Downloads/b"));
        assert!(!judged(serde_json::json!({"file_path": "/repo/a.json"}), "/repo"));
        assert!(!judged(serde_json::json!({"pattern": "Downloads/*"}), "/repo"));
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — a call with no parseable payload exits 0 before
    // any knob is read
    #[test]
    fn a_missing_payload_is_let_through() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&Payload { bytes: Vec::new(), value: None }), 0);
    }
}
