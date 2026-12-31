// spec: gate-sdk/SPEC.md §run-gates — the battery runner: the registry walk, the two selectors,
// the timings, the omission accounting, the output contract and the worker pool. `bin/run-gates.sh`
// is the front-end that locates the binary and execs this arm.
use crate::exit;
use crate::gates;
use crate::proc;
use crate::provenance::Provenance;
use crate::registry;
use crate::sarif;
use crate::walk;
use serde_json::{json, Map, Value};
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};
use std::time::Instant;

// spec: gate-sdk/SPEC.md §run-gates — the refusals keep the front-end's own name, because the
// message shapes are the tool's documented surface and the arm is what the front-end exec'd
const TOOL: &str = "run-gates";

// spec: gate-sdk/SPEC.md §run-gates — the one usage text, the stdout body of a help request and the
// stderr body of an unrecognized-option refusal, per §The bin/-tool contract. It lives beside the
// arm table it describes, because it grows by a paragraph per configured arm.
pub const USAGE: &str = r#"usage: --run [--json] [--gates-dir <dir>] [--require-applicable]  run every registered gate
       --only <name> [<name>...]               run only the named gates
       --only <name> -- <arg>...               run one named gate, forwarding <arg>...
       --for <path> [<path>...]                run only gates coupling to those paths
       --emit <arm> [args...]                  dispatch a ported non-gate emitter arm
       --hook <member> [--observe] [--binding <name>] [--knobs <absolute file>]  dispatch a harness hook member, payload on stdin
       --statusline                            render the harness status line, payload on stdin
       --usage-poll                            refresh the usage snapshot from its source
       --usage-verdict [paths]                 budget verdict: 0 OK/RESET-OK, 1 PAUSE, 2 STALE
       --model-verdict [--expect <class>] [transcript]  running-model verdict: 0 READ/OK, 1 BELOW/UNBOUND, 2 UNKNOWN
       --clear-verdict [--answered <subject>[,<subject>...]]  this session's live state, and whether clearing it is safe: 0 yes, 1 no
       --foreign-run <adapter> <prompt-file> [--mode audit|sweep] [--class <class>] [--sandbox <policy>] [--key <key>] [--commit <rev>] [--workspace <dir>]  one unit on a foreign adapter: 0 OK, 1 REFUSED, 2 FAILED
       --foreign-run <adapter> --budget        the adapter's budget verdict, no spawn: 0 OK/RESET-OK, 1 PAUSE, 2 STALE/OFF
       --foreign-run --preflight               each configured program word that does not resolve, no spawn: 0 clean, 1 unresolved, 2 refused
       --foreign-resume <key> <prompt-file> | <key> --close  the next turn of a foreign session, or its end: 0 OK/CLOSED, 1 REFUSED, 2 FAILED
       --lesson-sink <tag>                     route a lesson body on stdin to its sink
       --queue <verb> <slug> [args]            move or stamp one queue entry, then run the queue's gates
       --upgrade-smoke                         prove the FROM->TO kit upgrade in scratch
       --run-config-variant <dir> [--keep]     rehearse a config change: the gates it moves
       --unregistered-report                   re-measure each gate the registry declares unregistered
       --run-consumer-smoke [args]             prove the kits install into a scratch consumer
       --install-lifecycle [file]              install the lifecycle resident surfaces
       --install-hooks [--refresh | --force]   place this clone's git hooks (per-clone opt-in)
       --enter-stage <stage>                   stamp a stage entry (or --rename an iteration)
       --wait-probe <sub> [args]               the wait-primitive probe: 'sweep' is the reproducer
       --run-validate                          run the codified validate spine over the roster
       --diff-baseline <group>...              diff captured logs against the baseline slice
       --verify-gate-run [--json] [<file> | -] judge a gate-run Statement against this tree
       --import-gate-run [<file> | -]          verify a Statement and record its suites
       --merge-test-shards <plan> <result>...  judge a test-shard plan's results into one verdict
       --test-function-plan [--base <ref>] [--head <rev>] [--filter libtest|regex]
                                               the test functions a branch changed, and their filter
       --test-function-verdict <plan> (<scenarios> | -)  name each planned test with no result line
       --merge-test-stack [--scoped-unowned] [--scoped-refined] [--expect <head>=<digest>]... <plan> <evidence>...
                                               judge one verification per stack head into a stack verdict
       --verdict-lookup <tree> <kit-ver> <digest>  the verdict a run stored under that key
       --verdict-key [--gates-dir <dir>]       the key a registry run would store this tree under
       --run -h | --help                      this text, on stdout, exit 0

  --run   exits 0 pass, every member green; 1 fail, a member red; 3 error, a
          member that could not judge the tree with none red. Fail outranks
          error. A request the runner refuses (an argument, a knob, an
          unknown gate) is 2, and so is a run outside a git repository. Every
          form below states its own statuses; an arm's "unavailable" is the
          front end's absent binary, exit 3.
  --gates-dir  names the registry to run in place of GATE_SDK_GATES_DIR. A
          bare <dir> after the leading options is the same request, kept as
          an accepted alias.
  --only  runs the named members in registry order whatever order they were
          typed; duplicates collapse. A name unknown to the registry is a
          refusal, except that a *sole* name is also looked up in the check
          dirs and selected if a gate declares it there; a name found in
          neither is the refusal.
          The bare <dir> alias is unavailable in this form, since every token
          after --only is a name — lead with --gates-dir <dir>. A `--` separator ends
          the name list and forwards every remaining argument to the selected
          gate, which requires the selection to resolve to exactly one member:
          two or more with a `--` is a refusal, never a broadcast.
  --for   selects by coupling: every gate whose effective trigger matches one
          of the given repo-relative paths. The placed hooks' --git-hook
          arm calls the same selector. A path no gate couples to is a note,
          not a failure.
  --json  leads the other options (--run --json --only <name>...) and prints
          the run's verdict as one versioned JSON object on stdout, written
          last: its verdict, scope, provenance, each member's kind and
          status, and the declared omissions. The transcript moves to stderr
          and the exit status is unchanged; a refused or failed run prints
          the error document instead.
  --require-applicable  leads the selector as --json does: a --only member
          reporting not applicable is an error, so the run exits 3 where it
          would pass. GATE_SDK_REQUIRE_APPLICABLE=on (default off) requires it
          of every --only run. Under --for or a bare run neither changes
          anything.
  --emit  dispatches the named non-gate arm of the native binary, handing it
          every remaining argument.
  --hook  dispatches the named harness hook member: the harness payload passes
          through on stdin, the hook-JSON envelope (where the member emits one)
          comes back on stdout, and the exit status is the harness's own
          allow/block signal. Where the binary is absent or its configuration
          cannot be resolved, this arm declines through a hook envelope and
          exit 0 rather than blocking every guarded tool call. With --observe
          it runs the member as a child, logs the decision it would have made
          to GATE_SDK_HOOK_OBSERVE_LOG, and exits 0 with nothing said; any
          other trailing token outside the grammar is refused at exit 2.
  --statusline  renders the status line for the harness's statusLine hook and
          rewrites the usage snapshot; declines like --hook when unavailable.
          Takes no argument, and names one on stderr and ignores it.
  --usage-poll  runs one poll cycle against the usage source and rewrites the
          snapshot. Its caller is a refresh command or a session rather than a
          gate on a tool call, so it exits 3 when unavailable.
          Takes no argument, and refuses one with exit 2.
  --usage-verdict  emits one budget verdict line on stdout from the usage
          snapshot: exit 0 OK / RESET-OK, 1 PAUSE, 2 STALE or unreadable
          (budget-unknown, which never blocks delegation). Two optional
          positionals override the snapshot and credentials paths for test
          injection; a path beginning with a dash is passed after `--`.
          Unavailable is exit 3, which a caller reads as STALE too.
  --model-verdict  emits one line naming the model the session runs on, read
          off its transcript, and with --expect <class> judges it against the
          tier binding: exit 0 READ or OK, 1 BELOW or UNBOUND (off its
          expected tier), 2 UNKNOWN (unverified, never a refusal). The class
          is one of DELEGATION_KIT_TIER_CLASSES. The line carries the effort
          the session runs at, and an OK names one that is not the class's
          bound effort. The operand names the transcript by path or
          eight-character session id; bare, it takes the delegation-aware
          pick. Unavailable is exit 3.
  --clear-verdict  prints what is running, uncommitted, owed or unanswered in
          the session that runs it, one tab-separated line each, then whether
          clearing the session is safe: exit 0 clear yes, 1 clear no, a source
          it could not read included. Two questions always print, and
          --answered chat,outside settles them. It clears nothing. Exit 2 is a
          refused call and 3 no answer, each with nothing on stdout.
  --foreign-run  runs one read-only audit or mechanical sweep on the adapter
          DELEGATION_KIT_FOREIGN_ADAPTERS configures, in a scratch clone of
          committed HEAD, and emits one verdict line: exit 0 OK, 1 REFUSED
          (the agent committed, or an audit wrote), 2 FAILED. The report, and a
          sweep's patch, land under <tmp-dir>/foreign/<key>/. With --commit
          <rev> an audit reads that commit, named in full by the line's
          commit=, on the adapters and knobs of the checkout it is started
          from, whose program must be an absolute path or a name an absolute
          PATH entry supplies first. With --workspace
          <dir> it runs an audit in that plain directory in place of the
          clone: a .git, a link or a write under it fails or refuses the run,
          and sent.txt, named by sent=, lists the prompt and every file it
          holds. The line is a versioned contract (contract=), its values
          percent-encoded. An adapter DELEGATION_KIT_FOREIGN_RESUME gives a resume form keeps its clone on
          OK as an open session. An adapter DELEGATION_KIT_FOREIGN_HARNESS
          names requires --class and runs the model and effort its harness
          binds to that class in DELEGATION_KIT_FOREIGN_TIER_MODEL; any other
          adapter reads nothing of a class, and the line's class= says which
          happened. An adapter whose form carries @SANDBOX@ runs the word
          DELEGATION_KIT_FOREIGN_SANDBOX binds to the --sandbox policy, the
          mode word where none is named; any other adapter pins its
          confinement and refuses a named policy, and the line's sandbox=
          says which. The adapter's budget is read before the
          spawn, and a paused window spawns nothing: FAILED (budget: ...).
          An adapter DELEGATION_KIT_FOREIGN_SPEND_CMD gives an extractor
          fills the line's tokens_in= tokens_out= tokens_cached=
          tokens_cache_write= cost=.
          An adapter DELEGATION_KIT_FOREIGN_POST_TURN_CMD gives a command runs
          it after every spawned turn, before the clone is read or removed,
          with @RUN_DIR@ and @KEY@.
          An adapter DELEGATION_KIT_FOREIGN_OUTBOUND_CMD gives a check runs it
          on a workspace run before the spawn, with @RUN_DIR@ and @WORKSPACE@,
          and its non-zero exit fails the run unsent. An adapter
          DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS or _PATTERNS gives a list
          scans the prompt, every file, a gzip file's stream and every path
          first: a hit fails the run unsent, recorded in outbound.txt. A file
          whose blob a DELEGATION_KIT_FOREIGN_OUTBOUND_REFS ref reaches is
          exempt, and any other compressed file is a hit.
          What the adapter started is stopped with it at its exit and at its
          bound: SIGTERM to its group, DELEGATION_KIT_FOREIGN_KILL_GRACE
          seconds, then SIGKILL.
          Under DELEGATION_KIT_FOREIGN_EMPTY_AUDIT=fail an audit turn whose
          report is empty fails.
          With --budget it prints that budget verdict alone and spawns no
          adapter: exit 0 OK / RESET-OK, 1 PAUSE, 2 STALE or OFF
          (budget-unknown, which never blocks a run). Unavailable is exit 3.
          With --preflight it names each configured program word that does
          not resolve, spawning nothing: exit 0 clean, 1 unresolved, 2 a
          refused configuration.
  --foreign-resume  runs the next turn of an open session in its kept clone,
          the prompt file on stdin: exit 0 OK, 1 REFUSED (the session ends),
          2 FAILED (the session stays open). With --close it removes the clone
          and keeps every report: exit 0 CLOSED, 2 no open session.
          Unavailable is exit 3.
  --lesson-sink  reads a lesson body on stdin and runs the sink configured for
          <tag>, or appends to <workflow-dir>/<tag>-harvest.md when none is.
          The sink's exit status is this arm's, so a failing sink is visible to
          the close step that ran it; unavailable is exit 3 for the same reason.
  --queue  moves or stamps one entry of the queue file, then runs every gate
          coupling to that file as its post-check. The verb roster prints on
          stderr at exit 2 on misuse. Exit 0 written and green, 1 written and a
          post-check not green (its findings are the worklist before commit),
          2 nothing written; unavailable is 3.
  --upgrade-smoke  vendors every kit at GATE_SDK_UPGRADE_FROM into a scratch
          consumer, swaps them wholesale to GATE_SDK_UPGRADE_TO and asserts the
          sync is deterministic and the phase-B red set is declared. Takes no
          argument. Exit 0 clean with one UPGRADE-SMOKE line on stdout, 1 an
          upgrade finding, 2 a broken tag or environment; unavailable is 3.
  --run-config-variant  runs the battery twice over a scratch copy of the
          tree carrying its history, as committed and with the files in <dir>
          copied over their namesakes in the gates directory, and prints one
          row per gate whose verdict or output moves: red, green, moved,
          added, removed. `--keep` retains the scratch and prints its path.
          Exit 0 no gate newly red, 1 a gate the variant reds, 2 no
          comparison made (a refused <dir>, a scratch it could not build, a
          battery that could not run); unavailable is 3.
  --unregistered-report  runs each gate the registry declares
          `# unregistered:` alone and prints one line per declaration: holds
          (the reason is a measured one and the result is the same), moved
          (the result differs, or no gate has the name) or review (any other
          reason, unjudged). Takes no argument. It starts the code of each of
          those gates, which may be slow or write files, and itself writes
          its scratch alone. Exit 0 none moved, 1 one moved, 3 no registry to
          read or no repository; unavailable is 3.
  --run-consumer-smoke  takes [--keep] [kit-root...]: vendors the named kit
          roots (default: every kit; gate-sdk always first) into a scratch
          consumer, runs each smoke/install.sh, asserts the battery green under
          zero config, accounts for every shipped but unregistered gate, and
          fires each smoke/violation.sh. `--keep` retains the scratch and
          prints its path. Exit 0 with one
          CONSUMER-SMOKE clean line, 1 an assertion failed, 2 usage, 3 an
          environment it could not stand up; unavailable is 3.
  --install-lifecycle  writes the lifecycle registration block into the
          always-loaded agent file, the iteration-scoped merge attributes into
          .gitattributes, and the keep-ours merge driver into this clone's git
          config. The optional positional is the agent file to write into,
          overriding LIFECYCLE_KIT_AGENT_FILE. Idempotent; exit 2 when the agent
          file is absent, 3 when a marker pair is malformed or a write fails,
          and unavailable is 3.
  --install-hooks  places the pre-commit and commit-msg hooks, each the gate
          binary under the hook's name, in gate-hooks under this clone's git
          directory and points core.hooksPath there, sets blame.ignoreRevsFile
          where that file exists, and runs check-identity once so a fresh clone
          learns of a wrong-identity mapping before its first commit. The gate
          is resolved through the registry, so a consumer shadow still wins; a
          consumer without it is skipped. Exit 0 placed and verified, 1 the
          identity gate's own finding, 2 or 3 each refusal gate-sdk/SPEC.md
          §install-hooks lists; unavailable is 3. With --refresh it only
          re-places the served hooks and a forwarding hook for each live hook
          in the recorded directory, of a clone whose hooks directory holds a
          served hook, printing 'install-hooks: refreshed <hooks-dir>' and a
          second line where core.hooksPath names another directory or none; in
          a clone holding no served hook, or off the work-tree top, it does
          nothing at exit 0. A hooks
          directory with a live pre-commit or commit-msg whose files name
          these hooks keeps the key, and one set after they were placed is refused at 2; --force
          chains either, and a core.hooksPath that
          GATE_SDK_HOOKS_FOREIGN_PATH=refuse would refuse.
          Takes no other argument.
  --enter-stage  appends the invocation stamp that IS a stage transition, after
          running the entry pre-flight; `--simulate` runs everything up to the
          write and writes nothing, `--rename <name>` renames the iteration
          across the queue header and column 1 of every stamp, and
          `--open-lead-journal` opens the lead journal under a heading keyed on
          the stage cursor and writes the session-role marker, stamping
          nothing. Exit 0 a stamp or
          a reported no-op, 1 a refusal, 2 a usage or configuration error, 3 a
          file it could not read or write; unavailable is 3, because the caller is a stage session's first step
          whose failure must be visible and a silent 0 would let a session
          believe it had stamped.
  --wait-probe  stands known-duration producers up and measures candidate wait
          forms against them, one trial line per run. The subcommand is an
          operand: produce, waiter, arm-local, record, report, sweep — the
          roster prints on stderr at exit 2 on misuse. Exit 0 on a completed
          subcommand, 1 for `report` with no trials recorded, 2 on misuse, 3 a
          read, write or spawn that failed; unavailable is 3. Hand-invoked, wired into no tier, and `sweep`
          sleeps for its declared durations.
  --run-validate  claims the producer-liveness lock, then runs each configured
          suite foreground, parses it, diffs the baseline slice per-scenario and
          folds one evidence line per suite into the tracked manifest after the
          whole roster has run. Takes no argument: the whole input is the
          EVIDENCE_KIT_* configuration. Exit 0 every suite clean, 1 a
          suite recorded new-failures, 2 a refused run (an argument, no
          suites, no run key, an absent manifest, a held lock, a missing suite
          command, a pre-hook that moved HEAD while a Statement is configured),
          3 a run that could not start or finish its writes (a manifest whose
          header is neither major, a lock it could not read, a failing
          pre-hook or spawn; a parser producing no result is 1); unavailable
          is 3, because a
          caller that read a silent 0 would believe a run it never got had
          passed. With EVIDENCE_KIT_STATEMENT_FILE set it also writes one
          in-toto Statement of the run there, and with
          EVIDENCE_KIT_STATEMENT_WRITE_CMD set it hands the Statement to that
          argv on stdin, the subject commit appended, after every other write;
          a store that fails is 3.
  --diff-baseline  parses each captured log named on argv and diffs it against
          the baseline's suite slice per-scenario, printing `new-failure` and
          `recovery` findings. Each argument group is `<suite> <logfile>
          [<status>]`, repeated; an `exit-code` suite must carry its status or
          the tool refuses rather than assuming success. A positional beginning
          with a dash is a refusal, and `--` ends option processing. Exit 0
          clean, 1 new failures against the baseline, 2 misuse or an absent
          log, 3 an unreadable log; unavailable is 3, its one functional caller being a CI leg that
          reads nothing but the status.
  --verify-gate-run  reads one gate-run Statement, bare or in a DSSE
          envelope, from <file>, from stdin for `-`, or from the stdout of the
          EVIDENCE_KIT_STATEMENT_CMD argv, and checks its shape, its subject
          against HEAD's ancestry, and each suite's binding, command and tree,
          then each EVIDENCE_KIT_VERIFY_REQUIRE word: `head` the subject is
          HEAD, `verdict` every suite clean. The DSSE signature is never checked. Exit 0 every check held, 1 a
          contradiction (one line per finding), 2 a refused request, 3 a
          Statement that could not be read or judged; unavailable is 3.
          Writes nothing. --json prints one versioned JSON object in place of
          the verdict line on exit 0 or 1, and the error document on exit 2
          or 3.
  --import-gate-run  takes the same input and checks, then records each suite
          as an origin=imported manifest line under this tree's run key,
          under the producer-liveness lock. Refused unless
          EVIDENCE_KIT_IMPORTED_RUNS is accept. Exit 0 recorded, 1 a
          contradiction with nothing recorded, 2 a refusal, 3 an input or
          tool error; unavailable is 3.
  --merge-test-shards  reads a plan from --emit test-shard-plan and one
          result document per shard run, and prints one versioned verdict
          JSON object on stdout: every planned unit ran exactly once and none
          failed. Exit 0 pass, 1 fail (one finding per shard not passing, on
          stderr), 2 a refused set (a result cut from another plan, results of
          two commits, a shard the plan lacks) or argument, 3 a plan or result
          that could not be read or judged, each over a 4 MiB read cap;
          unavailable is 3. The error document is on stdout at 2 and 3.
  --test-function-plan  spawns the EVIDENCE_KIT_TEST_FUNCTIONS_CMD argv from
          the repository's top with the merge base and the head appended,
          reads one test name per stdout line, and prints one versioned plan
          JSON object: the distinct names and the --filter form's runner
          arguments (none by default). Exit 0 a plan, 2 an empty knob or a
          refused argument, 3 a lister that failed or printed a malformed
          name; the error document is on stdout at 2 and 3.
  --test-function-verdict  reads a plan from --test-function-plan and the
          scenario lines a parser printed for the run, from <scenarios> or
          stdin for `-`, and prints one unrun: or ignored: line per such name
          and a summary. Exit 0 every name ran or was ignored, 1 a name
          unrun, 2 a refused argument, 3 a plan or scenario line that could
          not be read, each over a 4 MiB read cap.
  --merge-test-stack  reads a plan from --emit test-stack-plan and one
          verification per stack head (a test-shard verdict whose stage names
          the head, or a test-scope plan with nothing to run), and prints one
          versioned verdict JSON object on stdout: the first failing head, the
          head the base may fast-forward to, and the next bisection probe and
          full runs owed. --scoped-unowned lets a pass over an unowned path
          land, and --scoped-refined a pass of a package a reach document
          refined; --expect pins the shard plan digest one head's evidence
          carries. Exit 0 pass, 1 fail or incomplete (one finding per head not
          passing, on stderr), 2 a refused set (a head outside the stack, an
          anchor not below its head, an unmet --expect) or argument, 3 a plan or
          verification that could not be read or judged, each over a 4 MiB read
          cap; unavailable is 3. The error document is on stdout at 2 and 3.
  --verdict-lookup  answers one key from the GATE_SDK_VERDICT_STORE directory
          with one JSON object on stdout, its verdict the stored pass or fail,
          or absent where no run stored that key. Reads no repository. Exit 0
          an answer, a stored fail included; 2 an operand of the wrong count
          or shape, or no absolute store set; 3 a record that could not be
          read or does not answer for its key; unavailable is 3.
  --verdict-key  prints the treeId, tool.version and gateSet a bare registry
          run would store this tree under, as one JSON object on stdout, for
          --verdict-lookup; runs no member. Exit 0 the key; 2 an operand other
          than --gates-dir <dir>, no repository, a modified worktree, an
          unborn HEAD, an unstamped binary, an unreadable member file, or a
          refused registry; 3 a registry that could not be read or a git
          failure; unavailable is 3.
  --      ends option processing, so a gates-dir spelled with a leading dash
          is still reachable.

