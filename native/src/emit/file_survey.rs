// spec: lifecycle-kit/SPEC.md §The survey record — the capture affordance: one appended block per
// survey, the grammar stamped by the producer rather than by its author.
// spec: gate-sdk/SPEC.md §The non-gate arm — a table member and not a hardcoded flag, because the
// arm reads two consumer knobs, which a hardcoded flag would hide from the knob-file derivation.
use crate::exit::Fault;
use crate::gates::survey_record::{self, Corpus};
use crate::programs;
use crate::stages;
use crate::walk;

pub const KNOBS: &[&str] = &["LIFECYCLE_KIT_SURVEY_RECORD_FILE", "LIFECYCLE_KIT_STATE_FILE"];

pub const USAGE: &str = "usage: --emit file-survey [--] \"<question>\" \"<corpus>\" \"<oracle>\" \"<inferred>\" \"<finding>\"\n  appends one dated block to the survey record; \"--\" files a field beginning with \"-\"";

// spec: lifecycle-kit/SPEC.md §The survey record — the never-named stage the queue header already
// uses, stamped when the cursor is absent.
const NO_CURSOR: &str = "—";

// spec: lifecycle-kit/SPEC.md §The survey record — the contract header seeded on a fresh
// consumer's first filing, byte-identical to the line the boundary truncation reduces back to.
const CONTRACT_HEADER: &str = "# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.\n";

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the shape half of that contract outlives the
// member's port: free-text positionals validate shape, not only arity, and the scan covers every
// positional because five slots make arity no protection at all.
pub fn positionals<'a>(args: &'a [String], what: &str) -> Result<&'a [String], String> {
    if args.first().map(String::as_str) == Some("--") {
        return Ok(&args[1..]);
    }
    match args.iter().find(|a| a.starts_with('-')) {
        Some(bad) => Err(format!(
            "unrecognized option: {} — a {} beginning with \"-\" is passed after a \"--\" separator",
            bad, what
        )),
        None => Ok(args),
    }
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — a capture arm's record is read by the line, so a
// field holding a line break is refused before anything is written
pub(super) fn single_line(fields: &[String], usage: &str) -> Result<(), Fault> {
    match fields.iter().find_map(|f| f.split_once(['\n', '\r'])) {
        Some((before, _)) => Err(Fault::usage(format!(
            "a field holds a line break after '{}', and the record is read by the line — nothing was filed; re-issue it on one line\n{}",
            before, usage
        ))),
        None => Ok(()),
    }
}

// spec: lifecycle-kit/SPEC.md §The survey record — the repo-root anchor moves with the tool: a
// relative record path names the same file from any subdirectory, falling back to the working
// directory outside a repository.
// comment-tier-exempt: the configured spelling rides back beside the resolved path because the
// refusals print it, and an absolute path no knob carries is not what a reader can act on
pub fn anchored_fault(knob: &str) -> Result<(String, String), Fault> {
    let configured = walk::knob_scalar(knob).map_err(Fault::refused)?;
    Ok((anchor(&configured)?, configured))
}

// spec: gate-sdk/SPEC.md §The workflow directory — a capture knob's path: the main checkout's from a
// linked worktree, else anchored as a tracked record path is
pub fn anchored_capture(knob: &str) -> Result<(String, String), String> {
    anchored_capture_fault(knob).map_err(|f| f.message)
}

pub fn anchored_capture_fault(knob: &str) -> Result<(String, String), Fault> {
    let configured = walk::knob_scalar(knob).map_err(Fault::refused)?;
    Ok((anchor(&walk::capture_path(&configured))?, configured))
}

// spec: lifecycle-kit/SPEC.md §The committed gap inbox — the three tracked capture arms refuse in a
// linked worktree rather than route: a line written there reaches the backlog only through a
// commit that worktree makes, which an isolated child never does
pub fn refuse_in_linked_worktree(knob: &str) -> Result<(), Fault> {
    let record = walk::knob_scalar(knob).map_err(Fault::refused)?;
    linked_worktree_refusal(walk::main_checkout_root().as_deref(), &record)
}

