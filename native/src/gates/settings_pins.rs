// spec: context-kit/SPEC.md §check-settings-pins — every pin in the pins file holds against the
// tracked harness settings file, compared as parsed JSON values rather than as rendered strings
use super::settings_scope::{document, operand, Operand};
use crate::exit;
use crate::gates::template_registry_parity::list_members;
use crate::json::{values_equal, Path};
use crate::walk;
use serde_json::Value;

const NAME: &str = "check-settings-pins";

fn trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\r'])
}

// spec: context-kit/SPEC.md §check-settings-pins — the line grammar, `<path> = <expected JSON>`,
// split at the first `=` exactly as the shell's `${line%%=*}` / `${line#*=}` pair does
fn split_pin(line: &str) -> Option<(&str, &str)> {
    let at = line.find('=')?;
    let path = trim(&line[..at]);
    let expected = trim(&line[at + 1..]);
    if path.is_empty() || expected.is_empty() {
        return None;
    }
    Some((path, expected))
}

pub fn run(args: &[String]) -> i32 {
    let Operand { fixture, settings_file } = match operand(NAME, args) {
        Ok(o) => o,
        Err(status) => return status,
    };
    let pins_file = match fixture {
        Some(d) => format!("{}/settings-pins.conf", d),
        None => match walk::knob_scalar("CONTEXT_KIT_SETTINGS_PINS") {
            Ok(v) => v,
            Err(e) => {
                eprintln!("check-settings-pins: {}", e);
                return exit::REFUSED;
            }
        },
    };

    // spec: context-kit/SPEC.md §check-settings-pins — absent pins file is the opt-in-off state,
    // not a failure (the identity.conf precedent); anything at the path that is no readable file is
    // input, never that state
    let pins_text = match exit::read_optional(&pins_file, "pins file (CONTEXT_KIT_SETTINGS_PINS)") {
        Ok(Some(t)) => t,
        Ok(None) => {
            println!(
                "SETTINGS-PINS: clean (not applicable: no pins file at {} — optional consumer config absent)",
                pins_file
            );
            return 0;
        }
        Err(e) => {
            eprintln!("check-settings-pins: {}", e);
            return e.status();
        }
    };
    let doc = match document(NAME, &settings_file) {
        Ok(d) => d,
        Err(status) => return status,
    };

    let mut malformed: Vec<String> = Vec::new();
    let mut absent: Vec<String> = Vec::new();
    let mut mismatches: Vec<String> = Vec::new();
    let mut checked = 0usize;

    for line in list_members(&pins_text) {
        let Some((path_src, expected_src)) = split_pin(&line) else {
            malformed.push(line.clone());
            continue;
        };
        // spec: context-kit/SPEC.md §check-settings-pins — a pin outside the path grammar is a
        // fail-closed refusal naming pin, knob and construct, never a silent clean verdict
        let path = match Path::compile(path_src) {
            Ok(p) => p,
            Err(e) => {
                malformed.push(format!(
                    "{}  (path '{}' is outside the pins path grammar: {})",
                    line, path_src, e.construct
                ));
                continue;
            }
        };
        let expected: Value = match serde_json::from_str(expected_src) {
            Ok(v) => v,
            Err(_) => {
                malformed.push(format!(
                    "{}  (expected side '{}' is not a JSON value)",
                    line, expected_src
                ));
                continue;
            }
        };
        let actual = match path.eval(&doc) {
            Ok(v) => v,
            Err(e) => {
                malformed.push(format!("{}  ({})", line, e.message));
                continue;
            }
        };
        checked += 1;
        if values_equal(&actual, &expected) {
            continue;
        }
        // spec: context-kit/SPEC.md §check-settings-pins — a path evaluating to null is the
        // absent branch whether the key is absent or explicitly null: the shell cannot tell the
        // two apart and reproducing that conflation is the faithful port
        if actual.is_null() {
            absent.push(format!(
                "{} — pin expects {}, but {} has no such key",
                path_src, expected_src, settings_file
            ));
        } else {
            mismatches.push(format!(
                "{} — pin expects {}, settings has {}",
                path_src, expected_src, actual
            ));
        }
    }

    if !malformed.is_empty() {
        eprintln!(
            "check-settings-pins: malformed pin(s) in {} (expected '<path> = <expected JSON>', the path a CONTEXT_KIT_SETTINGS_PINS path expression):",
            pins_file
        );
        for m in &malformed {
            eprintln!("  {}", m);
        }
        return exit::REFUSED;
    }
    if !absent.is_empty() {
        eprintln!(
            "check-settings-pins: pinned key absent from {} — the manifest and settings have desynced:",
            settings_file
        );
        for a in &absent {
            eprintln!("  {}", a);
        }
        eprintln!(
            "  help: add the key to {}, or drop the pin from {} if the key was retired",
            settings_file, pins_file
        );
        return exit::REFUSED;
    }
    if !mismatches.is_empty() {
        println!(
            "check-settings-pins: {} does not match {}:",
            settings_file, pins_file
        );
        for m in &mismatches {
            println!("  {}", m);
        }
        println!("  help: restore each key in {} to its pinned value, or — if the", settings_file);
        println!("        expectation itself moved — update the matching line in {}.", pins_file);
        return 1;
    }

    println!(
        "SETTINGS-PINS: clean ({} pin(s) hold against {})",
        checked, settings_file
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pin_line_splits_at_its_first_equals_and_trims_both_sides() {
        assert_eq!(split_pin("  .a.b = {\"x\":1}  "), Some((".a.b", "{\"x\":1}")));
        assert_eq!(split_pin(".a = \"x=y\""), Some((".a", "\"x=y\"")));
        assert_eq!(split_pin("no-equals"), None);
        assert_eq!(split_pin(".a ="), None);
        assert_eq!(split_pin(" = 1"), None);
    }

    // spec: context-kit/SPEC.md §check-settings-scope — a repeated `--fixture` is a usage error, ahead of
    // any read
    #[test]
    fn a_repeated_fixture_operand_is_usage() {
        let _knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-pins-twice-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        std::fs::write(dir.join("settings.json"), "{}").expect("cannot write the settings");
        let (flag, dir_arg) = ("--fixture".to_string(), dir.display().to_string());
        assert_eq!(run(&[flag.clone(), dir_arg.clone()]), 0);
        assert_eq!(run(&[flag.clone(), dir_arg.clone(), flag, dir_arg]), exit::USAGE);
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: context-kit/SPEC.md §check-settings-pins — each file's own split: a link loop is a file
    // left unreached, so input; a dangling settings link names nothing, so a refusal; a dangling
    // pins link is still something at an optional path, so input
    #[cfg(unix)]
    #[test]
    fn each_file_is_split_between_absent_and_unreached() {
        let _knobs = crate::knobenv::lock();
        let cases = [
            ("settings.json", "settings.json", exit::INPUT),
            ("settings.json", "gone.json", exit::REFUSED),
            ("settings-pins.conf", "settings-pins.conf", exit::INPUT),
            ("settings-pins.conf", "gone.conf", exit::INPUT),
        ];
        for (n, (link, target, status)) in cases.into_iter().enumerate() {
            let dir = crate::scratch::temp(format!("cw-pins-link-{}-{}", n, std::process::id()));
            std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
            if link == "settings.json" {
                std::fs::write(dir.join("settings-pins.conf"), ".a = 1\n").expect("cannot write the pins");
            } else {
                std::fs::write(dir.join("settings.json"), "{\"a\":1}").expect("cannot write the settings");
            }
            std::os::unix::fs::symlink(target, dir.join(link)).expect("cannot link the fixture");
            assert_eq!(run(&["--fixture".to_string(), dir.display().to_string()]), status, "{} -> {}", link, target);
            std::fs::remove_dir_all(&dir).ok();
        }
    }
}
