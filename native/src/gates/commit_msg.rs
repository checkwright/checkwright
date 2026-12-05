// spec: gate-sdk/SPEC.md §check-commit-msg — the commit message matches no banned pattern, the
// leak guard for the message surface the pre-commit hook never sees
use crate::deny_terms::{self, Rule};
use crate::exit::{self, Fault};
use crate::fresh;
use crate::proc;
use crate::programs;
use crate::walk;
use std::path::Path;

// spec: gate-sdk/SPEC.md §check-commit-msg — one helper both commit-msg-tier gates print, so the
// remedy cannot drift apart between two refusals that fire at the same moment
pub(super) const REISSUE_REMEDY: [&str; 3] = [
    "  next: re-issue `git commit` — NOT `git commit --amend`. This hook refuses",
    "        before your commit object exists, so an amend rewrites the commit",
    "        already at HEAD, which under a shared index may be another session's.",
];

pub(super) fn print_reissue_remedy() {
    for line in REISSUE_REMEDY {
        println!("{}", line);
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the range mode's remedy, shared as the re-issue one
// is: a judged commit already exists, so the repair is a rewrite
pub(super) const REWRITE_REMEDY: [&str; 2] = [
    "  next: reword each named commit before it is pushed (`git rebase -i <base>`); for a",
    "        commit already pushed, follow the repository's own history-rewrite process.",
];

pub(super) fn print_rewrite_remedy() {
    for line in REWRITE_REMEDY {
        println!("{}", line);
    }
}

pub(super) const RANGE_FLAG: &str = "--range";

// spec: gate-sdk/SPEC.md §check-commit-msg — one commit of a range: the abbreviated name its
// records carry and its stored message
pub(super) struct Commit {
    pub short: String,
    pub message: String,
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the range value, refused where absent or where git
// would read it as an option
pub(super) fn range_value<'a>(gate: &str, args: &'a [String]) -> Result<&'a str, i32> {
    match args.first() {
        None => {
            eprintln!("{}: {} needs a revision range", gate, RANGE_FLAG);
            Err(exit::REFUSED)
        }
        Some(v) if v.starts_with('-') => {
            eprintln!("{}: {} value opens '-', which git would read as an option: {}", gate, RANGE_FLAG, v);
            Err(exit::REFUSED)
        }
        Some(v) => Ok(v),
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — every commit `git rev-list --reverse` lists for the
// range, oldest first, each with its stored message: one spawn, NUL-fenced fields, since a
// message cannot hold a NUL
pub(super) fn read_range(gate: &str, label: &str, range: &str) -> Result<Vec<Commit>, i32> {
    let done = proc::run(
        &programs::GIT,
        &["rev-list", "--reverse", "--format=%x00%h%x00%B%x00", range, "--"],
    )
    .map_err(|e| {
        eprintln!("{}: {}", gate, e);
        eprintln!("{}: {}", label, fresh::fail_closed("git", Some(exit::INPUT)));
        exit::INPUT
    })?;
    let Some(out) = done.stdout() else {
        eprintln!(
            "{}: git cannot resolve the range {} ({})",
            gate,
            range,
            done.failure_report().unwrap_or_default()
        );
        return Err(exit::REFUSED);
    };
    let text = String::from_utf8_lossy(out);
    let fields: Vec<&str> = text.split('\0').collect();
    Ok(fields
        .get(1..)
        .unwrap_or(&[])
        .chunks(3)
        .filter(|c| c.len() >= 2)
        .map(|c| Commit { short: c[0].to_string(), message: c[1].to_string() })
        .collect())
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the pattern set either mode judges by: positional
// files win, else the knobs' resolution, each read under §The deny-term list's grammar with its
// ids and attributes; `Err` carries the exit its diagnostic already printed
fn load_patterns(positional: &[String]) -> Result<Vec<Rule>, i32> {
    let files: Vec<String> = if !positional.is_empty() {
        positional.to_vec()
    } else {
        match resolve_files() {
            Ok(f) => f,
            Err(e) => {
                eprintln!("{}", e.message);
                eprintln!("COMMIT-MSG: {}", fresh::fail_closed("pattern-files", Some(e.status())));
                return Err(e.status());
            }
        }
    };

    let mut attrs = deny_terms::Attrs::new();
    let mut patterns = Vec::new();
    for f in &files {
        let Ok(bytes) = std::fs::read(f) else {
            eprintln!("COMMIT-MSG: {}", fresh::fail_closed("grep-patterns", Some(exit::INPUT)));
            return Err(exit::INPUT);
        };
        match deny_terms::parse_with(&String::from_utf8_lossy(&bytes), &deny_terms::PATTERNS, &mut attrs) {
            Ok(p) => patterns.extend(p),
            Err(bad) => {
                eprintln!("check-commit-msg: {}", deny_terms::described(f, bad, &deny_terms::PATTERNS));
                return Err(exit::REFUSED);
            }
        }
    }

    let mut compiled: Vec<Rule> = Vec::new();
    for (p, id) in patterns {
        match Rule::compile(&p, id, &attrs) {
            Ok(r) => compiled.push(r),
            Err(e) => {
                eprintln!("check-commit-msg: {}: {}", p, e);
                eprintln!("COMMIT-MSG: {}", fresh::fail_closed("grep", Some(exit::REFUSED)));
                return Err(exit::REFUSED);
            }
        }
    }
    Ok(compiled)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — whether a message line hits a pattern: an id scoped to
// paths judges no message, and an excused span is no hit
fn message_hit(rule: &Rule, line: &str) -> bool {
    rule.reaches(None) && rule.hits(line)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — a range record: the commit, the line and the 1-based
// position of the first pattern with an unexcused span, never the line's text
fn range_hits(commits: &[Commit], compiled: &[Rule]) -> Vec<String> {
    let mut hits = Vec::new();
    for c in commits {
        for (i, line) in fresh::file_lines(&c.message).iter().enumerate() {
            if let Some(p) = compiled.iter().position(|r| message_hit(r, line)) {
                hits.push(format!("{}:{}: pattern {}", c.short, i + 1, p + 1));
            }
        }
    }
    hits
}

pub(crate) const RECORDS_KNOB: &str = "GATE_SDK_COMMIT_MSG_RECORDS";

// spec: gate-sdk/SPEC.md §check-commit-msg — the records a no-argument run judges: `None` while
// the knob is empty, else the file as named and its records, each cut to the range mode's
// abbreviated name; `Err` carries the exit its diagnostic already printed
pub(super) fn read_records(gate: &str, label: &str) -> Result<Option<(String, Vec<Commit>)>, i32> {
    let named = walk::knob_scalar(RECORDS_KNOB).map_err(|e| {
        eprintln!("{}: {}", gate, e);
        exit::REFUSED
    })?;
    let named = named.trim();
    if named.is_empty() {
        return Ok(None);
    }
    let path = if walk::host_absolute(named) {
        std::path::PathBuf::from(named)
    } else {
        match walk::toplevel_opt() {
            Ok(Some(top)) => Path::new(&top).join(named),
            Ok(None) => std::path::PathBuf::from(named),
            Err(e) => {
                eprintln!("{}: {}", gate, e);
                eprintln!("{}: {}", label, fresh::fail_closed("git", Some(exit::INPUT)));
                return Err(exit::INPUT);
            }
        }
    };
    if !path.is_file() {
        eprintln!("{}: {} names a records file that is not there: {}", gate, RECORDS_KNOB, named);
        return Err(exit::REFUSED);
    }
    let bytes = std::fs::read(&path).map_err(|e| {
        eprintln!(
            "{}: cannot read the records file {} ({}) — the check could not run; treating as failure (not clean)",
            gate, named, e
        );
        exit::INPUT
    })?;
    let text = String::from_utf8_lossy(&bytes);
    match parse_records(&text) {
        Ok(records) => Ok(Some((named.to_string(), records))),
        Err(n) => {
            eprintln!(
                "{}: {}: record {} does not open with a sha of 4 to 64 lowercase hex digits and a line feed",
                gate, named, n
            );
            Err(exit::REFUSED)
        }
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — `git log -z --format=%H%n%B`'s bytes: NUL-separated
// records of a sha, a line feed and the message, a trailing NUL or line feed allowed; `Err` is the
// 1-based ordinal of the first record whose sha is malformed
fn parse_records(text: &str) -> Result<Vec<Commit>, usize> {
    let mut pieces: Vec<&str> = text.split('\0').collect();
    if pieces.last().is_some_and(|p| p.is_empty() || *p == "\n") {
        pieces.pop();
    }
    let mut out = Vec::new();
    for (i, piece) in pieces.iter().enumerate() {
        let Some((sha, message)) = piece.split_once('\n') else { return Err(i + 1) };
        let shaped = (4..=64).contains(&sha.len()) && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if !shaped {
            return Err(i + 1);
        }
        out.push(Commit { short: sha[..sha.len().min(7)].to_string(), message: message.to_string() });
    }
    Ok(out)
}

fn run_range(args: &[String]) -> i32 {
    let range = match range_value("check-commit-msg", args) {
        Ok(r) => r,
        Err(code) => return code,
    };
    let compiled = match load_patterns(&args[1..]) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let commits = match read_range("check-commit-msg", "COMMIT-MSG", range) {
        Ok(c) => c,
        Err(code) => return code,
    };
    if commits.is_empty() {
        println!("COMMIT-MSG: clean (not applicable: 0 commits in {})", range);
        return 0;
    }
    judge_commits(&commits, range, &compiled)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the no-argument run under the records knob, each
// record judged as the range mode judges a commit
fn run_records(file: &str, commits: &[Commit]) -> i32 {
    if commits.is_empty() {
        println!("COMMIT-MSG: clean (not applicable: 0 records in {})", file);
        return 0;
    }
    let compiled = match load_patterns(&[]) {
        Ok(c) => c,
        Err(code) => return code,
    };
    judge_commits(commits, file, &compiled)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the range mode's judgment of a commit list, which
// `source` names in its lines
fn judge_commits(commits: &[Commit], source: &str, compiled: &[Rule]) -> i32 {
    if compiled.is_empty() {
        println!(
            "COMMIT-MSG: clean (not applicable: 0 banned pattern(s) configured; {} commit message(s) unchecked)",
            commits.len()
        );
        return 0;
    }
    let hits = range_hits(commits, compiled);
    if !hits.is_empty() {
        println!("check-commit-msg: a commit message in {} matches a banned pattern (leaked local/private term):", source);
        for h in &hits {
            println!("{}", h);
        }
        println!("  help: rewrite the message to remove the leaked term; the pattern set is");
        println!("        GATE_SDK_MSG_PATTERN_FILES (+ the local list), in that order.");
        print_rewrite_remedy();
        return 1;
    }
    println!(
        "COMMIT-MSG: clean ({} commit message(s) in {} match none of {} banned pattern(s))",
        commits.len(),
        source,
        compiled.len()
    );
    0
}

// spec: gate-sdk/SPEC.md §check-commit-msg — `gate_msg_pattern_files` with no positional: every
// required file must exist and be readable, and each local one joins where it does; a missing one
// is a refusal and an unreadable one an input error, as `lib/gate.sh` splits them
pub(crate) fn resolve_files() -> Result<Vec<String>, Fault> {
    let required = walk::knob_words("GATE_SDK_MSG_PATTERN_FILES").map_err(Fault::refused)?;
    let local = walk::knob_words("GATE_SDK_MSG_PATTERN_FILES_LOCAL").map_err(Fault::refused)?;
    let mut out: Vec<String> = Vec::new();
    for f in required {
        required_readable(&f)?;
        out.push(f);
    }
    for f in local {
        if Path::new(&f).is_file() && std::fs::File::open(&f).is_ok() {
            out.push(f);
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — a required pattern file under §Output contract's
// configured-file split: absent, a directory included, is a refusal; unreached or unopenable is input
fn required_readable(f: &str) -> Result<(), Fault> {
    let unread = || Fault::input(format!("gate_msg_pattern_files: pattern file not readable: {}", f));
    match exit::lookup(Path::new(f)) {
        exit::Lookup::Absent => {
            Err(Fault::refused(format!("gate_msg_pattern_files: required tracked pattern file missing: {}", f)))
        }
        exit::Lookup::Unreached(_) => Err(unread()),
        exit::Lookup::File => std::fs::File::open(f).map(drop).map_err(|_| unread()),
    }
}

// spec: gate-sdk/SPEC.md §check-commit-msg — the live lines of every resolved file, in order; `None`
// is a file that could not be read, which each reader refuses in its own voice
pub(crate) fn live_patterns(files: &[String]) -> Option<Vec<String>> {
    let mut patterns: Vec<String> = Vec::new();
    for f in files {
        let text = String::from_utf8_lossy(&std::fs::read(f).ok()?).into_owned();
        patterns.extend(
            fresh::file_lines(&text)
                .into_iter()
                .filter(|l| fresh::live_line(l))
                .map(String::from),
        );
    }
    Some(patterns)
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(String::as_str) == Some(RANGE_FLAG) {
        return run_range(&args[1..]);
    }
    // spec: gate-sdk/SPEC.md §check-commit-msg — no-arg is a clean skip unless the records knob
    // names a file: the message is not a whole-tree surface, and the history scan is the range mode's
    let Some(msg) = args.first() else {
        match read_records("check-commit-msg", "COMMIT-MSG") {
            Ok(Some((file, commits))) => return run_records(&file, &commits),
            Ok(None) => {}
            Err(code) => return code,
        }
        println!("COMMIT-MSG: clean (not applicable: no message file argument — the commit-msg hook surface is not a whole-tree target; skipped)");
        return 0;
    };
    if !Path::new(msg).is_file() {
        eprintln!("check-commit-msg: message file not found: {}", msg);
        return exit::REFUSED;
    }

    let compiled = match load_patterns(&args[1..]) {
        Ok(c) => c,
        Err(code) => return code,
    };
    if compiled.is_empty() {
        println!("COMMIT-MSG: clean (not applicable: 0 banned pattern(s) configured; message unchecked)");
        return 0;
    }

    let Ok(bytes) = std::fs::read(msg) else {
        eprintln!("COMMIT-MSG: {}", fresh::fail_closed("grep", Some(exit::INPUT)));
        return exit::INPUT;
    };
    let text = String::from_utf8_lossy(&bytes).into_owned();
    // spec: gate-sdk/SPEC.md §check-commit-msg — `grep -EnHf`: one record per *matching line*,
    // filename-prefixed and line-numbered, however many patterns that line matches
    let hits: Vec<String> = fresh::file_lines(&text)
        .iter()
        .enumerate()
        .filter(|(_, line)| compiled.iter().any(|r| message_hit(r, line)))
        .map(|(i, line)| format!("{}:{}:{}", msg, i + 1, line))
        .collect();

    if !hits.is_empty() {
        println!("check-commit-msg: commit message matches a banned pattern (leaked local/private term):");
        for h in &hits {
            println!("{}", h);
        }
        println!("  help: rewrite the message to remove the leaked term; the pattern set is");
        println!("        GATE_SDK_MSG_PATTERN_FILES (+ the local list).");
        print_reissue_remedy();
        return 1;
    }

    println!(
        "COMMIT-MSG: clean (message matches none of {} banned pattern(s))",
        compiled.len()
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §check-commit-msg — a required pattern file is the configured-file
    // split's: a directory is absent at 2, a file behind an unsearchable directory unreached at 3
    #[test]
    fn a_required_directory_is_refused_at_2_and_an_unreached_file_is_input_at_3() {
        let d = std::env::temp_dir().join(format!("checkwright-pattern-dir.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sealed")).expect("scratch");
        std::fs::write(d.join("sealed/p.list"), "x\n").expect("pattern file");
        std::fs::write(d.join("plain.list"), "x\n").expect("pattern file");
        let at = |rel: &str| d.join(rel).display().to_string();
        assert_eq!(required_readable(&at("sealed")).unwrap_err().status(), exit::REFUSED);
        assert_eq!(required_readable(&at("absent.list")).unwrap_err().status(), exit::REFUSED);
        assert_eq!(required_readable(&at("plain.list/under")).unwrap_err().status(), exit::REFUSED);
        assert!(required_readable(&at("plain.list")).is_ok());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(d.join("sealed"), std::fs::Permissions::from_mode(0o000)).expect("seal");
            let blind = std::fs::metadata(d.join("sealed/p.list")).is_err();
            let rc = required_readable(&at("sealed/p.list"));
            std::fs::set_permissions(d.join("sealed"), std::fs::Permissions::from_mode(0o755)).expect("unseal");
            if blind {
                assert_eq!(rc.unwrap_err().status(), exit::INPUT);
            } else {
                eprintln!("skipped: this account reads past a directory's permissions, so no file is unreached");
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — the remedy names re-issuing and refuses the
    // amend, which is the reflex a message-shaped refusal invites
    #[test]
    fn the_shared_remedy_names_re_issue_and_names_amend_only_to_refuse_it() {
        let text = REISSUE_REMEDY.join("\n");
        assert!(text.contains("re-issue `git commit`"));
        assert!(text.contains("NOT `git commit --amend`"));
        assert!(!text.contains("run `git commit --amend`"));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — a range record names the commit, the line and the
    // first matching pattern's position, and never carries the matched text
    #[test]
    fn a_range_record_names_commit_line_and_pattern_position_never_the_text() {
        let none = deny_terms::Attrs::new();
        let compiled = vec![Rule::compile("alpha", None, &none).unwrap(), Rule::compile("secret-[0-9]+", None, &none).unwrap()];
        let commits = vec![
            Commit { short: "abc1234".into(), message: "feat: clean\n\nbody\n".into() },
            Commit { short: "def5678".into(), message: "fix: x\n\nleaks secret-42 here\nalpha secret-7\n".into() },
        ];
        let hits = range_hits(&commits, &compiled);
        assert_eq!(hits, vec!["def5678:3: pattern 2", "def5678:4: pattern 1"]);
        assert!(hits.iter().all(|h| !h.contains("secret")));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — an excused span is no hit while an unexcused one
    // beside it still is, and an id scoped to paths judges no message
    #[test]
    fn an_exception_excuses_a_whole_span_and_a_scoped_id_skips_the_message() {
        let mut attrs = deny_terms::Attrs::new();
        let text = "# rule: USER
# rule-except: user-0
# rule-except: user-[a-z]
user-[a-z0-9]+
# rule: DOC
# rule-scope: *.md
secret
";
        let parsed = deny_terms::parse_with(text, &deny_terms::PATTERNS, &mut attrs).unwrap();
        let compiled: Vec<Rule> = parsed.into_iter().map(|(p, id)| Rule::compile(&p, id, &attrs).unwrap()).collect();
        let commits = vec![Commit {
            short: "abc1234".into(),
            message: "fix: a

user-0 and user-x
user-0 beside user-77
secret here
user-01
".into(),
        }];
        assert_eq!(range_hits(&commits, &compiled), vec!["abc1234:4: pattern 1", "abc1234:6: pattern 1"]);
        assert!(compiled[1].reaches(Some("docs/a.md")) && !compiled[1].reaches(Some("a.txt")));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — the range value is refused where absent or where
    // it opens '-', so git never reads it as an option
    #[test]
    fn the_range_value_refuses_absence_and_a_leading_dash() {
        assert_eq!(range_value("g", &[]), Err(exit::REFUSED));
        assert_eq!(range_value("g", &["-x".to_string()]), Err(exit::REFUSED));
        assert_eq!(range_value("g", &["a..b".to_string()]), Ok("a..b"));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — the records file is `git log -z --format=%H%n%B`'s
    // bytes, each sha cut to seven digits, and a malformed sha is refused by its ordinal
    #[test]
    fn records_parse_as_git_log_writes_them() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let recs = parse_records(&format!("{}\nfix: a\n\nbody\n\0abcd\nfeat: b\n\0", sha)).unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!((recs[0].short.as_str(), recs[0].message.as_str()), ("0123456", "fix: a\n\nbody\n"));
        assert_eq!(recs[1].short, "abcd");
        assert_eq!(parse_records("").unwrap().len(), 0);
        assert_eq!(parse_records("abcd\nx\n\0\n").unwrap().len(), 1);
        assert_eq!(parse_records("abcd\nx\0ABCD\ny").err(), Some(2));
        assert_eq!(parse_records("abc\nx").err(), Some(1));
        assert_eq!(parse_records("abcd").err(), Some(1));
    }

    // spec: gate-sdk/SPEC.md §The POSIX ERE matcher — the live pattern shapes this gate ships
    // with, compiled and matched through the crate's own engine rather than through grep.
    // spec: gate-sdk/SPEC.md §check-commit-msg — read the shipped template rather than compile a
    // copy, so a template edit is what this test exercises and the two cannot drift apart
    #[test]
    fn the_shipped_pattern_shapes_compile_and_select_the_right_lines() {
        let tpl = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk/templates/msg-patterns.list");
        let text = std::fs::read_to_string(&tpl)
            .unwrap_or_else(|e| panic!("cannot read {}: {}", tpl.display(), e));
        let res: Vec<crate::ere::Ere> = text
            .lines()
            .filter(|l| fresh::live_line(l))
            .map(|p| crate::ere::Ere::compile(p).expect("a shipped pattern failed to compile"))
            .collect();
        let hit = |s: &str| res.iter().any(|r| r.is_match(s));
        // spec: gate-sdk/SPEC.md §check-tree-terms — the leaking shape is composed rather than
        // spelled: this module is tracked, and the same pattern set scans the tracked tree
        assert!(hit(&format!("see /{}/someone/x for the log", "home")));
        assert!(hit("Session-Id: 3f2504e0-4f89-41d3-9a0c-0305e82c3301"));
        // spec: gate-sdk/SPEC.md §check-commit-msg — the value is bounded by the token, not by a
        // count: a URL-valued trailer hits and a prose lead-in quoting a UUID after a space does not
        assert!(hit("Link: https://example.com/session/3f2504e0-4f89-41d3-9a0c-0305e82c3301"));
        assert!(!hit("Note: the harness prints a session id such as 3f2504e0-4f89-41d3-9a0c-0305e82c3301"));
        // spec: gate-sdk/SPEC.md §check-commit-msg — the account-identification class matches a
        // handle-shaped token either side of a singular or plural noun, never a role, CLI name
        // or punctuation-only token
        let noun = ["account", "login"];
        assert!(hit(&format!("the active forge {} was `acct-0`", noun[0])));
        assert!(hit(&format!("the `acct-1` {} was the other one", noun[1])));
        assert!(hit(&format!("the {}s were `acct-0` and `acct-1`", noun[0])));
        assert!(hit(&format!("two {}s: `acct-0`, `acct-1`", noun[1])));
        assert!(!hit("the account carrying `workflow` scope pushed the tag"));
        assert!(!hit("the guard handles a `..` traversal"));
        assert!(!hit("the wrapper handles `gh` before the push"));
        assert!(!hit("check the login with `gh` before pushing the tag"));
        assert!(!hit("the `usage-verdict` login-window reroute is the case"));
        assert!(!hit("Co-Authored-By: A Contributor <noreply@example.com>"));
        assert!(!hit("tighten the resize path"));
        assert!(!hit("  3f2504e0-4f89-41d3-9a0c-0305e82c3301"));
    }
}
