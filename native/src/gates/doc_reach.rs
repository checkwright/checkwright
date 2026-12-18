// spec: canon-kit/SPEC.md §check-doc-reach — every file of the declared doc set is reached from a
// declared root by a chain of the selected edge kinds
use super::md_refs::{line_link_targets, self_repo_prefix};
use super::spec_pointer::{directive_body, link_path, paragraphs, sites, target};
use crate::exit::Fault;
use crate::knobs::canon_kit::reach_refusals;
use crate::spec;
use crate::walk;
use std::collections::{BTreeSet, HashSet, VecDeque};
use std::path::Path;

const ROOTS: &str = "CANON_KIT_REACH_ROOTS";
const GLOBS: &str = "CANON_KIT_REACH_GLOBS";
const EDGES: &str = "CANON_KIT_REACH_EDGES";
const VALVE: &str = "reach-exempt:";

pub fn run(args: &[String]) -> i32 {
    crate::exit::finish("check-doc-reach", rule(args))
}

#[derive(Default)]
struct Edges {
    link: bool,
    citation: bool,
    directive: bool,
}

struct Graph<'a> {
    root: &'a str,
    tracked: &'a HashSet<String>,
    edges: Edges,
    blob_prefix: String,
    surface: HashSet<String>,
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let root_globs = crate::walk::knob_array(ROOTS).map_err(Fault::refused)?;
    let doc_globs = crate::walk::knob_array(GLOBS).map_err(Fault::refused)?;
    let words = walk::knob_words(EDGES).map_err(Fault::refused)?;
    let refusals = reach_refusals(&root_globs, &doc_globs, &words.join(" "));
    if !refusals.is_empty() {
        return Err(Fault::refused(refusals.join("; ")));
    }
    if doc_globs.is_empty() {
        println!("DOC-REACH: clean (not applicable: no doc set is declared: {} is empty)", GLOBS);
        return Ok(0);
    }
    let tracked: HashSet<String> = crate::listing::tracked(Some(root), &[])
        .map_err(|e| Fault::tool(e.text_or(|_| "git ls-files failed — the tracked set is unknown".to_string())))?
        .into_iter()
        .collect();
    let roots = live_files(root, ROOTS, &root_globs, &tracked)?;
    let docs = live_files(root, GLOBS, &doc_globs, &tracked)?;
    let mut edges = Edges::default();
    for w in &words {
        match w.as_str() {
            "link" => edges.link = true,
            "citation" => edges.citation = true,
            _ => edges.directive = true,
        }
    }
    let blob_prefix = if edges.link {
        self_repo_prefix(&crate::walk::knob_scalar("CANON_KIT_DOCS_BLOB_REF").map_err(Fault::refused)?).map_err(Fault::tool)?
    } else {
        String::new()
    };
    let surface: HashSet<String> = if edges.directive {
        spec::comment_surface(root, false, spec::COMMENT_SURFACE)
            .map_err(Fault::input)?
            .iter()
            .map(|p| rel(root, p))
            .collect()
    } else {
        HashSet::new()
    };
    let graph = Graph { root, tracked: &tracked, edges, blob_prefix, surface };
    let reached = graph.reach(&roots).map_err(Fault::input)?;

    let (mut findings, mut exempt) = (Vec::new(), 0usize);
    for doc in docs.iter().filter(|d| !reached.contains(*d)) {
        let text = spec::read_text(&Path::new(root).join(doc)).map_err(|e| Fault::input(format!("cannot read {}: {}", doc, e)))?;
        match valve(&text, spec::ValveText::of(doc)) {
            Some(true) => exempt += 1,
            Some(false) => findings.push(format!("{}: reached from no root (its reach-exempt valve carries no reason)", doc)),
            None => findings.push(format!("{}: reached from no root", doc)),
        }
    }
    if !findings.is_empty() {
        println!("check-doc-reach: {} doc(s) of the declared set no chain of {} reaches from a root:", findings.len(), words.join("+"));
        for f in &findings {
            println!("  {}", f);
        }
        println!("  help: link it from the doc that owns its subject, or mark it `{} <reason>`.", VALVE);
        return Ok(1);
    }
    println!(
        "DOC-REACH: clean ({} doc(s), every one reached from {} root(s) over {}; {} exempt)",
        docs.len(),
        roots.len(),
        words.join("+"),
        exempt
    );
    Ok(0)
}

