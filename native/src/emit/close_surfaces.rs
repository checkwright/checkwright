// spec: lifecycle-kit/SPEC.md §The close-surface roster — the derivation: every close-surface:
// declaration across the resolved declaration surfaces, unioned with the workflow directory's
// capture tier so an undeclared capture surface is reported rather than missing
use crate::exit::Fault;
use crate::{proc, programs};
use crate::stages;
use crate::walk;
use std::path::Path;

// spec: lifecycle-kit/SPEC.md §The close-surface roster — the effective base, computed and never
// entered: `set_current_dir` is process-global, so the arm anchors every path it globs, ignores
// and prints against this instead of `cd`-ing into it.
pub fn base(args: &[String]) -> Result<String, Fault> {
    match args.first().filter(|a| !a.is_empty()) {
        Some(a) => {
            let root = if a.len() > 1 { a.trim_end_matches('/') } else { a.as_str() };
            if crate::walk::toplevel_in_opt(root).map_err(Fault::tool)?.is_none() {
                return Err(not_a_repo());
            }
            Ok(root.to_string())
        }
        None => {
            crate::walk::toplevel_opt().map_err(Fault::tool)?.ok_or_else(not_a_repo)
        }
    }
}

fn not_a_repo() -> Fault {
    Fault::refused("not a git repository — the capture tier is underivable")
}

// spec: gate-sdk/SPEC.md §The port-candidate criteria — an absolute glob's hit outside the root
// keeps its absolute spelling, so it is read where it is rather than joined under the base
fn joined(base: &str, rel: &str) -> String {
    if walk::path_root(rel).is_some() {
        return rel.to_string();
    }
    format!("{}/{}", base, rel)
}

// spec: lifecycle-kit/SPEC.md §The close-surface roster — the shell form's `${f#./}`, generalised
// to the computed base: a surface is named relative to the world the scan was rooted at, whichever
// of the two ways that root was resolved.
fn relativize(base: &str, p: &Path) -> String {
    let s = p.display().to_string();
    match walk::rel_under(base, &s) {
        Some(r) => r.to_string(),
        None => s.trim_start_matches("./").to_string(),
    }
}

fn add_surface(surfaces: &mut Vec<String>, f: String) {
    if !surfaces.contains(&f) {
        surfaces.push(f);
    }
}

const WS: [char; 5] = [' ', '\t', '\x0b', '\x0c', '\r'];

fn trim_ws(s: &str) -> &str {
    s.trim_matches(WS)
}

// spec: gate-sdk/SPEC.md §Consumer payload — the carried declarations' basename in a packed kit
// root, one constant because the release that packs the file is the release whose binary reads it
pub(crate) const CARRIED: &str = "close-surfaces.txt";

// spec: lifecycle-kit/SPEC.md §The close-surface roster — fenced blocks are skipped, so the
// directive's own grammar is quotable where it is specified (check-spec-pointer's carve-out, same
// reason); the lead token is matched full-line, which needs no regex
pub(crate) fn declaration_lines(text: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    let mut fence = crate::spec::Fence::default();
    for line in text.lines() {
        let t = line.trim_start_matches(WS);
        if fence.delimits(line) {
            continue;
        }
        if fence.is_open() {
            continue;
        }
        if let Some(rest) = t.strip_prefix("close-surface:") {
            if rest.starts_with(WS) {
                out.push(line);
            }
        }
    }
    out
}

// spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — the mode is echoed verbatim and a malformed
// one is passed through for check-close-surfaces to rule on, so the split never repairs what the
// gate exists to catch: `reclaim=` runs to end of line, and the mode is whatever follows the path.
pub(crate) fn split_declaration(line: &str) -> (String, String, String) {
    let after = match line.find("close-surface:") {
        Some(i) => &line[i + "close-surface:".len()..],
        None => line,
    };
    let mut body = trim_ws(after);
    let mut reclaim = "-".to_string();
    if let Some(i) = body.find(" reclaim=") {
        reclaim = body[i + " reclaim=".len()..].to_string();
        body = &body[..i];
    }
    let path_end = body.find(WS).unwrap_or(body.len());
    let path = &body[..path_end];
    let mode = trim_ws(&body[path_end..]);
    (path.to_string(), mode.to_string(), reclaim)
}

// spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — the shell form's terminal
// `LC_ALL=C sort -t'\t' -k1,1`, whose missing `-s` makes the whole row the last-resort tie-break.
// Ties are reachable: one path declared on two surfaces is deliberately not collapsed.
fn sort_rows(rows: &mut [String]) {
    rows.sort_by(|a, b| {
        let ka = a.split('\t').next().unwrap_or(a).as_bytes();
        let kb = b.split('\t').next().unwrap_or(b).as_bytes();
        ka.cmp(kb).then_with(|| a.as_bytes().cmp(b.as_bytes()))
    });
}

// spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — the row's on-disk state as three named
// states rather than a size: a section row reads `-` unless its file is absent, a section's
// emptiness being its owner's read
fn row_state(base: &str, locator: &str) -> &'static str {
    let (file, section) = match locator.find('#') {
        Some(i) => (&locator[..i], true),
        None => (locator, false),
    };
    let p = joined(base, file);
    let own = Path::new(&p).exists();
    if section {
        return if own { "-" } else { "absent" };
    }
    // spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — a drain an unfinished triage left
    // behind shows on its log's row, so the next close walks it
    if DRAIN_SUFFIXES.iter().any(|s| holds_content(&format!("{}{}", p, s))) {
        return "non-empty";
    }
    if !own {
        return "absent";
    }
    if holds_content(&p) {
        "non-empty"
    } else {
        "empty"
    }
}

// spec: gate-sdk/SPEC.md §The workflow directory — a capture log's two drain companions
const DRAIN_SUFFIXES: [&str; 2] = [".drain", ".drain.part"];

fn holds_content(p: &str) -> bool {
    match std::fs::read(p) {
        Ok(b) => !stages::header_only(&String::from_utf8_lossy(&b)),
        Err(_) => Path::new(p).exists(),
    }
}

// spec: lifecycle-kit/SPEC.md §The close-surface roster — a drain companion of a declared log is
// part of that log's row, never a surface of its own
fn drain_of_declared(rel: &str, declared: &[String]) -> bool {
    DRAIN_SUFFIXES
        .iter()
        .any(|s| rel.strip_suffix(s).is_some_and(|stem| declared.iter().any(|d| d == stem)))
}

fn row_file(locator: &str) -> &str {
    locator.split('#').next().unwrap_or(locator)
}

fn nul_list(out: &[u8]) -> Result<Vec<String>, String> {
    crate::listing::decode(out).map_err(|e| e.text())
}

// spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — the `<tracking>` value of each file,
// from one `git ls-files` and one `git check-ignore --stdin` over them all
fn tracking(base: &str, files: &[&str]) -> Result<Vec<&'static str>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let mut ls = vec!["--literal-pathspecs", "-C", base, "ls-files", "-z", "--"];
    ls.extend(files.iter().copied());
    let listed = proc::run(&programs::GIT, &ls)?;
    let tracked = nul_list(
        listed
            .stdout()
            .ok_or_else(|| format!("git ls-files failed under {}", base))?,
    )?;
    let input: Vec<u8> = files.iter().flat_map(|f| f.bytes().chain(std::iter::once(0))).collect();
    let ci = proc::run_with_stdin(&programs::GIT, &["-C", base, "check-ignore", "--stdin", "-z"], &input)?;
    let ignored = match ci.code() {
        Some(0) => nul_list(ci.streams().0)?,
        Some(1) => Vec::new(),
        other => {
            return Err(format!(
                "git check-ignore exited {} under {}",
                other.unwrap_or(-1),
                base
            ))
        }
    };
    Ok(files
        .iter()
        .map(|f| {
            if tracked.iter().any(|t| walk::at_or_under(f.trim_end_matches('/'), t)) {
                "tracked"
            } else if ignored.iter().any(|i| i.trim_end_matches('/') == f.trim_end_matches('/')) {
                "ignored"
            } else {
                "untracked"
            }
        })
        .collect())
}

pub struct Roster {
    pub rows: Vec<String>,
}

// spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — each kit root's roster file and its
// carried declarations, each where present
fn kit_surfaces(base: &str, roots: &[String], roster_basename: &str) -> Vec<String> {
    let mut surfaces: Vec<String> = Vec::new();
    for r in roots {
        if r.is_empty() {
            continue;
        }
        for name in [roster_basename, CARRIED] {
            let rel = format!("{}/{}", r.trim_end_matches('/'), name);
            if Path::new(&joined(base, &rel)).is_file() {
                add_surface(&mut surfaces, rel);
            }
        }
    }
    surfaces
}

// spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — a row's owner column is the surface
// it was read from
fn declared_rows(base: &str, surfaces: &[String]) -> Result<(Vec<String>, Vec<String>), String> {
    let mut rows: Vec<String> = Vec::new();
    let mut declared: Vec<String> = Vec::new();
    for s in surfaces {
        let text = std::fs::read_to_string(joined(base, s))
            .map_err(|e| format!("declaration surface not readable: {}: {}", s, e))?;
        for line in declaration_lines(&text) {
            let (path, mode, reclaim) = split_declaration(line);
            let state = row_state(base, &path);
            rows.push(format!("{}\t{}\t{}\t{}\t{}", path, mode, reclaim, s, state));
            declared.push(path);
        }
    }
    Ok((rows, declared))
}

// spec: lifecycle-kit/SPEC.md §The close-surface roster — a member counts whether or not it is
// written yet: each ignore file from the base down to the workflow directory names its literal
// members, and a glob line, a bare name above the directory and the per-clone excludes name none
fn ignore_line_members(base: &str, workflow_dir: &str) -> Result<Vec<String>, String> {
    let segs: Vec<&str> = workflow_dir.split('/').filter(|s| !s.is_empty() && *s != ".").collect();
    let wf = segs.join("/");
    let mut names: Vec<String> = Vec::new();
    for depth in 0..=segs.len() {
        let dir = segs[..depth].join("/");
        // consumer-value-exempt: git's own ignore-file name, read on the workflow directory's path
        let rel = if dir.is_empty() { ".gitignore".to_string() } else { format!("{}/.gitignore", dir) };
        let text = match std::fs::read(joined(base, &rel)) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("ignore file not readable: {}: {}", rel, e)),
        };
        let own = depth == segs.len();
        for line in text.lines() {
            let l = line.trim_end_matches([' ', '\r']);
            if l.is_empty()
                || l.starts_with('#')
                || l.starts_with('!')
                || l.ends_with('/')
                || l.contains(['*', '?', '[', '\\'])
            {
                continue;
            }
            let path = l.strip_prefix('/').unwrap_or(l);
            let name = if l.contains('/') {
                let full = if dir.is_empty() { path.to_string() } else { format!("{}/{}", dir, path) };
                match if wf.is_empty() { Some(full.as_str()) } else { walk::rel_under(&wf, &full) } {
                    Some(n) => n.to_string(),
                    None => continue,
                }
            } else if own {
                path.to_string()
            } else {
                continue;
            };
            if name.is_empty() || name.contains('/') || name == "." || name == ".." || names.contains(&name) {
                continue;
            }
            names.push(name);
        }
    }
    Ok(names)
}

