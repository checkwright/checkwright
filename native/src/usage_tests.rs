// spec: delegation-kit/SPEC.md §Testing — the crate-side decision-table runner for usage-verdict
// and assertion runner for usage-trend, driven over the kit's committed fixtures on disk. These
// replace the two shell runners, and both subjects are now reached in process.
use crate::emit::usage_trend;
use crate::hook::verdict;
use crate::knobenv;
use std::path::{Path, PathBuf};
use std::process::Command;

// spec: gate-sdk/SPEC.md §The knob file — the namespace a static reader reads: a scalar from its own
// name in the environment, so this is the prefix the in-process subject's strip must aim at.
const KIT_PREFIX: &str = "DELEGATION_KIT_";

// spec: delegation-kit/SPEC.md §Testing — the kit's defaults as *literal expectations* rather than
// reads of its table, and the scalar ones only: the indexed command knob takes no environment
// value, so its empty default is the knob file's absent line.
const KIT_DEFAULTS: &[(&str, &str)] = &[
    ("DELEGATION_KIT_USAGE_FILE", ""),
    ("DELEGATION_KIT_CRED_FILE", ""),
    ("DELEGATION_KIT_ACCOUNT_CONFIG", ""),
    ("DELEGATION_KIT_PAUSE_PCT", "80"),
    ("DELEGATION_KIT_PAUSE_PCT_7D", "95"),
    ("DELEGATION_KIT_STALE_AGE", "600"),
    ("DELEGATION_KIT_LOGIN_WINDOW", "600"),
    ("DELEGATION_KIT_LOGIN_SETTLE", "90"),
    ("DELEGATION_KIT_REFRESH_MIN_AGE", "60"),
    ("DELEGATION_KIT_USAGE_HISTORY", ""),
    ("DELEGATION_KIT_FAN_WIDTH", "2"),
];

const REFRESH_CMD: &str = "DELEGATION_KIT_REFRESH_CMD";

// spec: delegation-kit/SPEC.md §Testing — the poison: a real value in the running process that
// breaks every under-threshold row, so a strip that stops covering the namespace fails the table
// loudly instead of passing it vacuously.
const POISON: (&str, &str) = ("DELEGATION_KIT_PAUSE_PCT", "0");

// spec: delegation-kit/SPEC.md §Testing — the in-process face of the environment strip: the whole
// `DELEGATION_KIT_*` namespace, derived from the process's own variables at run time and never a
// hardcoded list. Held so the surrounding process is left as it was.
fn strip_kit(knobs: &knobenv::KnobEnv) -> Vec<(String, String)> {
    let held: Vec<(String, String)> = std::env::vars()
        .filter(|(n, _)| n.starts_with(KIT_PREFIX))
        .collect();
    for (name, _) in &held {
        knobs.remove(name);
    }
    held
}

fn restore_kit(knobs: &knobenv::KnobEnv, held: &[(String, String)]) {
    for (name, _) in KIT_DEFAULTS {
        knobs.remove(name);
    }
    knobs.remove("GATE_SDK_GATES_DIR");
    for (name, value) in held {
        knobs.set(name, value);
    }
    crate::knobs::reset(knobs);
}

// spec: delegation-kit/SPEC.md §Testing — the per-case seed: the sandbox's knob file carries the
// case's command argv, the case's scalars go first and a default fills only what is unset, which is
// what keeps a surviving poison load-bearing.
fn seed_kit(knobs: &knobenv::KnobEnv, sandbox: &Path, extra: &[(&str, String)]) {
    knobs.set("GATE_SDK_GATES_DIR", &text(sandbox));
    let mut file = String::new();
    for (name, value) in extra {
        if *name == REFRESH_CMD {
            for word in value.split(' ') {
                file.push_str(&format!("{}[] = {}\n", REFRESH_CMD, word));
            }
        } else {
            knobs.set(name, value);
        }
    }
    std::fs::write(sandbox.join("delegation-config.knobs"), file).expect("the knob file must be writable");
    for (name, value) in KIT_DEFAULTS {
        if std::env::var_os(name).is_none() {
            knobs.set(name, value);
        }
    }
    crate::knobs::reset(knobs);
}

fn kit(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel)
}

fn text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

