// spec: canon-kit/SPEC.md §check-rule-id-coverage — every rule id the code declares is cited by
// exactly one spec file, and every rule id a spec cites is declared
use crate::exit::Fault;
use super::task_label_resolution::labels;
use crate::ere::EreCapture;
use crate::knobs::canon_kit::{family_glob_pairs, resolved_globs, rule_id_refusals, RuleIdConfig, FAMILY_DECLARE_GLOBS, FAMILY_SPEC_GLOBS};
use crate::spec;
use crate::walk;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const DECLARE_GLOBS: &str = "CANON_KIT_RULE_ID_DECLARE_GLOBS";
const SPEC_GLOBS: &str = "CANON_KIT_RULE_ID_SPEC_GLOBS";
const DECLARES: &str = "CANON_KIT_RULE_ID_DECLARES";
const CITES: &str = "CANON_KIT_RULE_ID_CITES";
const HOMES: &str = "CANON_KIT_RULE_ID_HOMES";
const VALVE: &str = "rule-id-exempt:";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-rule-id-coverage: {}", e);
            e.status()
        }
    }
}

struct Family {
    name: String,
    declare: EreCapture,
    cite: EreCapture,
    declaring: Vec<String>,
    specs: Vec<String>,
}

type Pick = fn(&Family) -> &EreCapture;

fn declare_side(f: &Family) -> &EreCapture {
    &f.declare
}

fn cite_side(f: &Family) -> &EreCapture {
    &f.cite
}

#[derive(Clone, Copy, PartialEq)]
enum Valve {
    None,
    Exempt,
    Empty,
}

struct Occurrence {
    family: usize,
    id: String,
    file: String,
    line: usize,
    valve: Valve,
}

struct Knobs {
    declares: Vec<(String, String)>,
    cites: Vec<(String, String)>,
    declare_globs: Vec<String>,
    spec_globs: Vec<String>,
    family_declare_globs: Vec<(String, String)>,
    family_spec_globs: Vec<(String, String)>,
}

impl Knobs {
    fn read() -> Result<Knobs, String> {
        Ok(Knobs {
            declares: walk::knob_map(DECLARES)?,
            cites: walk::knob_map(CITES)?,
            declare_globs: crate::walk::knob_array(DECLARE_GLOBS)?,
            spec_globs: crate::walk::knob_array(SPEC_GLOBS)?,
            family_declare_globs: walk::knob_map(FAMILY_DECLARE_GLOBS)?,
            family_spec_globs: walk::knob_map(FAMILY_SPEC_GLOBS)?,
        })
    }

