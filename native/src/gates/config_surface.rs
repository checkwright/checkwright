// spec: gate-sdk/SPEC.md §check-config-surface — each owner declares one config file, and a retiring
// file gains no key
use crate::exit::Fault;
use crate::knobfile::{self, Form};
use crate::{since_base, walk};
use std::path::Path;

const NAME: &str = "check-config-surface";
const USAGE: &str = "usage: check-config-surface [--base <ref>]";
pub const DECLARED: &str = "GATE_SDK_CONFIG_DECLARED";
pub const RETIRING: &str = "GATE_SDK_CONFIG_RETIRING";
pub const BASELINE: &str = "GATE_SDK_CONFIG_BASELINE";
pub const SWEEP: &str = "GATE_SDK_CONFIG_SWEEP";
pub const HOLD: &str = "GATE_SDK_CONFIG_BASELINE_HOLD";
pub const FORMATS: &[&str] = &["kv", "knobs", "tsv", "lines"];

pub fn run(args: &[String]) -> i32 {
    match inner(args) {
        Ok(code) => code,
        Err(fault) => {
            let fault = fault.prefixed(NAME);
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §check-config-surface — a retiring file's tracked path, its owner and the
// format its keys are read in; the value splits at its last blank, since an owner label may hold one
// and no format name does
#[derive(Debug, PartialEq)]
struct Retiring {
    path: String,
    owner: String,
    format: String,
}

fn retiring(pairs: &[(String, String)]) -> Vec<Retiring> {
    pairs
        .iter()
        .map(|(path, v)| {
            let (owner, format) = v.trim().rsplit_once(' ').map(|(o, f)| (o.trim(), f.trim())).unwrap_or((v.trim(), ""));
            Retiring { path: path.clone(), owner: owner.to_string(), format: format.to_string() }
        })
        .collect()
}

// spec: gate-sdk/SPEC.md §check-config-surface — a baseline element opens with a retiring path and a
// blank, the rest verbatim its key; the longest such path wins
fn split_baseline<'a>(element: &'a str, paths: &[&str]) -> Option<(&'a str, &'a str)> {
    crate::knobs::split_at_head(element, paths, ' ')
}

// spec: gate-sdk/SPEC.md §check-config-surface — the knob-file line that set one element: a keyed
// element by its key, an indexed one by its value
fn line_in(text: &str, path: &str, knob: &str, key: Option<&str>, element: &str) -> Option<String> {
    crate::knobfile::parse(text, path).ok()?.into_iter().find_map(|e| {
        let hit = e.name == knob
            && match (&e.form, key) {
                (crate::knobfile::Form::Keyed(k), Some(want)) => k == want,
                (crate::knobfile::Form::Indexed, None) => e.value == element,
                _ => false,
            };
        hit.then(|| format!("{}:{}: ", path, e.lno))
    })
}

// spec: gate-sdk/SPEC.md §check-config-surface — the local layer first, since it replaces a knob
// whole; an element no knob file set carries no line
fn locate(knob: &str, key: Option<&str>, element: &str) -> String {
    let kit = &crate::knobs::gate_sdk::KIT;
    [kit.layer_path(true), kit.layer_path(false)]
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok().and_then(|text| line_in(&text, path, knob, key, element)))
        .unwrap_or_default()
}

// spec: gate-sdk/SPEC.md §check-config-surface — the declaration's exit-2 refusals, shared by the
// knob validator and the member, each naming its knob and line
pub fn refusals(declared: &[(String, String)], retiring_pairs: &[(String, String)], baseline: &[String]) -> Vec<String> {
    let mut errs = Vec::new();
    for r in retiring(retiring_pairs) {
        let at = locate(RETIRING, Some(&r.path), "");
        if r.format.is_empty() || !FORMATS.contains(&r.format.as_str()) {
            errs.push(format!(
                "{}{}[{}] = {} {}: the value is not `<owner> <format>`, the format one of {}",
                at,
                RETIRING,
                r.path,
                r.owner,
                r.format,
                FORMATS.join(", ")
            ));
        }
        if !declared.iter().any(|(o, _)| *o == r.owner) {
            errs.push(format!("{}{}[{}]: owner '{}' is no {} key", at, RETIRING, r.path, r.owner, DECLARED));
        }
        if declared.iter().any(|(_, p)| *p == r.path) {
            errs.push(format!("{}{}[{}]: the path is both declared and retiring", at, RETIRING, r.path));
        }
    }
    let paths: Vec<&str> = retiring_pairs.iter().map(|(p, _)| p.as_str()).collect();
    for el in baseline {
        if split_baseline(el, &paths).is_none() {
            errs.push(format!("{}{}[] = {}: the element opens with no {} path and a blank", locate(BASELINE, None, el), BASELINE, el, RETIRING));
        }
    }
    errs
}

// spec: gate-sdk/SPEC.md §check-config-surface — the formats: blank and `#` lines skipped, one key
// from every other line, `None` for a skipped line, `Err` for a line the format cannot key
fn key_of(format: &str, line: &str, path: &str, lno: usize) -> Result<Option<String>, String> {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') {
        return Ok(None);
    }
    match format {
        "kv" => {
            let body = t.strip_prefix("export ").map(str::trim_start).unwrap_or(t);
            body.split_once('=').map(|(k, _)| Some(k.trim().to_string())).ok_or_else(|| "a kv line with no `=`".to_string())
        }
        "knobs" => match crate::knobfile::parse_line(line, path, lno) {
            Ok(Some(e)) => Ok(Some(match e.form {
                crate::knobfile::Form::Keyed(k) => format!("{}[{}]", e.name, k),
                _ => e.name,
            })),
            Ok(None) => Ok(None),
            Err(_) => Err("a line outside the knob-file grammar".to_string()),
        },
        "tsv" => Ok(Some(line.split('\t').next().unwrap_or("").trim().to_string())),
        _ => Ok(Some(t.to_string())),
    }
}

