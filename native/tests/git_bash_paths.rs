// spec: guard-kit/SPEC.md §The generic ruleset — a path under the temp directory answers alike in the
// spelling the host gives it and in the two Git Bash adds on Windows, `/tmp/…` and `/<drive>/…`

mod common;

use std::path::Path;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

fn git(at: &Path, args: &[&str]) {
    let done = common::without_git_env("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
        .output()
        .expect("cannot run git");
    assert!(done.status.success(), "git {:?}: {}", args, String::from_utf8_lossy(&done.stderr));
}

fn slashed(p: &Path) -> String {
    p.display().to_string().replace('\\', if cfg!(windows) { "/" } else { "\\" })
}

fn verdict(top: &Path, powershell: bool, command: &str) -> (String, String) {
    let done = common::scrubbed(BIN)
        .arg("--guard-verdict")
        .args(powershell.then_some("--powershell"))
        .args(["--", command])
        .current_dir(top.join("repo"))
        .env("GUARD_KIT_KNOB_FILE", top.join("guard.knobs"))
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
        .output()
        .expect("cannot run the binary under test");
    let out = String::from_utf8_lossy(&done.stdout);
    let class = out.lines().next().unwrap_or_default().to_string();
    (class, format!("{}{}", out, String::from_utf8_lossy(&done.stderr)))
}

#[cfg(unix)]
fn link(target: &Path, at: &Path) -> bool {
    std::os::unix::fs::symlink(target, at).is_ok()
}

#[cfg(windows)]
fn link(target: &Path, at: &Path) -> bool {
    std::os::windows::fs::symlink_file(target, at).is_ok()
}

// spec: guard-kit/SPEC.md §Testing — a checkout, a linked work tree holding unsaved work and a listed
// download root, side by side in the temp directory; the checkout is the call's own
#[test]
fn a_path_under_the_temp_directory_answers_alike_in_each_spelling() {
    let top = common::scratch::temp(format!("git-bash-paths-{}", std::process::id()));
    let repo = top.join("repo");
    std::fs::create_dir_all(&repo).expect("the checkout");
    std::fs::create_dir_all(top.join("drop")).expect("the download root");
    std::fs::write(repo.join("kept.md"), "kept\n").expect("a tracked file");
    std::fs::write(top.join("drop/a.json"), "{}\n").expect("a download");
    std::fs::write(top.join("outside.md"), "outside\n").expect("a file outside the checkout");
    std::fs::write(top.join("guard.knobs"), format!("GUARD_KIT_UNTRUSTED_ROOTS[] = {}/drop\n", slashed(&top))).expect("the knob file");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "kept.md"]);
    git(&repo, &["commit", "-q", "-m", "first"]);
    git(&repo, &["worktree", "add", "-q", "--detach", "../wt"]);
    std::fs::write(top.join("wt/unsaved.md"), "unsaved\n").expect("the unsaved work");
    let linked = link(&top.join("outside.md"), &repo.join("out.md"));

    let native = slashed(&top);
    let under = slashed(top.strip_prefix(std::env::temp_dir()).expect("the scratch lies in the temp directory"));
    let mounted = format!("/tmp/{}", under);
    let mounts = cfg!(windows) || Path::new(&mounted).exists();
    let mut spellings = vec![native.clone()];
    if mounts {
        spellings.push(mounted.clone());
    }
    if cfg!(windows) {
        let (drive, rest) = native.split_once(':').expect("a path on a drive");
        spellings.push(format!("/{}{}", drive.to_ascii_lowercase(), rest));
    }
    let granted = verdict(&top, false, &format!("cat {}/repo/kept.md", native)).0;
    for at in &spellings {
        for (command, class, says) in [
            ("rm -rf @/wt", "block", ""),
            ("rm -rf @/repo", "block", ""),
            ("cd @ && rm -rf wt", "block", ""),
            ("cat @/drop/a.json", "block", "@/drop/a.json"),
            ("cd @/drop && cat a.json", "block", "a.json"),
            ("cat @/outside.md", "fallthrough", ""),
            ("cat @/repo/../outside.md", "fallthrough", ""),
            ("cat @/repo/out.md", "fallthrough", ""),
        ] {
            if command.contains("out.md") && !linked {
                continue;
            }
            let asked = command.replace('@', at);
            let (answer, text) = verdict(&top, false, &asked);
            assert_eq!(answer, class, "{}: {}", asked, text);
            assert!(text.contains(&says.replace('@', at)), "{}: {}", asked, text);
        }
        // spec: guard-kit/SPEC.md §The generic ruleset — the grant compares a path as spelled, so on Windows a
        // short temp name or a lower-case drive withholds it, and the `/tmp` spelling answers as the host's own
        let answer = verdict(&top, false, &format!("cat {}/repo/kept.md", at)).0;
        let withheld = cfg!(windows) && *at != mounted && answer == "fallthrough";
        assert!(answer == granted || withheld, "{}: {} against {}", at, answer, granted);
    }
    // spec: guard-kit/SPEC.md §The generic ruleset — the grant wants the path inside the checkout as spelled
    // and where it lands, so under a temp directory that is a link, macOS's own, the read is left to a prompt
    let plain = top.canonicalize().is_ok_and(|real| real == *top);
    assert!(cfg!(windows) || granted == if plain { "allow" } else { "fallthrough" }, "{}", granted);

    for (path, class) in [(&native, "block"), (&mounted, if cfg!(windows) || !mounts { "fallthrough" } else { "block" })] {
        let asked = format!("Remove-Item -Recurse -Force {}/wt", path);
        let (answer, text) = verdict(&top, true, &asked);
        assert_eq!(answer, class, "{}: {}", asked, text);
    }
}

// spec: guard-kit/SPEC.md §Testing — the case above once more, its temp directory reached through a link
#[cfg(unix)]
#[test]
fn a_linked_temp_directory_answers_alike_too() {
    let top = common::scratch::temp("linked-temp");
    std::fs::create_dir_all(top.join("real")).expect("the temp directory");
    assert!(link(&top.join("real"), &top.join("linked")), "no link to the temp directory");
    let done = common::command(std::env::current_exe().expect("a running test has an executable"))
        .args(["a_path_under_the_temp_directory_answers_alike_in_each_spelling", "--exact"])
        .env("TMPDIR", top.join("linked"))
        .output()
        .expect("the test binary re-runs");
    let out = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success() && out.contains("1 passed"), "{}{}", out, String::from_utf8_lossy(&done.stderr));
}
