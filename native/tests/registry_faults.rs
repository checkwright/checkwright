// spec: gate-sdk/SPEC.md §Layout and configuration — a registry that is absent, holds a malformed line
// or names an unresolved gate, read by the battery and by the feature roster on the binary cargo
// builds for this test run

mod common;

use std::process::{Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

struct Tree(common::scratch::Scratch);

impl Tree {
    fn new(case: &str, registry: Option<&str>) -> Tree {
        let dir = common::scratch::temp(format!("checkwright-registry-faults-{}-{}", std::process::id(), case));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("scripts")).expect("cannot create the scratch gates dir");
        std::fs::create_dir_all(dir.join("a-kit").join("checks")).expect("cannot create the scratch kit");
        if let Some(text) = registry {
            std::fs::write(dir.join("scripts").join("gates.list"), text).expect("cannot write the scratch registry");
        }
        common::git_init(&dir);
        Tree(dir)
    }

    fn run(&self, args: &[&str]) -> Output {
        common::scrubbed(BIN)
            .args(args)
            .current_dir(&self.0)
            .stdin(Stdio::null())
            .env("GATE_SDK_KIT_DIRS", "a-kit")
            .env("GATE_SDK_TMP_DIR", self.0.join(".tmp"))
            .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
            .output()
            .expect("cannot run the binary under test")
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace('\\', "/")
}

#[test]
fn a_missing_registry_is_refused_by_its_path() {
    let t = Tree::new("absent", None);
    for args in [&["--run"][..], &["--emit", "feature-roster"], &["--emit", "feature-roster", "--json"]] {
        let out = t.run(args);
        let err = text(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{:?}: {}", args, err);
        assert!(err.contains("no registry at ") && err.contains("scripts/gates.list"), "{:?}: {}", args, err);
    }
}

#[test]
fn a_line_holding_a_blank_is_malformed_by_its_number() {
    let t = Tree::new("malformed", Some("# head\ncheck-ghost [tag]\n"));
    for (args, code) in [
        (&["--run"][..], 3),
        (&["--run", "--for", "a.txt"], 2),
        (&["--emit", "feature-roster"], 0),
    ] {
        let out = t.run(args);
        let all = text(&out.stdout) + &text(&out.stderr);
        assert_eq!(out.status.code(), Some(code), "{:?}: {}", args, all);
        let said = all.matches("scripts/gates.list:2: malformed line 'check-ghost [tag]'").count();
        assert_eq!(said, 1, "{:?}: {}", args, all);
    }
}

#[test]
fn the_roster_names_the_directories_it_searched_only_where_a_row_is_unresolved() {
    let roots = |t: &Tree| {
        let out = t.run(&["--emit", "feature-roster"]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        text(&out.stderr)
    };
    let err = roots(&Tree::new("unresolved", Some("check-ghost\ncheck-shade\n")));
    assert_eq!(err.matches("has no declaration in any of: ").count(), 1, "{}", err);
    assert!(err.contains("/scripts ") && err.contains("a-kit/checks"), "{}", err);
    let err = roots(&Tree::new("clean", Some("# no gate yet\n")));
    assert!(!err.contains("has no declaration"), "{}", err);
}
