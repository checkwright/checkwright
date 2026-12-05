// spec: queue-kit/SPEC.md §The queue-shipped arm — whether one entry has shipped: the current life's
// landing, then the first release tag containing it, a state with no exit-1 path
use crate::exit::{self, Fault};
use crate::{programs, queue};
use serde_json::{json, Value};

pub const CONTRACT: &str = "1.0.0";

pub const USAGE: &str = "\
usage: --emit queue-shipped <slug> [--json] [queue-file]
  one line: \"<slug> unlanded\", \"<slug> unshipped <short-sha>\" or
  \"<slug> shipped-in <tag> <short-sha>\". The sha is the commit that moved the slug
  into the done section in its current life; the tag is the first release, in version
  order, matching QUEUE_KIT_RELEASE_TAGS and containing it. --json prints the state as
  one document.
";

pub const KNOBS: &[&str] = &[
    "QUEUE_KIT_QUEUE_FILE",
    "QUEUE_KIT_ACTIVE_SECTIONS",
    "QUEUE_KIT_DEFERRED_SECTION",
    "QUEUE_KIT_ICEBOX_SECTION",
    "QUEUE_KIT_DONE_SECTION",
    "QUEUE_KIT_RELEASE_TAGS",
];

#[derive(Debug, PartialEq)]
enum State {
    Unlanded,
    Unshipped { landed: String },
    Shipped { landed: String, tag: String },
}

struct Args {
    slug: String,
    json: bool,
    file: String,
}

fn parse(args: &[String]) -> Result<Args, Fault> {
    let (mut slug, mut file, mut json) = (String::new(), String::new(), false);
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            other if other.starts_with('-') => return Err(Fault::usage(format!("unknown option: {}\n{}", other, USAGE))),
            other if slug.is_empty() => slug = other.to_string(),
            other if file.is_empty() => file = other.to_string(),
            other => return Err(Fault::usage(format!("unexpected argument: {}\n{}", other, USAGE))),
        }
    }
    if slug.is_empty() {
        return Err(Fault::usage(format!("queue-shipped needs a <slug>\n{}", USAGE)));
    }
    Ok(Args { slug, json, file })
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let json = args.iter().any(|a| a == "--json");
    let answered = parse(args).and_then(|a| answer(&a).map(|(state, note)| (a, state, note)));
    match answered {
        Ok((a, state, _)) if a.json => Ok(document(&a.slug, &state)),
        Ok((a, state, note)) => {
            if let Some(n) = note {
                eprintln!("{}", n);
            }
            Ok(line(&a.slug, &state))
        }
        Err(e) if json => {
            let doc = exit::error_document(CONTRACT, e.kind);
            Err(e.with_stdout(doc.trim_end().to_string()))
        }
        Err(e) => Err(e),
    }
}

fn git(top: &str, args: &[&str]) -> Result<String, Fault> {
    let mut argv: Vec<&str> = vec!["-C", top];
    argv.extend_from_slice(args);
    let c = crate::proc::run(&programs::GIT, &argv).map_err(Fault::tool)?;
    match c.stdout() {
        Some(o) => Ok(String::from_utf8_lossy(o).into_owned()),
        None => Err(Fault::tool(format!(
            "git {} failed: {}",
            args.join(" "),
            c.failure_report().unwrap_or_default()
        ))),
    }
}