Each form is an argument list for the gate binary, the battery its `--run`
arm; a leading --only or --for reaches that arm unnamed. The pre-build front
end takes the same forms, and a bare <dir> or -h there as well.

GATE_SDK_VERBOSE (any non-empty value) restores the per-gate banner roll the
quiet-green output contract suppresses; GATE_SDK_JOBS sets the worker count
(default: the machine's parallelism; 1 restores a serial run);
GATE_SDK_SARIF_FILE names a file the run also writes its verdict to as a SARIF
2.1.0 log, the exit status unchanged unless that file cannot be written (exit 3);
GATE_SDK_SARIF_RESULTS selects its results: all (default) or failures;
GATE_SDK_VERDICT_STORE names an absolute directory a registry run on a clean
tree keeps its pass or fail verdict in for --verdict-lookup (exit 3 when it
cannot be written);
GATE_SDK_MEMBER_GIT_ENV=strip starts each member without git's repository
locators and prefix without every GIT_ variable, each refusing (exit 2) where
discovery at the toplevel finds another git directory; inherit (default) passes
them through; GATE_SDK_MEMBER_TMP_ENV names further variables each member starts
with set to its private directory, beside TMPDIR and TMP.
Per-gate timings of an unfiltered run land in $GATE_SDK_TMP_DIR/gate-timings.txt (default .tmp/);
on Linux the bytes each gate wrote land beside them in gate-writes.txt;
the run's throwaway scratch lands in $GATE_SDK_RUN_SCRATCH_DIR, by default
GATE_SDK_TMP_DIR."#;

// spec: gate-sdk/SPEC.md §The non-gate arm — the arm's own reads, plus the sentinel standing for
// the reads of every member the argv can dispatch
pub const KNOBS: &[&str] = &[
    "GATE_SDK_GATES_DIR",
    "GATE_SDK_KIT_DIRS",
    "GATE_SDK_TMP_DIR",
    "GATE_SDK_RUN_SCRATCH_DIR",
    "GATE_SDK_SPEC_BASE_URL",
    "GATE_SDK_POWERSHELL",
    MEMBER_GIT_ENV,
    MEMBER_TMP_ENV,
    REQUIRE_APPLICABLE,
    crate::emit::EVERY_REGISTERED_KNOB,
];

// spec: gate-sdk/SPEC.md §run-gates — one selected member: the name, and the positional arguments
// the selection hands it — `--for`'s matching paths under a staged-mode member, and the argv after
// `--only`'s `--` separator under a single-member selection. Empty under a bare run.
pub(crate) struct Selected {
    pub(crate) name: String,
    pub(crate) args: Vec<String>,
}

// spec: gate-sdk/SPEC.md §run-gates — one member's finished run, buffered so the flush can be in
// registry order rather than completion order
pub(crate) struct Outcome {
    tail: String,
    pub(crate) output: Vec<u8>,
    pub(crate) failed: bool,
    // spec: gate-sdk/SPEC.md §run-gates — a member that failed without judging the tree: a status
    // other than 0 and 1, resolved nowhere, or never started
    pub(crate) errored: bool,
    // spec: gate-sdk/SPEC.md §run-gates — the member's status: its own where it ran, 3 where it could
    // not be started, as its dispatch tail reads, and none where it resolved nowhere
    exit: Option<i32>,
    // spec: gate-sdk/SPEC.md §run-gates — the clean line of a named member the requirement made an
    // error, its SARIF message
    required: Option<String>,
    // spec: gate-sdk/SPEC.md §run-gates — the `after=` prerequisite a member that never started names
    skipped: Option<String>,
    // spec: gate-sdk/SPEC.md §run-gates — the bound that stopped a member, its `--json` cause
    stopped: Option<proc::Bound>,
    ms: u128,
    // spec: gate-sdk/SPEC.md §run-gates — the bytes it wrote, none where it never started or the host
    // counts none
    wrote: Option<u64>,
}

// spec: gate-sdk/SPEC.md §run-gates — the whole user-facing argument grammar, which is this arm's
// after the front-end cut: the front-end resolves the gates dir and execs, and every other form
// lands here, beside the arm table and the usage text.
struct Args {
    gates_dir: Option<String>,
    only: Vec<String>,
    paths: Vec<String>,
    // spec: gate-sdk/SPEC.md §run-gates — `Some` exactly when a `--` separator followed `--only`,
    // which is what makes an empty forwarded vector distinguishable from no channel at all: the
    // separator is the caller's assertion that one gate is selected, and it is checked as one.
    only_args: Option<Vec<String>>,
    help: bool,
    json: bool,
    require_applicable: bool,
}

// spec: gate-sdk/SPEC.md §run-gates — a refusal decidable from argv alone, and whether the usage
// text is its body: an unrecognized option prints it (§The bin/-tool contract), an arity or shape
// refusal names the argument instead, because a usage dump is not an answer to a well-formed flag.
struct Refusal {
    message: String,
    usage: bool,
}

fn plain(message: &str) -> Refusal {
    Refusal {
        message: message.to_string(),
        usage: false,
    }
}

fn unrecognized(option: &str) -> Refusal {
    Refusal {
        message: format!("unrecognized option: {}", option),
        usage: true,
    }
}

// spec: gate-sdk/SPEC.md §run-gates — a refusal reports whether `--json` was already read, so an
// argv refused after the option still answers with the error document
fn parse(args: &[String]) -> Result<Args, (Refusal, bool)> {
    let mut out = Args {
        gates_dir: None,
        only: Vec::new(),
        paths: Vec::new(),
        only_args: None,
        help: false,
        json: false,
        require_applicable: false,
    };
    match parse_into(args, &mut out) {
        Ok(()) => Ok(out),
        Err(r) => Err((r, out.json)),
    }
}

fn parse_into(args: &[String], out: &mut Args) -> Result<(), Refusal> {
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                out.help = true;
                return Ok(());
            }
            // spec: gate-sdk/SPEC.md §run-gates — a leading option: `--only` and `--for` take every
            // token after them, so it is read only before a selector
            "--json" => {
                out.json = true;
                i += 1;
            }
            "--require-applicable" => {
                out.require_applicable = true;
                i += 1;
            }
            "--gates-dir" => {
                i += 1;
                match args.get(i) {
                    Some(d) => out.gates_dir = Some(d.clone()),
                    None => return Err(plain("--gates-dir needs a directory")),
                }
                i += 1;
            }
            // spec: gate-sdk/SPEC.md §run-gates — the emitter front-end's arity refusal, kept at its
            // own message rather than collapsed into the unrecognized-option one: `--emit` is a
            // recognized flag missing its operand, and the two are different mistakes
            "--emit" => return Err(plain("--emit needs an arm name")),
            "--only" => {
                let mut j = i + 1;
                while j < args.len() && args[j] != "--" {
                    // spec: gate-sdk/SPEC.md §run-gates — a name beginning with '-' is an
                    // unrecognized option wherever it stands, so `--only --for` refuses at the name
                    // instead of taking it for a gate and reporting it unregistered
                    if args[j].starts_with('-') {
                        return Err(unrecognized(&args[j]));
                    }
                    out.only.push(args[j].clone());
                    j += 1;
                }
                if out.only.is_empty() {
                    return Err(plain("--only needs at least one gate name"));
                }
                if j < args.len() {
                    out.only_args = Some(args[j + 1..].to_vec());
                }
                return Ok(());
            }
            "--for" => {
                out.paths = args[i + 1..].to_vec();
                if out.paths.is_empty() {
                    return Err(plain("--for needs at least one path"));
                }
                return Ok(());
            }
            // spec: gate-sdk/SPEC.md §run-gates — `--` ends option processing, so a gates-dir
            // legitimately spelled with a leading dash stays reachable
            "--" => {
                if let Some(d) = args.get(i + 1) {
                    out.gates_dir = Some(d.clone());
                }
                return Ok(());
            }
            other if other.starts_with('-') => return Err(unrecognized(other)),
            other => {
                out.gates_dir = Some(other.to_string());
                return Ok(());
            }
        }
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — which `GIT_` variables a member starts with
pub(crate) const MEMBER_GIT_ENV: &str = "GATE_SDK_MEMBER_GIT_ENV";

// spec: gate-sdk/SPEC.md §Layout and configuration — the further variables a member starts with set
// to its private directory
pub(crate) const MEMBER_TMP_ENV: &str = "GATE_SDK_MEMBER_TMP_ENV";

// spec: gate-sdk/SPEC.md §run-gates — the names each member starts without: none under `inherit`, git's
// locators under `strip`, every `GIT_` name the runner holds under `prefix`, a hook arm's keeping the
// commit's own `GIT_INDEX_FILE`
pub(crate) fn member_unset(hook: bool) -> Result<Vec<OsString>, String> {
    stripped(&walk::knob_scalar(MEMBER_GIT_ENV)?, hook, std::env::vars_os().map(|(k, _)| k))
}

fn stripped(value: &str, hook: bool, held: impl Iterator<Item = OsString>) -> Result<Vec<OsString>, String> {
    let names: Vec<OsString> = match value {
        "inherit" => return Ok(Vec::new()),
        "strip" => proc::GIT_REPO_LOCATORS.iter().map(OsString::from).collect(),
        "prefix" => held.filter(|n| leads_with(n, "GIT_")).collect(),
        other => return Err(format!("{} must be inherit|strip|prefix (got '{}')", MEMBER_GIT_ENV, other)),
    };
    Ok(names
        .into_iter()
        .filter(|n| !(hook && n.len() == "GIT_INDEX_FILE".len() && leads_with(n, "GIT_INDEX_FILE")))
        .collect())
}

// spec: gate-sdk/SPEC.md §run-gates — a variable name's head, matched ignoring case on native Windows
// as the host's variable lookup does
#[cfg(unix)]
fn leads_with(name: &std::ffi::OsStr, head: &str) -> bool {
    use std::os::unix::ffi::OsStrExt;
    name.as_bytes().starts_with(head.as_bytes())
}

#[cfg(windows)]
fn leads_with(name: &std::ffi::OsStr, head: &str) -> bool {
    let name = name.to_string_lossy();
    name.len() >= head.len() && name.as_bytes()[..head.len()].eq_ignore_ascii_case(head.as_bytes())
}

// spec: gate-sdk/SPEC.md §run-gates — the names each member's private directory is also set under
pub(crate) fn member_tmp_env() -> Result<Vec<String>, String> {
    let names = walk::knob_words(MEMBER_TMP_ENV)?;
    for n in &names {
        let mut chars = n.chars();
        let shaped = chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !shaped || leads_with(std::ffi::OsStr::new(n), "GIT_") {
            return Err(format!(
                "{} names {}: write variable names matching [A-Za-z_][A-Za-z0-9_]*, none beginning GIT_",
                MEMBER_TMP_ENV, n
            ));
        }
    }
    Ok(names)
}

