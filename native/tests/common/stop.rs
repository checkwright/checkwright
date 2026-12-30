// spec: gate-sdk/SPEC.md §run-gates — what the stop tests share: a signal sent to one process a test
// started or read the id of, and the end of another awaited by its id, never by a name
use std::io::Read;
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const SIGNALS: [libc::c_int; 4] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT];

const LIMIT: Duration = Duration::from_secs(20);

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + LIMIT;
    while !done() {
        assert!(Instant::now() < end, "{}", what);
        std::thread::sleep(Duration::from_millis(25));
    }
}

pub fn program(path: &Path, text: &str) {
    std::fs::write(path, text).expect("the program's text");
    std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).expect("the program's mode");
}

pub fn appears(path: &Path) {
    until(&format!("{} never appeared", path.display()), || path.exists());
}

pub fn recorded(path: &Path) -> libc::pid_t {
    let read = || std::fs::read_to_string(path).ok().and_then(|s| s.trim().parse().ok());
    until(&format!("{} never held an id", path.display()), || read().is_some());
    read().expect("an id")
}

// spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — a null signal only
// probes the process, which stays answerable until its parent collects it
pub fn live(pid: libc::pid_t) -> bool {
    unsafe { libc::kill(pid, 0) == 0 }
}

pub fn gone(pid: libc::pid_t, what: &str) {
    until(&format!("{} outlived the run", what), || !live(pid));
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a run awaited to its end and its output's, within a
// limit. Past it, the run and all it started are killed, and the failure names those still alive with
// what the run printed. `started` is what the run may outlive, which its own descendants no longer show
pub fn ended(case: &str, mut run: Child, started: &[libc::pid_t], limit: Duration) -> Output {
    let out = gathered(run.stdout.take().expect("a piped stdout"));
    let err = gathered(run.stderr.take().expect("a piped stderr"));
    let mut ids = [started, &[run.id() as libc::pid_t]].concat();
    let end = Instant::now() + limit;
    let mut read = Instant::now();
    loop {
        if Instant::now() >= read {
            family(&mut ids);
            read = Instant::now() + Duration::from_secs(1);
        }
        let status = run.try_wait().expect("the run's status");
        let over = out.1.is_finished() && err.1.is_finished();
        let printed = |of: &Gathered| of.0.lock().expect("what the run printed").clone();
        if let (Some(status), true) = (status, over) {
            return Output { status, stdout: printed(&out), stderr: printed(&err) };
        }
        if Instant::now() >= end {
            let alive = family(&mut ids);
            for id in ids {
                unsafe { libc::kill(id, libc::SIGKILL) };
            }
            let said = [printed(&out), printed(&err)].concat();
            panic!("{}: not over after {:?} ({:?}); alive:\n{}\nprinted:\n{}", case, limit, status, alive, String::from_utf8_lossy(&said));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

type Gathered = (Arc<Mutex<Vec<u8>>>, std::thread::JoinHandle<()>);

fn gathered(mut pipe: impl Read + Send + 'static) -> Gathered {
    let text = Arc::new(Mutex::new(Vec::new()));
    let into = text.clone();
    let reads = std::thread::spawn(move || {
        let mut part = [0; 4096];
        while let Ok(n @ 1..) = pipe.read(&mut part) {
            into.lock().expect("the text").extend(&part[..n]);
        }
    });
    (text, reads)
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — `ids` grown by every descendant and rid of every id that
// has ended, which the system may give to another process, and the process table's row of each
fn family(ids: &mut Vec<libc::pid_t>) -> String {
    let table = match super::command("ps").args(["-A", "-o", "pid=,ppid=,stat=,command="]).output() {
        Ok(table) => String::from_utf8_lossy(&table.stdout).into_owned(),
        Err(e) => return format!("no process table: {}", e),
    };
    let id = |row: &str, at: usize| row.split_whitespace().nth(at).and_then(|f| f.parse::<libc::pid_t>().ok());
    while let Some(child) = table.lines().find_map(|r| id(r, 0).filter(|c| !ids.contains(c) && id(r, 1).is_some_and(|p| ids.contains(&p)))) {
        ids.push(child);
    }
    ids.retain(|i| table.lines().any(|r| id(r, 0) == Some(*i)));
    table.lines().filter(|r| id(r, 0).map_or(true, |i| ids.contains(&i))).collect::<Vec<_>>().join("\n")
}

// spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because `kill`
// touches no memory, and the id is of a process still running
pub fn send(pid: libc::pid_t, signal: libc::c_int) {
    assert!(live(pid), "process {} ended before its signal", pid);
    assert_eq!(unsafe { libc::kill(pid, signal) }, 0, "signal {} was not sent", signal);
}

// spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because the hook
// only calls `signal` and `setrlimit` between fork and exec: a disposition of the test's own choosing,
// whatever the test runner was started with, and no core file for a quit
pub fn starting(cmd: &mut Command, disposition: libc::sighandler_t) {
    unsafe {
        cmd.pre_exec(move || {
            for signal in SIGNALS {
                libc::signal(signal, disposition);
            }
            libc::setrlimit(libc::RLIMIT_CORE, &libc::rlimit { rlim_cur: 0, rlim_max: 0 });
            Ok(())
        });
    }
}

// spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because the calls
// open one descriptor the caller then owns, and `ptsname` is read under the lock, before any other call
// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the near side is read to its end, as a terminal is:
// macOS holds a session leader's exit until what its terminal was sent, an echo included, is read
pub fn terminal() -> (std::fs::File, std::fs::File) {
    static NAMING: Mutex<()> = Mutex::new(());
    let _naming = NAMING.lock().unwrap_or_else(|e| e.into_inner());
    let (near, far) = unsafe {
        let near = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(near >= 0 && libc::grantpt(near) == 0 && libc::unlockpt(near) == 0, "no pseudo-terminal");
        let name = std::ffi::CStr::from_ptr(libc::ptsname(near)).to_owned();
        let far = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(far >= 0, "the terminal does not open");
        (std::fs::File::from_raw_fd(near), std::fs::File::from_raw_fd(far))
    };
    let mut screen = near.try_clone().expect("the near side");
    std::thread::spawn(move || std::io::copy(&mut screen, &mut std::io::sink()));
    (near, far)
}

// spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because the hook
// only calls `setsid` and `ioctl` between fork and exec, on a descriptor open in both
pub fn on_terminal(cmd: &mut Command, far: &std::fs::File) {
    let tty = far.as_raw_fd();
    unsafe {
        cmd.pre_exec(move || {
            if libc::setsid() == -1 || libc::ioctl(tty, libc::TIOCSCTTY as _, 0) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

// spec: gate-sdk/SPEC.md §run-gates — a process the runner did not start, in the runner's own process
// group, which no stop may reach
pub struct Bystander(Child);

impl Bystander {
    pub fn beside(runner: &Child) -> Bystander {
        let child = super::command("sleep")
            .arg("300")
            .process_group(runner.id() as libc::pid_t)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("the bystander starts");
        Bystander(child)
    }

    pub fn unharmed(&mut self) {
        assert!(self.0.try_wait().expect("the bystander's status").is_none(), "the stop reached a process the run did not start");
    }
}

impl Drop for Bystander {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
