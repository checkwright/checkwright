// spec: lifecycle-kit/SPEC.md §check-stage-entry — the PreToolUse(Write|Edit) member: the stage
// stamp is the `--enter-stage` arm's to write, and every gate that would catch a hand-stamp fires only
// at commit, so an uncommitted hand-stamp is otherwise never seen at all.
use crate::hook;
use crate::hook::binding::{child_id, CHILD_TYPE};
use crate::hook::patch;
use crate::walk;
use serde_json::Value;
use std::path::{Path, PathBuf};

const NAME: &str = "workflow-state-guard";

pub fn run(payload: Option<&Value>) -> i32 {
    let state_file = match state_file() {
        Ok(v) => v,
        // spec: guard-kit/SPEC.md §The shell guard — fail-open-but-loud: the rule turns on a
        // payload field and on path resolution, so a call it cannot judge is allowed with an
        // advisory naming the unenforced rule
        Err(_) => return degraded(),
    };
    if payload.is_none() {
        return degraded();
    }
    if let Some(target) = state_file_target(payload, &state_file) {
        return hook::block(NAME, &blocked(&target, &state_file));
    }
    stamp_before_write(payload)
}

fn state_file_target(payload: Option<&Value>, state_file: &str) -> Option<String> {
    patch::written_paths(payload).into_iter().find(|t| same_file(t, state_file))
}

// spec: lifecycle-kit/SPEC.md §check-dispatch-entry — the second rule, keyed on the caller and never
// on the dispatch marker: a dispatched stage session writes nothing before its own stamp
fn stamp_before_write(payload: Option<&Value>) -> i32 {
    let roster = match walk::knob_array("LIFECYCLE_KIT_STAGE_SESSION_TYPES") {
        Ok(r) => r,
        Err(e) => return hook::decline(NAME, &format!("the stamp-before-write rule could not resolve LIFECYCLE_KIT_STAGE_SESSION_TYPES ({})", e), payload),
    };
    let agent_type = hook::field(payload, &[CHILD_TYPE]);
    if agent_type.is_empty() || !roster.contains(&agent_type) {
        return 0;
    }
    let Some(agent_id) = payload.and_then(child_id) else {
        return hook::decline(NAME, &format!("the stamp-before-write rule read a '{}' caller with no agent_id, so it cannot tell which stamp is its own", agent_type), payload);
    };
    let id = crate::sessions::normalize(agent_id);
    let state = match walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE").and_then(|s| {
        std::fs::read(&s)
            .map(|b| (s.clone(), String::from_utf8_lossy(&b).into_owned()))
            .map_err(|e| format!("cannot read {}: {}", s, e))
    }) {
        Ok(v) => v,
        Err(e) => return hook::decline(NAME, &format!("the stamp-before-write rule could not read the state file ({})", e), payload),
    };
    if !stamped(&state.1, &id) {
        return hook::block(NAME, &unstamped(&agent_type, &id, &state.0));
    }
    superseded_stage(payload, &agent_type, &id, &state.1)
}

// spec: lifecycle-kit/SPEC.md §check-dispatch-entry — the third rule: a stamped caller whose own
// stage the cursor has left writes only under the scratch dir, where its resume journal lives
fn superseded_stage(payload: Option<&Value>, agent_type: &str, id: &str, state_text: &str) -> i32 {
    let stages = match crate::stages::stages() {
        Ok(s) => s,
        Err(e) => return hook::decline(NAME, &format!("the superseded-stage rule could not resolve LIFECYCLE_KIT_STAGES ({})", e), payload),
    };
    let Some(own) = crate::stages::caller_stage(state_text, id, &stages) else { return 0 };
    let cursor = crate::stages::current_stage(state_text);
    if own == cursor {
        return 0;
    }
    if !crate::stages::stage_known(&stages, &cursor) {
        return hook::decline(NAME, &format!("the superseded-stage rule read a cursor '{}' that is not a configured stage", cursor), payload);
    }
    let tmp = match walk::knob_scalar("GATE_SDK_TMP_DIR") {
        Ok(t) if !t.trim().is_empty() => t,
        Ok(_) => return hook::decline(NAME, "the superseded-stage rule read an empty GATE_SDK_TMP_DIR", payload),
        Err(e) => return hook::decline(NAME, &format!("the superseded-stage rule could not resolve GATE_SDK_TMP_DIR ({})", e), payload),
    };
    let targets = patch::written_paths(payload);
    let outside = match targets.iter().find(|t| !under(t, &tmp)) {
        None if !targets.is_empty() => return 0,
        None => "a call naming no target".to_string(),
        Some(t) => format!("'{}'", t),
    };
    hook::block(NAME, &left_stage(agent_type, id, &own, &cursor, &tmp, &outside))
}

