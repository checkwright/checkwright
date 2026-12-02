// spec: evidence-kit/SPEC.md §Layout and configuration — `parse-status-records`: a log of
// `key=value` status records to one scenario per record, the grammar spelled on the arm's argv
// spec: gate-sdk/SPEC.md §The non-gate arm — an empty roster of the *happens to read nothing*
// kind: the grammar and the log arrive on argv and the arm resolves no kit knob
use crate::exit::Fault;

pub const KNOBS: &[&str] = &[];
pub const USAGE: &str = "usage: --emit parse-status-records --scenario <key>[,<key>…] \
[--verdict <key> --map <value>=<status>[,…]] [--rc <key> --rc-map <code>=<status>[,…]] <log>\n  \
a <status> is pass, fail or ignore; at least one of the two pairs is given";

const STATUSES: &[&str] = &["pass", "fail", "ignore"];

type Pair = (String, Vec<(String, &'static str)>);

#[derive(Debug, Default, PartialEq)]
struct Grammar {
    scenario: Vec<String>,
    verdict: Option<Pair>,
    rc: Option<Pair>,
}

fn status_word(word: &str) -> Option<&'static str> {
    STATUSES.iter().copied().find(|s| *s == word)
}

fn map_entries(flag: &str, value: &str) -> Result<Vec<(String, &'static str)>, String> {
    let mut entries = Vec::new();
    for entry in value.split(',') {
        let (from, to) = entry
            .split_once('=')
            .filter(|(f, _)| !f.is_empty())
            .ok_or_else(|| format!("{} entry '{}' is not <value>=<status>", flag, entry))?;
        let status = status_word(to)
            .ok_or_else(|| format!("{} entry '{}' maps to '{}', not one of pass, fail or ignore", flag, entry, to))?;
        entries.push((from.to_string(), status));
    }
    Ok(entries)
}

fn pair(
    key_flag: &str,
    key: Option<String>,
    map_flag: &str,
    map: Option<String>,
) -> Result<Option<Pair>, String> {
    match (key, map) {
        (None, None) => Ok(None),
        (Some(k), Some(m)) => Ok(Some((k, map_entries(map_flag, &m)?))),
        (Some(_), None) => Err(format!("{} needs {}", key_flag, map_flag)),
        (None, Some(_)) => Err(format!("{} needs {}", map_flag, key_flag)),
    }
}

// spec: evidence-kit/SPEC.md §Layout and configuration — an argument vector the arm cannot parse
// is exit 2, the message naming the argument at fault
fn parse_args(args: &[String]) -> Result<(Grammar, String), String> {
    let flags = ["--scenario", "--verdict", "--map", "--rc", "--rc-map"];
    let mut given: Vec<Option<String>> = vec![None; flags.len()];
    let mut log: Option<String> = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        if let Some(i) = flags.iter().position(|f| f == arg) {
            let value = it
                .next()
                .filter(|v| !v.is_empty())
                .ok_or_else(|| format!("{} needs a value", arg))?;
            if given[i].replace(value.clone()).is_some() {
                return Err(format!("{} is given twice", arg));
            }
        } else if arg.starts_with("--") {
            return Err(format!("unknown argument {}", arg));
        } else if log.replace(arg.clone()).is_some() {
            return Err(format!("one <log> only, and '{}' is a second", arg));
        }
    }
    let mut given = given.into_iter();
    let mut next = || given.next().flatten();
    let (scenario, verdict, map, rc, rc_map) = (next(), next(), next(), next(), next());
    let scenario: Vec<String> = scenario
        .ok_or("needs --scenario")?
        .split(',')
        .map(str::to_string)
        .collect();
    if scenario.iter().any(String::is_empty) {
        return Err("--scenario names an empty key".to_string());
    }
    let verdict = pair("--verdict", verdict, "--map", map)?;
    let rc = pair("--rc", rc, "--rc-map", rc_map)?;
    if verdict.is_none() && rc.is_none() {
        return Err("needs --verdict with --map, --rc with --rc-map, or both".to_string());
    }
    let log = log.filter(|l| !l.is_empty()).ok_or("needs a <log>, last")?;
    Ok((Grammar { scenario, verdict, rc }, log))
}