// spec: gate-sdk/SPEC.md §run-gates — with the strip set removed, the repository git discovers at the
// toplevel is the one the runner was aimed at, or the run refuses with nothing run
fn locators_agree(unset: &[OsString]) -> Result<(), String> {
    let value = walk::knob_scalar(MEMBER_GIT_ENV)?;
    let top = walk::toplevel()?;
    let aimed = absolute_git_dir(&top, &[]);
    let found = absolute_git_dir(&top, unset);
    let same = match (&aimed, &found) {
        (Some(a), Some(f)) => walk::canonicalize(a).is_some_and(|a| walk::canonicalize(f).is_some_and(|f| a == f)),
        _ => false,
    };
    if same {
        return Ok(());
    }
    Err(format!(
        "{}={}, but the runner is aimed at the git directory {} and a member starting at {} without the names it strips finds {}\n  help: run from the tree with no locator exported, or keep {}=inherit",
        MEMBER_GIT_ENV,
        value,
        aimed.as_deref().unwrap_or("none"),
        top,
        found.as_deref().unwrap_or("none"),
        MEMBER_GIT_ENV
    ))
}

fn absolute_git_dir(top: &str, unset: &[OsString]) -> Option<String> {
    let m = proc::run_merged_without(&crate::programs::GIT, &["-C", top, "rev-parse", "--absolute-git-dir"], unset).ok()?;
    if !m.succeeded() {
        return None;
    }
    let out = String::from_utf8_lossy(m.output());
    Some(out.trim_end_matches(['\n', '\r']).to_string()).filter(|d| !d.is_empty())
}

// spec: gate-sdk/SPEC.md §run-gates — worker count: `GATE_SDK_JOBS` where the environment carries a
// usable one, else the machine's parallelism, else serial. Read once, before the first dispatch.
fn jobs() -> usize {
    match jobs_named() {
        Some(Ok(n)) => n,
        _ => host_workers(),
    }
}

// spec: gate-sdk/SPEC.md §run-gates — the environment's worker count for each of its two readers:
// `None` unset or empty, and an unusable value held as written, for the reader to answer
pub(crate) fn jobs_named() -> Option<Result<usize, String>> {
    parse_jobs(&std::env::var_os("GATE_SDK_JOBS")?.to_string_lossy())
}

fn parse_jobs(raw: &str) -> Option<Result<usize, String>> {
    if raw.is_empty() {
        return None;
    }
    Some(raw.trim().parse::<usize>().ok().filter(|n| *n >= 1).ok_or_else(|| raw.to_string()))
}

// spec: gate-sdk/SPEC.md §run-gates — the machine's parallelism, else serial
pub(crate) fn host_workers() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

// spec: gate-sdk/SPEC.md §run-gates — a `mode=staged` member selects by git pathspec, the exact
// path or a subtree under it, a second mechanism beside the glob matcher
fn pathspec_matches(p: &str, globs: &[&str]) -> bool {
    globs
        .iter()
        .any(|g| walk::pattern_match(g, p) || walk::pattern_match(&format!("{}/*", g), p))
}

