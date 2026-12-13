// spec: gate-sdk/SPEC.md §check-install-disposition — every shipped gate declares one install
// disposition, every zero-config gate is registrable in its kit's smoke, and the installer keeps
// no second copy of the roster
use crate::exit;
use crate::fresh;
use crate::walk;
use std::path::Path;

// spec: gate-sdk/SPEC.md §The install disposition — the vocabulary is closed, so an unrecognised
// value is a finding rather than a pass-through: it names install-time reachability and nothing
// else. The help line's alternation is joined from this set rather than spelled twice.
const VOCAB: &[&str] = &["zero-config", "on-surface", "never"];
const ZERO_CONFIG: &str = "zero-config";
// spec: gate-sdk/SPEC.md §check-install-disposition — the recipe's place inside the crate source,
// joined onto GATE_SDK_NATIVE_SRC rather than spelling one tree's crate root
const RECIPE_IN_SRC: &str = "installer/recipe.rs";
const DECL: &str = "# install:";

// spec: gate-sdk/SPEC.md §check-install-disposition — assertion D: a second line, a knob no static
// kit declares, or one another kit declares is a finding, so a misspelled arming knob is red rather
// than a doctor line that can never fire; the content form holds each of its knobs to the same rule
fn armed_by_finding(kit: &str, values: &[String]) -> Option<String> {
    let [value] = values else {
        return (values.len() > 1).then(|| {
            format!(
                "{} '{}' lines where a gate declares at most one",
                values.len(),
                crate::registry::ARMED_BY
            )
        });
    };
    match crate::registry::arming_form(value) {
        crate::registry::Arming::Knob(knob) => knob_finding(kit, knob),
        crate::registry::Arming::Content(knobs) if knobs.is_empty() => Some(format!(
            "armed-by '{}' names no knob after it",
            crate::registry::ARMED_BY_CONTENT
        )),
        crate::registry::Arming::Content(knobs) => knobs.into_iter().find_map(|k| knob_finding(kit, k)),
    }
}

fn knob_finding(kit: &str, knob: &str) -> Option<String> {
    match crate::knobs::static_owner(knob) {
        Some(k) if k.root == kit => None,
        Some(k) => Some(format!(
            "armed-by names {}, a {} knob — a gate is armed by a knob of its own kit",
            knob, k.root
        )),
        None => Some(format!(
            "armed-by names '{}', which no static kit declares",
            if knob.is_empty() { "<empty>" } else { knob }
        )),
    }
}

// spec: gate-sdk/SPEC.md §check-install-disposition — assertion E: at most one requirement line,
// each token a `knob:` token naming a static knob of the gate's own kit that its raw `couples=`
// names too, so the seed a reader requires is one the hook already ties the gate to
fn requires_finding(kit: &str, values: &[String], couples: &str) -> Option<String> {
    let [value] = values else {
        return (values.len() > 1).then(|| {
            format!(
                "{} '{}' lines where a gate declares at most one",
                values.len(),
                crate::registry::REQUIRES
            )
        });
    };
    crate::registry::requires_tokens(value).into_iter().find_map(|tok| {
        let Some(knob) = tok.strip_prefix("knob:") else {
            return Some(format!(
                "requires token '{}' is not a knob:<NAME> token",
                if tok.is_empty() { "<empty>" } else { tok }
            ));
        };
        match crate::knobs::static_owner(knob) {
            Some(k) if k.root == kit => {}
            Some(k) => {
                return Some(format!(
                    "requires names {}, a {} knob — a gate requires a path its own kit's knob names",
                    knob, k.root
                ))
            }
            None => {
                return Some(format!(
                    "requires names '{}', which no static kit declares",
                    if knob.is_empty() { "<empty>" } else { knob }
                ))
            }
        }
        let own = format!("knob:{}", knob);
        let covered = couples.split(',').any(|c| {
            // path-dialect-exempt: the separator after a couples= knob token, never a filesystem location
            c == own || c.strip_prefix(own.as_str()).is_some_and(|r| r.starts_with('/') || r.starts_with('.'))
        });
        (!covered).then(|| format!("requires names {}, which its own couples= does not", knob))
    })
}

fn basename(p: &str) -> &str {
    p.rsplit_once('/').map(|(_, b)| b).unwrap_or(p)
}

