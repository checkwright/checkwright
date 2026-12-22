// spec: lifecycle-kit/SPEC.md §check-merge-attrs — bidirectional parity between the derived
// iteration-scoped supersede set and the merge=iteration-scoped lines in .gitattributes, plus
// forward-only parity for the derived union set
use crate::exit;
use crate::stages;
use std::path::Path;

// spec: gate-sdk/SPEC.md §The kit-roots `gate_kit_roots` cohort — the rule the contract states
// is a set difference, so the port implements one rather than transliterating the shell form's
// `comm` pipeline and inheriting `sort`'s locale-dependent collation with it
fn sorted_unique(v: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = v.into_iter().filter(|s| !s.is_empty()).collect();
    out.sort();
    out.dedup();
    out
}

fn difference(a: &[String], b: &[String]) -> Vec<String> {
    a.iter().filter(|x| !b.contains(x)).cloned().collect()
}

// spec: lifecycle-kit/SPEC.md §check-merge-attrs — a `.gitattributes` line's first field is
// the pathspec and the rest are attributes; a comment line carries neither
fn attributed(text: &str, attr: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        let mut f = line.split_whitespace();
        let Some(path) = f.next() else { continue };
        if f.any(|a| a == attr) {
            out.push(path.to_string());
        }
    }
    sorted_unique(out)
}

// spec: lifecycle-kit/SPEC.md §check-merge-attrs — one holder's members of a derived set, the
// subject tree's keyed `None`
fn members(set: &[(Option<String>, String)], holder: &Option<String>) -> Vec<String> {
    sorted_unique(set.iter().filter(|(h, _)| h == holder).map(|(_, p)| p.clone()).collect())
}

// spec: lifecycle-kit/SPEC.md §check-merge-attrs — the set difference ranges over members, so a
// repeated or empty one counts once or not at all
fn unique(mut v: Vec<(Option<String>, String)>) -> Vec<(Option<String>, String)> {
    v.retain(|(_, p)| !p.is_empty());
    v.sort();
    v.dedup();
    v
}

fn read_attrs(attrs: &str) -> Result<(Vec<String>, Vec<String>), String> {
    if !Path::new(attrs).exists() {
        return Ok((Vec::new(), Vec::new()));
    }
    let text = std::fs::read(attrs)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|_| format!("{} exists but is not readable — the parity cannot be checked", attrs))?;
    Ok((attributed(&text, "merge=iteration-scoped"), attributed(&text, "merge=union")))
}

