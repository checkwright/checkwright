// spec: installer/SPEC.md §Profiles — the crate's owner of the profile rosters: it parses
// `profiles.list`, derives `full` from the payload rather than reading a row, and is the one place
// a profile name resolves to a kit set.
use super::recipe;
use std::path::Path;

// spec: installer/SPEC.md §Profiles — the derived profile is never a row in `profiles.list`; a
// hand-maintained "all the kits" roster is drift the day a kit lands.
pub const DERIVED: &str = "full";
// spec: installer/SPEC.md §The doctrine installs — the manifest's names for the two modes, which no
// roster row may take: a profile of either name would read back as its mode on the next run
pub const DOCTRINE_ONLY: &str = "doctrine-only";
pub const DOCTRINE_REFERENCE: &str = "doctrine-reference";
pub const RESERVED: &[&str] = &[DOCTRINE_ONLY, DOCTRINE_REFERENCE];

// spec: installer/SPEC.md §Profiles — every payload directory EXCEPT the reserved artifact
// sibling, which is a payload directory and not a kit; a declared kit root is admitted with no disk
// predicate, so a set carrying it would put it inside every kit-root sweep
pub fn payload_kits(installer: &Path) -> Vec<String> {
    crate::walk::list_dir(&crate::walk::child(installer, "payload"))
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, is_dir)| *is_dir && name != super::ARTIFACT_DIR)
        .map(|(name, _)| name)
        .collect()
}

// spec: installer/SPEC.md §Profiles — the `<profile><TAB><kit>` rows, comments and blanks
// dropped; a `#` anywhere on a line ends it, which is what lets a row carry a trailing note.
fn rows(installer: &Path) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(crate::walk::child(installer, "profiles.list")) else {
        return Vec::new();
    };
    rows_in(&text)
}

fn rows_in(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let body = match line.find('#') {
                Some(i) => &line[..i],
                None => line,
            };
            if body.trim().is_empty() {
                return None;
            }
            let (p, k) = body.split_once('\t')?;
            Some((p.trim().to_string(), k.trim().to_string())).filter(|(p, _)| !RESERVED.contains(&p.as_str()))
        })
        .collect()
}

// spec: installer/SPEC.md §Profiles — every selectable profile, the derived one last.
pub fn names(installer: &Path) -> Vec<String> {
    names_of(rows(installer))
}

// spec: installer/SPEC.md §The front door's verbs — the same names off a roster's text, the form a
// reader of a release's copy at its tag takes
pub fn names_in(text: &str) -> Vec<String> {
    names_of(rows_in(text))
}

fn names_of(rows: Vec<(String, String)>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (p, _) in rows {
        if !p.is_empty() && !out.contains(&p) {
            out.push(p);
        }
    }
    out.push(DERIVED.to_string());
    out
}

// spec: installer/SPEC.md §Profiles — emit in payload order so a roster's line order never
// decides install order.
pub fn kits(installer: &Path, want: &str) -> Vec<String> {
    resolve(rows(installer), want, payload_kits(installer))
}

// spec: installer/SPEC.md §The install size — the same resolution over a roster's text and a kit
// set the caller names, so a profile row the install-size figure sums cannot disagree with `init`
pub fn kits_among(text: &str, want: &str, payload: Vec<String>) -> Vec<String> {
    resolve(rows_in(text), want, payload)
}

fn resolve(rows: Vec<(String, String)>, want: &str, payload: Vec<String>) -> Vec<String> {
    if want == DERIVED {
        return payload;
    }
    let members: Vec<String> = rows
        .into_iter()
        .filter(|(p, _)| p == want)
        .map(|(_, k)| k)
        .collect();
    payload.into_iter().filter(|k| members.contains(k)).collect()
}

pub fn known(installer: &Path, want: &str) -> bool {
    names(installer).iter().any(|n| n == want)
}

// spec: installer/SPEC.md §What init seeds — what an adopter meets is the battery, not the
// directory list, so the gate set is a derivation in its own right: one function unions it over a
// kit set, and the registry init writes is its one caller.
pub fn gate_set(installer: &Path, kit_set: &[String], profile: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for kit in kit_set {
        out.extend(recipe::gates(&crate::walk::child(installer, "payload").join(kit), profile));
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: installer/SPEC.md §Profiles — the derived profile is every payload kit and is never a
    // row; a declared profile emits in payload order rather than in row order; an unknown one
    // resolves to nothing.
    #[test]
    fn the_derived_profile_is_the_payload_and_a_declared_one_emits_in_payload_order() {
        let dir = std::env::temp_dir().join(format!("cw-profile-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        for k in ["a-kit", "b-kit", "c-kit"] {
            std::fs::create_dir_all(dir.join("payload").join(k)).expect("cannot make the tree");
        }
        std::fs::write(
            dir.join("profiles.list"),
            "# a comment\n\nsmall\tc-kit\t# trailing note\nsmall\ta-kit\n",
        )
        .expect("cannot write the scratch roster");

        assert_eq!(names(&dir), vec!["small".to_string(), DERIVED.to_string()]);
        assert_eq!(
            kits(&dir, DERIVED),
            vec!["a-kit".to_string(), "b-kit".to_string(), "c-kit".to_string()]
        );
        assert_eq!(
            kits(&dir, "small"),
            vec!["a-kit".to_string(), "c-kit".to_string()],
            "the row order decided the install order"
        );
        assert!(kits(&dir, "nope").is_empty());
        assert!(known(&dir, DERIVED) && known(&dir, "small") && !known(&dir, "nope"));
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §The doctrine installs — a roster row taking either mode's name is
    // dropped, so neither name is ever a known or selectable profile
    #[test]
    fn the_reserved_names_are_never_a_profile() {
        for reserved in RESERVED {
            let text = format!("{}\ta-kit\nsmall\ta-kit\n", reserved);
            assert_eq!(names_in(&text), vec!["small".to_string(), DERIVED.to_string()]);
            assert!(kits_among(&text, reserved, vec!["a-kit".to_string()]).is_empty());
        }
    }
}
