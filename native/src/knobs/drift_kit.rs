// spec: drift-kit/SPEC.md §Layout and configuration — drift-kit's static knob table and validator
use super::gate_sdk::{digits, is_positive as positive};
use super::{indexed, keyed, scalar, set_but_missing, Kit, Origin, Resolve, Row, Shape, Value, Values, ABSENCE_MEANT, WRITTEN};
use crate::emit::{item_limits, kpi_review};

fn input_scalar(resolve: Resolve, name: &str) -> Result<(String, Origin), String> {
    resolve(name).map(|(v, o)| (v.wire(), o))
}

fn under(resolve: Resolve, input: &str, base: &str) -> Result<Value, String> {
    input_scalar(resolve, input).map(|(d, _)| Value::Scalar(format!("{}/{}", d, base)))
}

// spec: drift-kit/SPEC.md §Layout and configuration — the registry at its default path when that file
// exists, else empty, the not-adopted answer; the roster's placeholder renders the path unprobed
fn kpis_file(resolve: Resolve) -> Result<Value, String> {
    let (gates, origin) = input_scalar(resolve, "GATE_SDK_GATES_DIR")?;
    let path = format!("{}/kpis.list", gates);
    if origin == Origin::Placeholder || std::path::Path::new(&path).is_file() {
        return Ok(Value::Scalar(path));
    }
    Ok(Value::Scalar(String::new()))
}

// spec: drift-kit/SPEC.md §Layout and configuration — one scalar, `<state-file> <evidence-file>`
fn trajectory_surfaces(resolve: Resolve) -> Result<Value, String> {
    let (w, _) = input_scalar(resolve, "GATE_SDK_WORKFLOW_DIR")?;
    Ok(Value::Scalar(format!("{0}/WORKFLOW-STATE.txt {0}/validate-evidence.txt", w)))
}

fn gates_file(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_GATES_DIR", "gates.list")
}

fn price_table(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_GATES_DIR", "price-table.tsv")
}

fn kpi_dirs(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_GATES_DIR").map(|(g, _)| Value::Indexed(vec![g]))
}

fn queue_file(resolve: Resolve) -> Result<Value, String> {
    resolve("GATE_SDK_QUEUE_FILE").map(|(v, _)| v)
}

fn knowledge_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "knowledge-friction.log")
}

fn kpi_decisions(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "kpi-decisions.txt")
}

fn state_file(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "WORKFLOW-STATE.txt")
}

fn timings_file(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_TMP_DIR", "gate-timings.txt")
}

fn tmp_dir(resolve: Resolve) -> Result<Value, String> {
    resolve("GATE_SDK_TMP_DIR").map(|(v, _)| v)
}

fn overhead_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "overhead-log.txt")
}

fn stage_economics_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "stage-economics-log.txt")
}

fn statistics_file(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "statistics.html")
}

fn manual_ops_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "manual-ops-log.txt")
}

fn compaction_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "compaction-log.txt")
}

fn task_economics_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "task-economics-log.txt")
}

fn manual_ops_task_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "manual-ops-task-log.txt")
}

fn item_breach_log(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "item-breaches.txt")
}

fn install_record(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "install-observations.log")
}

fn author_install_record(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "author-install-observations.log")
}

fn selection_record(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "agent-selection.log")
}

fn selection_answers_dir(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "DRIFT_KIT_METRIC_DIR", "agent-selection")
}

