// spec: gate-sdk/SPEC.md §with-foreign-shells — a command run with `pwsh`, `dash` and `sh` on
// `PATH`, unpacked or copied from pinned sources and run natively; provisioning compiles on Linux
// alone
use crate::exit;
#[cfg(target_os = "linux")]
use crate::exit::Fault;
#[cfg(target_os = "linux")]
use crate::{proc, programs, walk};
#[cfg(target_os = "linux")]
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
const PWSH_KNOB: &str = "GATE_SDK_FOREIGN_PWSH_ARCHIVE";
#[cfg(target_os = "linux")]
const ANALYZER_KNOB: &str = "GATE_SDK_FOREIGN_ANALYZER_ARCHIVE";

pub const KNOBS: &[&str] = &[
    "GATE_SDK_FOREIGN_PWSH_ARCHIVE",
    "GATE_SDK_FOREIGN_ANALYZER_ARCHIVE",
    "GATE_SDK_FOREIGN_DASH_IMAGE",
    "GATE_SDK_TMP_DIR",
];

const NAME: &str = "with-foreign-shells";
const USAGE: &str = "usage: --with-foreign-shells <command> [<arg>...]";

// spec: gate-sdk/SPEC.md §with-foreign-shells — the word a PowerShell release puts in its archive's
// name for the architecture this binary is built for
#[cfg(target_os = "linux")]
const ARCH: &str = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
// spec: gate-sdk/SPEC.md §with-foreign-shells — the in-image path, bound to the image the knob
// default names
#[cfg(target_os = "linux")]
const DASH_FILE: &str = "/usr/bin/dash";
#[cfg(target_os = "linux")]
const MARKER: &str = ".provisioned";
#[cfg(target_os = "linux")]
const ANALYZER: &str = "PSScriptAnalyzer";

// spec: gate-sdk/SPEC.md §with-foreign-shells — the two scripts are constants, so no path is
// composed into a command text
#[cfg(target_os = "linux")]
const FROM_VAR: &str = "CHECKWRIGHT_FOREIGN_FROM";
#[cfg(target_os = "linux")]
const TO_VAR: &str = "CHECKWRIGHT_FOREIGN_TO";
#[cfg(target_os = "linux")]
const EXPAND: &str = "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'; \
Expand-Archive -LiteralPath $env:CHECKWRIGHT_FOREIGN_FROM -DestinationPath $env:CHECKWRIGHT_FOREIGN_TO";
#[cfg(target_os = "linux")]
const IMPORT: &str = "$ErrorActionPreference = 'Stop'; \
[Console]::Out.Write((Import-Module PSScriptAnalyzer -PassThru).ModuleBase)";

pub fn run(args: &[String]) -> i32 {
    if args.is_empty() {
        eprintln!("{}: no command given, so nothing ran\n{}", NAME, USAGE);
        return exit::USAGE;
    }
    #[cfg(target_os = "linux")]
    {
        run_on_linux(args)
    }
    #[cfg(not(target_os = "linux"))]
    {
        eprintln!(
            "{}",
            skip_line("this host is not Linux, and the provisioned shells are Linux binaries", args)
        );
        0
    }
}

fn skip_line(reason: &str, args: &[String]) -> String {
    format!("{}: skipped — {}; {} not run", NAME, reason, args.join(" "))
}

#[cfg(target_os = "linux")]
fn run_on_linux(args: &[String]) -> i32 {
    let refuse = |e: Fault| {
        eprintln!("{}: {}", NAME, e);
        e.status()
    };
    let wanted = match read_knobs() {
        Ok(w) => w,
        Err(e) => return refuse(e),
    };
    if let Some(reason) = skip(&wanted.dash, std::env::var_os("PATH").as_deref()) {
        eprintln!("{}", skip_line(&reason, args));
        return 0;
    }
    let env = match provision(&wanted).and_then(|dir| environment(&dir, &wanted).map_err(Fault::tool)) {
        Ok(e) => e,
        Err(e) => return refuse(e),
    };
    let mut argv: Vec<&str> = vec!["-c", "exec \"$@\"", "bash"];
    argv.extend(args.iter().map(String::as_str));
    match proc::run_to_env(&programs::BASH, &argv, &env, &proc::Sink::Inherit) {
        Ok(code) => code,
        Err(e) => refuse(Fault::tool(e)),
    }
}