fn lookup(map: &[(String, &'static str)], value: &str) -> Option<&'static str> {
    map.iter().find(|(from, _)| from == value).map(|(_, s)| *s)
}

// spec: evidence-kit/SPEC.md §Layout and configuration — the verdict key outranks the rc key, an
// exact entry outranks the class-prefix one, and a value neither map reads is `fail`, noted
fn status(g: &Grammar, fields: &[(&str, &str)], scenario: &str, notes: &mut Vec<String>) -> &'static str {
    let value = |key: &str| fields.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v);
    if let Some((key, map)) = &g.verdict {
        if let Some(v) = value(key) {
            let class = v.split_once(':').map_or(v, |(c, _)| c);
            return lookup(map, v).or_else(|| lookup(map, class)).unwrap_or_else(|| {
                notes.push(format!("{}: {}={} is in no --map entry, read as fail", scenario, key, v));
                "fail"
            });
        }
    }
    if let Some((key, map)) = &g.rc {
        if let Some(v) = value(key) {
            return lookup(map, v).unwrap_or_else(|| {
                notes.push(format!("{}: {}={} is in no --rc-map entry, read as fail", scenario, key, v));
                "fail"
            });
        }
    }
    let keys: Vec<&str> = g.verdict.iter().chain(g.rc.iter()).map(|(k, _)| k.as_str()).collect();
    notes.push(format!("{}: the record carries no status, neither {}, read as fail", scenario, keys.join(" nor ")));
    "fail"
}

// spec: evidence-kit/SPEC.md §Layout and configuration — one line per scenario in first-seen
// order, its status the last record's; a line lacking a scenario key's value is no record
fn scenarios(g: &Grammar, text: &str) -> (String, Vec<String>) {
    let mut rows: Vec<(String, &'static str)> = Vec::new();
    let mut notes = Vec::new();
    for line in text.lines() {
        let fields: Vec<(&str, &str)> = line.split_whitespace().filter_map(|t| t.split_once('=')).collect();
        let last = |key: &str| fields.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v);
        let parts: Option<Vec<&str>> = g.scenario.iter().map(|k| last(k).filter(|v| !v.is_empty())).collect();
        let Some(parts) = parts else { continue };
        let name = parts.join("/");
        let st = status(g, &fields, &name, &mut notes);
        match rows.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = st,
            None => rows.push((name, st)),
        }
    }
    let out = rows.iter().map(|(n, s)| format!("{} {}\n", n, s)).collect();
    (out, notes)
}

