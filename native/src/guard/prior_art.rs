// spec: guard-kit/SPEC.md §The prior-art advisory — a bash call reading a consumer-named past-evidence
// root for a mapped verb is noted with the section owning that verb's procedure; never a decision.
use super::host::Host;
use super::plain::Call;
use crate::gates::procedure_declaration::{sections, Declaration};
use crate::walk;

const MAP_KNOB: &str = "GUARD_KIT_PRIOR_ART_MAP";

// spec: guard-kit/SPEC.md §The prior-art advisory — one fired key: the root member as the knob holds
// it, the key as the knob holds it, and the key's map value.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Hit {
    pub(crate) root: String,
    pub(crate) verb: String,
    pub(crate) section: String,
}

// spec: guard-kit/SPEC.md §The prior-art advisory — the anchors a value resolves against: `HOME` for
// a `~/`-led value, the toplevel for a relative member, the working directory for a relative word.
#[derive(Clone, Copy)]
pub(crate) struct Anchors<'a> {
    pub(crate) home: Option<&'a str>,
    pub(crate) top: &'a str,
    pub(crate) cwd: &'a str,
}

// spec: guard-kit/SPEC.md §The prior-art advisory — lexical, `.` and `..` folded, the filesystem never
// read, `\` a separator and a root where `windows`; an empty anchor resolves nothing.
pub(crate) fn resolve(value: &str, home: Option<&str>, base: &str, windows: bool) -> Option<String> {
    Some(walk::lexical_on("", &joined(value, home, base, windows)?, windows))
}

fn joined(value: &str, home: Option<&str>, base: &str, windows: bool) -> Option<String> {
    let (base, value) = if let Some(rest) = value.strip_prefix("~/") {
        (home.unwrap_or(""), rest)
    } else if walk::root_on(value, windows).is_some() {
        return Some(value.to_string());
    } else {
        (base, value)
    };
    Some(format!("{}/{}", base, value)).filter(|p| !base.is_empty() && walk::root_on(p, windows).is_some())
}

// spec: guard-kit/SPEC.md §The prior-art advisory — a value as `resolve` reads it and, where the disk
// spells it otherwise, as it lands; the disk is asked of no share the working directory does not stand on
pub(crate) fn spelled(value: &str, base: &str, at: &Anchors, windows: bool) -> Vec<String> {
    let Some(named) = joined(value, at.home, base, windows) else { return Vec::new() };
    let plain = walk::lexical_on("", &named, windows);
    match walk::share_word(Some(at.cwd), &named, cfg!(windows)) {
        Some(shared) => super::host::spellings(&shared.unwrap_or(plain)),
        None => vec![plain],
    }
}

// spec: guard-kit/SPEC.md §The prior-art advisory — each root's place in its list, under each spelling
pub(crate) fn placed(roots: &[String], at: &Anchors, windows: bool) -> Vec<(usize, String)> {
    roots.iter().enumerate().flat_map(|(i, r)| spelled(r, at.top, at, windows).into_iter().map(move |p| (i, p))).collect()
}

// spec: guard-kit/SPEC.md §The prior-art advisory — the first root, in list order, at or above a path in
// any spelling of both, with the spelling it holds
pub(crate) fn holding<'p>(placed: &[(usize, String)], path: &'p [String], windows: bool) -> Option<(usize, &'p String)> {
    placed.iter().find_map(|(i, r)| Some((*i, path.iter().find(|p| walk::at_or_under_on(r, p, windows))?)))
}

// spec: guard-kit/SPEC.md §The prior-art advisory — each fired key, in key byte order: a word under a
// root and some other word holding the key, ASCII case-insensitively; containment splits on the
// separators the Resolution fold reads.
pub(crate) fn fired(words: &[String], roots: &[String], map: &[(String, String)], at: &Anchors) -> Vec<Hit> {
    let windows = cfg!(windows);
    let placed = placed(roots, at, windows);
    let under = |w: &String| Some(holding(&placed, &spelled(w, at.cwd, at, windows), windows)?.0);
    let first_root: Vec<Option<usize>> = words.iter().map(under).collect();
    let lowered: Vec<String> = words.iter().map(|w| w.to_ascii_lowercase()).collect();
    let mut keys: Vec<&(String, String)> = map.iter().filter(|(k, _)| !k.is_empty()).collect();
    keys.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut out = Vec::new();
    for (key, section) in keys {
        let needle = key.to_ascii_lowercase();
        let root = (0..words.len())
            .filter(|&j| lowered[j].contains(&needle))
            .flat_map(|j| first_root.iter().enumerate().filter(move |(i, _)| *i != j).filter_map(|(_, r)| *r))
            .min();
        if let Some(r) = root {
            out.push(Hit { root: roots[r].clone(), verb: key.clone(), section: section.clone() });
        }
    }
    out
}

