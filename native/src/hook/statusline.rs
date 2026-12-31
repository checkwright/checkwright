// spec: delegation-kit/SPEC.md §The statusline arm — the harness's `statusLine` integration
// point: it writes the snapshot `usage-verdict` reads and renders one ANSI-coloured line on stdout.
// The harness ignores the exit status, so this member has none to speak.
use crate::emit::kpi;
use crate::hook::{self, usage};
use crate::hook::usage::Snapshot;
use crate::walk;
use serde_json::Value;

// spec: delegation-kit/SPEC.md §The statusline arm — the arm's declared reads. NOT
// `DELEGATION_KIT_USAGE_HISTORY`: the shipped producer calls `usage-verdict` nowhere, so the knob
// has no reader here and a declared one would be a field with no named reader
// spec: delegation-kit/SPEC.md §The statusline arm — the four `QUEUE_KIT_*` names are the
// counter rendering's, read in process, and declaring them here IS what shows those reads to
// the knob-file derivation
pub const KNOBS: &[&str] = &[
    "DELEGATION_KIT_USAGE_FILE",
    "DELEGATION_KIT_CRED_FILE",
    "DELEGATION_KIT_ACCOUNT_CONFIG",
    "QUEUE_KIT_QUEUE_FILE",
    "QUEUE_KIT_ACTIVE_SECTIONS",
    "QUEUE_KIT_DEFERRED_SECTION",
    "QUEUE_KIT_ICEBOX_SECTION",
    "DELEGATION_KIT_STATUSLINE_INBOXES",
];

// spec: delegation-kit/SPEC.md §The statusline arm — the gauge's geometry and its three
// thresholds, the one place either is spelled
const GAUGE_WIDTH: usize = 10;
const BG_HOT: u16 = 124;
const BG_WARM: u16 = 136;
const BG_COOL: u16 = 28;
const BG_EMPTY: u16 = 238;

// spec: gate-sdk/SPEC.md §The harness-integration arm — the harness discards this arm's status,
// so a surplus argument drops rather than refuses; this pure helper names what was dropped,
// `None` for an empty argv, for the one stderr reader, a hand run.
fn dropped_argv_line(args: &[String]) -> Option<String> {
    if args.is_empty() {
        return None;
    }
    Some(format!("ignored argument(s): {}", args.join(" ")))
}

pub fn run(args: &[String]) -> i32 {
    if let Some(line) = dropped_argv_line(args) {
        eprintln!("statusline: {}", line);
    }
    let payload = hook::read_payload();
    // spec: gate-sdk/SPEC.md §The harness-integration arm — the project's configuration in another
    // repository; one that cannot be read leaves the snapshot and the project's sections out
    let held = hook::enter_project(matches!(hook::tree_here(), Ok(Some(_)))).is_ok();
    record(payload.as_ref(), &usage::paths().ok().filter(|_| held).unwrap_or_default());

    let at = |path: &[&str]| hook::field(payload.as_ref(), path);
    let five = at(&["rate_limits", "five_hour", "used_percentage"]);
    let five_resets = at(&["rate_limits", "five_hour", "resets_at"]);
    let seven = at(&["rate_limits", "seven_day", "used_percentage"]);
    let seven_resets = at(&["rate_limits", "seven_day", "resets_at"]);

    let model = slug(&at(&["model", "display_name"]));
    let effort = at(&["effort", "level"]);
    let ctx = at(&["context_window", "used_percentage"]);

    let mut bar = format!(
        "[{}{}]·ctx {}",
        if model.is_empty() { "?" } else { &model },
        if effort.is_empty() {
            String::new()
        } else {
            format!("-{}", effort)
        },
        gauge(&ctx)
    );
    bar.push_str(&format!("·5h {}", gauge(&five)));
    if !five_resets.is_empty() {
        bar.push_str(&format!(" {}", remaining(&five_resets)));
    }
    if !seven.is_empty() {
        bar.push_str(&format!("·7d {}", gauge(&seven)));
        if !seven_resets.is_empty() {
            bar.push_str(&format!(" {}", remaining(&seven_resets)));
        }
    }
    let (iteration, stage, counts, inboxes) = if held { project() } else { Default::default() };
    if !iteration.is_empty() {
        bar.push_str(&format!(
            "·⟳ {}{}",
            iteration,
            if stage.is_empty() {
                String::new()
            } else {
                format!("@{}", stage)
            }
        ));
    }
    let group = counters(&counts);
    if !group.is_empty() {
        bar.push_str(&format!("·{}", group));
    }
    let inbox_group = inbox_counters(&inboxes);
    if !inbox_group.is_empty() {
        bar.push_str(&format!("·{}", inbox_group));
    }
    println!("{}", bar);
    0
}

