// spec: gate-sdk/SPEC.md §check-release-assets — the release-assets declaration's one reader, read by
// the gate, by check-install-pin and by the packer: the line grammar, the template shape, the expansion
use std::collections::BTreeSet;

pub(crate) const DEFAULT_DOC: &str = "gate-sdk/SPEC.md";
pub(crate) const OPEN: &str = "<!-- release-assets:";
pub(crate) const CLOSE: &str = "-->";
pub(crate) const SIDECAR: &str = ".sha256";

// spec: gate-sdk/SPEC.md §check-release-assets — a declaration is a full line, opened at column
// zero and closed at its end; its templates are the whitespace-separated words between
pub(crate) fn declaration(line: &str) -> Option<Vec<&str>> {
    let body = line.trim_end().strip_prefix(OPEN)?.strip_suffix(CLOSE)?;
    Some(body.split_whitespace().collect())
}

// spec: gate-sdk/SPEC.md §check-release-assets — every declaration line of a doc, numbered from one
pub(crate) fn declarations(text: &str) -> Vec<(usize, Vec<&str>)> {
    crate::fresh::file_lines(text)
        .iter()
        .enumerate()
        .filter_map(|(n, l)| declaration(l).map(|t| (n + 1, t)))
        .collect()
}

pub(crate) fn template_fault(t: &str) -> Option<&'static str> {
    if t.contains('/') {
        return Some("carries a '/', and an asset name is flat");
    }
    if t.replace("{version}", "").replace("{target}", "").contains(['{', '}']) {
        return Some("carries a placeholder other than {version} and {target}");
    }
    if !t.contains("{version}") {
        return Some("lacks the required {version}");
    }
    None
}

pub(crate) fn expand(templates: &[&str], version: &str, targets: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for t in templates {
        let v = t.replace("{version}", version);
        if v.contains("{target}") {
            for target in targets {
                out.insert(v.replace("{target}", target));
            }
        } else {
            out.insert(v);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    // spec: gate-sdk/SPEC.md §check-release-assets — the declaration is a full line; a quoted or
    // indented spelling is not one
    #[test]
    fn only_a_full_line_comment_is_a_declaration() {
        assert_eq!(
            declaration("<!-- release-assets: a-{version}.tgz b-{version} -->"),
            Some(vec!["a-{version}.tgz", "b-{version}"])
        );
        assert_eq!(declaration("<!-- release-assets: -->  "), Some(vec![]));
        assert_eq!(declaration("`<!-- release-assets: a-{version} -->`"), None);
        assert_eq!(declaration("  <!-- release-assets: a-{version} -->"), None);
        assert_eq!(declaration("<!-- release-assets: a-{version}"), None);
    }

    #[test]
    fn declarations_are_numbered_from_one() {
        let text = "# t\n<!-- release-assets: a-{version} -->\nprose\n<!-- release-assets: b-{version} -->\n";
        assert_eq!(declarations(text), vec![(2, vec!["a-{version}"]), (4, vec!["b-{version}"])]);
    }

    #[test]
    fn a_template_admits_only_version_and_target_and_needs_version() {
        assert_eq!(template_fault("x-{version}-{target}.tar.gz"), None);
        assert_eq!(template_fault("x-{version}.tgz"), None);
        assert!(template_fault("x.tgz").unwrap().contains("{version}"));
        assert!(template_fault("x-{target}.tgz").unwrap().contains("{version}"));
        assert!(template_fault("x-{version}-{arch}").unwrap().contains("placeholder"));
        assert!(template_fault("x-{version").unwrap().contains("placeholder"));
        assert!(template_fault("dir/x-{version}").unwrap().contains("'/'"));
    }

    #[test]
    fn a_target_template_expands_once_per_roster_line() {
        let got = expand(&["p-{version}.tgz", "g-{version}-{target}.tar.gz"], "1.2.3", &s(&["t1", "t2"]));
        let want: BTreeSet<String> =
            s(&["p-1.2.3.tgz", "g-1.2.3-t1.tar.gz", "g-1.2.3-t2.tar.gz"]).into_iter().collect();
        assert_eq!(got, want);
    }
}