// spec: delegation-kit/SPEC.md §Testing — a throwaway sandbox per case set, so no consumer config
// sits on the subject's lookup path
fn sandbox(tag: &str) -> crate::scratch::Scratch {
    let dir = crate::scratch::temp(format!("checkwright-{}.{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the throwaway sandbox must be creatable");
    dir
}

struct Ran {
    out: String,
    code: i32,
}

// spec: delegation-kit/SPEC.md §Testing — `grep -c ''`'s count, under which a final unterminated
// line still counts; a line iterator's count is silently one short of it
fn counted_lines(body: &str) -> usize {
    body.split_inclusive('\n').count()
}

// spec: delegation-kit/SPEC.md §Testing — the credentials mtime is the whole login-window input,
// and it stays a spawn of the same floor program: `File::set_modified` stabilised in Rust 1.75 and
// `Cargo.toml` pins `rust-version = "1.71"`, so the API is out of reach at the declared floor.
fn set_mtime(path: &Path, epoch: i64) {
    let status = Command::new("touch")
        .arg("-d")
        .arg(format!("@{}", epoch))
        .arg(path)
        .status()
        .expect("touch must be spawnable");
    assert!(
        status.success(),
        "touch could not set the credentials mtime on {}",
        path.display()
    );
}

fn now_epoch() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock must be at or after the epoch")
        .as_secs() as i64
}

struct Verdict<'a> {
    sandbox: crate::scratch::Scratch,
    usage: PathBuf,
    cred: PathBuf,
    account_config: PathBuf,
    hist: PathBuf,
    now: i64,
    knobs: &'a knobenv::KnobEnv,
}

impl Verdict<'_> {
    // spec: delegation-kit/SPEC.md §Testing — every snapshot timestamp is relative to one reading
    // of the clock: a per-case read introduces cross-case skew at the at-or-over boundary rows.
    // spec: delegation-kit/SPEC.md §Testing — the pct column's two tokens: `empty` writes the
    // five-hour pair present and empty, `absent` omits it
    fn write_snapshot(&self, pct: &str, age_off: i64, reset_off: i64, weekly: Option<(&str, i64)>) {
        let short = match pct {
            "empty" => "five_hour_used_pct=\nfive_hour_resets_at=\n".to_string(),
            "absent" => String::new(),
            _ => format!("five_hour_used_pct={}\nfive_hour_resets_at={}\n", pct, self.now + reset_off),
        };
        let mut body = format!("{}updated_at={}\n", short, self.now - age_off);
        if let Some((pct_7d, reset7d_off)) = weekly {
            body.push_str(&format!(
                "seven_day_used_pct={}\nseven_day_resets_at={}\n",
                pct_7d,
                self.now + reset7d_off
            ));
        }
        std::fs::write(&self.usage, body).expect("the snapshot must be writable");
    }

    fn stamp_account(&self, account: &str) {
        let body = std::fs::read_to_string(&self.usage).expect("the snapshot must be readable");
        std::fs::write(&self.usage, format!("{}account={}\n", body, account))
            .expect("the snapshot must be writable");
    }

    // spec: delegation-kit/SPEC.md §Testing — the live identity is a fixture account config the
    // sandbox owns, never the host's own, which the knob's empty default would derive.
    fn set_live(&self, live: Option<&str>) {
        let _ = std::fs::remove_file(&self.account_config);
        if let Some(uuid) = live {
            std::fs::write(
                &self.account_config,
                format!("{{\"oauthAccount\":{{\"accountUuid\":\"{}\"}}}}\n", uuid),
            )
            .expect("the account config must be writable");
        }
    }

    fn set_credentials(&self, age: Option<i64>) {
        let _ = std::fs::remove_file(&self.cred);
        if let Some(seconds) = age {
            std::fs::write(&self.cred, "").expect("the credentials file must be writable");
            set_mtime(&self.cred, self.now - seconds);
        }
    }

    fn history(&self) -> String {
        std::fs::read_to_string(&self.hist).unwrap_or_default()
    }

    // spec: delegation-kit/SPEC.md §Testing — the subject is reached **in process**: one call to
    // the same `verdict(args) -> (String, i32)` the budget guard makes, under a poison re-armed
    // before every case so the strip is proved at each one rather than once for the run.
    fn run(&self, extra: &[(&str, String)]) -> Ran {
        self.knobs.set(POISON.0, POISON.1);
        strip_kit(self.knobs);
        let mut seeded: Vec<(&str, String)> = vec![("DELEGATION_KIT_ACCOUNT_CONFIG", text(&self.account_config))];
        seeded.extend(extra.iter().cloned());
        seed_kit(self.knobs, &self.sandbox, &seeded);
        let (out, code) = verdict::verdict(&[text(&self.usage), text(&self.cred)]);
        Ran { out, code }
    }

    fn run_logged(&self) -> Ran {
        self.run(&[("DELEGATION_KIT_USAGE_HISTORY", text(&self.hist))])
    }
}

