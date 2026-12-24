// spec: context-kit/SPEC.md §check-settings-scope — the committed settings file carries no key the
// harness ignores at that scope; the one key it knows is the auto-mode block, read at the top level
use crate::exit;
use crate::hook::binding::AUTO_MODE;
use crate::walk;
use serde_json::Value;

const NAME: &str = "check-settings-scope";

fn refused(gate: &str, status: i32, message: impl std::fmt::Display) -> i32 {
    eprintln!("{}: {}", gate, message);
    status
}

pub(super) struct Operand {
    pub fixture: Option<String>,
    pub settings_file: String,
}

// spec: context-kit/SPEC.md §check-settings-scope — the one `--fixture <dir>` operand of the three
// settings gates, and the settings file it or the knob names; every fault is reported under `gate`
pub(super) fn operand(gate: &str, args: &[String]) -> Result<Operand, i32> {
    match args {
        [] => match walk::knob_scalar("CONTEXT_KIT_SETTINGS_FILE") {
            Ok(settings_file) => Ok(Operand { fixture: None, settings_file }),
            Err(e) => Err(refused(gate, exit::REFUSED, e)),
        },
        [flag] if flag == "--fixture" => Err(refused(gate, exit::USAGE, "--fixture needs a directory")),
        [flag, dir] if flag == "--fixture" => {
            if !std::path::Path::new(dir).is_dir() {
                return Err(refused(gate, exit::REFUSED, format!("fixture dir not found: {}", dir)));
            }
            Ok(Operand { fixture: Some(dir.clone()), settings_file: format!("{}/settings.json", dir) })
        }
        [flag, _, extra, ..] if flag == "--fixture" => {
            Err(refused(gate, exit::USAGE, format!("unexpected argument: {}", extra)))
        }
        [a, ..] => Err(refused(gate, exit::USAGE, format!("unexpected argument: {}", a))),
    }
}

// spec: context-kit/SPEC.md §check-settings-scope — an absent file is a refusal; one the lookup cannot
// reach, that is unreadable or that is not JSON is an input fault
pub(super) fn document(gate: &str, path: &str) -> Result<Value, i32> {
    let text = exit::read_configured(path, "settings file (CONTEXT_KIT_SETTINGS_FILE)")
        .map_err(|e| refused(gate, e.status(), &e))?;
    serde_json::from_str(&text).map_err(|_| refused(gate, exit::INPUT, format!("{} is not valid JSON", path)))
}

pub fn run(args: &[String]) -> i32 {
    let read = operand(NAME, args).and_then(|o| document(NAME, &o.settings_file).map(|doc| (o.settings_file, doc)));
    let (path, doc) = match read {
        Ok(r) => r,
        Err(status) => return status,
    };
    if doc.get(AUTO_MODE).is_some() {
        println!("{}: {} — the harness ignores this block in a project's settings file, so it protects nothing", path, AUTO_MODE);
        println!("help: move the block to the user-scope settings file or to managed settings, or delete it");
        return 1;
    }
    println!("SETTINGS-SCOPE: clean ({} carries no {} block)", path, AUTO_MODE);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn over(name: &str, body: &str) -> i32 {
        let dir = crate::scratch::temp(format!("cw-scope-{}-{}", name, std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        std::fs::write(dir.join("settings.json"), body).expect("cannot write the fixture");
        let status = run(&["--fixture".to_string(), dir.display().to_string()]);
        std::fs::remove_dir_all(&dir).ok();
        status
    }

    // spec: context-kit/SPEC.md §check-settings-scope — the key's presence is the finding, whatever its
    // value, and a key of that name below the top level is none
    #[test]
    fn a_top_level_block_is_a_finding_whatever_its_value() {
        let _knobs = crate::knobenv::lock();
        for body in [r#"{"autoMode":{"allow":["x"]}}"#, r#"{"autoMode":{}}"#, r#"{"autoMode":null}"#] {
            assert_eq!(over("present", body), 1, "{}", body);
        }
        assert_eq!(over("nested", r#"{"env":{"autoMode":"1"}}"#), 0);
    }

    #[test]
    fn an_unusable_file_is_never_clean() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(over("text", "{not json"), exit::INPUT);
        let gone = crate::scratch::temp(format!("cw-scope-gone-{}", std::process::id()));
        std::fs::create_dir_all(&gone).expect("cannot make the fixture dir");
        assert_eq!(run(&["--fixture".to_string(), gone.display().to_string()]), exit::REFUSED);
        std::fs::remove_dir_all(&gone).ok();
        assert_eq!(run(&["--fixture".to_string()]), exit::USAGE);
        assert_eq!(run(&["--other".to_string()]), exit::USAGE);
    }

    // spec: context-kit/SPEC.md §check-settings-scope — a repeated `--fixture` is a usage error, ahead of
    // any read
    #[test]
    fn a_repeated_fixture_operand_is_usage() {
        let _knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-scope-twice-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        std::fs::write(dir.join("settings.json"), "{}").expect("cannot write the settings");
        let (flag, dir_arg) = ("--fixture".to_string(), dir.display().to_string());
        assert_eq!(run(&[flag.clone(), dir_arg.clone()]), 0);
        assert_eq!(run(&[flag.clone(), dir_arg.clone(), flag, dir_arg]), exit::USAGE);
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: gate-sdk/SPEC.md §Output contract — a link loop is a file left unreached, so input; a
    // dangling link names nothing, so a refusal
    #[cfg(unix)]
    #[test]
    fn a_lookup_that_fails_other_than_as_absent_is_input() {
        let _knobs = crate::knobenv::lock();
        for (target, status) in [("settings.json", exit::INPUT), ("gone.json", exit::REFUSED)] {
            let dir = crate::scratch::temp(format!("cw-scope-link-{}-{}", status, std::process::id()));
            std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
            std::os::unix::fs::symlink(target, dir.join("settings.json")).expect("cannot link the fixture");
            assert_eq!(run(&["--fixture".to_string(), dir.display().to_string()]), status, "{}", target);
            std::fs::remove_dir_all(&dir).ok();
        }
    }
}
