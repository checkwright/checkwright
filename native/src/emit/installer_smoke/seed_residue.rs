// spec: installer/SPEC.md §The consumer smoke — the seed-residue arm: a kit dropped from the
// selection has each recorded seed named and in the note's removal, which leaves the battery green,
// and a seed whose kit directory is gone is named by the second note
use super::consumer::{consumer, failed, git, is_file, out, Lock};
use super::profiles::{battery_green, commit_all};
use super::{fail, say, Run, Step};
use crate::installer::recipe;
use std::path::Path;

// spec: installer/SPEC.md §The consumer smoke — the kit shipping the spec-pointer member, which
// reads a seed's citation of its kit
const READER_KIT: &str = "canon-kit";
const OUTSIDE_HEADING: &str = "on disk outside the selection:";
const GONE_HEADING: &str = "seed(s) on disk from kits outside the selection:";

// spec: installer/SPEC.md §What init seeds — a payload kit's seed-plan paths over the empty tree
fn plan_paths(state: &Run, kit: &str) -> Vec<String> {
    recipe::plan(kit, &crate::walk::child(Path::new(&state.pkg_root), "payload").join(kit))
        .into_iter()
        .filter_map(|s| match s {
            recipe::Seeded::Path(p) | recipe::Seeded::Declined(p) | recipe::Seeded::Plan(_, p) => Some(p),
            recipe::Seeded::Agent => None,
        })
        .collect()
}

pub(super) fn seed_residue(state: &mut Run) -> Step {
    let min = state.profile_min.clone();
    let candidates: Vec<String> = state
        .payload_kits
        .iter()
        .filter(|k| k.as_str() != READER_KIT && !plan_paths(state, k).is_empty())
        .cloned()
        .collect();
    for kit in candidates {
        let c = consumer(state, &format!("seed-residue-{}", kit))?;
        let m = state.verb(&c, &["init", "--profile", &min, "--with-kit", READER_KIT, "--with-kit", &kit])?;
        if !m.succeeded() {
            continue;
        }
        let rows: Vec<String> = Lock::of(&c)?.files().into_iter().map(|(p, _)| p).collect();
        let seeds: Vec<String> = plan_paths(state, &kit)
            .into_iter()
            .filter(|p| rows.contains(p) && is_file(&format!("{}/{}", c, p)))
            .collect();
        if seeds.is_empty() {
            continue;
        }
        return dropped(state, &c, &kit, &seeds);
    }
    Err(fail(format!(
        "seed-residue arm: no payload kit beside {} records a seed of its plan on a {} install",
        READER_KIT, min
    )))
}

// spec: installer/SPEC.md §Selecting kits and gates — the drop names each seed, the help's removal
// leaves the battery green, and a re-run after the directory alone is removed names the seeds again
fn dropped(state: &mut Run, c: &str, kit: &str, seeds: &[String]) -> Step {
    let m = state.verb(c, &["update", "--with-kit", READER_KIT, "--without-kit", kit, "--replace-selection"])?;
    let said = out(&m);
    let note: Vec<&str> = said.lines().skip_while(|l| !l.ends_with(OUTSIDE_HEADING)).skip(1).take_while(|l| l.starts_with("  ")).collect();
    let missing: Vec<&String> = seeds.iter().filter(|p| !note.iter().any(|l| l.trim() == format!("seeded {}", p))).collect();
    if !m.succeeded() || !missing.is_empty() {
        return Err(failed(&m, format!("seed-residue arm: update dropping {} did not name its seeds {:?}", kit, missing)));
    }
    let Some(rm) = note.iter().find_map(|l| l.split_once(", or remove with git rm -r ").map(|(_, r)| r.to_string())) else {
        return Err(failed(&m, format!("seed-residue arm: the note over {} offers no git rm -r removal", kit)));
    };
    let paths: Vec<&str> = rm.split(' ').collect();
    // path-dialect-exempt: the note's printed pathspec, never a location on this host
    if paths.first() != Some(&format!("{}/", kit).as_str()) || !seeds.iter().all(|s| paths.contains(&s.as_str())) {
        return Err(failed(&m, format!("seed-residue arm: the removal 'git rm -r {}' does not name {}/ and each seed", rm, kit)));
    }

    let removed = git(c, &["rm", "-r", "-q", paths[0]])?;
    if !removed.succeeded() {
        return Err(failed(&removed, format!("seed-residue arm: git rm -r {} failed", paths[0])));
    }
    commit_all(c, "chore: remove the dropped kit's directory", "seed-residue arm: committing the directory's removal failed")?;
    let m = state.verb(c, &["update"])?;
    let said = out(&m);
    let gone: Vec<&str> = said.lines().skip_while(|l| !l.ends_with(GONE_HEADING)).skip(1).take_while(|l| l.starts_with("  ")).collect();
    let unnamed: Vec<&String> = seeds.iter().filter(|p| !gone.iter().any(|l| l.trim() == format!("{} ({})", p, kit))).collect();
    if !m.succeeded() || !unnamed.is_empty() {
        return Err(failed(&m, format!("seed-residue arm: a re-run after {} alone was removed did not name {:?} under '{}'", paths[0], unnamed, GONE_HEADING)));
    }

    let mut argv = vec!["rm", "-q"];
    argv.extend(paths.iter().skip(1).copied());
    let removed = git(c, &argv)?;
    if !removed.succeeded() {
        return Err(failed(&removed, format!("seed-residue arm: the note's removal of {:?} failed", &paths[1..])));
    }
    commit_all(c, "chore: remove the dropped kit's seeds", "seed-residue arm: committing the seeds' removal failed")?;
    battery_green(state, "seed-residue", c)?;
    say(&format!("seed residue: dropping {} named {} seed(s), the directory alone gone named them again, and their removal left the battery green", kit, seeds.len()));
    Ok(())
}