// spec: delegation-kit/SPEC.md §Testing — the roll witnesses need a pre-seeded history tail the
// table's columns cannot express, so they are asserted beside it over one fixed shape
fn roll_case(v: &Verdict, desc: &str, tail: &str, want_code: i32, want_verdict: &str) {
    v.write_snapshot("3", 0, 18000, None);
    v.set_credentials(Some(60));
    let _ = std::fs::remove_file(&v.hist);
    if !tail.is_empty() {
        std::fs::write(&v.hist, format!("{}\n", tail)).expect("the history tail must be writable");
    }
    let ran = v.run_logged();
    assert_eq!(
        ran.code, want_code,
        "[{}]: want exit {}, got {} -- {}",
        desc, want_code, ran.code, ran.out
    );
    assert!(
        ran.out.contains(&format!("-> {}", want_verdict)),
        "[{}]: output missing '-> {}': {}",
        desc,
        want_verdict,
        ran.out
    );
}

// spec: delegation-kit/SPEC.md §Testing — the decision table is the kit's own reviewable test data,
// read from disk rather than transcribed into Rust literals, and the beside-the-table assertions
// ride the same sandbox, the same strip and the same single clock reading.
#[test]
fn the_kits_verdict_decision_table_holds() {
    // spec: delegation-kit/SPEC.md §Testing — the subject now shares this process's environment
    // with the test, which makes `knobenv`'s serializing guard more load-bearing rather than less.
    let knobs = knobenv::lock();
    let held = strip_kit(&knobs);

    let dir = sandbox("usage-tests");
    let v = Verdict {
        usage: dir.join("usage.txt"),
        cred: dir.join(".credentials.json"),
        account_config: dir.join("account.json"),
        hist: dir.join("history.log"),
        sandbox: dir,
        now: now_epoch(),
        knobs: &knobs,
    };

    let table = kit("delegation-kit/usage-tests/cases.tsv");
    let body = std::fs::read_to_string(&table).expect("the kit's decision table must be read");
    let mut ran = 0usize;
    for line in body.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols.len(), 13, "malformed case row: {}", line);
        let (verdict, want, pct) = (cols[0], cols[1], cols[2]);
        let (pct_7d, account, live) = (cols[6], cols[8], cols[9]);
        let (append, axis, desc) = (cols[10], cols[11], cols[12]);
        let num = |c: &str| c.parse::<i64>().unwrap_or_else(|_| panic!("case [{}]: {}", desc, line));
        let weekly = if pct_7d == "-" {
            None
        } else {
            Some((pct_7d, num(cols[7])))
        };
        v.write_snapshot(pct, num(cols[3]), num(cols[4]), weekly);
        if account != "-" {
            v.stamp_account(account);
        }
        v.set_live(if live == "-" { None } else { Some(live) });
        v.set_credentials(if cols[5] == "-" { None } else { Some(num(cols[5])) });
        let _ = std::fs::remove_file(&v.hist);

        let got = v.run_logged();
        ran += 1;
        assert_eq!(
            got.code,
            num(want) as i32,
            "[{}]: want exit {}, got {} -- {}",
            desc,
            want,
            got.code,
            got.out
        );
        assert!(
            got.out.contains(&format!("-> {}", verdict)),
            "[{}]: output missing verdict '-> {}': {}",
            desc,
            verdict,
            got.out
        );
        // spec: delegation-kit/SPEC.md §Testing — the trailing space discriminates the default
        // width from a two-digit one
        assert!(
            got.out.contains("width=2 "),
            "[{}]: verdict line dropped the fan-width field: {}",
            desc,
            got.out
        );
        let switched = account != "-" && live != "-" && account != live;
        assert_eq!(
            got.out.contains("account switch"),
            switched && verdict == "STALE",
            "[{}]: the account-switch STALE fired off its arm: {}",
            desc,
            got.out
        );
        match axis {
            "5h" => assert!(
                got.out.contains("5h window"),
                "[{}]: PAUSE did not name the 5h axis: {}",
                desc,
                got.out
            ),
            "7d" => assert!(
                got.out.contains("7-day window"),
                "[{}]: PAUSE did not name the 7-day axis: {}",
                desc,
                got.out
            ),
            _ => {}
        }

        let log = v.history();
        assert_eq!(
            counted_lines(&log),
            num(append) as usize,
            "[{}]: appended sample count",
            desc
        );
        if append == "1" {
            assert_eq!(
                log.contains("pct_7d="),
                pct_7d != "-",
                "[{}]: the sample line's pct_7d does not track the snapshot's: {}",
                desc,
                log
            );
            assert_eq!(
                log.contains(" pct=") && log.contains(" resets_at="),
                pct != "empty",
                "[{}]: the sample line's five-hour pair does not track the snapshot's: {}",
                desc,
                log
            );
        }
    }
    // spec: delegation-kit/SPEC.md §Testing — the anti-vacuity guard the shell runner spelled as
    // its exit-2 `ran == 0` refusal
    assert!(ran > 0, "no cases parsed from {}", table.display());
    v.set_live(None);

    // spec: delegation-kit/SPEC.md §usage-verdict — the width field tracks the fan-width knob
    // rather than a literal
    v.write_snapshot("40", 0, 3600, None);
    v.set_credentials(None);
    let widened = v.run(&[("DELEGATION_KIT_FAN_WIDTH", "7".to_string())]);
    assert!(
        widened.out.contains("width=7 "),
        "the width field did not track DELEGATION_KIT_FAN_WIDTH: {}",
        widened.out
    );

    // spec: delegation-kit/SPEC.md §usage-verdict — demand-driven refresh, each arm proved through
    // a stub command because a real poll would need the network
    let stub = v.sandbox.join("refresh-stub.sh");
    let stamp = v.sandbox.join("refresh-ran");
    let refresh = |path: &Path| ("DELEGATION_KIT_REFRESH_CMD", format!("bash {}", text(path)));

    std::fs::write(
        &stub,
        format!(
            "#!/usr/bin/env bash\ntouch \"{}\"\n{{\n    printf 'five_hour_used_pct=95\\n'\n    printf 'five_hour_resets_at={}\\n'\n    printf 'updated_at={}\\n'\n}} > \"{}.tmp\" && mv \"{}.tmp\" \"{}\"\n",
            text(&stamp),
            v.now + 3600,
            v.now,
            text(&v.usage),
            text(&v.usage),
            text(&v.usage)
        ),
    )
    .expect("the refresh stub must be writable");
    v.write_snapshot("40", 1200, 3600, None);
    v.set_credentials(None);
    let _ = std::fs::remove_file(&stamp);
    let armed = v.run(&[refresh(&stub)]);
    assert!(
        stamp.exists(),
        "[refresh-armed-stale]: a stale snapshot did not invoke DELEGATION_KIT_REFRESH_CMD: {}",
        armed.out
    );
    assert!(
        armed.out.contains("used=95%"),
        "[refresh-armed-stale]: the verdict read the cached pct, not the refreshed one: {}",
        armed.out
    );

    std::fs::write(
        &stub,
        "#!/usr/bin/env bash\necho \"usage-poller: fetch failed\" >&2\nexit 1\n",
    )
    .expect("the refresh stub must be writable");
    v.write_snapshot("40", 1200, 3600, None);
    v.set_credentials(None);
    let before = std::fs::read_to_string(&v.usage).expect("the seeded snapshot must be readable");
    let soft = v.run(&[refresh(&stub)]);
    assert_eq!(
        std::fs::read_to_string(&v.usage).unwrap_or_default(),
        before,
        "[refresh-fail-soft]: a failed refresh mutated the snapshot"
    );
    assert_eq!(
        soft.code, 2,
        "[refresh-fail-soft]: want the cached snapshot judged STALE, got exit {} -- {}",
        soft.code, soft.out
    );
    assert!(
        soft.out.contains("-> STALE"),
        "[refresh-fail-soft]: want the cached snapshot judged STALE: {}",
        soft.out
    );
    // spec: delegation-kit/SPEC.md §usage-verdict — callers relay the verdict line verbatim, so
    // this conjunct is negative and rides the merged stream
    assert!(
        !soft.out.contains("fetch failed"),
        "[refresh-fail-soft]: a refresh diagnostic leaked into the verdict output: {}",
        soft.out
    );

    std::fs::write(
        &stub,
        format!("#!/usr/bin/env bash\ntouch \"{}\"\n", text(&stamp)),
    )
    .expect("the refresh stub must be writable");
    v.write_snapshot("40", 0, 3600, None);
    v.set_credentials(None);
    let _ = std::fs::remove_file(&stamp);
    let fresh = v.run(&[refresh(&stub)]);
    assert!(
        !stamp.exists(),
        "[refresh-skip-fresh]: a snapshot under REFRESH_MIN_AGE (default 60s) still invoked the \
         refresh — the render path would hammer the source: {}",
        fresh.out
    );

    // spec: delegation-kit/SPEC.md §usage-verdict — a snapshot naming another account than the
    // live one is re-polled whatever its age, and one still naming it after a failed poll is the
    // account-switch STALE
    std::fs::write(
        &stub,
        format!(
            "#!/usr/bin/env bash\ntouch \"{}\"\n{{\n    printf 'five_hour_used_pct=33\\n'\n    printf 'five_hour_resets_at={}\\n'\n    printf 'updated_at={}\\n'\n    printf 'account=acctB\\n'\n}} > \"{}.tmp\" && mv \"{}.tmp\" \"{}\"\n",
            text(&stamp),
            v.now + 3600,
            v.now,
            text(&v.usage),
            text(&v.usage),
            text(&v.usage)
        ),
    )
    .expect("the refresh stub must be writable");
    v.write_snapshot("40", 0, 3600, None);
    v.stamp_account("acctA");
    v.set_live(Some("acctB"));
    v.set_credentials(None);
    let _ = std::fs::remove_file(&stamp);
    let swapped = v.run(&[refresh(&stub)]);
    assert!(
        stamp.exists(),
        "[refresh-account-switch]: a fresh snapshot naming another account did not invoke the refresh: {}",
        swapped.out
    );
    assert!(
        swapped.code == 0 && swapped.out.contains("used=33%"),
        "[refresh-account-switch]: the verdict did not read the re-polled live account's pct: {}",
        swapped.out
    );

    std::fs::write(
        &stub,
        "#!/usr/bin/env bash\necho \"usage-poller: fetch failed\" >&2\nexit 1\n",
    )
    .expect("the refresh stub must be writable");
    v.write_snapshot("40", 0, 3600, None);
    v.stamp_account("acctA");
    let unswapped = v.run(&[refresh(&stub)]);
    assert!(
        unswapped.code == 2 && unswapped.out.contains("account switch"),
        "[refresh-account-switch-fail-soft]: a failed re-poll must leave the account-switch STALE: {}",
        unswapped.out
    );
    v.set_live(None);

    let crossed = v.now - 3600;
    roll_case(
        &v,
        "roll-witnesses-disarm-reroute",
        &format!(
            "updated_at={} pct=86.0 resets_at={} verdict=PAUSE login_at=0",
            v.now - 7200,
            crossed
        ),
        0,
        "OK",
    );
    roll_case(
        &v,
        "roll-witness-boundary-unmoved",
        &format!(
            "updated_at={} pct=86.0 resets_at={} verdict=PAUSE login_at=0",
            v.now - 60,
            v.now + 18000
        ),
        2,
        "STALE",
    );
    roll_case(
        &v,
        "roll-witness-uncrossed-boundary",
        &format!(
            "updated_at={} pct=86.0 resets_at={} verdict=PAUSE login_at=0",
            v.now - 60,
            v.now + 900
        ),
        2,
        "STALE",
    );
    roll_case(
        &v,
        "roll-witness-malformed-tail",
        &format!(
            "updated_at={} pct=86.0 resets_at=notanepoch verdict=PAUSE login_at=0",
            v.now - 7200
        ),
        2,
        "STALE",
    );
    roll_case(&v, "roll-witness-absent-history", "", 2, "STALE");

    // spec: delegation-kit/SPEC.md §usage-verdict — the witness reads the previous sample, never
    // the one this run appends, so a first-ever sample cannot disarm its own reroute
    let _ = std::fs::remove_file(&v.hist);
    roll_case(&v, "roll-witness-not-self-witnessing", "", 2, "STALE");
    assert_eq!(
        counted_lines(&v.history()),
        1,
        "[roll-witness-not-self-witnessing]: the run did not leave exactly its own sample behind"
    );

    // spec: delegation-kit/SPEC.md §Testing — the negative control the re-pointed strip owes: with
    // the strip skipped, the re-armed poison survives, the default-if-unset seed leaves it, and an
    // under-threshold reading PAUSEs rather than passing.
    v.write_snapshot("40", 0, 3600, None);
    v.set_credentials(None);
    knobs.set(POISON.0, POISON.1);
    seed_kit(&knobs, &v.sandbox, &[]);
    let unstripped = verdict::verdict(&[text(&v.usage), text(&v.cred)]);
    assert_eq!(
        unstripped.1, 1,
        "[poison negative control]: an unstripped poison must PAUSE an under-threshold reading, \
         or the strip is proving nothing: {}",
        unstripped.0
    );

    let _ = std::fs::remove_dir_all(&v.sandbox);
    restore_kit(&knobs, &held);
}