fn stamped(state_text: &str, id: &str) -> bool {
    crate::stages::data_lines(state_text)
        .iter()
        .any(|l| crate::stages::stamp_id(l) == Some(id))
}

// spec: lifecycle-kit/SPEC.md §check-dispatch-entry — a `..` component is never inside the scratch
// dir, because the resolved prefix it would climb out of is compared before the climb
fn under(path: &str, dir: &str) -> bool {
    !Path::new(path)
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
        && resolve(path).starts_with(resolve(dir))
}

fn left_stage(agent_type: &str, id: &str, own: &str, cursor: &str, tmp: &str, outside: &str) -> String {
    format!(
        "this '{}' session ({}) entered '{}', and the cursor has moved to '{}': a later stage holds the tree, so {} outside the scratch dir is refused. Answer through your report, and the live stage session lands the change. Your resume journal under the scratch dir ({}) stays writable.",
        agent_type, id, own, cursor, outside, tmp
    )
}

// spec: lifecycle-kit/SPEC.md §check-stage-evidence — a door that cannot be read costs the
// message its command, never the block
fn door(args: &str, read: Result<String, String>) -> String {
    read.unwrap_or_else(|e| format!("{} (the gate binary's door could not be read: {})", args, e))
}

fn unstamped(agent_type: &str, id: &str, state_file: &str) -> String {
    format!(
        "this '{}' session ({}) has not entered its stage — no data line of {} carries its id. Run '{}' first and commit the stamp: the stamp is what records this session's work, and a write made before it lands under no stamp at all. If the entry refuses, that refusal is a gate verdict to escalate, not to write around.",
        agent_type,
        id,
        state_file,
        door("--enter-stage <stage>", crate::gates::door_command("--enter-stage <stage>"))
    )
}