fn linked_worktree_refusal(main: Option<&str>, record: &str) -> Result<(), Fault> {
    match main {
        None => Ok(()),
        Some(m) => Err(Fault::refused(format!(
            "this checkout is a linked worktree of `{}`, so a `{}` line written here reaches the \
             backlog only through a commit this worktree makes and merges back. An isolated child \
             hands the finding back to its dispatcher, who files it from the main checkout. A \
             session that commits from this worktree appends the line by hand in the record's \
             grammar.",
            m, record
        ))),
    }
}

fn anchor(p: &str) -> Result<String, Fault> {
    let root = match walk::toplevel_opt().map_err(Fault::tool)? {
        Some(t) => t,
        None => walk::cwd().map_err(Fault::tool)?,
    };
    Ok(walk::abs_against(&root, p))
}

// spec: lifecycle-kit/SPEC.md §The survey record — `rev` is machine-stamped because it is the field
// the whole re-use protocol turns on and the one an author gets wrong; a tree with no HEAD cannot
// ground a witness, so it is a refusal rather than a blank field.
fn head_rev() -> Result<String, Fault> {
    let refusal = || {
        Fault::refused(
            "no HEAD commit to stamp as the survey rev — the witness would have nothing to diff \
             against; commit first.",
        )
    };
    let out = crate::proc::run(&programs::GIT, &["rev-parse", "HEAD"]).map_err(Fault::tool)?;
    let rev = match out.stdout() {
        Some(o) => String::from_utf8_lossy(o).trim().to_string(),
        None => return Err(refusal()),
    };
    if rev.len() != 40 || !rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(refusal());
    }
    Ok(rev)
}

// spec: lifecycle-kit/SPEC.md §The survey record — the stage is derived from the cursor rather than
// asked for, which is why the state-file knob is on this arm's roster and on no other's.
fn stage() -> Result<String, Fault> {
    let (state, _) = anchored_fault("LIFECYCLE_KIT_STATE_FILE")?;
    let s = std::fs::read(state)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let cursor = stages::current_stage(&s);
    Ok(if cursor.is_empty() {
        NO_CURSOR.to_string()
    } else {
        cursor
    })
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let fields = positionals(args, "field").map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    if fields.len() != 5 || fields.iter().any(String::is_empty) {
        return Err(Fault::usage(USAGE));
    }
    single_line(fields, USAGE)?;
    let (question, corpus, oracle, inferred, finding) = (
        &fields[0], &fields[1], &fields[2], &fields[3], &fields[4],
    );
    let shape = survey_record::parse_corpus(corpus).map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    refuse_in_linked_worktree("LIFECYCLE_KIT_SURVEY_RECORD_FILE")?;
    let rev = head_rev()?;
    if let Corpus::Pathspecs(pathspecs) = &shape {
        let missed = survey_record::unmatched(None, &rev, pathspecs)
            .map_err(|e| Fault::tool(format!("{} — nothing was filed\n{}", e, USAGE)))?;
        if !missed.is_empty() {
            return Err(Fault::refused(format!(
                "corpus pathspec(s) matching no path tracked at HEAD: {} — scoping prose belongs in the finding, and a survey over no tree corpus takes the corpus none\n{}",
                missed.iter().map(|p| format!("'{}'", p)).collect::<Vec<_>>().join(" "),
                USAGE
            )));
        }
    }
    let stage = stage()?;
    let today = super::kpi::today_iso();
    let (record, spelled) = anchored_fault("LIFECYCLE_KIT_SURVEY_RECORD_FILE")?;
    let path = std::path::Path::new(&record);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if !path.is_file() {
        std::fs::write(path, CONTRACT_HEADER)
            .map_err(|e| Fault::tool(format!("cannot seed {}: {}", spelled, e)))?;
    }
    let block = format!(
        "\n## {} {} — {}\n- corpus: {}\n- oracle: {}\n- rev: {}\n- finding: {}\n- inferred: {}\n",
        today, stage, question, corpus, oracle, rev, finding, inferred
    );
    append(path, &block).map_err(|e| Fault::tool(format!("cannot append to {}: {}", spelled, e)))?;

    // spec: lifecycle-kit/SPEC.md §The survey record — the honest limit and the witness hint, the
    // two advisories written straight to stderr because the arm's returned string is the record's
    // own confirmation and a reader pasting it must not receive either of these inside it.
    if oracle == "none" {
        eprintln!(
            "file-survey: oracle \"none\" — this block is a note, not a re-usable survey: a later \
             stage may read it for orientation and must re-derive before relying on it."
        );
    } else if shape == Corpus::None {
        eprintln!(
            "file-survey: the witness a later stage runs — corpus none, so re-run: {}",
            oracle
        );
    } else {
        eprintln!(
            "file-survey: the witness a later stage runs — git diff --quiet {}..HEAD -- {}, then \
             re-run: {}",
            rev, corpus, oracle
        );
    }
    Ok(format!(
        "file-survey: ## {} {} — {} (rev {})\n",
        today, stage, question, rev
    ))
}

