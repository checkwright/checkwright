// spec: installer/SPEC.md §The consumer smoke — the queue-seed arm: the queue is seeded where a
// reader requires it and nowhere else, and a recorded seed the adopter deleted is re-created with
// its reader named
use super::consumer::{failed, is_file, out, QUEUE_FILE};
use super::profiles::{battery_green, commit_all};
use super::{fail, say, Run, Step};

// spec: installer/SPEC.md §Profiles — the profile carrying lifecycle-kit's arm without queue-kit's
// template, so its seed is the inline skeleton and its reader the arm
const ARM_PROFILE: &str = "workflow";
const DOCUMENT_KIT: &str = "canon-kit";

// spec: installer/SPEC.md §What init seeds — a document kit that reads an absent queue as not
// applicable seeds none and stays green; the arm's profile seeds one; deleting that seed and
// re-running re-creates it and names its reader and its decline
pub(super) fn queue_seed(state: &mut Run) -> Step {
    let min = state.profile_min.clone();
    let c = super::consumer::consumer(state, "queue-none")?;
    let m = state.verb(&c, &["init", "--profile", &min, "--with-kit", DOCUMENT_KIT])?;
    if !m.succeeded() {
        return Err(failed(&m, format!("queue-seed arm: init --profile {} --with-kit {} failed", min, DOCUMENT_KIT)));
    }
    if is_file(&format!("{}/{}", c, QUEUE_FILE)) {
        return Err(failed(&m, format!(
            "queue-seed arm: {} with {} seeded {}, which no reader it registers requires",
            min, DOCUMENT_KIT, QUEUE_FILE
        )));
    }
    battery_green(state, "queue-seed", &c)?;
    say(&format!("queue seed: {} with {} seeded no {}, the battery green", min, DOCUMENT_KIT, QUEUE_FILE));

    let c = super::consumer::consumer(state, "queue-arm")?;
    let m = state.verb(&c, &["init", "--profile", ARM_PROFILE])?;
    let queue = format!("{}/{}", c, QUEUE_FILE);
    if !m.succeeded() || !is_file(&queue) {
        return Err(failed(&m, format!("queue-seed arm: init --profile {} seeded no {}", ARM_PROFILE, QUEUE_FILE)));
    }
    std::fs::remove_file(&queue).map_err(|e| fail(format!("queue-seed arm: cannot delete {}: {}", queue, e)))?;
    commit_all(&c, "chore: delete the task queue", "queue-seed arm: committing the deletion failed")?;
    let m = state.verb(&c, &["init"])?;
    let line = format!("init: {} re-seeded — ", QUEUE_FILE);
    let decline = format!("requires it; --without-seed {} declines it.", QUEUE_FILE);
    let said = out(&m).lines().any(|l| l.starts_with(&line) && l.ends_with(&decline));
    if !m.succeeded() || !is_file(&queue) || !said {
        return Err(failed(&m, format!(
            "queue-seed arm: a re-run after deleting the seeded {} did not re-create it with its re-seeded line",
            QUEUE_FILE
        )));
    }
    say(&format!("queue seed: {} seeded {}, and a re-run re-created it once deleted, naming its reader", ARM_PROFILE, QUEUE_FILE));
    Ok(())
}
