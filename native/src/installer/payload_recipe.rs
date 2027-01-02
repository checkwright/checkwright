// spec: installer/SPEC.md §Payload recipes — the crate's owner of the package's `recipes/`: each
// named recipe's seam lines and the gates it drops, read as data, so no gate or toolkit name enters
// the crate.
use super::{profile, recipe, refuse, Refusal};
use crate::{exit, proc, programs, sarif};
use std::collections::BTreeSet;
use std::path::Path;

pub const DIR: &str = "recipes";
const UNREGISTER: &str = "unregister.list";
// spec: installer/SPEC.md §The gate binary — the one seam every profile writes and no kit template
// seeds: the placement op writes it on every install
pub const PLACEMENT_SEAM: &str = "gate-sdk-config.knobs";

#[derive(Debug)]
pub struct Recipe {
    pub name: String,
    pub knobs: Vec<(String, Vec<String>)>,
    pub drops: Vec<String>,
}

// spec: installer/SPEC.md §Payload recipes — a line opening with `#` is commentary in both kinds of
// file, and a blank line carries nothing
fn lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(String::from)
        .collect()
}

pub fn available(pkg_root: &Path) -> Vec<String> {
    let mut out: Vec<String> = crate::walk::list_dir(&pkg_root.join(DIR))
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, is_dir)| *is_dir)
        .map(|(name, _)| name)
        .collect();
    out.sort();
    out
}

// spec: installer/SPEC.md §Payload recipes — two kinds of file are read and any other file is not
fn read(pkg_root: &Path, name: &str) -> Option<Recipe> {
    let dir = pkg_root.join(DIR).join(name);
    if name.is_empty() || name.contains(['/', '\\']) || !dir.is_dir() {
        return None;
    }
    let mut entries = crate::walk::list_dir(&dir).ok()?;
    entries.sort();
    let mut knobs: Vec<(String, Vec<String>)> = Vec::new();
    let mut drops: Vec<String> = Vec::new();
    for (file, is_dir) in entries {
        if is_dir {
            continue;
        }
        let text = std::fs::read_to_string(dir.join(&file)).unwrap_or_default();
        if file == UNREGISTER {
            drops = lines(&text).iter().map(|l| l.trim().to_string()).collect();
        } else if file.ends_with(".knobs") {
            knobs.push((file, lines(&text)));
        }
    }
    Some(Recipe {
        name: name.to_string(),
        knobs,
        drops,
    })
}

// spec: installer/SPEC.md §Payload recipes — a run passing neither flag re-applies the recorded
// set, and a run passing either replaces it
pub fn names_to_apply(given: Option<&[String]>, recorded: &str) -> Vec<String> {
    match given {
        Some(names) => names.to_vec(),
        None => recorded.split_whitespace().map(String::from).collect(),
    }
}

// spec: installer/SPEC.md §Payload recipes — the first refusal: a name the package does not carry
pub fn resolve(pkg_root: &Path, names: &[String]) -> Result<Vec<Recipe>, Refusal> {
    let mut out: Vec<Recipe> = Vec::new();
    for name in names {
        match read(pkg_root, name) {
            Some(r) => out.push(r),
            None => {
                return Err(refuse(
                    format!("unknown payload recipe: {}", name),
                    format!("payload recipes in this package: {} ", available(pkg_root).join(" ")),
                    exit::REFUSED,
                ))
            }
        }
    }
    Ok(out)
}

// spec: installer/SPEC.md §What init seeds — the seam files a kit set writes: each kit's derived
// config templates, and the gate-sdk seam the placement op writes on every install
pub fn seams_written(payload: &Path, kits: &[String]) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    out.insert(PLACEMENT_SEAM.to_string());
    for kit in kits {
        for (_, dest) in recipe::config_seam_plan(&payload.join(kit), "") {
            out.insert(dest.trim_start_matches('/').to_string());
        }
    }
    out
}