// spec: gate-sdk/SPEC.md §Reading a `couples=` field's reach — the one matcher
fn staged_matches(p: &str, globs: &[&str]) -> bool {
    globs.iter().any(|g| registry::couple_matches(p, g))
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — a resolved declaration that cannot be read is a
// refusal, never an empty manifest, which would drop the member from every selection in silence
pub(crate) fn manifest(src: &str) -> Result<Vec<(String, String)>, exit::Fault> {
    let body = std::fs::read(src).map_err(|e| exit::Fault::reading(src, format!("cannot read the declaration {}: {}", src, e)))?;
    Ok(registry::manifest_line(&String::from_utf8_lossy(&body))
        .map(registry::manifest_fields)
        .unwrap_or_default())
}

// spec: gate-sdk/SPEC.md §run-gates — one selection over a path set, and which paths it covered
pub(crate) struct Selection {
    pub(crate) run: Vec<Selected>,
    pub(crate) covered: Vec<bool>,
}

// spec: gate-sdk/SPEC.md §run-gates — the selector `--for` and the hook arm share. `tier` is the hook
// arm's filter, under which a member resolving nowhere is selected for its dispatch to red
// (§git-hook), where `--for` refuses it.
pub(crate) fn select(
    members: &[String],
    resolve_dirs: &[String],
    kit_roots_here: &[String],
    paths: &[String],
    tier: Option<&str>,
) -> Result<Selection, exit::Fault> {
    let mut covered = vec![false; paths.len()];
    let mut run: Vec<Selected> = Vec::new();
    for name in members {
        let src = match (registry::resolve(name, resolve_dirs), tier) {
            (Some(s), _) => s,
            (None, Some(_)) => {
                run.push(Selected {
                    name: name.clone(),
                    args: Vec::new(),
                });
                continue;
            }
            (None, None) => {
                return Err(exit::Fault::refused(format!("cannot resolve '{}' in: {}", name, resolve_dirs.join(" "))));
            }
        };
        let f = manifest(&src)?;
        if tier.is_some_and(|t| registry::field(&f, "tier") != t) {
            continue;
        }
        let trigger = registry::effective_trigger(&f);
        // spec: gate-sdk/SPEC.md §Fail-closed contract — an unresolvable couples token is a refusal at exit 2,
        // never a narrower selection: a silently lost trigger is a gate the selector stops running.
        let trigger = registry::expand_couples(&trigger, kit_roots_here)
            .map_err(|e| exit::Fault::refused(format!("cannot expand {}'s trigger: {}", name, e)))?;
        let mode = registry::field(&f, "mode");
        let derived = registry::derived_couples(name, resolve_dirs)
            .map_err(|e| exit::Fault::refused(format!("cannot derive {}'s knob files: {}", name, e)))?;
        let mut globs: Vec<&str> = trigger.split(',').filter(|g| !g.is_empty()).collect();
        globs.extend(derived.iter().map(String::as_str));
        if trigger == "*" {
            for c in covered.iter_mut() {
                *c = true;
            }
            run.push(Selected {
                name: name.clone(),
                args: Vec::new(),
            });
            continue;
        }
        if mode == "staged" {
            let mut matched: Vec<String> = Vec::new();
            for (i, p) in paths.iter().enumerate() {
                if pathspec_matches(p, &globs) {
                    matched.push(p.clone());
                    covered[i] = true;
                }
            }
            if !matched.is_empty() {
                run.push(Selected {
                    name: name.clone(),
                    args: matched,
                });
            }
            continue;
        }
        let mut hit = false;
        for (i, p) in paths.iter().enumerate() {
            if staged_matches(p, &globs) {
                hit = true;
                covered[i] = true;
            }
        }
        if hit {
            run.push(Selected {
                name: name.clone(),
                args: Vec::new(),
            });
        }
    }
    Ok(Selection { run, covered })
}

// spec: gate-sdk/SPEC.md §run-gates — `--for`: the selection, and an uncovered path as a note on
// the transcript, never a failure
fn select_for(
    w: &mut dyn Write,
    members: &[String],
    resolve_dirs: &[String],
    kit_roots_here: &[String],
    paths: &[String],
) -> Result<Vec<Selected>, exit::Kind> {
    let s = select(members, resolve_dirs, kit_roots_here, paths, None).map_err(|e| {
        eprintln!("{}: --for {}", TOOL, e);
        e.kind
    })?;
    for (p, c) in paths.iter().zip(&s.covered) {
        if !c {
            let _ = writeln!(w, "{}: no registered gate couples to {}", TOOL, p);
        }
    }
    Ok(s.run)
}

// spec: gate-sdk/SPEC.md §run-gates — `--only` selection: set-shaped and registry-ordered, so two
// names give one transcript whichever way they were typed; a *sole* name the registry omits
// resolves against the check dirs, and a name resolving nowhere is the refusal
fn select_only(
    members: &[String],
    list: &str,
    resolve_dirs: &[String],
    only: &[String],
    forwarded: Option<&[String]>,
) -> Result<Vec<Selected>, exit::Kind> {
    if only.len() == 1 && !members.iter().any(|m| m == &only[0]) {
        if registry::resolve(&only[0], resolve_dirs).is_none() {
            eprintln!("{}: --only: '{}' is not registered in {}", TOOL, only[0], list);
            return Err(exit::Kind::Refused);
        }
        return Ok(vec![Selected {
            name: only[0].clone(),
            args: forwarded.unwrap_or(&[]).to_vec(),
        }]);
    }
    for n in only {
        if !members.iter().any(|m| m == n) {
            eprintln!("{}: --only: '{}' is not registered in {}", TOOL, n, list);
            return Err(exit::Kind::Refused);
        }
    }
    let picked: Vec<&String> = members
        .iter()
        .filter(|m| only.iter().any(|n| n == *m))
        .collect();
    // spec: gate-sdk/SPEC.md §run-gates — the `--` channel is single-member-or-refuse, and the check
    // sits here rather than in the parser because only the registry resolves the cardinality the
    // bound is about.
    if forwarded.is_some() && picked.len() != 1 {
        eprintln!(
            "{}: --only: a '--' separator forwards its arguments to one selected gate, and this selection resolves to {}: {}",
            TOOL,
            picked.len(),
            picked.iter().map(|m| m.as_str()).collect::<Vec<_>>().join(" ")
        );
        eprintln!(
            "  help: name exactly one gate before the '--'; broadcasting one argument vector across a selection is refused, not narrowed"
        );
        return Err(exit::Kind::Usage);
    }
    let args = forwarded.unwrap_or(&[]);
    Ok(picked
        .into_iter()
        .map(|m| Selected {
            name: m.clone(),
            args: args.to_vec(),
        })
        .collect())
}

// spec: gate-sdk/SPEC.md §run-gates — one member's declared start conditions: its `after=`
// prerequisites as gate-set positions in declared order, and its `exclusive=` group
#[derive(Default)]
struct Order {
    after: Vec<usize>,
    exclusive: Option<String>,
}

// spec: gate-sdk/SPEC.md §run-gates — the pre-run check, decided before any member runs: each
// `after=` name registered above its member and each group in the token grammar; a prerequisite the
// gate set leaves out imposes nothing
fn ordering(selected: &[Selected], members: &[String], list: &str, resolve_dirs: &[String]) -> Result<Vec<Order>, exit::Fault> {
    let mut out = Vec::with_capacity(selected.len());
    for s in selected {
        let mut order = Order::default();
        if let Some(src) = registry::resolve(&s.name, resolve_dirs) {
            let f = manifest(&src)?;
            let at = members.iter().position(|m| *m == s.name).unwrap_or(members.len());
            for name in registry::field(&f, "after").split(',').filter(|n| !n.is_empty()) {
                if !members.iter().position(|m| m == name).is_some_and(|q| q < at) {
                    return Err(exit::Fault::refused(format!(
                        "{}'s after= names {}, which {} does not register above {}",
                        s.name, name, list, s.name
                    )));
                }
                if let Some(j) = selected.iter().position(|x| x.name == name) {
                    order.after.push(j);
                }
            }
            let group = registry::field(&f, "exclusive");
            if !group.is_empty() {
                if !registry::ordering_token(&group) {
                    return Err(exit::Fault::refused(format!(
                        "{}'s exclusive= group '{}' is not one [A-Za-z0-9._-]+ token",
                        s.name, group
                    )));
                }
                order.exclusive = Some(group);
            }
        }
        out.push(order);
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §run-gates — the skipped member's verdict line and its parenthetical, the
// SARIF message
const SKIP_PREFIX: &str = "  SKIP: ";
fn skip_reason(prerequisite: &str) -> String {
    format!("after {}", prerequisite)
}

pub(crate) struct Dispatch<'a> {
    pub(crate) resolve_dirs: &'a [String],
    pub(crate) self_exe: &'a str,
    pub(crate) list: &'a str,
    pub(crate) list_text: &'a str,
    pub(crate) scratch: &'a Path,
    // spec: gate-sdk/SPEC.md §run-gates — resolved once for the run rather than per red member: the
    // value is a knob read, and a battery reddening at scale would otherwise buy the same answer
    // once per failure
    pub(crate) spec_base: &'a SpecBase,
    // spec: gate-sdk/SPEC.md §git-hook — added to each child's environment; the battery adds nothing
    pub(crate) env: &'a [(String, String)],
    // spec: gate-sdk/SPEC.md §run-gates — removed from each child's environment, `member_unset`'s answer
    pub(crate) unset: &'a [OsString],
    // spec: gate-sdk/SPEC.md §run-gates — set to each child's private directory, `member_tmp_env`'s answer
    pub(crate) tmp_env: &'a [String],
    // spec: gate-sdk/SPEC.md §run-gates — the stall bound's and the cap's minutes, `bounds`' answer
    pub(crate) bounds: Bounds,
    // spec: gate-sdk/SPEC.md §run-gates — the stop every child of the run is started under, `watched`'s answer
    pub(crate) gates: &'a proc::Gates,
}

// spec: gate-sdk/SPEC.md §run-gates — each in minutes, `None` where its knob is empty
#[derive(Clone, Copy, Default)]
pub(crate) struct Bounds {
    pub(crate) stall: Option<u64>,
    pub(crate) cap: Option<u64>,
}

// spec: gate-sdk/SPEC.md §run-gates — the two bounds' knobs, and the grace their stop gives a tree
// between the first signal and `SIGKILL`
pub(crate) const STALL_KNOB: &str = "GATE_SDK_STALL_MINUTES";
pub(crate) const CAP_KNOB: &str = "GATE_SDK_CAP_MINUTES";
pub(crate) const STALL_GRACE: u64 = 30;

pub(crate) fn bound_refusal(knob: &str, value: &str) -> String {
    format!("{} must be a positive integer, or empty for no bound (got '{}')", knob, value)
}

// spec: gate-sdk/SPEC.md §run-gates — the stop of a run's gates, set before the first member, with the
// grace the two bounds' stop gives
pub(crate) fn watched() -> Result<proc::Gates, String> {
    proc::Gates::watch(STALL_GRACE)
}

// spec: gate-sdk/SPEC.md §run-gates — read before the first member
pub(crate) fn bounds() -> Result<Bounds, String> {
    let minutes = |knob: &str| -> Result<Option<u64>, String> {
        let value = walk::knob_scalar(knob)?;
        if value.is_empty() {
            return Ok(None);
        }
        crate::knobs::gate_sdk::positive(&value).map(|n| Some(n as u64)).ok_or_else(|| bound_refusal(knob, &value))
    };
    Ok(Bounds { stall: minutes(STALL_KNOB)?, cap: minutes(CAP_KNOB)? })
}

// spec: gate-sdk/SPEC.md §run-gates — the invariant line's reserved prefix, held here because the
// producer, §Consumer smoke's demo excerpt and the overhead meter's gate row may not spell it twice
pub const SPEC_LINE_PREFIX: &str = "    spec: ";

// spec: gate-sdk/SPEC.md §run-gates — the tail of a member the battery could not start
pub(crate) const DISPATCH_TAIL: &str = "dispatch harness error, exit 3";

// spec: gate-sdk/SPEC.md §run-gates — the failing member's own declared invariant, read off the
// descriptor that resolved it and only on a red; a descriptor carrying no `# spec:` line
// contributes nothing rather than a blank line
pub(crate) fn invariant(d: &Dispatch, name: &str) -> String {
    match declared(name, d.resolve_dirs, d.spec_base) {
        Some(inv) => format!("\n{}{}", SPEC_LINE_PREFIX, inv.text),
        None => String::new(),
    }
}

// spec: gate-sdk/SPEC.md §run-gates — the invariant as the verdict line and the SARIF rule both
// carry it: the located pointer with its one-line statement, and the published location alone
fn declared(name: &str, resolve_dirs: &[String], spec_base: &SpecBase) -> Option<sarif::Invariant> {
    let src = registry::resolve(name, resolve_dirs)?;
    let text = std::fs::read_to_string(&src).ok()?;
    let body = text
        .lines()
        .find_map(|l| l.trim_start().strip_prefix("# spec:"))?;
    let body = body.trim();
    // spec: canon-kit/SPEC.md §check-spec-pointer — the directive's payload: the significant head
    // ends at the em-dash prose tail, which is the one-line statement printed verbatim
    let (head, tail) = match body.split_once(" — ") {
        Some((h, t)) => (h.trim(), t.trim()),
        None => (body, ""),
    };
    let (path, frag) = match head.split_once('§') {
        Some((p, f)) => (p.trim(), f.trim()),
        None => (head, ""),
    };
    let (located, published) = resolved_location(path, frag, spec_base);
    let text = if tail.is_empty() {
        located.clone()
    } else {
        format!("{} — {}", located, tail)
    };
    Some(sarif::Invariant {
        text,
        help_uri: published.then_some(located),
    })
}

// spec: gate-sdk/SPEC.md §Layout and configuration — `GATE_SDK_SPEC_BASE_URL`: empty resolves in
// the tree, set resolves a `<dir>/SPEC.md §<heading>` pointer to the address the value spells for
// `<dir>`, then `#<anchor>`, and any other pointer keeps its repo-relative spelling
fn resolved_location(path: &str, frag: &str, base: &SpecBase) -> (String, bool) {
    let in_tree = || {
        if frag.is_empty() {
            (path.to_string(), false)
        } else {
            (format!("{} §{}", path, frag), false)
        }
    };
    if base.url.is_empty() || base.lockless.as_ref().is_some_and(|root| !absent(&root.join(path))) {
        return in_tree();
    }
    let Some(dir) = path.strip_suffix("/SPEC.md") else {
        return in_tree();
    };
    if dir.is_empty() || dir.contains('/') {
        return in_tree();
    }
    (crate::spec::published_spec(&base.url, dir, &crate::spec::anchor_slug(frag)), true)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — `GATE_SDK_SPEC_BASE_URL` for one run, its
// `{version}` filled and empty where nothing fills it; `lockless` holds the root of a tree with no
// lock, where the version is the binary's and serves only a pointer whose document is absent there
#[derive(Default)]
pub(crate) struct SpecBase {
    url: String,
    lockless: Option<PathBuf>,
}

fn absent(path: &Path) -> bool {
    matches!(std::fs::symlink_metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the order `{version}` resolves in: the lock at
// `root` where one exists, whatever it records, else `release`, the binary's exact one
fn spec_base(value: &str, root: &Path, release: Option<&str>) -> SpecBase {
    let versioned = |version: Option<String>| crate::spec::versioned_spec_url(value, || version);
    if let Some(url) = versioned(None) {
        return SpecBase { url, lockless: None };
    }
    if absent(&crate::installer::lock::path(root)) {
        let url = versioned(release.map(str::to_string)).unwrap_or_default();
        return SpecBase { url, lockless: Some(root.to_path_buf()) };
    }
    SpecBase { url: versioned(crate::installer::lock::installed_version(root)).unwrap_or_default(), lockless: None }
}

// spec: gate-sdk/SPEC.md §run-gates — the knob as every run reads it, the battery's and a commit's
pub(crate) fn run_spec_base() -> Result<SpecBase, String> {
    let (stamp, exact) = crate::provenance::stamp();
    let value = walk::knob_scalar("GATE_SDK_SPEC_BASE_URL")?;
    Ok(spec_base(&value, Path::new("."), crate::provenance::exact_release(stamp, exact)))
}

// spec: gate-sdk/SPEC.md §run-gates — one member, run as a child process; the in-process call is
// refused there, on the declared-knob discipline, fault isolation and the surviving `.sh` members
pub(crate) fn dispatch_one(d: &Dispatch, idx: usize, sel: &Selected) -> Outcome {
    let started = Instant::now();
    // spec: gate-sdk/SPEC.md §run-gates — the invariant rides the `tail` field rather than a second
    // Outcome field: the flush already writes the tail with `writeln!`, so a multi-line value needs
    // no second writer and cannot be printed by one path and dropped by another
    let fail = |tail: &str, body: String, ms: u128| Outcome {
        tail: format!("  FAIL: {} ({}){}", sel.name, tail, invariant(d, &sel.name)),
        output: body.into_bytes(),
        failed: true,
        errored: true,
        exit: (tail == DISPATCH_TAIL).then_some(exit::TOOL),
        required: None,
        skipped: None,
        stopped: None,
        ms,
        wrote: None,
    };
    let src = match registry::resolve(&sel.name, d.resolve_dirs) {
        Some(s) => s,
        None => {
            return fail(
                "unresolved",
                registry::malformed(d.list, d.list_text, d.resolve_dirs)
                    .into_iter()
                    .find(|(n, _)| *n == sel.name)
                    .map_or_else(
                        || format!("{} listed in {} but resolves in none of: {}", sel.name, d.list, d.resolve_dirs.join(" ")),
                        |(_, why)| why,
                    ),
                started.elapsed().as_millis(),
            )
        }
    };
    let inv = match registry::invocation(&sel.name, &src, d.self_exe) {
        Ok(i) => i,
        Err(e) => return fail(DISPATCH_TAIL, e.message, started.elapsed().as_millis()),
    };
    let (program, mut args) = (inv.program, inv.args);
    args.extend(sel.args.iter().cloned());
    // spec: gate-sdk/SPEC.md §The gate-authoring surface — a member the binary does not implement
    // is handed the running binary, so it reads a knob through `--emit knob-values`
    let mut env: Vec<(String, String)> = d.env.to_vec();
    if inv.substrate != registry::Substrate::Compiled {
        env.push(("GATE_SDK_NATIVE_BIN".to_string(), d.self_exe.to_string()));
    }

    let tmpdir = d.scratch.join(format!("t{}", idx));
    for name in d.tmp_env {
        env.push((name.clone(), tmpdir.display().to_string()));
    }
    if let Err(e) = std::fs::create_dir_all(&tmpdir) {
        return fail(
            DISPATCH_TAIL,
            format!(
                "cannot create the per-gate scratch {}: {} — the check could not run; treating as \
                 failure (not clean)",
                tmpdir.display(),
                e
            ),
            started.elapsed().as_millis(),
        );
    }
    let capture = d.scratch.join(format!("c{}", idx));
    let after = |minutes: u64| std::time::Duration::from_secs(minutes.saturating_mul(60));
    let bounds = (d.bounds.stall.is_some() || d.bounds.cap.is_some()).then(|| proc::Bounds {
        stall: d.bounds.stall.map(after),
        cap: d.bounds.cap.map(after),
        stop: proc::Stop { grace: STALL_GRACE },
    });
    match proc::dispatch(&program, &args, &tmpdir, d.scratch, &capture, &env, d.unset, d.gates, bounds) {
        Err(e) => fail(DISPATCH_TAIL, e, started.elapsed().as_millis()),
        Ok(done) => {
            let ms = started.elapsed().as_millis();
            if done.code == 0 {
                Outcome {
                    tail: format!("  PASS: {}", sel.name),
                    output: done.output,
                    failed: false,
                    errored: false,
                    exit: Some(done.code),
                    required: None,
                    skipped: None,
                    stopped: None,
                    ms,
                    wrote: done.wrote,
                }
            } else {
                let tail = match (done.stopped, d.bounds.stall, d.bounds.cap) {
                    (Some(proc::Bound::Stall), Some(minutes), _) => stalled_tail(minutes),
                    (Some(proc::Bound::Cap), _, Some(minutes)) => capped_tail(minutes),
                    _ => format!("exit {}", done.code),
                };
                Outcome {
                    tail: format!("  FAIL: {} ({}){}", sel.name, tail, invariant(d, &sel.name)),
                    output: done.output,
                    failed: true,
                    errored: done.code != 1,
                    exit: Some(done.code),
                    required: None,
                    skipped: None,
                    stopped: done.stopped,
                    ms,
                    wrote: done.wrote,
                }
            }
        }
    }
}

// spec: gate-sdk/SPEC.md §run-gates — a stalled member's tail, its exit the one a member that could
// not be judged takes
fn stalled_tail(minutes: u64) -> String {
    format!("stalled {} min, exit {}", minutes, exit::TOOL)
}

// spec: gate-sdk/SPEC.md §run-gates — a member stopped at the cap, its tail the stalled one's shape
fn capped_tail(minutes: u64) -> String {
    format!("capped {} min, exit {}", minutes, exit::TOOL)
}

// spec: gate-sdk/SPEC.md §run-gates — a declared omission keeps `All N gates passed.` honest as the
// roster-collapse tripwire, reported on its own line beside the summary and never inside it
fn report_omissions(w: &mut dyn Write, list_text: &str) {
    let mut reasons: Vec<&str> = registry::omissions(list_text).into_iter().map(|(_, _, r)| r).collect();
    reasons.sort_unstable();
    let mut i = 0;
    while i < reasons.len() {
        let r = reasons[i];
        let n = reasons[i..].iter().take_while(|x| **x == r).count();
        // spec: gate-sdk/SPEC.md §run-gates — the class is reason-agnostic and belongs to any
        // consumer omitting a member for any cause, so the reason is reported as written and no
        // remedy is invented for it (installer/SPEC.md §The gate binary).
        let _ = writeln!(w, "{} gate(s) omitted ({}).", n, r);
        i += n;
    }
}

// spec: gate-sdk/SPEC.md §run-gates — the one maker of every runner's run scratch:
// `checkwright-run.<pid>` under `GATE_SDK_RUN_SCRATCH_DIR` absolutized at the invoker's root, that
// directory made self-ignoring where absent
pub(crate) fn run_scratch() -> Result<RunScratch, exit::Fault> {
    run_scratch_in(&walk::cwd().map_err(exit::Fault::tool)?)
}

// spec: gate-sdk/SPEC.md §run-gates — the same scratch for a caller resolving its directory against
// a root other than its working directory
pub(crate) fn run_scratch_in(here: &str) -> Result<RunScratch, exit::Fault> {
    let base = walk::knob_refused("GATE_SDK_RUN_SCRATCH_DIR")?;
    let tmp_dir = walk::knob_refused("GATE_SDK_TMP_DIR")?;
    let dir = run_scratch_at(here, &base, &tmp_dir).map_err(exit::Fault::tool)?;
    proc::hold_temp_base(&dir);
    Ok(RunScratch(dir))
}

// spec: gate-sdk/SPEC.md §run-gates — a held run scratch, the process's temp base while it lives and
// removed on every exit path
pub(crate) struct RunScratch(PathBuf);

impl std::ops::Deref for RunScratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for RunScratch {
    fn drop(&mut self) {
        proc::release_temp_base(&self.0);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// spec: gate-sdk/SPEC.md §run-gates — created exclusively once a dead run's directory of the name is
// removed, and mode 700 outside the tmp dir, in a base `owned_base` admits; a link or a file there is
// no run's leftover, so it stays and is refused
fn run_scratch_at(here: &str, base: &str, tmp_dir: &str) -> Result<PathBuf, String> {
    let root = walk::abs_against(here, base);
    let apart = root != walk::abs_against(here, tmp_dir);
    if apart && names_tree_root(here, &root)? {
        return Err(format!(
            "the run scratch directory {} is the root of the work tree, and every walk skips that directory, so nothing is written there; point GATE_SDK_RUN_SCRATCH_DIR at a directory of its own",
            root
        ));
    }
    let root = if apart { owned_base(Path::new(&root), proc::owner())? } else { PathBuf::from(root) };
    let scratch = root.join(format!("checkwright-run.{}", std::process::id()));
    let held = || std::fs::symlink_metadata(&scratch).ok();
    let made = walk::make_scratch(&root).and_then(|()| {
        if held().is_some_and(|m| m.is_dir()) {
            let _ = std::fs::remove_dir_all(&scratch);
        }
        if apart {
            proc::create_private(&scratch)
        } else {
            std::fs::create_dir(&scratch)
        }
    });
    made.map_err(|e| match held() {
        Some(m) if e.kind() == std::io::ErrorKind::AlreadyExists => format!(
            "cannot create the run scratch {}: a {} this run could not reclaim holds the name, so nothing is written there; remove it, or point GATE_SDK_RUN_SCRATCH_DIR at a directory of your own",
            scratch.display(),
            if m.is_symlink() { "link" } else if m.is_dir() { "directory" } else { "file" }
        ),
        _ => format!("cannot create the run scratch {}: {}", scratch.display(), e),
    })?;
    Ok(scratch)
}

// spec: gate-sdk/SPEC.md §run-gates — the named base with its own link resolved, made where absent,
// then refused before anything is written in it unless <uid> or root owns it, the link itself included
#[cfg(unix)]
fn owned_base(base: &Path, uid: u32) -> Result<PathBuf, String> {
    use std::os::unix::fs::MetadataExt;
    let named = |why: String| format!("the run scratch directory {} {}", base.display(), why);
    let refuse = |why: String| {
        Err(named(format!("{}, so nothing is written there; point GATE_SDK_RUN_SCRATCH_DIR at a directory of your own", why)))
    };
    let strange = |m: &std::fs::Metadata| {
        (m.uid() != uid && m.uid() != 0).then(|| format!("is owned by uid {}, neither this user (uid {}) nor root", m.uid(), uid))
    };
    make_absent(base, proc::create_private).map_err(|e| named(format!("cannot be made or read: {}", e)))?;
    let spelled = std::fs::symlink_metadata(base).ok().filter(|m| m.is_symlink());
    if let Some(why) = spelled.as_ref().and_then(strange) {
        return refuse(format!("is a link, which {}", why));
    }
    let dir = if spelled.is_some() { walk::canonical_path(base) } else { Some(base.to_path_buf()) };
    let meta = dir.as_ref().and_then(|d| std::fs::symlink_metadata(d).ok());
    let (Some(dir), Some(meta)) = (dir, meta) else {
        return Err(named("cannot be resolved".to_string()));
    };
    let judged = if meta.is_dir() { strange(&meta) } else { Some("is not a directory".to_string()) };
    match judged {
        Some(why) if spelled.is_some() => refuse(format!("resolves to {}, which {}", dir.display(), why)),
        Some(why) => refuse(why),
        None => Ok(dir),
    }
}

// spec: gate-sdk/SPEC.md §run-gates — native Windows: no owner is read, the directory's ACL being
// the privacy there
#[cfg(not(unix))]
fn owned_base(base: &Path, _uid: u32) -> Result<PathBuf, String> {
    Ok(base.to_path_buf())
}

// spec: gate-sdk/SPEC.md §run-gates — whether <base> resolves to the root of the work tree holding
// <here>, or to <here> itself outside any
fn names_tree_root(here: &str, base: &str) -> Result<bool, String> {
    let top = walk::toplevel_in_opt(here)?.unwrap_or_else(|| here.to_string());
    let root = walk::canonical_path(&top);
    Ok(root.is_some() && walk::canonical_path(base) == root)
}

// spec: gate-sdk/SPEC.md §run-gates — each absent level made by an exclusive create, which follows no
// link; a name taken meanwhile is accepted as a real directory alone, and a link there is named
#[cfg(unix)]
fn make_absent(dir: &Path, create: fn(&Path) -> std::io::Result<()>) -> std::io::Result<()> {
    match std::fs::metadata(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        read => return read.map(|_| ()),
    }
    if let Some(up) = dir.parent() {
        make_absent(up, |d| std::fs::create_dir(d))?;
    }
    create(dir).or_else(|e| match std::fs::symlink_metadata(dir) {
        Ok(m) if m.is_dir() => Ok(()),
        Ok(m) if m.is_symlink() => Err(std::io::Error::new(e.kind(), format!(
            "{} is a link to {}, which does not exist",
            dir.display(),
            std::fs::read_link(dir).unwrap_or_default().display()
        ))),
        _ => Err(e),
    })
}

// spec: gate-sdk/SPEC.md §run-gates — only an unfiltered run of the configured registry writes the
// timings and the writes file, so no reader sums a subset.
fn writes_timings(only: &[String], paths: &[String], explicit: bool) -> bool {
    only.is_empty() && paths.is_empty() && !explicit
}

// spec: gate-sdk/SPEC.md §run-gates — the grammar the timings file and the writes file share: a row
// per member `value` answers for, in registry order, and `TOTAL` last
fn measured(order: &[Selected], outcomes: &[Outcome], value: impl Fn(&Outcome) -> Option<u128>) -> String {
    let mut body = String::new();
    let mut total: u128 = 0;
    for (s, o) in order.iter().zip(outcomes) {
        let Some(n) = value(o) else { continue };
        body.push_str(&format!("{} {}\n", s.name, n));
        total += n;
    }
    body.push_str(&format!("TOTAL {}\n", total));
    body
}

fn elapsed(o: &Outcome) -> Option<u128> {
    o.skipped.is_none().then_some(o.ms)
}

fn wrote(o: &Outcome) -> Option<u128> {
    o.wrote.map(u128::from)
}

fn write_measured(path: &Path, body: String) {
    if let Some(dir) = path.parent() {
        let _ = walk::make_scratch(dir);
    }
    let _ = std::fs::write(path, body);
}

// spec: gate-sdk/SPEC.md §run-gates — the `--json` document's version, under the verdict-contract rule
const CONTRACT: &str = "1.3.0";

pub fn run(args: &[String]) -> i32 {
    let parsed = match parse(args) {
        Ok(p) => p,
        Err((e, json)) => {
            eprintln!("{}: {}", TOOL, e.message);
            if e.usage {
                eprintln!("{}", USAGE);
            }
            return answer(json, Err(exit::Kind::Usage));
        }
    };
    // spec: gate-sdk/SPEC.md §The bin/-tool contract — a help request is the usage text on stdout at
    // exit 0, and it is answered before any knob is read: the text describes the arm roster, which is
    // a property of the binary rather than of the tree it was pointed at
    if parsed.help {
        println!("{}", USAGE);
        return 0;
    }
    answer(parsed.json, battery(&parsed))
}

// spec: gate-sdk/SPEC.md §run-gates — under `--json` the document is the arm's last write: the run's
// at its verdict status, or the error document where the arm itself refused or failed
fn answer(json: bool, result: Result<(i32, String), exit::Kind>) -> i32 {
    match result {
        Ok((code, document)) => {
            if json {
                print!("{}", document);
            }
            code
        }
        Err(kind) => {
            if json {
                print!("{}", exit::error_document(CONTRACT, kind));
            }
            kind.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §run-gates — the registry resolution `--run` and `--verdict-key` share
pub(crate) struct Registry {
    pub(crate) list: String,
    pub(crate) list_text: String,
    pub(crate) explicit: bool,
    pub(crate) kit_roots: Vec<String>,
    pub(crate) resolve_dirs: Vec<String>,
    pub(crate) members: Vec<String>,
}

// spec: gate-sdk/SPEC.md §run-gates — each refusal and failure names its kind, under the caller's tag
pub(crate) fn registry_of(tag: &str, gates_dir: Option<&str>) -> Result<Registry, exit::Kind> {
    // spec: gate-sdk/SPEC.md §Output contract — a run outside a git repository is refused at 2 before
    // anything is read, since its pass would carry no tree to key it
    match walk::toplevel_fault() {
        Ok(_) => {}
        Err(f) if f.kind == exit::Kind::Refused => {
            eprintln!("{}: not inside a git repository", tag);
            return Err(f.kind);
        }
        Err(f) => {
            eprintln!("{}: {}", tag, f);
            return Err(f.kind);
        }
    }
    let configured_dir = match walk::knob_scalar("GATE_SDK_GATES_DIR") {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}: {}", tag, e);
            return Err(exit::Kind::Refused);
        }
    };
    let gates_dir = gates_dir.map_or_else(|| configured_dir.clone(), walk::anchored);
    let explicit = gates_dir != configured_dir;
    let list = registry::list_path(&gates_dir);
    let list_text = match exit::read_configured(&list, "registry") {
        Ok(t) => t,
        Err(f) => {
            eprintln!("{}: {}", tag, f);
            if explicit && f.kind == exit::Kind::Refused {
                steer(tag, &gates_dir, &configured_dir);
            }
            return Err(f.kind);
        }
    };
    let members = registry::members(&list_text);
    if members.is_empty() {
        eprintln!("{}: {} names no gates", tag, list);
        return Err(exit::Kind::Refused);
    }
    // spec: gate-sdk/SPEC.md §Layout and configuration — the kit roots absolutized, so the
    // unresolved-member report names the paths every dispatcher resolves
    let kit_roots = match walk::kit_roots_abs() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}: {}", tag, e);
            return Err(exit::Kind::Refused);
        }
    };
    let resolve_dirs = registry::resolve_dirs(&gates_dir, &kit_roots);
    Ok(Registry {
        list,
        list_text,
        explicit,
        kit_roots,
        resolve_dirs,
        members,
    })
}

// spec: gate-sdk/SPEC.md §run-gates — a bare run's selection: every member, with no arguments
pub(crate) fn bare(members: &[String]) -> Vec<Selected> {
    members
        .iter()
        .map(|m| Selected {
            name: m.clone(),
            args: Vec::new(),
        })
        .collect()
}

// spec: gate-sdk/SPEC.md §run-gates — the run itself: its verdict status and, under `--json`, its
// document; every refusal and failure before the verdict names its kind
fn battery(parsed: &Args) -> Result<(i32, String), exit::Kind> {
    // spec: gate-sdk/SPEC.md §run-gates — ahead of the registry, so an older binary's refusal of a
    // newer tree's settings is read beside its likely cause
    crate::installer::lock::print_binary_note();
    let json = parsed.json;
    // spec: gate-sdk/SPEC.md §run-gates — under `--json` the transcript moves to stderr, so stdout
    // carries the document alone
    let mut w: Box<dyn Write> = if json { Box::new(std::io::stderr()) } else { Box::new(std::io::stdout()) };
    let knob = |n: &str| walk::knob_scalar(n);
    let Registry {
        list,
        list_text,
        explicit,
        kit_roots,
        resolve_dirs,
        members,
    } = registry_of(TOOL, parsed.gates_dir.as_deref())?;

    // spec: gate-sdk/SPEC.md §run-gates — the selection is read only where a log is written, and a
    // value it refuses stops the run before the first member, an empty `--for` selection included
    let sarif_path = std::env::var(sarif::KNOB).unwrap_or_default();
    let selection = if sarif_path.is_empty() {
        sarif::Selection::All
    } else {
        match sarif::Selection::parse(&std::env::var(sarif::RESULTS_KNOB).unwrap_or_default()) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{}: {}", TOOL, e);
                return Err(exit::Kind::Refused);
            }
        }
    };
    let store = match crate::verdict_store::configured() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}: {}", TOOL, e);
            return Err(e.kind);
        }
    };
    let (unset, tmp_env) = match member_unset(false).and_then(|u| Ok((u, member_tmp_env()?))) {
        Ok(u) => u,
        Err(e) => {
            eprintln!("{}: {}", TOOL, e);
            return Err(exit::Kind::Refused);
        }
    };
    if !unset.is_empty() {
        if let Err(e) = locators_agree(&unset) {
            eprintln!("{}: {}", TOOL, e);
            return Err(exit::Kind::Refused);
        }
    }
    let required = match require_applicable() {
        Ok(on) => (on || parsed.require_applicable) && !parsed.only.is_empty(),
        Err(e) => {
            eprintln!("{}: {}", TOOL, e);
            return Err(exit::Kind::Refused);
        }
    };
    if let Err(e) = overlay_notes() {
        eprintln!("{}: {}", TOOL, e);
        return Err(exit::Kind::Refused);
    }

    let selected: Vec<Selected> = if !parsed.only.is_empty() {
        select_only(&members, &list, &resolve_dirs, &parsed.only, parsed.only_args.as_deref())?
    } else if !parsed.paths.is_empty() {
        // spec: gate-sdk/SPEC.md §run-gates — the kit roots relative to the working directory the door
        // set to the toplevel, since the given paths are repo-relative
        let kit_roots_here = match walk::kit_roots() {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{}: {}", TOOL, e);
                return Err(exit::Kind::Refused);
            }
        };
        if let Some((_, why)) = registry::malformed(&list, &list_text, &resolve_dirs).first() {
            eprintln!("{}: {}", TOOL, why);
            return Err(exit::Kind::Refused);
        }
        let s = select_for(&mut *w, &members, &resolve_dirs, &kit_roots_here, &parsed.paths)?;
        if s.is_empty() {
            let _ = write!(w, "\n===== gates summary =====\nno coupled gate for the given path(s); nothing to run.\n");
            let _ = w.flush();
            if sarif_path.is_empty() && !json {
                return Ok((0, String::new()));
            }
            let provenance = provenance_of(sarif::Scope::For, &[], &resolve_dirs);
            if !sarif_path.is_empty() {
                if let Err(e) = write_log(&sarif_path, &list, &provenance, sarif::Scope::For, selection, &[], &[]) {
                    eprintln!("{}: {}", TOOL, e);
                    return Err(exit::Kind::Tool);
                }
            }
            return Ok((0, document(0, sarif::Scope::For, &provenance, Vec::new(), &[])));
        }
        s
    } else {
        bare(&members)
    };
    let order = ordering(&selected, &members, &list, &resolve_dirs).map_err(|e| {
        eprintln!("{}: {}", TOOL, e);
        e.kind
    })?;

    let tmp_dir = match knob("GATE_SDK_TMP_DIR") {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}: {}", TOOL, e);
            return Err(exit::Kind::Refused);
        }
    };
    let scratch = match run_scratch() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}: {} — treating as failure (not clean)", TOOL, e);
            return Err(e.kind);
        }
    };

    let self_exe = match crate::proc::self_image() {
        Ok(p) => p.display().to_string(),
        Err(e) => {
            eprintln!(
                "{}: cannot resolve this binary's own path: {} — treating as failure (not clean)",
                TOOL, e
            );
            return Err(exit::Kind::Tool);
        }
    };

    let spec_base = match run_spec_base() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}: {}", TOOL, e);
            return Err(exit::Kind::Refused);
        }
    };
    let bounds = match bounds() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}: {}", TOOL, e);
            return Err(exit::Kind::Refused);
        }
    };
    let gates = match watched() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}: {} — treating as failure (not clean)", TOOL, e);
            return Err(exit::Kind::Tool);
        }
    };
    let scratch_path = scratch.to_path_buf();
    let d = Dispatch {
        resolve_dirs: &resolve_dirs,
        self_exe: &self_exe,
        list: &list,
        list_text: &list_text,
        scratch: &scratch_path,
        spec_base: &spec_base,
        env: &[],
        unset: &unset,
        tmp_env: &tmp_env,
        bounds,
        gates: &gates,
    };

    let (scope, omissions) = if !parsed.only.is_empty() {
        (sarif::Scope::Only, Vec::new())
    } else if !parsed.paths.is_empty() {
        (sarif::Scope::For, Vec::new())
    } else {
        let declared = registry::omissions(&list_text);
        let omissions = declared
            .into_iter()
            .map(|(line, name, reason)| sarif::Omission { line, name, reason })
            .collect();
        (sarif::Scope::Registry, omissions)
    };
    // spec: gate-sdk/SPEC.md §run-gates — the store's key is read before the first member runs
    let before = store
        .as_ref()
        .filter(|_| scope == sarif::Scope::Registry)
        .map(|_| provenance_of(scope, &selected, &resolve_dirs));

    let outcomes = dispatch_all(&d, &selected, &order, required);
    gates.over();
    drop(scratch);

    if writes_timings(&parsed.only, &parsed.paths, explicit) {
        let under = PathBuf::from(&tmp_dir);
        write_measured(&crate::walk::child(&under, "gate-timings.txt"), measured(&selected, &outcomes, elapsed));
        if cfg!(target_os = "linux") {
            write_measured(&crate::walk::child(&under, "gate-writes.txt"), measured(&selected, &outcomes, wrote));
        }
    }

    let verbose = std::env::var("GATE_SDK_VERBOSE").map(|v| !v.is_empty()).unwrap_or(false);
    let mut lead = if parsed.paths.is_empty() { "" } else { "\n" };
    for (s, o) in selected.iter().zip(&outcomes) {
        if !o.failed && o.skipped.is_none() && !verbose {
            continue;
        }
        let _ = writeln!(w, "{}===== {} =====", lead, s.name);
        lead = "\n";
        let body = trim_trailing_newlines(&o.output);
        if !body.is_empty() {
            let _ = w.write_all(body);
            let _ = w.write_all(b"\n");
        }
        let _ = writeln!(w, "{}", o.tail);
    }
    let _ = writeln!(w, "{}===== gates summary =====", lead);
    report_omissions(&mut *w, &list_text);
    let failed: Vec<&str> = selected
        .iter()
        .zip(&outcomes)
        .filter(|(_, o)| o.failed)
        .map(|(s, _)| s.name.as_str())
        .collect();
    let code = if failed.is_empty() {
        let _ = writeln!(w, "All {} gates passed.", selected.len());
        0
    } else {
        let _ = writeln!(
            w,
            "{} of {} gates FAILED: {}",
            failed.len(),
            selected.len(),
            failed.join(" ")
        );
        verdict_status(&outcomes)
    };
    // spec: gate-sdk/SPEC.md §run-gates — the skipped list on a line of its own, so a reader of the
    // `FAILED:` line never meets a skipped name
    let skipped: Vec<&str> = selected
        .iter()
        .zip(&outcomes)
        .filter(|(_, o)| o.skipped.is_some())
        .map(|(s, _)| s.name.as_str())
        .collect();
    if !skipped.is_empty() {
        let _ = writeln!(w, "{} skipped: {}", skipped.len(), skipped.join(" "));
    }
    let inert: Vec<&str> = selected
        .iter()
        .zip(&outcomes)
        .filter(|(_, o)| inert_outcome(o))
        .map(|(s, _)| s.name.as_str())
        .collect();
    if let Some(line) = inert_line(&inert) {
        let _ = writeln!(w, "{}", line);
    }
    if let Some(line) = unmatched_line(outcomes.iter().filter(|o| !o.failed).map(|o| &o.output[..])) {
        let _ = writeln!(w, "{}", line);
    }
    let _ = w.flush();
    let provenance =
        (!sarif_path.is_empty() || store.is_some() || json).then(|| provenance_of(scope, &selected, &resolve_dirs));
    // spec: gate-sdk/SPEC.md §run-gates — the SARIF log is written once after the verdict lines,
    // and only an unwritable path changes the exit status
    if let Some(provenance) = provenance.as_ref().filter(|_| !sarif_path.is_empty()) {
        let lines = registry::member_lines(&list_text);
        let members: Vec<sarif::Member> = selected
            .iter()
            .zip(&outcomes)
            .map(|(s, o)| sarif::Member {
                name: &s.name,
                registry_line: lines.iter().find(|(_, n)| *n == s.name).map(|(l, _)| *l),
                failed: o.failed,
                tail: &o.tail,
                output: o.required.as_deref().map_or(&o.output[..], str::as_bytes),
                skipped: o.skipped.as_deref().map(skip_reason),
                invariant: declared(&s.name, &resolve_dirs, &spec_base),
                kit: member_kit(&s.name, &resolve_dirs, &kit_roots),
                exit: o.exit,
            })
            .collect();
        if let Err(e) = write_log(&sarif_path, &list, provenance, scope, selection, &members, &omissions) {
            eprintln!("{}: {}", TOOL, e);
            return Err(exit::Kind::Tool);
        }
    }
    // spec: gate-sdk/SPEC.md §run-gates — the store follows the log, keeping a judged registry run
    // whose key did not move while its members ran and that judged no message records
    if let (Some(dir), Some(provenance), true) = (&store, &provenance, crate::verdict_store::records_unset()) {
        if let Some((name, body)) = crate::verdict_store::entry(scope, code, provenance) {
            if !before.as_ref().is_some_and(|b| crate::verdict_store::steady(b, provenance)) {
                let _ = writeln!(w, "verdict store: the tree or the gate set moved while members ran; nothing stored");
                let _ = w.flush();
            } else if let Err(e) = crate::verdict_store::write(dir, &name, &body) {
                eprintln!("{}: {}", TOOL, e);
                return Err(exit::Kind::Tool);
            }
        }
    }
    let document = match provenance.filter(|_| json) {
        Some(p) => {
            let entries = selected.iter().zip(&outcomes).map(|(s, o)| member_entry(&s.name, o)).collect();
            document(code, scope, &p, entries, &omissions)
        }
        None => String::new(),
    };
    Ok((code, document))
}