// spec: delegation-kit/SPEC.md §Testing — the trend needles are exact golden strings; loosening one
// into a pattern weakens the assertion it ports
const TREND_NEEDLES: &[(&str, &str)] = &[
    ("per-account grouping: acctA heads its own block", "account acctA"),
    ("per-account grouping: acctB heads its own block", "account acctB"),
    (
        "spike-then-correction excluded from the rate, not averaged; the ends are the segment's own",
        "reset@20000 tier=pro: 10.0%->40.0% over 3.00h, +15.00%/h",
    ),
    ("spike-then-correction: the pair is flagged suspect", "2 suspect"),
    (
        "weekly reunion across the switch-back: one acctA week spanning",
        "[7d] reset@600000 tier=pro: 30.0%->70.0%",
    ),
    (
        "weekly reunion: every acctA sample in one segment",
        "7 sample(s)",
    ),
    ("token delta on the weekly report", "tokens: +1200 in / +410 out"),
    ("weekly headroom on the report", "weekly headroom:"),
    (
        "PAUSE onset annotated where the pause first landed",
        "first PAUSE onset at epoch 33600",
    ),
    (
        "combine: acctA's newest weekly segment and its headroom",
        "  account acctA: weekly 70.0%, headroom 25.0% to the 95% ceiling",
    ),
    (
        "combine: acctB's newest weekly segment is its later login's",
        "  account acctB: weekly 15.0%, headroom 80.0% to the 95% ceiling",
    ),
    ("combine: the rotation's count line", "accounts: 2, at or over the weekly ceiling: 0"),
];

