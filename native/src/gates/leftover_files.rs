// spec: gate-sdk/SPEC.md §check-leftover-files — no file in the corpus is a patch, merge or editor
// leftover, a file a tool wrote beside the one it worked on
use crate::exit::Fault;
use crate::walk;
use std::path::Path;

const NAME: &str = "check-leftover-files";
const CLASSES_KNOB: &str = "GATE_SDK_LEFTOVER_CLASSES";

// spec: gate-sdk/SPEC.md §check-leftover-files — the class table, stated in the section beside it;
// a pattern change edits both in one commit
pub const CLASSES: &[(&str, &[&str])] = &[
    ("patch", &["*.orig", "*.rej", "*.porig"]),
    (
        "merge",
        &[
            "*_BACKUP_[0-9]*",
            "*_BASE_[0-9]*",
            "*_LOCAL_[0-9]*",
            "*_REMOTE_[0-9]*",
            "*_LOCAL_LCONFL_[0-9]*",
            "*_REMOTE_RCONFL_[0-9]*",
        ],
    ),
    ("editor", &["*~", ".*.sw[a-p]", ".#*", "#*#"]),
];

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

// spec: gate-sdk/SPEC.md §check-leftover-files — one pattern of the set and the class token its
// finding carries
struct Pattern {
    class: String,
    glob: String,
}

// spec: gate-sdk/SPEC.md §check-leftover-files — a class word outside the three refuses
pub fn class_refusal(words: &[String]) -> Option<String> {
    words.iter().find(|w| !CLASSES.iter().any(|(c, _)| c == w)).map(|w| {
        let known: Vec<&str> = CLASSES.iter().map(|(c, _)| *c).collect();
        format!("{} names an unknown class '{}' — the classes are {}", CLASSES_KNOB, w, known.join(", "))
    })
}

fn patterns(classes: &[String], globs: &[String]) -> Vec<Pattern> {
    let mut out: Vec<Pattern> = Vec::new();
    for (class, pats) in CLASSES.iter().filter(|(c, _)| classes.iter().any(|w| w == c)) {
        out.extend(pats.iter().map(|p| Pattern { class: class.to_uppercase(), glob: p.to_string() }));
    }
    out.extend(globs.iter().map(|g| Pattern { class: "GLOB".to_string(), glob: g.clone() }));
    out
}

// spec: gate-sdk/SPEC.md §check-leftover-files — a file is judged by its final path component,
// case-sensitively, through the whole-string matcher
fn leftover<'a>(path: &str, set: &'a [Pattern]) -> Option<&'a Pattern> {
    let base = path.rsplit('/').next().unwrap_or(path);
    set.iter().find(|p| walk::glob_match(&p.glob, base))
}

fn knob(name: &str) -> Result<Vec<String>, Fault> {
    walk::knob_words(name).map_err(Fault::refused)
}

// spec: gate-sdk/SPEC.md §check-leftover-files — the corpus: each operand, else each root, walked on
// disk with untracked and ignored files read; with neither, the tracked tree from the toplevel
fn corpus(roots: &[String]) -> Result<(Vec<String>, String), Fault> {
    let prune = walk::prune_dirs().map_err(Fault::refused)?;
    if roots.is_empty() {
        let top = walk::toplevel_opt().map_err(Fault::tool)?.ok_or_else(|| {
            Fault::refused("not a git repository and no root named — cannot enumerate the tracked tree")
        })?;
        let listing = crate::listing::tracked_files(Some(&top), &[]).map_err(|e| Fault::tool(e.text()))?;
        let files = listing.into_iter().filter(|p| !walk::path_pruned(p, &prune)).collect();
        return Ok((files, "the tracked tree".to_string()));
    }
    let mut files: Vec<String> = Vec::new();
    for root in roots {
        if !Path::new(root).is_dir() {
            return Err(Fault::refused(format!("no directory at {}", root)));
        }
        let all = vec!["*".to_string()];
        let found = walk::find_matching(Path::new(root), &|n| prune.iter().any(|d| d == n), &all)
            .map_err(Fault::input)?;
        files.extend(found.iter().map(|f| f.display().to_string()));
    }
    Ok((files, roots.join(", ")))
}

