// spec: gate-sdk/SPEC.md §check-release-change-declared — every kit tool removed, claimed template
// changed and kit gate's red fixture grown since the nearest reachable `v*` tag is named on the
// release declaration surface
use crate::exit::Fault;
use crate::declaration;
use crate::release_sections;
use crate::installer::{recipe, GATES_DIR};
use crate::walk;
use crate::{proc, programs};
use std::path::Path;

const NAME: &str = "check-release-change-declared";

pub fn run(args: &[String]) -> i32 {
    crate::exit::finish(NAME, rule(args))
}

#[derive(Clone, Copy, PartialEq)]
enum Class {
    Removed,
    Template,
    Gate,
}

// spec: gate-sdk/SPEC.md §check-release-change-declared — the two readings of the change set: the
// live one reads git, and argument mode reads a canned dump so a fixture case can hold a base
trait Source {
    fn base(&self) -> Result<Option<String>, String>;
    fn changes(&self, base: &str) -> Result<Vec<(String, String)>, String>;
    fn at_base(&self, base: &str, path: &str) -> Result<Option<String>, String>;
    fn in_index(&self, path: &str) -> Result<Option<String>, String>;
}

struct Git;

fn git_out(args: &[&str]) -> Result<Vec<u8>, String> {
    let done = proc::run(&programs::GIT, args)?;
    match done.stdout() {
        Some(b) => Ok(b.to_vec()),
        None => Err(format!(
            "git {} failed ({}), so the change set could not be read; treating as failure (not clean)",
            args.join(" "),
            done.failure_report().unwrap_or_default()
        )),
    }
}