// spec: evidence-kit/SPEC.md §The evidence adapters — the log arrives last, after the grammar the
// parser value spells
pub fn emit(args: &[String]) -> Result<String, Fault> {
    let (grammar, log) = parse_args(args).map_err(|m| Fault::usage(format!("{}\n{}", m, USAGE)))?;
    if !std::path::Path::new(&log).is_file() {
        return Err(Fault::refused(format!("log not found: {}", log)));
    }
    let text = super::read_text(&log).map_err(|m| Fault::reading(&log, m))?;
    let (out, notes) = scenarios(&grammar, &text);
    for note in notes {
        eprintln!("parse-status-records: {}", note);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(words: &str) -> Vec<String> {
        words.split_whitespace().map(str::to_string).collect()
    }

    fn grammar(words: &str) -> Grammar {
        parse_args(&argv(&format!("{} run.log", words))).unwrap().0
    }

    const BOTH: &str = "--scenario arm,stage --verdict verdict --map PASS=pass,FAIL=fail,HARNESS-FAULT=fail,\
HARNESS-FAULT:skip=ignore --rc rc --rc-map 0=pass,1=fail";

    // spec: evidence-kit/SPEC.md §Layout and configuration — a record per verdict class, an exact
    // entry beating the class-prefix one
    #[test]
    fn each_verdict_class_maps_and_an_exact_entry_beats_its_class() {
        let log = concat!(
            "rc=0 arm=a stage=build verdict=PASS step=3\n",
            "rc=1 arm=b stage=build verdict=FAIL:assert\n",
            "arm=c stage=build verdict=HARNESS-FAULT:timeout rc=0\n",
            "arm=d stage=build verdict=HARNESS-FAULT:skip\n",
        );
        let (out, notes) = scenarios(&grammar(BOTH), log);
        assert_eq!(out, "a/build pass\nb/build fail\nc/build fail\nd/build ignore\n");
        assert!(notes.is_empty(), "{:?}", notes);
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a record with no verdict key reads its
    // rc, and an unmapped verdict reads fail even where its rc maps
    #[test]
    fn the_rc_falls_back_and_never_rescues_an_unmapped_verdict() {
        let log = "arm=a stage=s rc=0\narm=b stage=s rc=1\narm=c stage=s verdict=NEW-CLASS rc=0\narm=e stage=s rc=7\n";
        let (out, notes) = scenarios(&grammar(BOTH), log);
        assert_eq!(out, "a/s pass\nb/s fail\nc/s fail\ne/s fail\n");
        assert_eq!(notes.len(), 2);
        assert!(notes[0].contains("verdict=NEW-CLASS"), "{}", notes[0]);
        assert!(notes[1].contains("rc=7"), "{}", notes[1]);
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a record holding neither key reads
    // fail, named on stderr as carrying no status
    #[test]
    fn a_record_carrying_neither_key_reads_fail() {
        let (out, notes) = scenarios(&grammar(BOTH), "arm=a stage=s step=4\n");
        assert_eq!(out, "a/s fail\n");
        assert_eq!(notes, vec!["a/s: the record carries no status, neither verdict nor rc, read as fail".to_string()]);
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a line lacking a scenario key's value is
    // skipped, a repeated key keeps its last value and a repeated scenario its last status
    #[test]
    fn non_records_are_skipped_and_the_last_record_wins() {
        let log = concat!(
            "== harness start ==\n",
            "arm=a verdict=PASS\n",
            "arm= stage=s verdict=PASS\n",
            "arm=a stage=s verdict=FAIL\n",
            "arm=b stage=x stage=s verdict=PASS\n",
            "arm=a stage=s verdict=PASS\n",
        );
        let (out, notes) = scenarios(&grammar(BOTH), log);
        assert_eq!(out, "a/s pass\nb/s pass\n");
        assert!(notes.is_empty());
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — either pair alone is a whole grammar
    #[test]
    fn either_pair_alone_parses() {
        let g = grammar("--scenario arm --rc rc --rc-map 0=pass");
        assert!(g.verdict.is_none());
        assert_eq!(scenarios(&g, "arm=a rc=0 verdict=WHATEVER\n").0, "a pass\n");
        let g = grammar("--scenario arm --verdict v --map ok=pass");
        assert!(g.rc.is_none());
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — each argument shape the arm cannot
    // parse is exit 2, naming the argument at fault
    #[test]
    fn each_unparseable_argument_vector_is_exit_two() {
        for (words, names) in [
            ("--verdict v --map a=pass run.log", "--scenario"),
            ("--scenario arm --verdict v run.log", "--map"),
            ("--scenario arm --map a=pass run.log", "--verdict"),
            ("--scenario arm --rc rc run.log", "--rc-map"),
            ("--scenario arm --rc-map 0=pass run.log", "--rc"),
            ("--scenario arm run.log", "neither"),
            ("--scenario arm --rc rc --rc-map 0=green run.log", "green"),
            ("--scenario arm --rc rc --rc-map 0 run.log", "'0'"),
            ("--scenario arm, --rc rc --rc-map 0=pass run.log", "empty key"),
            ("--scenario arm --rc rc --rc-map 0=pass", "<log>"),
            ("--scenario arm --rc rc --rc-map 0=pass --side x run.log", "--side"),
            ("--scenario arm --scenario b --rc rc --rc-map 0=pass run.log", "twice"),
            ("--scenario arm --rc rc --rc-map 0=pass a.log b.log", "b.log"),
            ("--scenario", "--scenario"),
        ] {
            let err = emit(&argv(words)).unwrap_err();
            assert_eq!(err.status(), 2, "{}", words);
            let first = err.message.lines().next().unwrap_or("");
            let names = if names == "neither" { "--verdict with --map" } else { names };
            assert!(first.contains(names), "{} -> {}", words, first);
        }
        assert_eq!(emit(&argv("--scenario arm --rc rc --rc-map 0=pass /nonexistent/run.log")).unwrap_err().status(), 2);
    }
}