// spec: delegation-kit/SPEC.md §The usage.txt contract — no rate-limit window, or a half or
// malformed pair, writes nothing, so the last good reading survives and still ages into STALE;
// `true` only for a completed write
fn record(payload: Option<&Value>, paths: &usage::Paths) -> bool {
    let at = |path: &[&str]| hook::field(payload, path);
    let pair = |name: &str| usage::window(&at(&["rate_limits", name, "used_percentage"]), &at(&["rate_limits", name, "resets_at"]));
    let (Ok(five), Ok(seven)) = (pair("five_hour"), pair("seven_day")) else {
        return false;
    };
    if five.is_none() && seven.is_none() {
        return false;
    }
    let [(five_pct, five_resets), (seven_pct, seven_resets)] = [five.unwrap_or_default(), seven.unwrap_or_default()];
    Snapshot {
        five_hour_used_pct: five_pct,
        five_hour_resets_at: five_resets,
        seven_day_used_pct: seven_pct,
        seven_day_resets_at: seven_resets,
        account: usage::json_field(&paths.account_config, &["oauthAccount", "accountUuid"]),
        tier: usage::json_field(&paths.cred_file, &["claudeAiOauth", "subscriptionType"]),
    }
    .write(&paths.usage_file)
}

// spec: delegation-kit/SPEC.md §The statusline arm — the model's first word, lowercased, with
// every non-alphanumeric character dropped: a name the harness may spell any way becomes a token
// narrow enough for a status bar.
fn slug(display_name: &str) -> String {
    display_name
        .split(' ')
        .next()
        .unwrap_or("")
        .to_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

// spec: delegation-kit/SPEC.md §The statusline arm — the gauge escapes are self-contained by
// that section's own rule and stay so: no asset leaves the binary. The reading is truncated to its
// integer part and clamped, so a source spelling a percentage any way still renders in ten cells.
fn gauge(reading: &str) -> String {
    let pct: usize = reading
        .split('.')
        .next()
        .unwrap_or("")
        .parse()
        .unwrap_or(0)
        .min(100);
    let filled = pct * GAUGE_WIDTH / 100;
    let bg = if pct >= 80 {
        BG_HOT
    } else if pct >= 50 {
        BG_WARM
    } else {
        BG_COOL
    };
    let label = format!("{}%", pct);
    let left = (GAUGE_WIDTH - label.len()) / 2;
    let cells: Vec<char> = format!(
        "{}{}{}",
        " ".repeat(left),
        label,
        " ".repeat(GAUGE_WIDTH - label.len() - left)
    )
    .chars()
    .collect();
    let mut out = "\u{1b}[1;38;5;231m".to_string();
    for (i, c) in cells.iter().enumerate() {
        let cell_bg = if i < filled { bg } else { BG_EMPTY };
        out.push_str(&format!("\u{1b}[48;5;{}m{}", cell_bg, c));
    }
    out.push_str("\u{1b}[0m");
    out
}

// spec: delegation-kit/SPEC.md §The statusline arm — the time left on an axis, coarsened to
// two units: a window that has already reset renders nothing rather than a negative span.
fn remaining(resets_at: &str) -> String {
    if resets_at.is_empty() || resets_at == "null" {
        return String::new();
    }
    let Ok(at) = resets_at.parse::<i64>() else {
        return String::new();
    };
    let left = at - kpi::now_epoch();
    if left <= 0 {
        return String::new();
    }
    let (days, hours, minutes) = (left / 86_400, (left % 86_400) / 3_600, (left % 3_600) / 60);
    if days > 0 {
        format!("{}d{}h", days, hours)
    } else {
        format!("{}h{}m", hours, minutes)
    }
}

// spec: delegation-kit/SPEC.md §The statusline arm — the section vocabulary is the counter
// tool's, never this member's: each label is the initial of a name the tool returned, widened to
// two characters for every counter as soon as two returned names share one.
fn counters(tsv: &str) -> String {
    let rows: Vec<(&str, &str)> = tsv
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(name, _)| !name.is_empty())
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let collides = rows.iter().enumerate().any(|(i, (a, _))| {
        rows[i + 1..]
            .iter()
            .any(|(b, _)| a.chars().next() == b.chars().next())
    });
    let width = if collides { 2 } else { 1 };
    rows.iter()
        .map(|(name, n)| format!("{}{}", name.chars().take(width).collect::<String>(), n))
        .collect::<Vec<_>>()
        .join(" ")
}

