// Five test-spelling findings: a `Path::join` text production never writes, one joined over a
// walk::child path, a one-letter directory beside a host-judged reader, a scratch spelling compared
// with what production resolved, and a declaration whose reason is empty.
use crate::walk;

pub fn run_line(dir: &std::path::Path) -> String {
    format!("patch={}", walk::child(dir, "change.patch").display())
}

pub fn lock_tree(record: &str) -> String {
    walk::msys_drive(record, cfg!(windows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_names_the_patch() {
        let said = run_line(&made());
        let patch = made().join("change.patch");
        assert_eq!(said, format!("patch={}", patch.display()));
        let run = walk::child(&made(), "runs").join("one");
        let sent = walk::child(&run, "sent.txt");
        assert!(!said.is_empty() && said.ends_with(&sent.display().to_string()), "{}", said);
    }

    #[test]
    fn the_record_names_the_tree() {
        assert_eq!(lock_tree("tree=/w/a"), "/w/a".to_string());
    }

    #[test]
    fn the_refusal_names_the_file() {
        crate::knobs::split_layout(&[], "held", |s| {
            let held = s.write(".gitattributes", "half");
            let said = refuse();
            assert!(said.starts_with(&held), "{}", said);
        });
        let base = crate::scratch::temp("held");
        // path-dialect-exempt:
        assert_eq!(refuse(), base.display().to_string());
    }
}