pub const KIT: Kit = Kit {
    root: "drift-kit",
    rows: &[
        Row::derived("DRIFT_KIT_KPIS_FILE", Shape::Scalar, kpis_file, &["GATE_SDK_GATES_DIR"]).reader_refuses(),
        Row::derived(
            "DRIFT_KIT_TRAJECTORY_SURFACES",
            Shape::Scalar,
            trajectory_surfaces,
            &["GATE_SDK_WORKFLOW_DIR"],
        )
        .words()
        .at_root()
        .silent(WRITTEN),
        Row::derived("DRIFT_KIT_GATES_FILE", Shape::Scalar, gates_file, &["GATE_SDK_GATES_DIR"]).at_root().input(),
        Row::indexed("DRIFT_KIT_STAGES", &["scope", "align", "build", "validate", "close"]),
        Row::derived("DRIFT_KIT_QUEUE_FILE", Shape::Scalar, queue_file, &["GATE_SDK_QUEUE_FILE"]).at_root().silent(ABSENCE_MEANT),
        Row::derived("DRIFT_KIT_KNOWLEDGE_LOG", Shape::Scalar, knowledge_log, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::indexed("DRIFT_KIT_CLAUSE_TARGETS", &[]).reader_refuses(),
        Row::derived("DRIFT_KIT_TIMINGS_FILE", Shape::Scalar, timings_file, &["GATE_SDK_TMP_DIR"]).at_root().silent(WRITTEN),
        Row::derived("DRIFT_KIT_TMP_DIR", Shape::Scalar, tmp_dir, &["GATE_SDK_TMP_DIR"]).at_root().silent(WRITTEN),
        Row::scalar("DRIFT_KIT_METRIC_DIR", ".metric").at_root().silent(WRITTEN),
        Row::scalar("DRIFT_KIT_DONE_SECTION", "Done"),
        Row::scalar("DRIFT_KIT_DEFERRED_SECTION", "Deferred"),
        Row::scalar("DRIFT_KIT_ICEBOX_SECTION", ""),
        Row::scalar("DRIFT_KIT_SESSIONS_DIR", "").silent(WRITTEN),
        Row::derived("DRIFT_KIT_OVERHEAD_LOG", Shape::Scalar, overhead_log, &["DRIFT_KIT_METRIC_DIR"]).at_root().silent(WRITTEN),
        Row::derived(
            "DRIFT_KIT_STAGE_ECONOMICS_LOG",
            Shape::Scalar,
            stage_economics_log,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::derived(
            "DRIFT_KIT_STATISTICS_FILE",
            Shape::Scalar,
            statistics_file,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::derived(
            "DRIFT_KIT_INSTALL_RECORD",
            Shape::Scalar,
            install_record,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::derived(
            "DRIFT_KIT_AUTHOR_INSTALL_RECORD",
            Shape::Scalar,
            author_install_record,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::keyed("DRIFT_KIT_SELECTION_AGENTS", &[]),
        Row::keyed("DRIFT_KIT_SELECTION_PROMPTS", &[]),
        Row::indexed("DRIFT_KIT_SELECTION_SUBJECT", &[]),
        Row::scalar("DRIFT_KIT_SELECTION_TIMEOUT", "300"),
        Row::derived(
            "DRIFT_KIT_SELECTION_RECORD",
            Shape::Scalar,
            selection_record,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::derived(
            "DRIFT_KIT_SELECTION_ANSWERS_DIR",
            Shape::Scalar,
            selection_answers_dir,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::derived("DRIFT_KIT_STATE_FILE", Shape::Scalar, state_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::scalar("DRIFT_KIT_SUPERVISION_LABEL", "supervision"),
        Row::scalar("DRIFT_KIT_FANOUT_SUFFIX", "+fanout"),
        Row::scalar("DRIFT_KIT_UNIT_STAGES", "build"),
        Row::derived("DRIFT_KIT_MANUAL_OPS_LOG", Shape::Scalar, manual_ops_log, &["DRIFT_KIT_METRIC_DIR"]).at_root().silent(WRITTEN),
        Row::indexed("DRIFT_KIT_MANUAL_OPS_IGNORE", &[]),
        Row::scalar("DRIFT_KIT_MANUAL_OPS_TOP", "10"),
        Row::derived(
            "DRIFT_KIT_COMPACTION_LOG",
            Shape::Scalar,
            compaction_log,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::indexed("DRIFT_KIT_FAILURE_BUCKETS", &["50000", "100000", "150000"]),
        Row::scalar("DRIFT_KIT_BOUNDARY_WINDOW", "50"),
        Row::indexed("DRIFT_KIT_TASK_KEY_CMD", &[]).command(),
        Row::indexed("DRIFT_KIT_TASK_USAGE_CMD", &[]).command(),
        Row::derived(
            "DRIFT_KIT_TASK_ECONOMICS_LOG",
            Shape::Scalar,
            task_economics_log,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::derived(
            "DRIFT_KIT_MANUAL_OPS_TASK_LOG",
            Shape::Scalar,
            manual_ops_task_log,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::keyed(item_limits::LIMITS, &[]),
        Row::keyed(item_limits::SEVERITIES, &[]),
        Row::indexed(item_limits::EVENTS_CMD, &[]).command(),
        Row::derived(
            item_limits::BREACH_LOG,
            Shape::Scalar,
            item_breach_log,
            &["DRIFT_KIT_METRIC_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::indexed(item_limits::BREACH_CMD, &[]).command(),
        Row::scalar(item_limits::BREACH_TIMEOUT, "30"),
        Row::derived("DRIFT_KIT_PRICE_TABLE", Shape::Scalar, price_table, &["GATE_SDK_GATES_DIR"]).at_root().input(),
        Row::scalar("DRIFT_KIT_PRICE_COVERAGE_DAYS", "7"),
        Row::scalar("DRIFT_KIT_CACHE_TTL_DAYS", "28"),
        Row::scalar("DRIFT_KIT_AGENT_DIR", ".claude/agents").input(),
        Row::indexed("DRIFT_KIT_PRICE_PAGE_CMD", &[]).command(),
        Row::scalar("DRIFT_KIT_PRICE_PAGE_SECTION", ""),
        Row::scalar("DRIFT_KIT_PRICE_PAGE_TIMEOUT", "10"),
        Row::indexed("DRIFT_KIT_PRICE_PARSE_CMD", &[]).command(),
        Row::derived("DRIFT_KIT_KPI_DIRS", Shape::Indexed, kpi_dirs, &["GATE_SDK_GATES_DIR"]).input(),
        Row::keyed("DRIFT_KIT_KPI_TARGETS", &[]),
        Row::derived("DRIFT_KIT_KPI_DECISIONS", Shape::Scalar, kpi_decisions, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::scalar(kpi_review::IDLE_LIMIT, ""),
    ],
    validate: Some(("drift config", validate)),
    open_family: true,
    families: &[],
    retired: &[],
    // spec: gate-sdk/SPEC.md §The knob file — DRIFT_KIT_ITERATION_START is a name the driver hands
    // through the environment (native/src/emit/drift_report.rs), taking this entry since `smoke/` is
    // withheld and is no definition site. DRIFT_KIT_SMOKE_CUSTOM owes none: smoke test data only.
    env_only: &["DRIFT_KIT_ITERATION_START"],
};

// spec: drift-kit/SPEC.md §Layout and configuration — the registry a consumer set to a path that is
// absent is adopted-but-broken; an empty value stays the not-adopted answer. The integer knobs
// refuse a value outside their stated shape.
fn validate(v: &Values) -> Vec<String> {
    let mut errs: Vec<String> = set_but_missing(v, "DRIFT_KIT_KPIS_FILE").into_iter().collect();
    for name in ["DRIFT_KIT_PRICE_COVERAGE_DAYS", "DRIFT_KIT_CACHE_TTL_DAYS"] {
        if let Some(s) = scalar(v, name).filter(|s| !digits(s)) {
            errs.push(format!("{} '{}' is not a non-negative integer", name, s));
        }
    }
    for name in [
        "DRIFT_KIT_PRICE_PAGE_TIMEOUT",
        item_limits::BREACH_TIMEOUT,
        "DRIFT_KIT_SELECTION_TIMEOUT",
        "DRIFT_KIT_MANUAL_OPS_TOP",
        "DRIFT_KIT_BOUNDARY_WINDOW",
    ] {
        if let Some(s) = scalar(v, name).filter(|s| !positive(s)) {
            errs.push(format!("{} '{}' is not a positive integer", name, s));
        }
    }
    if let Some(s) = scalar(v, kpi_review::IDLE_LIMIT).filter(|s| !s.is_empty() && !positive(s)) {
        errs.push(format!("{} '{}' is neither empty nor a positive integer", kpi_review::IDLE_LIMIT, s));
    }
    for (name, value) in keyed(v, "DRIFT_KIT_KPI_TARGETS").unwrap_or_default() {
        errs.extend(kpi_review::target(value).err().map(|e| format!("DRIFT_KIT_KPI_TARGETS[{}] {}", name, e)));
    }
    for (name, value) in keyed(v, item_limits::LIMITS).unwrap_or_default() {
        errs.extend(item_limits::limit(name, value).err().map(|e| format!("{}[{}] {}", item_limits::LIMITS, name, e)));
    }
    for (name, value) in keyed(v, item_limits::SEVERITIES).unwrap_or_default() {
        errs.extend(item_limits::weight(value).err().map(|e| format!("{}[{}] {}", item_limits::SEVERITIES, name, e)));
    }
    if let Some(b) = indexed(v, "DRIFT_KIT_FAILURE_BUCKETS") {
        errs.extend(buckets(b).err());
    }
    // spec: drift-kit/SPEC.md §Layout and configuration — every unit stage is a stage-or-role token,
    // and an empty set leaves no unit cost to divide the fixed cost by
    if let Some(s) = scalar(v, "DRIFT_KIT_UNIT_STAGES") {
        if s.split_whitespace().next().is_none() {
            errs.push("DRIFT_KIT_UNIT_STAGES is empty".to_string());
        }
        for w in s.split_whitespace().filter(|w| !crate::gates::audit_roster::word(w)) {
            errs.push(format!("DRIFT_KIT_UNIT_STAGES value '{}' is not a stage-or-role token [a-z][a-z0-9-]*", w));
        }
    }
    errs
}

// spec: drift-kit/SPEC.md §The failure census — the bucket boundaries, positive token counts in
// strictly ascending order; none is a census of one bucket
pub(crate) fn buckets(b: &[String]) -> Result<Vec<u64>, String> {
    let mut out: Vec<u64> = Vec::new();
    for s in b {
        let n = s.parse::<u64>().ok().filter(|n| *n > 0 && positive(s));
        match n {
            Some(n) if out.last().map_or(true, |l| n > *l) => out.push(n),
            Some(_) => return Err(format!("DRIFT_KIT_FAILURE_BUCKETS '{}' does not ascend", b.join(" "))),
            None => return Err(format!("DRIFT_KIT_FAILURE_BUCKETS value '{}' is not a positive integer", s)),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §The failure census — the boundaries ascend and each is a positive count
    #[test]
    fn the_failure_buckets_ascend_and_count_tokens() {
        let s = |w: &[&str]| buckets(&w.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert_eq!(s(&["50000", "100000"]), Ok(vec![50000, 100000]));
        assert_eq!(s(&[]), Ok(Vec::new()));
        for bad in [&["100", "50"][..], &["5", "5"], &["0"], &["-1"], &["1k"], &[""]] {
            assert!(s(bad).is_err(), "{:?}", bad);
        }
    }

    // spec: drift-kit/SPEC.md §The measure review — a binding off the grammar is refused at its key,
    // and the idle limit is empty or a positive count
    #[test]
    fn a_malformed_target_row_is_refused_at_its_key() {
        let run = |row: &str, limit: &str| {
            let mut v: Values = Values::new();
            v.insert("DRIFT_KIT_KPI_TARGETS", (Value::Keyed(vec![("kpi-x".to_string(), row.to_string())]), Origin::Tracked));
            v.insert("DRIFT_KIT_KPI_IDLE_LIMIT", (Value::Scalar(limit.to_string()), Origin::Tracked));
            validate(&v)
        };
        let good = "baseline=3 target=1 revert=5 every=2 from=a objective=fewer of them";
        for limit in ["", "3"] {
            assert_eq!(run(good, limit), Vec::<String>::new());
        }
        assert_eq!(run("baseline=3", ""), ["DRIFT_KIT_KPI_TARGETS[kpi-x] has no 'target='"]);
        for limit in ["0", "-1", "x"] {
            assert_eq!(run(good, limit).len(), 1, "{}", limit);
        }
    }

    // spec: drift-kit/SPEC.md §The item limits — a limit or a weight off its shape is refused at its key
    #[test]
    fn a_malformed_item_limit_or_weight_is_refused_at_its_key() {
        let run = |knob: &'static str, key: &str, value: &str| {
            let mut v: Values = Values::new();
            v.insert(knob, (Value::Keyed(vec![(key.to_string(), value.to_string())]), Origin::Tracked));
            validate(&v)
        };
        assert_eq!(run("DRIFT_KIT_ITEM_LIMITS", "cost", "12.5"), Vec::<String>::new());
        assert_eq!(run("DRIFT_KIT_ITEM_SEVERITIES", "minor", "0"), Vec::<String>::new());
        assert_eq!(run("DRIFT_KIT_ITEM_LIMITS", "rounds", "0"), ["DRIFT_KIT_ITEM_LIMITS[rounds] '0' is not a positive decimal"]);
        assert_eq!(run("DRIFT_KIT_ITEM_LIMITS", "tokens", "3"), ["DRIFT_KIT_ITEM_LIMITS[tokens] names no reading, which is cost or rounds"]);
        for (key, value) in [("cost:heavy", "20"), ("rounds:a:b", "off")] {
            assert_eq!(run("DRIFT_KIT_ITEM_LIMITS", key, value), Vec::<String>::new());
        }
        assert_eq!(run("DRIFT_KIT_ITEM_LIMITS", "cost", "off"), ["DRIFT_KIT_ITEM_LIMITS[cost] 'off' is not a positive decimal"]);
        assert_eq!(run("DRIFT_KIT_ITEM_LIMITS", "cost:", "3"), ["DRIFT_KIT_ITEM_LIMITS[cost:] names an empty class"]);
        assert_eq!(
            run("DRIFT_KIT_ITEM_LIMITS", "rounds: h", "3"),
            ["DRIFT_KIT_ITEM_LIMITS[rounds: h] names a class holding whitespace, which no item can carry"]
        );
        assert_eq!(
            run("DRIFT_KIT_ITEM_LIMITS", "cost:heavy", "0"),
            ["DRIFT_KIT_ITEM_LIMITS[cost:heavy] '0' is neither a positive decimal nor off"]
        );
        assert_eq!(run("DRIFT_KIT_ITEM_SEVERITIES", "minor", "-1"), ["DRIFT_KIT_ITEM_SEVERITIES[minor] '-1' is not a non-negative decimal"]);
    }

    // spec: drift-kit/SPEC.md §Layout and configuration — every unit stage a stage-or-role token, the
    // set never empty
    #[test]
    fn a_unit_stage_off_the_token_grammar_or_an_empty_set_is_refused() {
        let run = |s: &str| {
            let mut v: Values = Values::new();
            v.insert("DRIFT_KIT_UNIT_STAGES", (Value::Scalar(s.to_string()), Origin::Tracked));
            validate(&v).into_iter().filter(|e| e.contains("DRIFT_KIT_UNIT_STAGES")).count()
        };
        for good in ["build", "build polish-2"] {
            assert_eq!(run(good), 0, "{}", good);
        }
        for bad in ["", "  ", "Build", "build+fanout", "2build"] {
            assert_eq!(run(bad), 1, "{}", bad);
        }
    }
}