// spec: delegation-kit/SPEC.md §The statusline arm — the inbox counters: one `<label><n>` token per
// configured file holding a bullet; a zero, absent or unreadable file renders nothing.
fn inbox_counters(counts: &[(String, usize)]) -> String {
    counts
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(label, n)| format!("{}{}", label, n))
        .collect::<Vec<_>>()
        .join(" ")
}

fn bullet_count(text: &str) -> usize {
    text.lines().filter(|l| l.starts_with("- ")).count()
}

// spec: delegation-kit/SPEC.md §The statusline arm — the trio at their literal tracked paths, the
// inboxes at their configured ones: an unresolvable root leaves all empty and the render drops
// their sections rather than printing a partial parse.
fn project() -> (String, String, String, Vec<(String, usize)>) {
    let empty = (String::new(), String::new(), String::new(), Vec::new());
    // spec: delegation-kit/SPEC.md §The statusline arm — a designated configuration root is the
    // project the bar reports, ahead of the working directory's top
    let root = match walk::config_root() {
        Ok(Some(root)) => Ok(root),
        Ok(None) => walk::cwd().and_then(|d| walk::toplevel_in(&d)),
        Err(e) => Err(e),
    };
    let Ok(root) = root else {
        return empty;
    };
    let read = |rel: &str| std::fs::read_to_string(format!("{}/{}", root, rel));
    let iteration = read("TASK-QUEUE.md")
        .ok()
        .and_then(|t| {
            t.lines()
                .find(|l| l.starts_with("## Iteration:"))
                .map(str::to_string)
        })
        .map(|l| {
            let name = l.trim_start_matches("## Iteration:").trim_start();
            match name.split_once("[stage:") {
                Some((before, _)) => before.trim_end().to_string(),
                None => name.to_string(),
            }
        })
        .unwrap_or_default();
    let stage = read(".workflow/WORKFLOW-STATE.txt")
        .ok()
        .map(|t| last_stamp_stage(&t))
        .unwrap_or_default();
    // spec: delegation-kit/SPEC.md §The statusline arm — the counter rendering, called in
    // process. `Err` maps to an empty counter group, so an unresolvable queue file and a
    // malformed queue config drop the whole group and change nothing else about the bar.
    let counts = crate::queue::knob_scalar("QUEUE_KIT_QUEUE_FILE")
        .ok()
        .and_then(|file| crate::emit::queue_counts::emit(&[hook::at_project(&file)]).ok())
        .unwrap_or_default();
    let inboxes = walk::knob_array("DELEGATION_KIT_STATUSLINE_INBOXES")
        .unwrap_or_default()
        .iter()
        .filter_map(|e| e.split_once('='))
        .map(|(label, path)| {
            let n = read(path).map(|t| bullet_count(&t)).unwrap_or(0);
            (label.to_string(), n)
        })
        .collect();
    (iteration, stage, counts, inboxes)
}