// spec: gate-sdk/SPEC.md §Output contract — the inert verdict: a green member whose last clean line
// is the not-applicable one asserted nothing
fn inert_outcome(o: &Outcome) -> bool {
    !o.failed && o.skipped.is_none() && sarif::green(&o.output, &o.tail).0 == "notApplicable"
}

// spec: gate-sdk/SPEC.md §run-gates — the inert line, apart from the summary and on no two-space
// verdict prefix; nothing where no member is inert
fn inert_line(names: &[&str]) -> Option<String> {
    (!names.is_empty())
        .then(|| format!("inert: {} asserted nothing (not applicable): {}", names.len(), names.join(", ")))
}

// spec: gate-sdk/SPEC.md §run-gates — the unmatched line over the green members' outputs: each knob
// whose whole corpus is gone, once, in the order the members printed it
fn unmatched_line<'a>(outputs: impl Iterator<Item = &'a [u8]>) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    for output in outputs {
        for line in String::from_utf8_lossy(output).lines() {
            match crate::knobs::dead_path::whole_note(line) {
                Some(n) if !names.iter().any(|x| x == n) => names.push(n.to_string()),
                _ => {}
            }
        }
    }
    (!names.is_empty())
        .then(|| format!("unmatched: {} knob(s) match no file at all: {}", names.len(), names.join(", ")))
}

// spec: gate-sdk/SPEC.md §run-gates — one member's entry: its kind, its status where it ran, a
// skipped member's prerequisite, and an `error` member's cause
fn member_entry(name: &str, o: &Outcome) -> Value {
    let kind = if o.skipped.is_some() {
        "skipped"
    } else if !o.failed {
        sarif::green(&o.output, &o.tail).0
    } else if !o.errored {
        "fail"
    } else {
        "error"
    };
    let mut m = Map::new();
    m.insert("name".into(), json!(name));
    m.insert("kind".into(), json!(kind));
    if let Some(c) = o.exit {
        m.insert("exit".into(), json!(c));
    }
    if let Some(p) = &o.skipped {
        m.insert("after".into(), json!(p));
    }
    if o.failed && o.errored {
        let cause = match o.exit {
            _ if o.required.is_some() => REQUIRED_CAUSE,
            _ if o.stopped == Some(proc::Bound::Stall) => STALLED_CAUSE,
            _ if o.stopped == Some(proc::Bound::Cap) => CAPPED_CAUSE,
            None => exit::Kind::Refused.word(),
            Some(c) if c == exit::REFUSED => exit::Kind::Refused.word(),
            Some(_) => exit::Kind::Tool.word(),
        };
        m.insert("error".into(), json!(cause));
    }
    Value::Object(m)
}

