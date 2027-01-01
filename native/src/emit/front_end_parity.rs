// spec: gate-sdk/SPEC.md §run-gates — the front-end parity oracle, an `Arm::Run` member: the
// contract is the 0/1/2/3 split — identical, divergent, refused, could not run — which `Arm::Emit`
// cannot carry
use crate::exit;
use crate::proc::{self, ChildEnv, Completed};
use crate::programs::{self, Program};
use crate::walk;
use std::path::{Path, PathBuf};

// spec: gate-sdk/SPEC.md §run-gates — the arm resolves the tmp dir its run scratch lies in and no
// other knob: every value a case needs it writes into that case's own scratch repository or environment
pub const KNOBS: &[&str] = &["GATE_SDK_RUN_SCRATCH_DIR"];

const NAME: &str = "run-front-end-parity";
const VERDICT: &str = "FRONT-END-PARITY";

// spec: gate-sdk/SPEC.md §run-gates — one corpus member: what the case sets up, and what the bash
// stub must print for the case to exercise what its name says. `{case}` in a variable is the case
// repository's absolute path, and `{leaf}` in the text its last component.
struct Case {
    name: &'static str,
    in_repo: bool,
    start: &'static str,
    nested: Nested,
    argv: &'static [&'static str],
    env: &'static [(&'static str, &'static str)],
    files: &'static [(&'static str, &'static str)],
    runnable_bin: bool,
    stdin: &'static str,
    expect_code: i32,
    expect_text: &'static str,
    expect_stdout: Stdout,
    linked: Linked,
    project_bin: bool,
}

// spec: gate-sdk/SPEC.md §run-gates — what a case holds the bash stub's stdout to, beside the text
// it must carry: the absent-binary `--hook` decline owes one `systemMessage` envelope, and every
// other fail-open path owes none
#[derive(Clone, Copy, PartialEq)]
enum Stdout {
    Unchecked,
    Empty,
    SystemMessage,
}

impl Stdout {
    fn label(self) -> &'static str {
        match self {
            Stdout::Unchecked => "unchecked",
            Stdout::Empty => "empty",
            Stdout::SystemMessage => "one systemMessage envelope",
        }
    }

    fn holds(self, out: &[u8]) -> bool {
        match self {
            Stdout::Unchecked => true,
            Stdout::Empty => out.is_empty(),
            Stdout::SystemMessage => {
                let text = String::from_utf8_lossy(out);
                let Some(line) = text.strip_suffix('\n').filter(|l| !l.contains('\n')) else {
                    return false;
                };
                match serde_json::from_str::<serde_json::Value>(line) {
                    Ok(serde_json::Value::Object(o)) => {
                        o.len() == 1
                            && o.get("systemMessage")
                                .and_then(|v| v.as_str())
                                .is_some_and(|m| !m.is_empty())
                    }
                    _ => false,
                }
            }
        }
    }
}

// spec: gate-sdk/SPEC.md §run-gates — whether the case runs from a hand-built linked worktree, and
// whether its main checkout carries a runnable binary at the default path
#[derive(Clone, Copy, PartialEq)]
enum Linked {
    No,
    MainBin,
    MainBare,
}

// spec: gate-sdk/SPEC.md §run-gates — what `sub/.git` holds beneath the case's repository: the
// shapes git skips at exit 0, and as controls a valid repository, reached directly or through
// each indirection the corpus names, an indirect one naming a sibling `store`
#[derive(Clone, Copy, PartialEq)]
enum Nested {
    None,
    EmptyDir,
    GarbageHead,
    Repo,
    BorrowedGitDir,
    BorrowedTree,
    LostTree,
    DanglingLink,
    Gitfile,
    RepoLink,
    GitfileViaLink,
    GitfileLinkThenParent,
    GitfileLinkParentFoldsToDir,
    StartViaLink,
}

const ABSENT: &str = "is absent or not executable";
const SKIPPED: &str = "run-gates: git skipped the repository a .git entry marks";
// spec: gate-sdk/SPEC.md §run-gates — a directory beside the case repositories, inside none
const PLAIN: &str = "../plain";
const DEEP: &str = "sub/deep";
const VIA_DEEP: &str = "via/deep";
const ABOVE: &[(&str, &str)] = &[("GIT_WORK_TREE", "../..")];
const CEILING: &str = "GIT_CEILING_DIRECTORIES";
const LOCAL: &str = "scripts/gate-sdk-config.local.knobs";
const TRACKED: &str = "scripts/gate-sdk-config.knobs";
const LOCK: &str = "checkwright.lock";
// harness-binding: the project directory the shipped harness names to its hooks
const PROJECT_ENV: &str = "CLAUDE_PROJECT_DIR";
const FROM_CLONE: &str = "GATE_SDK_NATIVE_BIN=from-clone/gates\n";
const HOOK: &[&str] = &["--hook", "escalation-guard"];
// spec: gate-sdk/SPEC.md §The harness-integration arm — the project's binary, looked for by its own path
const THE_PROJECTS: &str = "/native/target/release/checkwright-gates";
const CRATE: &str = "native/Cargo.toml";

const fn absent(
    name: &'static str,
    env: &'static [(&'static str, &'static str)],
    files: &'static [(&'static str, &'static str)],
    expect_text: &'static str,
) -> Case {
    Case {
        name,
        in_repo: true,
        start: "",
        nested: Nested::None,
        argv: &["--emit", "knob-values"],
        env,
        files,
        runnable_bin: false,
        stdin: "",
        expect_code: exit::TOOL,
        expect_text,
        expect_stdout: Stdout::Unchecked,
        linked: Linked::No,
        project_bin: false,
    }
}