// spec: gate-sdk/SPEC.md §check-config-surface — the hold takes its two values only, so a misspelt
// `base` refuses rather than reads as `off`
pub fn hold_refusal(value: &str) -> Option<String> {
    (!matches!(value, "off" | "base")).then(|| format!("{} must be off|base (got '{}')", HOLD, value))
}

// spec: gate-sdk/SPEC.md §check-config-surface — each path retiring at the merge base with the keys
// its baseline held there, split by that commit's own retiring paths
#[derive(Debug, PartialEq)]
struct Held {
    top: String,
    commit: String,
    files: Vec<(String, Vec<String>)>,
}

impl Held {
    fn keys(&self, path: &str) -> Option<&[String]> {
        self.files.iter().find(|(p, _)| p == path).map(|(_, keys)| keys.as_slice())
    }
}

fn held_in(text: &str, path: &str) -> Result<Vec<(String, Vec<String>)>, String> {
    let entries = knobfile::parse(text, path)?;
    if let Some(e) = entries.iter().find(|e| e.name == BASELINE && matches!(e.form, Form::Reference(_))) {
        return Err(format!("{}:{}: {} takes a reference line, whose elements that commit's file does not hold", path, e.lno, BASELINE));
    }
    if let Some(e) = entries.iter().find(|e| e.name == RETIRING && !matches!(e.form, Form::Keyed(_))) {
        return Err(format!("{}:{}: {} takes a line with no path as its key, so that commit's file does not say what it retires", path, e.lno, RETIRING));
    }
    let retiring: Vec<&str> = entries
        .iter()
        .filter(|e| e.name == RETIRING)
        .filter_map(|e| match &e.form {
            Form::Keyed(k) => Some(k.as_str()),
            _ => None,
        })
        .collect();
    let keys: Vec<(&str, &str)> = entries
        .iter()
        .filter(|e| e.name == BASELINE && e.form == Form::Indexed)
        .filter_map(|e| split_baseline(&e.value, &retiring))
        .collect();
    Ok(retiring
        .iter()
        .map(|p| (p.to_string(), keys.iter().filter(|(q, _)| q == p).map(|(_, k)| k.to_string()).collect()))
        .collect())
}

// spec: gate-sdk/SPEC.md §check-config-surface — a locator as the tree spells it: folded, under the
// ancestor that is the work tree's root, which a link to the root also spells. `None` is a path
// outside the tree, or one whose `..` after a link folds to another file than the run reads
fn in_tree(top: &str, locator: &str) -> Result<Option<String>, Fault> {
    let windows = cfg!(windows);
    let here = walk::cwd().map_err(Fault::tool)?;
    let spelled = walk::lexical_on(&here, locator, windows);
    let root = walk::canonicalize(top);
    let folds_elsewhere = |a: &Path| walk::canonicalize(a) != walk::canonicalize(walk::lexical_on(&here, &a.display().to_string(), windows));
    if root.is_none() || Path::new(&here).join(locator).ancestors().any(folds_elsewhere) {
        return Ok(None);
    }
    let named = Path::new(&spelled).ancestors().skip(1).filter(|a| walk::canonicalize(a) == root).last();
    Ok(named.and_then(|a| walk::rel_under_on(&a.display().to_string(), &spelled, windows)).map(str::to_string))
}