// spec: lifecycle-kit/SPEC.md §The survey record — append-only within the iteration, never edited
// in place, so a filing cannot lose a block a concurrent one landed. Shared with `--emit-file-gap`,
// whose surface carries the same rule as a merge property (§The committed gap inbox).
// spec: lifecycle-kit/SPEC.md §check-gap-inbox-neutrality — a body appended to a file whose last
// line lacks its break starts a line of its own, so a hand truncation cannot fuse it onto the header.
pub(super) fn append(path: &std::path::Path, body: &str) -> std::io::Result<()> {
    use std::io::Write;
    let unterminated = std::fs::read(path)?.last().is_some_and(|b| *b != b'\n');
    let mut f = std::fs::OpenOptions::new().append(true).open(path)?;
    if unterminated {
        f.write_all(b"\n")?;
    }
    f.write_all(body.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — the hazard belongs to the argument rather
    // than to the substrate: a flag captured into a committed surface at exit 0 is the attested
    // failure, and five slots leave arity no protection, so the scan covers every positional.
    #[test]
    fn a_flag_in_any_slot_is_refused_and_a_separator_files_it() {
        for i in 0..5 {
            let mut a = argv(&["q", "c", "o", "i", "f"]);
            a[i] = "--finding".to_string();
            let err = positionals(&a, "field")
                .err()
                .unwrap_or_else(|| panic!("a flag in slot {} was captured", i));
            assert!(err.contains("--finding"), "the refusal named no offender: {}", err);
        }
        let sep = argv(&["--", "-q", "c", "o", "i", "f"]);
        assert_eq!(
            positionals(&sep, "field").expect("the separator did not end option processing"),
            &sep[1..]
        );
    }

    // spec: lifecycle-kit/SPEC.md §The survey record — no slot takes a default, so an omitted
    // argument is arity misuse the arm refuses rather than a silently blank field
    #[test]
    fn four_fields_or_an_empty_one_is_arity_misuse() {
        let _knobs = crate::knobenv::lock();
        assert!(emit(&argv(&["q", "c", "o", "i"])).is_err());
        assert!(emit(&argv(&["q", "c", "o", "", "f"])).is_err());
        assert!(emit(&argv(&[])).is_err());
    }

    // spec: lifecycle-kit/SPEC.md §The committed gap inbox — a linked worktree refuses with the
    // handback steer, and a main checkout (or a bare repository's worktree, which the resolver
    // answers none for) files; the run from a real worktree is gate-tests/capture-linked-worktree.test.sh
    #[test]
    fn a_linked_worktree_refuses_with_the_hand_back_steer() {
        assert_eq!(linked_worktree_refusal(None, ".workflow/gap-inbox.md"), Ok(()));
        let err = linked_worktree_refusal(Some("/r"), ".workflow/gap-inbox.md")
            .expect_err("a linked worktree filed");
        for want in ["linked worktree of `/r`", "`.workflow/gap-inbox.md` line", "hands the finding back to its dispatcher", "appends the line by hand"] {
            assert!(err.contains(want), "the refusal lacks {:?}: {}", want, err);
        }
    }

    // spec: lifecycle-kit/SPEC.md §check-gap-inbox-neutrality — the attested fusion: a header with
    // no trailing break gains one before the body, and a terminated file gains none
    #[test]
    fn an_append_to_an_unterminated_file_starts_its_own_line() {
        let dir = crate::scratch::temp(format!("file-survey-append-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("inbox.md");
        std::fs::write(&p, "# contract: h").unwrap();
        append(&p, "- a\n").unwrap();
        append(&p, "- b\n").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "# contract: h\n- a\n- b\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn ps(a: &[&str]) -> Corpus {
        Corpus::Pathspecs(argv(a))
    }

    // spec: lifecycle-kit/SPEC.md §The survey record — the accepted forms: bare paths, `.`, a quoted
    // glob, a quoted exclude, and `none` alone
    #[test]
    fn the_corpus_grammar_accepts_quoted_pathspecs_and_none_alone() {
        assert_eq!(survey_record::parse_corpus("TASK-QUEUE.md gate-sdk/SPEC.md"), Ok(ps(&["TASK-QUEUE.md", "gate-sdk/SPEC.md"])));
        assert_eq!(survey_record::parse_corpus("."), Ok(ps(&["."])));
        assert_eq!(survey_record::parse_corpus("'*.gate'  ':!docs'"), Ok(ps(&["*.gate", ":!docs"])));
        assert_eq!(survey_record::parse_corpus("'a dir/x y.md'"), Ok(ps(&["a dir/x y.md"])));
        assert_eq!(survey_record::parse_corpus("none"), Ok(Corpus::None));
        assert_eq!(survey_record::parse_corpus("'none'"), Ok(ps(&["none"])));
    }

    // spec: lifecycle-kit/SPEC.md §The survey record — each grammar refusal, and the arm refusing
    // before it reads HEAD or writes anything
    #[test]
    fn the_corpus_grammar_refuses_prose_open_quotes_and_none_beside_a_pathspec() {
        let _knobs = crate::knobenv::lock();
        for bad in [
            "TASK-QUEUE.md (all sections)",
            "*/SPEC.md",
            ":!docs",
            "'open",
            "'a'b",
            "''",
            "none TASK-QUEUE.md",
            "",
        ] {
            assert!(survey_record::parse_corpus(bad).is_err(), "{:?} parsed", bad);
            let err = emit(&argv(&["q", bad, "o", "i", "f"])).expect_err("a bad corpus was filed");
            assert!(err.contains("usage: --emit file-survey"), "no usage on {:?}: {}", bad, err);
        }
    }

    fn git(dir: &str, args: &[&str]) -> String {
        let mut a: Vec<&str> = vec!["-C", dir, "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"];
        a.extend_from_slice(args);
        let out = crate::proc::run(&programs::GIT, &a).expect("git runs");
        String::from_utf8_lossy(out.stdout().unwrap_or_else(|| panic!("git {:?} failed", args))).trim().to_string()
    }

    // spec: lifecycle-kit/SPEC.md §The survey record — every pathspec matches a path at the rev,
    // probed one at a time, so magic and globs resolve and prose words are named back
    #[test]
    fn each_pathspec_must_match_a_path_at_the_rev() {
        let dir = crate::scratch::temp(format!("cw-survey-corpus-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("docs")).unwrap();
        std::fs::create_dir_all(dir.join("kit")).unwrap();
        std::fs::write(dir.join("TASK-QUEUE.md"), "q\n").unwrap();
        std::fs::write(dir.join("docs/page.md"), "d\n").unwrap();
        std::fs::write(dir.join("kit/a.gate"), "g\n").unwrap();
        let d = walk::normalize_abs(&dir.display().to_string());
        git(&d, &["init", "-q"]);
        git(&d, &["add", "."]);
        git(&d, &["commit", "-q", "-m", "seed"]);
        let rev = git(&d, &["rev-parse", "HEAD"]);
        let missed = survey_record::unmatched(
            Some(&d),
            &rev,
            &argv(&["TASK-QUEUE.md", ".", ":!docs", "*.gate", ":(glob)**/*.md", "kit/", "the", "survey"]),
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(missed, Ok(argv(&["the", "survey"])));
    }

    // spec: lifecycle-kit/SPEC.md §The survey record — `-h`/`--help` retires to the front-end, and
    // what replaces it is a refusal rather than a capture: help text is not a survey
    #[test]
    fn a_help_flag_is_a_refusal_rather_than_a_capture() {
        for flag in ["-h", "--help"] {
            assert!(
                positionals(&argv(&[flag]), "field").is_err(),
                "{} was taken as a field",
                flag
            );
        }
    }
}