const fn grammar(
    name: &'static str,
    argv: &'static [&'static str],
    expect_code: i32,
    expect_text: &'static str,
) -> Case {
    Case {
        name,
        in_repo: true,
        start: "",
        nested: Nested::None,
        argv,
        env: &[],
        files: &[],
        runnable_bin: true,
        stdin: "",
        expect_code,
        expect_text,
        expect_stdout: Stdout::Unchecked,
        linked: Linked::No,
        project_bin: false,
    }
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — a call from `sub`, the enclosing repository being the
// project the harness names, where the call's own repository names a binary of its own
const fn elsewhere(
    name: &'static str,
    nested: Nested,
    argv: &'static [&'static str],
    expect_code: i32,
    expect_stdout: Stdout,
    expect_text: &'static str,
) -> Case {
    Case {
        start: "sub",
        nested,
        argv,
        stdin: QUESTION,
        env: &[(PROJECT_ENV, "{case}")],
        expect_code,
        expect_stdout,
        ..absent(name, &[], &[("sub/scripts/gate-sdk-config.knobs", FROM_CLONE), ("tree/scripts/gate-sdk-config.knobs", FROM_CLONE)], expect_text)
    }
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — a call git answers no work tree for, the project the
// harness names carrying the running binary at its default path
const fn away(
    name: &'static str,
    start: &'static str,
    nested: Nested,
    files: &'static [(&'static str, &'static str)],
) -> Case {
    Case {
        start,
        nested,
        argv: &["--hook", "shell-guard"],
        stdin: FORCED_PUSH,
        env: &[(PROJECT_ENV, "{case}")],
        expect_code: exit::HOOK_BLOCK,
        expect_stdout: Stdout::Empty,
        project_bin: true,
        ..absent(name, &[], files, "[force_push]")
    }
}

const fn nested(
    name: &'static str,
    nested: Nested,
    env: &'static [(&'static str, &'static str)],
    expect_code: i32,
    expect_text: &'static str,
) -> Case {
    Case {
        name,
        in_repo: true,
        start: DEEP,
        nested,
        argv: &["--emit", "knob-values"],
        env,
        files: &[],
        runnable_bin: false,
        stdin: "",
        expect_code,
        expect_text,
        expect_stdout: Stdout::Unchecked,
        linked: Linked::No,
        project_bin: false,
    }
}

const QUESTION: &str ="{\"tool_input\":{\"to\":\"main\",\"message\":\"Question only\"}}\n";
const FORCED_PUSH: &str = "{\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"git push --force\"}}\n";
const STATUS: &str = "{\"model\":{\"display_name\":\"Parity\"}}\n";
const ESCALATION_ADVICE: &str = "Options Recommendation Evidence";

// spec: gate-sdk/SPEC.md §run-gates — the corpus: each exit path, each precedence tier of
// `GATE_SDK_NATIVE_BIN`, a backslash-rooted value, each residual-grammar form, forwarded stdin,
// the linked-worktree resolution on a hand-built layout, and the nested repository git skips
const CORPUS: &[Case] = &[
    Case {
        name: "outside a repository",
        in_repo: false,
        start: "",
        nested: Nested::None,
        argv: &["--emit", "knob-values"],
        env: &[],
        files: &[],
        runnable_bin: false,
        stdin: "",
        expect_code: exit::REFUSED,
        expect_text: "run-gates: not inside a git repository",
        expect_stdout: Stdout::Unchecked,
        linked: Linked::No,
        project_bin: false,
    },
    Case {
        name: "a repository git refuses",
        in_repo: false,
        start: "",
        nested: Nested::None,
        argv: &["--emit", "knob-values"],
        env: &[],
        files: &[(".git", "gitdir: absent\n")],
        runnable_bin: false,
        stdin: "",
        expect_code: exit::TOOL,
        expect_text: "run-gates: git refuses the repository marked here",
        expect_stdout: Stdout::Unchecked,
        linked: Linked::No,
        project_bin: false,
    },
    Case {
        name: "a repository git refuses above a relative ceiling git ignores",
        in_repo: false,
        start: "sub",
        nested: Nested::None,
        argv: &["--emit", "knob-values"],
        env: &[(CEILING, "..")],
        files: &[(".git", "gitdir: absent\n")],
        runnable_bin: false,
        stdin: "",
        expect_code: exit::TOOL,
        expect_text: "run-gates: git refuses the repository marked here",
        expect_stdout: Stdout::Unchecked,
        linked: Linked::No,
        project_bin: false,
    },
    Case {
        name: "a repository git refuses, leading --hook",
        in_repo: false,
        start: "",
        nested: Nested::None,
        argv: &["--hook", "escalation-guard"],
        env: &[],
        files: &[(".git", "gitdir: absent\n")],
        runnable_bin: false,
        stdin: QUESTION,
        expect_code: 0,
        expect_text: "run-gates: git refuses the repository marked here",
        expect_stdout: Stdout::SystemMessage,
        linked: Linked::No,
        project_bin: false,
    },
    nested("an empty nested .git directory git skips", Nested::EmptyDir, &[], exit::TOOL, SKIPPED),
    Case {
        name: "an empty nested .git directory git skips, leading --hook",
        argv: &["--hook", "escalation-guard"],
        stdin: QUESTION,
        expect_stdout: Stdout::SystemMessage,
        ..nested("", Nested::EmptyDir, &[], 0, SKIPPED)
    },
    nested("a nested .git holding a garbage HEAD git skips", Nested::GarbageHead, &[], exit::TOOL, SKIPPED),
    nested(
        "an empty nested .git directory under a GIT_DIR, which discovers nothing",
        Nested::EmptyDir,
        &[("GIT_DIR", "../../.git")],
        exit::TOOL,
        ABSENT,
    ),
    nested("a valid nested repository, the control", Nested::Repo, &[], exit::TOOL, ABSENT),
    nested("a valid nested repository a GIT_WORK_TREE above it selects", Nested::Repo, ABOVE, exit::TOOL, ABSENT),
    nested(
        "a nested CRLF gitfile naming the repository a GIT_WORK_TREE above it selects",
        Nested::Gitfile,
        ABOVE,
        exit::TOOL,
        ABSENT,
    ),
    absent("binary absent, leading --emit", &[], &[], ABSENT),
    absent(
        "binary absent under a lock recording an untracked binary, which names the fetch",
        &[],
        &[(LOCK, "{\r\n  \"binary\": \"untracked\",\r\n  \"version\": \"9.8.7\"\r\n}\r\n")],
        "could not run. Fetch it: re-run init with CHECKWRIGHT_VERSION=9.8.7 set before the one-line install",
    ),
    absent(
        "binary absent under a lock recording no mode, which names the restore, a crate beside it",
        &[],
        &[(LOCK, "{\n  \"version\": \"9.8.7\"\n}\n"), (CRATE, "")],
        "could not run. Restore it: git checkout the path GATE_SDK_NATIVE_BIN names, or re-run init with CHECKWRIGHT_VERSION=9.8.7 set before the one-line install",
    ),
    absent(
        "binary absent under a lock holding conflict markers, whose last version is named",
        &[],
        &[(LOCK, "{\n  \"binary\": \"untracked\",\n<<<<<<< ours\n  \"version\": \"9.8.6\"\n=======\n  \"version\": \"9.8.7\"\n>>>>>>> theirs\n}\n"), (CRATE, "")],
        "could not run. Fetch it: re-run init with CHECKWRIGHT_VERSION=9.8.7 set before the one-line install",
    ),
    absent(
        "binary absent under a lock opening with a byte-order mark",
        &[],
        &[(LOCK, "\u{feff}{\n  \"version\": \"9.8.7\"\n}\n"), (CRATE, "")],
        "could not run. Restore it: git checkout the path GATE_SDK_NATIVE_BIN names, or re-run init with CHECKWRIGHT_VERSION=9.8.7 set before the one-line install",
    ),
    absent(
        "binary absent under a lock recording no version, no crate beside it, which names the placement",
        &[],
        &[(LOCK, "{\n  \"files\": {}\n}\n")],
        "could not run. Place it: put a released gate binary at the path GATE_SDK_NATIVE_BIN names",
    ),
    absent(
        "binary absent beside the crate with no lock, which names the build",
        &[],
        &[(CRATE, "")],
        "could not run. Build it: bash gate-sdk/bin/build-native.sh",
    ),
    absent(
        "binary absent beside a crate GATE_SDK_NATIVE_CRATE names, its trailing slash stripped",
        &[("GATE_SDK_NATIVE_CRATE", "own/crate/")],
        &[("own/crate/Cargo.toml", "")],
        "could not run. Build it: bash gate-sdk/bin/build-native.sh",
    ),
    Case {
        name: "binary absent under a tracked lock, leading --hook",
        argv: &["--hook", "escalation-guard"],
        expect_code: 0,
        expect_stdout: Stdout::SystemMessage,
        ..absent("", &[], &[(LOCK, "{\n  \"version\": \"9.8.7\"\n}\n")], "allowed. Restore it: git checkout")
    },
    Case {
        name: "binary absent under an untracked lock, leading --hook",
        argv: &["--hook", "escalation-guard"],
        expect_code: 0,
        expect_stdout: Stdout::SystemMessage,
        ..absent("", &[], &[(LOCK, "{\n  \"binary\": \"untracked\",\n  \"version\": \"9.8.7\"\n}\n")], "CHECKWRIGHT_VERSION=9.8.7")
    },
    Case {
        name: "binary absent, leading --hook",
        argv: &["--hook", "escalation-guard"],
        expect_code: 0,
        expect_stdout: Stdout::SystemMessage,
        ..absent("", &[], &[], ABSENT)
    },
    Case {
        name: "binary absent, leading --HOOK, which is no fail-open name",
        argv: &["--HOOK", "escalation-guard"],
        expect_stdout: Stdout::Empty,
        ..absent("", &[], &[], ABSENT)
    },
    Case {
        name: "binary absent, leading --statusline",
        argv: &["--statusline"],
        expect_code: 0,
        expect_stdout: Stdout::Empty,
        ..absent("", &[], &[], ABSENT)
    },
    absent(
        "GATE_SDK_NATIVE_BIN from the environment",
        &[("GATE_SDK_NATIVE_BIN", "from-env/gates")],
        &[
            (LOCAL, "GATE_SDK_NATIVE_BIN=from-local/gates\n"),
            (TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n"),
        ],
        "./from-env/gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN from the local overlay",
        &[],
        &[
            (
                LOCAL,
                "# GATE_SDK_NATIVE_BIN=commented/gates\ngate_sdk_native_bin=other-case/gates\n \t GATE_SDK_NATIVE_BIN \t= from-local/gates \t\n",
            ),
            (TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n"),
        ],
        "./from-local/gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN from the tracked knob file",
        &[],
        &[(TRACKED, "GATE_SDK_GATES_DIR=scripts\nGATE_SDK_NATIVE_BIN=from-tracked/gates")],
        "./from-tracked/gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN from a tracked knob file opening with a byte-order mark, its lines CRLF",
        &[],
        &[(TRACKED, "\u{feff}GATE_SDK_NATIVE_BIN = from-tracked/gates \r\nGATE_SDK_GATES_DIR = scripts\r\n")],
        "but ./from-tracked/gates is absent",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN empty in a CRLF overlay, falling through to a CRLF tracked file",
        &[],
        &[
            (LOCAL, "# local\r\n\r\nGATE_SDK_NATIVE_BIN =\r\n"),
            (TRACKED, "# tracked\r\n\r\nGATE_SDK_NATIVE_BIN = from-tracked/gates\r\n"),
        ],
        "but ./from-tracked/gates is absent",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN from a GATE_SDK_KNOB_FILE override",
        &[("GATE_SDK_KNOB_FILE", "alt.knobs")],
        &[
            ("alt.knobs", "GATE_SDK_NATIVE_BIN=from-override/gates\n"),
            (TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n"),
        ],
        "./from-override/gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN from a GATE_SDK_LOCAL_KNOB_FILE override",
        &[("GATE_SDK_LOCAL_KNOB_FILE", "alt.local.knobs")],
        &[
            ("alt.local.knobs", "GATE_SDK_NATIVE_BIN=from-local-override/gates\n"),
            (LOCAL, "GATE_SDK_NATIVE_BIN=from-local/gates\n"),
            (TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n"),
        ],
        "./from-local-override/gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN past a GATE_SDK_LOCAL_KNOB_FILE naming an absent file",
        &[("GATE_SDK_LOCAL_KNOB_FILE", "absent.local.knobs")],
        &[
            (LOCAL, "GATE_SDK_NATIVE_BIN=from-local/gates\n"),
            (TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n"),
        ],
        "./from-tracked/gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN past the overlay under GATE_SDK_KNOB_OVERLAYS=off",
        &[("GATE_SDK_KNOB_OVERLAYS", "off")],
        &[
            (LOCAL, "GATE_SDK_NATIVE_BIN=from-local/gates\n"),
            (TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n"),
        ],
        "./from-tracked/gates",
    ),
    absent(
        "the unread overlay setting GATE_SDK_NATIVE_BIN named under GATE_SDK_KNOB_OVERLAYS=off",
        &[("GATE_SDK_KNOB_OVERLAYS", "off")],
        &[(LOCAL, "GATE_SDK_NATIVE_BIN=from-local/gates\n")],
        "help: GATE_SDK_KNOB_OVERLAYS=off skips scripts/gate-sdk-config.local.knobs, which sets GATE_SDK_NATIVE_BIN",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN from the overlay under GATE_SDK_KNOB_OVERLAYS=Off, the match being case-sensitive",
        &[("GATE_SDK_KNOB_OVERLAYS", "Off")],
        &[
            (LOCAL, "GATE_SDK_NATIVE_BIN=from-local/gates\n"),
            (TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n"),
        ],
        "./from-local/gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN from a GATE_SDK_GATES_DIR knob directory",
        &[("GATE_SDK_GATES_DIR", "cfg")],
        &[
            ("cfg/gate-sdk-config.knobs", "GATE_SDK_NATIVE_BIN=from-gates-dir/gates\n"),
            (TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n"),
        ],
        "./from-gates-dir/gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN rooted by a leading backslash, taking no prefix",
        &[("GATE_SDK_NATIVE_BIN", "\\from-env\\gates")],
        &[],
        "but \\from-env\\gates is absent",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN defaulted",
        &[],
        &[],
        "./native/target/release/checkwright-gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN empty in the overlay, falling through to the tracked file",
        &[],
        &[
            (LOCAL, "GATE_SDK_NATIVE_BIN=\n"),
            (TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n"),
        ],
        "./from-tracked/gates",
    ),
    absent(
        "GATE_SDK_NATIVE_BIN empty everywhere, taking the default",
        &[("GATE_SDK_NATIVE_BIN", "")],
        &[(LOCAL, "GATE_SDK_NATIVE_BIN=\n"), (TRACKED, "GATE_SDK_NATIVE_BIN= \n")],
        "./native/target/release/checkwright-gates",
    ),
    grammar("-h", &["-h"], 0, "usage: --run"),
    grammar("--help", &["--help"], 0, "usage: --run"),
    grammar("--only <name>", &["--only", "check-x"], exit::REFUSED, "scripts/gates.list"),
    grammar("--for <path>", &["--for", "README.md"], exit::REFUSED, "scripts/gates.list"),
    grammar("--", &["--"], exit::REFUSED, "scripts/gates.list"),
    grammar("-- <dir>", &["--", "elsewhere", "ignored"], exit::REFUSED, "elsewhere/gates.list"),
    grammar("no argument", &[], exit::REFUSED, "scripts/gates.list"),
    grammar("a bare positional", &["positional", "ignored"], exit::REFUSED, "positional/gates.list"),
    grammar(
        "a leading --emit <arm>",
        &["--emit", "knob-values", "GATE_SDK_NATIVE_BIN"],
        0,
        "GATE_SDK_NATIVE_BIN\tscalar",
    ),
    Case {
        name: "GATE_SDK_PROJECT passed through to the binary unchanged",
        env: &[("GATE_SDK_PROJECT", "relative/project")],
        ..grammar("", &["--emit", "knob-values", "GATE_SDK_NATIVE_BIN"], exit::REFUSED, "GATE_SDK_PROJECT names 'relative/project'")
    },
    Case {
        name: "stdin forwarded to --hook <name>",
        stdin: QUESTION,
        ..grammar("", &["--hook", "escalation-guard"], 0, ESCALATION_ADVICE)
    },
    Case {
        name: "linked worktree, --hook through the main checkout's binary",
        argv: &["--hook", "escalation-guard"],
        stdin: QUESTION,
        expect_code: 0,
        linked: Linked::MainBin,
        ..absent("", &[], &[], ESCALATION_ADVICE)
    },
    Case {
        name: "linked worktree, --emit refusing to copy onto an unignored door path",
        linked: Linked::MainBin,
        ..absent("", &[], &[], "is not gitignored here")
    },
    Case {
        name: "linked worktree, --emit through a copy of the main checkout's binary",
        argv: &["--emit", "knob-values", "GATE_SDK_NATIVE_BIN"],
        expect_code: 0,
        linked: Linked::MainBin,
        ..absent("", &[], &[(".gitignore", "native/target/\n")], "GATE_SDK_NATIVE_BIN\tscalar")
    },
    Case {
        name: "linked worktree, both binaries absent, --hook declining",
        argv: &["--hook", "escalation-guard"],
        stdin: QUESTION,
        expect_code: 0,
        expect_stdout: Stdout::SystemMessage,
        linked: Linked::MainBare,
        ..absent("", &[], &[], ABSENT)
    },
    elsewhere("--hook in a repository that is not the named project, its knob file naming a binary", Nested::Repo, HOOK, 0, Stdout::SystemMessage, THE_PROJECTS),
    elsewhere("--hook under a .git file naming the project's git directory", Nested::BorrowedGitDir, HOOK, 0, Stdout::SystemMessage, THE_PROJECTS),
    elsewhere("--hook in a repository whose core.worktree names a project subdirectory", Nested::BorrowedTree, HOOK, 0, Stdout::SystemMessage, THE_PROJECTS),
    elsewhere("--statusline in a repository that is not the named project", Nested::Repo, &["--statusline"], 0, Stdout::Empty, THE_PROJECTS),
    Case {
        name: "--hook in a subdirectory of the named project",
        env: &[(PROJECT_ENV, "{case}/sub")],
        ..elsewhere("", Nested::None, HOOK, 0, Stdout::SystemMessage, "{leaf}/native/target/release/checkwright-gates")
    },
    Case {
        name: "--hook in that repository, the named project absent",
        env: &[(PROJECT_ENV, "/no such project")],
        ..elsewhere("", Nested::Repo, HOOK, 0, Stdout::SystemMessage, "but /no such project/native/target/release/checkwright-gates")
    },
    Case {
        name: "--hook in a repository the named project is",
        argv: &["--hook", "escalation-guard"],
        stdin: QUESTION,
        env: &[(PROJECT_ENV, "{case}")],
        expect_code: 0,
        expect_stdout: Stdout::SystemMessage,
        ..absent("", &[], &[(TRACKED, "GATE_SDK_NATIVE_BIN=from-tracked/gates\n")], "{leaf}/from-tracked/gates")
    },
    away("--hook in a plain directory, a project named", PLAIN, Nested::None, &[]),
    away("--hook in a repository git refuses, a project named", "sub", Nested::None, &[("sub/.git", "gitdir: absent\n")]),
    away("--hook in a nested repository git skips, a project named", "sub", Nested::EmptyDir, &[]),
    away("--hook in a repository whose core.worktree is absent, a project named", "sub", Nested::LostTree, &[]),
    Case {
        argv: &["--statusline"],
        stdin: STATUS,
        expect_code: 0,
        expect_stdout: Stdout::Unchecked,
        expect_text: "parity",
        ..away("--statusline in a plain directory, a project named", PLAIN, Nested::None, &[])
    },
    Case {
        env: &[(PROJECT_ENV, "/no such project")],
        expect_code: 0,
        expect_stdout: Stdout::SystemMessage,
        expect_text: "but /no such project/native/target/release/checkwright-gates",
        ..away("--hook in a plain directory, the named project absent", PLAIN, Nested::None, &[])
    },
    Case {
        env: &[(PROJECT_ENV, "..")],
        expect_code: 0,
        expect_stdout: Stdout::SystemMessage,
        expect_text: "CLAUDE_PROJECT_DIR names '..', which is not an absolute path",
        ..away("--hook, the project named by a relative path", "sub", Nested::Repo, &[])
    },
    Case {
        argv: &["--statusline"],
        stdin: STATUS,
        env: &[(PROJECT_ENV, "..")],
        expect_code: 0,
        expect_text: "CLAUDE_PROJECT_DIR names '..', which is not an absolute path",
        ..away("--statusline, the project named by a relative path", "sub", Nested::Repo, &[])
    },
    elsewhere("another arm in a repository that is not the named project", Nested::Repo, &["--emit", "knob-values"], exit::TOOL, Stdout::Unchecked, "./from-clone/gates"),
];

const UNIX_CORPUS: &[Case] = &[
    nested("a dangling nested .git symlink git skips", Nested::DanglingLink, &[], exit::TOOL, SKIPPED),
    nested(
        "a nested .git symlink naming the repository a GIT_WORK_TREE above it selects",
        Nested::RepoLink,
        ABOVE,
        exit::TOOL,
        ABSENT,
    ),
    nested(
        "a nested gitfile through a symlinked directory naming the selected repository",
        Nested::GitfileViaLink,
        ABOVE,
        exit::TOOL,
        ABSENT,
    ),
    nested(
        "a nested gitfile naming the selected repository as a symlink's physical parent",
        Nested::GitfileLinkThenParent,
        ABOVE,
        exit::TOOL,
        ABSENT,
    ),
    nested(
        "a nested gitfile whose symlink's physical parent folds lexically to a directory",
        Nested::GitfileLinkParentFoldsToDir,
        ABOVE,
        exit::TOOL,
        ABSENT,
    ),
    Case {
        name: "a starting directory reached through a symlink, its repository selected from above",
        start: VIA_DEEP,
        ..nested("", Nested::StartViaLink, ABOVE, exit::TOOL, ABSENT)
    },
];

fn corpus() -> Vec<&'static Case> {
    let unix: &[Case] = if cfg!(unix) { UNIX_CORPUS } else { &[] };
    CORPUS.iter().chain(unix).collect()
}

pub fn run(args: &[String]) -> i32 {
    if let Some(a) = args.first() {
        eprintln!("{}: unknown argument: {}; usage: --run-front-end-parity", NAME, a);
        return exit::USAGE;
    }
    match check() {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!(
                "{}: {} — the check could not run; treating as failure (not clean)",
                NAME, e
            );
            exit::TOOL
        }
    }
}

fn check() -> Result<bool, String> {
    let here = walk::cwd()?;
    let sdk = PathBuf::from(walk::abs_against(&here, walk::sdk_root().trim_end_matches('/')));
    let stub = walk::child(&sdk, "bin/run-gates.sh");
    let twin = walk::child(&sdk, "bin/run-gates.ps1");
    for f in [&stub, &twin] {
        if !f.is_file() {
            return Err(format!("{} is not a file", f.display()));
        }
    }
    let hosts = twin_hosts();
    for p in std::iter::once(&programs::BASH).chain(hosts.iter()) {
        if !proc::on_path(p) {
            return Err(format!("no {} resolves on PATH", p));
        }
    }
    let exe = forward_slashed(
        crate::proc::self_image()
            .map_err(|e| format!("cannot locate this binary: {}", e))?
            .display()
            .to_string(),
    );
    let held = crate::runner::run_scratch().map_err(|e| e.to_string())?;
    let scratch = scratch_root(&held)?;
    // spec: gate-sdk/SPEC.md §run-gates — every name under a static kit's prefix, plus git's own
    // repository locators, is stripped from both halves' environment: the case sets what it measures
    let scrub = crate::knobs::Scrub::inherited().and_git_locators();
    let unset = scrub.names();
    let mut clean = true;
    let cases = corpus();
    for (i, case) in cases.iter().enumerate() {
        let leaf = format!("case-{:02}", i);
        let dir = scratch.join(&leaf);
        let expect_text = case.expect_text.replace("{leaf}", &leaf);
        let (stub_arg, twin_arg) = prepare(case, &dir, &sdk, &stub, &twin, Path::new(&exe))?;
        let mut ceiling = forward_slashed(scratch.display().to_string());
        let mut set: Vec<(String, String)> = vec![(PROJECT_ENV.to_string(), String::new())];
        for (k, v) in case.env {
            if *k == CEILING {
                ceiling = format!("{}{}{}", v, if cfg!(windows) { ';' } else { ':' }, ceiling);
            } else {
                set.push((k.to_string(), v.replace("{case}", &forward_slashed(dir.display().to_string()))));
            }
        }
        set.push((CEILING.to_string(), ceiling));
        if case.runnable_bin {
            set.push(("GATE_SDK_NATIVE_BIN".to_string(), exe.clone()));
        }
        let start = if case.start.is_empty() { dir.clone() } else { dir.join(case.start) };
        let env = ChildEnv {
            set: &set,
            unset: &unset,
            cwd: Some(&start),
        };
        let mut bash_argv: Vec<&str> = vec![stub_arg.as_str()];
        bash_argv.extend(case.argv);
        let mut twin_argv: Vec<&str> = vec!["-NoProfile", "-NonInteractive", "-File", twin_arg.as_str()];
        twin_argv.extend(case.argv);
        let bash = Transcript::of(&programs::BASH, &bash_argv, case, &env)?;
        if bash.code != case.expect_code
            || !bash.text().contains(&expect_text)
            || !case.expect_stdout.holds(&bash.stdout)
        {
            return Err(format!(
                "case '{}': the bash stub did not do what the case names (want exit {} carrying {:?}, stdout {}), so the corpus exercised nothing\n{}",
                case.name,
                case.expect_code,
                expect_text,
                case.expect_stdout.label(),
                bash.render("bash")
            ));
        }
        for host in &hosts {
            let who = host.name();
            let theirs = Transcript::of(host, &twin_argv, case, &env)?;
            if let Some(diff) = bash.first_difference(&theirs, &who) {
                clean = false;
                println!("{}: FAIL — case '{}' diverges under {}: {}", VERDICT, case.name, who, diff);
                print!("{}{}", bash.render("bash"), theirs.render(&who));
            }
        }
    }
    if clean {
        let names: Vec<String> = hosts.iter().map(|h| h.name()).collect();
        println!(
            "{}: clean — {} cases, both front-ends identical after CRLF becomes LF, the twin under {}",
            VERDICT,
            cases.len(),
            names.join(" and ")
        );
    }
    Ok(clean)
}

// spec: gate-sdk/SPEC.md §run-gates — every PowerShell host the platform ships; `cfg!` rather than
// `#[cfg]` keeps the Windows-only row referenced on every target
fn twin_hosts() -> Vec<Program> {
    if cfg!(windows) {
        vec![programs::PWSH, programs::POWERSHELL]
    } else {
        vec![programs::PWSH]
    }
}

// spec: gate-sdk/SPEC.md §run-gates — a Windows path handed to both halves in the one spelling
// Git-for-Windows bash and PowerShell each read unconverted
fn forward_slashed(p: String) -> String {
    if cfg!(windows) {
        p.replace('\\', "/")
    } else {
        p
    }
}

// spec: gate-sdk/SPEC.md §run-gates — the run scratch as a long-name, prefix-free absolute root: a
// Windows path may arrive in its 8.3 spelling, and the stub and the twin would see two spellings of one
// directory
fn scratch_root(root: &Path) -> Result<PathBuf, String> {
    walk::canonical_path(root).ok_or_else(|| format!("cannot resolve {}", root.display()))
}

// spec: gate-sdk/SPEC.md §run-gates — a case's scratch: a fresh repository vendoring the tree's own
// `gate-sdk/bin/` and `gate-sdk/lib/`, by relative path, absolute from a starting subdirectory;
// an outside case runs the tree's own pair where no repository is, holding only the case's files
fn prepare(
    case: &Case,
    dir: &Path,
    sdk: &Path,
    stub: &Path,
    twin: &Path,
    exe: &Path,
) -> Result<(String, String), String> {
    let start = dir.join(case.start);
    let made = |p: &Path| std::fs::create_dir_all(p).map_err(|e| format!("cannot create {}: {}", p.display(), e));
    if !case.in_repo {
        made(&start)?;
        for (rel, body) in case.files {
            write(&dir.join(rel), body)?;
        }
        return Ok((
            forward_slashed(stub.display().to_string()),
            forward_slashed(twin.display().to_string()),
        ));
    }
    if case.linked == Linked::No {
        git_init(dir)?;
    } else {
        link(dir, case.linked, exe)?;
    }
    for sub in ["bin", "lib"] {
        let dest = walk::child(dir, "gate-sdk").join(sub);
        std::fs::create_dir_all(&dest).map_err(|e| format!("cannot create {}: {}", dest.display(), e))?;
        let from = sdk.join(sub);
        for (name, is_dir) in walk::list_dir(&from)? {
            if !is_dir {
                std::fs::copy(from.join(&name), dest.join(&name))
                    .map_err(|e| format!("cannot vendor {}: {}", walk::child(&from, &name).display(), e))?;
            }
        }
    }
    for (rel, body) in case.files {
        write(&dir.join(rel), body)?;
    }
    nest(&walk::child(dir, "sub"), case.nested)?;
    made(&start)?;
    if case.project_bin {
        place(exe, dir)?;
    }
    if !case.start.is_empty() {
        let bin = walk::child(dir, "gate-sdk/bin");
        return Ok((
            forward_slashed(walk::child(&bin, "run-gates.sh").display().to_string()),
            forward_slashed(walk::child(&bin, "run-gates.ps1").display().to_string()),
        ));
    }
    Ok((
        "gate-sdk/bin/run-gates.sh".to_string(),
        "gate-sdk/bin/run-gates.ps1".to_string(),
    ))
}

fn nest(sub: &Path, nested: Nested) -> Result<(), String> {
    let mark = walk::child(sub, ".git");
    let made = |r: std::io::Result<()>| r.map_err(|e| format!("cannot make {}: {}", mark.display(), e));
    if nested != Nested::None {
        made(std::fs::create_dir_all(sub))?;
    }
    let store = sub.with_file_name("store");
    match nested {
        Nested::None => Ok(()),
        Nested::EmptyDir => made(std::fs::create_dir_all(&mark)),
        Nested::GarbageHead => write(&walk::child(&mark, "HEAD"), "garbage\n"),
        Nested::Repo => git_init(sub),
        Nested::BorrowedGitDir => write(&mark, "gitdir: ../.git\n"),
        Nested::BorrowedTree => {
            git_init(sub)?;
            made(std::fs::create_dir_all(sub.with_file_name("tree")))?;
            write(&walk::child(&mark, "config"), "[core]\n\trepositoryformatversion = 0\n\tworktree = ../../tree\n")
        }
        Nested::LostTree => {
            git_init(sub)?;
            write(&walk::child(&mark, "config"), "[core]\n\trepositoryformatversion = 0\n\tworktree = ../../absent\n")
        }
        Nested::DanglingLink => made(symlink(&walk::child(sub, "absent"), &mark)),
        Nested::Gitfile => {
            git_init(&store)?;
            write(&mark, "gitdir: ../store/.git\r\n")
        }
        Nested::RepoLink => {
            git_init(&store)?;
            made(symlink(Path::new("../store/.git"), &mark))
        }
        Nested::GitfileViaLink => {
            git_init(&store)?;
            made(symlink(Path::new("store"), &sub.with_file_name("alias")))?;
            write(&mark, "gitdir: ../alias/.git\n")
        }
        Nested::GitfileLinkThenParent => {
            git_init(&store)?;
            made(symlink(Path::new("../store/.git"), &walk::child(sub, "alias")))?;
            write(&mark, "gitdir: alias/../.git\n")
        }
        Nested::GitfileLinkParentFoldsToDir => {
            git_init(&store)?;
            made(symlink(Path::new("../store/.git/objects"), &walk::child(sub, "alias")))?;
            write(&mark, "gitdir: alias/..\n")
        }
        Nested::StartViaLink => {
            git_init(sub)?;
            made(symlink(Path::new("sub"), &sub.with_file_name("via")))
        }
    }
}

// spec: gate-sdk/SPEC.md §run-gates — Windows symlink creation needs a privilege the arm cannot
// assume, so the symlink cases join the corpus on unix alone
#[cfg(unix)]
fn symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(not(unix))]
fn symlink(_target: &Path, link: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Other,
        format!("no unprivileged symlink for {}", link.display()),
    ))
}

fn git_init(dir: &Path) -> Result<(), String> {
    let dir_s = dir.display().to_string();
    let init = proc::run(&programs::GIT, &["init", "-q", &dir_s])?;
    match init.failure_report() {
        Some(r) => Err(format!("git init {}: {}", dir_s, r)),
        None => Ok(()),
    }
}

fn write(p: &Path, body: &str) -> Result<(), String> {
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("cannot create {}: {}", parent.display(), e))?;
    }
    std::fs::write(p, body).map_err(|e| format!("cannot write {}: {}", p.display(), e))
}

// spec: gate-sdk/SPEC.md §run-gates — a linked worktree built by hand on git's documented on-disk
// format, because a crate source adding one is refused; the main checkout sits beside the case
// directory
fn link(dir: &Path, linked: Linked, exe: &Path) -> Result<(), String> {
    let leaf = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("{} has no name", dir.display()))?;
    let main = dir.with_file_name(format!("{}-main", leaf));
    git_init(&main)?;
    walk::link_worktree(&main, "linked", dir, "ref: refs/heads/linked", walk::Slashes::Forward, false)?;
    if linked == Linked::MainBin {
        place(exe, &main)?;
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §run-gates — the running binary at a repository's default path: a hard link where
// one can be made, and on Windows a copy, since a link to a running image cannot be deleted there
fn place(exe: &Path, repo: &Path) -> Result<(), String> {
    let dir = walk::child(repo, "native/target/release");
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {}", dir.display(), e))?;
    let bin = dir.join(format!("checkwright-gates{}", std::env::consts::EXE_SUFFIX));
    if cfg!(unix) && std::fs::hard_link(exe, &bin).is_ok() {
        return Ok(());
    }
    std::fs::copy(exe, &bin).map(drop).map_err(|e| format!("cannot place {}: {}", bin.display(), e))
}

// spec: gate-sdk/SPEC.md §run-gates — one half's result after the one normalization: CRLF becomes
// LF, PowerShell's console writer ending lines with CRLF on Windows being no contract difference
struct Transcript {
    code: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn crlf_to_lf(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    for (i, c) in b.iter().enumerate() {
        if *c == b'\r' && b.get(i + 1) == Some(&b'\n') {
            continue;
        }
        out.push(*c);
    }
    out
}

impl Transcript {
    fn of(program: &Program, argv: &[&str], case: &Case, env: &ChildEnv) -> Result<Transcript, String> {
        let done: Completed = proc::run_with_stdin_in(program, argv, case.stdin.as_bytes(), env)?;
        let (out, err) = done.streams();
        Ok(Transcript {
            code: done.reported_code(),
            stdout: crlf_to_lf(out),
            stderr: crlf_to_lf(err),
        })
    }

    fn text(&self) -> String {
        format!(
            "{}{}",
            String::from_utf8_lossy(&self.stdout),
            String::from_utf8_lossy(&self.stderr)
        )
    }

    // spec: gate-sdk/SPEC.md §run-gates — the first place the two halves part: the status, else the
    // first differing line of stdout, then of stderr
    fn first_difference(&self, other: &Transcript, who: &str) -> Option<String> {
        if self.code != other.code {
            return Some(format!("exit {} (bash) against {} ({})", self.code, other.code, who));
        }
        for (label, a, b) in [
            ("stdout", &self.stdout, &other.stdout),
            ("stderr", &self.stderr, &other.stderr),
        ] {
            if a == b {
                continue;
            }
            let (a, b) = (String::from_utf8_lossy(a), String::from_utf8_lossy(b));
            let (al, bl): (Vec<&str>, Vec<&str>) = (a.split('\n').collect(), b.split('\n').collect());
            let n = (0..al.len().max(bl.len()))
                .find(|i| al.get(*i) != bl.get(*i))
                .unwrap_or(0);
            return Some(format!(
                "{} line {}: {:?} (bash) against {:?} ({})",
                label,
                n + 1,
                al.get(n).copied().unwrap_or("<end>"),
                bl.get(n).copied().unwrap_or("<end>"),
                who
            ));
        }
        None
    }

    fn render(&self, who: &str) -> String {
        let block = |b: &[u8]| {
            let s = String::from_utf8_lossy(b);
            if s.is_empty() {
                "    <empty>\n".to_string()
            } else {
                s.lines().map(|l| format!("    {}\n", l)).collect()
            }
        };
        format!(
            "  {}: exit {}\n  {} stdout:\n{}  {} stderr:\n{}",
            who,
            self.code,
            who,
            block(&self.stdout),
            who,
            block(&self.stderr)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §run-gates — the one normalization is CRLF alone: a status, a stray
    // byte or a line either half lacks is a divergence the arm names by its first line
    #[test]
    fn transcripts_differ_only_past_the_crlf_normalization() {
        let t = |code: i32, out: &str| Transcript {
            code,
            stdout: crlf_to_lf(out.as_bytes()),
            stderr: Vec::new(),
        };
        assert!(t(0, "a\nb\n").first_difference(&t(0, "a\r\nb\r\n"), "pwsh").is_none());
        let d = t(0, "a\nb\n").first_difference(&t(0, "a\nc\n"), "powershell").expect("diverges");
        assert!(d.starts_with("stdout line 2:"), "{}", d);
        assert!(d.ends_with("(powershell)"), "{}", d);
        assert!(t(2, "").first_difference(&t(0, ""), "pwsh").expect("diverges").starts_with("exit 2"));
    }

    // spec: gate-sdk/SPEC.md §run-gates — the decline's stdout is one line, one field, a non-empty
    // message; anything more or less is a stub that did not decline the way the case names
    #[test]
    fn the_stdout_expectation_holds_the_decline_envelope_exactly() {
        assert!(Stdout::SystemMessage.holds(b"{\"systemMessage\":\"off\"}\n"));
        assert!(!Stdout::SystemMessage.holds(b"{\"systemMessage\":\"off\"}"));
        assert!(!Stdout::SystemMessage.holds(b"{\"systemMessage\":\"\"}\n"));
        assert!(!Stdout::SystemMessage.holds(b"{\"systemMessage\":\"a\",\"x\":1}\n"));
        assert!(!Stdout::SystemMessage.holds(b"{\"systemMessage\":\"a\"}\n{}\n"));
        assert!(Stdout::Empty.holds(b"") && !Stdout::Empty.holds(b"\n"));
        assert!(Stdout::Unchecked.holds(b"anything"));
    }

    // spec: gate-sdk/SPEC.md §run-gates — Windows PowerShell joins the host set on Windows alone
    #[test]
    fn the_twin_runs_under_every_powershell_host_the_platform_ships() {
        let names: Vec<String> = twin_hosts().iter().map(Program::name).collect();
        let want: &[&str] = if cfg!(windows) { &["pwsh", "powershell"] } else { &["pwsh"] };
        assert_eq!(names, want);
    }

    // spec: gate-sdk/SPEC.md §run-gates — every case is named, and no two share a name, so a red
    // run's case line points at exactly one member
    #[test]
    fn every_case_carries_a_distinct_name() {
        let mut names: Vec<&str> = CORPUS.iter().chain(UNIX_CORPUS).map(|c| c.name).collect();
        assert!(names.iter().all(|n| !n.is_empty()));
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), CORPUS.len() + UNIX_CORPUS.len());
    }
}