fn inner(args: &[String]) -> Result<i32, Fault> {
    if let Some(flag) = args.iter().find(|a| a.starts_with('-')) {
        return Err(Fault::usage(format!("unknown option {} — usage: {} [<dir>…]", flag, NAME)));
    }
    let classes = knob(CLASSES_KNOB)?;
    if classes.is_empty() {
        println!("LEFTOVER-FILES: clean (not applicable: {} selects no class, so the gate is off)", CLASSES_KNOB);
        return Ok(0);
    }
    if let Some(refusal) = class_refusal(&classes) {
        return Err(Fault::refused(refusal));
    }
    let set = patterns(&classes, &knob("GATE_SDK_LEFTOVER_GLOBS")?);
    let allow = knob("GATE_SDK_LEFTOVER_ALLOW")?;
    let roots = if args.is_empty() { knob("GATE_SDK_LEFTOVER_ROOTS")? } else { args.to_vec() };
    let (files, named) = corpus(&roots)?;
    if files.is_empty() {
        println!("LEFTOVER-FILES: clean (not applicable: no file in {})", named);
        return Ok(0);
    }

    let findings: Vec<String> = files
        .iter()
        .filter(|f| !allow.iter().any(|g| walk::pattern_match(g, f)))
        .filter_map(|f| {
            leftover(f, &set).map(|p| format!("{}: [{}] leftover file matching '{}'", f, p.class, p.glob))
        })
        .collect();
    if !findings.is_empty() {
        for f in &findings {
            println!("{}", f);
        }
        println!("  help: delete each file — a tool wrote it beside the one it worked on; where one is meant");
        println!("        to ship, name it in GATE_SDK_LEFTOVER_ALLOW (gate-sdk/SPEC.md §check-leftover-files)");
        return Ok(1);
    }
    println!(
        "LEFTOVER-FILES: clean ({} file(s) judged in {}; none matches the {} leftover pattern(s) of {})",
        files.len(),
        named,
        set.len(),
        classes.join(" ")
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(ws: &[&str]) -> Vec<String> {
        ws.iter().map(|w| w.to_string()).collect()
    }

    fn class_of(name: &str, classes: &[&str]) -> Option<String> {
        let set = patterns(&words(classes), &[]);
        leftover(name, &set).map(|p| p.class.clone())
    }

    #[test]
    fn each_class_pattern_fires_on_its_leftover_and_misses_its_near_name() {
        let every = ["patch", "merge", "editor"];
        for (name, class) in [
            ("README.md.orig", "PATCH"),
            ("src/a.c.rej", "PATCH"),
            ("a.c.porig", "PATCH"),
            ("lib/app_BACKUP_4242.c", "MERGE"),
            ("lib/app_BASE_4242.c", "MERGE"),
            ("app_LOCAL_17.c", "MERGE"),
            ("app_REMOTE_17", "MERGE"),
            ("app_LOCAL_LCONFL_17.c", "MERGE"),
            ("app_REMOTE_RCONFL_17.c", "MERGE"),
            ("notes.md~", "EDITOR"),
            ("dir/.notes.md.swp", "EDITOR"),
            (".notes.md.swa", "EDITOR"),
            (".#notes.md", "EDITOR"),
            ("#notes.md#", "EDITOR"),
        ] {
            assert_eq!(class_of(name, &every).as_deref(), Some(class), "{} should fire {}", name, class);
        }
        for near in [
            "notes.original",
            "DATABASE.md",
            "my_LOCAL_notes.md",
            "swap.md",
            "a.orig/kept.md",
            ".notes.md.swq",
            "app_BASE_.c",
            "README.ORIG",
            "#notes.md",
        ] {
            assert_eq!(class_of(near, &every), None, "{} should not fire", near);
        }
    }

    #[test]
    fn an_unselected_class_is_unread_and_a_consumer_glob_fires_as_glob() {
        assert_eq!(class_of(".notes.md.swp", &["patch"]), None);
        assert_eq!(class_of("x.orig", &["patch"]).as_deref(), Some("PATCH"));
        let set = patterns(&words(&["patch"]), &words(&["*.bak"]));
        assert_eq!(leftover("a/b.c.bak", &set).map(|p| p.class.as_str()), Some("GLOB"));
    }

    #[test]
    fn an_unknown_class_word_is_refused_and_the_three_are_not() {
        assert!(class_refusal(&words(&["patch", "merge", "editor"])).is_none());
        let refusal = class_refusal(&words(&["patch", "swap"])).expect("swap is no class");
        assert!(refusal.contains("'swap'"), "{}", refusal);
    }

    #[test]
    fn an_empty_class_selection_selects_no_pattern() {
        assert!(patterns(&[], &words(&["*.bak"])).iter().all(|p| p.class == "GLOB"));
        assert!(patterns(&[], &[]).is_empty());
    }
}
