// spec: drift-kit/SPEC.md §The report skeleton — the collator: it owns the frame, every
// measurement lives in a member. Advisory by construction, so the arm's exit is always 0 and a
// member that fails yields a visible row rather than a missing one.
use super::kpi::{self, Ctx};
use crate::exit::Fault;
use crate::{proc, programs, substrate};
use crate::stages;
use crate::walk;
use std::path::Path;

// spec: drift-kit/SPEC.md §The KPI plugin contract — the declared reads: `DRIFT_KIT_*` is the
// **prefix family**, the kit's family read rather than a transcribed roster, so a consumer knob file's
// own scalar resolves and reaches a plugin unchanged.
pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_*",
    "GATE_SDK_GATES_DIR",
    "GATE_SDK_KIT_DIRS",
    "GATE_SDK_POWERSHELL",
    "GUARD_KIT_LOG",
    "GUARD_KIT_SETTINGS",
    "GUARD_KIT_SETTINGS_LOCAL",
    // spec: drift-kit/SPEC.md §Bundled KPIs — what `kpi-always-loaded` reads in process, which a
    // spawned child used to resolve for itself; `CONTEXT_KIT_GROWTH_PATHS` is deliberately absent,
    // the row reading the bare mode only.
    "CONTEXT_KIT_SURFACES",
    "CONTEXT_KIT_HOOK_CMD",
    "CONTEXT_KIT_BASELINE_FILE",
    // spec: drift-kit/SPEC.md §Bundled KPIs — what `kpi-deprecated-surface` reads in process: the
    // marker roster, and the comment surface's own reads through canon-kit's shared function
    "CANON_KIT_DEPRECATION_MARKERS",
    "CANON_KIT_DEPRECATION_SURFACE",
    "CANON_KIT_COMMENT_SURFACE",
    "CANON_KIT_COMMENT_ACTIONS",
    "CANON_KIT_SCAN_KIT_ROOTS",
    "GATE_SDK_PRUNE_DIRS",
    "GATE_SDK_PRUNE_EXTRA_DIRS",
    crate::walk::PRUNE_PATHS_KNOB,
    "GATE_SDK_WORKFLOW_DIR",
];

const HEADER: &str = "=== Drift KPIs (advisory — trend, not level) ===";
const LEAD_BANNER: &str = "--- Lead (weighted high — act before drift compounds) ---";
const LAG_BANNER: &str = "--- Lag (weighted low — undercounts by construction) ---";
const FOOTER: &str = "Read trend across sessions; lag KPIs lower-bound only.";

// spec: drift-kit/SPEC.md §The KPI plugin contract — every scalar the family read resolves, keyed by
// the suffix the prefix leaves
fn family() -> Result<Vec<(String, String)>, String> {
    Ok(crate::knobs::family("DRIFT_KIT_")?
        .into_iter()
        .filter_map(|(n, v)| n.strip_prefix("DRIFT_KIT_").map(|s| (s.to_string(), v)))
        .collect())
}

fn scalar(fam: &[(String, String)], suffix: &str) -> String {
    walk::knob_in_family(fam, suffix).unwrap_or_default()
}

// spec: drift-kit/SPEC.md §The report skeleton — the iteration-start commit, derived **before** the
// member loop so the same value reaches every member and the header, off drift-kit's own
// state-file knob and never off the iteration's name.
fn iteration_start(fam: &[(String, String)]) -> String {
    stages::iteration_start(&scalar(fam, "STATE_FILE"))
}


// spec: drift-kit/SPEC.md §The extensibility contract — the three tiers, consumer-first: the
// adopter's dirs and each kit's `kpis/` answer with a path to start or to read, the built-ins with
// a compiled member.
enum Resolved {
    Plugin(String),
    PowerShell(String),
    Series { path: String, name: String },
    Builtin(kpi::Member),
}

type Form = fn(String, &str) -> Resolved;

// spec: drift-kit/SPEC.md §The extensibility contract — the in-dir order, first file wins
const FORMS: &[(&str, Form)] = &[
    ("sh", |p, _| Resolved::Plugin(p)),
    ("ps1", |p, _| Resolved::PowerShell(p)),
    ("series", |path, name| Resolved::Series { path, name: name.to_string() }),
];