#[cfg(target_os = "linux")]
#[derive(Debug, PartialEq)]
struct Archive {
    url: String,
    digest: String,
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — what one run provisions; `values` is the three knob
// values as set, which the marker records
#[cfg(target_os = "linux")]
#[derive(Debug)]
struct Wanted {
    pwsh: Option<Archive>,
    analyzer: Option<Archive>,
    dash: String,
    values: String,
}

#[cfg(target_os = "linux")]
fn read_knobs() -> Result<Wanted, Fault> {
    let read = |knob| walk::knob_scalar(knob).map_err(Fault::refused);
    wanted(&read(PWSH_KNOB)?, &read(ANALYZER_KNOB)?, &read("GATE_SDK_FOREIGN_DASH_IMAGE")?).map_err(Fault::refused)
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — both archive values are judged before any download,
// and an empty `pwsh` value takes the analyzer with it, since nothing else could load it
#[cfg(target_os = "linux")]
fn wanted(pwsh: &str, analyzer: &str, dash: &str) -> Result<Wanted, String> {
    let values = format!("{}\n{}\n{}\n", pwsh, analyzer, dash);
    let release = format!("powershell-<version>-linux-{}.tar.gz", ARCH);
    let pwsh = archive(PWSH_KNOB, pwsh, &release)?;
    if let Some(a) = &pwsh {
        if !a.url.ends_with(&format!("-{}.tar.gz", ARCH)) {
            return Err(format!(
                "{} names {}, which is no {} archive, and this host runs no other; {}",
                PWSH_KNOB, a.url, ARCH, form(&release)
            ));
        }
    }
    let analyzer = archive(ANALYZER_KNOB, analyzer, "PSScriptAnalyzer.<version>.nupkg")?;
    Ok(Wanted { analyzer: analyzer.filter(|_| pwsh.is_some()), pwsh, dash: dash.to_string(), values })
}

#[cfg(target_os = "linux")]
fn form(file: &str) -> String {
    format!("set it to <release url>/{}@sha256:<digest>, or empty to go without", file)
}

#[cfg(target_os = "linux")]
fn archive(knob: &str, value: &str, file: &str) -> Result<Option<Archive>, String> {
    if value.is_empty() {
        return Ok(None);
    }
    let parsed = value.rsplit_once("@sha256:").filter(|(url, digest)| {
        let scheme = url.split_once("://").filter(|(_, rest)| !rest.is_empty()).map(|(s, _)| s);
        scheme.is_some_and(|s| s.starts_with(|c: char| c.is_ascii_alphabetic()))
            && !url.contains(|c: char| c.is_whitespace() || c.is_control())
            && digest.len() == 64
            && digest.bytes().all(|b| b.is_ascii_hexdigit())
    });
    match parsed {
        Some((url, digest)) => Ok(Some(Archive { url: url.to_string(), digest: digest.to_ascii_lowercase() })),
        None => Err(format!("{} is '{}', which is no <url>@sha256:<64 hex digits>; {}", knob, value, form(file))),
    }
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — `docker` serves `dash` alone, so nothing asks for
// it where that image knob is empty
#[cfg(target_os = "linux")]
fn skip(dash: &str, path: Option<&std::ffi::OsStr>) -> Option<String> {
    if dash.is_empty() {
        return None;
    }
    docker_skip(path)
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — the skip reads the `PATH` it is handed, so a test
// decides it without writing the process environment
#[cfg(target_os = "linux")]
fn docker_skip(path: Option<&std::ffi::OsStr>) -> Option<String> {
    if proc::resolve_on_path("docker", path, None, proc::is_executable).is_none() {
        return Some("no docker on PATH".to_string());
    }
    match proc::run(&programs::DOCKER, &["info"]) {
        Ok(done) if done.stdout().is_some() => None,
        Ok(done) => Some(format!(
            "the Docker daemon did not answer (docker info exited {})",
            done.reported_code()
        )),
        Err(_) => Some("docker info could not run".to_string()),
    }
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — what the wrapped command gains over the environment
// it was invoked with; the module path only where the copy carries a module
#[cfg(target_os = "linux")]
fn environment(dir: &Path, wanted: &Wanted) -> Result<Vec<(String, String)>, String> {
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let on_path = std::iter::once(walk::child(dir, "bin")).chain(std::env::split_paths(&inherited));
    let mut env = vec![("PATH".to_string(), joined("PATH", on_path)?)];
    if wanted.analyzer.is_some() {
        env.push(module_path(dir)?);
    }
    Ok(env)
}

#[cfg(target_os = "linux")]
fn module_path(dir: &Path) -> Result<(String, String), String> {
    let set = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let name = "PSModulePath";
    Ok((name.to_string(), joined(name, module_dirs(dir, set("XDG_DATA_HOME"), set("HOME")))?))
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — the copy's modules, then the user's and the shared
// directory, which PowerShell would put first itself were they left out
#[cfg(target_os = "linux")]
fn module_dirs(dir: &Path, data_home: Option<PathBuf>, home: Option<PathBuf>) -> impl Iterator<Item = PathBuf> {
    let user = data_home.or_else(|| home.map(|h| walk::child(&h, ".local/share")));
    std::iter::once(walk::child(dir, "modules"))
        .chain(user.map(|u| walk::child(&u, "powershell/Modules")))
        .chain(std::iter::once(PathBuf::from("/usr/local/share/powershell/Modules")))
}

#[cfg(target_os = "linux")]
fn joined(name: &str, dirs: impl Iterator<Item = PathBuf>) -> Result<String, String> {
    std::env::join_paths(dirs)
        .map_err(|e| format!("cannot set {}: {}", name, e))?
        .into_string()
        .map_err(|_| format!("cannot set {}: it is not UTF-8", name))
}

#[cfg(target_os = "linux")]
fn provision(wanted: &Wanted) -> Result<PathBuf, Fault> {
    let tmp_knob = walk::knob_scalar("GATE_SDK_TMP_DIR").map_err(Fault::refused)?;
    let tmp = walk::abs_against(&walk::cwd().map_err(Fault::tool)?, &tmp_knob);
    walk::make_scratch(&tmp).map_err(|e| Fault::tool(format!("cannot create {}: {}", tmp, e)))?;
    let dir = walk::child(Path::new(&tmp), "foreign-shells");
    provision_in(&dir, wanted).map_err(Fault::tool)?;
    Ok(dir)
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — one copy on disk at a time, reused only where the
// marker's values and file count both hold; a failed build removes what it made
#[cfg(target_os = "linux")]
fn provision_in(dir: &Path, wanted: &Wanted) -> Result<(), String> {
    let marker = dir.join(MARKER);
    if let (Ok(recorded), Ok(files)) = (std::fs::read_to_string(&marker), files_under(dir)) {
        if recorded == mark(wanted, files) {
            return Ok(());
        }
    }
    clear(dir)?;
    make_dir(dir)?;
    let built = populate(dir, wanted).and_then(|()| {
        let files = files_under(dir)?;
        std::fs::write(&marker, mark(wanted, files)).map_err(|e| format!("cannot write {}: {}", marker.display(), e))
    });
    if built.is_err() {
        let _ = clear(dir);
    }
    built
}

#[cfg(target_os = "linux")]
fn mark(wanted: &Wanted, files: usize) -> String {
    format!("{}{}\n", wanted.values, files)
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — every file and link below the copy but its marker
#[cfg(target_os = "linux")]
fn files_under(dir: &Path) -> Result<usize, String> {
    let mut found = 0;
    for (name, is_dir) in walk::list_dir(dir)? {
        if is_dir {
            found += files_under(&walk::child(dir, &name))?;
        } else if name != MARKER {
            found += 1;
        }
    }
    Ok(found)
}

#[cfg(target_os = "linux")]
fn clear(dir: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("cannot remove {}: {}", dir.display(), e)),
        _ => Ok(()),
    }
}

#[cfg(target_os = "linux")]
fn make_dir(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {}", dir.display(), e))
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — every archive is fetched and its digest checked
// before the first is unpacked
#[cfg(target_os = "linux")]
fn populate(dir: &Path, wanted: &Wanted) -> Result<(), String> {
    let downloads = walk::child(dir, "download");
    let pwsh = match &wanted.pwsh {
        Some(a) => Some((a, fetch(a, &walk::child(&downloads, "pwsh"), "pwsh.tar.gz")?)),
        None => None,
    };
    // spec: gate-sdk/SPEC.md §with-foreign-shells — the `.zip` name is the one `Expand-Archive` takes
    let analyzer = match &wanted.analyzer {
        Some(a) => Some((a, fetch(a, &walk::child(&downloads, "analyzer"), "analyzer.zip")?)),
        None => None,
    };
    if !wanted.dash.is_empty() {
        copy_out(&wanted.dash, DASH_FILE, &walk::child(dir, "dash"))?;
    }
    let bin = link_bin(dir, pwsh.is_some(), !wanted.dash.is_empty())?;
    if let Some((from, file)) = &pwsh {
        unpack(from, file, &walk::child(dir, "pwsh"))?;
        probe(&programs::PWSH, &bin, &["-NoProfile", "-Command", "exit"], &from.url)?;
    }
    if let Some((from, file)) = &analyzer {
        expand(dir, &bin, from, file)?;
    }
    if !wanted.dash.is_empty() {
        probe(&programs::DASH, &bin, &["-c", ":"], &wanted.dash)?;
    }
    clear(&downloads)
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — each archive lands in a directory of its own, and
// one whose digest differs is refused there
#[cfg(target_os = "linux")]
fn fetch(from: &Archive, into: &Path, name: &str) -> Result<PathBuf, String> {
    eprintln!("{}: fetching {}", NAME, from.url);
    make_dir(into)?;
    let file = walk::child(into, name);
    let args = ["-sSfL", "--globoff", "--retry", "3", "-o", &file.display().to_string(), &from.url];
    if let Some(r) = failure(proc::run(&programs::CURL, &args)) {
        return Err(format!("fetching {} failed: {}", from.url, r));
    }
    let got = crate::sha256::file_hex(&file)?;
    if got != from.digest {
        return Err(format!(
            "{} has the sha256 {}, not the pinned {}, so nothing was unpacked",
            from.url, got, from.digest
        ));
    }
    Ok(file)
}

#[cfg(target_os = "linux")]
fn unpack(from: &Archive, file: &Path, into: &Path) -> Result<(), String> {
    make_dir(into)?;
    let args = ["-xzf", &file.display().to_string(), "-C", &into.display().to_string()];
    match failure(proc::run(&programs::TAR, &args)) {
        Some(r) => Err(format!("unpacking {} failed: {}", from.url, r)),
        None => Ok(()),
    }
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — the new `pwsh` unpacks the analyzer, whose
// compatibility profiles only opt-in rules read, then must import that copy and no other
#[cfg(target_os = "linux")]
fn expand(dir: &Path, bin: &Path, from: &Archive, file: &Path) -> Result<(), String> {
    let pwsh = programs::PWSH.at(walk::child(bin, "pwsh").display().to_string());
    let home = walk::child(&walk::child(dir, "modules"), ANALYZER);
    let ends = [
        (FROM_VAR.to_string(), file.display().to_string()),
        (TO_VAR.to_string(), home.display().to_string()),
    ];
    let argv = |script| ["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", script];
    if let Some(r) = failure(proc::run_in(&pwsh, &argv(EXPAND), &ends, None)) {
        return Err(format!("unpacking {} failed: {}", from.url, r));
    }
    clear(&walk::child(&home, "compatibility_profiles"))?;
    let done = proc::run_in(&pwsh, &argv(IMPORT), &[module_path(dir)?], None)
        .map_err(|e| format!("the analyzer unpacked from {} fails its probe: {}", from.url, e))?;
    let Some(out) = done.stdout() else {
        return Err(format!(
            "the analyzer unpacked from {} fails its probe: {}",
            from.url,
            done.failure_report().unwrap_or_default()
        ));
    };
    let imported = String::from_utf8_lossy(out).trim().to_string();
    let real = walk::canonicalize(&home);
    if real.is_none() || walk::canonicalize(&imported) != real {
        return Err(format!(
            "pwsh imports the analyzer from '{}', not from {}, where {} was unpacked",
            imported,
            home.display(),
            from.url
        ));
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn failure(done: Result<proc::Completed, String>) -> Option<String> {
    match done {
        Ok(done) => done.failure_report(),
        Err(e) => Some(e),
    }
}

#[cfg(target_os = "linux")]
fn copy_out(image: &str, from: &str, to: &Path) -> Result<(), String> {
    eprintln!("{}: copying {} out of {}", NAME, from, image);
    let created = proc::run(&programs::DOCKER, &["create", image])?;
    let id = match created.stdout() {
        Some(out) => String::from_utf8_lossy(out).trim().lines().last().unwrap_or("").to_string(),
        None => {
            return Err(format!(
                "docker create {} failed: {}",
                image,
                created.failure_report().unwrap_or_default()
            ))
        }
    };
    if id.is_empty() {
        return Err(format!("docker create {} printed no container id", image));
    }
    let dest = to.display().to_string();
    let copied = proc::run(&programs::DOCKER, &["cp", &format!("{}:{}", id, from), &dest]);
    let _ = proc::run(&programs::DOCKER, &["rm", &id]);
    match copied?.failure_report() {
        Some(r) => Err(format!("docker cp {} out of {} failed: {}", from, image, r)),
        None => Ok(()),
    }
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — `bin/` holds relative links, so the directory
// stays valid wherever the scratch root sits
#[cfg(target_os = "linux")]
fn link_bin(dir: &Path, pwsh: bool, dash: bool) -> Result<PathBuf, String> {
    let bin = walk::child(dir, "bin");
    std::fs::create_dir_all(&bin).map_err(|e| format!("cannot create {}: {}", bin.display(), e))?;
    let mut links: Vec<(&str, &str)> = Vec::new();
    if pwsh {
        links.push(("pwsh", "../pwsh/pwsh"));
    }
    if dash {
        links.push(("dash", "../dash"));
        links.push(("sh", "../dash"));
    }
    for (name, target) in links {
        std::os::unix::fs::symlink(target, bin.join(name))
            .map_err(|e| format!("cannot link {}: {}", walk::child(&bin, name).display(), e))?;
    }
    Ok(bin)
}

// spec: gate-sdk/SPEC.md §with-foreign-shells — a source built against a newer C library than the
// host's yields a copy that cannot start, which is refused here rather than inside the command
#[cfg(target_os = "linux")]
fn probe(shell: &programs::Program, bin: &Path, args: &[&str], source: &str) -> Result<(), String> {
    let name = shell.name();
    let copy = shell.clone().at(walk::child(bin, &name).display().to_string());
    match failure(proc::run(&copy, args)) {
        Some(r) => Err(format!(
            "the {} taken from {} fails its probe, so it cannot run on this host: {}",
            name, source, r
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §with-foreign-shells — no command is the arm's own exit 2
    #[test]
    fn no_command_is_a_refusal() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&[]), exit::USAGE);
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — the skip line names its reason and the command
    // it did not run, which is what tells a skip from a run
    #[test]
    fn the_skip_line_names_the_reason_and_the_command_not_run() {
        let args = ["bash".to_string(), "suite.sh".to_string()];
        assert_eq!(
            skip_line("no docker on PATH", &args),
            "with-foreign-shells: skipped — no docker on PATH; bash suite.sh not run"
        );
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn off_linux_every_command_skips() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&["true".to_string()]), 0);
    }

    #[cfg(target_os = "linux")]
    fn scratch(name: &str) -> crate::scratch::Scratch {
        let dir = crate::scratch::temp(format!("checkwright-foreign-shells.{}.{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        dir
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — a `PATH` resolving no `docker` skips before any
    // daemon question is asked
    #[cfg(target_os = "linux")]
    #[test]
    fn a_path_with_no_docker_skips() {
        let empty = scratch("no-docker");
        assert_eq!(docker_skip(Some(empty.as_os_str())).as_deref(), Some("no docker on PATH"));
        assert_eq!(docker_skip(None).as_deref(), Some("no docker on PATH"));
        let _ = std::fs::remove_dir_all(&empty);
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — `bin/` over a constructed copy directory: `pwsh`
    // reaches the copied tree, `dash` and `sh` the one dash, and an empty knob links nothing
    #[cfg(target_os = "linux")]
    #[test]
    fn bin_links_each_provisioned_shell_and_sh_to_dash() {
        let dir = scratch("layout");
        std::fs::create_dir_all(dir.join("pwsh")).expect("pwsh tree");
        std::fs::write(dir.join("pwsh").join("pwsh"), "p").expect("pwsh");
        std::fs::write(dir.join("dash"), "d").expect("dash");
        let bin = link_bin(&dir, true, true).expect("links");
        assert_eq!(bin, dir.join("bin"));
        for (name, body) in [("pwsh", "p"), ("dash", "d"), ("sh", "d")] {
            assert_eq!(std::fs::read_to_string(bin.join(name)).expect(name), body, "{}", name);
        }
        let only_dash = scratch("dash-only");
        std::fs::write(only_dash.join("dash"), "d").expect("dash");
        let bin = link_bin(&only_dash, false, true).expect("links");
        assert!(std::fs::symlink_metadata(bin.join("pwsh")).is_err());
        assert!(bin.join("sh").is_file());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&only_dash);
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — `docker` is asked for where `dash` is wanted and
    // nowhere else
    #[cfg(target_os = "linux")]
    #[test]
    fn docker_is_asked_for_only_where_dash_is_wanted() {
        let empty = scratch("no-dash");
        assert_eq!(skip("", Some(empty.as_os_str())), None);
        assert_eq!(skip("debian@sha256:1", Some(empty.as_os_str())).as_deref(), Some("no docker on PATH"));
    }

    #[cfg(target_os = "linux")]
    fn digest() -> String {
        "0a".repeat(32)
    }

    #[cfg(target_os = "linux")]
    fn release_value() -> String {
        format!("https://host.example/powershell-7.0.0-linux-{}.tar.gz@sha256:{}", ARCH, digest())
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — a value of another shape is refused naming its
    // knob and the form to set, on either archive knob
    #[cfg(target_os = "linux")]
    #[test]
    fn an_archive_value_is_a_url_and_a_sha256() {
        let good = release_value();
        let url = good.split('@').next().unwrap_or_default();
        let short = &digest()[1..];
        for bad in [
            url.to_string(),
            format!("{}@sha256:", url),
            format!("{}@sha256:{}", url, short),
            format!("{}@sha256:{}0", url, digest()),
            format!("{}@sha256:{}g", url, short),
            format!("{}@sha512:{}", url, digest()),
            format!("@sha256:{}", digest()),
            format!("https://@sha256:{}", digest()),
            format!("-o://x@sha256:{}", digest()),
            format!("powershell.tar.gz@sha256:{}", digest()),
            format!("https://host.example/a b@sha256:{}", digest()),
            format!("{}\n", good),
        ] {
            let said = wanted(&bad, "", "").expect_err(&bad);
            assert!(said.starts_with("GATE_SDK_FOREIGN_PWSH_ARCHIVE is '"), "{}", said);
            assert!(said.contains(&format!("/powershell-<version>-linux-{}.tar.gz@sha256:<digest>", ARCH)), "{}", said);
            let said = wanted("", &bad, "").expect_err(&bad);
            assert!(said.starts_with("GATE_SDK_FOREIGN_ANALYZER_ARCHIVE is '"), "{}", said);
        }
        let upper = format!("{}@sha256:{}", url, digest().to_uppercase());
        for value in [good.as_str(), upper.as_str()] {
            let read = wanted(value, "", "").expect(value).pwsh;
            assert_eq!(read, Some(Archive { url: url.to_string(), digest: digest() }));
        }
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — an archive another architecture runs is refused
    // before any download, and an empty `pwsh` value leaves no analyzer to fetch
    #[cfg(target_os = "linux")]
    #[test]
    fn an_archive_for_another_architecture_is_refused_before_any_download() {
        let other = if ARCH == "x64" { "arm64" } else { "x64" };
        for name in [other, "musl", "arm32"] {
            let value = format!("https://host.example/powershell-7.0.0-linux-{}.tar.gz@sha256:{}", name, digest());
            proc::recorder::start();
            let said = wanted(&value, "", "").expect_err(&value);
            assert!(proc::recorder::stop().is_empty());
            assert!(said.starts_with("GATE_SDK_FOREIGN_PWSH_ARCHIVE names https://host.example/"), "{}", said);
            assert!(said.contains(&format!("-linux-{}.tar.gz@sha256:<digest>", ARCH)), "{}", said);
        }
        let none = wanted("", &format!("https://host.example/a.nupkg@sha256:{}", digest()), "").expect("no pwsh");
        assert!(none.pwsh.is_none() && none.analyzer.is_none());
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — a release the tests make themselves, reached over
    // `file://`: its `pwsh` is a script that answers the unpack and the import as PowerShell would
    #[cfg(target_os = "linux")]
    fn release(at: &Path, name: &str, imports: &str) -> (String, String) {
        use std::os::unix::fs::PermissionsExt;
        let from = at.join(name);
        std::fs::create_dir_all(&from).expect("release");
        let stub = format!(
            "#!/bin/sh\n# {}\ncase \"$*\" in\n*Expand-Archive*)\n  mkdir -p \"${}/compatibility_profiles\"\n  : > \"${}/PSScriptAnalyzer.psd1\"\n  : > \"${}/compatibility_profiles/one.json\"\n  ;;\n*Import-Module*) printf '%s' \"{}\" ;;\nesac\n",
            name, TO_VAR, TO_VAR, TO_VAR, imports
        );
        std::fs::write(from.join("pwsh"), stub).expect("stub");
        std::fs::set_permissions(from.join("pwsh"), std::fs::Permissions::from_mode(0o755)).expect("mode");
        std::fs::write(from.join("library.dll"), name).expect("library");
        let tarball = from.join(format!("powershell-1-linux-{}.tar.gz", ARCH));
        let args = ["-czf", &tarball.display().to_string(), "-C", &from.display().to_string(), "pwsh", "library.dll"];
        assert_eq!(failure(proc::run(&programs::TAR, &args)), None);
        let package = from.join("analyzer.nupkg");
        std::fs::write(&package, name).expect("package");
        let value = |p: &Path| format!("file://{}@sha256:{}", p.display(), crate::sha256::file_hex(p).expect("digest"));
        (value(&tarball), value(&package))
    }

    #[cfg(target_os = "linux")]
    const FIRST_MODULE_DIR: &str = "${PSModulePath%%:*}/PSScriptAnalyzer";

    #[cfg(target_os = "linux")]
    fn spawned(dir: &Path, wanted: &Wanted) -> (Result<(), String>, Vec<String>) {
        proc::recorder::start();
        let done = provision_in(dir, wanted);
        (done, proc::recorder::stop())
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — a digest that differs on either archive is refused
    // with only the download run, and nothing of it stays
    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_whose_digest_differs_is_refused_before_any_unpack() {
        let top = scratch("digest");
        let (pwsh, analyzer) = release(&top, "one", FIRST_MODULE_DIR);
        let wrong = |value: &str| format!("{}@sha256:{}", value.split('@').next().unwrap_or_default(), digest());
        for (p, a) in [(wrong(&pwsh), analyzer.clone()), (pwsh.clone(), wrong(&analyzer))] {
            let dir = top.join("copy");
            let (done, ran) = spawned(&dir, &wanted(&p, &a, "").expect("values"));
            let said = done.expect_err("a digest that differs");
            assert!(said.contains(&format!("not the pinned {}, so nothing was unpacked", digest())), "{}", said);
            assert_eq!(ran, ["curl"]);
            assert!(!dir.exists());
        }
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — a second run reuses the copy and spawns nothing;
    // a file gone from it, or a changed value, builds again over the old one
    #[cfg(target_os = "linux")]
    #[test]
    fn a_copy_is_reused_until_its_files_or_a_value_change() {
        let top = scratch("reuse");
        let dir = top.join("copy");
        let (pwsh, analyzer) = release(&top, "one", FIRST_MODULE_DIR);
        let one = wanted(&pwsh, &analyzer, "").expect("values");
        let module = dir.join("modules").join(ANALYZER);
        for _ in 0..2 {
            let (done, ran) = spawned(&dir, &one);
            assert_eq!(done, Ok(()));
            assert_eq!(ran, ["curl", "tar", "pwsh"]);
            assert!(module.join("PSScriptAnalyzer.psd1").is_file());
            assert!(!module.join("compatibility_profiles").exists());
            assert!(!dir.join("download").exists());
            assert_eq!(spawned(&dir, &one), (Ok(()), Vec::new()));
            std::fs::remove_file(dir.join("pwsh").join("library.dll")).expect("a swept file");
        }
        let (pwsh, _) = release(&top, "two", FIRST_MODULE_DIR);
        let two = wanted(&pwsh, "", "").expect("values");
        assert_eq!(spawned(&dir, &two), (Ok(()), vec!["curl".to_string(), "tar".to_string(), "pwsh".to_string()]));
        assert_eq!(std::fs::read_to_string(dir.join("pwsh").join("library.dll")).expect("the new copy"), "two");
        assert!(!dir.join("modules").exists());
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — a host whose `pwsh` imports another analyzer than
    // the copy's is refused
    #[cfg(target_os = "linux")]
    #[test]
    fn an_analyzer_imported_from_elsewhere_is_refused() {
        let top = scratch("elsewhere");
        let dir = top.join("copy");
        let (pwsh, analyzer) = release(&top, "one", "/usr/share");
        let said = provision_in(&dir, &wanted(&pwsh, &analyzer, "").expect("values")).expect_err("another analyzer");
        assert!(said.starts_with("pwsh imports the analyzer from '/usr/share', not from "), "{}", said);
        assert!(!dir.exists());
    }

    // spec: gate-sdk/SPEC.md §with-foreign-shells — the copy's modules come before the user's and the
    // shared directory, and a copy with no analyzer leaves the module path alone
    #[cfg(target_os = "linux")]
    #[test]
    fn the_copys_modules_come_first_on_the_module_path() {
        let dirs = |data: Option<&str>, home: Option<&str>| -> Vec<String> {
            module_dirs(Path::new("/c"), data.map(PathBuf::from), home.map(PathBuf::from))
                .map(|d| d.display().to_string())
                .collect()
        };
        let shared = "/usr/local/share/powershell/Modules";
        assert_eq!(dirs(None, Some("/h")), ["/c/modules", "/h/.local/share/powershell/Modules", shared]);
        assert_eq!(dirs(Some("/d"), Some("/h")), ["/c/modules", "/d/powershell/Modules", shared]);
        assert_eq!(dirs(None, None), ["/c/modules", shared]);
        let names = |analyzer: &str| -> Vec<String> {
            let wanted = wanted(&release_value(), analyzer, "").expect("values");
            environment(Path::new("/c"), &wanted).expect("environment").into_iter().map(|(n, _)| n).collect()
        };
        assert_eq!(names(""), ["PATH"]);
        assert_eq!(names(&format!("https://host.example/a.nupkg@sha256:{}", digest())), ["PATH", "PSModulePath"]);
    }
}
