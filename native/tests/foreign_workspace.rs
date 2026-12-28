// spec: delegation-kit/SPEC.md §A caller-given workspace — each refusal driven through the arm's own
// argv and knob reads, the binary run in a scratch repository, so the scratch dir's creation, the
// operand's parse and the configured producers are the ones a caller meets

mod common;

use std::path::{Path, PathBuf};
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

const RO: &[&str] = &["ro=git", "ro=hash-object", "ro=--stdin"];

struct Scratch(common::scratch::Scratch);

impl Scratch {
    // spec: delegation-kit/SPEC.md §Testing — a source repository, a prompt beside it, and a built
    // workspace outside it holding one file
    fn new(case: &str) -> Scratch {
        let dir = common::scratch::temp(format!("checkwright-foreign-workspace-{}-{}", std::process::id(), case));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).expect("the source repository");
        std::fs::create_dir_all(dir.join("ws")).expect("the workspace");
        std::fs::write(dir.join("ws").join("a.txt"), "one\n").expect("a workspace file");
        std::fs::write(dir.join("prompt.md"), "audit the workspace\n").expect("the prompt");
        common::git_init(&dir.join("src"));
        Scratch(dir)
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }

    fn abs(&self, rel: &str) -> String {
        self.at(rel).display().to_string()
    }
}