// spec: installer/SPEC.md §Payload recipes — the second refusal: a recipe file naming a seam the
// selected kit set does not write, whose help names the profiles that write every one
pub fn check_seams(pkg_root: &Path, profile_name: &str, kits: &[String], recipes: &[Recipe]) -> Result<(), Refusal> {
    let payload = super::payload_of(pkg_root);
    let written = seams_written(&payload, kits);
    let wanted: BTreeSet<&str> = recipes
        .iter()
        .flat_map(|r| r.knobs.iter().map(|(f, _)| f.as_str()))
        .collect();
    let Some((recipe, file)) = recipes.iter().find_map(|r| {
        r.knobs
            .iter()
            .find(|(f, _)| !written.contains(f))
            .map(|(f, _)| (r.name.as_str(), f.as_str()))
    }) else {
        return Ok(());
    };
    let fit: Vec<String> = profile::names(pkg_root)
        .into_iter()
        .filter(|p| {
            let seams = seams_written(&payload, &profile::kits(pkg_root, p));
            wanted.iter().all(|f| seams.contains(*f))
        })
        .collect();
    Err(refuse(
        format!(
            "payload recipe {} writes {}, which the selected kit set of the {} profile does not seed",
            recipe, file, profile_name
        ),
        format!("choose a profile that seeds every file the recipes write: {} ", fit.join(" ")),
        exit::REFUSED,
    ))
}

// spec: installer/SPEC.md §Payload recipes — every applied recipe's lines for one seam, in
// application order
pub fn lines_for(recipes: &[Recipe], file: &str) -> Vec<String> {
    recipes
        .iter()
        .flat_map(|r| r.knobs.iter().filter(|(f, _)| f == file).flat_map(|(_, l)| l.clone()))
        .collect()
}

pub fn touches(recipes: &[Recipe], file: &str) -> Vec<String> {
    recipes
        .iter()
        .filter(|r| r.knobs.iter().any(|(f, l)| f == file && !l.is_empty()))
        .map(|r| r.name.clone())
        .collect()
}

// spec: installer/SPEC.md §Payload recipes — a seam is its kit template followed by each applied
// recipe's lines for it, never appended after the claim
pub fn compose(template: &str, recipes: &[Recipe], file: &str) -> String {
    let mut out = template.to_string();
    let add = lines_for(recipes, file);
    if add.is_empty() {
        return out;
    }
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    for l in add {
        out.push_str(&l);
        out.push('\n');
    }
    out
}

// spec: installer/SPEC.md §Payload recipes — the third refusal: a composed seam the knob grammar
// refuses, naming every recipe that wrote into it
pub fn check_composed(file: &str, text: &str, recipes: &[Recipe]) -> Result<(), Refusal> {
    crate::knobs::check_seam(file, text).map_err(|why| {
        refuse(
            format!(
                "the payload recipes {} compose a {} the knob grammar refuses: {}",
                touches(recipes, file).join(", "),
                file,
                why
            ),
            "apply the recipes one at a time, or drop the one whose line collides.",
            exit::REFUSED,
        )
    })
}

pub fn drops(recipes: &[Recipe]) -> BTreeSet<String> {
    recipes.iter().flat_map(|r| r.drops.iter().cloned()).collect()
}

// spec: installer/SPEC.md §Payload recipes — the registry loses each dropped member; a name it does
// not carry is no finding
pub fn drop_gates(registry: &str, dropped: &BTreeSet<String>) -> String {
    let mut out = String::new();
    for l in registry.lines() {
        let t = l.trim();
        if !t.starts_with('#') && dropped.contains(t) {
            continue;
        }
        out.push_str(l);
        out.push('\n');
    }
    out
}

// spec: installer/SPEC.md §Payload recipes — a kept file is reported, never merged into: the lines
// it lacks, compared as the grammar reads them
pub fn missing(kept: &str, wanted: &[String]) -> Vec<String> {
    let have: BTreeSet<&str> = kept.lines().map(str::trim).collect();
    wanted
        .iter()
        .filter(|w| !have.contains(w.trim()))
        .cloned()
        .collect()
}