fn hit(base: &str, name: &str) -> Option<(String, Form)> {
    FORMS.iter().find_map(|(ext, form)| {
        let p = format!("{}/{}.{}", base, name, ext);
        Path::new(&p).is_file().then_some((p, *form))
    })
}

// spec: gate-sdk/SPEC.md §enforcement-map — the file a registry name resolves to in one dir, the
// map's attribution read of the same order
pub fn member_file(base: &str, name: &str) -> Option<String> {
    hit(base, name).map(|(p, _)| p)
}

fn in_dir(base: &str, name: &str) -> Option<Resolved> {
    hit(base, name).map(|(p, form)| form(p, name))
}

fn resolve(name: &str, kpi_dirs: &[String], kit_roots: &[String]) -> Option<Resolved> {
    kpi_dirs
        .iter()
        .find_map(|d| in_dir(d, name))
        .or_else(|| kit_roots.iter().find_map(|k| in_dir(&format!("{}/kpis", k), name)))
        .or_else(|| kpi::lookup(name).map(Resolved::Builtin))
}

// spec: drift-kit/SPEC.md §The KPI plugin contract — the exported environment a consumer plugin
// reads: every scalar the family read resolves, plus the two driver handoffs, which are
// recomputed every run and are not consumer knobs.
fn child_env(fam: &[(String, String)], ctx: &Ctx) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = fam
        .iter()
        .map(|(suffix, value)| (format!("DRIFT_KIT_{}", suffix), value.clone()))
        .collect();
    env.push((
        "DRIFT_KIT_KIT_ROOTS".to_string(),
        ctx.kit_roots.join("\n"),
    ));
    env.push((
        "DRIFT_KIT_ITERATION_START".to_string(),
        ctx.iteration_start.clone(),
    ));
    env
}

