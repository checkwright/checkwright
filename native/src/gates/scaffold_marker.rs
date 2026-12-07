// spec: canon-kit/SPEC.md §check-scaffold-marker — a branch serving an item the task resolver
// classes once binds each governed file it adds lines to with that item's marker
use crate::exit::Fault;
use crate::gates::todo_task_liveness::markers;
use crate::{proc, since_base, spec, walk};
use std::collections::BTreeSet;
use std::path::Path;

const NAME: &str = "check-scaffold-marker";
const ITEM_CMD: &str = "CANON_KIT_SCAFFOLD_ITEM_CMD";
const USAGE: &str = "usage: check-scaffold-marker [--base <ref>]";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(fault) => {
            let fault = fault.prefixed(NAME);
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

fn parse_args(args: &[String]) -> Result<Option<String>, Fault> {
    let mut base: Option<String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a != "--base" {
            return Err(Fault::usage(format!("unknown argument '{}' — {}", a, USAGE)));
        }
        let value = it.next().filter(|v| !v.is_empty()).ok_or_else(|| Fault::usage(format!("--base takes a value — {}", USAGE)))?;
        if base.replace(value.clone()).is_some() {
            return Err(Fault::usage(format!("--base given twice — {}", USAGE)));
        }
    }
    Ok(base)
}

// spec: canon-kit/SPEC.md §check-scaffold-marker — one slug a line in the binding grammar, blank lines
// skipped, a line off it the command's fault
fn items(out: &[u8]) -> Result<Vec<String>, String> {
    let text = std::str::from_utf8(out).map_err(|_| "printed output that is not UTF-8".to_string())?;
    let mut seen: Vec<String> = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        if !spec::is_slug(line) {
            return Err(format!("printed '{}', not a slug ([a-z0-9][a-z0-9-]*) a line", line));
        }
        if !seen.iter().any(|s| s == line) {
            seen.push(line.to_string());
        }
    }
    Ok(seen)
}

fn secs() -> Result<u64, Fault> {
    let raw = spec::knob_pub(spec::LOOKUP_TIMEOUT).map_err(Fault::refused)?;
    raw.parse()
        .map_err(|e| Fault::refused(format!("{} is '{}', not an integer despite table validation: {}", spec::LOOKUP_TIMEOUT, raw, e)))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let flag = parse_args(args)?;
    let argv = spec::command(ITEM_CMD).map_err(Fault::refused)?;
    if argv.iter().all(String::is_empty) {
        println!("SCAFFOLD-MARKER: clean (not applicable: {} is empty — no command names the item a change serves)", ITEM_CMD);
        return Ok(0);
    }
    // spec: canon-kit/SPEC.md §check-scaffold-marker — the queue source answers no class, so an item
    // command with nothing to class its items would read clean on nothing
    let lookup = spec::command(spec::LOOKUP_CMD).map_err(Fault::refused)?;
    if lookup.iter().all(String::is_empty) {
        return Err(Fault::refused(format!(
            "{} is set and {} is empty — only a lookup command answers an item's class, so no item could arm; set the lookup command or empty the item command",
            ITEM_CMD,
            spec::LOOKUP_CMD
        )));
    }
    let secs = secs()?;
    let args: Vec<&str> = argv[1..].iter().map(String::as_str).collect();
    let failed = |what: String| format!("{}: the item command {} — treating as failure (not clean)", ITEM_CMD, what);
    let out = proc::consumer_spawn("CANON_KIT_SCAFFOLD_ITEM_CMD", spec::LOOKUP_TIMEOUT, &argv[0], &args, secs, Path::new("."), failed)?;
    let named = items(&out).map_err(|e| Fault::input(failed(e)))?;
    if named.is_empty() {
        println!("SCAFFOLD-MARKER: clean ({} ({}) named no item — the change serves none)", ITEM_CMD, argv[0]);
        return Ok(0);
    }
    let tasks = match spec::TaskResolver::open(".", None)? {
        spec::OpenedTasks::Resolver(r) => r,
        spec::OpenedTasks::NoQueue(queue) => {
            return Err(Fault::refused(format!("{} resolved no lookup command and no queue at {}", spec::LOOKUP_CMD, queue)));
        }
    };
    let mut findings: Vec<String> = Vec::new();
    let mut armed: Vec<String> = Vec::new();
    for item in &named {
        match tasks.resolve(item)? {
            spec::Task::Live(Some(spec::TaskClass::Once)) => armed.push(item.clone()),
            spec::Task::Unknown => findings.push(format!("{} is unresolved", item)),
            spec::Task::Live(_) | spec::Task::Closed(_) => {}
        }
    }
    // spec: canon-kit/SPEC.md §check-scaffold-marker — an unknown item needs no base, so a run arming
    // nothing reports before one is resolved
    if armed.is_empty() {
        return Ok(report(&findings, &format!("no item {} names is live once ({}) — nothing to bind", ITEM_CMD, named.join(", "))));
    }
    let base = since_base::resolve(flag.as_deref(), None)?;
    let prefix = walk::cwd_prefix().map_err(Fault::tool)?;
    let surface: BTreeSet<String> = spec::comment_surface(".", false)
        .map_err(Fault::input)?
        .iter()
        .map(|f| format!("{}{}", prefix, spec::strip_dot_slash(f)))
        .collect();
    let under = if prefix.is_empty() { "." } else { prefix.as_str() };
    let mut changed: Vec<String> = base.changed(&[under])?.into_iter().filter(|p| surface.contains(p)).collect();
    changed.sort();
    let mut read = 0usize;
    for path in &changed {
        let file = base.path(path);
        if !file.is_file() {
            continue;
        }
        let hunks = base.hunks(path)?;
        let added: usize = hunks.added.iter().map(|(a, b)| b - a).sum();
        if added == 0 {
            continue;
        }
        read += 1;
        let text = spec::read_text(&file).map_err(Fault::input)?;
        let mut bound: BTreeSet<String> = BTreeSet::new();
        for (i, line) in text.lines().enumerate() {
            if since_base::within(&hunks.added, i + 1) {
                bound.extend(markers(line));
            }
        }
        let shown = path.strip_prefix(prefix.as_str()).unwrap_or(path);
        for item in armed.iter().filter(|i| !bound.contains(*i)) {
            findings.push(format!("{}: adds {} line(s) for once item {} and binds none — mark one with TODO(task: {})", shown, added, item, item));
        }
    }
    Ok(report(
        &findings,
        &format!("{} governed source(s) adding lines since {} bind every once item: {}", read, base.short(), armed.join(", ")),
    ))
}

fn report(findings: &[String], clean: &str) -> i32 {
    if findings.is_empty() {
        println!("SCAFFOLD-MARKER: clean ({})", clean);
        return 0;
    }
    println!("SCAFFOLD-MARKER: {} violation(s):", findings.len());
    for f in findings {
        println!("  {}", f);
    }
    println!("  help: scaffolding a once item adds is bound by a TODO(task: <item>) marker on one of the lines the file adds, so check-todo-task-liveness finds it when the item closes — mark the file, or point the item command at a tracked item.");
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: canon-kit/SPEC.md §check-scaffold-marker — blank lines skipped, a repeat read once, a
    // line off the binding grammar refused
    #[test]
    fn the_item_lines_read_as_slugs() {
        assert_eq!(items(b"a-1\n\n  \nb\na-1\n").unwrap(), ["a-1", "b"]);
        assert!(items(b"").unwrap().is_empty());
        assert!(items(b"Not-a-slug\n").is_err());
        assert!(items(b"two words\n").is_err());
        assert!(items(&[0xff, b'\n']).is_err());
    }
}