// spec: gate-sdk/SPEC.md §The knob file — the overlay switch judged before the first member, and under
// `off` one stderr note per overlay file present
pub(crate) fn overlay_notes() -> Result<(), String> {
    crate::knobs::overlays()?;
    for p in crate::knobs::unread_overlays() {
        eprintln!("{}", overlay_note(&p));
    }
    Ok(())
}

fn overlay_note(path: &str) -> String {
    format!("note: {} is a local knob overlay, unread under {}=off", path, crate::knobs::OVERLAYS_VAR)
}

// spec: gate-sdk/SPEC.md §run-gates — the requirement's knob, its `error` value and its verdict tail
pub(crate) const REQUIRE_APPLICABLE: &str = "GATE_SDK_REQUIRE_APPLICABLE";
const REQUIRED_CAUSE: &str = "notApplicable";
const STALLED_CAUSE: &str = "stalled";
const CAPPED_CAUSE: &str = "capped";
const REQUIRED_TAIL: &str = "not applicable, required";

fn require_applicable() -> Result<bool, String> {
    requirement(&walk::knob_scalar(REQUIRE_APPLICABLE)?)
}

fn requirement(value: &str) -> Result<bool, String> {
    match value {
        "off" => Ok(false),
        "on" => Ok(true),
        other => Err(format!("{} must be off|on (got '{}')", REQUIRE_APPLICABLE, other)),
    }
}

// spec: gate-sdk/SPEC.md §run-gates — a named member reporting not applicable becomes an error that
// still ran: its exit stays 0, and its clean line is kept as its SARIF message
fn require(o: &mut Outcome, name: &str, invariant: String) {
    if o.failed {
        return;
    }
    let (kind, line) = sarif::green(&o.output, &o.tail);
    if kind != "notApplicable" {
        return;
    }
    o.tail = format!("  FAIL: {} ({}){}", name, REQUIRED_TAIL, invariant);
    o.failed = true;
    o.errored = true;
    o.required = Some(line);
}

// spec: gate-sdk/SPEC.md §run-gates — the `--json` document: one object, keys sorted, no
// insignificant whitespace
fn document(code: i32, scope: sarif::Scope, provenance: &Provenance, members: Vec<Value>, omissions: &[sarif::Omission]) -> String {
    let verdict = match code {
        0 => "pass",
        1 => "fail",
        _ => "error",
    };
    let omitted: Vec<Value> = omissions.iter().map(|o| json!({ "name": o.name, "reason": o.reason })).collect();
    let doc = json!({
        "contract": CONTRACT,
        "verdict": verdict,
        "scope": scope.word(),
        "provenance": provenance.block(),
        "members": members,
        "omitted": omitted,
    });
    format!("{}\n", doc)
}

// spec: gate-sdk/SPEC.md §run-gates — the run's verdict: `fail` where any member exited 1, else
// `error` where any other member failed without judging, else `pass`; a violation found outranks
// an error beside it
pub(crate) fn verdict_status(outcomes: &[Outcome]) -> i32 {
    if outcomes.iter().any(|o| o.failed && !o.errored) {
        1
    } else if outcomes.iter().any(|o| o.errored) {
        exit::TOOL
    } else {
        0
    }
}