// spec: queue-kit/SPEC.md §The queue-shipped arm — the knob, then the queue file through the
// configured-file split, then git and the work tree, each refused rather than walked empty
fn answer(a: &Args) -> Result<(State, Option<String>), Fault> {
    let sec = queue::Sections::with_done().map_err(Fault::refused)?;
    let globs = queue::knob_array("QUEUE_KIT_RELEASE_TAGS").map_err(Fault::refused)?;
    let file = if a.file.is_empty() { queue::knob_scalar("QUEUE_KIT_QUEUE_FILE").map_err(Fault::refused)? } else { a.file.clone() };
    exit::read_configured(&file, "queue file")?;
    if !crate::proc::on_path(&programs::GIT) {
        return Err(Fault::tool("git is not on PATH, so no landing can be read"));
    }
    let dir = match std::path::Path::new(&file).parent().map(|p| p.to_string_lossy().into_owned()) {
        Some(d) if !d.is_empty() => d,
        _ => ".".to_string(),
    };
    let outside = || Fault::refused(format!("{} is not inside a git work tree, so no landing can be read", file));
    crate::walk::toplevel_in_opt(&dir).map_err(Fault::tool)?.ok_or_else(outside)?;
    let top = crate::walk::toplevel_opt().map_err(Fault::tool)?.ok_or_else(outside)?;
    let shallow = git(&top, &["rev-parse", "--is-shallow-repository"])?.trim() == "true";
    let past = || {
        Fault::tool(format!(
            "{}'s landing lies past this shallow clone's boundary — run git fetch --unshallow and ask again",
            a.slug
        ))
    };
    let rows = match queue::transitions(&file, &a.slug, &sec) {
        Err(e) if shallow && e.kind == exit::Kind::Refused => return Err(past()),
        other => other?,
    };
    if shallow && rows.is_empty() {
        return Err(past());
    }
    let Some(landing) = landing(&rows, &sec) else {
        return Ok((State::Unlanded, None));
    };
    if shallow && landing.prior.is_none() && boundary(&top)?.contains(&landing.commit) {
        return Err(past());
    }
    let mut tag_args = vec!["tag", "--list", "--sort=v:refname", "--contains", &landing.commit, "--"];
    tag_args.extend(globs.iter().map(String::as_str));
    let landed = landing.commit.clone();
    if let Some(tag) = git(&top, &tag_args)?.lines().find(|l| !l.is_empty()) {
        return Ok((State::Shipped { landed, tag: tag.to_string() }, None));
    }
    let mut any_args = vec!["tag", "--list", "--"];
    any_args.extend(globs.iter().map(String::as_str));
    let note = git(&top, &any_args)?
        .trim()
        .is_empty()
        .then(|| format!("note: no tag matches {}; fetch tags to judge shipment", globs.join(" ")));
    Ok((State::Unshipped { landed }, note))
}

// spec: queue-kit/SPEC.md §The queue-shipped arm — the newest move into the done section, unless a
// later move into a task section withdrew it; a move to `(absent)` withdraws nothing
fn landing<'a>(rows: &'a [queue::Transition], sec: &queue::Sections) -> Option<&'a queue::Transition> {
    for t in rows.iter().rev() {
        if sec.task_sections().contains(&t.to.as_str()) {
            return None;
        }
        if t.to == sec.done {
            return Some(t);
        }
    }
    None
}

