// spec: gate-sdk/SPEC.md §upgrade-smoke — phase A's retire and regenerate steps, one routine the
// upgrade smoke and `checkwright impact` both run (installer/SPEC.md §impact); only the source of the
// kit roots differs, and each caller spells its own failures
use super::recipe;
use crate::walk;
use std::path::{Component, Path, PathBuf};

// spec: gate-sdk/SPEC.md §upgrade-smoke — phase A, step 2 of 3: a stem the new kits template only as
// `.knobs` has its shell spellings deleted, because the regen reads knob values and the loader
// refuses a shell config left beside a knob file; a failure names the file it could not delete
pub fn retire_shell_configs(consumer: &Path, kit_roots: &[&Path], gates_dir: &str) -> Result<Vec<String>, (String, String)> {
    let mut retired: Vec<String> = Vec::new();
    for r in kit_roots {
        let plan: Vec<String> = recipe::config_seam_plan(r, gates_dir).into_iter().map(|(_, dest)| dest).collect();
        for dest in &plan {
            let Some(stem) = dest.strip_suffix("-config.knobs") else {
                continue;
            };
            if plan.iter().any(|d| *d == format!("{}-config.sh", stem)) {
                continue;
            }
            for legacy in [format!("{}-config.sh", stem), format!("{}-config.local.sh", stem)] {
                let target = consumer.join(&legacy);
                if target.symlink_metadata().is_err() {
                    continue;
                }
                std::fs::remove_file(&target).map_err(|e| (legacy.clone(), e.to_string()))?;
                retired.push(legacy);
            }
        }
    }
    Ok(retired)
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the regen's failures, each spelled by its caller
#[derive(Debug, PartialEq)]
pub enum RegenFail {
    Spawn(String),
    Unresolved,
    Empty,
    Escapes,
    Emit,
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — one arm of the new gate binary run at the consumer's root:
// its exit status and stdout, or why it could not be spawned
pub type Arm<'a> = &'a dyn Fn(&[&str]) -> Result<(i32, Vec<u8>), String>;

// spec: installer/SPEC.md §impact — the path written, judged where it lands: the deepest existing
// prefix resolved physically, a dangling link followed, the rest folded and resolved again until
// neither moves it; none where that lands outside the clone or never settles
pub fn within(clone: &Path, p: &str) -> Option<PathBuf> {
    let root = PathBuf::from(walk::physical_against(clone.to_str()?, "."));
    let mut at = PathBuf::from(walk::physical_against(root.to_str()?, p));
    for _ in 0..LINK_HOPS {
        if let Ok(target) = std::fs::read_link(&at) {
            at = PathBuf::from(walk::physical_against(at.parent()?.to_str()?, target.to_str()?));
            continue;
        }
        let folded = fold(&at);
        if folded == at {
            return (at.starts_with(&root) && at != root).then_some(at);
        }
        at = PathBuf::from(walk::physical_against(root.to_str()?, folded.to_str()?));
    }
    None
}

fn fold(at: &Path) -> PathBuf {
    let mut folded = PathBuf::new();
    for c in at.components() {
        match c {
            Component::ParentDir => {
                folded.pop();
            }
            Component::CurDir => {}
            c => folded.push(c),
        }
    }
    folded
}

// spec: installer/SPEC.md §impact — the link and fold steps a path may take before it settles,
// bounded as the platform's own resolution bounds a link chain
const LINK_HOPS: usize = 40;

// spec: gate-sdk/SPEC.md §upgrade-smoke — phase A, step 3 of 3: the graph artifact's path is resolved
// against the consumer's knob files by the new binary, never this process's, and the graph it emits
// is written there, inside the clone: a path resolving outside it is refused before the write
pub fn regenerate(consumer: &Path, arm: Arm) -> Result<(), RegenFail> {
    let (code, out) = arm(&["--emit", "knob-values", "GATE_SDK_GRAPH_ARTIFACT"]).map_err(RegenFail::Spawn)?;
    let artifact = String::from_utf8_lossy(&out).trim_end_matches('\n').splitn(3, '\t').nth(2).unwrap_or("").to_string();
    if code != 0 {
        return Err(RegenFail::Unresolved);
    }
    if artifact.is_empty() {
        return Err(RegenFail::Empty);
    }
    let Some(inside) = within(consumer, &artifact) else {
        return Err(RegenFail::Escapes);
    };
    let (code, graph) = arm(&["--emit", "graph"]).map_err(RegenFail::Spawn)?;
    if code != 0 || std::fs::write(inside, graph).is_err() {
        return Err(RegenFail::Emit);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{regenerate, RegenFail};

    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("cw-phase-a-{}.{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("docs")).expect("scratch");
        d
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — the artifact path is the knob row's third field, and
    // the graph lands there
    #[test]
    fn the_graph_lands_at_the_resolved_artifact() {
        let d = scratch("lands");
        let arm = |args: &[&str]| -> Result<(i32, Vec<u8>), String> {
            Ok(match args[1] {
                "knob-values" => (0, b"GATE_SDK_GRAPH_ARTIFACT\tdefault\tdocs/graph.html\n".to_vec()),
                _ => (0, b"<graph/>".to_vec()),
            })
        };
        assert_eq!(regenerate(&d, &arm), Ok(()));
        assert_eq!(std::fs::read_to_string(d.join("docs/graph.html")).expect("written"), "<graph/>");
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — each failing step is its own failure
    #[test]
    fn each_failing_step_names_itself() {
        let d = scratch("fails");
        let row = b"K\tdefault\tdocs/g.html\n".to_vec();
        let cases: Vec<(i32, Vec<u8>, i32, RegenFail)> = vec![
            (1, row.clone(), 0, RegenFail::Unresolved),
            (0, b"K\tdefault\t\n".to_vec(), 0, RegenFail::Empty),
            (0, row, 1, RegenFail::Emit),
        ];
        for (kcode, kout, gcode, want) in cases {
            let arm = |args: &[&str]| -> Result<(i32, Vec<u8>), String> {
                Ok(if args[1] == "knob-values" { (kcode, kout.clone()) } else { (gcode, Vec::new()) })
            };
            assert_eq!(regenerate(&d, &arm), Err(want));
        }
        let spawn = |_: &[&str]| -> Result<(i32, Vec<u8>), String> { Err("no".to_string()) };
        assert_eq!(regenerate(&d, &spawn), Err(RegenFail::Spawn("no".to_string())));
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — an artifact path outside the clone, absolute or climbing,
    // is refused before the graph is emitted or written
    #[test]
    fn an_escaping_artifact_path_is_refused_before_any_write() {
        let d = scratch("escapes");
        let outside = d.join("outside.html");
        let climbing = "docs/../../cw-phase-a-escape-target.html".to_string();
        for artifact in [outside.to_string_lossy().into_owned(), climbing, "../x.html".to_string()] {
            let emitted = std::cell::Cell::new(false);
            let arm = |args: &[&str]| -> Result<(i32, Vec<u8>), String> {
                Ok(match args[1] {
                    "knob-values" => (0, format!("K\tdefault\t{}\n", artifact).into_bytes()),
                    _ => {
                        emitted.set(true);
                        (0, b"<graph/>".to_vec())
                    }
                })
            };
            let clone = d.join("clone");
            std::fs::create_dir_all(&clone).expect("clone");
            assert_eq!(regenerate(&clone, &arm), Err(RegenFail::Escapes), "{} was admitted", artifact);
            assert!(!emitted.get(), "{} reached the emit", artifact);
        }
        assert!(!outside.exists() && !d.join("cw-phase-a-escape-target.html").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: installer/SPEC.md §impact — containment is judged where the write lands: a link at the
    // artifact, dangling or not, at a directory above it or folded onto past a missing segment, is
    // refused when it escapes the clone, and a `..` that stays inside it is admitted
    #[cfg(unix)]
    #[test]
    fn containment_follows_links_and_admits_an_in_clone_climb() {
        use super::within;
        use crate::walk;
        use std::os::unix::fs::symlink;
        let d = scratch("links");
        let clone = d.join("clone");
        std::fs::create_dir_all(clone.join("docs")).expect("clone");
        std::fs::create_dir_all(d.join("away")).expect("away");
        std::fs::write(d.join("away/existing.html"), "x").expect("existing");
        symlink(d.join("away/existing.html"), clone.join("docs/existing.html")).expect("link");
        symlink(d.join("away/dangling.html"), clone.join("docs/dangling.html")).expect("link");
        symlink(d.join("away"), clone.join("out")).expect("link");
        symlink("graph.html", clone.join("docs/inner.html")).expect("link");
        symlink("missing/../../out/linked.html", clone.join("docs/folding.html")).expect("link");
        for escaping in [
            "docs/existing.html",
            "docs/dangling.html",
            "out/graph.html",
            "out/../clone/../away/x.html",
            "missing/../out/graph.html",
            "docs/missing/../../out/graph.html",
            "docs/folding.html",
        ] {
            assert_eq!(within(&clone, escaping), None, "{} was admitted", escaping);
        }
        let real = walk::canonical_path(&clone).expect("clone resolves").join("docs/graph.html");
        for inside in ["docs/../docs/graph.html", "./docs/graph.html", "docs/inner.html", "missing/../docs/graph.html"] {
            assert_eq!(within(&clone, inside), Some(real.clone()), "{}", inside);
        }
        for (artifact, landing) in [("docs/dangling.html", "away/dangling.html"), ("missing/../out/graph.html", "away/graph.html")] {
            let arm = |args: &[&str]| -> Result<(i32, Vec<u8>), String> {
                Ok(match args[1] {
                    "knob-values" => (0, format!("K\tdefault\t{}\n", artifact).into_bytes()),
                    _ => (0, b"<graph/>".to_vec()),
                })
            };
            assert_eq!(regenerate(&clone, &arm), Err(RegenFail::Escapes), "{}", artifact);
            assert!(!d.join(landing).exists(), "the write of {} followed the link out", artifact);
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