    fn families(&self) -> Result<Vec<Family>, String> {
        families(
            &self.declares,
            &self.cites,
            (&family_glob_pairs(&self.family_declare_globs), &self.declare_globs),
            (&family_glob_pairs(&self.family_spec_globs), &self.spec_globs),
        )
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let k = Knobs::read().map_err(Fault::refused)?;
    let homes = crate::walk::knob_scalar(HOMES).map_err(Fault::refused)?;
    let refusals = rule_id_refusals(&RuleIdConfig {
        declares: &k.declares,
        cites: &k.cites,
        declare_globs: &k.declare_globs,
        spec_globs: &k.spec_globs,
        family_declare_globs: &k.family_declare_globs,
        family_spec_globs: &k.family_spec_globs,
        homes: &homes,
    });
    if !refusals.is_empty() {
        return Err(Fault::refused(refusals.join("; ")));
    }
    if k.declares.is_empty() {
        println!(
            "RULE-ID-COVERAGE: clean (not applicable: no rule family is configured: {} is empty)",
            DECLARES
        );
        return Ok(0);
    }
    let families = k.families().map_err(Fault::refused)?;
    let mut walks = Walks::new(root);
    let (mut decls, mut cites): (Vec<Occurrence>, Vec<Occurrence>) = (Vec::new(), Vec::new());
    let (mut declaring, mut specs): (BTreeSet<String>, BTreeSet<String>) = (BTreeSet::new(), BTreeSet::new());
    for (n, fam) in families.iter().enumerate() {
        for (globs, pick, seen, out) in [
            (&fam.declaring, declare_side as Pick, &mut declaring, &mut decls),
            (&fam.specs, cite_side as Pick, &mut specs, &mut cites),
        ] {
            for file in walks.files(globs).map_err(Fault::input)? {
                out.extend(scan(&file, walks.text(&file).map_err(Fault::input)?, fam, n, pick));
                seen.insert(file);
            }
        }
    }
    let report = judge(&families, &decls, &cites, homes == "one");

    if !report.findings.is_empty() {
        println!(
            "check-rule-id-coverage: {} rule id(s) not covered both ways:",
            report.findings.len()
        );
        for f in &report.findings {
            println!("  {}", f);
        }
        println!("  help: cite each declared id from one spec file, and declare each id a spec cites, or correct the stale side.");
        println!("  help: a deliberate keep takes '{} <reason>' on the site's line or the one above.", VALVE);
        return Ok(1);
    }
    let one = if homes == "one" { "exactly one" } else { "at least one" };
    println!(
        "RULE-ID-COVERAGE: clean ({} declaring file(s), {} spec file(s), {} rule famil(ies), {} declared id(s), {} citation(s), {} valved; every declared id is cited by {} spec file and every cited id is declared)",
        declaring.len(),
        specs.len(),
        families.len(),
        report.declared,
        report.cited,
        report.valved,
        one
    );
    Ok(0)
}

// spec: canon-kit/SPEC.md §check-rule-id-coverage — the two knobs pair by key, each value a
// one-group ERE, and each family carries its own resolved glob set per side; the table validator's
// refusals are the one home of every rule
fn families(
    declares: &[(String, String)],
    cites: &[(String, String)],
    declaring: (&[(String, Vec<String>)], &[String]),
    specs: (&[(String, Vec<String>)], &[String]),
) -> Result<Vec<Family>, String> {
    let compile = |p: &str| EreCapture::compile(p).map_err(|e| e.to_string());
    let mut out: Vec<Family> = Vec::new();
    for (k, d) in declares {
        if let Some((_, c)) = cites.iter().find(|(ck, _)| ck == k) {
            out.push(Family {
                name: k.clone(),
                declare: compile(d)?,
                cite: compile(c)?,
                declaring: resolved_globs(k, declaring.0, declaring.1),
                specs: resolved_globs(k, specs.0, specs.1),
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-rule-id-coverage — families sharing a glob set share its walk, and
// a file read by several families is read once
struct Walks<'a> {
    root: &'a str,
    sets: BTreeMap<Vec<String>, Vec<String>>,
    texts: BTreeMap<String, String>,
}

impl<'a> Walks<'a> {
    fn new(root: &'a str) -> Walks<'a> {
        Walks { root, sets: BTreeMap::new(), texts: BTreeMap::new() }
    }

    fn files(&mut self, globs: &[String]) -> Result<Vec<String>, String> {
        if !self.sets.contains_key(globs) {
            self.sets.insert(globs.to_vec(), files(self.root, globs)?);
        }
        Ok(self.sets[globs].clone())
    }

    fn text(&mut self, file: &str) -> Result<&str, String> {
        if !self.texts.contains_key(file) {
            let text = spec::read_text(Path::new(file)).map_err(|e| format!("cannot read {}: {}", file, e))?;
            self.texts.insert(file.to_string(), text);
        }
        Ok(&self.texts[file])
    }
}

fn files(root: &str, globs: &[String]) -> Result<Vec<String>, String> {
    let prune = walk::prune_dirs()?;
    let mut out: Vec<String> = walk::glob_files_pruned(Path::new(root), globs, &prune)?
        .into_iter()
        .filter(|p| p.is_file())
        .map(|p| spec::strip_dot_slash(&p.display().to_string()))
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-rule-id-coverage — fenced code is skipped in a markdown file only,
// and the valve rides the shared exempt window
fn scan(file: &str, text: &str, fam: &Family, family: usize, pick: Pick) -> Vec<Occurrence> {
    let markdown = file.ends_with(".md");
    let raw: Vec<&str> = text.lines().collect();
    let mut out: Vec<Occurrence> = Vec::new();
    let mut fence = spec::Fence::default();
    for (i, line) in raw.iter().enumerate() {
        if markdown && (fence.delimits(line) || fence.is_open()) {
            continue;
        }
        let reason = [Some(i), i.checked_sub(1)]
            .iter()
            .flatten()
            .find_map(|&k| spec::valve_reason(raw[k], VALVE, spec::ValveText::of(file)));
        let valve = match reason {
            None => Valve::None,
            Some("") => Valve::Empty,
            Some(_) => Valve::Exempt,
        };
        for id in labels(pick(fam), line) {
            out.push(Occurrence {
                family,
                id,
                file: file.to_string(),
                line: i + 1,
                valve,
            });
        }
    }
    out
}

// spec: canon-kit/SPEC.md §check-comment-tier — each family's declaring set and declare match as
// this gate reads them, shared so a declaring comment is blessed on exactly this gate's terms
pub(crate) struct Declaring {
    families: Vec<(Family, BTreeSet<String>)>,
}

impl Declaring {
    pub(crate) fn resolve(root: &str) -> Result<Option<Declaring>, String> {
        let k = Knobs::read()?;
        if k.declares.is_empty() {
            return Ok(None);
        }
        let mut walks = Walks::new(root);
        let mut out: Vec<(Family, BTreeSet<String>)> = Vec::new();
        for fam in k.families()? {
            let files = walks
                .files(&fam.declaring)?
                .iter()
                .map(|p| spec::strip_dot_slash(walk::rel_under(root, p).unwrap_or(p)))
                .collect();
            out.push((fam, files));
        }
        Ok(Some(Declaring { families: out }))
    }

    pub(crate) fn lines(&self, rel: &str, text: &str) -> BTreeSet<usize> {
        self.families
            .iter()
            .enumerate()
            .filter(|(_, (_, files))| files.contains(rel))
            .flat_map(|(n, (fam, _))| scan(rel, text, fam, n, declare_side))
            .map(|o| o.line)
            .collect()
    }

    #[cfg(test)]
    pub(crate) fn of(declare: &str, files: &[&str]) -> Declaring {
        Declaring::of_families(&[("rule", declare, files)])
    }

    #[cfg(test)]
    pub(crate) fn of_families(sets: &[(&str, &str, &[&str])]) -> Declaring {
        let families = sets
            .iter()
            .map(|(name, declare, files)| {
                let pair = vec![(name.to_string(), declare.to_string())];
                let fam = families(&pair, &pair, (&[], &[]), (&[], &[])).expect("the family compiles").remove(0);
                (fam, files.iter().map(|f| f.to_string()).collect())
            })
            .collect();
        Declaring { families }
    }
}

struct Report {
    findings: Vec<String>,
    declared: usize,
    cited: usize,
    valved: usize,
}

fn judge(families: &[Family], decls: &[Occurrence], cites: &[Occurrence], one_home: bool) -> Report {
    let mut report = Report {
        findings: Vec::new(),
        declared: 0,
        cited: 0,
        valved: 0,
    };
    let empty_note = |v: Valve| if v == Valve::Empty { " (its rule-id-exempt valve carries no reason)" } else { "" };
    for (n, fam) in families.iter().enumerate() {
        let declared: BTreeSet<&str> = decls.iter().filter(|d| d.family == n).map(|d| d.id.as_str()).collect();
        let mut first: BTreeMap<&str, &Occurrence> = BTreeMap::new();
        for d in decls.iter().filter(|d| d.family == n) {
            if d.valve == Valve::Exempt {
                report.valved += 1;
            } else {
                first.entry(d.id.as_str()).or_insert(d);
            }
        }
        let mut homes: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();
        for c in cites.iter().filter(|c| c.family == n) {
            if c.valve == Valve::Exempt {
                report.valved += 1;
            } else if declared.contains(c.id.as_str()) {
                report.cited += 1;
                homes.entry(c.id.as_str()).or_default().entry(c.file.as_str()).or_insert(c.line);
            } else {
                report.findings.push(format!(
                    "{}:{}: undeclared: family `{}` cites `{}`, which no declaring file declares{}",
                    c.file,
                    c.line,
                    fam.name,
                    c.id,
                    empty_note(c.valve)
                ));
            }
        }
        for (id, d) in &first {
            report.declared += 1;
            match homes.get(id) {
                None => report.findings.push(format!(
                    "{}:{}: uncited: family `{}` declares `{}`, which no spec file cites{}",
                    d.file,
                    d.line,
                    fam.name,
                    id,
                    empty_note(d.valve)
                )),
                Some(h) if one_home && h.len() > 1 => {
                    let at: Vec<String> = h.iter().map(|(f, l)| format!("{}:{}", f, l)).collect();
                    report.findings.push(format!(
                        "{}:{}: cited twice: family `{}` declares `{}`, cited by {} spec files: {}",
                        d.file,
                        d.line,
                        fam.name,
                        id,
                        h.len(),
                        at.join(", ")
                    ));
                }
                Some(_) => {}
            }
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule_family() -> Vec<Family> {
        let pair = |a: &str, b: &str| vec![(a.to_string(), b.to_string())];
        families(&pair("rule", "rule\\(\"(R-[0-9]+)\"\\)"), &pair("rule", "\\[(R-[0-9]+)\\]"), (&[], &[]), (&[], &[]))
            .expect("the family compiles")
    }

    fn judged(decl: &str, specs: &[(&str, &str)], one_home: bool) -> Report {
        let fams = rule_family();
        let decls = scan("src/rules.rs", decl, &fams[0], 0, declare_side);
        let cites: Vec<Occurrence> = specs.iter().flat_map(|(file, text)| scan(file, text, &fams[0], 0, cite_side)).collect();
        judge(&fams, &decls, &cites, one_home)
    }

    #[test]
    fn each_finding_kind_reds_and_one_file_is_one_home() {
        let _knobs = crate::knobenv::lock();
        let decl = "rule(\"R-1\")\nrule(\"R-2\")\nrule(\"R-3\")\n";
        let r = judged(
            decl,
            &[("a.md", "[R-1] and again [R-1]\n[R-3]\n"), ("b.md", "[R-3]\n```\n[R-8]\n```\n[R-9]\n")],
            true,
        );
        assert_eq!(
            r.findings,
            vec![
                "b.md:5: undeclared: family `rule` cites `R-9`, which no declaring file declares",
                "src/rules.rs:2: uncited: family `rule` declares `R-2`, which no spec file cites",
                "src/rules.rs:3: cited twice: family `rule` declares `R-3`, cited by 2 spec files: a.md:2, b.md:1",
            ]
        );
    }

    #[test]
    fn any_home_admits_several_files_and_the_valve_exempts_each_side() {
        let _knobs = crate::knobenv::lock();
        let decl = "rule(\"R-1\")\n// rule-id-exempt: reserved for the next release\nrule(\"R-2\")\nrule(\"R-3\") // rule-id-exempt:\n";
        let r = judged(decl, &[("a.md", "[R-1]\n<!-- rule-id-exempt: a retired id -->\n[R-7]\n"), ("b.md", "[R-1]\n")], false);
        assert_eq!(
            r.findings,
            vec!["src/rules.rs:4: uncited: family `rule` declares `R-3`, which no spec file cites (its rule-id-exempt valve carries no reason)"]
        );
        assert_eq!((r.declared, r.cited, r.valved), (2, 2, 2));
    }

    #[test]
    fn a_fence_is_skipped_in_markdown_alone() {
        let fams = rule_family();
        let text = "```\n[R-1]\n```\n";
        assert!(scan("a.md", text, &fams[0], 0, cite_side).is_empty());
        assert_eq!(scan("a.txt", text, &fams[0], 0, cite_side).len(), 1);
    }

    // spec: canon-kit/SPEC.md §check-rule-id-coverage — a markdown line naming the valve in inline
    // code mentions it, where any other file's line is read whole
    #[test]
    fn a_valve_in_inline_code_is_a_mention_in_markdown_alone() {
        let fams = rule_family();
        let text = "[R-1] takes `rule-id-exempt: <reason>`\n";
        let exempt = |file| scan(file, text, &fams[0], 0, cite_side).iter().all(|o| matches!(o.valve, Valve::Exempt));
        assert!(!exempt("a.md"));
        assert!(exempt("a.txt"));
    }

    #[test]
    fn a_family_pair_replaces_the_shared_glob_set_on_its_side() {
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        let shared = ["src/*.rs".to_string()];
        let own = [("limit".to_string(), vec!["limits/*.md".to_string()])];
        let fams = families(
            &[pair("rule", "rule\\((R-[0-9]+)\\)"), pair("limit", "limit\\((L-[0-9]+)\\)")],
            &[pair("rule", "\\[(R-[0-9]+)\\]"), pair("limit", "\\{(L-[0-9]+)\\}")],
            (&[], &shared),
            (&own, &shared),
        )
        .expect("the families compile");
        let by = |n: &str| fams.iter().find(|f| f.name == n).expect("the family is set");
        assert_eq!((by("rule").declaring.clone(), by("rule").specs.clone()), (shared.to_vec(), shared.to_vec()));
        assert_eq!((by("limit").declaring.clone(), by("limit").specs.clone()), (shared.to_vec(), own[0].1.clone()));
    }

    #[test]
    fn a_declaration_in_another_familys_declaring_set_is_unblessed() {
        let _knobs = crate::knobenv::lock();
        let d = Declaring::of_families(&[("rule", "rule\\((R-[0-9]+)\\)", &["src/a.rs"]), ("limit", "limit\\((L-[0-9]+)\\)", &["lib/b.rs"])]);
        let text = "// rule(R-1)\n// limit(L-1)\n";
        assert_eq!(d.lines("src/a.rs", text), BTreeSet::from([1]));
        assert_eq!(d.lines("lib/b.rs", text), BTreeSet::from([2]));
        assert!(d.lines("src/c.rs", text).is_empty());
    }
}