// spec: delegation-kit/SPEC.md §Testing — the segment counts are anchored on the reporter's own
// two-space indentation, which is load-bearing
const TREND_SEGMENTS: &[(&str, &str, usize)] = &[
    ("5h segments: acctA's reset-boundary windows and acctB's login split", "  [5h]", 5),
    ("7d segments: acctA's reunited week and acctB's login split", "  [7d]", 3),
];

// spec: delegation-kit/SPEC.md §Testing — the static history fixture stays on disk: its epochs are
// safe because the reporter measures within-segment deltas, never against *now*.
#[test]
fn the_kits_trend_fixture_reports_its_segments() {
    // spec: delegation-kit/SPEC.md §Testing — the in-process face of the strip: the ambient kit
    // namespace is held aside and reseeded from the kit defaults, so the reporter reads the empty
    // history knob and the unset-knob arm below still fires.
    let knobs = knobenv::lock();
    let held = strip_kit(&knobs);
    let history = kit("delegation-kit/usage-tests/trend-history.log");
    let dir = sandbox("trend-tests");
    seed_kit(&knobs, &dir, &[]);

    let report = usage_trend::emit(&[text(&history)]).expect("the fixture must report");
    for (label, needle) in TREND_NEEDLES {
        assert!(
            report.contains(needle),
            "[{}]: output missing '{}'",
            label,
            needle
        );
    }
    for (label, prefix, want) in TREND_SEGMENTS {
        let got = report.lines().filter(|l| l.starts_with(prefix)).count();
        assert_eq!(got, *want, "[{}]: segment lines under '{}'", label, prefix);
    }

    // spec: delegation-kit/SPEC.md §Trend reporter — a log with one account prints no combine block
    let single = dir.join("one-account.log");
    let one: String = std::fs::read_to_string(&history)
        .expect("the fixture history must be readable")
        .lines()
        .filter(|l| !l.contains("account=acctB"))
        .map(|l| format!("{}\n", l))
        .collect();
    std::fs::write(&single, one).expect("the one-account log must be writable");
    let alone = usage_trend::emit(&[text(&single)]).expect("the one-account log must report");
    assert!(
        alone.contains("account acctA") && !alone.contains("accounts:"),
        "[combine absent]: a one-account log printed the combine block: {}",
        alone
    );

    // spec: delegation-kit/SPEC.md §Trend reporter — a weekly segment ending in a downward
    // correction reports its own last reading on the segment line, the headroom and the combine
    // block, while the rate leaves both suspects out
    let corrected = dir.join("ends-in-correction.log");
    std::fs::write(
        &corrected,
        "updated_at=1000 pct=5 resets_at=20000 login_at=500 account=acctC tier=pro pct_7d=10 resets_7d=600000\n\
         updated_at=4600 pct=6 resets_at=20000 login_at=500 account=acctC tier=pro pct_7d=100 resets_7d=600000\n\
         updated_at=8200 pct=7 resets_at=20000 login_at=500 account=acctC tier=pro pct_7d=96 resets_7d=600000\n\
         updated_at=1000 pct=5 resets_at=20000 login_at=700 account=acctD tier=pro pct_7d=20 resets_7d=700000\n",
    )
    .expect("the correction log must be writable");
    let ends = usage_trend::emit(&[text(&corrected)]).expect("the correction log must report");
    for needle in [
        "[7d] reset@600000 tier=pro: 10.0%->96.0% over 2.00h, n/a (one trusted reading), 3 sample(s), 2 suspect",
        "weekly headroom: -1.0% to the 95% ceiling",
        "  account acctC: weekly 96.0%, headroom -1.0% to the 95% ceiling",
        "accounts: 2, at or over the weekly ceiling: 1",
    ] {
        assert!(
            ends.contains(needle),
            "[ends in a correction]: output missing '{}': {}",
            needle,
            ends
        );
    }

    // spec: delegation-kit/SPEC.md §Trend reporter — the two fail-closed arms, preserved as the
    // arm's own `Err` into `Arm::Emit`'s exit, 2 for the unset knob and 3 for the unreadable history,
    // rather than as the shell idiom that read a status
    let unset = usage_trend::emit(&[]).expect_err("[unset knob]: want a refusal");
    assert!(
        unset.contains("no history to report"),
        "[unset knob]: {}",
        unset
    );
    let missing = usage_trend::emit(&[text(&dir.join("nope.log"))])
        .expect_err("[missing history]: want a refusal");
    assert!(
        missing.contains("cannot read history"),
        "[missing history]: {}",
        missing
    );

    // spec: delegation-kit/SPEC.md §Trend reporter — a readable history with no parseable sample
    // stays exit 0: an empty log is a reading, and collapsing it into the misuse code would be the
    // reading-versus-non-reading harm the bin/-tool contract records.
    let empty = dir.join("comments-only.log");
    std::fs::write(&empty, "# no key=value pair here\n\n").expect("the empty log must be writable");
    let read = usage_trend::emit(&[text(&empty)]).expect("an unparseable log is still a reading");
    assert!(
        read.contains("no parseable samples") && read.contains("(0 segments)"),
        "[zero segments]: {}",
        read
    );

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — the `--` escape this port added, reaching a
    // dash-led copy of the fixture history.
    let escape = dir.join("--dashed.log");
    std::fs::copy(&history, &escape).expect("the dash-led fixture must be copyable");
    let escaped = usage_trend::emit(&["--".to_string(), text(&escape)])
        .expect("[-- escape]: a dash-led path must be reachable");
    assert!(
        escaped.contains("axis-record(s)"),
        "[-- escape]: {}",
        escaped
    );

    let _ = std::fs::remove_dir_all(&dir);
    restore_kit(&knobs, &held);
}
