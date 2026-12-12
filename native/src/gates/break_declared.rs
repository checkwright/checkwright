// spec: gate-sdk/SPEC.md §check-break-declared — every break the consumer's checker reports is
// declared on the release declaration surface
use crate::exit::Fault;
use crate::programs::Program;
use crate::{declaration, proc, walk};

const NAME: &str = "check-break-declared";
const HELP: &str = "  help: declare each break in a behavior-section bullet of the release declaration surface naming its id, or revert the change that broke it (gate-sdk/SPEC.md §check-break-declared)";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(code) => code,
        Err(fault) => {
            let fault = fault.prefixed(NAME);
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §check-break-declared — a blank line is skipped, and every other line is
// one break: its first whitespace-delimited token the id, the rest its description
pub(crate) fn breaks(text: &str) -> Vec<(&str, &str)> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.split_once(char::is_whitespace).map(|(id, rest)| (id, rest.trim())).unwrap_or((l, "")))
        .collect()
}

// spec: gate-sdk/SPEC.md §check-break-declared — a bullet names an id with a blank, a backtick or the
// line's edge on each side
pub(crate) fn names(bullet: &str, id: &str) -> bool {
    let edge = |c: Option<char>| c.map_or(true, |c| c.is_whitespace() || c == '`');
    bullet
        .match_indices(id)
        .any(|(i, _)| edge(bullet[..i].chars().next_back()) && edge(bullet[i + id.len()..].chars().next()))
}

// spec: gate-sdk/SPEC.md §check-break-declared — the checker's spawn: its argv with the base tag
// appended, bounded and killed with its tree; any run short of a zero exit is a partial set
fn spawn(argv: &[String], base: &str, secs: u64) -> Result<String, Fault> {
    let (program, rest) = argv.split_first().ok_or_else(|| Fault::refused("GATE_SDK_BREAK_CMD is empty"))?;
    let mut args: Vec<&str> = rest.iter().map(String::as_str).collect();
    args.push(base);
    let named = format!("GATE_SDK_BREAK_CMD ({})", program);
    let checker = Program::consumer("GATE_SDK_BREAK_CMD", program.as_str());
    match proc::run_bounded_capture_err(&checker, &args, secs) {
        Err(e) => Err(Fault::tool(format!("{} could not be spawned: {}", named, e))),
        Ok((None, _, _)) => Err(Fault::tool(format!(
            "{} outlived its {}-second bound (GATE_SDK_BREAK_TIMEOUT) and was killed with its tree",
            named, secs
        ))),
        Ok((Some(0), out, _)) => Ok(String::from_utf8_lossy(&out).into_owned()),
        Ok((Some(code), _, err)) => Err(Fault::tool(format!(
            "{} exited {}, so its break report is partial: {}",
            named,
            code,
            String::from_utf8_lossy(&err).trim_end()
        ))),
    }
}

fn read_operand(path: &str) -> Result<String, Fault> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(Fault::refused(format!("{} does not exist", path))),
        Err(e) => Err(Fault::input(format!("cannot read {}: {}", path, e))),
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let (surface_path, surface, report, source) = match args {
        [surface, breaks] => (surface.clone(), Some(read_operand(surface)?), read_operand(breaks)?, format!("read from {}", breaks)),
        [] => {
            let argv = walk::knob_array("GATE_SDK_BREAK_CMD").map_err(Fault::refused)?;
            if argv.is_empty() {
                println!("BREAK-DECLARED: clean (not applicable: GATE_SDK_BREAK_CMD is empty, so no checker runs and nothing was checked)");
                return Ok(0);
            }
            let secs = walk::knob_scalar("GATE_SDK_BREAK_TIMEOUT")
                .map_err(Fault::refused)?
                .parse::<u64>()
                .ok()
                .filter(|s| *s > 0)
                .ok_or_else(|| Fault::refused("GATE_SDK_BREAK_TIMEOUT is not a positive integer"))?;
            let Some(base) = crate::gates::release_change_declared::nearest_tag().map_err(Fault::tool)? else {
                println!("BREAK-DECLARED: clean (not applicable: no v* tag is reachable from HEAD, so there is no release to break and nothing was checked)");
                return Ok(0);
            };
            let path = format!("{}/release-declarations.md", walk::knob_scalar("GATE_SDK_WORKFLOW_DIR").map_err(Fault::refused)?);
            let surface = crate::gates::release_change_declared::git_blob(&format!(":{}", path)).map_err(Fault::tool)?;
            let report = spawn(&argv, &base, secs)?;
            (path, surface, report, format!("since {}", base))
        }
        _ => return Err(Fault::usage(format!("usage: {} [<surface> <breaks>]", NAME))),
    };
    let surface = surface.unwrap_or_default();
    let bullets = declaration::top_level_bullets(&surface);
    let found = breaks(&report);
    let undeclared: Vec<&(&str, &str)> = found.iter().filter(|(id, _)| !bullets.iter().any(|b| names(b, id))).collect();
    if !undeclared.is_empty() {
        for (id, what) in &undeclared {
            println!("{}: undeclared break: {} — {}", surface_path, id, what);
        }
        println!("{}", HELP);
        return Ok(1);
    }
    println!("BREAK-DECLARED: clean ({} break(s) {}, each declared on {})", found.len(), source, surface_path);
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §check-break-declared — the line grammar
    #[test]
    fn a_break_line_splits_at_its_first_blank_and_blank_lines_skip() {
        assert_eq!(
            breaks("\ncrate::a::f  removed  pub fn\r\n   \nlone\n"),
            vec![("crate::a::f", "removed  pub fn"), ("lone", "")]
        );
    }

    // spec: gate-sdk/SPEC.md §check-break-declared — coverage is by token
    #[test]
    fn an_id_is_named_only_between_blanks_backticks_or_edges() {
        assert!(names("- `crate::a::f` — removed", "crate::a::f"));
        assert!(names("- crate::a::f removed", "crate::a::f"));
        assert!(names("- removed crate::a::f", "crate::a::f"));
        assert!(!names("- crate::a::fg removed", "crate::a::f"));
        assert!(!names("- xcrate::a::f removed", "crate::a::f"));
        assert!(!names("- crate::a::f, removed", "crate::a::f"));
    }

    // spec: gate-sdk/SPEC.md §check-break-declared — only a top-level bullet under a container heading
    #[test]
    fn only_top_level_bullets_under_a_heading_cover() {
        let text = "# contract: release-declarations v1\n- `pre` heading-less\n## Behavior changes\n- `a` top\n  - `b` nested\n### sub\n- `c` still top\n";
        assert_eq!(declaration::top_level_bullets(text), vec!["- `a` top", "- `c` still top"]);
    }
}