// spec: gate-sdk/SPEC.md §check-config-surface — a merge base with no knob file is refused, so a
// lookup that misses is never a pass
fn held(base_ref: Option<&str>, knob_file: &str) -> Result<Held, Fault> {
    let base = since_base::resolve(base_ref, None)?;
    let commit = base.short().to_string();
    let none_at = |asked: &str| {
        Fault::refused(format!(
            "merge base {} has no gate-sdk knob file at {} — spell the real path where the locator goes through a link, turn {} on in a change whose merge base has that file, or set it off for the one change that adds, moves or renames the gates directory",
            commit, asked, HOLD
        ))
    };
    let path = in_tree(&base.top, knob_file)?.ok_or_else(|| none_at(&format!("{}, which names no path in the work tree", knob_file)))?;
    let refused = |why: String| Fault::refused(format!("the knob file at merge base {}: {}", commit, why));
    match base.mode(&path)?.as_deref() {
        None => return Err(none_at(&path)),
        Some(since_base::LINK) => return Err(refused(format!("{} is a symbolic link, which holds no declaration", path))),
        Some(_) => {}
    }
    let files = held_in(&String::from_utf8_lossy(&base.blob(&path)?), &path).map_err(refused)?;
    Ok(Held { commit, top: base.top, files })
}

fn parse_args(args: &[String]) -> Result<Option<&str>, Fault> {
    match args {
        [] => Ok(None),
        [flag, r] if flag == "--base" && !r.is_empty() => Ok(Some(r)),
        [flag, ..] if flag == "--base" => Err(Fault::usage(format!("--base takes one ref — {}", USAGE))),
        [other, ..] => Err(Fault::usage(format!("unexpected argument {} — {}", other, USAGE))),
    }
}

fn knob_map(name: &str) -> Result<Vec<(String, String)>, Fault> {
    walk::knob_map(name).map_err(Fault::refused)
}

fn knob_array(name: &str) -> Result<Vec<String>, Fault> {
    walk::knob_array(name).map_err(Fault::refused)
}

