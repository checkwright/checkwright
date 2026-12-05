// spec: installer/SPEC.md §The release body — `check-release-body`: the battery half holds the
// publish workflows to both calls, the body half holds a body file to the record reader
use crate::exit::Fault;
use crate::release_body::{self as rb, Reading};
use crate::{fresh, walk};
use std::path::Path;

const KNOB: &str = "GATE_SDK_NATIVE_PUBLISH_WORKFLOW";
const USAGE: &str = "usage: check-release-body [<workflow>...] | check-release-body --body <file>...";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-release-body: {}", e);
            e.status()
        }
    }
}

enum Mode {
    Battery(Vec<String>),
    Body(Vec<String>),
}

fn parse(args: &[String]) -> Result<Mode, Fault> {
    let mut workflows = Vec::new();
    let mut bodies = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--body" {
            let Some(f) = args.get(i + 1) else {
                return Err(Fault::usage(format!("--body takes a file\n{}", USAGE)));
            };
            bodies.push(f.clone());
            i += 2;
            continue;
        }
        if a.starts_with("--") {
            return Err(Fault::usage(format!("unknown argument '{}'\n{}", a, USAGE)));
        }
        workflows.push(a.to_string());
        i += 1;
    }
    match (workflows.is_empty(), bodies.is_empty()) {
        (false, false) => Err(Fault::usage(format!("a workflow is given beside --body\n{}", USAGE))),
        (_, false) => Ok(Mode::Body(bodies)),
        _ => Ok(Mode::Battery(workflows)),
    }
}

// spec: installer/SPEC.md §The release body — only a settled absence exits 2, a path under a
// regular file among them; a path whose presence cannot be read, under an unsearchable directory,
// is present-unreadable at 3
fn read(path: &str, what: &str) -> Result<Vec<u8>, Fault> {
    match Path::new(path).try_exists() {
        Ok(true) => {}
        Ok(false) => return Err(Fault::refused(format!("{} not found: {}", what, path))),
        Err(e) if crate::exit::names_nothing(&e) => {
            return Err(Fault::refused(format!("{} not found: {}: {}", what, path, e)))
        }
        Err(e) => return Err(Fault::input(format!("cannot read {} {}: {}", what, path, e))),
    }
    if !Path::new(path).is_file() {
        return Err(Fault::input(format!("cannot read {} {}: it is not a file", what, path)));
    }
    std::fs::read(path).map_err(|e| Fault::input(format!("cannot read {} {}: {}", what, path, e)))
}