// spec: queue-kit/SPEC.md §The queue-shipped arm — the commits the repository's shallow file lists
fn boundary(top: &str) -> Result<Vec<String>, Fault> {
    let rel = git(top, &["rev-parse", "--git-path", "shallow"])?;
    let p = std::path::Path::new(top).join(rel.trim());
    match std::fs::read_to_string(&p) {
        Ok(t) => Ok(t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(Fault::input(format!("cannot read the shallow file {}: {}", p.display(), e))),
    }
}

fn short(sha: &str) -> String {
    sha.chars().take(8).collect()
}

fn line(slug: &str, state: &State) -> String {
    match state {
        State::Unlanded => format!("{} unlanded\n", slug),
        State::Unshipped { landed } => format!("{} unshipped {}\n", slug, short(landed)),
        State::Shipped { landed, tag } => format!("{} shipped-in {} {}\n", slug, tag, short(landed)),
    }
}

fn document(slug: &str, state: &State) -> String {
    let (word, landed, tag) = match state {
        State::Unlanded => ("unlanded", Value::Null, Value::Null),
        State::Unshipped { landed } => ("unshipped", json!(landed), Value::Null),
        State::Shipped { landed, tag } => ("shipped", json!(landed), json!(tag)),
    };
    let doc = json!({"contract": CONTRACT, "landed": landed, "slug": slug, "state": word, "tag": tag});
    format!("{}\n", doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    // spec: gate-sdk/SPEC.md §The non-gate arm — `--help` is the member's shape refusal carrying the usage
    #[test]
    fn help_and_a_missing_slug_are_refusals_carrying_the_usage() {
        let _knobs = crate::knobenv::lock();
        for argv in [vec!["--help".to_string()], vec![], vec!["a".into(), "b".into(), "c".into()]] {
            let err = emit(&argv).expect_err("a usage error must refuse");
            assert_eq!(err.kind, exit::Kind::Usage);
            assert!(err.contains(USAGE), "{}", err);
            assert_eq!(err.stdout, None);
        }
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — under `--json` a refusal prints the error document
    #[test]
    fn a_usage_error_under_json_prints_the_error_document() {
        let _knobs = crate::knobenv::lock();
        let err = emit(&["--json".to_string()]).expect_err("a missing slug must refuse");
        assert_eq!(err.stdout.as_deref(), Some("{\"contract\":\"1.0.0\",\"error\":\"usage\"}"));
    }

    // spec: queue-kit/SPEC.md §The queue-shipped arm — one line per state, the landing shortened
    #[test]
    fn the_person_line_names_the_state_and_the_short_landing() {
        assert_eq!(line("s", &State::Unlanded), "s unlanded\n");
        assert_eq!(line("s", &State::Unshipped { landed: SHA.into() }), "s unshipped 01234567\n");
        assert_eq!(
            line("s", &State::Shipped { landed: SHA.into(), tag: "v1.2.0".into() }),
            "s shipped-in v1.2.0 01234567\n"
        );
    }

    // spec: queue-kit/SPEC.md §The queue-shipped arm — the goldens: one document per state and the
    // error document, keys sorted and no insignificant whitespace
    #[test]
    fn the_json_goldens_hold_byte_for_byte() {
        assert_eq!(
            document("s", &State::Unlanded),
            "{\"contract\":\"1.0.0\",\"landed\":null,\"slug\":\"s\",\"state\":\"unlanded\",\"tag\":null}\n"
        );
        assert_eq!(
            document("s", &State::Unshipped { landed: SHA.into() }),
            format!("{{\"contract\":\"1.0.0\",\"landed\":\"{}\",\"slug\":\"s\",\"state\":\"unshipped\",\"tag\":null}}\n", SHA)
        );
        assert_eq!(
            document("s", &State::Shipped { landed: SHA.into(), tag: "v1.2.0".into() }),
            format!("{{\"contract\":\"1.0.0\",\"landed\":\"{}\",\"slug\":\"s\",\"state\":\"shipped\",\"tag\":\"v1.2.0\"}}\n", SHA)
        );
        assert_eq!(exit::error_document(CONTRACT, exit::Kind::Input), "{\"contract\":\"1.0.0\",\"error\":\"input\"}\n");
    }

    // spec: queue-kit/SPEC.md §The queue-shipped arm — the newest move into done lands, a later move
    // into a task section withdraws it, and the close's clearing withdraws nothing
    #[test]
    fn the_landing_is_the_newest_done_move_not_withdrawn() {
        let sec = queue::Sections {
            active: vec!["New Features".into()],
            deferred: "Deferred".into(),
            icebox: String::new(),
            done: "Done".into(),
        };
        let row = |c: &str, from: &str, to: &str| queue::Transition {
            commit: c.into(),
            date: "2026-01-01".into(),
            subject: String::new(),
            from: from.into(),
            to: to.into(),
            prior: Some("p".into()),
        };
        let filed = row("a", "(absent)", "New Features");
        let done = row("b", "New Features", "Done");
        let cleared = row("c", "Done", "(absent)");
        let back = row("d", "Done", "New Features");
        let again = row("e", "New Features", "Done");
        let commit = |rows: &[queue::Transition]| landing(rows, &sec).map(|t| t.commit.clone());
        assert_eq!(commit(std::slice::from_ref(&filed)), None);
        assert_eq!(commit(&[filed.clone(), done.clone()]), Some("b".into()));
        assert_eq!(commit(&[filed.clone(), done.clone(), cleared.clone()]), Some("b".into()));
        assert_eq!(commit(&[filed.clone(), done.clone(), back.clone()]), None);
        assert_eq!(commit(&[filed, done, back, again, cleared]), Some("e".into()));
    }
}