fn inner(args: &[String]) -> Result<i32, Fault> {
    let base_ref = parse_args(args)?;
    let holds = walk::knob_scalar(HOLD).map_err(Fault::refused)? == "base";
    if base_ref.is_some() && !holds {
        return Err(Fault::usage(format!("--base is read only where {} is base — {}", HOLD, USAGE)));
    }
    let declared = knob_map(DECLARED)?;
    let retiring_pairs = knob_map(RETIRING)?;
    let baseline = knob_array(BASELINE)?;
    let sweep = knob_array(SWEEP)?;
    let errs = refusals(&declared, &retiring_pairs, &baseline);
    if !errs.is_empty() {
        return Err(Fault::refused(errs.join("\n")));
    }
    let knob_file = crate::knobs::gate_sdk::KIT.layer_path(false);
    let hold = if holds { Some(held(base_ref, &knob_file)?) } else { None };
    if declared.is_empty() && hold.is_none() {
        println!("CONFIG-SURFACE: clean (not applicable: {} declares no file, so the gate is off)", DECLARED);
        return Ok(0);
    }
    // spec: gate-sdk/SPEC.md §check-config-surface — under the hold a run from a subdirectory judges
    // the paths a run from the root does
    let top = hold.as_ref().map(|h| h.top.as_str());
    let tracked = crate::listing::tracked_files(top, &[]).map_err(|e| Fault::tool(e.text()))?;
    let retiring = retiring(&retiring_pairs);
    let mut findings: Vec<String> = Vec::new();
    let mut held_note = String::new();
    if let Some(h) = &hold {
        let live: Vec<&str> = h.files.iter().map(|(p, _)| p.as_str()).filter(|p| tracked.iter().any(|t| t == p)).collect();
        for p in live.iter().filter(|p| !retiring.iter().any(|r| r.path == **p)) {
            findings.push(format!("{}: {} was retiring at {} and is still tracked — list it again, or remove the file", knob_file, p, h.commit));
        }
        held_note = format!("{} file(s) held to merge base {}", live.len(), h.commit);
    }
    if declared.is_empty() && findings.is_empty() {
        println!("CONFIG-SURFACE: clean (not applicable: {} declares no file, so the gate is off; {})", DECLARED, held_note);
        return Ok(0);
    }

    for (owner, path) in &declared {
        if !tracked.contains(path) {
            findings.push(format!("{}: {}[{}] names {}, which is not tracked — drop the line", knob_file, DECLARED, owner, path));
        }
    }
    let paths: Vec<&str> = retiring.iter().map(|r| r.path.as_str()).collect();
    let mut keys_held = 0usize;
    for r in &retiring {
        let decl = declared.iter().find(|(o, _)| *o == r.owner).map(|(_, p)| p.as_str()).unwrap_or("");
        if !tracked.contains(&r.path) {
            findings.push(format!("{}: {}[{}] names a path that is not tracked — drop the line", knob_file, RETIRING, r.path));
            continue;
        }
        let base: Vec<&str> = baseline.iter().filter_map(|el| split_baseline(el, &paths)).filter(|(p, _)| *p == r.path).map(|(_, k)| k).collect();
        keys_held += base.len();
        let text = std::fs::read_to_string(std::path::Path::new(top.unwrap_or("")).join(&r.path)).map_err(|e| Fault::input(format!("cannot read {}: {}", r.path, e)))?;
        let mut held: Vec<String> = Vec::new();
        let fixed = hold.as_ref().and_then(|h| h.keys(&r.path).map(|keys| (keys, h.commit.as_str())));
        for (i, line) in knobfile::lines(&text).enumerate() {
            match key_of(&r.format, line, &r.path, i + 1) {
                Ok(Some(k)) => {
                    if let Some((_, at)) = fixed.filter(|(keys, _)| !keys.contains(&k)) {
                        findings.push(format!(
                            "{}:{}: key '{}' is not in the baseline retiring {} had at {} — put it in {} (owner {})",
                            r.path,
                            i + 1,
                            k,
                            r.path,
                            at,
                            decl,
                            r.owner
                        ));
                    } else if !base.contains(&k.as_str()) {
                        findings.push(format!("{}:{}: key '{}' is new to retiring {} — put it in {} (owner {})", r.path, i + 1, k, r.path, decl, r.owner));
                    }
                    held.push(k);
                }
                Ok(None) => {}
                Err(why) => findings.push(format!("{}:{}: {} — key the line as {} reads it, or move it into {} (owner {})", r.path, i + 1, why, r.format, decl, r.owner)),
            }
        }
        for k in base.iter().filter(|k| !held.iter().any(|h| h == *k)) {
            findings.push(format!("{}: baseline key '{}' of {} is gone from it — drop the line", knob_file, k, r.path));
        }
    }
    let mut swept = 0usize;
    if !sweep.is_empty() {
        let prune = walk::prune_dirs().map_err(Fault::refused)?;
        let decls: Vec<&str> = declared.iter().map(|(_, p)| p.as_str()).collect();
        for f in tracked.iter().filter(|f| !walk::path_pruned(f, &prune) && sweep.iter().any(|g| walk::pattern_match(g, f))) {
            swept += 1;
            if !decls.contains(&f.as_str()) && !paths.contains(&f.as_str()) {
                findings.push(format!(
                    "{}: config file with no declared owner — move its keys into a declared file ({}), or declare it retiring with its keys as a baseline",
                    f,
                    decls.join(", ")
                ));
            }
        }
    }
    if !findings.is_empty() {
        for f in &findings {
            println!("{}", f);
        }
        println!("  help: apply each line's remedy, then re-run (gate-sdk/SPEC.md §check-config-surface)");
        return Ok(1);
    }
    println!(
        "CONFIG-SURFACE: clean ({} declared file(s), {} retiring file(s), {} baseline key(s), {} swept file(s){}{})",
        declared.len(),
        retiring.len(),
        keys_held,
        swept,
        if held_note.is_empty() { "" } else { ", " },
        held_note
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(ps: &[(&str, &str)]) -> Vec<(String, String)> {
        ps.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn each_format_keys_its_line_and_skips_blank_and_comment_lines() {
        let key = |f: &str, l: &str| key_of(f, l, "x", 1);
        assert_eq!(key("kv", "A=1"), Ok(Some("A".to_string())));
        assert_eq!(key("kv", "export  B = two"), Ok(Some("B".to_string())));
        assert!(key("kv", "no equals here").is_err());
        assert_eq!(key("knobs", "APP_X[owner] = v"), Ok(Some("APP_X[owner]".to_string())));
        assert_eq!(key("knobs", "APP_Y[] = v"), Ok(Some("APP_Y".to_string())));
        assert_eq!(key("knobs", "APP_Z = v"), Ok(Some("APP_Z".to_string())));
        assert!(key("knobs", "lowercase = v").is_err());
        assert_eq!(key("tsv", "host\tvalue\tmore"), Ok(Some("host".to_string())));
        assert_eq!(key("lines", "  example.org  "), Ok(Some("example.org".to_string())));
        for f in FORMATS {
            assert_eq!(key(f, "   "), Ok(None), "{}", f);
            assert_eq!(key(f, "  # note"), Ok(None), "{}", f);
        }
    }

    #[test]
    fn a_baseline_element_splits_at_its_longest_retiring_path() {
        let paths = ["a.conf", "a.conf.d/b.conf"];
        assert_eq!(split_baseline("a.conf KEY", &paths), Some(("a.conf", "KEY")));
        assert_eq!(split_baseline("a.conf.d/b.conf K V", &paths), Some(("a.conf.d/b.conf", "K V")));
        assert_eq!(split_baseline("other.conf KEY", &paths), None);
        assert_eq!(split_baseline("a.conf", &paths), None);
    }

    // spec: gate-sdk/SPEC.md §check-config-surface — the exit-2 refusals, a case no fixture can hold
    // since a `bad/` case exits 1
    #[test]
    fn a_malformed_declaration_is_refused_naming_its_knob() {
        let declared = pairs(&[("app", "main.toml")]);
        assert!(refusals(&declared, &pairs(&[("legacy.conf", "app kv")]), &["legacy.conf A".to_string()]).is_empty());
        let errs = refusals(&declared, &pairs(&[("legacy.conf", "nobody kv")]), &[]);
        assert!(errs.iter().any(|e| e.contains("owner 'nobody' is no GATE_SDK_CONFIG_DECLARED key")), "{:?}", errs);
        let errs = refusals(&declared, &pairs(&[("legacy.conf", "app yaml")]), &[]);
        assert!(errs.iter().any(|e| e.contains("is not `<owner> <format>`")), "{:?}", errs);
        let errs = refusals(&declared, &pairs(&[("main.toml", "app kv")]), &[]);
        assert!(errs.iter().any(|e| e.contains("both declared and retiring")), "{:?}", errs);
        let errs = refusals(&declared, &pairs(&[("legacy.conf", "app kv")]), &["other.conf A".to_string()]);
        assert!(errs.iter().any(|e| e.starts_with("GATE_SDK_CONFIG_BASELINE[] = other.conf A")), "{:?}", errs);
        let declared = pairs(&[("app main", "main.toml")]);
        assert!(refusals(&declared, &pairs(&[("legacy.conf", "app main kv")]), &[]).is_empty());
    }

    #[test]
    fn the_hold_splits_the_merge_bases_elements_by_its_own_retiring_paths() {
        let text = "GATE_SDK_CONFIG_RETIRING[a] = app lines\nGATE_SDK_CONFIG_BASELINE[] = a b C\nGATE_SDK_CONFIG_BASELINE[] = a D\n";
        let read = |text: &str| Held { top: String::new(), commit: String::new(), files: held_in(text, "k.knobs").unwrap() };
        let h = read(text);
        assert_eq!(h.keys("a"), Some(&["b C".to_string(), "D".to_string()][..]));
        assert_eq!(h.keys("a b"), None);
        let both = format!("GATE_SDK_CONFIG_RETIRING[a b] = app lines\n{}", text);
        let h = read(&both);
        assert_eq!((h.keys("a"), h.keys("a b")), (Some(&["D".to_string()][..]), Some(&["C".to_string()][..])));
        let e = held_in("GATE_SDK_CONFIG_BASELINE[] <- GATE_SDK_CONFIG_SWEEP\n", "k.knobs").unwrap_err();
        assert!(e.starts_with("k.knobs:1: "), "{}", e);
        for line in [" = a=app kv", "[] = a=app kv", "[] <- X"] {
            let e = held_in(&format!("{}{}{}\n", text, RETIRING, line), "k.knobs").unwrap_err();
            assert!(e.starts_with("k.knobs:4: GATE_SDK_CONFIG_RETIRING takes a line with no path as its key"), "{}", e);
        }
        assert!(held_in("not a knob line\n", "k.knobs").is_err());
    }

    #[test]
    fn a_refusal_names_the_knob_file_line_that_set_its_element() {
        let text = "# note\nGATE_SDK_CONFIG_RETIRING[legacy.conf] = app kv\nGATE_SDK_CONFIG_BASELINE[] = other.conf A\n";
        assert_eq!(line_in(text, "k.knobs", RETIRING, Some("legacy.conf"), ""), Some("k.knobs:2: ".to_string()));
        assert_eq!(line_in(text, "k.knobs", BASELINE, None, "other.conf A"), Some("k.knobs:3: ".to_string()));
        assert_eq!(line_in(text, "k.knobs", RETIRING, Some("other.conf"), ""), None);
    }
}
