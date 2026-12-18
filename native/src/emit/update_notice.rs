// spec: installer/SPEC.md §The update notice — one line when the upstream's newest release tag is
// above the release the lock records, probed once per interval where its record stores, silent on
// any failure
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Emit`: its exit grammar is the collapse, 0
// always and 2 for a usage error, and it declares the four knobs it reads
use crate::installer::lock;
use crate::{proc, programs, toolfloor};
use std::path::{Path, PathBuf};

pub const KNOBS: &[&str] = &[
    "GATE_SDK_UPDATE_CHECK",
    "GATE_SDK_UPDATE_UPSTREAM",
    "GATE_SDK_UPDATE_SCOPE",
    "GATE_SDK_UPDATE_TIMEOUT",
];

pub const CACHE_FILE: &str = "checkwright-update-check";

const DEFAULT_TIMEOUT: u64 = 5;

pub struct Settings {
    pub interval: Option<u64>,
    pub interval_word: String,
    pub upstream: String,
    pub any_host: bool,
    pub timeout: u64,
}

impl Settings {
    // spec: installer/SPEC.md §The update notice — an unresolvable interval reads as `off` and an
    // unresolvable scope as `shared-host`, so a refused knob never probes wider; an unparseable
    // timeout takes the default
    pub fn resolve(read: impl Fn(&str) -> Result<String, String>) -> Settings {
        let word = read("GATE_SDK_UPDATE_CHECK").unwrap_or_default();
        let interval = match word.trim() {
            "daily" => Some(86_400),
            "weekly" => Some(604_800),
            _ => None,
        };
        Settings {
            interval_word: if interval.is_some() { word.trim().to_string() } else { "off".to_string() },
            interval,
            upstream: read("GATE_SDK_UPDATE_UPSTREAM").unwrap_or_default().trim().to_string(),
            any_host: read("GATE_SDK_UPDATE_SCOPE").is_ok_and(|v| v.trim() == "any-host"),
            timeout: read("GATE_SDK_UPDATE_TIMEOUT")
                .ok()
                .and_then(|t| t.trim().parse::<u64>().ok())
                .filter(|t| *t > 0)
                .unwrap_or(DEFAULT_TIMEOUT),
        }
    }

    pub fn on(&self) -> bool {
        self.interval.is_some() && !self.upstream.is_empty()
    }

    // spec: installer/SPEC.md §The update notice — the scope condition: under `shared-host` an
    // upstream with a host needs a remote of this repository on it; a remote read that fails errs
    // toward no probe
    pub fn unshared_host(&self, root: &Path) -> Option<String> {
        if self.any_host {
            return None;
        }
        let host = crate::remote_host::host(&self.upstream)?;
        match crate::remote_host::has_remote_on(root, &host) {
            Ok(true) => None,
            _ => Some(host),
        }
    }

    pub fn probes(&self, root: &Path) -> bool {
        self.on() && self.unshared_host(root).is_none()
    }
}

#[derive(Debug, PartialEq)]
pub enum Reading {
    Off,
    NoUpstream,
    NoSharedHost { host: String },
    NoInstall,
    Newer { newest: String, installed: String },
    Current { newest: String },
    Unknown,
}

pub fn emit(_args: &[String]) -> Result<String, crate::exit::Fault> {
    let settings = Settings::resolve(crate::walk::knob_scalar);
    let Ok(root) = crate::walk::toplevel() else {
        return Ok(String::new());
    };
    Ok(line(&reading(Path::new(&root), &settings, now())))
}

// spec: installer/SPEC.md §The update notice — the line, printed for a newer release alone
pub fn line(r: &Reading) -> String {
    match r {
        Reading::Newer { newest, installed } => format!(
            "checkwright v{} is available; this tree has v{}. Run update to upgrade, or set GATE_SDK_UPDATE_CHECK = off to stop this check.\n",
            newest, installed
        ),
        _ => String::new(),
    }
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// spec: installer/SPEC.md §The update notice — the cache lives in the clone's common git directory,
// shared by every worktree and outside the scratch sweep; `uninstall` reclaims it
pub(crate) fn cache_path(root: &Path) -> Option<PathBuf> {
    let r = root.to_string_lossy().into_owned();
    let out = proc::run(&programs::GIT, &["-C", &r, "rev-parse", "--git-common-dir"]).ok()?;
    let dir = String::from_utf8_lossy(out.stdout()?).trim().to_string();
    if dir.is_empty() {
        return None;
    }
    Some(PathBuf::from(crate::walk::abs_against(&r, &dir)).join(CACHE_FILE))
}

// spec: installer/SPEC.md §The update notice — the five conditions in order; doctor renders every
// outcome and the arm prints only `Newer`
pub fn reading(root: &Path, s: &Settings, now: u64) -> Reading {
    let Some(interval) = s.interval else {
        return Reading::Off;
    };
    if s.upstream.is_empty() {
        return Reading::NoUpstream;
    }
    if let Some(host) = s.unshared_host(root) {
        return Reading::NoSharedHost { host };
    }
    let installed = lock::Manifest::read(&lock::path(root))
        .filter(lock::Manifest::schema_ok)
        .map(|m| m.field("version"))
        .unwrap_or_default();
    if installed.is_empty() {
        return Reading::NoInstall;
    }
    let Some(cache) = cache_path(root) else {
        return Reading::Unknown;
    };
    let cached = std::fs::read_to_string(&cache)
        .ok()
        .and_then(|t| parse_cache(&t))
        .filter(|r| fresh(r.at, now, interval) && r.upstream == s.upstream);
    let found = match cached {
        Some(r) => r.newest,
        None => {
            let probed = probe(&s.upstream, s.timeout);
            // spec: installer/SPEC.md §The update notice — a record that cannot be stored is dropped
            // as silently as any other failure; the probe on every read it costs is a stated limit
            let _ = store(&cache, &record(now, probed.as_deref(), &s.upstream));
            probed
        }
    };
    let Some(newest) = found else {
        return Reading::Unknown;
    };
    if toolfloor::floor_met(&newest, &installed) == Some(false) {
        Reading::Newer { newest, installed }
    } else {
        Reading::Current { newest }
    }
}

// spec: installer/SPEC.md §The update notice — one line: the attempt's time, the newest version or
// `-` for a failed attempt, and the upstream probed, so a record of another upstream is due
#[derive(Debug, PartialEq)]
struct Record {
    at: u64,
    newest: Option<String>,
    upstream: String,
}

const FAILED: &str = "-";

fn record(at: u64, newest: Option<&str>, upstream: &str) -> String {
    format!("{} {} {}\n", at, newest.unwrap_or(FAILED), upstream)
}

static STORE_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

// spec: installer/SPEC.md §The update notice — the record is written whole: a sibling temporary
// file renamed over it, so a concurrent read meets the old record or the new, never a torn one
fn store(cache: &Path, text: &str) -> std::io::Result<()> {
    let tmp = cache.with_file_name(format!(
        "{}.{}.{}.tmp",
        CACHE_FILE,
        std::process::id(),
        STORE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    store_through(cache, &tmp, text)
}

// spec: installer/SPEC.md §The install boundary — the temporary is created exclusively, so a link
// standing at its name is unlinked, never written through
fn store_through(cache: &Path, tmp: &Path, text: &str) -> std::io::Result<()> {
    let stored = crate::install::create_tmp(tmp)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
        .and_then(|mut f| std::io::Write::write_all(&mut f, text.as_bytes()))
        .and_then(|()| std::fs::rename(tmp, cache));
    if stored.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    stored
}

fn parse_cache(text: &str) -> Option<Record> {
    let line = text.lines().next()?;
    let (at, rest) = line.split_once(' ')?;
    let (v, upstream) = rest.split_once(' ')?;
    let newest = match v {
        FAILED => None,
        v => Some(release(v).map(|_| v.to_string())?),
    };
    let upstream = upstream.trim();
    (!upstream.is_empty()).then_some(())?;
    Some(Record { at: at.parse::<u64>().ok()?, newest, upstream: upstream.to_string() })
}

// spec: installer/SPEC.md §The update notice — a probe is due when the record is older than the
// interval or lies in the future
fn fresh(at: u64, now: u64, interval: u64) -> bool {
    at <= now && now - at < interval
}

// spec: installer/SPEC.md §The update notice — only `v<major>.<minor>.<patch>` counts, so a
// prerelease or build suffix is never a candidate
fn release(v: &str) -> Option<()> {
    let parts: Vec<&str> = v.split('.').collect();
    (parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))).then_some(())
}

fn newest(refs: &str) -> Option<String> {
    refs.lines()
        .filter_map(|l| l.split_whitespace().nth(1))
        .filter_map(|r| r.strip_prefix("refs/tags/v"))
        .filter(|v| release(v).is_some())
        .fold(None, |best: Option<String>, v| match best {
            Some(b) if toolfloor::floor_met(v, &b) == Some(true) => Some(b),
            _ => Some(v.to_string()),
        })
}

fn probe(upstream: &str, timeout: u64) -> Option<String> {
    let env = [("GIT_TERMINAL_PROMPT", "0")];
    let (code, out) =
        proc::run_bounded_capture(&programs::GIT, &["ls-remote", "--tags", "--refs", upstream], timeout, &env, None).ok()??;
    if code != 0 {
        return None;
    }
    newest(&String::from_utf8_lossy(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOW_RUNNER_BOUND: &str = "60";

    fn settings(word: &str, upstream: &str) -> Settings {
        Settings::resolve(|k| {
            Ok(match k {
                "GATE_SDK_UPDATE_CHECK" => word.to_string(),
                "GATE_SDK_UPDATE_UPSTREAM" => upstream.to_string(),
                "GATE_SDK_UPDATE_TIMEOUT" => SLOW_RUNNER_BOUND.to_string(),
                _ => String::new(),
            })
        })
    }

    fn timed_line(tree: &Path, s: &Settings, now: u64) -> (String, String) {
        let started = std::time::Instant::now();
        let printed = line(&reading(tree, s, now));
        (printed, format!("after {:?} of a {}s bound", started.elapsed(), s.timeout))
    }

    fn git(dir: &Path, args: &[&str]) {
        let d = dir.to_string_lossy().into_owned();
        let mut argv = vec!["-C", d.as_str()];
        argv.extend_from_slice(args);
        let out = proc::run(&programs::GIT, &argv).expect("git");
        assert!(out.stdout().is_some(), "git {:?} failed", args);
    }

    fn scratch(tag: &str) -> crate::scratch::Scratch {
        let d = crate::scratch::temp(format!("cw-update-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        d
    }

    fn installed_tree(dir: &Path, version: &str) {
        git(dir, &["init", "-q"]);
        std::fs::write(lock::path(dir), lock::Emit::new().ident("version", version).render()).expect("lock");
    }

    // spec: installer/SPEC.md §The update notice — a suffixed tag and a non-`v` tag are skipped
    #[test]
    fn only_a_plain_v_release_tag_is_a_candidate() {
        let refs = "a\trefs/tags/v1.2.3\nb\trefs/tags/v9.0.0-rc1\nc\trefs/tags/9.9.9\nd\trefs/tags/v1.2\n";
        assert_eq!(newest(refs), Some("1.2.3".to_string()));
        assert_eq!(newest("e\trefs/heads/main\n"), None);
    }

    #[test]
    fn the_newest_is_chosen_over_digit_runs() {
        let refs = "a\trefs/tags/v0.9.0\nb\trefs/tags/v0.10.0\nc\trefs/tags/v0.2.11\n";
        assert_eq!(newest(refs), Some("0.10.0".to_string()));
    }

    // spec: installer/SPEC.md §The update notice — absent, old and future records are stale, and a
    // record naming no upstream, the earlier two-field shape, is unreadable and so due
    #[test]
    fn the_staleness_rule() {
        assert_eq!(parse_cache(""), None);
        assert_eq!(parse_cache("x 1.0.0 u"), None);
        assert_eq!(parse_cache("100 1.0.0\n"), None);
        assert_eq!(parse_cache("100 1.0.0-rc1 u\n"), None);
        let up = "https://example.invalid/a b.git";
        assert_eq!(
            parse_cache(&record(100, Some("1.0.0"), up)),
            Some(Record { at: 100, newest: Some("1.0.0".to_string()), upstream: up.to_string() })
        );
        assert_eq!(
            parse_cache(&record(100, None, up)),
            Some(Record { at: 100, newest: None, upstream: up.to_string() })
        );
        assert!(fresh(100, 150, 86_400));
        assert!(!fresh(100, 100 + 86_400, 86_400));
        assert!(!fresh(200, 100, 86_400));
    }

    // spec: installer/SPEC.md §The update notice — silent on each failed condition
    #[test]
    fn the_arm_is_silent_on_each_failed_condition() {
        let dir = scratch("silent");
        assert_eq!(reading(&dir, &settings("off", "x"), 0), Reading::Off);
        assert_eq!(reading(&dir, &settings("fortnightly", "x"), 0), Reading::Off);
        assert_eq!(reading(&dir, &settings("weekly", ""), 0), Reading::NoUpstream);
        git(&dir, &["init", "-q"]);
        assert_eq!(reading(&dir, &settings("weekly", "x"), 0), Reading::NoInstall);
        installed_tree(&dir, "1.0.0");
        std::fs::write(dir.join(".git").join(CACHE_FILE), "50 2.0.0 x\n").expect("cache");
        let fresh_newer = reading(&dir, &settings("weekly", "x"), 100);
        assert!(line(&fresh_newer).starts_with("checkwright v2.0.0 is available; this tree has v1.0.0."), "{:?}", fresh_newer);
        std::fs::write(dir.join(".git").join(CACHE_FILE), "50 1.0.0 x\n").expect("cache");
        assert_eq!(line(&reading(&dir, &settings("weekly", "x"), 100)), "");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn scoped(scope: &str, upstream: &str) -> Settings {
        Settings::resolve(|k| {
            Ok(match k {
                "GATE_SDK_UPDATE_CHECK" => "weekly".to_string(),
                "GATE_SDK_UPDATE_UPSTREAM" => upstream.to_string(),
                "GATE_SDK_UPDATE_SCOPE" => scope.to_string(),
                _ => String::new(),
            })
        })
    }

    // spec: installer/SPEC.md §The update notice — the scope condition is read offline, before the
    // lock: a hosted upstream with no remote on its host is not probed under the default
    #[test]
    fn the_scope_admits_a_shared_host_or_none() {
        let dir = scratch("scope");
        git(&dir, &["init", "-q"]);
        let up = "https://Example.invalid/o/r.git";
        let none = Reading::NoSharedHost { host: "example.invalid".to_string() };
        assert_eq!(reading(&dir, &scoped("shared-host", up), 0), none);
        assert_eq!(reading(&dir, &scoped("", up), 0), none);
        assert_eq!(reading(&dir, &scoped("anyhost", up), 0), none, "an unknown scope widened the probe");
        assert_eq!(reading(&dir, &scoped("any-host", up), 0), Reading::NoInstall);
        assert!(!scoped("shared-host", up).probes(&dir));
        git(&dir, &["remote", "add", "elsewhere", "git@other.invalid:o/r.git"]);
        assert_eq!(reading(&dir, &scoped("shared-host", up), 0), none);
        git(&dir, &["remote", "add", "origin", "git@example.invalid:o/mine.git"]);
        assert_eq!(reading(&dir, &scoped("shared-host", up), 0), Reading::NoInstall);
        assert!(scoped("shared-host", up).probes(&dir));
        let lonely = scratch("scope-local");
        git(&lonely, &["init", "-q"]);
        assert_eq!(reading(&lonely, &scoped("shared-host", "/srv/upstream.git"), 0), Reading::NoInstall);
        assert_eq!(reading(&lonely, &scoped("shared-host", "file:///srv/upstream.git"), 0), Reading::NoInstall);
        for d in [dir, lonely] {
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    // spec: installer/SPEC.md §The update notice — a real probe by path finds the newest tag and
    // caches it keyed on its upstream; an unreachable upstream prints nothing and records the attempt,
    // so no read inside the interval probes it again
    #[test]
    fn a_probe_reads_the_upstream_and_an_unreachable_one_is_silent() {
        let up = scratch("upstream");
        git(&up, &["init", "-q"]);
        git(&up, &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "seed"]);
        git(&up, &["tag", "v0.1.0"]);
        git(&up, &["tag", "v9.0.0"]);
        let bare = scratch("bare");
        let _ = std::fs::remove_dir_all(&bare);
        let up_s = up.to_string_lossy().into_owned();
        let bare_s = bare.to_string_lossy().into_owned();
        assert!(proc::run(&programs::GIT, &["clone", "-q", "--bare", &up_s, &bare_s]).expect("clone").stdout().is_some());
        let tree = scratch("tree");
        installed_tree(&tree, "1.0.0");
        let (printed, took) = timed_line(&tree, &settings("daily", &bare_s), 1_000);
        assert!(printed.starts_with("checkwright v9.0.0 is available; this tree has v1.0.0."), "{:?} {}", printed, took);
        let cache = tree.join(".git").join(CACHE_FILE);
        let cached = std::fs::read_to_string(&cache).expect("cache written");
        assert_eq!(cached, format!("1000 9.0.0 {}\n", bare_s));

        std::fs::write(&cache, "1000 2.0.0 another-upstream\n").expect("cache");
        let (rekeyed, took) = timed_line(&tree, &settings("daily", &bare_s), 1_001);
        assert!(rekeyed.starts_with("checkwright v9.0.0 is available"), "{:?} {}", rekeyed, took);
        assert_eq!(std::fs::read_to_string(&cache).expect("cache"), format!("1001 9.0.0 {}\n", bare_s));

        let lonely = scratch("lonely");
        installed_tree(&lonely, "1.0.0");
        let gone = lonely.join("no-such-upstream");
        let gone_s = gone.to_string_lossy().into_owned();
        let lonely_cache = lonely.join(".git").join(CACHE_FILE);
        assert_eq!(reading(&lonely, &settings("weekly", &gone_s), 1_000), Reading::Unknown);
        assert_eq!(std::fs::read_to_string(&lonely_cache).expect("attempt recorded"), format!("1000 - {}\n", gone_s));
        assert!(proc::run(&programs::GIT, &["clone", "-q", "--bare", &up_s, &gone_s]).expect("clone").stdout().is_some());
        assert_eq!(reading(&lonely, &settings("weekly", &gone_s), 2_000), Reading::Unknown);
        let (due, took) = timed_line(&lonely, &settings("weekly", &gone_s), 1_000 + 604_800);
        assert!(due.starts_with("checkwright v9.0.0 is available"), "{:?} {}", due, took);
        for d in [up, bare, tree, lonely] {
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    fn entries(dir: &Path) -> Vec<String> {
        crate::walk::list_dir(dir).expect("scratch readable").into_iter().map(|(name, _)| name).collect()
    }

    // spec: installer/SPEC.md §The update notice — a store replaces the record whole and leaves no
    // temporary beside it, and a store that fails leaves none either
    #[test]
    fn a_store_replaces_the_record_and_leaves_no_temporary() {
        let dir = scratch("store");
        let cache = dir.join(CACHE_FILE);
        std::fs::write(&cache, "1 1.0.0 old\n").expect("old record");
        store(&cache, &record(2, Some("2.0.0"), "new")).expect("store");
        assert_eq!(std::fs::read_to_string(&cache).expect("record"), "2 2.0.0 new\n");
        assert_eq!(entries(&dir), vec![CACHE_FILE.to_string()]);

        let blocked = scratch("store-blocked");
        let cache = blocked.join(CACHE_FILE);
        std::fs::create_dir_all(cache.join("held")).expect("a directory where the record goes");
        assert!(store(&cache, &record(3, None, "u")).is_err(), "a record stored over a directory");
        assert_eq!(entries(&blocked), vec![CACHE_FILE.to_string()], "a failed store left its temporary");
        for d in [dir, blocked] {
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    // spec: installer/SPEC.md §The install boundary — a hard link, or a symbolic one on unix, at the
    // store's temporary is unlinked and the file it reaches left byte-identical
    #[test]
    fn a_link_at_the_store_temporary_is_never_written_through() {
        let dir = scratch("store-link");
        let cache = dir.join(CACHE_FILE);
        let tmp = dir.join(format!("{}.planted.tmp", CACHE_FILE));
        let outside = dir.join("outside");
        std::fs::write(&outside, "not the cache's\n").expect("cannot write the victim");
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut plants: Vec<fn(&Path, &Path) -> std::io::Result<()>> = vec![|v, t| std::fs::hard_link(v, t)];
        #[cfg(unix)]
        plants.push(|v, t| std::os::unix::fs::symlink(v, t));
        for plant in plants {
            plant(&outside, &tmp).expect("cannot plant the link");
            store_through(&cache, &tmp, &record(4, Some("4.0.0"), "u")).expect("store");
            assert_eq!(std::fs::read_to_string(&outside).expect("the victim went"), "not the cache's\n");
            assert_eq!(std::fs::read_to_string(&cache).expect("record"), "4 4.0.0 u\n");
            assert!(std::fs::symlink_metadata(&tmp).is_err(), "the temporary stayed");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: installer/SPEC.md §The update notice — a record that cannot be stored still answers its
    // read, and the next read probes again rather than reading a record
    #[test]
    fn an_unstorable_record_probes_on_every_read() {
        let up = scratch("unstorable-upstream");
        git(&up, &["init", "-q"]);
        git(&up, &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "seed"]);
        git(&up, &["tag", "v9.0.0"]);
        let up_s = up.to_string_lossy().into_owned();
        let tree = scratch("unstorable");
        installed_tree(&tree, "1.0.0");
        std::fs::create_dir_all(tree.join(".git").join(CACHE_FILE).join("held")).expect("block the record");
        let (first, took) = timed_line(&tree, &settings("weekly", &up_s), 1_000);
        assert!(first.starts_with("checkwright v9.0.0 is available"), "{:?} {}", first, took);
        let _ = std::fs::remove_dir_all(&up);
        assert_eq!(reading(&tree, &settings("weekly", &up_s), 1_001), Reading::Unknown, "the second read did not probe");
        let _ = std::fs::remove_dir_all(&tree);
    }

    // spec: installer/SPEC.md §The update notice — stores racing a reader never show it a torn record
    #[test]
    fn a_concurrent_reader_never_meets_a_torn_record() {
        let dir = scratch("race");
        let cache = dir.join(CACHE_FILE);
        let upstream = "u".repeat(4096);
        store(&cache, &record(0, Some("1.0.0"), &upstream)).expect("seed record");
        let parsed = std::thread::scope(|s| {
            for w in 0..2u64 {
                let (cache, upstream) = (&cache, &upstream);
                s.spawn(move || {
                    for i in 0..300u64 {
                        let _ = store(cache, &record(w * 1_000 + i, Some("2.0.0"), upstream));
                    }
                });
            }
            let mut parsed = 0;
            for _ in 0..2_000 {
                if let Ok(text) = std::fs::read_to_string(&cache) {
                    assert!(parse_cache(&text).is_some(), "a reader met a torn record of {} bytes", text.len());
                    parsed += 1;
                }
            }
            parsed
        });
        assert!(parsed > 0, "no read succeeded, so the race proves nothing");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