// spec: gate-sdk/SPEC.md §run-gates — the selection and the knob layers as `gateSet` reads them,
// each member's resolved file and each present layer's file hashed; a file the run cannot read
// leaves the set unfillable, so it is absent
fn set_members(selected: &[Selected], resolve_dirs: &[String]) -> Option<crate::provenance::GateSet> {
    let members = selected
        .iter()
        .map(|s| {
            let file = match registry::resolve(&s.name, resolve_dirs) {
                Some(p) => Some(crate::sha256::hex(&std::fs::read(p).ok()?)),
                None => None,
            };
            Some(crate::provenance::SetMember {
                name: s.name.clone(),
                file,
                args: s.args.clone(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let layers = knob_layers(&crate::knobs::layer_files().ok()?)?;
    Some(crate::provenance::GateSet { members, layers })
}

// spec: gate-sdk/SPEC.md §run-gates — a layer whose file is absent contributes no line, and one that
// exists but cannot be read leaves the set unfillable
fn knob_layers(files: &[crate::knobs::LayerFile]) -> Option<Vec<crate::provenance::KnobLayer>> {
    let mut out = Vec::new();
    for f in files {
        let bytes = match std::fs::read(&f.path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return None,
        };
        out.push(crate::provenance::KnobLayer {
            kit: f.kit.to_string(),
            layer: f.layer.to_string(),
            digest: crate::sha256::hex(&bytes),
        });
    }
    Some(out)
}

// spec: gate-sdk/SPEC.md §run-gates — the block collected once per run, for the log and the store
pub(crate) fn provenance_of(scope: sarif::Scope, selected: &[Selected], resolve_dirs: &[String]) -> Provenance {
    let set = set_members(selected, resolve_dirs);
    // spec: gate-sdk/SPEC.md §run-gates — the block's kit roots in their repo-relative spelling
    let roots_here = walk::kit_roots().unwrap_or_default();
    crate::provenance::collect(&roots_here, set.as_ref().map(|s| (scope.word(), s)))
}

fn write_log(
    path: &str,
    list: &str,
    provenance: &Provenance,
    scope: sarif::Scope,
    selection: sarif::Selection,
    members: &[sarif::Member],
    omissions: &[sarif::Omission],
) -> Result<(), String> {
    let run = sarif::Run {
        registry: list,
        provenance,
        scope,
        selection,
    };
    let body = sarif::render(&run, members, omissions, &|p| match Path::new(p).metadata() {
        Ok(m) if m.is_file() => Some(sarif::Artifact::File),
        Ok(m) if m.is_dir() => Some(sarif::Artifact::Directory),
        _ => None,
    });
    sarif::write(path, &body)
}

// spec: gate-sdk/SPEC.md §run-gates — a rule's `properties.kit`: the kit root its member resolved
// from, none for the consumer's gates dir at index 0
pub(crate) fn member_kit(name: &str, resolve_dirs: &[String], kit_roots: &[String]) -> Option<String> {
    let (i, _) = registry::resolve_at(name, resolve_dirs)?;
    let root = kit_roots.get(i.checked_sub(1)?)?;
    Some(crate::provenance::kit_name(root))
}

pub(crate) fn trim_trailing_newlines(b: &[u8]) -> &[u8] {
    let mut end = b.len();
    while end > 0 && b[end - 1] == b'\n' {
        end -= 1;
    }
    &b[..end]
}

// spec: gate-sdk/SPEC.md §run-gates — the `--only` steer: a positional that is really a member of
// the *default* registry earns the remedy beside the refusal, never a run it did not ask for
fn steer(tag: &str, arg: &str, configured_dir: &str) {
    let default_list = registry::list_path(configured_dir);
    let Ok(text) = std::fs::read_to_string(&default_list) else {
        return;
    };
    if !registry::members(&text).iter().any(|m| m == arg) {
        return;
    }
    if let Ok(door) = gates::door_command(&format!("--only {}", arg)) {
        eprintln!(
            "{}: '{}' is a gate registered in {}, not a gates dir — run it with: {}",
            tag, arg, default_list, door
        );
    }
}

// spec: gate-sdk/SPEC.md §run-gates — the worker pool on `std::thread` and `std::sync` alone, each
// member claimed off one shared board in registry order once its start conditions hold
fn dispatch_all(d: &Dispatch, selected: &[Selected], order: &[Order], required: bool) -> Vec<Outcome> {
    let n = selected.len();
    let slots: Vec<Mutex<Option<Outcome>>> = (0..n).map(|_| Mutex::new(None)).collect();
    let board = Mutex::new(Board {
        step: vec![Step::Waiting; n],
        held: Vec::new(),
    });
    let turn = Condvar::new();
    let workers = jobs().min(n.max(1));
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = {
                    let mut b = board.lock().expect("the battery's board is poisoned");
                    loop {
                        match b.claim(order) {
                            Claim::Run(i) => break i,
                            Claim::Wait => b = turn.wait(b).expect("the battery's board is poisoned"),
                            Claim::Drained => {
                                turn.notify_all();
                                return;
                            }
                        }
                    }
                };
                // spec: gate-sdk/SPEC.md §run-gates — a member's dispatch that panics still finishes
                // on the board, so no member waiting on it waits forever
                let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut o = dispatch_one(d, i, &selected[i]);
                    if required {
                        require(&mut o, &selected[i].name, invariant(d, &selected[i].name));
                    }
                    o
                }));
                let passed = done.as_ref().is_ok_and(|o| !o.failed);
                if let Ok(o) = done {
                    *slots[i].lock().expect("a battery result slot is poisoned") = Some(o);
                }
                board.lock().expect("the battery's board is poisoned").finish(i, passed, order);
                turn.notify_all();
            });
        }
    });
    let step = board.into_inner().expect("the battery's board is poisoned").step;
    slots
        .into_iter()
        .enumerate()
        .map(|(i, m)| {
            if let Step::Skipped(j) = step[i] {
                return Outcome {
                    tail: format!("{}{} ({})", SKIP_PREFIX, selected[i].name, skip_reason(&selected[j].name)),
                    output: Vec::new(),
                    failed: false,
                    errored: false,
                    exit: None,
                    required: None,
                    skipped: Some(selected[j].name.clone()),
                    stopped: None,
                    ms: 0,
                    wrote: None,
                };
            }
            m.into_inner()
                .expect("a battery result slot is poisoned")
                .unwrap_or_else(|| Outcome {
                    tail: format!(
                        "  FAIL: {} ({}){}",
                        selected[i].name,
                        DISPATCH_TAIL,
                        invariant(d, &selected[i].name)
                    ),
                    output: b"the worker pool returned no result for this member".to_vec(),
                    failed: true,
                    errored: true,
                    exit: Some(exit::TOOL),
                    required: None,
                    skipped: None,
                    stopped: None,
                    ms: 0,
                    wrote: None,
                })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Waiting,
    Running,
    Passed,
    Failed,
    // spec: gate-sdk/SPEC.md §run-gates — never started; the gate-set position of the prerequisite named
    Skipped(usize),
}

#[derive(Debug, PartialEq, Eq)]
enum Claim {
    Run(usize),
    Wait,
    Drained,
}

// spec: gate-sdk/SPEC.md §run-gates — the pool's start conditions, read and moved under one lock:
// each member's step and the `exclusive=` groups a running member holds
struct Board {
    step: Vec<Step>,
    held: Vec<String>,
}

impl Board {
    // spec: gate-sdk/SPEC.md §run-gates — the first waiting member in registry order whose
    // prerequisites have all finished and whose group is free, skipping on the way each one a
    // finished prerequisite failed
    fn claim(&mut self, order: &[Order]) -> Claim {
        let mut waiting = false;
        for (i, o) in order.iter().enumerate() {
            if self.step[i] != Step::Waiting {
                continue;
            }
            let after = &o.after;
            if after.iter().any(|&j| matches!(self.step[j], Step::Waiting | Step::Running)) {
                waiting = true;
                continue;
            }
            if let Some(&j) = after.iter().find(|&&j| self.step[j] != Step::Passed) {
                self.step[i] = Step::Skipped(j);
                continue;
            }
            if let Some(g) = &o.exclusive {
                if self.held.contains(g) {
                    waiting = true;
                    continue;
                }
                self.held.push(g.clone());
            }
            self.step[i] = Step::Running;
            return Claim::Run(i);
        }
        if waiting {
            Claim::Wait
        } else {
            Claim::Drained
        }
    }

    fn finish(&mut self, i: usize, passed: bool, order: &[Order]) {
        self.step[i] = if passed { Step::Passed } else { Step::Failed };
        if let Some(g) = &order[i].exclusive {
            self.held.retain(|h| h != g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §run-gates — the run scratch lies under the tmp dir absolutized at the
    // invoker's root, a relative value included, and a dispatched child's `TMPDIR` lies under it
    // with the run scratch, mode 700 where it lies apart from the tmp dir, heading its git ceiling
    #[test]
    fn the_run_scratch_roots_under_the_tmp_dir_and_heads_each_childs_ceiling() {
        let _knobs = crate::knobenv::lock();
        let here = crate::scratch::temp(format!("checkwright-run-scratch-test.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&here);
        std::fs::create_dir_all(&here).unwrap();
        let here_s = walk::abs_against(&here.display().to_string(), ".");
        roots_and_heads(&here_s, "rel/tmp");
        roots_and_heads(&here_s, "rel/apart");
        let _ = std::fs::remove_dir_all(&here);
    }

    fn roots_and_heads(here_s: &str, base: &str) {
        let root = PathBuf::from(walk::abs_against(here_s, base));
        let scratch = run_scratch_at(here_s, base, "./rel/tmp").unwrap();
        assert_eq!(scratch.parent(), Some(root.as_path()), "the run scratch is a child of its absolutized directory");
        assert!(walk::path_root(&scratch.display().to_string()).is_some() && scratch.is_dir());
        assert!(root.join(".gitignore").is_file(), "the directory the run made ignores itself");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |d: &Path| std::fs::metadata(d).unwrap().permissions().mode() & 0o777;
            let plain = root.join("plain");
            std::fs::create_dir(&plain).unwrap();
            let want = if base == "rel/tmp" { mode(&plain) } else { 0o700 };
            assert_eq!(mode(&scratch), want, "{}: the run scratch's mode", base);
        }

        let tmpdir = scratch.join("t0");
        std::fs::create_dir_all(&tmpdir).unwrap();
        let env = proc::scratch_env(&tmpdir, &scratch);
        let get = |k: &str| env.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()).unwrap();
        assert_eq!(get("TMPDIR"), tmpdir.display().to_string());
        assert_eq!(get("TMP"), tmpdir.display().to_string(), "a Windows child reads TMP, so it names the same private dir");
        let sep = if cfg!(windows) { ';' } else { ':' };
        assert_eq!(get("GIT_CEILING_DIRECTORIES").split(sep).next(), Some(scratch.display().to_string().as_str()));

        #[cfg(unix)]
        {
            let script = r#"printf '%s\n%s\n' "$TMPDIR" "$GIT_CEILING_DIRECTORIES""#;
            let args: Vec<String> = ["-c", script].iter().map(|s| s.to_string()).collect();
            let done = proc::dispatch(&crate::programs::BASH, &args, &tmpdir, &scratch, &scratch.join("c0"), &[], &[], &watched().unwrap(), None).unwrap();
            let out = String::from_utf8(done.output).unwrap();
            let mut lines = out.lines();
            assert_eq!(lines.next(), Some(tmpdir.display().to_string().as_str()));
            let ceiling = lines.next().unwrap();
            assert_eq!(ceiling.split(sep).next(), Some(scratch.display().to_string().as_str()), "{}", ceiling);
        }
    }

    // spec: gate-sdk/SPEC.md §run-gates — a dead run's directory of the name is reclaimed, and a name
    // still taken is refused naming it, nothing written there: a file, a link, whose target stays
    // empty, and a directory this user cannot remove, which root always can
    #[test]
    fn a_taken_run_scratch_name_is_refused_and_a_leftover_is_reclaimed() {
        let _knobs = crate::knobenv::lock();
        let here = crate::scratch::temp(format!("checkwright-run-taken-test.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&here);
        std::fs::create_dir_all(here.join("apart")).unwrap();
        let here_s = walk::abs_against(&here.display().to_string(), ".");
        let name = PathBuf::from(walk::abs_against(&here_s, "apart")).join(format!("checkwright-run.{}", std::process::id()));
        for tmp_dir in ["apart", "tmp"] {
            let refused = |what: &str| {
                let e = run_scratch_at(&here_s, "apart", tmp_dir).expect_err(what);
                let named = format!("{}: a {} this run could not reclaim", name.display(), what);
                // path-dialect-exempt: run_scratch_at joins the name it refuses with `Path::join`, as this test does
                assert!(e.contains(&named), "{}", e);
            };
            std::fs::create_dir(&name).unwrap();
            std::fs::write(name.join("stale"), "x").unwrap();
            assert_eq!(run_scratch_at(&here_s, "apart", tmp_dir).as_ref(), Ok(&name));
            assert!(!name.join("stale").exists(), "a leftover is reclaimed empty");
            std::fs::remove_dir(&name).unwrap();

            std::fs::write(&name, "x").unwrap();
            refused("file");
            std::fs::remove_file(&name).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let away = here.join("away");
                let _ = std::fs::create_dir(&away);
                std::os::unix::fs::symlink(&away, &name).unwrap();
                refused("link");
                std::fs::remove_file(&name).unwrap();
                std::fs::remove_dir(&away).expect("the link's target was written");

                std::fs::create_dir(&name).unwrap();
                std::fs::write(name.join("held"), "x").unwrap();
                std::fs::set_permissions(&name, std::fs::Permissions::from_mode(0o500)).unwrap();
                if unsafe { libc::geteuid() } != 0 {
                    refused("directory");
                    assert!(name.join("held").is_file());
                }
                std::fs::set_permissions(&name, std::fs::Permissions::from_mode(0o700)).unwrap();
                std::fs::remove_dir_all(&name).unwrap();
            }
        }
        let _ = std::fs::remove_dir_all(&here);
    }

    // spec: gate-sdk/SPEC.md §run-gates — a named base another user owns is refused naming it and the
    // owner, itself or through a link, nothing written in it; a link to this user's directory resolves,
    // and a link to nothing is not created through
    #[cfg(unix)]
    #[test]
    fn a_named_base_another_user_owns_is_refused_unwritten() {
        use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
        let here = crate::scratch::temp(format!("checkwright-run-base-test.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&here);
        std::fs::create_dir_all(&here).unwrap();
        let here = walk::canonical_path(&here).unwrap();
        let (base, link) = (here.join("up/base"), here.join("link"));

        let made = owned_base(&base, proc::owner()).expect("an absent base is made");
        assert_eq!(made, base);
        assert_eq!(std::fs::metadata(&base).unwrap().permissions().mode() & 0o777, 0o700);
        symlink(&base, &link).unwrap();
        assert_eq!(owned_base(&link, proc::owner()).as_ref(), Ok(&base), "a link to this user's directory resolves");

        let me = std::fs::metadata(&base).unwrap().uid();
        if me != 0 {
            for (name, lead) in [(&base, ""), (&link, "is a link, which ")] {
                let e = owned_base(name, me + 1).expect_err("another user's base is used");
                let owner = format!("{} {}is owned by uid {}, neither this user (uid {}) nor root", name.display(), lead, me, me + 1);
                assert!(e.contains(&owner), "{}", e);
            }
            let to_root = here.join("to-root");
            symlink("/", &to_root).unwrap();
            let e = owned_base(&to_root, me + 1).expect_err("another user's link to root's directory is followed");
            assert!(e.contains("is a link, which is owned by uid"), "{}", e);
        }
        assert!(walk::list_dir(&base).unwrap().is_empty(), "a refused base was written");
        if std::fs::metadata("/").unwrap().uid() == 0 {
            assert_eq!(owned_base(Path::new("/"), me + 1), Ok(PathBuf::from("/")), "root's base is admitted");
        }

        std::fs::remove_file(&link).unwrap();
        let nowhere = here.join("nowhere");
        symlink(&nowhere, &link).unwrap();
        for name in [link.clone(), link.join("base")] {
            let e = owned_base(&name, me).expect_err("a link to nothing is created through");
            let what = format!("{} is a link to {}, which does not exist", link.display(), nowhere.display());
            assert!(e.contains(&what), "{}", e);
        }
        assert!(!nowhere.exists(), "a base was made through a link");
        let _ = std::fs::remove_dir_all(&here);
    }

    // spec: gate-sdk/SPEC.md §run-gates — the work tree's root is refused as the run-scratch dir under
    // every spelling, nothing written there, and a directory below it is taken
    #[test]
    fn the_work_trees_root_is_refused_as_the_run_scratch_dir() {
        let _knobs = crate::knobenv::lock();
        let here = crate::scratch::temp(format!("checkwright-run-root-test.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&here);
        std::fs::create_dir_all(here.join("sub")).unwrap();
        let here_s = walk::abs_against(&here.display().to_string(), ".");
        let init = proc::run(&crate::programs::GIT, &["init", "-q", here_s.as_str()]).expect("git spawns");
        assert!(init.stdout().is_some(), "git init failed: {:?}", init.failure_report());
        #[allow(unused_mut)]
        let mut spelled = vec![".".to_string(), "./".to_string(), "sub/..".to_string(), here_s.clone()];
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&here, here.join("sub/up")).unwrap();
            spelled.push("sub/up".to_string());
        }
        for base in &spelled {
            let e = run_scratch_at(&here_s, base, ".tmp").expect_err("the work tree's root is taken");
            assert!(e.contains("is the root of the work tree"), "{}: {}", base, e);
            assert!(!here.join(".gitignore").exists(), "{}: the root was made to ignore itself", base);
        }
        run_scratch_at(&here_s, "sub/ram", ".tmp").expect("a directory below the root is taken");
        let _ = std::fs::remove_dir_all(&here);
    }

    fn member_envs(value: &str, hook: bool, pin: &[(String, String)]) -> Vec<(String, Option<String>)> {
        let held = ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE", "GIT_ZZ", "HOME"].map(OsString::from);
        let unset = stripped(value, hook, held.into_iter()).unwrap();
        let mut cmd = std::process::Command::new("member");
        proc::member_env(&mut cmd, Path::new("/t"), Path::new("/s"), pin, &unset);
        cmd.get_envs()
            .map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(|v| v.to_string_lossy().into_owned())))
            .collect()
    }

    // spec: gate-sdk/SPEC.md §run-gates — a knob layer's line carries its content's digest and not
    // its path, and an absent layer contributes none
    #[test]
    fn a_knob_layer_line_digests_content_not_path() {
        let dir = crate::scratch::temp(format!("checkwright-knob-layers-test.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = |name: &str, body: &str| {
            let p = dir.join(name);
            std::fs::write(&p, body).unwrap();
            crate::knobs::LayerFile { kit: "gate-sdk", layer: "local", path: p.display().to_string() }
        };
        let one = knob_layers(&[file("a.knobs", "# layer 1\n")]).unwrap();
        let moved = knob_layers(&[file("b.knobs", "# layer 1\n")]).unwrap();
        let edited = knob_layers(&[file("c.knobs", "# layer 2\n")]).unwrap();
        assert_eq!(one[0].digest, moved[0].digest, "the layer's path moved its line");
        assert_ne!(one[0].digest, edited[0].digest, "the layer's content did not move its line");
        let absent = crate::knobs::LayerFile { kit: "gate-sdk", layer: "local", path: walk::child(&dir, "none").display().to_string() };
        assert!(knob_layers(&[absent]).unwrap().is_empty(), "an absent layer contributed a line");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §run-gates — a stripped `--run` member starts without each of git's
    // locators and keeps its private `TMPDIR`; a hook arm's keeps the commit's index and its
    // work-tree pin
    #[test]
    fn a_stripped_member_starts_without_the_locators_a_hook_member_keeping_its_index() {
        let run = member_envs("strip", false, &[]);
        let get = |envs: &[(String, Option<String>)], k: &str| envs.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        for name in proc::GIT_REPO_LOCATORS {
            assert_eq!(get(&run, name), Some(None), "a --run member keeps {}", name);
        }
        assert_eq!(get(&run, "TMPDIR"), Some(Some("/t".to_string())));
        let pin = vec![("GIT_WORK_TREE".to_string(), "/top".to_string())];
        assert_eq!(get(&run, "GIT_ZZ"), None, "strip removed a name outside the locators");
        let hook = member_envs("strip", true, &pin);
        assert_eq!(get(&hook, "GIT_INDEX_FILE"), None, "a hook member loses the commit's own index");
        for name in ["GIT_DIR", "GIT_PREFIX", "GIT_COMMON_DIR"] {
            assert_eq!(get(&hook, name), Some(None), "a hook member keeps {}", name);
        }
        assert_eq!(get(&hook, "GIT_WORK_TREE"), Some(Some("/top".to_string())), "the work-tree pin was stripped");

        let prefixed = member_envs("prefix", true, &pin);
        assert_eq!(get(&prefixed, "GIT_ZZ"), Some(None), "prefix kept an invented GIT_ name");
        assert_eq!(get(&prefixed, "GIT_DIR"), Some(None));
        assert_eq!(get(&prefixed, "HOME"), None, "prefix removed a name outside GIT_");
        assert_eq!(get(&prefixed, "GIT_INDEX_FILE"), None, "a hook member loses the commit's own index under prefix");
        assert_eq!(get(&prefixed, "GIT_WORK_TREE"), Some(Some("/top".to_string())), "the pin did not survive prefix");
        assert_eq!(
            get(&prefixed, "GIT_CEILING_DIRECTORIES").map(|v| v.is_some()),
            Some(true),
            "the ceiling is set after the strip"
        );

        assert_eq!(stripped("inherit", false, std::iter::empty()).unwrap(), Vec::<OsString>::new());
        let refused = stripped("strpi", true, std::iter::empty()).expect_err("a misspelt value read as a setting");
        assert!(
            refused.contains(MEMBER_GIT_ENV) && refused.contains("strpi") && refused.contains("inherit|strip|prefix"),
            "{}",
            refused
        );
    }

    // spec: gate-sdk/SPEC.md §run-gates — the write predicate over a bare run and the three
    // filtered ones
    #[test]
    fn only_a_bare_run_of_the_configured_registry_writes_timings() {
        let one = vec!["x".to_string()];
        assert!(writes_timings(&[], &[], false));
        assert!(!writes_timings(&one, &[], false));
        assert!(!writes_timings(&[], &one, false));
        assert!(!writes_timings(&[], &[], true));
    }

    // spec: gate-sdk/SPEC.md §run-gates — both files carry a row per member in registry order and
    // `TOTAL` last; a skipped member has no row in either, and one that never started none for writes
    #[test]
    fn the_two_measured_files_share_one_grammar_and_drop_what_has_no_reading() {
        let names = ["check-b", "check-a", "check-skipped", "check-unresolved"];
        let order: Vec<Selected> = names.iter().map(|n| Selected { name: n.to_string(), args: Vec::new() }).collect();
        let o = |ms: u128, wrote: Option<u64>, skipped: Option<&str>| Outcome {
            tail: String::new(),
            output: Vec::new(),
            failed: false,
            errored: false,
            exit: None,
            required: None,
            skipped: skipped.map(str::to_string),
            stopped: None,
            ms,
            wrote,
        };
        let outcomes = [o(7, Some(1024), None), o(5, Some(0), None), o(0, None, Some("check-b")), o(3, None, None)];
        assert_eq!(measured(&order, &outcomes, elapsed), "check-b 7\ncheck-a 5\ncheck-unresolved 3\nTOTAL 15\n");
        assert_eq!(measured(&order, &outcomes, wrote), "check-b 1024\ncheck-a 0\nTOTAL 1024\n");
        assert_eq!(measured(&[], &[], wrote), "TOTAL 0\n");
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — both branches of the resolution, and the
    // two shapes the mirror does not publish: a nested path and a non-SPEC document, each keeping
    // its repo-relative spelling rather than naming a page that is not there
    #[test]
    fn a_pointer_resolves_to_the_mirror_only_where_the_mirror_publishes_one() {
        let located = |p: &str, f: &str, b: &str| resolved_location(p, f, &SpecBase { url: b.to_string(), lockless: None });
        let resolved = |p: &str, f: &str, b: &str| located(p, f, b).0;
        assert!(!located("gate-sdk/SPEC.md", "X", "").1);
        assert!(located("gate-sdk/SPEC.md", "X", "https://example.test").1);
        assert!(!located("vendor/gate-sdk/SPEC.md", "X", "https://example.test").1);
        assert_eq!(
            resolved("gate-sdk/SPEC.md", "Consumer payload", ""),
            "gate-sdk/SPEC.md §Consumer payload"
        );
        assert_eq!(resolved("gate-sdk/SPEC.md", "", ""), "gate-sdk/SPEC.md");
        assert_eq!(
            resolved("gate-sdk/SPEC.md", "Consumer payload", "https://example.test"),
            "https://example.test/gate-sdk/SPEC#consumer-payload"
        );
        // comment-tier-exempt: a trailing slash is a local property of a hand-written knob value
        assert_eq!(
            resolved("gate-sdk/SPEC.md", "", "https://example.test/"),
            "https://example.test/gate-sdk/SPEC"
        );
        assert_eq!(
            resolved("canon-kit/SPEC.md", "bin/env-probe — the floor", "https://example.test"),
            format!(
                "https://example.test/canon-kit/SPEC#{}",
                crate::spec::anchor_slug("bin/env-probe — the floor")
            )
        );
        assert_eq!(
            resolved("vendor/gate-sdk/SPEC.md", "X", "https://example.test"),
            "vendor/gate-sdk/SPEC.md §X"
        );
        assert_eq!(
            resolved("docs/site-architecture.md", "X", "https://example.test"),
            "docs/site-architecture.md §X"
        );
    }

    // spec: gate-sdk/SPEC.md §Consumer payload — `{version}` is the lock's at print time, so the
    // knob file keeps its spelling over an upgrade; a lock naming none resolves in the tree whatever
    // the binary's release, and a value asking for none reads no lock
    #[test]
    fn a_template_value_names_the_installed_version_or_resolves_in_the_tree() {
        const VALUE: &str = "https://example.test/blob/v{version}/{dir}/SPEC.md";
        let dir = crate::scratch::temp(format!("cw-spec-base-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("cannot make the scratch tree");
        let shown = |value: &str| {
            resolved_location("canon-kit/SPEC.md", "check-md-refs", &spec_base(value, &dir, Some("0.99.0")))
        };
        let in_tree = ("canon-kit/SPEC.md §check-md-refs".to_string(), false);
        let lock = crate::installer::lock::path(&dir);
        for version in ["0.111.0", "0.112.0"] {
            let text = crate::installer::lock::Emit::new().ident("version", version).render();
            std::fs::write(&lock, text).expect("cannot write the scratch lock");
            let want = format!("https://example.test/blob/v{}/canon-kit/SPEC.md#check-md-refs", version);
            assert_eq!(shown(VALUE), (want, true));
        }
        std::fs::write(&lock, crate::installer::lock::Emit::new().render()).expect("cannot write the scratch lock");
        assert_eq!(shown(VALUE), in_tree, "a lock with no version");
        std::fs::write(&lock, "not json").expect("cannot write the scratch lock");
        assert_eq!(shown(VALUE), in_tree, "a lock that does not parse");
        assert_eq!(
            shown("https://example.test"),
            ("https://example.test/canon-kit/SPEC#check-md-refs".to_string(), true)
        );
        assert_eq!(
            shown("https://example.test/{dir}/spec.html"),
            ("https://example.test/canon-kit/spec.html#check-md-refs".to_string(), true)
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — with no lock, the binary's exact release fills
    // `{version}` for a pointer whose document the tree lacks, and every other pointer stays in the tree
    #[test]
    fn a_lockless_tree_takes_the_binary_s_release_only_for_a_document_it_lacks() {
        const VALUE: &str = "https://example.test/v{version}/{dir}/SPEC.md";
        let dir = crate::scratch::temp(format!("cw-spec-lockless-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("gate-sdk")).expect("cannot make the scratch tree");
        std::fs::write(dir.join("gate-sdk/SPEC.md"), "").expect("cannot write the scratch document");
        let shown = |kit: &str, value: &str, stamp: &str, exact: bool| {
            let base = spec_base(value, &dir, crate::provenance::exact_release(stamp, exact));
            resolved_location(&format!("{}/SPEC.md", kit), "Rule", &base)
        };
        let pointer = |kit: &str| (format!("{}/SPEC.md §Rule", kit), false);
        assert_eq!(shown("canon-kit", VALUE, "0.112.0", true), ("https://example.test/v0.112.0/canon-kit/SPEC.md#rule".to_string(), true));
        assert_eq!(shown("gate-sdk", VALUE, "0.112.0", true), pointer("gate-sdk"), "the tree holds the document");
        for (stamp, exact) in [("0.112.0-3-gabcdef0", false), ("0.112.0", false), ("", true), ("0.112", true)] {
            assert_eq!(shown("canon-kit", VALUE, stamp, exact), pointer("canon-kit"), "stamp '{}', exact {}", stamp, exact);
        }
        assert_eq!(shown("canon-kit", "", "0.112.0", true), pointer("canon-kit"), "an empty value");
        assert_eq!(
            shown("gate-sdk", "https://example.test", "0.112.0", true),
            ("https://example.test/gate-sdk/SPEC#rule".to_string(), true),
            "a value asking for no version"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: gate-sdk/SPEC.md §run-gates — the prefix is reserved AGAINST the two verdict prefixes
    // and against the overhead meter's content marker, both asserted rather than eyeballed
    #[test]
    fn the_invariant_lines_prefix_misses_every_verdict_reader() {
        assert!(!SPEC_LINE_PREFIX.starts_with("  PASS: "));
        assert!(!SPEC_LINE_PREFIX.starts_with("  FAIL: "));
        assert!(!SPEC_LINE_PREFIX.contains("FAIL: check-"));
        let line = format!("{}gate-sdk/SPEC.md §X — the rule it holds", SPEC_LINE_PREFIX);
        assert!(!line.starts_with("  PASS: ") && !line.starts_with("  FAIL: "));
        assert!(!line.contains("FAIL: check-"));
    }

    // spec: gate-sdk/SPEC.md §Reading a `couples=` field's reach — POSIX `case` matching: `*` and
    // `?` cross `/`, a bracket expression, a leading `*`, and an exact path matching only itself
    #[test]
    fn the_staged_matcher_reads_a_pattern_as_posix_case_matching() {
        assert!(staged_matches("docs/a/b.md", &["docs/*.md"]));
        assert!(staged_matches("kit/deep/x.rs", &["kit/*.rs"]));
        assert!(staged_matches("abc/one.txt", &["a?c/*.txt"]));
        assert!(!staged_matches("ac/one.txt", &["a?c/*.txt"]));
        assert!(staged_matches("alpha/one", &["[ab]lpha/*"]));
        assert!(!staged_matches("clpha/one", &["[ab]lpha/*"]));
        assert!(staged_matches("clpha/one", &["[!ab]lpha/*"]));
        assert!(staged_matches("vendor/scripts/run.sh", &["*scripts/*.sh"]));
        assert!(staged_matches("README.md", &["*.md"]));
        assert!(staged_matches("docs/index.md", &["docs/index.md"]));
        assert!(!staged_matches("docs/index.mdx", &["docs/index.md"]));
        assert!(!staged_matches("docs", &["docs/*"]));
        assert!(staged_matches("kit/run.sh", &["scripts/*.sh", "kit/*.sh"]));
        assert!(!staged_matches("", &["docs/*.md", "nothing/at/all"]));
        assert!(staged_matches("", &["*"]));
    }

    // spec: gate-sdk/SPEC.md §run-gates — a `mode=staged` member matches by pathspec, the exact
    // path or a subtree under it, which the glob matcher beside it does not do
    #[test]
    fn a_pathspec_covers_its_own_subtree_and_a_glob_does_not() {
        assert!(pathspec_matches("docs/a/b.md", &["docs"]));
        assert!(pathspec_matches("docs", &["docs"]));
        assert!(!pathspec_matches("docsx/a.md", &["docs"]));
        assert!(!staged_matches("docs/a/b.md", &["docs"]));
        assert!(staged_matches("docs/a/b.md", &["docs/*"]));
    }

    // spec: gate-sdk/SPEC.md §run-gates — pass, fail and error exit 0, 1 and 3, and a violation one
    // member found outranks another member's error
    #[test]
    fn the_verdict_is_three_way_and_fail_outranks_error() {
        let o = |failed: bool, errored: bool| Outcome {
            tail: String::new(),
            output: Vec::new(),
            failed,
            errored,
            exit: None,
            required: None,
            skipped: None,
            stopped: None,
            ms: 0,
            wrote: None,
        };
        assert_eq!(verdict_status(&[o(false, false), o(false, false)]), 0);
        assert_eq!(verdict_status(&[o(false, false), o(true, false)]), 1);
        assert_eq!(verdict_status(&[o(false, false), o(true, true)]), exit::TOOL);
        assert_eq!(verdict_status(&[o(true, true), o(true, false)]), 1);
        assert_eq!(verdict_status(&[]), 0);
    }

    // spec: gate-sdk/SPEC.md §The knob file — the note names the unread file and the switch
    #[test]
    fn the_overlay_note_names_the_file_and_the_switch() {
        assert_eq!(
            overlay_note("scripts/gate-sdk-config.local.knobs"),
            "note: scripts/gate-sdk-config.local.knobs is a local knob overlay, unread under GATE_SDK_KNOB_OVERLAYS=off"
        );
    }

    // spec: gate-sdk/SPEC.md §run-gates — the requirement reads off and on, refuses any other value
    // naming its knob, and makes only a not-applicable green member an error
    #[test]
    fn the_requirement_refuses_an_unknown_value_and_reaches_only_a_not_applicable_member() {
        assert_eq!(requirement("off"), Ok(false));
        assert_eq!(requirement("on"), Ok(true));
        assert_eq!(requirement("yes"), Err("GATE_SDK_REQUIRE_APPLICABLE must be off|on (got 'yes')".to_string()));
        let ran = |code: i32, output: &str| Outcome {
            tail: "  PASS: m".to_string(),
            output: output.as_bytes().to_vec(),
            failed: code != 0,
            errored: false,
            exit: Some(code),
            required: None,
            skipped: None,
            stopped: None,
            ms: 0,
            wrote: None,
        };
        let mut na = ran(0, "M: clean (not applicable: M_GLOBS is unset)\n");
        require(&mut na, "m", String::new());
        assert_eq!(na.tail, "  FAIL: m (not applicable, required)");
        assert!(na.failed && na.errored && na.exit == Some(0));
        assert_eq!(na.required.as_deref(), Some("M: clean (not applicable: M_GLOBS is unset)"));
        for mut o in [ran(0, "M: clean (3 files)\n"), ran(1, "a.md:1: finding\n")] {
            let before = (o.tail.clone(), o.failed);
            require(&mut o, "m", String::new());
            assert_eq!((o.tail, o.failed), before);
            assert!(o.required.is_none());
        }
    }

    // spec: gate-sdk/SPEC.md §run-gates — the inert line counts the green members whose last clean
    // line is not applicable, names them in order, and prints nothing for none; a red, skipped or
    // required member is never inert
    #[test]
    fn the_inert_line_counts_and_names_the_members_that_asserted_nothing() {
        let ran = |code: i32, output: &str| Outcome {
            tail: "  PASS: m".to_string(),
            output: output.as_bytes().to_vec(),
            failed: code != 0,
            errored: false,
            exit: Some(code),
            required: None,
            skipped: None,
            stopped: None,
            ms: 0,
            wrote: None,
        };
        let na = "M: clean (not applicable: M_GLOBS is unset)\n";
        assert!(inert_outcome(&ran(0, na)));
        assert!(!inert_outcome(&ran(0, "M: clean (3 files)\n")));
        assert!(!inert_outcome(&ran(1, na)));
        let mut skipped = ran(0, na);
        skipped.skipped = Some("check-a".to_string());
        assert!(!inert_outcome(&skipped));
        let mut required = ran(0, na);
        require(&mut required, "m", String::new());
        assert!(!inert_outcome(&required));
        assert_eq!(inert_line(&[]), None);
        assert_eq!(inert_line(&["check-a"]).as_deref(), Some("inert: 1 asserted nothing (not applicable): check-a"));
        let several = inert_line(&["check-a", "check-b", "check-c"]).expect("a line");
        assert_eq!(several, "inert: 3 asserted nothing (not applicable): check-a, check-b, check-c");
        assert!(!several.starts_with("  "), "no two-space verdict prefix");
        assert!(!several.contains("gates passed") && !several.contains("FAILED"));
    }

    // spec: gate-sdk/SPEC.md §run-gates — a knob whose whole corpus is gone is named once, in the
    // order the members printed it; a single dead pattern and a clean run print no line
    #[test]
    fn the_unmatched_line_names_each_knob_with_nothing_left_once() {
        let line = |outs: &[&str]| unmatched_line(outs.iter().map(|o| o.as_bytes()));
        assert_eq!(line(&["CHECK-A: clean (3 files)\n"]), None);
        assert_eq!(line(&["note: check-a: M_KIT_GLOBS matches no file: gone/*\nCHECK-A: clean (3 files)\n"]), None);
        let a = "note: check-a: M_KIT_GLOBS matches no file at all: gone/*\nCHECK-A: clean (not applicable: none)\n";
        let b = "note: check-b: M_KIT_DIR names nothing on disk: base\nnote: check-b: M_KIT_GLOBS matches no file at all: gone/*\n";
        let want = "unmatched: 2 knob(s) match no file at all: M_KIT_GLOBS, M_KIT_DIR";
        assert_eq!(line(&[a, b]).as_deref(), Some(want));
    }

    // spec: gate-sdk/SPEC.md §run-gates — a member starts only once each prerequisite has finished,
    // is skipped naming the first in declared order that did not pass, and members sharing a group
    // never hold it at once
    #[test]
    fn the_board_holds_the_start_conditions() {
        let order = vec![
            Order::default(),
            Order { after: vec![0], exclusive: None },
            Order { exclusive: Some("heavy".into()), ..Order::default() },
            Order { exclusive: Some("heavy".into()), ..Order::default() },
        ];
        let mut b = Board { step: vec![Step::Waiting; 4], held: Vec::new() };
        assert_eq!(b.claim(&order), Claim::Run(0));
        assert_eq!(b.claim(&order), Claim::Run(2), "a member waits on its running prerequisite");
        assert_eq!(b.claim(&order), Claim::Wait, "the group is held and the prerequisite runs");
        b.finish(0, true, &order);
        assert_eq!(b.claim(&order), Claim::Run(1));
        b.finish(2, false, &order);
        assert_eq!(b.claim(&order), Claim::Run(3), "a finished member releases its group");
        b.finish(1, true, &order);
        b.finish(3, true, &order);
        assert_eq!(b.claim(&order), Claim::Drained);

        let order = vec![Order::default(), Order::default(), Order { after: vec![1, 0], exclusive: None }];
        let mut b = Board { step: vec![Step::Waiting; 3], held: Vec::new() };
        assert_eq!(b.claim(&order), Claim::Run(0));
        assert_eq!(b.claim(&order), Claim::Run(1));
        b.finish(0, false, &order);
        assert_eq!(b.claim(&order), Claim::Wait, "the verdict waits on every prerequisite");
        b.finish(1, false, &order);
        assert_eq!(b.claim(&order), Claim::Drained);
        assert_eq!(b.step[2], Step::Skipped(1), "the first prerequisite in declared order is named");
    }

    // spec: gate-sdk/SPEC.md §run-gates — the pre-run check: a prerequisite registered at or below its
    // member, or nowhere, refuses at exit 2 naming both; one the gate set leaves out imposes nothing
    #[test]
    fn an_after_name_not_registered_above_refuses() {
        let dir = crate::scratch::temp(format!("checkwright-run-ordering-test.{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let gate = |name: &str, manifest: &str| {
            std::fs::write(dir.join(format!("{}.sh", name)), format!("#!/bin/sh\n# graph: {}\n", manifest)).unwrap();
        };
        gate("a", "couples=x dir=one valve=none tier=precommit");
        gate("b", "couples=x dir=one valve=none tier=precommit after=a exclusive=heavy");
        gate("c", "couples=x dir=one valve=none tier=precommit after=d");
        gate("d", "couples=x dir=one valve=none tier=precommit after=zz");
        let dirs = vec![dir.to_string_lossy().into_owned()];
        let members: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| s.to_string()).collect();
        let sel = |names: &[&str]| -> Vec<Selected> {
            names.iter().map(|n| Selected { name: n.to_string(), args: Vec::new() }).collect()
        };
        let o = ordering(&sel(&["a", "b"]), &members, "gates.list", &dirs).unwrap();
        assert_eq!(o[1].after, vec![0]);
        assert_eq!(o[1].exclusive.as_deref(), Some("heavy"));
        assert!(ordering(&sel(&["b"]), &members, "gates.list", &dirs).unwrap()[0].after.is_empty());
        for (only, both) in [("c", "d"), ("d", "zz")] {
            let e = ordering(&sel(&[only]), &members, "gates.list", &dirs).err().unwrap();
            assert_eq!(e.kind, exit::Kind::Refused);
            assert!(e.to_string().contains(only) && e.to_string().contains(both), "{}", e);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §run-gates — a stalled member's tail closes on the exit the log parser
    // reads, and its entry is an `error` at exit 3 whose cause is `stalled`
    #[test]
    fn a_stalled_member_reads_as_an_error_at_exit_3_caused_stalled() {
        assert_eq!(stalled_tail(5), "stalled 5 min, exit 3");
        let line = format!("  FAIL: m ({})", stalled_tail(5));
        assert_eq!(crate::emit::parse_gates_log::tail(&line).as_deref(), Some("m fail"));
        let o = Outcome {
            tail: line,
            output: Vec::new(),
            failed: true,
            errored: true,
            exit: Some(exit::TOOL),
            required: None,
            skipped: None,
            stopped: Some(proc::Bound::Stall),
            ms: 0,
            wrote: None,
        };
        assert_eq!(verdict_status(std::slice::from_ref(&o)), exit::TOOL);
        assert_eq!(member_entry("m", &o).to_string(), r#"{"error":"stalled","exit":3,"kind":"error","name":"m"}"#);
    }

    // spec: gate-sdk/SPEC.md §run-gates — a member stopped at the cap reads as a stalled one does,
    // its tail and cause naming the cap
    #[test]
    fn a_capped_member_reads_as_an_error_at_exit_3_caused_capped() {
        assert_eq!(capped_tail(30), "capped 30 min, exit 3");
        let line = format!("  FAIL: m ({})", capped_tail(30));
        assert_eq!(crate::emit::parse_gates_log::tail(&line).as_deref(), Some("m fail"));
        let o = Outcome {
            tail: line,
            output: Vec::new(),
            failed: true,
            errored: true,
            exit: Some(exit::TOOL),
            required: None,
            skipped: None,
            stopped: Some(proc::Bound::Cap),
            ms: 0,
            wrote: None,
        };
        assert_eq!(verdict_status(std::slice::from_ref(&o)), exit::TOOL);
        assert_eq!(member_entry("m", &o).to_string(), r#"{"error":"capped","exit":3,"kind":"error","name":"m"}"#);
    }

    // spec: gate-sdk/SPEC.md §run-gates — the goldens are the documents byte for byte, each
    // kind, cause and scope carried by at least one
    #[test]
    fn the_goldens_are_the_documents() {
        let p = crate::sarif::fixed();
        let ran = |code: i32, output: &str| Outcome {
            tail: String::new(),
            output: output.as_bytes().to_vec(),
            failed: code != 0,
            errored: code != 0 && code != 1,
            exit: Some(code),
            required: None,
            skipped: None,
            stopped: None,
            ms: 0,
            wrote: None,
        };
        let unjudged = |exit: Option<i32>| Outcome {
            tail: String::new(),
            output: Vec::new(),
            failed: true,
            errored: true,
            exit,
            required: None,
            skipped: None,
            stopped: None,
            ms: 0,
            wrote: None,
        };
        let mut applies_not = ran(0, "CHECK-B: clean (not applicable: CHECK_B_GLOBS is unset)\n");
        require(&mut applies_not, "check-b", String::new());
        let skipped = Outcome {
            tail: String::new(),
            output: Vec::new(),
            failed: false,
            errored: false,
            exit: None,
            required: None,
            skipped: Some("check-a".into()),
            stopped: None,
            ms: 0,
            wrote: None,
        };
        let names = ["check-a", "check-b", "check-c", "check-d"];
        let doc = |scope: sarif::Scope, outcomes: Vec<Outcome>, omissions: &[sarif::Omission]| {
            let entries = names.iter().zip(&outcomes).map(|(n, o)| member_entry(n, o)).collect();
            document(verdict_status(&outcomes), scope, &p, entries, omissions)
        };
        let pass = doc(
            sarif::Scope::Registry,
            vec![ran(0, "CHECK-A: clean (3 files)\n"), ran(0, "CHECK-B: clean (not applicable: CHECK_B_GLOBS is unset)\n")],
            &[sarif::Omission { line: 3, name: "check-c", reason: "unshipped" }],
        );
        let fail = doc(sarif::Scope::Only, vec![ran(1, "a.md:1: finding\n"), ran(2, "check-b: refused\n"), skipped], &[]);
        let stalled = Outcome { stopped: Some(proc::Bound::Stall), ..unjudged(Some(exit::TOOL)) };
        let capped = Outcome { stopped: Some(proc::Bound::Cap), ..unjudged(Some(exit::TOOL)) };
        let error = doc(sarif::Scope::For, vec![unjudged(None), unjudged(Some(exit::TOOL)), stalled, capped], &[]);
        let required = doc(sarif::Scope::Only, vec![ran(0, "CHECK-A: clean (3 files)\n"), applies_not], &[]);
        let refusal = exit::error_document(CONTRACT, exit::Kind::Refused);
        for (got, golden) in [
            (pass, include_str!("../../docs/contracts/run/v1/pass.json")),
            (required, include_str!("../../docs/contracts/run/v1/required.json")),
            (fail, include_str!("../../docs/contracts/run/v1/fail.json")),
            (error, include_str!("../../docs/contracts/run/v1/error.json")),
            (refusal, include_str!("../../docs/contracts/run/v1/refusal.json")),
        ] {
            assert_eq!(got, golden);
        }
    }
}
