// spec: gate-sdk/SPEC.md §The install disposition — the census holding the requirement declaration's
// behaviour for each create-once seed keyed on it: every kit member coupling a knob that resolves to
// the seed's path runs in a copy of this tree that never held that path; a member declaring
// `# requires:` does not pass, and a zero-config member declaring nothing does

mod common;

use std::path::{Path, PathBuf};

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");
// spec: installer/SPEC.md §What init seeds — each seed's path is its owning knob's default, read off
// the roster rather than spelled here
const QUEUE: &str = "GATE_SDK_QUEUE_FILE";
const AGENT: &str = "DOCTRINE_KIT_AGENT_FILE";
const MANIFEST: &str = "EVIDENCE_KIT_MANIFEST_FILE";
const BASELINE: &str = "EVIDENCE_KIT_BASELINE_FILE";
// spec: gate-sdk/SPEC.md §The install disposition — a member whose input the census cannot reach
// in this tree is named here, never passed silently
const SKIP: &[&str] = &[
    // spec: canon-kit/SPEC.md §check-supersession — this tree's record arms it, and an armed record
    // refuses an absent task source; on the tree init makes it is disarmed and passes
    "check-supersession",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the crate sits under the repository").to_path_buf()
}

fn roster(root: &Path) -> String {
    let out = common::scrubbed(BIN).args(["--emit", "knob-roster"]).current_dir(root).output().expect("cannot run the roster");
    assert!(out.status.success(), "--emit knob-roster failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

// spec: gate-sdk/SPEC.md §The install disposition — the seed's path and the knobs resolving to it,
// every row of the roster whose default is the seed knob's own
fn seed_knobs(text: &str, seed_knob: &str) -> (String, Vec<String>) {
    let rows: Vec<Vec<&str>> = text.lines().map(|l| l.split('\t').collect()).collect();
    let seed = rows
        .iter()
        .find(|r| r.first() == Some(&seed_knob))
        .and_then(|r| r.get(2))
        .expect("the roster carries no seed knob")
        .to_string();
    let knobs = rows.iter().filter(|r| r.get(2) == Some(&seed.as_str())).map(|r| r[0].to_string()).collect();
    (seed, knobs)
}

// spec: gate-sdk/SPEC.md §The knob file — a set path that names nothing is refused before the member
// runs, so no knob stands in for an absent seed: the census runs in a copy of the tracked tree
// without it, its one commit never having held the path, and with no seat's gitignored overlay
fn tree_without(root: &Path, seed: &str, case: &str) -> common::scratch::Scratch {
    let dir = common::scratch::temp(format!("checkwright-seed-census-{}-{}", case, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("cannot create the census tree");
    let listed = common::without_git_env("git").args(["ls-files", "-z"]).current_dir(root).output().expect("cannot list the tree");
    assert!(listed.status.success(), "git ls-files failed");
    let files = String::from_utf8(listed.stdout).expect("a tracked path is not UTF-8");
    assert!(files.split('\0').any(|f| f == seed), "{} is not tracked, so the census takes nothing away", seed);
    for f in files.split('\0').filter(|f| !f.is_empty() && *f != seed && root.join(f).is_file()) {
        let at = dir.join(f);
        std::fs::create_dir_all(at.parent().expect("a file under the census tree")).expect("cannot create a census directory");
        std::fs::copy(root.join(f), at).expect("cannot copy a tracked file");
    }
    common::git_init(&dir);
    for args in [&["add", "-A", "-f"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "x"][..]] {
        let ok = common::without_git_env("git").args(args).current_dir(&dir).status().is_ok_and(|s| s.success());
        assert!(ok, "git {:?} failed in {}", args, dir.display());
    }
    dir
}

struct Member {
    name: String,
    requires: bool,
    zero_config: bool,
}

// spec: gate-sdk/SPEC.md §The install disposition — every `checks/` member of a kit, both
// spellings, whose `couples=` names one of the seed knobs
fn coupling_members(root: &Path, knobs: &[String]) -> Vec<Member> {
    let mut out = Vec::new();
    let mut kits: Vec<PathBuf> = std::fs::read_dir(root)
        .expect("cannot list the repository")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("checks").is_dir())
        .collect();
    kits.sort();
    for kit in kits {
        let mut files: Vec<PathBuf> = std::fs::read_dir(kit.join("checks"))
            .expect("cannot list a checks directory")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        files.sort();
        for f in files {
            let base = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let Some(name) = base.strip_suffix(".gate").or_else(|| base.strip_suffix(".sh")) else {
                continue;
            };
            if !name.starts_with("check-") {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap_or_default();
            let couples = text
                .lines()
                .find(|l| l.starts_with("# graph: "))
                .and_then(|l| l.split_whitespace().find_map(|kv| kv.strip_prefix("couples=")))
                .unwrap_or_default();
            let coupled = couples.split(',').any(|t| {
                knobs.iter().any(|k| {
                    let own = format!("knob:{}", k);
                    t == own || t.strip_prefix(own.as_str()).is_some_and(|r| r.starts_with('/') || r.starts_with('.'))
                })
            });
            if !coupled {
                continue;
            }
            out.push(Member {
                name: name.to_string(),
                requires: text.lines().filter_map(|l| l.strip_prefix("# requires:")).any(|v| {
                    v.split(',').any(|t| knobs.iter().any(|k| t.trim() == format!("knob:{}", k)))
                }),
                zero_config: text.lines().any(|l| l.split_whitespace().collect::<Vec<_>>() == ["#", "install:", "zero-config"]),
            });
        }
    }
    out
}

fn census(seed_knob: &str) {
    let root = repo();
    let (seed, knobs) = seed_knobs(&roster(&root), seed_knob);
    assert!(knobs.iter().any(|k| k == seed_knob), "the seed knobs were not read");
    let tree = tree_without(&root, &seed, seed_knob);
    let members = coupling_members(&root, &knobs);
    assert!(members.iter().any(|m| m.requires), "no member declares a requirement on {}, so the census holds nothing", seed_knob);
    let mut wrong = Vec::new();
    for m in members.iter().filter(|m| !SKIP.contains(&m.name.as_str())) {
        if !m.requires && !m.zero_config {
            continue;
        }
        let out = common::scrubbed(BIN).arg(&m.name).current_dir(&tree).output().expect("cannot run a member");
        let passed = out.status.success();
        if m.requires && passed {
            wrong.push(format!("{} declares # requires: but passes with {} absent", m.name, seed_knob));
        }
        if !m.requires && !passed {
            wrong.push(format!(
                "{} declares nothing but exits {:?} with {} absent: {}{}",
                m.name,
                out.status.code(),
                seed_knob,
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
    }
    assert!(wrong.is_empty(), "census:\n{}", wrong.join("\n"));
}

#[test]
fn a_member_requiring_the_queue_does_not_pass_without_it_and_a_zero_config_one_declaring_nothing_does() {
    census(QUEUE);
}

#[test]
fn a_member_requiring_the_agent_file_does_not_pass_without_it_and_a_zero_config_one_declaring_nothing_does() {
    census(AGENT);
}

#[test]
fn a_member_requiring_the_evidence_manifest_does_not_pass_without_it_and_a_zero_config_one_declaring_nothing_does() {
    census(MANIFEST);
}

#[test]
fn a_member_requiring_the_validate_baseline_does_not_pass_without_it_and_a_zero_config_one_declaring_nothing_does() {
    census(BASELINE);
}
