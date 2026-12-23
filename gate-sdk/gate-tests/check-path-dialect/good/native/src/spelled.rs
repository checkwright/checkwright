// The three test spellings, each written the way that holds on every host.
use crate::walk;

pub fn run_line(dir: &std::path::Path) -> String {
    format!("patch={}", walk::child(dir, "change.patch").display())
}

pub fn tree_of(record: &str, windows: bool) -> String {
    walk::msys_drive(record, windows)
}

pub fn lock_tree(record: &str) -> String {
    tree_of(record, cfg!(windows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_names_the_patch() {
        let patch = walk::child(&made(), "change.patch");
        assert_eq!(run_line(&made()), format!("patch={}", patch.display()));
        // An echo: the test hands the path on, so production prints the test's own spelling.
        let dir = made().join("one");
        assert!(run_line(&dir).starts_with(&format!("patch={}", dir.display())));
        // A message is not a comparison.
        assert!(dir.is_dir(), "{} is gone", dir.display());
        let two = made().join("two");
        // path-dialect-exempt: the reader joins the name it prints with `Path::join` as well
        assert_eq!(named(), two.display().to_string());
        let three = made().join("three");
        assert!(named() != three.display().to_string());
        assert!(named().contains(&three.display().to_string().replace('\\', "/")));
    }

    #[test]
    fn the_record_names_the_tree() {
        assert_eq!(lock_tree("tree=/work/a"), "/work/a");
        assert_eq!(tree_of("/w/a", true), "w:/a", "the host's answer is injected");
    }

    #[test]
    fn the_refusal_names_the_file() {
        crate::knobs::split_layout(&[], "held", |s| {
            let held = s.write(".gitattributes", "half");
            assert!(refuse().starts_with(&walk::physical_against(".", &held)));
            assert!(!refuse().contains(&s.root), "no absolute root is printed");
        });
    }
}
