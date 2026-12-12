// spec: installer/SPEC.md §The consumer smoke — the new-gate arm: a member a re-run vendors onto an
// absent path is measured, declared where the kept registry registers a reader of the declaration
// and reported either way
use super::consumer::{commits, consumer, failed, is_file, out, GATES_DIR};
use super::profiles::commit_all;
use super::{fail, say, Outcome, Run, Step};
use crate::registry::UNREGISTERED_READERS;
use crate::walk;
use std::path::Path;

// spec: installer/SPEC.md §The consumer smoke — both cases, the reader registered and not
pub(super) fn new_gate(state: &mut Run) -> Step {
    case(state, true)?;
    case(state, false)
}

fn case(state: &mut Run, reader: bool) -> Step {
    let label = if reader { "new-gate-declared" } else { "new-gate-reported" };
    let min = state.profile_min.clone();
    let c = consumer(state, label)?;
    let m = state.verb(&c, &["init", "--profile", &min])?;
    if !m.succeeded() {
        return Err(failed(&m, format!("new-gate arm: init --profile {} failed", min)));
    }
    let list = format!("{}/{}/gates.list", c, GATES_DIR);
    let registry = std::fs::read_to_string(&list).map_err(|e| fail(format!("new-gate arm: cannot read {}: {}", list, e)))?;
    let registered: Vec<String> = crate::registry::members(&registry).iter().map(|l| l.trim().to_string()).collect();
    let mut members = vendored_members(&c, state)?;
    members.retain(|(_, g)| !registered.contains(g) && !UNREGISTERED_READERS.contains(&g.as_str()));
    let Some((path, gate)) = members.first().cloned() else {
        return Err(fail(format!("new-gate arm: the {} install vendors no member its registry leaves out", min)));
    };
    let mut edited = registry.clone();
    if reader {
        edited.push_str(&format!("{}\n", UNREGISTERED_READERS[0]));
    }
    for (_, g) in members.iter().skip(1) {
        edited.push_str(&format!("# unregistered: {} — left out by the arm\n", g));
    }
    std::fs::write(&list, &edited).map_err(|e| fail(format!("new-gate arm: cannot edit {}: {}", list, e)))?;
    std::fs::remove_file(&path).map_err(|e| fail(format!("new-gate arm: cannot delete {}: {}", path, e)))?;
    commit_all(&c, "chore: keep an edited registry", "new-gate arm: committing the edited registry failed")?;

    let before = commits(&c)?;
    let m = state.verb(&c, &["update"])?;
    let said = out(&m);
    let after = std::fs::read_to_string(&list).unwrap_or_default();
    let heading = if reader {
        format!("new gate(s) declared unregistered in {}/gates.list, measured on this tree:", GATES_DIR)
    } else {
        format!("new gate(s) {}/gates.list does not register, measured on this tree:", GATES_DIR)
    };
    let row = format!("  {} — ", gate);
    let listed = said
        .lines()
        .skip_while(|l| !l.ends_with(&heading))
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .find_map(|l| l.strip_prefix(&row).map(String::from));
    if !m.succeeded() || commits(&c)? != before + 1 || !is_file(&path) {
        return Err(failed(&m, format!("new-gate arm: update re-adding {} did not land its commit", gate)));
    }
    let Some(result) = listed else {
        return Err(failed(&m, format!("new-gate arm: update did not report {} under '{}'", gate, heading)));
    };
    if !is_measured(&result) {
        return Err(failed(&m, format!("new-gate arm: update listed {} as '{}', which is no measured result", gate, result)));
    }
    let line = format!("# unregistered: {} — measured at v", gate);
    let declared = after.lines().find_map(|l| l.strip_prefix(&line)).map(|rest| rest.split_once(": ").map_or("", |(_, r)| r));
    match declared {
        None if reader => {
            return Err(failed(&m, format!("new-gate arm: the registry registering its reader carries no measured line for {}", gate)));
        }
        Some(r) if reader && !is_measured(r) => {
            return Err(failed(&m, format!("new-gate arm: the registry declares {} with '{}', which is no measured result", gate, r)));
        }
        _ => {}
    }
    if !reader && after != edited {
        return Err(failed(&m, format!("new-gate arm: update wrote into a registry registering no reader, adding {}", gate)));
    }
    say(&format!(
        "new gate: {} re-added and measured, {}",
        gate,
        if reader { "declared in the registry registering its reader" } else { "reported and the registry left unchanged" }
    ));
    Ok(())
}

// spec: installer/SPEC.md §Payload recipes — a member's record is `<kind>, exit <n>`, and a run that
// yields none `not measured: <cause>`
fn is_measured(result: &str) -> bool {
    let Some((kind, code)) = result.split_once(", exit ") else { return false };
    !kind.is_empty() && kind.bytes().all(|b| b.is_ascii_alphabetic()) && !code.is_empty() && code.bytes().all(|b| b.is_ascii_digit())
}

// spec: installer/SPEC.md §The consumer smoke — every member declaration under the consumer's
// vendored kits' `checks/`, read off the tree the package wrote, with its path
fn vendored_members(c: &str, state: &Run) -> Result<Vec<(String, String)>, Outcome> {
    let mut out = Vec::new();
    for kit in &state.payload_kits {
        let checks = format!("{}/{}/checks", c, kit);
        if !Path::new(&checks).is_dir() {
            continue;
        }
        let names = walk::list_dir(Path::new(&checks)).map_err(|e| fail(format!("new-gate arm: cannot list {}: {}", checks, e)))?;
        let mut gates: Vec<String> = names.into_iter().filter(|(_, dir)| !dir).filter_map(|(n, _)| n.strip_suffix(".gate").map(String::from)).collect();
        gates.sort();
        out.extend(gates.into_iter().map(|g| (format!("{}/{}.gate", checks, g), g)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::is_measured;

    #[test]
    fn only_a_member_record_is_a_measured_result() {
        assert!(is_measured("pass, exit 0"));
        assert!(is_measured("notApplicable, exit 0"));
        assert!(is_measured("fail, exit 1"));
        assert!(!is_measured("not measured: exit 3"));
        assert!(!is_measured("not measured: the gate binary did not start"));
        assert!(!is_measured(""));
        assert!(!is_measured("measured fine"));
        assert!(!is_measured("fail, exit"));
        assert!(!is_measured(", exit 1"));
        assert!(!is_measured("fail, exit 1 and more"));
    }
}
