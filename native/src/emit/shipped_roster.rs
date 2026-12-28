// spec: gate-sdk/SPEC.md §The shipped roster — which roster targets one release ships, decided from
// the publish run's jobs and the published Releases, and the roster written for the packer
use crate::exit::{read_configured, Fault};
use crate::gates::release_bump::parse_version;
use crate::release_body::instant_epoch;
use crate::release_decl::{declarations, expand, template_fault, DEFAULT_DOC, SIDECAR};
use crate::{registry, walk};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const USAGE: &str = "usage: --emit shipped-roster --jobs <file> --releases <file> --version <X.Y.Z> --stalled-after <seconds> --out <file>";
const OPERANDS: [&str; 5] = ["--jobs", "--releases", "--version", "--stalled-after", "--out"];
pub const TARGETS_KNOB: &str = "GATE_SDK_NATIVE_TARGETS_FILE";
pub const RUNNERS_KNOB: &str = "GATE_SDK_NATIVE_RUNNERS_FILE";

const PLACEHOLDER: &str = "{target}";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Class {
    Binding,
    Advisory,
}

impl Class {
    fn word(self) -> &'static str {
        match self {
            Class::Binding => "binding",
            Class::Advisory => "advisory",
        }
    }
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — `gate_native_runner` and `gate_native_runner_class`'s reading
// of the one map: an absent class token is `binding`, and a line outside the grammar names nothing
fn runner_of(map: &str, target: &str) -> Option<(String, Class)> {
    let line = registry::members(map).into_iter().find(|l| l.split_whitespace().next() == Some(target))?;
    match line.split_whitespace().collect::<Vec<&str>>()[..] {
        [_, runner] | [_, runner, "binding"] => Some((runner.to_string(), Class::Binding)),
        [_, runner, "advisory"] => Some((runner.to_string(), Class::Advisory)),
        _ => None,
    }
}

struct Job {
    name: String,
    status: String,
    conclusion: String,
    steps: usize,
    attempt: i64,
    completed: Option<i64>,
    waited: Option<i64>,
}

impl Job {
    // spec: gate-sdk/SPEC.md §The shipped roster — a matrix job's name closes on its values, so a
    // target's tries are the jobs whose values hold the triple and no job name is spelled here
    fn builds(&self, target: &str) -> bool {
        self.parted().is_some_and(|(_, values)| values.split(',').any(|v| v.trim() == target))
    }

    fn parted(&self) -> Option<(&str, &str)> {
        self.name.strip_suffix(')')?.split_once('(')
    }

    fn title(&self) -> &str {
        self.parted().map_or(self.name.as_str(), |(title, _)| title.trim())
    }

    fn unstarted(&self) -> bool {
        self.status == "completed" && self.conclusion == "cancelled" && self.steps == 0
    }

    // spec: gate-sdk/SPEC.md §The shipped roster — a try this attempt did not run again is listed with
    // this attempt's creation and its own completion, so it ends before it was created
    fn carried(&self) -> bool {
        self.unstarted() && self.waited.is_some_and(|w| w < 0)
    }
}

fn document(path: &str, what: &str) -> Result<Value, Fault> {
    serde_json::from_str(&read_configured(path, what)?).map_err(|e| Fault::input(format!("the {} {} is not JSON: {}", what, path, e)))
}

fn jobs(doc: &Value) -> Option<Vec<Job>> {
    let text = |j: &Value, key: &str| j.get(key).and_then(Value::as_str).map(String::from);
    doc.get("jobs")?
        .as_array()?
        .iter()
        .map(|j| {
            let at = |key: &str| text(j, key).as_deref().and_then(instant_epoch);
            let completed = at("completed_at");
            Some(Job {
                name: text(j, "name")?,
                status: text(j, "status")?,
                conclusion: text(j, "conclusion").unwrap_or_default(),
                steps: j.get("steps").and_then(Value::as_array).map_or(0, Vec::len),
                attempt: j.get("run_attempt").and_then(Value::as_i64).unwrap_or(0),
                completed,
                waited: at("created_at").zip(completed).map(|(c, e)| e - c),
            })
        })
        .collect()
}

struct Release {
    version: String,
    assets: BTreeSet<String>,
}

fn releases(doc: &Value) -> Option<Vec<Release>> {
    let mut out = Vec::new();
    for r in doc.as_array()? {
        let tag = r.get("tag_name")?.as_str()?;
        let assets = r.get("assets")?.as_array()?;
        if r.get("draft")?.as_bool()? {
            continue;
        }
        out.push(Release {
            version: tag.strip_prefix('v').unwrap_or(tag).to_string(),
            assets: assets.iter().map(|a| a.get("name")?.as_str().map(String::from)).collect::<Option<_>>()?,
        });
    }
    Some(out)
}

// spec: gate-sdk/SPEC.md §The shipped roster — the declared templates naming a target's archive:
// per target, and no sidecar
fn archives(doc: &str) -> Result<Vec<String>, Fault> {
    let text = read_configured(doc, "release-assets declaration")?;
    let kept: Vec<String> = declarations(&text)
        .iter()
        .flat_map(|(_, t)| t.iter())
        .filter(|t| template_fault(t).is_none() && t.contains(PLACEHOLDER) && !t.ends_with(SIDECAR))
        .map(|t| t.to_string())
        .collect();
    if kept.is_empty() {
        return Err(Fault::refused(format!("{} declares no per-target archive, so no Release's targets can be read", doc)));
    }
    Ok(kept)
}