// spec: gate-sdk/SPEC.md §check-install-disposition — `grep '^# install:'`: the count assertion
// reads the anchored prefix alone, so a line declaring nothing after the colon still counts as a
// declaration and is judged by its value rather than skipped as absent
fn install_lines(text: &str) -> usize {
    fresh::file_lines(text)
        .iter()
        .filter(|l| l.starts_with(DECL))
        .count()
}

// spec: gate-sdk/SPEC.md §check-install-disposition — awk's `sub(/^# install:[[:space:]]+/, "")`
// then `print $1`: the first line whose prefix *and* its trailing whitespace run both match, read
// down to its first field; one matching neither declares the empty value the vocabulary rejects.
fn declared_value(text: &str) -> String {
    for line in fresh::file_lines(text) {
        let Some(rest) = line.strip_prefix(DECL) else {
            continue;
        };
        let trimmed = rest.trim_start_matches(is_awk_space);
        if trimmed.len() == rest.len() {
            continue;
        }
        return trimmed
            .split(is_awk_space)
            .next()
            .unwrap_or_default()
            .to_string();
    }
    String::new()
}

// spec: gate-sdk/SPEC.md §check-gate-assertions — POSIX `[[:space:]]` inside one line, which is
// also awk's own field separator set: the C-locale reading the shell form ran under
fn is_awk_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\x0b' | '\x0c')
}

// spec: gate-sdk/SPEC.md §check-install-disposition — `grep -qxF "$name"`: a whole-line literal
// match, so a roster entry is the bare gate name on a line of its own and a name mentioned inside
// a comment or a path registers nothing
fn smoke_registers(smoke: &str, name: &str) -> bool {
    let text = std::fs::read(smoke)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    fresh::file_lines(&text).contains(&name)
}

// spec: gate-sdk/SPEC.md §check-install-disposition — the `§`-prefixed occurrence stripped before
// the match: `gsub(/§[A-Za-z0-9_-]+/, "")`, which needs at least one name character after the
// sign, so a bare `§` is left in place and matches nothing on its own
fn strip_section_citations(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(i) = rest.find('§') {
        let (before, at) = rest.split_at(i);
        let after = &at['§'.len_utf8()..];
        let taken = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .unwrap_or(after.len());
        if taken == 0 {
            out.push_str(before);
            out.push('§');
            rest = after;
            continue;
        }
        out.push_str(before);
        rest = &after[taken..];
    }
    out.push_str(rest);
    out
}

// spec: gate-sdk/SPEC.md §check-install-disposition — `check-[a-z0-9]+(-[a-z0-9]+)*`: the trailing
// group is optional, so the whole pattern matches exactly where `check-` is followed by one or
// more name characters. The 1-based line numbers are awk's `FNR`.
fn recipe_hits(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, line) in fresh::file_lines(text).iter().enumerate() {
        let stripped = strip_section_citations(line);
        let mut rest = stripped.as_str();
        while let Some(at) = rest.find("check-") {
            rest = &rest[at + "check-".len()..];
            if rest.starts_with(|c: char| c.is_ascii_digit() || c.is_ascii_lowercase()) {
                out.push(i + 1);
                break;
            }
        }
    }
    out
}