// spec: gate-sdk/SPEC.md §check-release-change-declared — a blob that may be absent is probed by
// `cat-file -e` status first, so a missing path is a verdict and a failed read stays a refusal
pub(crate) fn git_blob(spec: &str) -> Result<Option<String>, String> {
    if proc::run(&programs::GIT, &["cat-file", "-e", spec])?.code() != Some(0) {
        return Ok(None);
    }
    Ok(Some(String::from_utf8_lossy(&git_out(&["cat-file", "blob", spec])?).into_owned()))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a root-anchored surface's index blob, read
// through the repository that holds it, relative to its toplevel
pub(crate) fn held_index_blob(path: &str) -> Result<Option<String>, String> {
    let (top, rel) = match crate::queue::holding(path).map_err(|f| f.message)? {
        None => return Ok(None),
        Some((None, rel)) => return git_blob(&format!(":{}", walk::toplevel_relative(&rel))),
        Some((Some(top), rel)) => (top, rel),
    };
    let spec = format!(":{}", rel);
    if proc::run(&programs::GIT, &["-C", &top, "cat-file", "-e", &spec])?.code() != Some(0) {
        return Ok(None);
    }
    Ok(Some(String::from_utf8_lossy(&git_out(&["-C", &top, "cat-file", "blob", &spec])?).into_owned()))
}

// spec: gate-sdk/SPEC.md §check-release-change-declared — no commit and no reachable `v*` tag
// are both the dormant verdict, decided by exit status and a ref listing rather than by parsing
// describe's localized message; §check-break-declared derives its base here too
pub(crate) fn nearest_tag() -> Result<Option<String>, String> {
    match proc::run(&programs::GIT, &["rev-parse", "-q", "--verify", "HEAD"])?.code() {
        Some(0) => {}
        Some(1) => return Ok(None),
        _ => return Err("git rev-parse HEAD failed, so no base can be resolved; treating as failure (not clean)".to_string()),
    }
    let tags = git_out(&["for-each-ref", "--merged", "HEAD", "--count=1", "--format=%(refname)", "refs/tags/v*"])?;
    if String::from_utf8_lossy(&tags).trim().is_empty() {
        return Ok(None);
    }
    let tag = git_out(&["describe", "--tags", "--abbrev=0", "--match", "v*"])?;
    Ok(Some(String::from_utf8_lossy(&tag).trim().to_string()))
}

impl Source for Git {
    fn base(&self) -> Result<Option<String>, String> {
        nearest_tag()
    }

    fn changes(&self, base: &str) -> Result<Vec<(String, String)>, String> {
        let raw = git_out(&["diff", "--cached", "--no-renames", "--name-status", "-z", base])?;
        let fields = crate::listing::decode(&raw).map_err(|e| e.text())?;
        if fields.len() % 2 != 0 {
            return Err("git diff --name-status -z returned an odd field count, so the change set is unreadable".to_string());
        }
        Ok(fields.chunks(2).map(|c| (c[0].to_string(), c[1].to_string())).collect())
    }

    fn at_base(&self, base: &str, path: &str) -> Result<Option<String>, String> {
        git_blob(&format!("{}:{}", base, path))
    }

    fn in_index(&self, path: &str) -> Result<Option<String>, String> {
        git_blob(&format!(":{}", path))
    }
}

// spec: gate-sdk/SPEC.md §check-release-change-declared — argument mode: the dump's `base` line
// names the tag or `-` for none, each other line is one `--name-status` record, the base tree is
// a directory and the index is the working directory
struct Canned {
    dump: String,
    base_dir: String,
}

fn read_opt(path: &str) -> Result<Option<String>, String> {
    let p = Path::new(path);
    if !p.exists() {
        return Ok(None);
    }
    std::fs::read(p)
        .map(|b| Some(String::from_utf8_lossy(&b).into_owned()))
        .map_err(|e| format!("cannot read {}: {}", path, e))
}

impl Canned {
    fn records(&self) -> impl Iterator<Item = &str> {
        self.dump.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    }
}

impl Source for Canned {
    fn base(&self) -> Result<Option<String>, String> {
        let line = self.records().next().unwrap_or("");
        match line.strip_prefix("base ").map(str::trim) {
            Some("-") => Ok(None),
            Some(t) if !t.is_empty() => Ok(Some(t.to_string())),
            _ => Err("the canned change dump does not open with a `base <tag>` or `base -` line".to_string()),
        }
    }

    fn changes(&self, _base: &str) -> Result<Vec<(String, String)>, String> {
        let mut out = Vec::new();
        for line in self.records().skip(1) {
            match line.split_once('\t') {
                Some((s, p)) => out.push((s.to_string(), p.to_string())),
                None => return Err(format!("the canned change dump carries a record with no tab: {}", line)),
            }
        }
        Ok(out)
    }

    fn at_base(&self, _base: &str, path: &str) -> Result<Option<String>, String> {
        read_opt(&format!("{}/{}", self.base_dir, path))
    }

    fn in_index(&self, path: &str) -> Result<Option<String>, String> {
        read_opt(path)
    }
}

fn clean_rel(p: &str) -> String {
    p.trim_start_matches("./").trim_end_matches('/').to_string()
}

// spec: gate-sdk/SPEC.md §check-release-change-declared — the claimed set is the installer
// recipe's own derivation, the config seam plus every planned seed source, never a list
fn claimed(roots: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for root in roots {
        let payload = Path::new(root);
        for (src, _) in recipe::config_seam_plan(payload, GATES_DIR) {
            out.push(clean_rel(&src));
        }
        let kit = payload
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        for s in recipe::plan(&kit, payload) {
            if let recipe::Seeded::Plan(src, _) = s {
                out.push(clean_rel(&src));
            }
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-release-change-declared — a data change is a change to the
// multiset of non-comment, non-blank lines, so a comment-only edit or a reorder is none
fn data_lines(text: &str) -> Vec<String> {
    let mut v: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect();
    v.sort();
    v
}

// spec: gate-sdk/SPEC.md §check-release-change-declared — a path is named verbatim, or by its
// directory with a trailing `/` together with its basename in one top-level bullet
fn declared(bullets: &[&str], path: &str) -> bool {
    let (dir, base) = match path.rsplit_once('/') {
        // path-dialect-exempt: a substring matched against bullet prose, never a filesystem location
        Some((d, b)) => (format!("{}/", d), b),
        None => (String::new(), path),
    };
    bullets
        .iter()
        .any(|b| b.contains(path) || (!dir.is_empty() && b.contains(&dir) && b.contains(base)))
}

// spec: gate-sdk/SPEC.md §check-release-change-declared — class G's path: a kit gate's red fixture
// expectation, `<root>/gate-tests/<gate>/bad/expect.txt`, naming the gate it pins
fn red_fixture_gate<'a>(roots: &[String], path: &'a str) -> Option<(&'a str, String)> {
    roots.iter().find_map(|r| {
        let rest = walk::rel_under(&format!("{}/gate-tests", r), path)?;
        let [gate, "bad", "expect.txt"] = rest.split('/').collect::<Vec<_>>()[..] else {
            return None;
        };
        if gate.is_empty() {
            return None;
        }
        Some((gate, format!("{}/checks/{}.gate", r, gate)))
    })
}

fn non_blank(text: Option<&str>) -> usize {
    text.map(|t| t.lines().filter(|l| !l.trim().is_empty()).count()).unwrap_or(0)
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let decl_file = match args.first().filter(|a| !a.is_empty()) {
        Some(a) => a.clone(),
        None => format!("{}/release-declarations.md", walk::knob_refused("GATE_SDK_WORKFLOW_DIR")?),
    };
    // spec: gate-sdk/SPEC.md §Layout and configuration — read through its holder, and named in a
    // message as the subject's index names it
    let decl_path = decl_file;
    let decl_file = walk::folded(&decl_path);
    let decl_file = decl_file.as_str();
    let canned = match (args.get(1), args.get(2)) {
        (Some(d), Some(b)) => Some(Canned {
            dump: read_opt(d).map_err(Fault::input)?.ok_or_else(|| Fault::refused(format!("canned change dump not found: {}", d)))?,
            base_dir: b.clone(),
        }),
        (Some(_), None) => return Err(Fault::usage("argument mode takes a change dump and a base-tree dir together")),
        _ => None,
    };
    let src_err = |e: String| if canned.is_some() { Fault::input(e) } else { Fault::tool(e) };
    let source: &dyn Source = match &canned {
        Some(c) => c,
        None => &Git,
    };

    let roots: Vec<String> = walk::kit_roots().map_err(Fault::refused)?.iter().map(|r| clean_rel(r)).collect();
    if roots.is_empty() {
        return Err(Fault::refused("the kit-root set resolved empty, so no kit `bin/` path or claimed template can be recognised"));
    }

    // spec: gate-sdk/SPEC.md §check-release-change-declared — the surface is read where the commit
    // will carry it, the index, and a surface without its header refuses rather than reading empty
    let surface = match &canned {
        Some(_) => read_opt(&decl_path).map_err(Fault::input)?,
        None => held_index_blob(&decl_path).map_err(src_err)?,
    };
    let surface = surface.ok_or_else(|| Fault::refused(format!("{} is absent, so the declaration surface cannot be read (gate-sdk/SPEC.md §upgrade-smoke owns its contract)", decl_file)))?;
    if !surface.lines().next().unwrap_or("").starts_with("# contract:") {
        return Err(Fault::input(format!("{} lacks its `# contract:` header line, so the declaration surface cannot be established (gate-sdk/SPEC.md §upgrade-smoke owns its contract)", decl_file)));
    }

    let Some(base) = source.base().map_err(src_err)? else {
        println!("RELEASE-CHANGE-DECLARED: clean (not applicable: no v* tag is reachable from HEAD, so no released base exists to diff against and nothing was checked)");
        return Ok(0);
    };

    let claimed = claimed(&roots).map_err(Fault::input)?;
    let mut subjects: Vec<(String, Class)> = Vec::new();
    let mut grown: Vec<(String, String, usize, usize)> = Vec::new();
    for (status, path) in source.changes(&base).map_err(src_err)? {
        let removed_tool = status == "D" && roots.iter().any(|r| walk::under(&format!("{}/bin", r), &path));
        if removed_tool {
            subjects.push((path, Class::Removed));
            continue;
        }
        // spec: gate-sdk/SPEC.md §check-release-change-declared — class G: the gate's descriptor in
        // the index, and more non-blank expectation lines there than at the base, absent counting zero
        if let Some((gate, descriptor)) = red_fixture_gate(&roots, &path) {
            let Some(now) = source.in_index(&path).map_err(src_err)? else {
                continue;
            };
            if source.in_index(&descriptor).map_err(src_err)?.is_none() {
                continue;
            }
            let (was, is) = (non_blank(source.at_base(&base, &path).map_err(src_err)?.as_deref()), non_blank(Some(&now)));
            if is > was {
                grown.push((path.clone(), gate.to_string(), was, is));
                subjects.push((path, Class::Gate));
            }
            continue;
        }
        if !claimed.iter().any(|c| c == &path) {
            continue;
        }
        let (Some(old), Some(new)) = (source.at_base(&base, &path).map_err(src_err)?, source.in_index(&path).map_err(src_err)?) else {
            continue;
        };
        if data_lines(&old) != data_lines(&new) {
            subjects.push((path, Class::Template));
        }
    }

    // spec: gate-sdk/SPEC.md §check-release-change-declared — a behavior or gate-authoring bullet is
    // the declaration, either role under its heading or an alias
    let roster = release_sections::roster().map_err(Fault::refused)?;
    let accepting: Vec<&release_sections::Section> = roster
        .iter()
        .filter(|s| matches!(s.role, release_sections::Role::Behavior | release_sections::Role::Authoring))
        .collect();
    let label = accepting.iter().map(|s| format!("'{}'", s.heading)).collect::<Vec<_>>().join(" or ");
    let names: Vec<&str> = accepting.iter().flat_map(|s| s.names()).collect();
    let gates = release_sections::find(&roster, release_sections::Role::Gates).map(|s| s.heading.as_str()).unwrap_or("gates");
    let bullets: Vec<&str> = declaration::section_bullets(&surface, &names)
        .unwrap_or_default()
        .into_iter()
        .filter(|l| l.starts_with("- ") || l.starts_with("* "))
        .collect();
    // spec: gate-sdk/SPEC.md §check-release-change-declared — a class G path is declared by a
    // top-level gates bullet whose lead token, under that role's token rule, is its gate
    let gate_tokens: Vec<&str> = match release_sections::find(&roster, release_sections::Role::Gates) {
        Some(s) => {
            let rule = s.role.token_rule().ok_or_else(|| Fault::refused("the gates role carries no token rule"))?;
            declaration::section_bullets(&surface, &s.names())
                .unwrap_or_default()
                .into_iter()
                .filter(|l| l.starts_with("- ") || l.starts_with("* "))
                .filter_map(|l| declaration::bullet_token(l, rule))
                .collect()
        }
        None => Vec::new(),
    };
    let detail = |p: &str| grown.iter().find(|(path, ..)| path == p);
    let missing: Vec<&(String, Class)> = subjects
        .iter()
        .filter(|(p, c)| match c {
            Class::Gate => !detail(p).is_some_and(|(_, g, ..)| gate_tokens.contains(&g.as_str())),
            _ => !declared(&bullets, p),
        })
        .collect();

    if !missing.is_empty() {
        println!(
            "{}: {} kit-shipped change(s) since {} are not declared on {}:",
            NAME,
            missing.len(),
            base,
            decl_file
        );
        for (p, class) in &missing {
            match class {
                Class::Removed => println!("  {} — class R, a removed kit tool: add a {} bullet naming this path and what replaced it", p, label),
                Class::Template => println!("  {} — class T, a changed template `init` claims: add a {} bullet naming this path, and a '{}' bullet for each gate the change can red", p, label, gates),
                Class::Gate => {
                    if let Some((_, gate, was, is)) = detail(p) {
                        println!("  {} — class G, a red case added to a shipped gate ({} non-blank line(s) at the base, {} now): add a '{}' bullet whose lead token is {}, naming what the new case pins", p, was, is, gates, gate);
                    }
                }
            }
        }
        println!("  help: append the bullet(s) to {} in this commit — the session that finds an undeclared kit-shipped change declares it (gate-sdk/SPEC.md §upgrade-smoke)", decl_file);
        return Ok(1);
    }

    let count = |class: Class| subjects.iter().filter(|(_, c)| *c == class).count();
    println!(
        "RELEASE-CHANGE-DECLARED: clean ({} removed kit tool path(s) and {} changed claimed template(s) since {}, each named in {}'s {} section, and {} grown red fixture(s), each under a '{}' bullet naming its gate)",
        count(Class::Removed),
        count(Class::Template),
        base,
        decl_file,
        label,
        count(Class::Gate),
        gates
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §check-release-change-declared — the dir-and-basename form needs both
    // halves in one bullet, and a verbatim path needs nothing else
    #[test]
    fn a_path_is_declared_verbatim_or_by_directory_and_basename_in_one_bullet() {
        let bullets = ["- **`a-kit/bin/`** — deleted (`one.sh`, `two.sh`)", "- **`b-kit/bin/x.sh`** — gone"];
        assert!(declared(&bullets, "a-kit/bin/one.sh"));
        assert!(declared(&bullets, "b-kit/bin/x.sh"));
        assert!(!declared(&bullets, "a-kit/bin/three.sh"));
        assert!(!declared(&["- `one.sh` gone", "- `a-kit/bin/` gone"], "a-kit/bin/one.sh"));
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the declarations file a designation moves to
    // a second repository is read from that repository's index: staged there it is present, merely
    // written it is absent, as in the subject
    #[test]
    fn a_split_layouts_declarations_file_is_read_from_its_holders_index() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "release-held", |s| {
            let workflow = walk::knob_folded("GATE_SDK_WORKFLOW_DIR").expect("the workflow directory");
            let decl = format!("{}/release-declarations.md", workflow);
            assert!(walk::under(&s.root, &decl), "the declarations file follows the designation: {}", decl);
            let rel = &decl[s.root.len() + 1..];
            s.write(rel, "- a staged bullet\n");
            assert_eq!(held_index_blob(&decl), Ok(None), "an unstaged file is absent from the index");
            s.git(&["add", rel]);
            assert!(!matches!(git_blob(&format!(":{}", decl)), Ok(Some(_))), "the subject's index holds the holder's file");
            assert_eq!(held_index_blob(&decl), Ok(Some("- a staged bullet\n".to_string())));
        });
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a subject file named absolute reads the same
    // index blob as its relative spelling
    #[test]
    fn an_absolute_declarations_argument_under_the_subject_reads_its_index_blob() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "release-absolute", |s| {
            let near = held_index_blob("LICENSE").expect("git");
            assert!(near.is_some(), "the subject's index holds no LICENSE");
            assert_eq!(held_index_blob(&format!("{}/LICENSE", s.subject)), Ok(near));
        });
    }

    // spec: gate-sdk/SPEC.md §check-release-change-declared — comments, blanks and order carry no data
    #[test]
    fn a_comment_or_order_edit_is_no_data_change() {
        assert_eq!(data_lines("# a\nx\ny\n"), data_lines("y\n\n# b\nx\n"));
        assert_ne!(data_lines("x\n"), data_lines("x\nx\n"));
    }

    // spec: gate-sdk/SPEC.md §check-release-change-declared — class G's path names one gate directly
    // under a resolved root's `gate-tests/`, and its expectation counts non-blank lines only
    #[test]
    fn a_red_fixture_path_names_its_gate_and_counts_non_blank_lines() {
        let roots = ["a-kit".to_string()];
        assert_eq!(
            red_fixture_gate(&roots, "a-kit/gate-tests/check-x/bad/expect.txt"),
            Some(("check-x", "a-kit/checks/check-x.gate".to_string()))
        );
        assert_eq!(red_fixture_gate(&roots, "a-kit/gate-tests/check-x/good/expect.txt"), None);
        assert_eq!(red_fixture_gate(&roots, "a-kit/gate-tests/n/check-x/bad/expect.txt"), None);
        assert_eq!(red_fixture_gate(&roots, "b-kit/gate-tests/check-x/bad/expect.txt"), None);
        assert_eq!(non_blank(Some("a\n\n  \nb\n")), 2);
        assert_eq!(non_blank(None), 0);
    }
}