// spec: lifecycle-kit/SPEC.md §The stamp protocol — the cursor is the LAST stamp's stage, read as
// field 2 of the last non-empty line after the `---` separator; a file with no data line leaves it
// empty and the render drops the `@stage` suffix.
fn last_stamp_stage(text: &str) -> String {
    let mut past_separator = false;
    let mut stage = String::new();
    for line in text.lines() {
        if line.trim() == "---" {
            past_separator = true;
            continue;
        }
        if !past_separator || line.split_whitespace().next().is_none() {
            continue;
        }
        if let Some(field) = line.split_whitespace().nth(1) {
            stage = field.to_string();
        }
    }
    stage
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: delegation-kit/SPEC.md §The statusline arm — the gauge is ten cells wide whatever
    // the reading, clamps out of range, and carries its own escapes with no asset outside the
    // binary
    #[test]
    fn the_gauge_is_ten_cells_whatever_the_reading() {
        for reading in ["0", "49.9", "50", "79", "80", "100", "9999", "", "null"] {
            let g = gauge(reading);
            assert_eq!(
                g.matches("\u{1b}[48;5;").count(),
                GAUGE_WIDTH,
                "reading {} did not render ten cells",
                reading
            );
            assert!(g.ends_with("\u{1b}[0m"));
        }
        assert!(gauge("91").contains(&format!("\u{1b}[48;5;{}m", BG_HOT)));
        assert!(gauge("60").contains(&format!("\u{1b}[48;5;{}m", BG_WARM)));
        assert!(gauge("10").contains(&format!("\u{1b}[48;5;{}m", BG_COOL)));
        assert!(gauge("0").contains(&format!("\u{1b}[48;5;{}m", BG_EMPTY)));
    }

    // spec: delegation-kit/SPEC.md §The statusline arm — the label widens to two characters
    // only when two returned names share an initial, so a colliding pair stays readable
    #[test]
    fn a_colliding_initial_widens_every_label() {
        assert_eq!(counters("New Features\t1\nIcebox\t55"), "N1 I55");
        assert_eq!(
            counters("New Features\t1\nTechnical Debt\t0\nDeferred\t281\nIcebox\t55"),
            "N1 T0 D281 I55"
        );
        assert_eq!(counters("Deferred\t2\nDone\t3"), "De2 Do3");
        assert_eq!(counters(""), "");
        assert_eq!(counters("no tab here\n"), "");
    }

    // spec: delegation-kit/SPEC.md §The statusline arm — a zero count renders nothing, and only a
    // line opening `- ` counts
    #[test]
    fn an_inbox_counts_its_bullets_and_a_zero_renders_nothing() {
        assert_eq!(bullet_count("# contract: x\n- 2026-01-01 — a\n  - nested\n- 2026-01-02 — b\n"), 2);
        assert_eq!(
            inbox_counters(&[("C".to_string(), 2), ("G".to_string(), 0), ("X".to_string(), 1)]),
            "C2 X1"
        );
        assert_eq!(inbox_counters(&[("C".to_string(), 0)]), "");
        assert_eq!(inbox_counters(&[]), "");
    }

    // spec: lifecycle-kit/SPEC.md §The stamp protocol — the cursor is the last stamp's stage, and a
    // file with no data line after the separator leaves it empty rather than half-parsed
    #[test]
    fn the_stage_is_the_last_stamps_second_field() {
        let text = "header\n---\n\niter scope aaa 2026-01-01 h1\niter build bbb 2026-01-02 h2\n";
        assert_eq!(last_stamp_stage(text), "build");
        assert_eq!(last_stamp_stage("header only\n"), "");
        assert_eq!(last_stamp_stage("header\n---\n"), "");
    }

    // spec: delegation-kit/SPEC.md §The statusline arm — the model name becomes one narrow
    // token: its first word, lowercased, with every non-alphanumeric character dropped
    #[test]
    fn the_model_name_narrows_to_one_token() {
        assert_eq!(slug("Opus 5 (1M context)"), "opus");
        assert_eq!(slug("claude-3.5"), "claude35");
        assert_eq!(slug(""), "");
    }

    // spec: delegation-kit/SPEC.md §The usage.txt contract — a render carrying a window rewrites
    // the snapshot, a weekly-only one with the five-hour pair empty; none, a half or malformed pair
    // or no payload leaves the last good snapshot byte-identical, `updated_at` included
    #[test]
    fn a_render_without_rate_limits_keeps_the_last_snapshot() {
        let dir = crate::scratch::temp(format!("checkwright-statusline.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the scratch config home must be creatable");
        let file = |name: &str| walk::child(&dir, name).display().to_string();
        let paths = usage::Paths {
            usage_file: file("usage.txt"),
            cred_file: file("absent-credentials.json"),
            account_config: file("absent-account.json"),
        };
        let read = || std::fs::read_to_string(&paths.usage_file).expect("the snapshot must exist");

        let weekly_only = serde_json::json!({
            "rate_limits": {"seven_day": {"used_percentage": 91, "resets_at": 1756656000}}
        });
        assert!(record(Some(&weekly_only), &paths));
        let good = read();
        assert!(good.starts_with("five_hour_used_pct=\nfive_hour_resets_at=\nupdated_at="));
        assert!(good.contains("\nseven_day_used_pct=91\nseven_day_resets_at=1756656000\n"));

        for bare in [
            serde_json::json!({"model": {"display_name": "Opus"}}),
            serde_json::json!({"rate_limits": null}),
            serde_json::json!({"rate_limits": {}}),
            serde_json::json!({"rate_limits": {
                "five_hour": {"used_percentage": 12.5, "resets_at": 1756600000},
                "seven_day": {"used_percentage": 91}
            }}),
            serde_json::json!({"rate_limits": {
                "five_hour": {"used_percentage": 12.5, "resets_at": 1756600000},
                "seven_day": {"used_percentage": 91, "resets_at": null}
            }}),
            serde_json::json!({"rate_limits": {
                "five_hour": {"used_percentage": 12.5, "resets_at": 1756600000},
                "seven_day": {"resets_at": 1756656000}
            }}),
            serde_json::json!({"rate_limits": {
                "five_hour": {"used_percentage": 12.5, "resets_at": 1756600000},
                "seven_day": {"used_percentage": "1..2", "resets_at": 1756656000}
            }}),
            serde_json::json!({"rate_limits": {
                "five_hour": {"used_percentage": 12.5, "resets_at": 1756600000},
                "seven_day": {"used_percentage": 91, "resets_at": {}}
            }}),
            serde_json::json!({"rate_limits": {
                "five_hour": {"used_percentage": 12.5},
                "seven_day": {"used_percentage": 91, "resets_at": 1756656000}
            }}),
        ] {
            assert!(!record(Some(&bare), &paths), "{} must not write", bare);
            assert_eq!(read(), good, "{} rewrote the last good snapshot", bare);
        }
        assert!(!record(None, &paths));
        assert_eq!(read(), good);

        let both = serde_json::json!({
            "rate_limits": {"five_hour": {"used_percentage": 12.5, "resets_at": 1756600000}}
        });
        assert!(record(Some(&both), &paths));
        assert!(read().starts_with("five_hour_used_pct=12.5\nfive_hour_resets_at=1756600000\n"));
        assert!(!read().contains("seven_day"), "an absent weekly window must not be carried over");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §The harness-integration arm — an empty argv names nothing, and a surplus one,
    // `--help` included, is named on the one line `run` writes to stderr
    #[test]
    fn dropped_argv_is_named_only_when_nonempty() {
        assert_eq!(dropped_argv_line(&[]), None);
        assert_eq!(
            dropped_argv_line(&["--bogus".to_string(), "--help".to_string()]),
            Some("ignored argument(s): --bogus --help".to_string())
        );
    }
}