fn carries(release: &Release, templates: &[String], target: &str) -> bool {
    let t: Vec<&str> = templates.iter().map(String::as_str).collect();
    expand(&t, &release.version, &[target.to_string()]).iter().all(|n| release.assets.contains(n))
}

// spec: gate-sdk/SPEC.md §The shipped roster — every target a Release holds an archive for, one
// outside the roster included, since a published set is compared whole
fn published(release: &Release, templates: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for t in templates {
        let named = t.replace("{version}", &release.version);
        let Some((before, after)) = named.split_once(PLACEHOLDER) else { continue };
        for a in &release.assets {
            if let Some(target) = a.strip_prefix(before).and_then(|r| r.strip_suffix(after)) {
                out.insert(target.to_string());
            }
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §The shipped roster — the newest earlier published Release holding an
// archive for any of these targets
fn last_carrying(all: &[Release], templates: &[String], version: &str, targets: &[&str]) -> Option<String> {
    let order = |v: &str| parse_version(v, "a Release tag").ok();
    let this = order(version);
    all.iter()
        .filter(|r| targets.iter().any(|t| carries(r, templates, t)))
        .filter_map(|r| order(&r.version).map(|o| (o, &r.version)))
        .filter(|(o, _)| Some(o) < this.as_ref())
        .max()
        .map(|(_, v)| v.clone())
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Ships,
    Absent,
    Unserved(String),
    Refused(String),
}

// spec: gate-sdk/SPEC.md §The shipped roster — the one earlier try a carried one repeats: cancelled
// with no step run, completed at the same instant, and created before it
fn origin<'a>(jobs: &'a [Job], carried: &Job, target: &str) -> Option<&'a Job> {
    let ran = |j: &&Job| j.attempt < carried.attempt && j.builds(target) && j.unstarted() && !j.carried() && j.completed == carried.completed;
    match jobs.iter().filter(ran).collect::<Vec<&Job>>()[..] {
        [one] => Some(one),
        _ => None,
    }
}

enum Try {
    Served,
    Missed(i64),
    Broken(String),
}

fn read_try(jobs: &[Job], job: &Job, target: &str, bound: i64) -> Try {
    if job.status != "completed" {
        return Try::Broken(format!("its build job is still {}", job.status));
    }
    let job = if job.carried() {
        match origin(jobs, job, target) {
            Some(ran) => ran,
            None => return Try::Broken("its build job was carried over from an earlier attempt, and no one try in the listing is the one that ended then".to_string()),
        }
    } else {
        job
    };
    match (job.conclusion.as_str(), job.steps, job.waited) {
        ("success", ..) => Try::Served,
        ("cancelled", 0, None) => Try::Broken("its build job was cancelled with no step run, and its times do not parse".to_string()),
        ("cancelled", 0, Some(w)) if w < bound => {
            Try::Broken(format!("its build job was cancelled {} s after its creation with no step run, sooner than the {} s a missing runner takes", w, bound))
        }
        ("cancelled", 0, Some(w)) => Try::Missed(w),
        ("cancelled", n, _) => Try::Broken(format!("its build job was cancelled after {} step(s)", n)),
        ("", ..) => Try::Broken("its build job states no conclusion".to_string()),
        (c, ..) => Try::Broken(format!("its build job's conclusion is {}", c)),
    }
}

// spec: gate-sdk/SPEC.md §The shipped roster — the outcome table over the newest attempt's tries, in
// the order they ended: only a try no runner took is followed by another, and the last one decides
fn outcome(jobs: &[Job], target: &str, class: Class, bound: i64) -> Outcome {
    let newest = jobs.iter().map(|j| j.attempt).max();
    let mut tries: Vec<&Job> = jobs.iter().filter(|j| Some(j.attempt) == newest && j.builds(target)).collect();
    let titles: BTreeSet<&str> = tries.iter().map(|j| j.title()).collect();
    if titles.len() < tries.len() {
        return Outcome::Refused(format!("{} build jobs name it under {} job name(s), so they are no sequence of tries", tries.len(), titles.len()));
    }
    tries.sort_by_key(|j| (j.status != "completed" || j.completed.is_none(), j.completed));
    let Some((last, earlier)) = tries.split_last() else {
        return Outcome::Refused("no build job names it".to_string());
    };
    for t in earlier {
        let why = match read_try(jobs, t, target, bound) {
            Try::Missed(_) => continue,
            Try::Served => "its build job succeeded".to_string(),
            Try::Broken(why) => why,
        };
        return Outcome::Refused(format!("{}, in '{}', and '{}' followed it, though only a try no runner took is followed by another", why, t.title(), last.title()));
    }
    match (read_try(jobs, last, target, bound), class) {
        (Try::Served, _) => Outcome::Ships,
        (Try::Missed(_), Class::Advisory) => Outcome::Absent,
        (Try::Missed(w), Class::Binding) => Outcome::Unserved(format!("no runner took its build job in {} s, and its runner class is binding", w)),
        (Try::Broken(why), _) => Outcome::Refused(why),
    }
}

fn written(roster: &str, absent: &[(String, String)]) -> String {
    roster
        .split_inclusive('\n')
        .map(|l| match absent.iter().find(|(t, _)| l.trim() == t) {
            Some((t, v)) => format!("# absent: {} {}\n", t, v),
            None => l.to_string(),
        })
        .collect()
}

struct Inputs<'a> {
    jobs: &'a str,
    releases: &'a str,
    version: &'a str,
    bound: i64,
    targets: &'a str,
    runners: &'a str,
    declaration: &'a str,
}