pub fn run(args: &[String]) -> i32 {
    let attrs = match args.first().filter(|a| !a.is_empty()) {
        Some(a) => a.clone(),
        None => ".gitattributes".to_string(), // consumer-value-exempt: git's own attributes file
    };

    let derived = match stages::supersede_set().and_then(stages::held) {
        Ok(v) => unique(v),
        Err(e) => {
            eprintln!("check-merge-attrs: {}", e);
            return exit::REFUSED;
        }
    };
    if derived.is_empty() {
        eprintln!("check-merge-attrs: the derived iteration-scoped supersede set is empty — the state machine names no boundary-truncated surface (a lifecycle always owns at least its state + lesson-evidence files)");
        return exit::REFUSED;
    }
    let union_derived = match stages::union_set().and_then(stages::held) {
        Ok(v) => unique(v),
        Err(e) => {
            eprintln!("check-merge-attrs: {}", e);
            return exit::REFUSED;
        }
    };
    if union_derived.is_empty() {
        eprintln!("check-merge-attrs: the derived union-merge set is empty — the state machine names no append-only union surface (a lifecycle always owns at least its gap and consult inboxes)");
        return exit::REFUSED;
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a member another repository holds is
    // attributed in that repository's own attributes file, where its merges run
    let mut holders: Vec<Option<String>> = vec![None];
    for (h, _) in derived.iter().chain(union_derived.iter()) {
        if !holders.contains(h) {
            holders.push(h.clone());
        }
    }
    let mut report: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    for holder in &holders {
        let file = match holder {
            None => attrs.clone(),
            Some(top) => format!("{}/.gitattributes", top), // consumer-value-exempt: git's own attributes file
        };
        let (have, union_have) = match read_attrs(&file) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("check-merge-attrs: {}", e);
                return exit::INPUT;
            }
        };
        let want = members(&derived, holder);
        let missing = difference(&want, &have);
        let extra = difference(&have, &want);
        // spec: lifecycle-kit/SPEC.md §check-merge-attrs — forward only: the reverse edge is
        // deliberately absent, because merge=union is git-native and a consumer's own append log
        // legitimately carries it
        let union_missing = difference(&members(&union_derived, holder), &union_have);
        if !missing.is_empty() || !extra.is_empty() || !union_missing.is_empty() {
            report.push(format!(
                "check-merge-attrs: {} merge attributes are out of parity with the derived supersede/union sets:",
                file
            ));
        }
        for p in &missing {
            report.push(format!("  supersede path with no merge=iteration-scoped attribute (the merge-supersede rule is unmechanized for it): {}", p));
        }
        for p in &extra {
            report.push(format!("  merge=iteration-scoped on a path outside the derived set (a smuggled ours-driver silently discards merge content on a real surface): {}", p));
        }
        for p in &union_missing {
            report.push(format!("  union-merge path with no merge=union attribute (a bullet filed on either side of a concurrent merge would be silently dropped): {}", p));
        }
        files.push(file);
    }

    if !report.is_empty() {
        let Some(door) = super::door_or_report("check-merge-attrs", "--install-lifecycle") else {
            return exit::REFUSED;
        };
        for line in &report {
            println!("{}", line);
        }
        println!("  help: regenerate the marker block — {} — which writes one 'merge=iteration-scoped' line per boundary-truncated surface (LIFECYCLE_KIT_STATE_FILE, LIFECYCLE_KIT_LESSON_EVIDENCE_FILE, LIFECYCLE_KIT_SURVEY_RECORD_FILE, and each LIFECYCLE_KIT_BOUNDARY_TRUNCATE member) and one 'merge=union' line per union surface (LIFECYCLE_KIT_GAP_INBOX_FILE, LIFECYCLE_KIT_CONSULT_INBOX_FILE), each into the attributes file of the repository holding it. Remove any hand-added merge=iteration-scoped attribute on a path outside the supersede set.", door);
        return 1;
    }

    println!(
        "MERGE-ATTRS: clean ({} carries a merge=iteration-scoped line for each of the {} derived iteration-scoped surface(s) and no others, and a merge=union line for each of the {} union surface(s))",
        files.join(" and "),
        derived.len(),
        union_derived.len()
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §Layout and configuration — the writer's per-holder blocks are what the
    // asserter holds parity to: each in its own repository's attributes file is clean, and the
    // holder's lines rendered into the subject's file, the pre-split render, are not
    #[test]
    fn a_split_layouts_attributes_are_in_parity_only_in_the_repository_holding_each_surface() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "attrs-held", |s| {
            crate::stages::tests::seed_split_state(s);
            let blocks = stages::merge_attrs_blocks().expect("the blocks");
            let subject = s.path("subject.gitattributes");
            let held: String = blocks.iter().filter(|(h, _)| h.is_some()).map(|(_, b)| b.as_str()).collect();
            assert!(!held.is_empty(), "no member follows the designation: {:?}", blocks);
            std::fs::write(&subject, &blocks[0].1).expect("the subject's file");
            s.write(".gitattributes", &held);
            assert_eq!(run(std::slice::from_ref(&subject)), 0, "the per-holder render is out of parity");
            std::fs::write(&subject, format!("{}{}", blocks[0].1, held)).expect("the subject's file");
            std::fs::remove_file(s.path(".gitattributes")).expect("the holder's file");
            assert_ne!(run(&[subject]), 0, "the holder's surfaces attributed in the subject pass");
        });
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a truncate member a consumer names is demanded
    // of the repository holding the project's state and never of the subject
    #[test]
    fn a_truncate_member_is_demanded_of_the_repository_holding_it() {
        const MEMBER: &str = ".workflow/disposed.txt";
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "attrs-truncate", |s| {
            env.set("LIFECYCLE_KIT_KNOB_FILE", &s.write("lifecycle.knobs", &format!("LIFECYCLE_KIT_BOUNDARY_TRUNCATE[] = {}\n", MEMBER)));
            crate::knobs::reset(&env);
            let judged = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                crate::stages::tests::seed_split_state(s);
                let blocks = stages::merge_attrs_blocks().expect("the blocks");
                let subject = s.path("subject.gitattributes");
                let held: String = blocks.iter().filter(|(h, _)| h.is_some()).map(|(_, b)| b.as_str()).collect();
                std::fs::write(&subject, &blocks[0].1).expect("the subject's file");
                s.write(".gitattributes", &held);
                let clean = run(std::slice::from_ref(&subject));
                let line = format!("{} merge=iteration-scoped\n", MEMBER);
                s.write(".gitattributes", &held.replace(&line, ""));
                (blocks[0].1.contains(MEMBER), held.contains(&line), clean, run(&[subject]))
            }));
            env.remove("LIFECYCLE_KIT_KNOB_FILE");
            crate::knobs::reset(&env);
            assert_eq!(judged.expect("the case"), (false, true, 0, 1), "in the subject's block, in the holder's, clean, and red without it");
        });
    }

    #[test]
    fn a_set_difference_is_one_directional_and_membership_based() {
        let a = vec!["x".to_string(), "y".to_string()];
        let b = vec!["y".to_string(), "z".to_string()];
        assert_eq!(difference(&a, &b), vec!["x".to_string()]);
        assert_eq!(difference(&b, &a), vec!["z".to_string()]);
    }

    #[test]
    fn only_a_non_comment_line_naming_the_attribute_contributes_its_pathspec() {
        let t = "# c merge=union\na.txt merge=iteration-scoped\nb.txt merge=union\nc.txt text\n  # x merge=union\nb.txt merge=union\n";
        assert_eq!(attributed(t, "merge=union"), vec!["b.txt".to_string()]);
        assert_eq!(
            attributed(t, "merge=iteration-scoped"),
            vec!["a.txt".to_string()]
        );
    }
}
