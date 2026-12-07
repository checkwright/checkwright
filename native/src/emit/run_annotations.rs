// spec: gate-sdk/SPEC.md §The non-gate arm — `--run-annotations`: one GitHub Actions run's
// check-run annotations across its jobs, read through the consumer's `gh`
use crate::exit::Fault;
use crate::{proc, programs, walk};
use serde_json::Value;

pub const KNOBS: &[&str] = &["GATE_SDK_GH", "GATE_SDK_RUN_ANNOTATIONS_TIMEOUT"];

const TAG: &str = "run-annotations";
const USAGE: &str = "usage: --run-annotations <run id>\n  lists a GitHub Actions run's check-run annotations across its jobs, through GATE_SDK_GH";

#[derive(Debug, PartialEq)]
pub(crate) struct Job {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Note {
    pub level: String,
    pub path: String,
    pub line: Option<u64>,
    pub message: String,
}

// spec: gate-sdk/SPEC.md §The non-gate arm — a paginated reply is one JSON value per page, back to back
fn pages(reply: &[u8]) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for v in serde_json::Deserializer::from_slice(reply).into_iter::<Value>() {
        out.push(v.map_err(|e| format!("not JSON: {}", e))?);
    }
    if out.is_empty() {
        return Err("empty".to_string());
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the job list: each page an object whose `jobs` holds
// objects with a numeric `id` and a string `name`
pub(crate) fn jobs(reply: &[u8]) -> Result<Vec<Job>, String> {
    let mut out = Vec::new();
    for page in pages(reply)? {
        let list = page.get("jobs").and_then(Value::as_array).ok_or("a page carries no jobs array")?;
        for j in list {
            match (j.get("id").and_then(Value::as_u64), j.get("name").and_then(Value::as_str)) {
                (Some(id), Some(name)) => out.push(Job { id, name: name.to_string() }),
                _ => return Err("a job carries no numeric id or no string name".to_string()),
            }
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The non-gate arm — one job's annotations: each page an array of objects
// with a string `annotation_level` and `message`; a path or a line the API leaves null is absent
pub(crate) fn notes(reply: &[u8]) -> Result<Vec<Note>, String> {
    let mut out = Vec::new();
    for page in pages(reply)? {
        let list = page.as_array().ok_or("a page is not an array")?;
        for a in list {
            let (Some(level), Some(message)) =
                (a.get("annotation_level").and_then(Value::as_str), a.get("message").and_then(Value::as_str))
            else {
                return Err("an annotation carries no string annotation_level or message".to_string());
            };
            out.push(Note {
                level: level.to_string(),
                path: a.get("path").and_then(Value::as_str).unwrap_or_default().to_string(),
                line: a.get("start_line").and_then(Value::as_u64),
                message: message.to_string(),
            });
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The non-gate arm — `<level> <job>: <path>:<line> <message>`, a message's
// line breaks as spaces; no path drops the location, no line drops `:<line>`
pub(crate) fn render(job: &str, n: &Note) -> String {
    let message: String = n.message.split(['\r', '\n']).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    let at = match (n.path.is_empty(), n.line) {
        (true, _) => String::new(),
        (false, Some(l)) => format!("{}:{} ", n.path, l),
        (false, None) => format!("{} ", n.path),
    };
    format!("{} {}: {}{}", n.level, job, at, message)
}

pub(crate) fn run_id(arg: &str) -> Option<u64> {
    arg.bytes().all(|b| b.is_ascii_digit()).then(|| arg.parse::<u64>().ok()).flatten().filter(|n| *n > 0)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — `GATE_SDK_GH` resolves before any spawn, by
// path or on PATH, as `GATE_SDK_POWERSHELL` names its host
fn program() -> Result<programs::Program, Fault> {
    let word = walk::knob_scalar("GATE_SDK_GH").map_err(Fault::refused)?;
    let program = programs::Program::consumer("GATE_SDK_GH", word.as_str());
    let unresolved = Fault::refused(format!("cannot run '{}' (named by GATE_SDK_GH): it resolves to no program here", word));
    if word.chars().any(std::path::is_separator) {
        return if std::path::Path::new(&word).is_file() { Ok(program) } else { Err(unresolved) };
    }
    match proc::which(&word) {
        Some(path) => Ok(program.at(path)),
        None => Err(unresolved),
    }
}

fn call(gh: &programs::Program, secs: u64, endpoint: &str) -> Result<Vec<u8>, Fault> {
    let args = ["api", "--paginate", endpoint];
    let named = format!("{} {}", gh.name(), args.join(" "));
    match proc::run_bounded_capture_err(gh, &args, secs).map_err(Fault::tool)? {
        None => Err(Fault::tool(format!(
            "{} outlived its {}-second bound (GATE_SDK_RUN_ANNOTATIONS_TIMEOUT) and was killed with its tree",
            named, secs
        ))),
        Some((0, out, _)) => Ok(out),
        Some((code, _, err)) => {
            Err(Fault::tool(format!("{} exited {}: {}", named, code, String::from_utf8_lossy(&err).trim_end())))
        }
    }
}

fn run_with(args: &[String]) -> Result<String, Fault> {
    let [arg] = args else {
        return Err(Fault::usage(USAGE));
    };
    let Some(id) = run_id(arg) else {
        return Err(Fault::usage(format!("the run id '{}' is not a positive decimal\n{}", arg, USAGE)));
    };
    let secs = walk::knob_scalar("GATE_SDK_RUN_ANNOTATIONS_TIMEOUT")
        .map_err(Fault::refused)?
        .parse::<u64>()
        .ok()
        .filter(|s| *s > 0)
        .ok_or_else(|| Fault::refused("GATE_SDK_RUN_ANNOTATIONS_TIMEOUT is not a positive integer"))?;
    let gh = program()?;
    let list_call = format!("repos/{{owner}}/{{repo}}/actions/runs/{}/jobs?per_page=100", id);
    let list = jobs(&call(&gh, secs, &list_call)?)
        .map_err(|e| Fault::tool(format!("the job list reply of run {} is not the JSON it names: {}", id, e)))?;
    let mut out = String::new();
    let mut count = 0usize;
    for job in &list {
        let endpoint = format!("repos/{{owner}}/{{repo}}/check-runs/{}/annotations?per_page=100", job.id);
        let found = notes(&call(&gh, secs, &endpoint)?).map_err(|e| {
            Fault::tool(format!("the annotations reply of job {} ({}) is not the JSON it names: {}", job.id, job.name, e))
        })?;
        for n in &found {
            out.push_str(&render(&job.name, n));
            out.push('\n');
        }
        count += found.len();
    }
    out.push_str(&format!("RUN-ANNOTATIONS: {} annotation(s) across {} job(s)\n", count, list.len()));
    Ok(out)
}

pub fn run(args: &[String]) -> i32 {
    match run_with(args) {
        Ok(out) => {
            print!("{}", out);
            0
        }
        Err(e) => {
            eprintln!("{}: {}", TAG, e.message);
            e.status()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §The non-gate arm — a job list across two pages reads in page order
    #[test]
    fn a_job_list_across_two_pages_reads_in_order() {
        let reply = br#"{"total_count":3,"jobs":[{"id":1,"name":"a"},{"id":2,"name":"b"}]}
{"total_count":3,"jobs":[{"id":3,"name":"c"}]}"#;
        let got: Vec<(u64, String)> = jobs(reply).unwrap().into_iter().map(|j| (j.id, j.name)).collect();
        assert_eq!(got, vec![(1, "a".into()), (2, "b".into()), (3, "c".into())]);
        assert_eq!(jobs(br#"{"total_count":0,"jobs":[]}"#).unwrap(), vec![]);
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — zero, one and several annotations, each rendered
    #[test]
    fn annotations_read_zero_one_and_several() {
        assert_eq!(notes(b"[]").unwrap(), vec![]);
        let one = notes(br#"[{"annotation_level":"warning","path":"a.rs","start_line":4,"message":"m"}]"#).unwrap();
        assert_eq!(one.len(), 1);
        assert_eq!(render("build", &one[0]), "warning build: a.rs:4 m");
        let several = notes(
            br#"[{"annotation_level":"notice","path":"x","start_line":1,"message":"p"},
                 {"annotation_level":"failure","path":"y","start_line":2,"message":"q"}][{"annotation_level":"odd","path":"z","start_line":3,"message":"r"}]"#,
        )
        .unwrap();
        let lines: Vec<String> = several.iter().map(|n| render("j", n)).collect();
        assert_eq!(lines, vec!["notice j: x:1 p", "failure j: y:2 q", "odd j: z:3 r"]);
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — line breaks print as spaces, and an absent path or
    // line drops what it would have located
    #[test]
    fn a_multi_line_message_and_an_absent_location_render_on_one_line() {
        let n = notes(br#"[{"annotation_level":"warning","path":".github","start_line":null,"message":"one\ntwo\r\nthree"}]"#).unwrap();
        assert_eq!(render("j", &n[0]), "warning j: .github one two three");
        let n = notes(br#"[{"annotation_level":"notice","path":null,"message":"bare"}]"#).unwrap();
        assert_eq!(render("j", &n[0]), "notice j: bare");
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — a reply that is not the shape the call names refuses
    #[test]
    fn a_reply_off_its_shape_is_refused() {
        assert!(jobs(b"").is_err());
        assert!(jobs(b"not json").is_err());
        assert!(jobs(b"[]").is_err());
        assert!(jobs(br#"{"jobs":[{"id":"1","name":"a"}]}"#).is_err());
        assert!(notes(br#"{"jobs":[]}"#).is_err());
        assert!(notes(br#"[{"path":"a","message":"m"}]"#).is_err());
        assert!(notes(b"[1]").is_err());
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — the run id is a positive decimal and nothing else
    #[test]
    fn a_run_id_is_a_positive_decimal() {
        assert_eq!(run_id("42"), Some(42));
        for bad in ["0", "", "-1", "+1", "1e3", "x", "12a", "99999999999999999999999"] {
            assert_eq!(run_id(bad), None, "{}", bad);
        }
    }
}