pub fn drop_lines(kept_registry: &str, dropped: &BTreeSet<String>, list: &str) -> Vec<String> {
    crate::registry::member_lines(kept_registry)
        .into_iter()
        .filter(|(_, m)| dropped.contains(m.trim()))
        .map(|(n, m)| format!("{} — it still runs until you delete its line, {}:{}", m.trim(), list, n))
        .collect()
}

// spec: installer/SPEC.md §Payload recipes — a retired member: the kept registry and the one init
// last wrote both carry it, this run's does not, and no drop already reports it
pub fn retired(kept: &str, last_written: &str, planned: &str, dropped: &BTreeSet<String>) -> Vec<String> {
    let set = |text: &str| -> BTreeSet<String> {
        crate::registry::members(text).into_iter().map(|m| m.trim().to_string()).collect()
    };
    let (prior, plan) = (set(last_written), set(planned));
    crate::registry::members(kept)
        .into_iter()
        .map(|m| m.trim().to_string())
        .filter(|m| prior.contains(m) && !plan.contains(m) && !dropped.contains(m))
        .collect()
}

// spec: installer/SPEC.md §Payload recipes — an unlisted member: a kept registry init never wrote carries it, this run's does not, and no drop already reports it
pub fn unlisted(kept: &str, planned: &str, dropped: &BTreeSet<String>) -> Vec<String> {
    let plan: BTreeSet<String> = crate::registry::members(planned).into_iter().map(|m| m.trim().to_string()).collect();
    let mut out: Vec<String> = Vec::new();
    for m in crate::registry::members(kept).into_iter().map(|m| m.trim().to_string()) {
        if !plan.contains(&m) && !dropped.contains(&m) && !out.contains(&m) {
            out.push(m);
        }
    }
    out
}

// spec: installer/SPEC.md §Payload recipes — an unlisted member with what `--with-gate` would make of it: `kit` names a payload kit the selection lacks, and a member resolving nowhere or declaring `never` is one `--with-gate` refuses
pub struct Unlisted {
    pub gate: String,
    pub disposition: String,
    pub resolves: bool,
    pub kit: Option<String>,
}

impl Unlisted {
    fn keepable(&self) -> bool {
        self.resolves && self.disposition != "never"
    }

    // spec: installer/SPEC.md §What init seeds — the line a gate gets as it leaves an unedited registry, none where its kit left with it
    pub fn left_line(&self, list: &str) -> Option<String> {
        let keep = if self.keepable() { format!("; --with-gate {} keeps it", self.gate) } else { String::new() };
        self.kit.is_none().then(|| format!("init: {} left {} — this release does not register it by default{}.", self.gate, list, keep))
    }

    fn line(&self) -> String {
        let head = format!("  unlisted: {} — init's registry does not carry it", self.gate);
        if !self.resolves {
            return format!("{}, and no gate by that name ships in this package or your gates directory", head);
        }
        let shown = if self.disposition.is_empty() { String::new() } else { format!(" (# install: {})", self.disposition) };
        match (&self.kit, self.disposition.as_str()) {
            (_, "never") => format!("{}{}, so no install registers it", head, shown),
            (Some(k), _) => format!("{}{}; its kit {} is not selected", head, shown, k),
            (None, _) => format!("{}{}", head, shown),
        }
    }
}

// spec: installer/SPEC.md §Payload recipes — the report a kept seam or registry gets, with the remedy; a retired member pairs with its install disposition, empty when none resolves
pub fn report_kept(file: &str, lines: &[String], gates: &[String], retired: &[(String, String)], unlisted: &[Unlisted]) {
    print!("{}", kept_report(file, lines, gates, retired, unlisted));
}

// spec: installer/SPEC.md §Selecting kits and gates — a kept seam's report, adding a stale line for
// each packaged kit its `GATE_SDK_KIT_DIRS` declares outside the selection
pub fn report_kept_seam(file: &str, lines: &[String], stale: &[String]) {
    print!("{}", kept_report_with(file, lines, &[], &[], &[], stale));
}