// spec: gate-sdk/SPEC.md §The shipped roster — the written roster and the report, a pure function
// of its files; a refusal carries the report it got to
fn decide(i: &Inputs) -> Result<(String, String), Fault> {
    parse_version(i.version, "--version").map_err(Fault::refused)?;
    let roster = read_configured(i.targets, "target roster")?;
    let map = read_configured(i.runners, "runner map")?;
    let templates = archives(i.declaration)?;
    let targets: Vec<String> = registry::members(&roster).iter().map(|t| t.trim().to_string()).collect();
    if targets.is_empty() {
        return Err(Fault::refused(format!("the target roster {} declares no target", i.targets)));
    }
    let jobs = jobs(&document(i.jobs, "job listing")?)
        .ok_or_else(|| Fault::input(format!("{} is not a job listing: each entry of its 'jobs' array owes a name and a status", i.jobs)))?;
    let releases = releases(&document(i.releases, "Releases listing")?)
        .ok_or_else(|| Fault::input(format!("{} is not a Releases listing: each entry owes a tag_name, a draft flag and its assets' names", i.releases)))?;

    let own = releases.iter().find(|r| r.version == i.version).map(|r| published(r, &templates)).filter(|held| !held.is_empty());
    if let Some(stray) = own.as_ref().and_then(|held| held.iter().find(|t| !targets.contains(t))) {
        return Err(Fault::refused(format!("the Release of {} holds an archive for '{}', which the target roster {} does not declare", i.version, stray, i.targets)));
    }
    let (mut seats, mut absent, mut refused, mut report) = (BTreeMap::<String, Vec<&str>>::new(), Vec::new(), Vec::new(), Vec::new());
    let mut unserved: Vec<Value> = Vec::new();
    if own.is_some() {
        report.push(format!("published: the Release of {} exists, so this run ships its files and builds none", i.version));
    }
    for t in &targets {
        let (runner, class) = runner_of(&map, t).ok_or_else(|| Fault::refused(format!("{} gives target '{}' no runner of class binding or advisory", i.runners, t)))?;
        let (state, why) = match &own {
            Some(held) if held.contains(t) => (Outcome::Ships, ""),
            Some(_) => (Outcome::Absent, "the published Release holds no archive for it"),
            None => (outcome(&jobs, t, class, i.bound), "no runner took its build job"),
        };
        if own.is_none() && matches!(state, Outcome::Absent | Outcome::Unserved(_)) {
            unserved.push(json!({ "target": t, "runner": runner, "class": class.word() }));
        }
        match state {
            Outcome::Ships => {
                report.push(format!("{} ships", t));
                seats.entry(runner).or_default().push(t);
            }
            Outcome::Absent => {
                let last = last_carrying(&releases, &templates, i.version, &[t]).unwrap_or("none".to_string());
                report.push(format!("{} is absent: {}; the last release that carries it: {}", t, why, last));
                absent.push((t.clone(), last));
            }
            Outcome::Unserved(why) | Outcome::Refused(why) => refused.push(format!("{}: {}", t, why)),
        }
    }
    report.push(format!("unserved legs: {}", Value::from(unserved)));
    if !refused.is_empty() {
        return Err(Fault::refused(format!("this release has no shipped roster:\n  {}\n  help: re-run the failed jobs of this run.", refused.join("\n  "))).with_stdout(report.join("\n")));
    }
    let seats: Vec<Value> = seats
        .iter()
        .map(|(runner, held)| json!({ "runner": runner, "previous": last_carrying(&releases, &templates, i.version, held).unwrap_or_default() }))
        .collect();
    report.push(format!("front-door seats: {}", Value::from(seats)));
    Ok((written(&roster, &absent), format!("{}\n", report.join("\n"))))
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let [jobs, releases, version, bound, out] = super::named_operands(args, &OPERANDS, USAGE)?;
    let bound = bound
        .parse::<u32>()
        .map_err(|_| Fault::usage(format!("--stalled-after '{}' is not a count of seconds\n{}", bound, USAGE)))?;
    let (roster, report) = decide(&Inputs {
        jobs: &jobs,
        releases: &releases,
        version: &version,
        bound: i64::from(bound),
        targets: &walk::knob_refused(TARGETS_KNOB)?,
        runners: &walk::knob_refused(RUNNERS_KNOB)?,
        declaration: DEFAULT_DOC,
    })?;
    std::fs::write(&out, roster).map_err(|e| Fault::tool(format!("cannot write {}: {}", out, e)))?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exit::{INPUT, REFUSED, USAGE as USAGE_EXIT};
    use std::fs;

    // comment-tier-exempt: three attempts of one real publish run, trimmed to the fields the arm
    // reads: its macOS leg got no runner, was stopped by a person after 249 s, and ran
    const STALLED: &str = include_str!("shipped_roster/stalled.json");
    const STOPPED: &str = include_str!("shipped_roster/stopped.json");
    const RAN: &str = include_str!("shipped_roster/ran.json");

    const MAC: &str = "aarch64-apple-darwin";
    const WIN: &str = "x86_64-pc-windows-msvc";
    const LINUX: &str = "x86_64-unknown-linux-gnu";
    const ROSTER: &str = "# a header\nx86_64-unknown-linux-gnu\naarch64-apple-darwin\n# retired: old-triple 0.1.0\nx86_64-pc-windows-msvc\n";
    const MAP: &str = "x86_64-unknown-linux-gnu ubuntu-24.04\naarch64-apple-darwin macos-latest advisory\nx86_64-pc-windows-msvc windows-latest   advisory\n";
    const DECLARED: &str = "<!-- release-assets: p-{version}.tgz p-{version}.tgz.sha256 b-{version}-{target}.tar.gz b-{version}-{target}.tar.gz.sha256 -->\n";

    struct Case {
        root: std::path::PathBuf,
    }

    impl Case {
        fn new(name: &str, jobs: &str, releases: &str) -> Self {
            let root = crate::proc::temp_base().unwrap().join(format!("shipped-roster-{}-{}", name, std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            let c = Case { root };
            for (f, text) in [("jobs", jobs), ("releases", releases), ("targets", ROSTER), ("runners", MAP), ("doc", DECLARED)] {
                c.put(f, text);
            }
            c
        }

        fn put(&self, name: &str, text: &str) {
            fs::write(walk::child(&self.root, name), text).unwrap();
        }

        fn run(&self, version: &str, bound: i64) -> Result<(String, String), Fault> {
            let p = |n: &str| walk::child(&self.root, n).display().to_string();
            decide(&Inputs { jobs: &p("jobs"), releases: &p("releases"), version, bound, targets: &p("targets"), runners: &p("runners"), declaration: &p("doc") })
        }
    }

    impl Drop for Case {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn release(version: &str, draft: bool, targets: &[&str]) -> String {
        let assets: Vec<String> = targets.iter().map(|t| format!("{{\"name\":\"b-{}-{}.tar.gz\"}}", version, t)).collect();
        format!("{{\"tag_name\":\"v{}\",\"draft\":{},\"assets\":[{}]}}", version, draft, assets.join(","))
    }

    fn listing(releases: &[String]) -> String {
        format!("[{}]", releases.join(","))
    }

    fn leg(target: &str, status: &str, conclusion: &str, completed: &str, steps: &str) -> String {
        format!("{{\"jobs\":[{{\"name\":\"build ({}, r)\",\"status\":\"{}\",\"conclusion\":{},\"created_at\":\"2026-01-01T00:00:00Z\",\"completed_at\":{},\"steps\":{}}}]}}", target, status, conclusion, completed, steps)
    }

    fn one(listing: &str, target: &str, class: Class) -> Outcome {
        outcome(&jobs(&serde_json::from_str(listing).unwrap()).expect("a job listing"), target, class, 840)
    }

    #[test]
    fn a_run_whose_legs_all_ran_ships_the_roster_unchanged() {
        let (roster, report) = Case::new("ran", RAN, "[]").run("0.9.0", 840).expect("refused");
        assert_eq!(roster, ROSTER);
        let seats = "[{\"previous\":\"\",\"runner\":\"macos-latest\"},{\"previous\":\"\",\"runner\":\"ubuntu-24.04\"},{\"previous\":\"\",\"runner\":\"windows-latest\"}]";
        assert_eq!(report, format!("{} ships\n{} ships\n{} ships\nunserved legs: []\nfront-door seats: {}\n", LINUX, MAC, WIN, seats));
    }

    #[test]
    fn a_stalled_advisory_leg_is_absent_and_names_the_newest_earlier_carrier() {
        let earlier = listing(&[
            release("1.0.0", false, &[LINUX, MAC]),
            release("0.10.0", true, &[LINUX, MAC]),
            release("0.8.0", false, &[LINUX]),
            release("0.7.0", false, &[LINUX, MAC]),
            release("0.6.0", false, &[LINUX, MAC]),
        ]);
        let (roster, report) = Case::new("stalled", STALLED, &earlier).run("0.11.0", 840).expect("refused");
        assert_eq!(roster, ROSTER.replace(&format!("{}\n", MAC), &format!("# absent: {} 0.7.0\n", MAC)));
        assert!(report.contains(&format!("{} is absent", MAC)) && report.contains(&format!("{} ships", WIN)), "{}", report);
        let (roster, _) = Case::new("never", STALLED, "[]").run("0.11.0", 840).expect("refused");
        assert!(roster.contains(&format!("\n# absent: {} none\n", MAC)), "{}", roster);
    }

    #[test]
    fn a_leg_a_person_stopped_refuses_and_names_itself() {
        let e = Case::new("stopped", STOPPED, "[]").run("0.9.0", 840).expect_err("a stopped run has no roster");
        assert_eq!(e.status(), REFUSED);
        assert!(e.message.contains(&format!("{}: its build job was cancelled 249 s after its creation", MAC)), "{}", e);
        assert!(!e.message.contains(WIN) && e.stdout.is_some_and(|s| s.contains(&format!("{} ships", WIN))), "{}", e.message);
    }

    #[test]
    fn each_row_of_the_outcome_table_is_held() {
        assert_eq!(one(STALLED, MAC, Class::Advisory), Outcome::Absent);
        let refused = |o: Outcome, word: &str| match o {
            Outcome::Unserved(why) | Outcome::Refused(why) => assert!(why.contains(word), "{} lacks {}", why, word),
            other => panic!("{:?} where {} was owed a refusal", other, word),
        };
        refused(one(STALLED, MAC, Class::Binding), "class is binding");
        refused(one(STALLED, "nosuch-triple", Class::Advisory), "no build job names it");
        let late = "\"2026-01-01T00:14:00Z\"";
        assert_eq!(one(&leg(MAC, "completed", "\"cancelled\"", late, "[]"), MAC, Class::Advisory), Outcome::Absent, "the bound itself is a stall");
        refused(one(&leg(MAC, "completed", "\"cancelled\"", "\"2026-01-01T00:13:59Z\"", "[]"), MAC, Class::Advisory), "839 s");
        refused(one(&leg(MAC, "completed", "\"cancelled\"", late, "[{\"number\":1}]"), MAC, Class::Advisory), "after 1 step");
        refused(one(&leg(MAC, "completed", "\"cancelled\"", "null", "[]"), MAC, Class::Advisory), "do not parse");
        refused(one(&leg(MAC, "completed", "\"failure\"", late, "[{\"number\":1}]"), MAC, Class::Advisory), "failure");
        refused(one(&leg(MAC, "completed", "\"timed_out\"", late, "[]"), MAC, Class::Advisory), "timed_out");
        refused(one(&leg(MAC, "queued", "null", "null", "[]"), MAC, Class::Advisory), "still queued");
        refused(one(&leg(&format!("{}, r) (x, {}", MAC, MAC), "completed", "\"success\"", late, "[]"), WIN, Class::Advisory), "no build job");
    }

    // spec: gate-sdk/SPEC.md §The shipped roster — one try of an attempt: its job name before the
    // values, its creation and its completion in seconds, its conclusion and its count of steps
    fn tries(rows: &[(i64, &str, &str, i64, i64, &str, usize)]) -> String {
        let at = |s: i64| format!("2026-01-01T{:02}:{:02}:{:02}Z", 10 + s / 3600, s / 60 % 60, s % 60);
        let row = |(attempt, name, target, created, completed, conclusion, steps): &(i64, &str, &str, i64, i64, &str, usize)| {
            json!({ "name": format!("{} ({}, r)", name, target), "run_attempt": attempt, "status": "completed", "conclusion": conclusion,
                "created_at": at(*created), "completed_at": at(*completed), "steps": vec![json!({}); *steps] })
        };
        json!({ "jobs": rows.iter().map(row).collect::<Vec<Value>>() }).to_string()
    }

    fn attempts(rows: &[(i64, &str, i64, i64, &str, usize)]) -> String {
        tries(&rows.iter().map(|&(a, target, from, to, end, steps)| (a, FIRST, target, from, to, end, steps)).collect::<Vec<_>>())
    }

    const FIRST: &str = "build / build";
    const AGAIN: &str = "build-again / build";
    const FINAL: &str = "build-last / build";

    // spec: gate-sdk/SPEC.md §The shipped roster — a recorded run, each named target's leg replaced by
    // its tries, one 1000 s slot after the other from the recorded legs' own day
    fn recorded(listing: &str, rows: &[(&str, &[&str])]) -> String {
        let mut doc: Value = serde_json::from_str(listing).unwrap();
        let jobs = doc["jobs"].as_array_mut().unwrap();
        for (target, ends) in rows {
            jobs.retain(|j| !j["name"].as_str().unwrap().contains(target));
            let made: Vec<_> = ends.iter().zip([FIRST, AGAIN, FINAL]).enumerate().map(|(n, (end, name))| {
                let from = 1000 * n as i64;
                match *end {
                    "missed" => (1, name, *target, from, from + 900, "cancelled", 0),
                    "served" => (1, name, *target, from, from + 200, "success", 8),
                    other => (1, name, *target, from, from + 200, other, 4),
                }
            }).collect();
            let made: Value = serde_json::from_str(&tries(&made)).unwrap();
            jobs.extend(made["jobs"].as_array().unwrap().iter().map(|j| {
                let mut j = j.clone();
                j.as_object_mut().unwrap().remove("run_attempt");
                j
            }));
        }
        doc.to_string()
    }

    fn unserved(rows: &[(&str, &str, &str)]) -> String {
        let row = |(t, r, c): &(&str, &str, &str)| format!("{{\"class\":\"{}\",\"runner\":\"{}\",\"target\":\"{}\"}}", c, r, t);
        format!("unserved legs: [{}]", rows.iter().map(row).collect::<Vec<_>>().join(","))
    }

    const NO_MAC: (&str, &str, &str) = (MAC, "macos-latest", "advisory");
    const NO_WIN: (&str, &str, &str) = (WIN, "windows-latest", "advisory");
    const NO_LINUX: (&str, &str, &str) = (LINUX, "ubuntu-24.04", "binding");

    #[test]
    fn a_target_served_on_any_try_ships_whatever_its_class() {
        for (target, name) in [(MAC, "mac"), (LINUX, "linux")] {
            for ends in [&["served"][..], &["missed", "served"], &["missed", "missed", "served"]] {
                let (roster, report) = Case::new(&format!("served-{}-{}", name, ends.len()), &recorded(RAN, &[(target, ends)]), "[]").run("0.9.0", 840).expect("refused");
                assert_eq!(roster, ROSTER, "{} {:?}", target, ends);
                assert!(report.contains(&format!("{} ships\n", target)) && report.contains(&format!("\n{}\n", unserved(&[]))), "{}", report);
            }
        }
    }

    #[test]
    fn a_target_missed_on_every_try_is_named_for_the_next_one() {
        for ends in [&["missed"][..], &["missed"; 2], &["missed"; 3]] {
            let (roster, report) = Case::new(&format!("missed-{}", ends.len()), &recorded(RAN, &[(MAC, ends)]), "[]").run("0.9.0", 840).expect("refused");
            assert!(roster.contains(&format!("\n# absent: {} none\n", MAC)), "{}", roster);
            assert!(report.contains(&format!("{} is absent", MAC)) && report.contains(&format!("\n{}\nfront-door seats: ", unserved(&[NO_MAC]))), "{}", report);
        }
        let (_, report) = Case::new("real", STALLED, "[]").run("0.9.0", 840).expect("refused");
        assert!(report.contains(&unserved(&[NO_MAC])), "{}", report);
    }

    #[test]
    fn of_two_missed_targets_only_the_one_still_missed_is_named() {
        let first = recorded(RAN, &[(MAC, &["missed"]), (WIN, &["missed"])]);
        let (_, report) = Case::new("both", &first, "[]").run("0.9.0", 840).expect("refused");
        assert!(report.contains(&unserved(&[NO_MAC, NO_WIN])), "{}", report);
        let second = recorded(RAN, &[(MAC, &["missed", "missed"]), (WIN, &["missed", "served"])]);
        let (roster, report) = Case::new("parted", &second, "[]").run("0.9.0", 840).expect("refused");
        assert!(report.contains(&unserved(&[NO_MAC])) && report.contains(&format!("{} ships", WIN)), "{}", report);
        assert!(roster.contains(&format!("\n{}\n", WIN)) && roster.contains(&format!("# absent: {} ", MAC)), "{}", roster);
    }

    #[test]
    fn a_missed_binding_target_refuses_and_is_still_named_for_the_next_try() {
        for ends in [&["missed"][..], &["missed"; 3]] {
            let e = Case::new(&format!("binding-{}", ends.len()), &recorded(RAN, &[(LINUX, ends)]), "[]").run("0.9.0", 840).expect_err("no release ships without a binding target");
            assert_eq!(e.status(), REFUSED);
            assert!(e.message.contains(&format!("{}: no runner took its build job in 900 s, and its runner class is binding", LINUX)), "{}", e);
            assert!(e.stdout.as_deref().is_some_and(|s| s.ends_with(&format!("\n{}", unserved(&[NO_LINUX])))), "{:?}", e.stdout);
        }
    }

    #[test]
    fn a_try_that_ran_is_never_named_for_another() {
        for (n, (ends, word)) in [
            (&["failure"][..], "conclusion is failure"),
            (&["missed", "failure"], "conclusion is failure"),
            (&["failure", "served"], "conclusion is failure, in 'build / build', and 'build-again / build' followed it"),
            (&["served", "missed"], "its build job succeeded, in 'build / build', and 'build-again / build' followed it"),
            (&["missed", "cancelled", "served"], "cancelled after 4 step(s), in 'build-again / build', and 'build-last / build' followed it"),
        ].into_iter().enumerate() {
            let e = Case::new(&format!("ran-{}", n), &recorded(RAN, &[(MAC, ends), (WIN, &["missed"])]), "[]").run("0.9.0", 840).expect_err(word);
            assert_eq!(e.status(), REFUSED);
            assert!(e.message.contains(word) && !e.message.contains(WIN), "{}", e);
            assert!(e.stdout.as_deref().is_some_and(|s| s.ends_with(&unserved(&[NO_WIN]))), "a refusal elsewhere withholds no missed target: {:?}", e.stdout);
        }
    }

    #[test]
    fn an_open_try_is_read_last_and_refuses() {
        let mut doc: Value = serde_json::from_str(&recorded(RAN, &[(MAC, &["missed", "served"])])).unwrap();
        for j in doc["jobs"].as_array_mut().unwrap().iter_mut().filter(|j| j["name"].as_str().unwrap().starts_with(AGAIN)) {
            j["status"] = json!("queued");
            j["conclusion"] = Value::Null;
            j["completed_at"] = Value::Null;
        }
        for flip in [false, true] {
            if flip {
                doc["jobs"].as_array_mut().unwrap().reverse();
            }
            let e = Case::new(&format!("open-{}", flip), &doc.to_string(), "[]").run("0.9.0", 840).expect_err("an open try decides nothing");
            assert!(e.message.contains(&format!("{}: its build job is still queued", MAC)), "{}", e);
            assert!(e.stdout.as_deref().is_some_and(|s| s.ends_with(&unserved(&[]))), "{:?}", e.stdout);
        }
    }

    #[test]
    fn a_job_list_that_lacks_a_target_or_does_not_parse_ships_nothing() {
        let lacking = recorded(RAN, &[(MAC, &[])]);
        let e = Case::new("lacking", &lacking, "[]").run("0.9.0", 840).expect_err("a target with no job is no missing runner");
        assert!(e.status() == REFUSED && e.message.contains(&format!("{}: no build job names it", MAC)), "{}", e);
        assert!(e.stdout.as_deref().is_some_and(|s| s.ends_with(&unserved(&[]))), "{:?}", e.stdout);
        for text in ["", "{\"jobs\":[{\"name\":\"build / build (", "null", "{\"message\":\"Not Found\"}"] {
            let e = Case::new("unread", text, "[]").run("0.9.0", 840).expect_err(text);
            assert!(e.status() == INPUT && e.stdout.is_none(), "{:?}: no line a later try could read", text);
        }
    }

    #[test]
    fn tries_carried_whole_to_a_second_attempt_read_as_they_did_in_the_first() {
        let first = [(1, FIRST, MAC, 0, 900, "cancelled", 0), (1, AGAIN, MAC, 950, 1850, "cancelled", 0)];
        let carried = [(2, FIRST, MAC, 5000, 900, "cancelled", 0), (2, AGAIN, MAC, 5000, 1850, "cancelled", 0)];
        assert_eq!(one(&tries(&[&first[..], &carried[..]].concat()), MAC, Class::Advisory), Outcome::Absent);
        let served = [(1, FINAL, MAC, 1900, 2100, "success", 8), (2, FINAL, MAC, 5000, 2100, "success", 8)];
        for class in [Class::Advisory, Class::Binding] {
            assert_eq!(one(&tries(&[&first[..], &carried[..], &served[..]].concat()), MAC, class), Outcome::Ships);
        }
        let again = (2, FINAL, MAC, 5000, 5900, "cancelled", 0);
        assert_eq!(one(&tries(&[&first[..], &carried[..], &[again]].concat()), MAC, Class::Advisory), Outcome::Absent);
    }

    #[test]
    fn a_carried_stall_is_read_from_the_attempt_that_waited() {
        let stalled = (1, MAC, 0, 900, "cancelled", 0);
        let (twice, thrice) = ((2, MAC, 1000, 900, "cancelled", 0), (3, MAC, 2000, 900, "cancelled", 0));
        for rows in [vec![stalled, twice], vec![stalled, twice, thrice], vec![thrice, twice, stalled]] {
            assert_eq!(one(&attempts(&rows), MAC, Class::Advisory), Outcome::Absent, "{:?}", rows);
        }
        let late = (1, MAC, 0, 300, "cancelled", 0);
        assert_eq!(one(&attempts(&[late, (2, MAC, 400, 1300, "cancelled", 0), (3, MAC, 1400, 1300, "cancelled", 0)]), MAC, Class::Advisory), Outcome::Absent);
        let ran = [(1, WIN, 0, 200, "success", 8), stalled, (2, WIN, 1000, 200, "success", 8), twice];
        assert_eq!(one(&attempts(&ran), WIN, Class::Advisory), Outcome::Ships, "a carried success still ships");
    }

    #[test]
    fn a_carried_leg_that_is_no_recognised_stall_refuses() {
        let carried = |attempt: i64, ended: i64| (attempt, MAC, 5000, ended, "cancelled", 0);
        let stalled = (1, MAC, 0, 900, "cancelled", 0);
        let refused = |rows: &[(i64, &str, i64, i64, &str, usize)], class: Class, word: &str| match one(&attempts(rows), MAC, class) {
            Outcome::Unserved(why) | Outcome::Refused(why) => assert!(why.contains(word), "{} lacks {}", why, word),
            other => panic!("{:?} over {:?}, where {} was owed a refusal", other, rows, word),
        };
        let ours = Class::Advisory;
        refused(&[(1, MAC, 0, 249, "cancelled", 0), carried(2, 249)], ours, "cancelled 249 s");
        refused(&[stalled, (2, MAC, 1000, 1249, "cancelled", 0), carried(3, 1249)], ours, "cancelled 249 s");
        refused(&[stalled, carried(2, 900)], Class::Binding, "class is binding");
        for rows in [
            vec![carried(2, 900)],
            vec![(1, MAC, 0, 901, "cancelled", 0), carried(2, 900)],
            vec![(1, MAC, 0, 900, "failure", 0), carried(2, 900)],
            vec![(1, MAC, 0, 900, "cancelled", 3), carried(2, 900)],
            vec![(1, WIN, 0, 900, "cancelled", 0), carried(2, 900)],
            vec![(2, MAC, 0, 900, "cancelled", 0), carried(3, 900), (1, MAC, 0, 900, "cancelled", 0)],
            vec![carried(2, 900), carried(3, 900)],
        ] {
            refused(&rows, ours, "carried over from an earlier attempt");
        }
        refused(&[stalled, (2, WIN, 1000, 1200, "success", 8)], ours, "no build job names it");
        refused(&[stalled, (2, MAC, 1000, 1200, "failure", 4)], ours, "conclusion is failure");
    }

    #[test]
    fn two_jobs_naming_one_target_refuse() {
        let twice = STALLED.replace(WIN, MAC);
        assert!(matches!(one(&twice, MAC, Class::Advisory), Outcome::Refused(w) if w.contains("2 build jobs")));
        let named = tries(&[(1, FIRST, MAC, 0, 900, "cancelled", 0), (1, AGAIN, MAC, 950, 1100, "success", 8), (1, AGAIN, MAC, 950, 1200, "success", 8)]);
        assert!(matches!(one(&named, MAC, Class::Advisory), Outcome::Refused(w) if w.contains("3 build jobs name it under 2 job name(s)")));
    }

    #[test]
    fn a_seat_upgrades_from_the_newest_earlier_release_of_its_own_platform() {
        let earlier = listing(&[
            release("0.9.0", false, &[LINUX, WIN]),
            release("0.10.0", true, &[LINUX, MAC]),
            release("0.8.0", false, &[LINUX, MAC]),
            release("0.7.0", false, &[LINUX, MAC]),
        ]);
        let case = Case::new("seats", RAN, &earlier);
        let seat = |runner: &str, previous: &str| format!("{{\"previous\":\"{}\",\"runner\":\"{}\"}}", previous, runner);
        let (_, report) = case.run("0.11.0", 840).expect("refused");
        let want = [seat("macos-latest", "0.8.0"), seat("ubuntu-24.04", "0.9.0"), seat("windows-latest", "0.9.0")].join(",");
        assert!(report.ends_with(&format!("\nfront-door seats: [{}]\n", want)), "{}", report);

        case.put("runners", &MAP.replace("windows-latest  ", "macos-latest"));
        let (_, report) = case.run("0.11.0", 840).expect("refused");
        let want = [seat("macos-latest", "0.9.0"), seat("ubuntu-24.04", "0.9.0")].join(",");
        assert!(report.ends_with(&format!("\nfront-door seats: [{}]\n", want)), "one seat per runner, from whichever of its targets is newest: {}", report);

        let (_, report) = Case::new("gone", STALLED, &earlier).run("0.11.0", 840).expect("refused");
        assert!(!report.lines().last().unwrap().contains("macos-latest"), "an absent platform has no seat: {}", report);
    }

    #[test]
    fn a_published_set_is_shipped_again_whatever_the_legs_did() {
        let same = |r: &str, t: &str, why: &str| assert!(r.starts_with("published: the Release of 0.9.0 ") && r.contains(&format!("{}{}", t, why)), "{}", r);
        let whole = listing(&[release("0.9.0", false, &[LINUX, MAC, WIN]), release("0.8.0", false, &[MAC])]);
        for (name, legs) in [("stall", STALLED), ("stop", STOPPED), ("all", RAN)] {
            let (roster, report) = Case::new(name, legs, &whole).run("0.9.0", 840).expect("the published set ships");
            assert_eq!(roster, ROSTER, "{}", name);
            same(&report, MAC, " ships\n");
            assert!(report.contains("\nunserved legs: []\n"), "{}", report);
        }
        let narrow = listing(&[release("0.9.0", false, &[LINUX, WIN]), release("0.8.0", false, &[MAC])]);
        for (name, legs) in [("late", RAN), ("again", STALLED)] {
            let (roster, report) = Case::new(name, legs, &narrow).run("0.9.0", 840).expect("a late runner widens no published set");
            assert_eq!(roster, ROSTER.replace(&format!("{}\n", MAC), &format!("# absent: {} 0.8.0\n", MAC)), "{}", name);
            same(&report, MAC, " is absent: the published Release holds no archive for it; the last release that carries it: 0.8.0\n");
            assert!(!report.contains("macos-latest") && report.contains("\nunserved legs: []\n"), "{}", report);
        }
        let bare = listing(&[release("0.9.0", false, &[])]);
        let (_, report) = Case::new("bare", STALLED, &bare).run("0.9.0", 840).expect("a Release with no archive fixes no set");
        assert!(!report.contains("published:"), "{}", report);
        let stray = listing(&[release("0.9.0", false, &[LINUX, "other-triple"])]);
        let e = Case::new("stray", RAN, &stray).run("0.9.0", 840).expect_err("an undeclared archive");
        assert!(e.status() == REFUSED && e.message.contains("'other-triple'"), "{}", e);
    }

    #[test]
    fn unreadable_input_is_told_from_a_refusal() {
        let c = Case::new("input", RAN, "[]");
        for (file, text) in [("jobs", "{"), ("jobs", "{}"), ("jobs", "{\"jobs\":[{\"name\":\"x\"}]}"), ("releases", "{}"), ("releases", "[{\"tag_name\":\"v1.0.0\"}]")] {
            c.put("jobs", RAN);
            c.put("releases", "[]");
            c.put(file, text);
            assert_eq!(c.run("0.9.0", 840).expect_err(text).status(), INPUT, "{} {}", file, text);
        }
        c.put("jobs", RAN);
        c.put("releases", "[]");
        for (file, text) in [("targets", "# none\n"), ("runners", "x86_64-unknown-linux-gnu r\n"), ("runners", "x86_64-unknown-linux-gnu r other\n"), ("doc", "nothing\n")] {
            let held = fs::read_to_string(walk::child(&c.root, file)).unwrap();
            c.put(file, text);
            assert_eq!(c.run("0.9.0", 840).expect_err(text).status(), REFUSED, "{} {}", file, text);
            c.put(file, &held);
        }
        assert_eq!(c.run("v0.9.0", 840).expect_err("a tag is no version").status(), REFUSED);
    }

    #[test]
    fn a_malformed_argv_refuses_with_the_usage() {
        let _g = crate::knobenv::lock();
        let full = ["--jobs", "j", "--releases", "r", "--version", "1.2.3", "--stalled-after", "840", "--out", "o"];
        let mut spelled: Vec<Vec<&str>> = vec![vec![], full[..8].to_vec(), full[..9].to_vec()];
        for bad in ["-1", "14m", ""] {
            let mut v = full.to_vec();
            v[7] = bad;
            spelled.push(v);
        }
        for args in spelled {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            let fault = emit(&args).expect_err("a malformed argv must refuse");
            assert_eq!(fault.status(), USAGE_EXIT, "{:?}", args);
            assert!(fault.message.ends_with(USAGE), "{:?}", fault.message);
        }
    }
}
