// spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — the three-step resident install: the
// registration block into the always-loaded agent file, the merge attributes into
// `.gitattributes`, and the keep-ours driver into this clone's git config
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run` because the contract is an action with
// an exit status, and a table member because it reads nine knobs a hardcoded flag would hide
// from the knob-file derivation
use crate::adopt;
use crate::exit::Fault;
use crate::marker;
use crate::{proc, programs};
use crate::stages;
use crate::walk;
use std::path::Path;

// spec: gate-sdk/SPEC.md §The non-gate arm — the declared roster is the union of what the two
// renderers read, which is what `check-lifecycle-registration` and `check-merge-attrs` already
// declare between them: the arm writes the surfaces they assert, so it reads their knobs
pub const KNOBS: &[&str] = &[
    "LIFECYCLE_KIT_AGENT_FILE",
    "LIFECYCLE_KIT_STAGES",
    "LIFECYCLE_KIT_QUEUE_FILE",
    "LIFECYCLE_KIT_STATE_FILE",
    "LIFECYCLE_KIT_LESSON_EVIDENCE_FILE",
    "LIFECYCLE_KIT_SURVEY_RECORD_FILE",
    "LIFECYCLE_KIT_BOUNDARY_TRUNCATE",
    "LIFECYCLE_KIT_GAP_INBOX_FILE",
    "LIFECYCLE_KIT_CONSULT_INBOX_FILE",
];

const BEGIN: &str = "<!-- lifecycle-kit:begin -->";
const END: &str = "<!-- lifecycle-kit:end -->";
const ATTRS: &str = ".gitattributes";
const ABEGIN: &str = "# lifecycle-kit:merge:begin";
const AEND: &str = "# lifecycle-kit:merge:end";

pub fn run(args: &[String]) -> i32 {
    match install(args) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("install-lifecycle: {}", e);
            e.status()
        }
    }
}

// spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — the `[agent-file]` positional is the
// file the rule writes into rather than a selector for where configuration comes from, so it
// arrives as argv and overrides the knob's default (gate-sdk/SPEC.md §The non-gate arm)
fn agent_file(args: &[String]) -> Result<String, Fault> {
    match args.first().filter(|a| !a.is_empty()) {
        Some(a) if a.starts_with('-') => Err(Fault::usage(format!("unknown option: {}", a))),
        Some(a) => Ok(a.clone()),
        None => walk::knob_scalar("LIFECYCLE_KIT_AGENT_FILE").map_err(Fault::refused),
    }
}

fn install(args: &[String]) -> Result<(), Fault> {
    let agent = agent_file(args)?;
    let tops = install_blocks(&agent, ATTRS)?;
    register_driver(&tops);
    Ok(())
}

// spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — both blocks into every target, all or none,
// returning the toplevel of each other repository written to, whose clone takes the driver too
fn install_blocks(agent: &str, attrs: &str) -> Result<Vec<String>, Fault> {
    // spec: gate-sdk/SPEC.md §Layout and configuration — a member another repository holds is
    // rendered into that repository's own attributes file, relative to its toplevel
    let blocks = stages::merge_attrs_blocks().map_err(Fault::refused)?;
    let targets: Vec<(String, &str)> = blocks
        .iter()
        .map(|(holder, block)| match holder {
            None => (attrs.to_string(), block.as_str()),
            Some(top) => (format!("{}/{}", top, ATTRS), block.as_str()),
        })
        .collect();
    // spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — the installer edits an always-loaded
    // file, it does not mint one, so an absent agent file is a refusal and not a create
    marker::target(agent).map_err(Fault::input)?;
    if !Path::new(agent).is_file() {
        return Err(Fault::refused(format!(
            "agent file not found: {} — nothing to install into",
            agent
        )));
    }

    let block = stages::registration_block().map_err(Fault::refused)?;
    let (file, before) = marker::read_bytes(agent).map_err(Fault::input)?;
    let (after, action) = marker::installed(agent, &before, BEGIN, END, &format!("{}\n", block)).map_err(Fault::input)?;
    let mut said = vec![format!("{} the lifecycle registration block in {}", action, agent)];
    // spec: gate-sdk/SPEC.md §The adopt-arm contract — every target resolved and its text computed
    // before the first write, so a link or a marker pair that refuses leaves nothing written
    let mut plan = vec![adopt::Rewrite { target: agent.to_string(), file, before, after }];

    // spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — `.gitattributes` is legitimately
    // minted when absent: it is not an always-loaded file the consumer authored. The opposite
    // disposition to the agent file above, one call apart, and neither is the other's default.
    let mut absent: Vec<&String> = Vec::new();
    for (target, block) in &targets {
        let mut file = marker::target(target).map_err(Fault::input)?;
        let mut before = Vec::new();
        if file.exists() {
            (file, before) = marker::read_bytes(target).map_err(Fault::input)?;
        } else {
            absent.push(target);
        }
        let (after, action) = marker::installed(target, &before, ABEGIN, AEND, block).map_err(Fault::input)?;
        said.push(format!("{} the iteration-scoped merge attributes in {}", action, target));
        plan.push(adopt::Rewrite { target: target.clone(), file, before, after });
    }
    // spec: gate-sdk/SPEC.md §The bin/-tool contract — asked before the seeds, the act's first writes
    adopt::ask_plan(&plan)?;
    for file in absent {
        marker::seed(Path::new(file), b"").map_err(|e| Fault::tool(format!("cannot create {}: {}", file, e)))?;
        marker::target(file).map_err(Fault::input)?;
    }
    adopt::publish_plan(&plan)?;
    for line in said {
        println!("install-lifecycle: {}", line);
    }
    Ok(blocks.into_iter().filter_map(|(holder, _)| holder).collect())
}

// spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — the driver-config step is the
// `--install-hooks` per-clone opt-in class: no repository, or a refused one, is a skip naming its
// cause on stderr at exit 0, since the recorded honest limit depends on it failing soft
fn register_driver(others: &[String]) {
    let cause = match crate::walk::toplevel_opt() {
        Ok(Some(_)) => None,
        Ok(None) => Some("not a git repository".to_string()),
        Err(e) => Some(e),
    };
    if let Some(cause) = cause {
        eprintln!("install-lifecycle: {} — skipped the merge.iteration-scoped driver (the .gitattributes attribute stays inert until 'git config merge.iteration-scoped.driver true' is run in a clone)", cause);
        return;
    }
    driver_in(".");
    for top in others {
        driver_in(top);
    }
}

fn driver_in(dir: &str) {
    match proc::run(&programs::GIT, &["-C", dir, "config", "merge.iteration-scoped.driver", "true"]) {
        Ok(c) if c.stdout().is_some() => {
            println!("install-lifecycle: registered the keep-ours merge.iteration-scoped driver (per-clone git config)");
        }
        Ok(c) => eprintln!(
            "install-lifecycle: could not register the merge.iteration-scoped driver ({})",
            c.failure_report().unwrap_or_default()
        ),
        Err(e) => eprintln!("install-lifecycle: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exit;

    // spec: gate-sdk/SPEC.md §Layout and configuration — the install renders each holder's members
    // into that repository's own attributes file and registers the driver in its clone, so the
    // parity gate reads the installed pair clean
    #[test]
    fn a_split_layouts_install_writes_each_holders_attributes_and_driver() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "install-held", |s| {
            crate::stages::tests::seed_split_state(s);
            let agent = s.write("AGENT.md", "# agent\n");
            let attrs = s.path("subject.gitattributes");
            let tops = install_blocks(&agent, &attrs).unwrap_or_else(|f| panic!("{}", f.message));
            let held = std::fs::read_to_string(s.path(ATTRS)).expect("the holder's attributes file");
            assert!(held.contains(".workflow/") && !held.contains(&s.root), "{}", held);
            assert_eq!(crate::gates::merge_attrs::run(&[attrs]), 0, "the installed pair is out of parity");
            assert_eq!(tops.len(), 1, "{:?}", tops);
            driver_in(&tops[0]);
            assert_eq!(s.git(&["config", "merge.iteration-scoped.driver"]), "true");
        });
    }

    // spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — a holder whose marker pair is unpaired
    // refuses the run with no target written, the agent file and the subject's attributes among them
    #[test]
    fn a_second_holders_unpaired_marker_leaves_every_file_unwritten() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "install-unpaired", |s| {
            crate::stages::tests::seed_split_state(s);
            let agent = s.write("AGENT.md", "# agent\n");
            let attrs = s.write("subject.gitattributes", "*.png binary\n");
            let half = format!("{}\nq merge=union\n", ABEGIN);
            let held = s.write(ATTRS, &half);
            let said = install_blocks(&agent, &attrs).expect_err("an unpaired marker must refuse").message;
            assert!(said.starts_with(&walk::physical_against(".", &held)) && said.contains("end marker missing"), "{}", said);
            for (file, body) in [(&agent, "# agent\n"), (&attrs, "*.png binary\n"), (&held, half.as_str())] {
                assert_eq!(std::fs::read_to_string(file).expect("read"), body, "{} was written", file);
            }
        });
    }

    // spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — the agent file is never minted, so
    // an absent one is exit 3 rather than a create; a flag in the positional slot is a refusal
    #[test]
    fn an_absent_agent_file_refuses_and_never_mints() {
        let _knobs = crate::knobenv::lock();
        let scratch = crate::scratch::temp_spelled(walk::child, &format!("no-such-agent-{}.md", std::process::id()));
        let p = scratch
            .display()
            .to_string();
        let _ = std::fs::remove_file(&p);
        assert_eq!(run(std::slice::from_ref(&p)), exit::REFUSED);
        assert!(!Path::new(&p).exists(), "the refusal minted the agent file");
        assert_eq!(run(&["--nope".to_string()]), exit::USAGE);
    }

    // spec: gate-sdk/SPEC.md §lib/inject.sh — a `.gitattributes` link to an absent path outside
    // the repository refuses before the seed, so the external file is never created and the agent
    // file is untouched
    #[cfg(unix)]
    #[test]
    fn an_escaping_attributes_link_refuses_before_any_write() {
        let _knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-install-lifecycle-seed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let repo = dir.join("repo");
        std::fs::create_dir_all(repo.join(".git")).expect("cannot make the scratch repository");
        let agent = repo.join("AGENTS.md");
        std::fs::write(&agent, "# agent\n").expect("cannot seed the agent file");
        std::os::unix::fs::symlink("../outside.txt", repo.join(ATTRS)).expect("cannot link");
        let got = install_blocks(&agent.display().to_string(), &walk::child(&repo, ATTRS).display().to_string());
        let outside = dir.join("outside.txt").exists();
        let kept = std::fs::read_to_string(&agent).expect("read");
        let _ = std::fs::remove_dir_all(&dir);
        let why = got.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(why.contains("refusing to write through it") && why.contains("name the real path in the knob"), "{}", why);
        assert!(!outside, "the seed created the file outside the repository");
        assert_eq!(kept, "# agent\n", "the refusal wrote the agent file");
    }
}
