// spec: gate-sdk/SPEC.md §The install disposition — the census holding the requirement declaration's
// behaviour for each create-once seed keyed on it: every kit member coupling a knob that resolves to
// the seed's path runs in this tree with that path absent; a member declaring `# requires:` does not
// pass, and a zero-config member declaring nothing does

mod common;

use std::path::{Path, PathBuf};

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");
// spec: installer/SPEC.md §What init seeds — each seed's path is its owning knob's default, read off
// the roster rather than spelled here
const QUEUE: &str = "GATE_SDK_QUEUE_FILE";
const AGENT: &str = "DOCTRINE_KIT_AGENT_FILE";
const MANIFEST: &str = "EVIDENCE_KIT_MANIFEST_FILE";
const BASELINE: &str = "EVIDENCE_KIT_BASELINE_FILE";
const ABSENT: &str = ".tmp/seed-census-absent/seed";
// spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — every kit's gitignored overlay is pinned to a file
// of the census's own, so a seat's local knobs never reach the census
// spec: gate-sdk/SPEC.md §The knob file — an indexed seed knob is set in that overlay, since the
// environment refuses one
const OVERLAY_DIR: &str = ".tmp/seed-census-overlay";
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

// spec: gate-sdk/SPEC.md §The knob file — each kit's prefix, read off the roster's names
fn kit_prefixes(text: &str) -> Vec<String> {
    let mut out: Vec<String> = text
        .lines()
        .filter_map(|l| l.split('\t').next())
        .filter_map(|n| {
            let mut parts = n.splitn(3, '_');
            Some(format!("{}_{}", parts.next()?, parts.next()?))
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

// spec: gate-sdk/SPEC.md §The install disposition — the knobs resolving to the seed path, every
// row of the roster whose default is the seed knob's own, with its shape
fn seed_knobs(text: &str, seed_knob: &str) -> Vec<(String, String)> {
    let rows: Vec<Vec<&str>> = text.lines().map(|l| l.split('\t').collect()).collect();
    let seed = rows
        .iter()
        .find(|r| r.first() == Some(&seed_knob))
        .and_then(|r| r.get(2))
        .expect("the roster carries no seed knob")
        .to_string();
    rows.iter()
        .filter(|r| r.get(2) == Some(&seed.as_str()))
        .map(|r| (r[0].to_string(), r[1].to_string()))
        .collect()
}

// spec: gate-sdk/SPEC.md §The knob file — a set path that names nothing is refused before the member
// runs, so the census sets the seed's own knob and each scalar that does not follow it, and leaves
// one that does at its default
fn owed_scalars(root: &Path, shaped: &[(String, String)], seed_knob: &str) -> Vec<String> {
    let scalars: Vec<&str> = shaped.iter().filter(|(_, s)| s == "scalar").map(|(n, _)| n.as_str()).collect();
    let out = common::scrubbed(BIN)
        .args(["--emit", "knob-values"])
        .args(&scalars)
        .env(seed_knob, ABSENT)
        .current_dir(root)
        .output()
        .expect("cannot read the knobs that follow the seed's");
    assert!(out.status.success(), "--emit knob-values failed");
    let values = String::from_utf8_lossy(&out.stdout).into_owned();
    let follows = |n: &str| values.lines().any(|l| l.split('\t').next() == Some(n) && l.split('\t').nth(2) == Some(ABSENT));
    scalars.iter().filter(|n| **n == seed_knob || !follows(n)).map(|n| n.to_string()).collect()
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
    assert!(!root.join(ABSENT).exists(), "the census path must be absent");
    let text = roster(&root);
    let shaped = seed_knobs(&text, seed_knob);
    let knobs: Vec<String> = shaped.iter().map(|(n, _)| n.clone()).collect();
    assert!(knobs.iter().any(|k| k == seed_knob), "the seed knobs were not read");
    assert!(shaped.iter().all(|(_, s)| s != "keyed"), "a keyed seed knob has no element line the census writes");
    let scalars = owed_scalars(&root, &shaped, seed_knob);
    let dir = root.join(OVERLAY_DIR).join(seed_knob);
    std::fs::create_dir_all(&dir).expect("cannot make the overlay's directory");
    let prefixes = kit_prefixes(&text);
    let overlays: Vec<(String, PathBuf)> = prefixes
        .iter()
        .map(|p| {
            let body: String = shaped
                .iter()
                .filter(|(n, s)| s == "indexed" && n.starts_with(&format!("{}_", p)))
                .map(|(n, _)| format!("{}[] = {}\n", n, ABSENT))
                .collect();
            let file = dir.join(format!("{}.knobs", p));
            std::fs::write(&file, body).expect("cannot write an overlay");
            (p.clone(), file)
        })
        .collect();
    assert!(prefixes.iter().any(|p| seed_knob.starts_with(p.as_str())), "the kit prefixes were not read");
    let members = coupling_members(&root, &knobs);
    assert!(members.iter().any(|m| m.requires), "no member declares a requirement on {}, so the census holds nothing", seed_knob);
    let mut wrong = Vec::new();
    for m in members.iter().filter(|m| !SKIP.contains(&m.name.as_str())) {
        if !m.requires && !m.zero_config {
            continue;
        }
        let mut cmd = common::scrubbed(BIN);
        cmd.arg(&m.name).current_dir(&root);
        for k in &scalars {
            cmd.env(k, ABSENT);
        }
        for (p, file) in &overlays {
            cmd.env(format!("{}_LOCAL_KNOB_FILE", p), file);
        }
        let out = cmd.output().expect("cannot run a member");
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