fn members(kpis_file: &str) -> Vec<String> {
    std::fs::read(kpis_file)
        .map(|b| {
            String::from_utf8_lossy(&b)
                .lines()
                .filter(|l| {
                    let s = l.trim_start_matches([' ', '\t']);
                    !(s.is_empty() || s.starts_with('#'))
                })
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

// spec: drift-kit/SPEC.md §The extensibility contract — the row a PowerShell plugin reads while the
// host knob is empty, naming the knob that arms it
fn host_off() -> String {
    format!("n/a (PowerShell plugin, {} is empty)", substrate::KNOB)
}

// spec: drift-kit/SPEC.md §The report skeleton — degrade discipline: a member that exits non-zero
// or prints nothing is the fail-visible row, because a silently vanishing KPI is itself drift. The
// `Err` is the host-off row, reached with no spawn.
fn invoke(r: &Resolved, ctx: &Ctx, trend: bool, env: &[(String, String)], host: &str) -> Result<Option<String>, String> {
    let mut args: Vec<String> = Vec::new();
    let plugin = match r {
        Resolved::Builtin(f) => return Ok(f(ctx, trend)),
        Resolved::Series { path, name } => return Ok(kpi::series::run(path, name, trend)),
        Resolved::Plugin(p) => programs::Program::consumer("DRIFT_KIT_KPIS_FILE", p.as_str()),
        Resolved::PowerShell(p) => {
            if host.is_empty() {
                return Err(host_off());
            }
            args = substrate::host_args(p);
            match substrate::resolve_host("GATE_SDK_POWERSHELL", host, "a PowerShell host") {
                Ok(program) => program,
                Err(_) => return Ok(None),
            }
        }
    };
    if trend {
        args.push("--trend".to_string());
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    Ok(proc::run_with_env(&plugin, &args, env)
        .ok()
        .and_then(|c| c.stdout().map(|o| String::from_utf8_lossy(o).into_owned())))
}

fn render_rows(rows: &[(String, String)]) -> String {
    let mut out = String::new();
    for (label, value) in rows {
        out.push_str(&format!("  {:<22}  {}\n", label, value));
    }
    out
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let trend = args.iter().any(|a| a == "--trend");
    let fam = family().map_err(Fault::refused)?;
    let kit_roots = walk::kit_roots_abs().map_err(Fault::refused)?;

    let ctx = Ctx {
        iteration_start: iteration_start(&fam),
        queue_file: scalar(&fam, "QUEUE_FILE"),
        knowledge_log: scalar(&fam, "KNOWLEDGE_LOG"),
        timings_file: scalar(&fam, "TIMINGS_FILE"),
        overhead_log: scalar(&fam, "OVERHEAD_LOG"),
        price_table: scalar(&fam, "PRICE_TABLE"),
        gates_dir: walk::knob_scalar("GATE_SDK_GATES_DIR").map_err(Fault::refused)?,
        guard_log: walk::knob_scalar("GUARD_KIT_LOG").map_err(Fault::refused)?,
        settings: walk::knob_scalar("GUARD_KIT_SETTINGS").map_err(Fault::refused)?,
        settings_local: walk::knob_scalar("GUARD_KIT_SETTINGS_LOCAL").map_err(Fault::refused)?,
        done_section: scalar(&fam, "DONE_SECTION"),
        deferred_section: scalar(&fam, "DEFERRED_SECTION"),
        icebox_section: scalar(&fam, "ICEBOX_SECTION"),
        stage_economics_log: scalar(&fam, "STAGE_ECONOMICS_LOG"),
        state_file: scalar(&fam, "STATE_FILE"),
        stages: walk::knob_array("DRIFT_KIT_STAGES").unwrap_or_default(),
        kit_roots,
    };

    let env = child_env(&fam, &ctx);
    let kpi_dirs = walk::knob_array("DRIFT_KIT_KPI_DIRS").unwrap_or_default();
    let registry = members(&scalar(&fam, "KPIS_FILE"));
    let host = walk::knob_scalar(substrate::KNOB).map_err(Fault::refused)?;

    if trend {
        let mut frags: Vec<String> = Vec::new();
        for name in &registry {
            let r = match resolve(name, &kpi_dirs, &ctx.kit_roots) {
                Some(r) => r,
                None => continue,
            };
            let frag = invoke(&r, &ctx, true, &env, &host).ok().flatten().unwrap_or_default();
            let frag = frag.lines().next().unwrap_or("");
            if !frag.is_empty() {
                frags.push(frag.to_string());
            }
        }
        if frags.is_empty() {
            return Ok(String::new());
        }
        return Ok(format!("drift: {}\n", frags.join(" · ")));
    }

    let mut lead: Vec<(String, String)> = Vec::new();
    let mut lag: Vec<(String, String)> = Vec::new();
    for name in &registry {
        let r = match resolve(name, &kpi_dirs, &ctx.kit_roots) {
            Some(r) => r,
            None => {
                lead.push((
                    name.clone(),
                    "n/a (unresolved — not in any KPI dir)".to_string(),
                ));
                continue;
            }
        };
        let out = match invoke(&r, &ctx, false, &env, &host) {
            Ok(out) => out.unwrap_or_default(),
            Err(row) => {
                lead.push((name.clone(), row));
                continue;
            }
        };
        let out = out.trim_end_matches('\n');
        if out.is_empty() {
            lead.push((name.clone(), "n/a (plugin failed)".to_string()));
            continue;
        }
        for row in out.lines() {
            let mut f = row.splitn(3, '\t');
            let section = f.next().unwrap_or("");
            if section.is_empty() {
                continue;
            }
            let label = f.next().unwrap_or("").to_string();
            let value = f.next().unwrap_or("").to_string();
            if section == "lag" {
                lag.push((label, value));
            } else {
                lead.push((label, value));
            }
        }
    }

    let mut out = String::from(HEADER);
    if !ctx.iteration_start.is_empty() {
        out.push_str(&format!("  [iteration start {}]", ctx.iteration_start));
    }
    out.push_str("\n\n");
    out.push_str(LEAD_BANNER);
    out.push('\n');
    out.push_str(&if lead.is_empty() {
        "  (none registered)\n".to_string()
    } else {
        render_rows(&lead)
    });
    out.push('\n');
    out.push_str(LAG_BANNER);
    out.push('\n');
    out.push_str(&if lag.is_empty() {
        "  (none registered)\n".to_string()
    } else {
        render_rows(&lag)
    });
    out.push('\n');
    out.push_str(FOOTER);
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §The extensibility contract — the consumer tier resolves before the
    // built-in one, which is the shadowing promise; a name nothing answers resolves to nothing
    #[test]
    fn a_consumer_plugin_shadows_the_built_in_of_the_same_name() {
        let dir = std::env::temp_dir().join(format!("cw-kpi-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        let shadow = crate::walk::child(&dir, "kpi-task-split.sh");
        std::fs::write(&shadow, "#!/bin/sh\n").expect("cannot write the fixture plugin");
        let dirs = vec![dir.display().to_string()];

        match resolve("kpi-task-split", &dirs, &[]) {
            Some(Resolved::Plugin(p)) => assert_eq!(p, shadow.display().to_string()),
            _ => panic!("the consumer dir did not shadow the built-in"),
        }
        assert!(
            matches!(resolve("kpi-task-split", &[], &[]), Some(Resolved::Builtin(_))),
            "the built-in tier did not answer once no file did"
        );
        assert!(resolve("kpi-nobody-ships-this", &dirs, &[]).is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    fn fixture(case: &str, files: &[&str]) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("cw-kpi-{}-{}", case, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        for f in files {
            let p = crate::walk::child(&dir, f);
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent).expect("cannot make the fixture subdir");
            }
            std::fs::write(&p, "").expect("cannot write the fixture plugin");
        }
        dir
    }

    fn found(r: Option<Resolved>) -> String {
        match r {
            Some(Resolved::Plugin(p)) => format!("sh {}", p),
            Some(Resolved::PowerShell(p)) => format!("ps1 {}", p),
            Some(Resolved::Series { path, name }) => format!("series {} as {}", path, name),
            Some(Resolved::Builtin(_)) => "builtin".to_string(),
            None => "none".to_string(),
        }
    }

    // spec: drift-kit/SPEC.md §The extensibility contract — a `.ps1` answers a tier where no `.sh`
    // sits beside it, the `.sh` wins beside one, tier 2 resolves one too, and a tier-1 `.ps1`
    // shadows the built-in
    #[test]
    fn a_powershell_plugin_resolves_in_both_file_tiers_behind_a_sibling_sh() {
        let dir = fixture("ps1", &["one/kpi-a.ps1", "two/kpi-b.sh", "two/kpi-b.ps1", "kit/kpis/kpi-c.ps1", "one/kpi-task-split.ps1"]);
        let d = dir.display().to_string();
        let dirs = vec![format!("{}/one", d), format!("{}/two", d)];
        let kits = vec![format!("{}/kit", d)];
        let got = [
            found(resolve("kpi-a", &dirs, &kits)),
            found(resolve("kpi-b", &dirs, &kits)),
            found(resolve("kpi-c", &dirs, &kits)),
            found(resolve("kpi-task-split", &dirs, &kits)),
        ];
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(
            got,
            [
                format!("ps1 {}/one/kpi-a.ps1", d),
                format!("sh {}/two/kpi-b.sh", d),
                format!("ps1 {}/kit/kpis/kpi-c.ps1", d),
                format!("ps1 {}/one/kpi-task-split.ps1", d),
            ]
        );
    }

    // spec: drift-kit/SPEC.md §The extensibility contract — a `.series` answers both file tiers and
    // shadows the built-in, and loses its dir to a sibling `.sh` or `.ps1`
    #[test]
    fn a_series_resolves_in_both_file_tiers_behind_a_sibling_plugin() {
        let dir = fixture(
            "series",
            &["one/kpi-a.series", "one/kpi-b.ps1", "one/kpi-b.series", "one/kpi-c.sh", "one/kpi-c.series", "kit/kpis/kpi-d.series", "one/kpi-task-split.series"],
        );
        let d = dir.display().to_string();
        let dirs = vec![format!("{}/one", d)];
        let kits = vec![format!("{}/kit", d)];
        let got: Vec<String> = ["kpi-a", "kpi-b", "kpi-c", "kpi-d", "kpi-task-split"]
            .iter()
            .map(|n| found(resolve(n, &dirs, &kits)))
            .collect();
        let file = member_file(&format!("{}/one", d), "kpi-b");
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(
            got,
            [
                format!("series {}/one/kpi-a.series as kpi-a", d),
                format!("ps1 {}/one/kpi-b.ps1", d),
                format!("sh {}/one/kpi-c.sh", d),
                format!("series {}/kit/kpis/kpi-d.series as kpi-d", d),
                format!("series {}/one/kpi-task-split.series as kpi-task-split", d),
            ]
        );
        assert_eq!(file, Some(format!("{}/one/kpi-b.ps1", d)));
    }

    // spec: drift-kit/SPEC.md §The external series form — read, never spawned, in either mode; an
    // unreadable file is the fail-visible read
    #[test]
    fn a_series_is_read_in_both_modes_and_an_unreadable_one_fails_visible() {
        let dir = fixture("seriesread", &[]);
        let path = crate::walk::child(&dir, "kpi-v.series");
        std::fs::write(&path, "label: v\nsection: lag\nsource: tool\ntrend: v\n2026-01-01\t7\n").expect("cannot write the series");
        let r = Resolved::Series { path: path.display().to_string(), name: "kpi-v".to_string() };
        let full = invoke(&r, &ctx_for_test(), false, &[], "").expect("a series needs no host");
        let trend = invoke(&r, &ctx_for_test(), true, &[], "").expect("a series needs no host");
        std::fs::remove_dir_all(&dir).ok();
        assert!(full.unwrap_or_default().starts_with("lag\tv\t7 (external: tool, as of 2026-01-01, "));
        assert_eq!(trend.as_deref(), Some("v 7\n"));
        let gone = Resolved::Series { path: "/no/such/kpi-v.series".to_string(), name: "kpi-v".to_string() };
        assert_eq!(invoke(&gone, &ctx_for_test(), false, &[], ""), Ok(None));
    }

    // spec: drift-kit/SPEC.md §The extensibility contract — an empty host knob is the host-off row
    // in either mode, reached with no spawn
    #[test]
    fn a_powershell_plugin_with_no_host_reads_the_host_off_row() {
        let ctx = ctx_for_test();
        let r = Resolved::PowerShell("/no/such/kpi-x.ps1".to_string());
        let want = "n/a (PowerShell plugin, GATE_SDK_POWERSHELL is empty)".to_string();
        assert_eq!(invoke(&r, &ctx, false, &[], ""), Err(want.clone()));
        assert_eq!(invoke(&r, &ctx, true, &[], ""), Err(want));
    }

    // spec: drift-kit/SPEC.md §The extensibility contract — a native-Windows host starts no `.sh`,
    // so there a `.sh` plugin's row is its fail-visible read
    #[cfg(windows)]
    #[test]
    fn a_sh_plugin_on_windows_is_the_fail_visible_read() {
        let dir = fixture("winsh", &[]);
        let plugin = crate::walk::child(&dir, "kpi-winsh.sh");
        std::fs::write(&plugin, "#!/bin/sh\nprintf 'lead\\tran\\tyes\\n'\n").expect("cannot write the plugin");
        let r = Resolved::Plugin(plugin.display().to_string());
        let got = invoke(&r, &ctx_for_test(), false, &[], "");
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(got, Ok(None));
    }

    // spec: drift-kit/SPEC.md §The extensibility contract — Windows PowerShell is on every Windows
    // host, so a Windows build binds that arm; `pwsh` runs wherever it resolves
    fn hosts() -> Vec<&'static str> {
        let mut out: Vec<&'static str> = Vec::new();
        if cfg!(windows) || proc::which("powershell").is_some() {
            out.push("powershell");
        }
        if proc::which("pwsh").is_some() {
            out.push("pwsh");
        }
        out
    }

    // spec: drift-kit/SPEC.md §The KPI plugin contract — the live case: a `.ps1` plugin answers both
    // modes under each resolving host and reads the exported environment
    #[test]
    fn a_powershell_plugin_answers_both_modes_under_each_resolving_host() {
        let dir = fixture("live", &[]);
        let plugin = crate::walk::child(&dir, "kpi-live.ps1");
        std::fs::write(
            &plugin,
            "if ($args.Count -eq 1 -and $args[0] -eq '--trend') { Write-Output ('live ' + $env:DRIFT_KIT_QUEUE_FILE); exit 0 }\n\
             Write-Output (\"lead`tlive row`t\" + $env:DRIFT_KIT_QUEUE_FILE)\n",
        )
        .expect("cannot write the live plugin");
        let r = Resolved::PowerShell(plugin.display().to_string());
        let ctx = ctx_for_test();
        let env = child_env(&[("QUEUE_FILE".to_string(), "seen-queue.md".to_string())], &ctx);
        let mut got: Vec<String> = Vec::new();
        let lines = |o: Result<Option<String>, String>| o.map(|s| s.map(|s| s.lines().collect::<Vec<_>>().join("\n")));
        for host in hosts() {
            let full = lines(invoke(&r, &ctx, false, &env, host));
            let trend = lines(invoke(&r, &ctx, true, &env, host));
            got.push(format!("{}: {:?} {:?}", host, full, trend));
            assert_eq!(full, Ok(Some("lead\tlive row\tseen-queue.md".to_string())), "{}", host);
            assert_eq!(trend, Ok(Some("live seen-queue.md".to_string())), "{}", host);
        }
        std::fs::remove_dir_all(&dir).ok();
        eprintln!("live hosts: {:?}", got);
    }

    // spec: drift-kit/SPEC.md §The KPI plugin contract — the exported environment: every family
    // scalar plus the two handoffs
    #[test]
    fn the_child_environment_carries_the_family_and_both_handoffs() {
        let fam = vec![
            ("QUEUE_FILE".to_string(), "TASK-QUEUE.md".to_string()),
            ("SESSIONS_DIR".to_string(), "/tmp/sessions".to_string()),
            ("SMOKE_CUSTOM".to_string(), "reached".to_string()),
        ];
        let ctx = ctx_for_test();
        let env = child_env(&fam, &ctx);
        let has = |k: &str| env.iter().any(|(n, _)| n == k);
        assert!(has("DRIFT_KIT_QUEUE_FILE") && has("DRIFT_KIT_SESSIONS_DIR") && has("DRIFT_KIT_SMOKE_CUSTOM"));
        assert!(has("DRIFT_KIT_KIT_ROOTS") && has("DRIFT_KIT_ITERATION_START"));
    }

    // spec: drift-kit/SPEC.md §The report skeleton — the value reaching `Ctx` is the first stamp's
    // head read through `DRIFT_KIT_STATE_FILE`, whatever the queue header names, and an unset or
    // absent state file hands every member the empty string
    #[test]
    fn the_iteration_start_reaching_ctx_is_the_state_files_first_head() {
        let head = proc::run(&programs::GIT, &["rev-parse", "--short", "HEAD"])
            .ok()
            .and_then(|c| c.stdout().map(|o| String::from_utf8_lossy(o).trim().to_string()))
            .expect("the crate's tests run inside a work tree");
        let dir = std::env::temp_dir().join(format!("cw-iter-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        let state = dir.join("WORKFLOW-STATE.txt");
        std::fs::write(
            &state,
            format!("# hdr\n---\n\nit scope s1 2026-09-14 {}\nit build s2 2026-09-14 0000000\n", head),
        )
        .expect("cannot write the fixture state file");
        let fam = vec![("STATE_FILE".to_string(), state.display().to_string())];
        assert_eq!(iteration_start(&fam), head);
        let absent = vec![(
            "STATE_FILE".to_string(),
            walk::child(&dir, "absent.txt").display().to_string(),
        )];
        assert_eq!(iteration_start(&absent), "");
        assert_eq!(iteration_start(&[]), "");
        std::fs::remove_dir_all(&dir).ok();
    }

    fn ctx_for_test() -> Ctx {
        Ctx {
            queue_file: String::new(),
            knowledge_log: String::new(),
            timings_file: String::new(),
            overhead_log: String::new(),
            price_table: String::new(),
            gates_dir: String::new(),
            guard_log: String::new(),
            settings: String::new(),
            settings_local: String::new(),
            done_section: String::new(),
            deferred_section: String::new(),
            icebox_section: String::new(),
            kit_roots: vec!["/tmp/kit".to_string()],
            iteration_start: "abc1234".to_string(),
            stage_economics_log: String::new(),
            state_file: String::new(),
            stages: Vec::new(),
        }
    }
}