// spec: context-kit/SPEC.md §The session-context hook — the stage cursor answers against the
// configuration root, set or derived
fn state_file() -> Result<String, String> {
    Ok(walk::anchored(&walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE")?))
}

// spec: guard-kit/SPEC.md §rewrite — the hook's own predicate, shared with the `--rewrite` arm,
// which refuses on `Err` where this hook advises
pub fn is_state_file(path: &str) -> Result<bool, String> {
    Ok(same_file(path, &state_file()?))
}

fn same_file(path: &str, state_file: &str) -> bool {
    resolve(path) == resolve(state_file)
}

fn degraded() -> i32 {
    hook::advise(&format!(
        "{}: the hook payload or the state-file path could not be read, so the direct-edit rule for the lifecycle state file could not be enforced on this call. That file has one sanctioned writer, lifecycle-kit's `--enter-stage` arm.",
        NAME
    ))
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — resolved comparison, never textual: an absolute
// path, a `./` prefix and a path through a symlinked directory all name one file, and a textual
// match catches only the spelling it was written against.
// spec: gate-sdk/SPEC.md §The crate's crosser — the resolution goes through `walk::canonicalize`,
// the crate's only one; the nearest existing ancestor carries the crossing and the missing tail is
// rejoined after it, so a Write creating a file in a directory not yet made still resolves.
fn resolve(p: &str) -> PathBuf {
    let mut cur = Path::new(p);
    let mut tail: Vec<&std::ffi::OsStr> = Vec::new();
    loop {
        if let Some(c) = walk::canonicalize(cur) {
            let mut out = PathBuf::from(c);
            out.extend(tail.iter().rev());
            return out;
        }
        match (cur.parent(), cur.file_name()) {
            (Some(parent), Some(leaf)) => {
                tail.push(leaf);
                cur = if parent.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    parent
                };
            }
            _ => return PathBuf::from(p.strip_prefix("./").unwrap_or(p)),
        }
    }
}

fn blocked(target: &str, state_file: &str) -> String {
    format!(
        "this call writes '{}', which is {}: that file is written by lifecycle-kit's --enter-stage arm, never by hand — run '{}' to stamp, or '{}' to rename the iteration (it rewrites the queue header and column 1 of every stamp in one motion, proving columns 2 through NF unchanged). The stamp *is* the stage transition, so a hand-written line moves the cursor for every reader for the rest of the session, and every gate that would catch it fires only at commit: an uncommitted hand-stamp is never seen at all. If enter-stage refuses, that refusal is a gate verdict to resolve at its source, not to write around.",
        target,
        state_file,
        door("--enter-stage <stage>", crate::gates::door_command("--enter-stage <stage>")),
        door("--enter-stage --rename <name>", crate::gates::door_command("--enter-stage --rename <name>"))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — the comparison is resolved rather than
    // textual, so three spellings of one file agree and a different file does not
    #[test]
    fn three_spellings_of_the_state_file_resolve_alike() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let abs = root.join(".workflow/WORKFLOW-STATE.txt");
        let plain = abs.display().to_string();
        assert!(abs.is_file(), "the state file must exist for this comparison");
        let dotted = walk::child(&root, "./.workflow/./WORKFLOW-STATE.txt").display().to_string();
        let through_dir = walk::child(&root, ".workflow/../.workflow/WORKFLOW-STATE.txt")
            .display()
            .to_string();
        assert_eq!(resolve(&plain), resolve(&dotted));
        assert_eq!(resolve(&plain), resolve(&through_dir));
        assert_ne!(
            resolve(&plain),
            resolve(&walk::child(&root, ".workflow/gap-inbox.md").display().to_string())
        );
    }

    // spec: lifecycle-kit/SPEC.md §check-dispatch-entry — a caller is stamped when any data line's
    // session field is its normalized agent_id, a waiver line included; the header is never read
    #[test]
    fn a_caller_is_stamped_by_its_normalized_agent_id_in_any_session_field() {
        let state = "# c demo build a94d72dc\n\n---\n\ndemo scope aaaaaaaa 2026-06-01 none\ndemo build a94d72dc 2026-06-02 none\n";
        assert!(stamped(state, &crate::sessions::normalize("a94d72dcd2db52dbf")));
        assert!(!stamped(state, &crate::sessions::normalize("b1b2b3b4c5c6c7c8d")));
        assert!(!stamped("# x b1b2b3b4\n\n---\n", "b1b2b3b4"));
    }

    // spec: lifecycle-kit/SPEC.md §check-dispatch-entry — a path inside the scratch dir is under it
    // even where the directory does not exist yet, and a `..` climbing out of it never is
    #[test]
    fn a_scratch_path_is_under_the_scratch_dir_and_a_climb_out_is_not() {
        let root = PathBuf::from(
            walk::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
                .expect("the repo root must resolve"),
        );
        let tmp = walk::child(&root, "no-such-scratch-here").display().to_string();
        let deep = walk::child(&root, "no-such-scratch-here/a/b/journal.md").display().to_string();
        let out = walk::child(&root, "no-such-scratch-here/../TASK-QUEUE.md").display().to_string();
        let beside = walk::child(&root, "TASK-QUEUE.md").display().to_string();
        assert!(under(&deep, &tmp));
        assert!(!under(&out, &tmp));
        assert!(!under(&beside, &tmp));
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-evidence — an unreadable door costs the message its
    // command, never the block: the arm and the fault stand where the command would
    #[test]
    fn an_unreadable_door_costs_the_message_its_command_and_never_the_block() {
        let msg = door("--enter-stage <stage>", Err("GATE_SDK_NATIVE_BIN is unset".to_string()));
        assert!(msg.starts_with("--enter-stage <stage> ("), "the arm must still be named: {}", msg);
        assert!(msg.contains("could not be read: GATE_SDK_NATIVE_BIN is unset"), "the fault must be named: {}", msg);
        assert_eq!(door("x", Ok("./bin --enter-stage <stage>".to_string())), "./bin --enter-stage <stage>");
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-evidence — a patch naming the state file among its
    // targets trips the first rule, and one naming only other files does not
    #[test]
    fn a_patch_naming_the_state_file_trips_the_first_rule() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let state = walk::child(&root, ".workflow/WORKFLOW-STATE.txt").display().to_string();
        let doc = |target: &str| -> Value {
            serde_json::json!({"tool_input": {"command": format!(
                "*** Begin Patch\n*** Add File: {}\n+x\n*** Update File: {}\n@@\n-a\n+b\n*** End Patch\n",
                walk::child(&root, "notes.md").display(),
                target
            )}})
        };
        assert_eq!(state_file_target(Some(&doc(&state)), &state), Some(state.clone()));
        let other = walk::child(&root, ".workflow/gap-inbox.md").display().to_string();
        assert_eq!(state_file_target(Some(&doc(&other)), &state), None);
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — a path whose leaf does not yet exist still
    // resolves, which is `readlink -f`'s behaviour and the case a Write creating the file takes
    #[test]
    fn a_path_with_no_leaf_on_disk_still_resolves() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let missing = root.join(".workflow/no-such-file-here.txt");
        assert!(!missing.exists(), "the fixture path must not exist");
        let dir = walk::canonicalize(root.join(".workflow")).expect("the workflow dir must resolve");
        assert_eq!(
            resolve(&missing.display().to_string()),
            PathBuf::from(dir).join("no-such-file-here.txt")
        );
    }
}