pub fn run(args: &[String]) -> i32 {
    // spec: gate-sdk/SPEC.md §check-install-disposition — the positional root, and the toplevel it
    // falls back to, anchor the installer recipe alone; the kit roots arrive already spelled
    // against the invoking directory, which §lib/gate.sh owns as the one place that anchor is set
    let root = match args.first() {
        Some(r) if !r.is_empty() => r.clone(),
        _ => match walk::toplevel_opt() {
            Ok(Some(t)) => t,
            Ok(None) => {
                eprintln!("check-install-disposition: not a git repository and no root argument");
                return exit::REFUSED;
            }
            Err(e) => {
                eprintln!("check-install-disposition: {}", e);
                return exit::TOOL;
            }
        },
    };
    if !Path::new(&root).is_dir() {
        eprintln!("check-install-disposition: root not found: {}", root);
        return exit::REFUSED;
    }

    let kit_roots = match walk::kit_roots_abs() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("check-install-disposition: {}", e);
            return exit::REFUSED;
        }
    };
    if kit_roots.is_empty() {
        eprintln!("check-install-disposition: no kit roots enumerated");
        return exit::REFUSED;
    }

    let mut findings: Vec<String> = Vec::new();
    let (mut declared, mut zeroconf, mut smokeless, mut armed, mut required) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for abs in &kit_roots {
        let kit = basename(abs);
        if !Path::new(&format!("{}/checks", abs)).is_dir() {
            continue;
        }
        let smoke = format!("{}/smoke/install.sh", abs);
        // spec: gate-sdk/SPEC.md §check-install-disposition — both declaration spellings, in the
        // shell glob's own order: every `check-*.sh` then every `check-*.gate`, each sorted, so a
        // finding list is the same sequence on either substrate
        let hits = match walk::glob_files(
            Path::new(abs),
            &["checks/check-*.sh".to_string(), "checks/check-*.gate".to_string()],
        ) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("check-install-disposition: {}", e);
                return exit::INPUT;
            }
        };
        for f in &hits {
            let path = f.display().to_string();
            let fname = basename(&path).to_string();
            let name = fname
                .rsplit_once('.')
                .map(|(a, _)| a)
                .unwrap_or(fname.as_str());
            let Ok(bytes) = std::fs::read(f) else {
                eprintln!(
                    "check-install-disposition: unreadable gate header: {}/checks/{}",
                    kit, fname
                );
                return exit::INPUT;
            };
            let text = String::from_utf8_lossy(&bytes).into_owned();

            // assertion A: exactly one `# install:` line, its value in the closed vocabulary
            let count = install_lines(&text);
            if count != 1 {
                findings.push(format!(
                    "{}/checks/{}: {} '{}' line(s) where a gate declares exactly one",
                    kit, fname, count, DECL
                ));
                continue;
            }
            let value = declared_value(&text);
            if !VOCAB.contains(&value.as_str()) {
                findings.push(format!(
                    "{}/checks/{}: install disposition '{}' is outside the closed vocabulary",
                    kit,
                    fname,
                    if value.is_empty() {
                        "<empty>"
                    } else {
                        value.as_str()
                    }
                ));
                continue;
            }
            declared += 1;
            // assertion D: at most one arming declaration, naming a static knob of this kit's own
            let arming = crate::registry::armed_by(&text);
            match armed_by_finding(kit, &arming) {
                Some(f) => findings.push(format!("{}/checks/{}: {}", kit, fname, f)),
                None => armed += arming.len(),
            }
            // assertion E: at most one requirement declaration, its tokens naming coupled knobs
            // of this kit's own
            let requiring = crate::registry::requires(&text);
            let couples = crate::registry::manifest_line(&text)
                .map(|m| crate::registry::field(&crate::registry::manifest_fields(m), "couples"))
                .unwrap_or_default();
            match requires_finding(kit, &requiring, &couples) {
                Some(f) => findings.push(format!("{}/checks/{}: {}", kit, fname, f)),
                None => required += requiring.len(),
            }
            if value != ZERO_CONFIG {
                continue;
            }
            zeroconf += 1;
            // assertion B: the smoke's roster is a superset of what the installer registers, so a
            // zero-config member of a kit appears in that kit's smoke/install.sh
            // spec: gate-sdk/SPEC.md §check-install-disposition — a kit shipping no
            // smoke/install.sh has no roster to be a superset of, so the absence is a SKIP reported
            // on the clean line and never a finding, as assertion C's own absence already is
            if !Path::new(&smoke).is_file() {
                smokeless += 1;
            } else if !smoke_registers(&smoke, name) {
                findings.push(format!(
                    "{}/checks/{}: declares {} but {}/smoke/install.sh does not register it",
                    kit, fname, ZERO_CONFIG, kit
                ));
            }
        }
    }
    if declared == 0 && findings.is_empty() {
        eprintln!("check-install-disposition: GATE_SDK_KIT_DIRS roots enumerated but no gate found under any checks/");
        return exit::INPUT;
    }

    // spec: gate-sdk/SPEC.md §check-install-disposition — assertion C, whose holder moved in-crate
    // with the recipe rather than retiring with it: the subject is the derivation, not the language.
    // The file is still absent in a vendored consumer, so its absence is a skip and never a finding.
    let src = match walk::knob_scalar("GATE_SDK_NATIVE_SRC") {
        Ok(s) => s.trim_end_matches('/').to_string(),
        Err(e) => {
            eprintln!("check-install-disposition: {}", e);
            return exit::REFUSED;
        }
    };
    let shown = format!("{}/{}", src, RECIPE_IN_SRC);
    let recipe = if walk::path_root(&shown).is_some() {
        shown.clone()
    } else {
        format!("{}/{}", root, shown)
    };
    let mut recipe_checked = "no";
    if !src.is_empty() && Path::new(&recipe).is_file() {
        recipe_checked = "yes";
        let Ok(bytes) = std::fs::read(&recipe) else {
            eprintln!(
                "check-install-disposition: {}",
                fresh::fail_closed("awk", Some(2)) // status-literal-exempt: the exit code the awk-read message cites, not a status
            );
            return exit::INPUT;
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        for n in recipe_hits(&text) {
            findings.push(format!(
                "{}:{}: literal gate name — the roster is derived from each gate's declaration, never listed here",
                shown, n
            ));
        }
    }

    if !findings.is_empty() {
        println!("check-install-disposition: install-disposition finding(s):");
        for f in &findings {
            println!("  {}", f);
        }
        println!(
            "  help: give every gate exactly one '{} <{}>' line beside its",
            DECL,
            VOCAB.join("|")
        );
        println!("        '# graph:' directive; register each zero-config gate in its kit's");
        println!(
            "        smoke/install.sh; give at most one '{} [{}] <KNOB>…' line, naming",
            crate::registry::ARMED_BY,
            crate::registry::ARMED_BY_CONTENT
        );
        println!(
            "        declared knobs of the gate's own kit; at most one '{} knob:<NAME>,…'",
            crate::registry::REQUIRES
        );
        println!("        line, each knob its own kit's and named by its couples=; and keep");
        println!(
            "        {} free of literal",
            shown
        );
        println!("        gate names — it derives the roster (gate-sdk/SPEC.md §The install disposition).");
        return 1;
    }

    println!(
        "INSTALL-DISPOSITION: clean ({} gate(s) declared, {} zero-config of which {} registrable in their kit's smoke and {} skipped for a kit shipping none; {} arming declaration(s) naming their kit's own knob; {} requirement declaration(s) naming a coupled knob of their kit's own; recipe de-literalization checked: {})",
        declared,
        zeroconf,
        zeroconf - smokeless,
        smokeless,
        armed,
        required,
        recipe_checked
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §check-install-disposition — the count and the value are read by two
    // different patterns, and the gap between them is where the `<empty>` finding lives
    #[test]
    fn a_declaration_with_no_value_counts_as_one_line_and_declares_nothing() {
        assert_eq!(install_lines("# install: never\n"), 1);
        assert_eq!(install_lines("# install:\n"), 1);
        assert_eq!(install_lines("#install: never\n"), 0);
        assert_eq!(install_lines("# install: a\n# install: b\n"), 2);
        assert_eq!(declared_value("# install:   on-surface  \n"), "on-surface");
        assert_eq!(declared_value("# install:\n"), "");
        assert_eq!(declared_value("# graph: x\n"), "");
        assert_eq!(
            declared_value("# install: never\n# install: sometimes\n"),
            "never"
        );
    }

    // spec: gate-sdk/SPEC.md §check-install-disposition — assertion D's three findings, and the
    // absent and own-kit declarations it passes
    #[test]
    fn an_arming_declaration_names_one_declared_knob_of_its_own_kit() {
        let one = |v: &str| vec![v.to_string()];
        assert_eq!(armed_by_finding("gate-sdk", &[]), None);
        assert_eq!(armed_by_finding("gate-sdk", &one("GATE_SDK_PORTABILITY_PATHS")), None);
        assert!(armed_by_finding("site-kit", &one("GATE_SDK_PORTABILITY_PATHS"))
            .unwrap()
            .contains("a gate-sdk knob"));
        assert!(armed_by_finding("gate-sdk", &one("PROBE_KIT_ARMING"))
            .unwrap()
            .contains("no static kit declares"));
        assert!(armed_by_finding("gate-sdk", &one("")).unwrap().contains("<empty>"));
        let two = one("GATE_SDK_PORTABILITY_PATHS").into_iter().chain(one("GATE_SDK_KIT_DIRS")).collect::<Vec<_>>();
        assert!(armed_by_finding("gate-sdk", &two).unwrap().starts_with("2 '# armed-by:' lines"));
    }

    // spec: gate-sdk/SPEC.md §check-install-disposition — the content form passes over its own
    // kit's knobs and reds a bare `content`, a foreign knob and an undeclared one in its list
    #[test]
    fn a_content_declaration_names_one_or_more_declared_knobs_of_its_own_kit() {
        let one = |v: &str| vec![v.to_string()];
        let own = "content GATE_SDK_MSG_PATTERN_FILES GATE_SDK_MSG_PATTERN_FILES_LOCAL";
        assert_eq!(armed_by_finding("gate-sdk", &one(own)), None);
        assert!(armed_by_finding("gate-sdk", &one("content")).unwrap().contains("names no knob"));
        assert!(armed_by_finding("gate-sdk", &one("content GATE_SDK_MSG_PATTERN_FILES SITE_KIT_CNAME"))
            .unwrap()
            .contains("a site-kit knob"));
        assert!(armed_by_finding("gate-sdk", &one("content PROBE_KIT_ARMING"))
            .unwrap()
            .contains("no static kit declares"));
    }

    // spec: gate-sdk/SPEC.md §check-install-disposition — assertion E passes an own-kit coupled
    // knob and reds a second line, a non-knob token, a foreign or undeclared knob, and one its
    // couples= does not name
    #[test]
    fn a_requirement_declaration_names_a_coupled_knob_of_its_own_kit() {
        let one = |v: &str| vec![v.to_string()];
        let couples = "kit:queue-kit/**,knob:QUEUE_KIT_QUEUE_FILE";
        assert_eq!(requires_finding("queue-kit", &[], couples), None);
        assert_eq!(requires_finding("queue-kit", &one("knob:QUEUE_KIT_QUEUE_FILE"), couples), None);
        assert_eq!(
            requires_finding("queue-kit", &one("knob:QUEUE_KIT_QUEUE_FILE"), "knob:QUEUE_KIT_QUEUE_FILE/x"),
            None
        );
        assert!(requires_finding("queue-kit", &one("QUEUE_KIT_QUEUE_FILE"), couples)
            .unwrap()
            .contains("not a knob:<NAME> token"));
        assert!(requires_finding("queue-kit", &one("knob:GATE_SDK_KIT_DIRS"), couples)
            .unwrap()
            .contains("a gate-sdk knob"));
        assert!(requires_finding("queue-kit", &one(&format!("knob:{}_NOPE", "QUEUE_KIT")), couples)
            .unwrap()
            .contains("no static kit declares"));
        assert!(requires_finding("queue-kit", &one("knob:QUEUE_KIT_QUEUE_FILE"), "kit:queue-kit/**")
            .unwrap()
            .contains("its own couples= does not"));
        let two = vec!["knob:QUEUE_KIT_QUEUE_FILE".to_string(); 2];
        assert!(requires_finding("queue-kit", &two, couples).unwrap().starts_with("2 '# requires:' lines"));
    }

    // spec: gate-sdk/SPEC.md §check-install-disposition — a `§`-prefixed occurrence is a
    // spec-section citation rather than a roster member: registering is the only thing assertion C
    // is about, so the citation is stripped and what is left is what the pattern reads
    #[test]
    fn a_section_citation_registers_nothing_but_a_bare_name_does() {
        assert_eq!(recipe_hits("see §check-graph for the shape\n"), Vec::<usize>::new());
        assert_eq!(recipe_hits("printf '%s' check-graph\n"), vec![1]);
        assert_eq!(recipe_hits("a\nb\n§check-a and check-b\n"), vec![3]);
        assert_eq!(recipe_hits("§ check-graph\n"), vec![1]);
        assert_eq!(recipe_hits("check- and check-\n"), Vec::<usize>::new());
        assert_eq!(
            strip_section_citations("§The install disposition"),
            " install disposition"
        );
    }
}