fn invokes(line: &str, first: &str, second: &str) -> bool {
    if line.trim_start().starts_with('#') {
        return false;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    words.windows(2).any(|w| w[0] == first && w[1] == second)
}

fn names_check(line: &str) -> bool {
    !line.trim_start().starts_with('#') && {
        let words: Vec<&str> = line.split_whitespace().collect();
        words.contains(&"check-release-body") && words.contains(&"--body")
    }
}

// spec: installer/SPEC.md §The release body — the battery half, pooled across the workflow set as
// `check-release-assets` pools its wiring
fn battery(given: Vec<String>) -> Result<i32, Fault> {
    let workflows = if given.is_empty() { walk::knob_words(KNOB).map_err(Fault::refused)? } else { given };
    if workflows.is_empty() {
        return Err(Fault::refused(format!("{} names no workflow", KNOB)));
    }
    let (mut emits, mut checks) = (false, false);
    for w in &workflows {
        let text = String::from_utf8_lossy(&read(w, "publish workflow")?).into_owned();
        for l in fresh::file_lines(&text) {
            emits |= invokes(l, "--emit", "release-body");
            checks |= names_check(l);
        }
    }
    let set = workflows.join(" ");
    let mut findings = Vec::new();
    if !emits {
        findings.push(format!("{}: no line invokes --emit release-body, so the Release body is not the record", set));
    }
    if !checks {
        findings.push(format!(
            "{}: no line invokes check-release-body --body, so no record is checked before the Release exists",
            set
        ));
    }
    if !findings.is_empty() {
        println!("check-release-body: the publish workflow does not write and check the record (installer/SPEC.md §The release body):");
        for f in &findings {
            println!("  {}", f);
        }
        println!("  help: in the release job, write the body with '<bin> --emit release-body --tag <tag> --note <file> --note-url <url> --dist <dir>' and check it with '<bin> check-release-body --body <file>' before the Release is created or edited.");
        return Ok(1);
    }
    println!("RELEASE-BODY: clean (the record's emitter and check wired in {})", set);
    Ok(0)
}

// spec: installer/SPEC.md §The release body — the body half: each file read as its own record,
// and no record is a finding, since this repository's producer always writes one
fn bodies(files: Vec<String>) -> Result<i32, Fault> {
    let mut findings = Vec::new();
    let (mut items, mut assets) = (0usize, 0usize);
    for f in &files {
        match rb::read(&read(f, "body file")?) {
            Reading::Record(r) => {
                items += r.items.len();
                assets += r.assets.len();
            }
            Reading::NoRecord => findings.push(format!(
                "{}: carries no record: its first line does not open with the key release-body",
                f
            )),
            Reading::Refused(v) => findings.extend(v.into_iter().map(|(n, m)| format!("{}:{}: {}", f, n, m))),
        }
    }
    if !findings.is_empty() {
        println!("check-release-body: a body is not a record the reader accepts (installer/SPEC.md §The release body):");
        for f in &findings {
            println!("  {}", f);
        }
        println!("  help: write the body with --emit release-body rather than by hand; a record its own reader refuses is never published.");
        return Ok(1);
    }
    println!(
        "RELEASE-BODY: clean ({} record(s) read, {} item(s) and {} asset(s))",
        files.len(),
        items,
        assets
    );
    Ok(0)
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    match parse(args)? {
        Mode::Battery(w) => battery(w),
        Mode::Body(b) => bodies(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let root = crate::proc::temp_base().unwrap().join(format!("check-release-body-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    const EMIT: &str = "          \"$bin\" --emit release-body --tag \"$TAG\" --note n --note-url u --dist dist > \"$body\"\n";
    const CHECK: &str = "          \"$bin\" check-release-body --body \"$body\"\n";

    fn battery_rc(name: &str, files: &[&str]) -> Result<i32, Fault> {
        let d = scratch(name);
        let paths: Vec<String> = files
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let p = d.join(format!("w{}.yml", i));
                fs::write(&p, t).unwrap();
                p.display().to_string()
            })
            .collect();
        let rc = battery(paths);
        let _ = fs::remove_dir_all(&d);
        rc
    }

    #[test]
    fn the_battery_half_pools_the_workflow_set_and_ignores_a_comment() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(battery_rc("both", &[&format!("{}{}", EMIT, CHECK)]).unwrap(), 0);
        assert_eq!(battery_rc("split", &[EMIT, CHECK]).unwrap(), 0);
        assert_eq!(battery_rc("emit-only", &[EMIT]).unwrap(), 1);
        assert_eq!(battery_rc("commented", &[&format!("{}          # {}", EMIT, CHECK.trim_start())]).unwrap(), 1);
        assert_eq!(battery_rc("neither", &["jobs: {}\n"]).unwrap(), 1);
        assert_eq!(battery(s(&["/nonexistent-check-release-body.yml"])).unwrap_err().status(), crate::exit::REFUSED);
    }

    #[test]
    fn the_argv_refusals_exit_2() {
        for args in [&["w.yml", "--body", "b"][..], &["--body"][..], &["--bogus"][..]] {
            assert_eq!(parse(&s(args)).err().map(|e| e.status()), Some(crate::exit::USAGE), "{:?}", args);
        }
        assert!(matches!(parse(&s(&["--body", "a", "--body", "b"])), Ok(Mode::Body(b)) if b.len() == 2));
        assert!(matches!(parse(&[]), Ok(Mode::Battery(w)) if w.is_empty()));
    }

    fn body_rc(name: &str, text: &[u8]) -> i32 {
        let d = scratch(name);
        let p = d.join("body.txt");
        fs::write(&p, text).unwrap();
        let rc = bodies(vec![p.display().to_string()]).unwrap();
        let _ = fs::remove_dir_all(&d);
        rc
    }

    #[test]
    fn the_body_half_reds_no_record_and_reads_crlf_and_refuses_a_schema() {
        let good = format!(
            "release-body: 1\nversion: v1\ncommit: {}\npublished: 2026-01-01T00:00:00Z\n",
            "a".repeat(40)
        );
        assert_eq!(body_rc("good", good.as_bytes()), 0);
        assert_eq!(body_rc("crlf", good.replace('\n', "\r\n").as_bytes()), 0);
        assert_eq!(body_rc("prose", b"Full release note:\n\nhttps://e.test/\n"), 1);
        assert_eq!(body_rc("schema", good.replace("release-body: 1", "release-body: 2").as_bytes()), 1);
        assert_eq!(body_rc("missing", good.replace("version: v1\n", "").as_bytes()), 1);
    }

    #[test]
    fn an_absent_file_exits_2_and_a_present_unreadable_one_3() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(bodies(s(&["/nonexistent-check-release-body.txt"])).unwrap_err().status(), crate::exit::REFUSED);
        let d = scratch("dir");
        assert_eq!(bodies(vec![d.display().to_string()]).unwrap_err().status(), crate::exit::INPUT);
        assert_eq!(battery(vec![d.display().to_string()]).unwrap_err().status(), crate::exit::INPUT);
        let f = d.join("regular");
        fs::write(&f, "x").unwrap();
        let under = f.join("body.txt").display().to_string();
        #[cfg(unix)]
        {
            assert_eq!(bodies(vec![under.clone()]).unwrap_err().status(), crate::exit::REFUSED);
            assert_eq!(battery(vec![under]).unwrap_err().status(), crate::exit::REFUSED);
        }
        #[cfg(not(unix))]
        let _ = under;
        let _ = fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn a_body_under_an_unsearchable_directory_is_present_unreadable_at_3() {
        use std::os::unix::fs::PermissionsExt;
        let _knobs = crate::knobenv::lock();
        let d = scratch("sealed");
        let sealed = d.join("sealed");
        fs::create_dir(&sealed).unwrap();
        let body = sealed.join("body.txt");
        fs::write(&body, "release-body: 1\n").unwrap();
        fs::set_permissions(&sealed, fs::Permissions::from_mode(0o000)).unwrap();
        let blind = body.try_exists().is_err();
        let rc = (bodies(vec![body.display().to_string()]), battery(vec![body.display().to_string()]));
        fs::set_permissions(&sealed, fs::Permissions::from_mode(0o755)).unwrap();
        let _ = fs::remove_dir_all(&d);
        if blind {
            assert_eq!(rc.0.unwrap_err().status(), crate::exit::INPUT);
            assert_eq!(rc.1.unwrap_err().status(), crate::exit::INPUT);
        }
    }
}