// spec: guard-kit/SPEC.md §The prior-art advisory — one note per section, its keys joined in the
// order they fired, each reading the declaration canon-kit's reader finds on the page.
pub(crate) fn notes(hits: &[Hit]) -> Vec<String> {
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for h in hits {
        match groups.iter_mut().find(|(s, _)| *s == h.section) {
            Some((_, keys)) => keys.push(&h.verb),
            None => groups.push((&h.section, vec![&h.verb])),
        }
    }
    groups
        .into_iter()
        .map(|(section, keys)| {
            let named: Vec<String> = keys.iter().map(|k| format!("`{}`", k)).collect();
            format!("prior-art advisory ({}): {}", named.join(", "), body(section))
        })
        .collect()
}

// spec: guard-kit/SPEC.md §The prior-art advisory — the clause ending every note but the stale-entry one
const FIRST: &str = "; if the section lacks the step, write it there first.";

fn body(section: &str) -> String {
    let (file, heading) = section.split_once('§').map_or((section.trim(), ""), |(f, h)| (f.trim(), h.trim()));
    let stale = |what: String| format!("the {} entry `{}` is stale: {}; fix the entry or the page.", MAP_KNOB, section, what);
    let text = match std::fs::read_to_string(walk::anchored(file)) {
        Ok(t) => t,
        Err(e) => return stale(format!("`{}` cannot be read ({})", file, e)),
    };
    let Some(s) = sections(&text).into_iter().find(|s| s.heading == heading) else {
        return stale(format!("`{}` holds no section headed `{}`", file, heading));
    };
    match s.declaration {
        Declaration::Command(c) if !c.is_empty() => format!(
            "`{}` §`{}` runs this procedure with `{}`; run that rather than a past run's commands{}",
            file, heading, c, FIRST
        ),
        Declaration::Steps => format!("the procedure is the steps of `{}` §`{}`{}", file, heading, FIRST),
        _ => format!("`{}` §`{}` owns this procedure{}", file, heading, FIRST),
    }
}

// spec: guard-kit/SPEC.md §The prior-art advisory — the hit line takes the clock and three
// configuration values and nothing else, so no word of a call can reach it.
pub(crate) fn hit_line(stamp: &str, root: &str, verb: &str, section: &str) -> String {
    let enc = |s: &str| s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t");
    format!("{}\t{}\t{}\t{}", stamp, enc(root), enc(verb), enc(section))
}

// spec: guard-kit/SPEC.md §The prior-art advisory — the bash call's note, its hits appended to the
// hit log best-effort; `None` with either knob empty, or when no key fires.
pub fn note(host: &Host, call: &Call) -> Option<String> {
    if host.prior_art_roots.is_empty() || host.prior_art_map.is_empty() {
        return None;
    }
    let read = call.segments.iter().filter(|s| s.read);
    let words: Vec<String> = read.flat_map(|s| &s.words).filter(|w| w.shut()).map(|w| w.value.clone()).collect();
    let top = crate::hook::away_root().unwrap_or_else(|| host.roots().cwd.clone());
    let (home, cwd) = (super::host::home(), host.working_dir());
    let at = Anchors { home: home.as_deref(), top: &top, cwd: &cwd };
    let hits = fired(&words, &host.prior_art_roots, &host.prior_art_map, &at);
    if hits.is_empty() {
        return None;
    }
    log_hits(&host.prior_art_log, &hits);
    Some(notes(&hits).join("\n"))
}