// spec: installer/SPEC.md §Selecting kits and gates — the packaged kits a kept seam's
// `GATE_SDK_KIT_DIRS` declares outside the selection, in the line's order; a root no package kit
// names is the consumer's own and never one
pub fn stale_kit_dirs(kept: &str, file: &str, packaged: &[String], kits: &[String]) -> Vec<String> {
    let entries = crate::knobfile::parse(kept, file).unwrap_or_default();
    let Some(line) = entries.into_iter().rfind(|e| e.name == "GATE_SDK_KIT_DIRS" && e.form == crate::knobfile::Form::Scalar) else {
        return Vec::new();
    };
    line.value
        .split_whitespace()
        .map(|w| w.trim_end_matches('/'))
        .filter(|w| packaged.iter().any(|k| k == w) && !kits.iter().any(|k| k == w))
        .map(String::from)
        .collect()
}

// spec: installer/SPEC.md §Payload recipes — the new members' report: a heading, a line per member
// with its result, and the remedy
pub fn new_members_report(file: &str, measured: &[(String, String)]) -> String {
    if measured.is_empty() {
        return String::new();
    }
    let mut out = format!("\n{} new gate(s) {} does not register, measured on this tree:\n", measured.len(), file);
    for (g, result) in measured {
        out.push_str(&format!("  {} — {}\n", g, result));
    }
    out.push_str("  help: register a gate by naming it on its own line, or leave it out.\n");
    out
}

// spec: installer/SPEC.md §Payload recipes — one member run alone through the sole-name door by the
// binary named, with no terminal: its record, else why it has none; the SARIF locator is blanked, so
// a measurement never overwrites a battery's log
pub fn measure(root: &Path, binary: &Path, gate: &str) -> String {
    let bin = programs::CHECKWRIGHT_GATES.at(binary.to_string_lossy().into_owned());
    let env = [(sarif::KNOB.to_string(), String::new())];
    match proc::run_with_env_in(&bin, &["--run", "--json", "--only", gate], &env, Some(root)) {
        Err(_) => "not measured: the gate binary did not start".to_string(),
        Ok(out) => {
            member_result(out.streams().0, gate).unwrap_or_else(|| format!("not measured: exit {}", out.reported_code()))
        }
    }
}

// spec: installer/SPEC.md §Payload recipes — the member's record in the run's JSON document
fn member_result(json: &[u8], gate: &str) -> Option<String> {
    let doc: serde_json::Value = serde_json::from_slice(json).ok()?;
    let member = doc.get("members")?.as_array()?.iter().find(|m| m.get("name").and_then(|n| n.as_str()) == Some(gate))?;
    Some(format!("{}, exit {}", member.get("kind")?.as_str()?, member.get("exit")?.as_i64()?))
}

// spec: installer/SPEC.md §Payload recipes — a member's record is `<kind>, exit <n>`
pub fn is_record(result: &str) -> bool {
    let Some((kind, code)) = result.split_once(", exit ") else { return false };
    !kind.is_empty() && kind.bytes().all(|b| b.is_ascii_alphabetic()) && !code.is_empty() && code.bytes().all(|b| b.is_ascii_digit())
}

fn kept_report(file: &str, lines: &[String], gates: &[String], retired: &[(String, String)], unlisted: &[Unlisted]) -> String {
    kept_report_with(file, lines, gates, retired, unlisted, &[])
}