struct Ran {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

// spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the run reads no knob or git setting of the invoking
// environment; an array knob reaches it only from the consumer knob file, which `arrays` writes
// over the read-only adapter, and `env` overrides the scalars
fn run_with(s: &Scratch, workspace: &str, env: &[(&str, String)], arrays: &[(&str, Vec<String>)]) -> Ran {
    let mut text = String::new();
    let adapters = ("DELEGATION_KIT_FOREIGN_ADAPTERS", RO.iter().map(|w| w.to_string()).collect());
    let named = |n: &str| arrays.iter().any(|(k, _)| *k == n);
    for (name, words) in arrays.iter().chain(Some(&adapters).filter(|(n, _)| !named(n))) {
        for w in words {
            text.push_str(&format!("{}[] = {}\n", name, w));
        }
    }
    std::fs::create_dir_all(s.at("src/scripts")).expect("the consumer gates dir");
    std::fs::write(s.at("src/scripts/delegation-config.knobs"), text).expect("the consumer knob file");
    let mut c = common::scrubbed(BIN);
    c.args(["--foreign-run", "ro", &s.abs("prompt.md"), "--key", "k", "--workspace", workspace])
        .current_dir(s.at("src"))
        .stdin(Stdio::null())
        .env("GIT_CEILING_DIRECTORIES", &s.0)
        .env("GATE_SDK_TMP_DIR", s.at("src").join(".tmp"))
        .env("DELEGATION_KIT_FOREIGN_TIMEOUT", "60");
    for (k, v) in env {
        c.env(k, v);
    }
    let out = c.output().expect("cannot run the binary under test");
    Ran {
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn run(s: &Scratch, workspace: &str, env: &[(&str, String)]) -> Ran {
    run_with(s, workspace, env, &[])
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a shape failure: one line at exit 2,
// `budget=-`, nothing spawned, no record, and the reason named
fn assert_shape(r: &Ran, why: &str) {
    assert_eq!(r.code, Some(2), "{}{}", r.stdout, r.stderr);
    assert_eq!(r.stdout.lines().count(), 1, "the verdict is one line: {}", r.stdout);
    assert!(r.stdout.contains(" budget=- exit=- ") && r.stdout.contains("sent=none commit=- -> FAILED (workspace: "), "{}", r.stdout);
    assert!(r.stdout.contains(why), "{}: {}", why, r.stdout);
}

fn git(dir: &Path, args: &[&str]) {
    let ok = common::without_git_env("git").args(args).current_dir(dir).status().is_ok_and(|s| s.success());
    assert!(ok, "git {:?} failed in {}", args, dir.display());
}

#[test]
fn an_empty_operand_is_a_shape_refusal() {
    let s = Scratch::new("empty");
    let r = run(&s, "", &[]);
    assert_eq!(r.code, Some(2), "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.is_empty() && r.stderr.contains("--workspace needs a directory"), "{}{}", r.stdout, r.stderr);
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the workspace itself named `.git` or laid
// out as a git directory, and a git directory at depth, each fail its shape
#[test]
fn a_workspace_git_takes_as_a_repository_fails_its_shape() {
    let s = Scratch::new("gitdir");
    std::fs::create_dir_all(s.at("ws/.git")).expect("a .git directory");
    std::fs::write(s.at("ws/.git/x"), "x\n").expect("a file in it");
    assert_shape(&run(&s, &s.abs("ws/.git"), &[]), ".git: named .git");
    git(&s.0, &["init", "-q", "--bare", "bare"]);
    assert_shape(&run(&s, &s.abs("bare"), &[]), "bare: the layout of a git directory");
    let _ = std::fs::remove_dir_all(s.at("ws/.git"));
    for d in ["sub/objects", "sub/refs"] {
        std::fs::create_dir_all(s.at("ws").join(d)).expect("a layout directory");
    }
    std::fs::write(s.at("ws/sub/HEAD"), "ref: refs/heads/main\n").expect("a HEAD");
    assert_shape(&run(&s, &s.abs("ws"), &[]), "sub: the layout of a git directory");
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — `.GIT` is refused where the filesystem
// resolves `.git` to it, and is an ordinary directory where it does not
#[test]
fn a_case_folded_dot_git_fails_where_the_filesystem_folds() {
    let s = Scratch::new("fold");
    std::fs::create_dir_all(s.at("ws/.GIT")).expect("a .GIT directory");
    let r = run(&s, &s.abs("ws"), &[]);
    if s.at("ws/.git").exists() {
        assert_shape(&r, ".GIT: named .git");
    } else {
        assert_eq!(r.code, Some(0), "{}{}", r.stdout, r.stderr);
    }
    std::fs::create_dir_all(s.at("beside/.GIT")).expect("a .GIT workspace");
    std::fs::write(s.at("beside/.GIT/a.txt"), "one\n").expect("a workspace file");
    let distinct = std::fs::create_dir(s.at("beside/.git")).is_ok();
    let r = run(&s, &s.abs("beside/.GIT"), &[]);
    if distinct {
        assert_eq!(r.code, Some(0), "a .GIT workspace beside a distinct .git: {}{}", r.stdout, r.stderr);
    } else {
        assert_shape(&r, ".GIT: named .git");
    }
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a scratch dir inside the workspace fails
// the shape before the scratch dir is made, and a link on the run's directory's path is followed
#[test]
fn the_shape_writes_nothing_and_reads_the_run_directory_physically() {
    let s = Scratch::new("before");
    let scratch = [("GATE_SDK_TMP_DIR", s.abs("ws/scratch"))];
    assert_shape(&run(&s, &s.abs("ws"), &scratch), "lies at or under it");
    assert!(!s.at("ws/scratch").exists(), "the failed shape made the scratch dir inside the workspace");
    let r = run(&s, &s.abs("ws"), &[]);
    assert_eq!(r.code, Some(0), "{}{}", r.stdout, r.stderr);
    assert!(s.at("src/.tmp/.gitignore").is_file(), "a run that passes its shape makes the scratch dir");
    #[cfg(unix)]
    {
        std::fs::create_dir_all(s.at("ws/inner")).expect("a directory to link to");
        std::fs::create_dir_all(s.at("linked")).expect("the scratch dir");
        std::os::unix::fs::symlink(s.at("ws/inner"), s.at("linked/foreign")).expect("a link at foreign");
        assert_shape(&run(&s, &s.abs("ws"), &[("GATE_SDK_TMP_DIR", s.abs("linked"))]), "lies at or under it");
    }
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a name that is not UTF-8 and carries a line
// break is named escaped, on the verdict's one line
#[cfg(unix)]
#[test]
fn a_name_that_is_not_utf8_is_named_escaped_on_one_line() {
    use std::os::unix::ffi::OsStrExt;
    let s = Scratch::new("bytes");
    let name = std::ffi::OsStr::from_bytes(b"bad\n\xff");
    if std::fs::write(s.at("ws").join(name), "x").is_err() {
        return;
    }
    assert_shape(&run(&s, &s.abs("ws"), &[]), "bad\\n\\xff: a name that is not UTF-8");
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a workspace whose physical path is not
// UTF-8 runs under a ceiling at its own parent, and a reason naming it spells the byte as `\xNN`
#[cfg(unix)]
#[test]
fn a_workspace_whose_path_is_not_utf8_runs_and_is_named_escaped() {
    use std::os::unix::ffi::OsStrExt;
    let s = Scratch::new("odd-root");
    let odd = s.at("src").join(std::ffi::OsStr::from_bytes(b"h\xffk"));
    if std::fs::create_dir_all(odd.join("ws")).is_err() {
        return;
    }
    std::fs::write(odd.join("ws").join("a.txt"), "one\n").expect("a workspace file");
    std::os::unix::fs::symlink(&odd, s.at("link")).expect("a link to it");
    let probe = ("DELEGATION_KIT_FOREIGN_ADAPTERS", ["bash", "-c", "git rev-parse --git-dir 2>&1; true"].iter().map(|w| format!("ro={}", w)).collect());
    let r = run_with(&s, &s.abs("link/ws"), &[], &[probe]);
    assert_eq!(r.code, Some(0), "{}{}", r.stdout, r.stderr);
    let report = std::fs::read_to_string(s.at("src/.tmp/foreign/k/report.txt")).expect("the report");
    assert!(report.contains("not a git repository"), "the ceiling stops at the workspace's parent: {}", report);
    assert_shape(&run(&s, &s.abs("link/absent"), &[]), "/h\\xffk/absent is not a readable directory");
}

// spec: delegation-kit/SPEC.md §Testing — a gzip file storing `size` bytes uncompressed, its CRC-32
// that of RFC 1952 section 8
fn stored_gzip(size: usize) -> Vec<u8> {
    let body = vec![b'x'; size];
    let mut out = b"\x1f\x8b\x08\0\0\0\0\0\0\xff".to_vec();
    let mut blocks = body.chunks(0xffff).peekable();
    while let Some(b) = blocks.next() {
        let len = b.len() as u16;
        out.push(u8::from(blocks.peek().is_none()));
        out.extend(len.to_le_bytes().into_iter().chain((!len).to_le_bytes()));
        out.extend(b);
    }
    let crc = !body.iter().fold(!0u32, |c, b| (0..8).fold(c ^ u32::from(*b), |c, _| if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 }));
    out.extend(crc.to_le_bytes().into_iter().chain((size as u32).to_le_bytes()));
    out
}

// spec: delegation-kit/SPEC.md §Layout and configuration — the inflate cap reaches the scan in MiB from
// the caller's knob, and a value off its range runs nothing
#[test]
fn the_inflate_cap_is_the_configured_one() {
    let s = Scratch::new("cap");
    std::fs::write(s.at("src/terms.list"), "acmecorp\n").expect("a term list");
    std::fs::write(s.at("ws/big.gz"), stored_gzip((1 << 20) + 1)).expect("a stream one byte over a MiB");
    let lists = ("DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS", vec!["ro=terms.list".to_string()]);
    let at = |mib: &str| run_with(&s, &s.abs("ws"), &[("DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB", mib.to_string())], std::slice::from_ref(&lists));
    let r = at("1");
    assert_eq!(r.code, Some(2), "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.ends_with("sent=none commit=- -> FAILED (outbound: 1 hit(s), see outbound.txt)\n"), "{}", r.stdout);
    let records = std::fs::read_to_string(s.at("src/.tmp/foreign/k/outbound.txt")).expect("the records");
    assert_eq!(records, "file:big.gz: gzip (over DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB)\n");
    let r = at("2");
    assert_eq!(r.code, Some(0), "{}{}", r.stdout, r.stderr);
    let r = at("0");
    assert!(r.code == Some(2) && r.stdout.contains(" budget=- ") && r.stdout.contains("DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB must be an integer from 1 to 4095"), "{}{}", r.stdout, r.stderr);
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the usage producer's write is the caller's:
// before the spawn it fails the run with nothing spawned, after a failed turn it joins that turn's
// reason, with no extractor configured
#[test]
fn a_usage_producer_writing_into_the_workspace_fails_the_run() {
    let s = Scratch::new("producer");
    let ws = s.abs("ws");
    let words = |w: &[&str]| w.iter().map(|w| format!("ro={}", w)).collect::<Vec<String>>();
    let usage = ("DELEGATION_KIT_FOREIGN_USAGE", words(&[&s.abs("usage.txt")]));
    let before = words(&["bash", "-c", &format!("echo x > '{}/p.txt'", ws)]);
    let r = run_with(&s, &ws, &[], &[usage.clone(), ("DELEGATION_KIT_FOREIGN_USAGE_CMD", before)]);
    assert_eq!(r.code, Some(2), "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.contains(" exit=- ") && r.stdout.ends_with("sent=none commit=- -> FAILED (workspace: usage producer wrote p.txt)\n"), "{}", r.stdout);
    assert!(!s.at("src/.tmp/foreign/k/sent.txt").exists(), "nothing was recorded or spawned");
    let _ = std::fs::remove_file(s.at("ws/p.txt"));
    let after = words(&["bash", "-c", &format!("test -z \"$1\" || echo x > '{}/f.txt'", ws), "-", "@FAILED_RUN@"]);
    let failing = ("DELEGATION_KIT_FOREIGN_ADAPTERS", words(&["bash", "-c", "exit 3"]));
    let r = run_with(&s, &ws, &[], &[usage, ("DELEGATION_KIT_FOREIGN_USAGE_CMD", after), failing]);
    assert_eq!(r.code, Some(2), "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.ends_with("-> FAILED (the adapter exited 3; and workspace: usage producer wrote f.txt)\n"), "{}", r.stdout);
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a raw .lzma stream holding a listed term under
// a dictionary of a whole MiB count stops the send, and one whose dictionary no encoder writes is plain
#[test]
fn a_raw_lzma_stream_stops_the_send() {
    let s = Scratch::new("lzma");
    std::fs::write(s.at("src/terms.list"), "acmecorp\n").expect("a term list");
    let lists = ("DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS", vec!["ro=terms.list".to_string()]);
    let sent = |dictionary: [u8; 4]| {
        let mut stream = vec![0x5d];
        stream.extend(dictionary);
        stream.extend([0xff; 8]);
        stream.extend(b"\x00\x37\x1b\xc8\xb0\x53\x3e\x25\xa8\xd6\x8a\x12\x02\xe2\x06\xfd\xcb\x83\xf7\xec\x28\xe3\xbf\xff\xf3\x54\x40\x00");
        std::fs::write(s.at("ws/list.bin"), stream).expect("a workspace stream");
        run_with(&s, &s.abs("ws"), &[], std::slice::from_ref(&lists))
    };
    let r = sent([0, 0, 0x50, 0]);
    assert_eq!(r.code, Some(2), "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.ends_with("sent=none commit=- -> FAILED (outbound: 1 hit(s), see outbound.txt)\n"), "{}", r.stdout);
    let records = std::fs::read_to_string(s.at("src/.tmp/foreign/k/outbound.txt")).expect("the records");
    assert_eq!(records, "file:list.bin: compressed (lzma)\n");
    let r = sent([0, 0x08, 0, 0]);
    assert_eq!(r.code, Some(0), "{}{}", r.stdout, r.stderr);
}