pub fn derive_fault(args: &[String]) -> Result<Roster, Fault> {
    let base = base(args)?;

    let roster_basename = walk::knob_scalar("LIFECYCLE_KIT_ROSTER_BASENAME").map_err(Fault::refused)?;
    // spec: gate-sdk/SPEC.md §Layout and configuration — the root is joined onto a path statted
    // under the base and then carried as the surface's own path, so it takes `kit_roots`
    let mut surfaces = kit_surfaces(&base, &walk::kit_roots().map_err(Fault::refused)?, &roster_basename);
    let globs = walk::knob_array("LIFECYCLE_KIT_CLOSE_SURFACE_GLOBS").map_err(Fault::refused)?;
    for p in walk::glob_corpus(Path::new(&base), &globs).map_err(Fault::input)? {
        add_surface(&mut surfaces, relativize(&base, &p));
    }

    let (mut rows, declared) = declared_rows(&base, &surfaces).map_err(Fault::input)?;

    // spec: lifecycle-kit/SPEC.md §The close-surface roster — source 2, the closure that makes the
    // roster fail loudly: every gitignored member of the workflow directory is capture-tier by
    // definition, so one added with no declaration appears as `(undeclared)` rather than not at all
    // spec: gate-sdk/SPEC.md §Layout and configuration — rows are compared against declared
    // relative surfaces, so the root-anchored directory is folded onto the subject tree, and one
    // another repository holds is read through that repository, relative to its toplevel
    let workflow_dir = walk::folded(&walk::knob_scalar("GATE_SDK_WORKFLOW_DIR").map_err(Fault::refused)?);
    let (wbase, workflow_dir) = if walk::host_absolute(&workflow_dir) {
        crate::queue::git_held(&workflow_dir)?.unwrap_or((base.clone(), workflow_dir))
    } else {
        (base.clone(), workflow_dir)
    };
    let wf_path = joined(&wbase, &workflow_dir);
    let mut members: Vec<String> = Vec::new();
    if Path::new(&wf_path).is_dir() {
        for (name, _) in walk::list_dir(Path::new(&wf_path)).map_err(Fault::input)? {
            if Path::new(&joined(&wbase, &format!("{}/{}", workflow_dir, name))).is_file() {
                members.push(name);
            }
        }
    }
    for name in ignore_line_members(&wbase, &workflow_dir).map_err(Fault::input)? {
        let p = joined(&wbase, &format!("{}/{}", workflow_dir, name));
        if !members.contains(&name) && (!Path::new(&p).exists() || Path::new(&p).is_file()) {
            members.push(name);
        }
    }
    let mut held: Vec<String> = Vec::new();
    for name in members {
        let rel = format!("{}/{}", workflow_dir, name);
        if drain_of_declared(&rel, &declared) {
            continue;
        }
        let ci = proc::run(&programs::GIT, &["-C", &wbase, "check-ignore", "-q", "--", &rel]).map_err(Fault::tool)?;
        match ci.code() {
            Some(0) => {}
            Some(1) => continue,
            other => {
                return Err(Fault::tool(format!(
                    "git check-ignore exited {} on {}",
                    other.unwrap_or(-1),
                    rel
                )))
            }
        }
        if !declared.contains(&rel) {
            let row = format!("{}\t(undeclared)\t-\t-\t{}", rel, row_state(&wbase, &rel));
            if wbase == base {
                rows.push(row);
            } else {
                held.push(row);
            }
        }
    }

    let files: Vec<&str> = rows
        .iter()
        .map(|r| row_file(r.split('\t').next().unwrap_or("")))
        .collect();
    let values = tracking(&base, &files).map_err(Fault::tool)?;
    let mut rows: Vec<String> = rows
        .iter()
        .zip(values)
        .map(|(r, t)| format!("{}\t{}", r, t))
        .collect();
    let held_files: Vec<&str> = held.iter().map(|r| row_file(r.split('\t').next().unwrap_or(""))).collect();
    let held_values = tracking(&wbase, &held_files).map_err(Fault::tool)?;
    rows.extend(held.iter().zip(held_values).map(|(r, t)| format!("{}\t{}", r, t)));
    sort_rows(&mut rows);
    Ok(Roster { rows })
}