// spec: canon-kit/SPEC.md §check-doc-reach — a root or doc glob matching no tracked file refuses,
// since a missing root would read every doc as unreached and a dead doc glob would hold nothing
fn live_files(root: &str, knob: &str, globs: &[String], tracked: &HashSet<String>) -> Result<Vec<String>, Fault> {
    let mut out: Vec<String> = Vec::new();
    for g in globs {
        let hit = files(root, std::slice::from_ref(g), tracked).map_err(Fault::input)?;
        if hit.is_empty() {
            return Err(Fault::refused(format!("{} glob '{}' matches no tracked file", knob, g)));
        }
        out.extend(hit);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

fn files(root: &str, globs: &[String], tracked: &HashSet<String>) -> Result<Vec<String>, String> {
    let prune = walk::prune_dirs()?;
    let mut out: Vec<String> = walk::glob_files_pruned(Path::new(root), globs, &prune)?
        .into_iter()
        .filter(|p| p.is_file())
        .map(|p| rel(root, &p.display().to_string()))
        .filter(|r| tracked.contains(r))
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

fn rel(root: &str, p: &str) -> String {
    spec::strip_dot_slash(walk::rel_under(root, p).unwrap_or(p))
}

// spec: canon-kit/SPEC.md §check-doc-reach — the valve on any line outside a fence: Some(true) where
// one carries a reason, Some(false) where every one is reasonless
fn valve(text: &str, kind: spec::ValveText) -> Option<bool> {
    let mut fence = spec::Fence::default();
    let mut seen: Option<bool> = None;
    for line in text.lines() {
        if fence.delimits(line) || fence.is_open() {
            continue;
        }
        if let Some(reason) = spec::valve_reason(line, VALVE, kind) {
            seen = Some(seen.unwrap_or(false) || !reason.is_empty());
        }
    }
    seen
}

impl Graph<'_> {
    // spec: canon-kit/SPEC.md §check-doc-reach — breadth-first from the roots through every reached
    // tracked file, inside the doc set or not
    fn reach(&self, roots: &[String]) -> Result<BTreeSet<String>, String> {
        let mut reached: BTreeSet<String> = roots.iter().cloned().collect();
        let mut queue: VecDeque<String> = roots.iter().cloned().collect();
        while let Some(f) = queue.pop_front() {
            for t in self.out_edges(&f)? {
                if reached.insert(t.clone()) {
                    queue.push_back(t);
                }
            }
        }
        Ok(reached)
    }

    fn out_edges(&self, rel: &str) -> Result<Vec<String>, String> {
        let markdown = rel.ends_with(".md") && (self.edges.link || self.edges.citation);
        let directive = self.edges.directive && self.surface.contains(rel);
        if !markdown && !directive {
            return Ok(Vec::new());
        }
        let text = spec::read_text(&Path::new(self.root).join(rel)).map_err(|e| format!("cannot read {}: {}", rel, e))?;
        let mut out: Vec<String> = Vec::new();
        if markdown && self.edges.link {
            out.extend(self.links(rel, &text));
        }
        if markdown && self.edges.citation {
            out.extend(self.citations(rel, &text));
        }
        if directive {
            out.extend(self.directives(&text));
        }
        Ok(out)
    }

    // spec: canon-kit/SPEC.md §check-doc-reach — check-md-refs' extractor outside fences, a self-repo
    // blob link read as the path it names, and a directory reaching its tracked README.md alone
    fn links(&self, rel: &str, text: &str) -> Vec<String> {
        let mut targets: Vec<String> = Vec::new();
        let mut fence = spec::Fence::default();
        for line in text.lines() {
            if fence.delimits(line) || fence.is_open() {
                continue;
            }
            line_link_targets(line, &mut targets);
        }
        targets
            .iter()
            .filter_map(|t| match t.strip_prefix(self.blob_prefix.as_str()).filter(|_| !self.blob_prefix.is_empty()) {
                Some(rest) => link_path("", rest),
                None => link_path(rel, t),
            })
            .filter_map(|p| {
                if self.file(&p) {
                    return Some(p);
                }
                // consumer-value-exempt: the directory-target reading the gate's SPEC section fixes, never a consumer's choice
                let readme = if p.is_empty() { "README.md".to_string() } else { format!("{}/README.md", p) };
                self.file(&readme).then_some(readme)
            })
            .collect()
    }

    // spec: canon-kit/SPEC.md §check-doc-reach — the path-qualified and link-qualified § forms, as
    // check-spec-pointer's prose pass reads them over the fence-skipped paragraph join
    fn citations(&self, rel: &str, text: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for para in paragraphs(text) {
            for site in sites(&para.joined) {
                let path = match (site.path, site.link) {
                    (Some((_, p)), _) => Some(p),
                    (None, Some((_, t))) => link_path(rel, &t),
                    (None, None) => None,
                };
                out.extend(path.filter(|p| self.file(p)));
            }
        }
        out
    }

    fn directives(&self, text: &str) -> Vec<String> {
        text.lines()
            .filter_map(directive_body)
            .filter_map(|body| body.split_once(':').map(|(_, after)| target(after).0))
            .filter(|p| self.file(p))
            .collect()
    }

    fn file(&self, rel: &str) -> bool {
        self.tracked.contains(rel) && Path::new(self.root).join(rel).is_file()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracked(names: &[&str]) -> HashSet<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    fn scratch(tag: &str, files: &[(&str, &str)]) -> (String, crate::scratch::Scratch) {
        let base = crate::scratch::temp(format!("checkwright-doc-reach-{}.{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for (name, body) in files {
            let p = base.join(name);
            std::fs::create_dir_all(p.parent().expect("a parent")).expect("mkdir");
            std::fs::write(p, body).expect("write");
        }
        (base.display().to_string(), base)
    }

    fn graph<'a>(root: &'a str, t: &'a HashSet<String>, surface: &[&str]) -> Graph<'a> {
        Graph {
            root,
            tracked: t,
            edges: Edges { link: true, citation: true, directive: true },
            blob_prefix: "https://example.invalid/o/r/blob/master/".to_string(),
            surface: surface.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn a_root_or_doc_glob_matching_no_tracked_file_refuses() {
        let _knobs = crate::knobenv::lock();
        let (root, _scratch) = scratch("roots", &[("CLAUDE.md", "x\n"), ("loose.md", "x\n")]);
        let t = tracked(&["CLAUDE.md"]);
        let globs = |g: &[&str]| g.iter().map(|s| s.to_string()).collect::<Vec<String>>();
        for knob in [ROOTS, GLOBS] {
            assert_eq!(live_files(&root, knob, &globs(&["CLAUDE.md"]), &t).ok(), Some(vec!["CLAUDE.md".to_string()]));
            for dead in ["loose.md", "absent/*.md"] {
                let e = live_files(&root, knob, &globs(&["CLAUDE.md", dead]), &t).expect_err("a dead glob refuses");
                assert_eq!(e.status(), 2);
                assert!(e.to_string().contains(&format!("{} glob '{}' matches no tracked file", knob, dead)), "{}", e);
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn each_edge_kind_reaches_and_a_mention_or_a_fence_does_not() {
        let _knobs = crate::knobenv::lock();
        let files = [
            ("CLAUDE.md", "See [a](kit/a.md) and [the kit](kit/).\n```\n[f](fenced.md)\n```\nAlso mention.md.\n"),
            ("kit/a.md", "The rule is b.md §Rule.\n[s](https://example.invalid/o/r/blob/master/src/x.sh#L1)\n"),
            ("kit/README.md", "x\n"),
            ("b.md", "# Rule\n"),
            ("src/x.sh", "# spec: c.md §Here — a directive\n"),
            ("c.md", "x\n"),
            ("fenced.md", "x\n"),
            ("mention.md", "x\n"),
        ];
        let (root, _scratch) = scratch("edges", &files);
        let t = tracked(&files.iter().map(|(n, _)| *n).collect::<Vec<&str>>());
        let reached = graph(&root, &t, &["src/x.sh"]).reach(&["CLAUDE.md".to_string()]).expect("the walk reads");
        let _ = std::fs::remove_dir_all(&root);
        let got: Vec<&str> = reached.iter().map(String::as_str).collect();
        assert_eq!(got, vec!["CLAUDE.md", "b.md", "c.md", "kit/README.md", "kit/a.md", "src/x.sh"]);
    }

    #[test]
    fn a_reasonless_valve_exempts_nothing() {
        let md = spec::ValveText::Markdown;
        assert_eq!(valve("<!-- reach-exempt: a fixture's prose -->\n", md), Some(true));
        assert_eq!(valve("<!-- reach-exempt: -->\n", md), Some(false));
        assert_eq!(valve("```\n<!-- reach-exempt: fenced -->\n```\n", md), None);
    }

    // spec: canon-kit/SPEC.md §check-doc-reach — a markdown doc naming the valve in inline code
    // mentions it, where any other doc's line is read whole
    #[test]
    fn a_valve_in_inline_code_is_a_mention_on_markdown() {
        let doc = "Mark a doc with `<!-- reach-exempt: <reason> -->`.\n";
        assert_eq!(valve(doc, spec::ValveText::Markdown), None);
        assert_eq!(valve(doc, spec::ValveText::Whole), Some(true));
        assert_eq!(valve("`reach-exempt:` <!-- reach-exempt: kept -->\n", spec::ValveText::Markdown), Some(true));
    }
}
