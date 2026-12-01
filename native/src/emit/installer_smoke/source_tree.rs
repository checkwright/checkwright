// spec: installer/SPEC.md §The consumer smoke — the source-tree arm: a consumer at the lattice
// minimum carrying all three source-tree marks is refused by `init` and `init --dry-run` with nothing
// changed, and passes `--dry-run` with the crate renamed or removed
use super::consumer::{consumer, failed, git_out, head, out, porcelain, tree, write};
use super::profiles::profile_kits;
use super::{fail, say, Run, Step};

const REFUSAL: &str = "the work tree is a Checkwright source tree";

fn manifest(name: &str) -> String {
    format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\n", name)
}

fn commit(c: &str, msg: &str) -> Step {
    git_out(c, &["add", "--all"])?;
    git_out(c, &["commit", "-q", "-m", msg])?;
    Ok(())
}

pub(super) fn source_tree(state: &mut Run) -> Step {
    let min = state.profile_min.clone();
    let selected = profile_kits(state, &min);
    let Some(kit) = state.payload_kits.iter().find(|k| !selected.contains(k)).cloned() else {
        return Err(fail(format!("source-tree arm: every payload kit is in the {} profile, so no kit outside it can carry the mark", min)));
    };
    let c = consumer(state, "source-tree")?;
    write(&format!("{}/{}/SPEC.md", c, kit), "# a kit's source\n")?;
    write(&format!("{}/native/Cargo.toml", c), &manifest(env!("CARGO_PKG_NAME")))?;
    commit(&c, "a source tree's marks")?;

    for args in [vec!["init", "--profile", &min], vec!["init", "--dry-run", "--profile", &min]] {
        let (tree0, porcelain0, head0) = (tree(&c)?, porcelain(&c)?, head(&c)?);
        let m = state.verb(&c, &args)?;
        if m.code() != Some(crate::exit::REFUSED) || !out(&m).contains(REFUSAL) {
            return Err(failed(&m, format!("source-tree arm: {} exited {} without naming the source tree", args.join(" "), m.reported_code())));
        }
        if tree(&c)? != tree0 || porcelain(&c)? != porcelain0 || head(&c)? != head0 {
            return Err(failed(&m, format!("source-tree arm: the refused {} changed the tree, the porcelain or HEAD", args.join(" "))));
        }
        say(&format!("refusal: {} exit 2 in a tree marked at {}, nothing changed", args.join(" "), kit));
    }

    let dry = ["init", "--dry-run", "--profile", &min];
    // spec: installer/SPEC.md §init — the name is read as TOML reads it, so each spelling of the
    // binary's own name is the third mark
    let own = env!("CARGO_PKG_NAME");
    for (spelling, toml) in [
        ("a trailing comment", format!("[package]\nname = \"{}\" # the crate\n", own)),
        ("a literal string", format!("[package]\nname = '{}'\n", own)),
        ("a spaced header", format!("[ package ]\nname = \"{}\"\n", own)),
        ("a commented header", format!("[package] # the crate\nname = \"{}\"\n", own)),
    ] {
        write(&format!("{}/native/Cargo.toml", c), &toml)?;
        commit(&c, spelling)?;
        let m = state.verb(&c, &dry)?;
        if m.code() != Some(crate::exit::REFUSED) || !out(&m).contains(REFUSAL) {
            return Err(failed(&m, format!("source-tree arm: init --dry-run exited {} on a manifest naming the package with {}", m.reported_code(), spelling)));
        }
    }
    say("refusal: init --dry-run exit 2 with the name spelled with a trailing comment, as a literal string, under a spaced header and under a commented header");

    write(&format!("{}/native/Cargo.toml", c), &manifest("a-consumer-crate"))?;
    commit(&c, "a crate of its own name")?;
    let m = state.verb(&c, &dry)?;
    if !m.succeeded() {
        return Err(failed(&m, "source-tree arm: init --dry-run refused a tree whose crate bears another package name"));
    }
    git_out(&c, &["rm", "-q", "-r", "native"])?;
    git_out(&c, &["commit", "-q", "-m", "no crate"])?;
    let m = state.verb(&c, &dry)?;
    if !m.succeeded() {
        return Err(failed(&m, "source-tree arm: init --dry-run refused a tree holding no crate"));
    }
    say("pass: init --dry-run exit 0 with the crate renamed, and with it removed");
    Ok(())
}