fn log_hits(log: &str, hits: &[Hit]) {
    use std::io::Write;
    let Ok(now) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) else { return };
    let stamp = crate::hook::utc_stamp(now.as_secs() as i64);
    let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(walk::capture_path(log)) else {
        return;
    };
    for h in hits {
        let _ = writeln!(f, "{}", hit_line(&stamp, &h.root, &h.verb, &h.section));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(a: &[&str]) -> Vec<String> {
        a.iter().map(|x| x.to_string()).collect()
    }

    fn map(a: &[(&str, &str)]) -> Vec<(String, String)> {
        a.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    const AT: Anchors = Anchors { home: Some("/hm/u"), top: "/repo", cwd: "/repo/sub" };

    // spec: guard-kit/SPEC.md §The prior-art advisory — `~/` against HOME, a relative value against
    // its anchor, `..` folded, a glob compared as written
    #[test]
    fn a_value_resolves_lexically() {
        assert_eq!(resolve("~/runs/a", Some("/hm/u"), "/x", false).as_deref(), Some("/hm/u/runs/a"));
        assert_eq!(resolve("~/runs", None, "/x", false), None);
        assert_eq!(resolve("old/../runs/./b", None, "/repo", false).as_deref(), Some("/repo/runs/b"));
        assert_eq!(resolve("/abs/runs/*.log", None, "/repo", false).as_deref(), Some("/abs/runs/*.log"));
        assert_eq!(resolve("rel", None, "", false), None);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — off Windows `\` is a filename byte, so a word led
    // by one is relative and a backslashed `..` folds nothing; the Windows dialect roots and splits it
    #[test]
    fn a_backslash_roots_and_splits_in_the_windows_dialect_alone() {
        assert_eq!(resolve(r"\runs\..\b", None, "/repo", false).as_deref(), Some(r"/repo/\runs\..\b"));
        assert_eq!(resolve("C:/runs", None, "/repo", false).as_deref(), Some("/repo/C:/runs"));
        assert_eq!(resolve(r"\runs\..\b", None, "/repo", true).as_deref(), Some("/b"));
        assert_eq!(resolve(r"C:\runs\a", None, "/repo", true).as_deref(), Some("C:/runs/a"));
    }

    // spec: guard-kit/SPEC.md §The prior-art advisory — a root word and some other word holding a
    // key, at a component boundary, the key matched ASCII case-insensitively
    #[test]
    fn a_key_fires_on_a_root_word_and_another_verb_word() {
        let roots = s(&["~/runs", "old"]);
        let m = map(&[("release", "R.md§P")]);
        let hit = fired(&s(&["grep", "-r", "Release", "/hm/u/runs/x"]), &roots, &m, &AT);
        assert_eq!(hit, vec![Hit { root: "~/runs".into(), verb: "release".into(), section: "R.md§P".into() }]);
        assert!(fired(&s(&["grep", "release", "/hm/u/runsx"]), &roots, &m, &AT).is_empty());
        assert!(fired(&s(&["grep", "-r", "/hm/u/runs/release"]), &roots, &m, &AT).is_empty());
        assert!(fired(&s(&["grep", "release", "src"]), &roots, &m, &AT).is_empty());
        assert!(fired(&s(&["grep", "tag", "/hm/u/runs"]), &roots, &m, &AT).is_empty());
        let rel = fired(&s(&["grep", "release", "../old/2"]), &roots, &m, &AT);
        assert_eq!(rel.iter().map(|h| h.root.as_str()).collect::<Vec<_>>(), ["old"]);
        let first = fired(&s(&["cat", "/repo/old", "/hm/u/runs", "release"]), &roots, &m, &AT);
        assert_eq!(first[0].root, "~/runs", "the first member in knob order is the logged root");
    }

    // spec: guard-kit/SPEC.md §The prior-art advisory — off Windows a backslash is a filename byte, so
    // a word holding one beside a root's name is no path under that root
    #[cfg(not(windows))]
    #[test]
    fn a_backslash_word_is_under_no_root_off_windows() {
        let roots = s(&["/repo/runs"]);
        let m = map(&[("release", "R.md§P")]);
        assert!(fired(&s(&["grep", "release", r"/repo/runs\other"]), &roots, &m, &AT).is_empty());
        assert_eq!(fired(&s(&["grep", "release", "/repo/runs/other"]), &roots, &m, &AT).len(), 1);
    }

    // spec: guard-kit/SPEC.md §The prior-art advisory — notes in key byte order, keys naming one
    // section joined, and a missing page named as a stale entry
    #[test]
    fn notes_are_ordered_and_joined_by_section() {
        let _knobs = crate::knobenv::lock();
        let m = map(&[("tag", "A.md§X"), ("Ship", "B.md§Y"), ("release", "A.md§X")]);
        let hits = fired(&s(&["grep", "ship-release-tag", "/hm/u/runs"]), &s(&["~/runs"]), &m, &AT);
        let verbs: Vec<&str> = hits.iter().map(|h| h.verb.as_str()).collect();
        assert_eq!(verbs, ["Ship", "release", "tag"]);
        let n = notes(&hits);
        assert_eq!(n.len(), 2);
        assert!(n[0].starts_with("prior-art advisory (`Ship`): the GUARD_KIT_PRIOR_ART_MAP entry `B.md§Y` is stale"), "{}", n[0]);
        assert!(n[1].starts_with("prior-art advisory (`release`, `tag`):"), "{}", n[1]);
    }

    // spec: guard-kit/SPEC.md §The prior-art advisory — every note but the stale-entry one says to
    // write a missing step into its section first
    #[test]
    fn each_found_section_note_says_to_write_a_missing_step_first() {
        let _knobs = crate::knobenv::lock();
        let top = crate::walk::child(&std::env::temp_dir(), "checkwright-prior-art-first");
        std::fs::create_dir_all(&top).expect("the test directory must be creatable");
        let page = "## Cmd\nProcedure: `make ship`\n\n## Steps\nProcedure: steps\n\n## Plain\ntext\n";
        std::fs::write(crate::walk::child(&top, "P.md"), page).expect("the page must be writable");
        for heading in ["Cmd", "Steps", "Plain"] {
            let b = body(&format!("{}/P.md§{}", top.display(), heading));
            assert!(b.ends_with(FIRST) && b.contains(heading), "{}", b);
        }
        assert!(!body(&format!("{}/P.md§Gone", top.display())).contains(FIRST));
    }

    // spec: guard-kit/SPEC.md §The prior-art advisory — the hit line is its four inputs, tab-joined
    #[test]
    fn the_hit_line_is_built_from_configuration_alone() {
        assert_eq!(hit_line("T", "~/runs", "release", "R.md§P"), "T\t~/runs\trelease\tR.md§P");
        assert_eq!(hit_line("T", "a\tb", "v", "s"), "T\ta\\tb\tv\ts");
    }
}