// spec: gate-sdk/SPEC.md §The non-gate arm — an empty roster prints nothing and the caller reads
// it as zero surfaces: a resolved-empty derivation is an answer, never an error.
pub const USAGE: &str = "usage: --emit close-surfaces [scan-root]";

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the shape refusal sits here and not in
// `derive`, which the gate also calls with its own argv.
pub fn emit(args: &[String]) -> Result<String, Fault> {
    let args = super::file_survey::positionals(args, "scan-root")
        .map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    if let Some(surplus) = args.get(1) {
        return Err(Fault::usage(format!("unexpected argument: {} — it takes one scan-root\n{}", surplus, USAGE)));
    }
    let r = derive_fault(args)?;
    if r.rows.is_empty() {
        return Ok(String::new());
    }
    let mut out = r.rows.join("\n");
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §Layout and configuration — a workflow directory a designation moves to
    // a second repository is read through that repository: its ignored, undeclared member is one
    // `(undeclared)` row spelled relative to the holder, where git would refuse the absolute path
    #[test]
    fn a_split_layouts_undeclared_capture_file_is_a_row_read_through_its_holder() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "close-held", |s| {
            s.write(".gitignore", ".workflow/split-capture.log\n");
            s.write(".workflow/split-capture.log", "x\n");
            s.commit_all("ignore");
            let roster = derive_fault(std::slice::from_ref(&s.subject)).unwrap_or_else(|f| panic!("{}", f.message));
            let held: Vec<&String> = roster.rows.iter().filter(|r| r.contains("split-capture.log")).collect();
            assert_eq!(held.len(), 1, "of {} rows: {:?}", roster.rows.len(), held);
            assert!(held[0].starts_with(".workflow/split-capture.log\t(undeclared)\t"), "{}", held[0]);
        });
    }

    // spec: lifecycle-kit/SPEC.md §The close-surface roster — the fence skip and the full-line
    // lead token, which together decide what counts as a declaration at all
    #[test]
    fn a_fenced_directive_is_quotation_and_a_bare_lead_token_is_not_a_declaration() {
        let text = "close-surface: a.md advisory\n```\nclose-surface: fenced.md advisory\n```\n\
                    close-surface:nospace.md\n  close-surface: b.md advisory\n";
        let got: Vec<&str> = declaration_lines(text);
        assert_eq!(
            got,
            vec!["close-surface: a.md advisory", "  close-surface: b.md advisory"]
        );
    }

    // spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — `reclaim=` runs to end of line, so it
    // splits at its first occurrence and the mode is whatever sits between path and reclaim
    #[test]
    fn reclaim_runs_to_end_of_line_and_the_mode_is_echoed_verbatim() {
        assert_eq!(
            split_declaration("close-surface: .workflow/x.log advisory reclaim=: > a reclaim=b"),
            (
                ".workflow/x.log".to_string(),
                "advisory".to_string(),
                ": > a reclaim=b".to_string()
            )
        );
        assert_eq!(
            split_declaration("close-surface: q.md#S forced=the entry refusal"),
            (
                "q.md#S".to_string(),
                "forced=the entry refusal".to_string(),
                "-".to_string()
            )
        );
        assert_eq!(
            split_declaration("close-surface: bare.md"),
            ("bare.md".to_string(), String::new(), "-".to_string())
        );
    }

    #[test]
    fn a_row_reads_absent_empty_or_non_empty_and_a_section_row_dash_unless_absent() {
        let dir = crate::scratch::temp(format!("close-surfaces-state-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mk");
        std::fs::write(dir.join("header.txt"), "# contract: x\n\n").expect("w");
        std::fs::write(dir.join("zero.log"), "").expect("w");
        std::fs::write(dir.join("data.md"), "# contract: x\n- a bullet\n").expect("w");
        let base = dir.display().to_string();
        assert_eq!(row_state(&base, "missing.log"), "absent");
        assert_eq!(row_state(&base, "zero.log"), "empty");
        assert_eq!(row_state(&base, "header.txt"), "empty");
        assert_eq!(row_state(&base, "data.md"), "non-empty");
        assert_eq!(row_state(&base, "data.md#Deferred"), "-");
        assert_eq!(row_state(&base, "missing.md#Deferred"), "absent");
        std::fs::write(dir.join("zero.log.drain"), "left behind\n").expect("w");
        assert_eq!(row_state(&base, "zero.log"), "non-empty", "a left drain shows on its row");
        std::fs::write(dir.join("gone.log.drain.part"), "crashed\n").expect("w");
        assert_eq!(row_state(&base, "gone.log"), "non-empty", "a part shows on an absent log's row");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: lifecycle-kit/SPEC.md §The close-surface roster — a vendored kit root holds no SPEC.md,
    // so its carried declarations are its surface and the rows name that file as their owner
    #[test]
    fn a_vendored_root_contributes_its_carried_rows_with_the_carried_file_as_owner() {
        let dir = crate::scratch::temp(format!("close-surfaces-carried-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("vendored-kit")).expect("mk");
        std::fs::create_dir_all(dir.join("bare-kit")).expect("mk");
        std::fs::write(
            dir.join("vendored-kit").join(CARRIED),
            "# carried\nclose-surface: .workflow/k.log advisory reclaim=x --emit capture-drain .workflow/k.log\n",
        )
        .expect("w");
        let base = dir.display().to_string();
        let roots = vec!["vendored-kit".to_string(), "bare-kit/".to_string()];
        let surfaces = kit_surfaces(&base, &roots, "SPEC.md");
        assert_eq!(surfaces, vec![format!("vendored-kit/{}", CARRIED)]);
        let (rows, declared) = declared_rows(&base, &surfaces).expect("rows");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(declared, vec![".workflow/k.log".to_string()]);
        assert_eq!(
            rows,
            vec![format!(
                ".workflow/k.log\tadvisory\tx --emit capture-drain .workflow/k.log\tvendored-kit/{}\tabsent",
                CARRIED
            )]
        );
    }

    // spec: lifecycle-kit/SPEC.md §The close-surface roster — the literal-line filter: an anchored
    // or slashed line resolving to a direct member, and a bare name only in the directory's own file
    #[test]
    fn only_a_literal_line_naming_a_direct_member_is_a_candidate() {
        let dir = crate::scratch::temp(format!("close-surfaces-ignore-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("a/wf")).expect("mk");
        std::fs::write(
            dir.join(".gitignore"),
            "# c\n\nroot-bare.log\na/wf/one.log  \n/a/wf/two.log\na/wf/*.drain\n!a/wf/neg.log\na/wf/sub/\na/wf/deep/x.log\na/other.log\n",
        )
        .expect("w");
        std::fs::write(dir.join("a/.gitignore"), "wf/three.log\nbare-mid.log\nwf/one.log\n").expect("w");
        std::fs::write(dir.join("a/wf/.gitignore"), "four.log\n/five.log\nesc\\ape.log\nq?.log\n").expect("w");
        let base = dir.display().to_string();
        let got = ignore_line_members(&base, "./a/wf/").expect("read");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(got, vec!["one.log", "two.log", "three.log", "four.log", "five.log"]);
    }

    // spec: lifecycle-kit/SPEC.md §The close-surface roster — only a companion of a declared log folds
    #[test]
    fn a_drain_companion_folds_only_into_a_declared_row() {
        let declared = vec![".workflow/a.log".to_string()];
        assert!(drain_of_declared(".workflow/a.log.drain", &declared));
        assert!(drain_of_declared(".workflow/a.log.drain.part", &declared));
        assert!(!drain_of_declared(".workflow/b.log.drain", &declared));
        assert!(!drain_of_declared(".workflow/a.log", &declared));
    }

    // spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — tracked, ignored and untracked each
    // read as such, and a section row reads its file's value
    #[test]
    fn a_row_reads_tracked_ignored_or_untracked_and_a_section_row_its_files() {
        let dir = crate::scratch::temp(format!("close-surfaces-tracking-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mk");
        let base = dir.display().to_string();
        let git = |a: &[&str]| {
            let mut v = vec!["-C", base.as_str()];
            v.extend_from_slice(a);
            proc::run(&programs::GIT, &v).expect("git").stdout().is_some()
        };
        assert!(git(&["init", "-q"]));
        std::fs::write(dir.join(".gitignore"), "cap.log\n").expect("w");
        std::fs::write(dir.join("q.md"), "x\n").expect("w");
        std::fs::write(dir.join("cap.log"), "x\n").expect("w");
        std::fs::write(dir.join("loose.md"), "x\n").expect("w");
        assert!(git(&["add", "q.md", ".gitignore"]));
        let files = ["q.md", row_file("q.md#Deferred"), "cap.log", "loose.md", "missing.md"];
        assert_eq!(
            tracking(&base, &files).expect("tracking"),
            vec!["tracked", "tracked", "ignored", "untracked", "untracked"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — the tie-break is the whole row and it is
    // observable: two surfaces declaring one path are not collapsed, so path-only ordering would
    // leave the gate's error order at the sorter's discretion
    #[test]
    fn a_tied_path_breaks_on_the_whole_row() {
        let mut rows = vec![
            "p\tadvisory\t-\tz.md".to_string(),
            "a\tadvisory\t-\tz.md".to_string(),
            "p\tadvisory\t-\ta.md".to_string(),
        ];
        sort_rows(&mut rows);
        assert_eq!(
            rows,
            vec![
                "a\tadvisory\t-\tz.md".to_string(),
                "p\tadvisory\t-\ta.md".to_string(),
                "p\tadvisory\t-\tz.md".to_string(),
            ]
        );
    }
}