fn kept_report_with(
    file: &str,
    lines: &[String],
    gates: &[String],
    retired: &[(String, String)],
    unlisted: &[Unlisted],
    stale: &[String],
) -> String {
    let mut out = String::new();
    if lines.is_empty() && gates.is_empty() && retired.is_empty() && unlisted.is_empty() && stale.is_empty() {
        return out;
    }
    out.push_str(&format!("\n{} is yours, so init's change is not placed there:\n", file));
    for l in lines {
        out.push_str(&format!("  add:  {}\n", l));
    }
    for k in stale {
        out.push_str(&format!("  stale: GATE_SDK_KIT_DIRS names {}, outside the selection\n", k));
    }
    for g in gates {
        out.push_str(&format!("  drop: {}\n", g));
    }
    for (g, disposition) in retired {
        match disposition.as_str() {
            "" => out.push_str(&format!("  retire: {} — init's registry no longer starts it\n", g)),
            d => out.push_str(&format!("  retire: {} — init's registry no longer starts it (# install: {})\n", g, d)),
        }
    }
    for u in unlisted {
        out.push_str(&u.line());
        out.push('\n');
    }
    let mut help = vec!["add or remove the lines by hand".to_string()];
    if !stale.is_empty() {
        help.push("drop a stale kit from GATE_SDK_KIT_DIRS before removing its directory".to_string());
    }
    if !retired.is_empty() {
        help.push("keep a retired gate deliberately with --with-gate <gate>".to_string());
    }
    if unlisted.iter().any(Unlisted::keepable) {
        let kit = if unlisted.iter().any(|u| u.keepable() && u.kit.is_some()) {
            ", adding its kit with --with-kit <kit> where the line names one"
        } else {
            ""
        };
        help.push(format!("keep an unlisted gate with --with-gate <gate> before --force{}", kit));
    }
    out.push_str(&format!("  help: {}, or pass --force to take init's file.\n", help.join(", ")));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> crate::scratch::Scratch {
        let dir = crate::scratch::temp(format!("cw-precipe-{}-{}", tag, std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join(DIR)).expect("cannot make the scratch package");
        dir
    }

    fn write(dir: &Path, rel: &str, body: &str) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().expect("no parent")).expect("cannot make the dir");
        std::fs::write(p, body).expect("cannot write the scratch file");
    }

    #[test]
    fn a_member_record_is_read_from_the_run_document() {
        let doc = br#"{"members":[{"exit":1,"kind":"fail","name":"check-added"}]}"#;
        assert_eq!(member_result(doc, "check-added").as_deref(), Some("fail, exit 1"));
        assert_eq!(member_result(doc, "check-other"), None);
        assert_eq!(member_result(br#"{"error":"refused"}"#, "check-added"), None);
    }

    #[test]
    fn only_a_member_record_is_a_measured_result() {
        assert!(is_record("pass, exit 0"));
        assert!(is_record("notApplicable, exit 0"));
        assert!(is_record("fail, exit 1"));
        for other in ["not measured: exit 3", "", "measured fine", "fail, exit", ", exit 1", "fail, exit 1 and more"] {
            assert!(!is_record(other), "{}", other);
        }
    }

    // spec: installer/SPEC.md §Payload recipes — composition is template then recipe lines in
    // `--recipe` order, commentary and blanks dropped, and a file no recipe names is the template
    #[test]
    fn composition_is_the_template_then_each_recipe_in_order() {
        let dir = scratch("order");
        write(&dir, "recipes/one/canon-config.knobs", "# c\nA_KIT_X[] = one\n\n");
        write(&dir, "recipes/two/canon-config.knobs", "A_KIT_X[] = two\n");
        write(&dir, "recipes/two/notes.md", "A_KIT_X[] = never\n");
        let rs = resolve(&dir, &["two".to_string(), "one".to_string()]).expect("resolved");
        assert_eq!(compose("# t\nB = 1", &rs, "canon-config.knobs"), "# t\nB = 1\nA_KIT_X[] = two\nA_KIT_X[] = one\n");
        assert_eq!(compose("# t\n", &rs, "other.knobs"), "# t\n");
        assert_eq!(touches(&rs, "canon-config.knobs"), vec!["two", "one"]);
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §Payload recipes — an unknown name refuses at exit 2 naming the set
    #[test]
    fn an_unknown_recipe_refuses_naming_those_the_package_carries() {
        let dir = scratch("unknown");
        write(&dir, "recipes/alpha/x.knobs", "");
        let r = resolve(&dir, &["beta".to_string()]).expect_err("an unknown name resolved");
        assert_eq!(r.code, 2);
        assert!(r.message.contains("beta") && r.help.contains("alpha"), "{:?}", r);
        assert!(resolve(&dir, &["../alpha".to_string()]).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §Payload recipes — a recipe file for a seam the profile does not
    // write refuses, and the help names the profiles that write it
    #[test]
    fn a_seam_the_profile_does_not_write_refuses_naming_a_profile_that_does() {
        let dir = scratch("seam");
        for stem in ["a", "b"] {
            write(&dir, &format!("payload/{}-kit/templates/{}-config.knobs", stem, stem), "");
        }
        write(&dir, "profiles.list", "small\ta-kit\n");
        write(&dir, "recipes/r/b-config.knobs", "B_KIT_Y = 1\n");
        write(&dir, "recipes/r/gate-sdk-config.knobs", "G = 1\n");
        let rs = resolve(&dir, &["r".to_string()]).expect("resolved");
        let small = profile::kits(&dir, "small");
        let r = check_seams(&dir, "small", &small, &rs).expect_err("an unwritten seam passed");
        assert_eq!(r.code, 2);
        assert!(r.message.contains("b-config.knobs") && r.help.contains("full") && !r.help.contains("small"), "{:?}", r);
        let full = profile::kits(&dir, "full");
        assert!(check_seams(&dir, "full", &full, &rs).is_ok());
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §Payload recipes — two recipes setting one scalar compose a seam the
    // grammar refuses, and the refusal names both
    #[test]
    fn a_composed_seam_the_grammar_refuses_names_both_recipes() {
        let dir = scratch("grammar");
        write(&dir, "recipes/one/gate-sdk-config.knobs", "GATE_SDK_PRUNE_EXTRA_DIRS = a\n");
        write(&dir, "recipes/two/gate-sdk-config.knobs", "GATE_SDK_PRUNE_EXTRA_DIRS = b\n");
        let both = resolve(&dir, &["one".to_string(), "two".to_string()]).expect("resolved");
        let text = compose("", &both, PLACEMENT_SEAM);
        let r = check_composed(PLACEMENT_SEAM, &text, &both).expect_err("a doubled scalar passed");
        assert_eq!(r.code, 2);
        assert!(r.message.contains("one, two"), "{:?}", r);
        let one = resolve(&dir, &["one".to_string()]).expect("resolved");
        assert!(check_composed(PLACEMENT_SEAM, &compose("", &one, PLACEMENT_SEAM), &one).is_ok());
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §Payload recipes — a kept file lacking the lines is reported with
    // them, and one already carrying every line has nothing to report
    #[test]
    fn a_kept_file_reports_only_the_lines_it_lacks() {
        let wanted = vec!["X[] = a".to_string(), "Y = b".to_string()];
        assert_eq!(missing("# mine\nX[] = a\n", &wanted), vec!["Y = b".to_string()]);
        assert!(missing("X[] = a\n  Y = b\n", &wanted).is_empty());
        let stem = format!("{}-dropped", "check");
        let dropped: BTreeSet<String> = [stem.clone()].into_iter().collect();
        let named = format!("{} — it still runs until you delete its line, l:2", stem);
        assert_eq!(drop_lines(&format!("# h\n{}\n", stem), &dropped, "l"), vec![named]);
        assert!(drop_lines("# h\n", &dropped, "l").is_empty());
        assert_eq!(drop_gates(&format!("# {}\n{}\nkeep\n", stem, stem), &dropped), format!("# {}\nkeep\n", stem));
    }

    // spec: installer/SPEC.md §Payload recipes — a retired member is one the kept and last-written
    // registries carry and this run's does not, a drop excluded
    #[test]
    fn a_retired_member_is_kept_last_written_and_unplanned() {
        let none: BTreeSet<String> = BTreeSet::new();
        assert!(retired("a\n", "a\n", "a\n", &none).is_empty());
        assert_eq!(retired("# h\na\nb\n", "a\nb\n", "a\n", &none), vec!["b".to_string()]);
        let dropped: BTreeSet<String> = ["b".to_string()].into_iter().collect();
        assert!(retired("a\nb\n", "a\nb\n", "a\n", &dropped).is_empty());
        assert_eq!(drop_lines("a\nb\n", &dropped, "l"), vec!["b — it still runs until you delete its line, l:2".to_string()]);
        assert!(retired("a\nmine\n", "a\n", "a\n", &none).is_empty());
        assert!(retired("a\nb\n", "", "", &none).is_empty());
    }

    // spec: installer/SPEC.md §Payload recipes — neither flag re-applies the recorded set; a given
    // set, the empty one `--no-recipe` leaves included, replaces it
    #[test]
    fn the_recorded_set_applies_only_when_no_flag_names_one() {
        assert_eq!(names_to_apply(None, "a b"), vec!["a", "b"]);
        assert!(names_to_apply(None, "").is_empty());
        assert!(names_to_apply(Some(&[]), "a b").is_empty());
        assert_eq!(names_to_apply(Some(&["c".to_string()]), "a b"), vec!["c"]);
    }

    // spec: installer/SPEC.md §Payload recipes — an unlisted member is one the kept registry carries and this run's lacks, a drop reported once as a drop
    #[test]
    fn an_unlisted_member_is_kept_and_not_planned_and_not_dropped() {
        let none: BTreeSet<String> = BTreeSet::new();
        assert_eq!(unlisted("# h\na\nmine\nmine\n", "a\nb\n", &none), vec!["mine".to_string()]);
        let dropped: BTreeSet<String> = ["mine".to_string()].into_iter().collect();
        assert!(unlisted("a\nmine\n", "a\n", &dropped).is_empty());
        assert!(unlisted("a\n", "a\nb\n", &none).is_empty());
    }

    // spec: installer/SPEC.md §Payload recipes — the unlisted remedy is promised only for a member `--with-gate` accepts, and names `--with-kit` only where a line names a kit
    #[test]
    fn the_unlisted_remedy_names_with_gate_only_for_a_member_it_accepts() {
        let u = |gate: &str, disposition: &str, resolves: bool, kit: Option<&str>| Unlisted {
            gate: gate.to_string(),
            disposition: disposition.to_string(),
            resolves,
            kit: kit.map(str::to_string),
        };
        let report = |us: &[Unlisted]| kept_report("g.list", &[], &[], &[], us);
        let selected = report(&[u("check-a", "on-surface", true, None)]);
        assert!(selected.contains("  unlisted: check-a — init's registry does not carry it (# install: on-surface)\n"), "{}", selected);
        assert!(selected.contains("--with-gate <gate> before --force") && !selected.contains("--with-kit"), "{}", selected);
        let other_kit = report(&[u("check-b", "zero-config", true, Some("b-kit"))]);
        assert!(other_kit.contains("its kit b-kit is not selected") && other_kit.contains("--with-kit <kit>"), "{}", other_kit);
        for refused in [u("check-c", "", false, None), u("check-d", "never", true, None)] {
            let r = report(&[refused]);
            assert!(r.contains("  unlisted: ") && !r.contains("--with-gate"), "{}", r);
            assert!(r.contains("help: add or remove the lines by hand, or pass --force to take init's file."), "{}", r);
        }
        assert_eq!(report(&[]), "");
    }

    // spec: installer/SPEC.md §Selecting kits and gates — a kept seam's stale line names each packaged
    // kit its GATE_SDK_KIT_DIRS declares outside the selection, never a consumer's own root
    #[test]
    fn a_kept_seam_names_each_declared_packaged_kit_outside_the_selection() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let packaged = s(&["gate-sdk", "a-kit", "b-kit"]);
        let kept = "GATE_SDK_KIT_DIRS = gate-sdk a-kit/ b-kit my-kit\n";
        let stale = stale_kit_dirs(kept, "c.knobs", &packaged, &s(&["gate-sdk", "a-kit"]));
        assert_eq!(stale, s(&["b-kit"]));
        assert!(stale_kit_dirs("OTHER = b-kit\n", "c.knobs", &packaged, &s(&["gate-sdk"])).is_empty());
        let r = kept_report_with("c.knobs", &[], &[], &[], &[], &stale);
        assert!(r.contains("  stale: GATE_SDK_KIT_DIRS names b-kit, outside the selection\n"), "{}", r);
        assert!(r.contains("drop a stale kit from GATE_SDK_KIT_DIRS before removing its directory"), "{}", r);
        assert_eq!(kept_report_with("c.knobs", &[], &[], &[], &[], &[]), "");
    }
}
