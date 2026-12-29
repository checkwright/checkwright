# evidence-kit — a held-constant baseline and a committed per-run evidence manifest for validate

lifecycle-kit's stage evidence proves a stage was *invoked*; it cannot prove the stage produced its green result. evidence-kit closes that gap with three coupled surfaces, so a validate stamp is backed by a recorded, hashable verdict rather than a claim:

- a held-constant test baseline;
- a committed per-run evidence manifest;
- a codified run contract.

It is a kit of its own, not a lifecycle-kit extension, because its run record is read outside the state machine. The manifest is versioned, stable and hashable on its own, and a run publishes an in-toto Statement (§The gate-run predicate) that an attestation verifier or a transparency log reads. Both stand independent of the state machine, and a consumer that runs no iteration lifecycle can adopt the kit. lifecycle-kit integration is optional and arrives through generic knobs on its side of the seam (§lifecycle-kit integration). [`README.md`](README.md) is the usage tier in front of this file.

## Layout and configuration

The kit is vendored beside [gate-sdk](../gate-sdk/) (required); its gates register in the consumer's `gates.list` by name and resolve through gate-sdk's multi-kit path.

Config is a **knob file**: copy `templates/evidence-config.knobs` into the gates dir as `evidence-config.knobs`, or point `EVIDENCE_KIT_KNOB_FILE` elsewhere, and set any knob below. Defaults fill what the file leaves unset. A gitignored `evidence-config.local.knobs` in the gates dir is the home for a private value a tracked file cannot carry.

The knobs are **static**: the binary resolves them in process from its own defaults table and the consumer's knob file. `bash gate-sdk/bin/run-gates.sh --emit knob-roster` prints each one with its shape and rendered default. A derived default below names the knob it reads as `${NAME}`, or as `${NAME:-<default>}` so the roster's rendered literal reads as agreement.

gate-sdk/SPEC.md §The knob file owns the grammar, the `.local` overlay, the environment-over-file precedence for a scalar, the knob reference, the declared family and the refusals. Those refusals cover a set `EVIDENCE_KIT_KNOB_FILE` that does not exist, a left-behind `evidence-config.sh` or `evidence-config.local.sh`, and a non-empty file named by the retired `EVIDENCE_KIT_CONFIG_FILE`.

The kit's table validator refuses at exit 2, so a broken config gates nothing, when:

- `EVIDENCE_KIT_PARSER`, `EVIDENCE_KIT_BASELINE_FILE`, `EVIDENCE_KIT_MANIFEST_FILE`, `EVIDENCE_KIT_QUEUE_FILE` or `EVIDENCE_KIT_DONE_SECTION` is empty;
- a suite name is not a valid `EVIDENCE_KIT_RUN_<suite>` suffix, or a control name not a valid `EVIDENCE_KIT_CONTROL_<name>` suffix;
- a `EVIDENCE_KIT_REUSE_SUITES` element is not in `EVIDENCE_KIT_SUITES`, so an overlay narrowing the roster restates the reuse roster too;
- a `EVIDENCE_KIT_REUSE_IGNORE` element is no plain tree-relative pathspec: it is empty, or opens with `:`, magic the reuse read adds itself, or with `/`;
- an `EVIDENCE_KIT_REUSE_REACH_<suite>` member holds no word, holds a word that is no plain tree-relative pathspec by the `EVIDENCE_KIT_REUSE_IGNORE` test, or has a suffix naming no suite in `EVIDENCE_KIT_SUITES`;
- `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS` is not a non-negative decimal integer;
- `EVIDENCE_KIT_JOBS` is not a positive decimal integer, an empty value having taken the default first;
- `EVIDENCE_KIT_MUTATION_TIMEOUT` is not a positive decimal integer, an empty value having taken the default first;
- `EVIDENCE_KIT_IMPORTED_RUNS` is neither `refuse` nor `accept`;
- `EVIDENCE_KIT_TREE_UNTRACKED` is neither `ignore` nor `count`;
- a word of `EVIDENCE_KIT_VERIFY_REQUIRE` is neither `head` nor `verdict`;
- an `EVIDENCE_KIT_TIME_BUDGET_<suite>` member is not a positive decimal, an `EVIDENCE_KIT_FLAKE_RUNS_<suite>` member not a positive integer, or `EVIDENCE_KIT_HYGIENE_ACTION` neither `report` nor `fail`;
- a member of either hygiene family has a suffix naming no suite in `EVIDENCE_KIT_SUITES`, since a mistyped suite would otherwise arm nothing.

Knobs, this repo's surface names as defaults:

- `EVIDENCE_KIT_SUITES` — the ordered suite names; default empty. A file may splice the derived suites in with `EVIDENCE_KIT_SUITES[] <- EVIDENCE_KIT_FIXTURE_SUITES` at the position the order wants them.
- `EVIDENCE_KIT_FIXTURE_SUITES` — the fixture suites, derived from `GATE_SDK_ROOT`, `GATE_SDK_KIT_DIRS` and `GATE_SDK_GATES_DIR`: one suite per directory carrying a `gate-tests/` tree, the kit roots in order then the gates directory. A suite is named by the directory's basename with `-` turned to `_` (gate-sdk/SPEC.md §lib/gate.sh). No reader reads the knob directly: it exists to be referenced into the roster, and a consumer who does not want the derived suites leaves the reference out.
- `EVIDENCE_KIT_RUN_<suite>` — the command that runs a suite, captured to a log under `EVIDENCE_KIT_TMP_DIR`. A **declared family**: each fixture suite has a derived member, and every other suite's member is the consumer's to set. A suite whose value is unset or all blanks refuses the run. A file or exported member of the same name replaces a derived one.
  - The derived member reads the same three inputs and `GATE_SDK_NATIVE_BIN`. It is the fixture runner over the suite's tests directory and, when one exists, its checks directory, on the binary door: `<door> --run-gate-tests <tests-dir> <checks-dir>`, the door spelled by gate-sdk's `gate_native_bin_spelled` rule.
  - The directories are spelled relative to the working directory, and the door's relative value is read against it as the binary reads every relative knob. So `--run-validate` spawns the member in the one directory both are bound to, the tree's root: the toplevel a front end changes to, or a directory below it. A directory below the tree root reads as a root of its own, its manifest included.
- `EVIDENCE_KIT_PARSER` — a parser adapter name or a consumer command mapping a captured log to `<scenario> <pass|fail|ignore> [time=<seconds>]` lines (§The evidence adapters); default `exit-code`.
- `EVIDENCE_KIT_PARSER_<suite>` — a per-suite parser override with the same value grammar; a declared family with no derived member. An unset suite falls through to the global knob, and an override resolving *empty* falls through too. The parser rules follow the roster.
- `EVIDENCE_KIT_SCENARIO_GLOBS` — optional per-suite globs; configuring one arms the manifest↔disk set-equality assertion for that suite.
- `EVIDENCE_KIT_BASELINE_FILE` (default `${GATE_SDK_WORKFLOW_DIR:-.workflow}/validate-baseline.txt`), `EVIDENCE_KIT_MANIFEST_FILE` (default `${GATE_SDK_WORKFLOW_DIR:-.workflow}/validate-evidence.txt`), `EVIDENCE_KIT_SKIP_FILE` (default `${GATE_SDK_WORKFLOW_DIR:-.workflow}/validate-skips.txt`). The skip file is the side-channel a consumer harness writes when it self-skips a scenario (§bin/diff-baseline.sh).
- `EVIDENCE_KIT_TMP_DIR` — the scratch dir run logs land in; default `${GATE_SDK_TMP_DIR:-.tmp}`.
- `EVIDENCE_KIT_LOCK_FILE` — the producer-liveness lock (§The producer-liveness lock), default `${EVIDENCE_KIT_TMP_DIR:-.tmp}/run-validate.lock`. It resolves *through* the scratch knob, so a consumer that moves the scratch dir moves the lock with it.
- `EVIDENCE_KIT_QUEUE_FILE` / `EVIDENCE_KIT_STATE_FILE` — the lifecycle surfaces read for the manifest's optional close-entry and stamp-coupling assertions; defaults `${GATE_SDK_QUEUE_FILE:-TASK-QUEUE.md}` and `${GATE_SDK_WORKFLOW_DIR:-.workflow}/WORKFLOW-STATE.txt`. Setting the queue file to a path that names nothing stops each gate that reads it (gate-sdk/SPEC.md §The knob file); left unset, an absent queue file reads as §check-evidence-manifest states.
- `EVIDENCE_KIT_RUN_ID` — the evidence-line key when no lifecycle queue header names the iteration; default empty.
- `EVIDENCE_KIT_PRE_HOOK` — an optional per-suite pre-run command (projection regen, container teardown) kept on the consumer side of the spine; default empty.
- `EVIDENCE_KIT_STATEMENT_FILE` — where `--run-validate` writes the run's Statement (§bin/run-validate.sh, *The Statement*); default empty, which writes none.
- `EVIDENCE_KIT_STATEMENT_CMD` — the command whose stdout is the Statement the verify and import arms read when given no input (§verify-gate-run); default empty, the off. It is a **command knob** (gate-sdk/SPEC.md §The knob file): an indexed knob holding an argv one element per line, taking no environment override, spawned directly through the crate's program resolver with no shell, unlike the word-split `EVIDENCE_KIT_RUN_<suite>` scalars.
- `EVIDENCE_KIT_STATEMENT_WRITE_CMD` — the command `--run-validate` hands the run's Statement to on stdin, with the subject commit appended (§bin/run-validate.sh, *The Statement*). Default empty, which stores none. A command knob like `EVIDENCE_KIT_STATEMENT_CMD`, its read counterpart, so a consumer on native Windows names its own interpreter.
- `EVIDENCE_KIT_TEST_FUNCTIONS_CMD` — the lister `--test-function-plan` spawns (§The test-function plan). It defaults empty, which makes the arm refuse. It is a **command knob**, on `EVIDENCE_KIT_STATEMENT_CMD`'s terms. The kit ships no lister, since every lister reads a language.
- `EVIDENCE_KIT_MUTATION_CMD` and `EVIDENCE_KIT_MUTATION_TIMEOUT` — the mutation command §Test controls spawns once per `--run-validate` (*Surviving mutants*) and the seconds bounding its run. The command defaults empty, which runs none, and is a **command knob** on `EVIDENCE_KIT_STATEMENT_CMD`'s terms. The bound is a positive integer, default `3600`, and empty takes the default. It leans long, since a mutation run re-runs the tests once per mutant and a bound firing on a sound run is a false `failed` at close. Both are plain knobs outside the declared families.
- `EVIDENCE_KIT_VERIFY_REQUIRE` — the space-separated requirement words the verify arm adds as its check 6 (§verify-gate-run): `head`, that the subject is `HEAD` itself, and `verdict`, that every suite is `clean`; default empty, which adds none. A set and not two booleans: a merge predicate is usually both, one environment override tightens a single CI call, and a further requirement joins as a word.
- `EVIDENCE_KIT_TREE_UNTRACKED` — `ignore` or `count`, whether `--run-validate`'s per-suite tree read counts an untracked path (§Evidence manifest); default `ignore`, the provenance block's tracked-only read.
- `EVIDENCE_KIT_IMPORTED_RUNS` — `refuse` or `accept`, whether `--import-gate-run` may record a Statement (§import-gate-run); default `refuse`.
- `EVIDENCE_KIT_REUSE_SUITES` (array, default empty): the suites the spine may reuse instead of run (§bin/run-validate.sh). Empty reuses nothing.
- `EVIDENCE_KIT_REUSE_IGNORE` (array of git pathspecs, default empty): the paths whose difference between a line's commit and `HEAD` does not stop a reuse. Empty requires identical content.
- `EVIDENCE_KIT_REUSE_REACH_<suite>` — the paths a reused suite reads, space-separated plain tree-relative pathspecs (§bin/run-validate.sh); a suite with no member is read over the whole tree. A pathspec holding a space cannot be spelled, and such a path is reached through its parent directory.
- `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS` (non-negative integer, default `0`): how many days before the run's date a reused line may be dated (§bin/run-validate.sh). `0` reuses a line of the run's own date alone.
- `EVIDENCE_KIT_PARALLEL_SUITES` (array, default empty): the suites the project states may run beside each other over one tree (§bin/run-validate.sh, *Suites side by side*). Empty runs every suite alone. A name `EVIDENCE_KIT_SUITES` does not hold names nothing in that run.
- `EVIDENCE_KIT_JOBS` (positive integer, default `1`): how many of them may run at once, the host's bound. The environment wins over the file, as for any scalar.
- `EVIDENCE_KIT_CONTROLS` — the ordered test-control names (§Test controls); default empty, which runs no control and arms none of `check-test-control`'s assertions, so a consumer selects the feature by declaring one.
- `EVIDENCE_KIT_CONTROL_<name>` — a control's declaration, `<suite> <scenario> <VAR>=<value> [<VAR>=<value> …]` (§Test controls); a declared family with no derived member.
- `EVIDENCE_KIT_TIME_BUDGET_<suite>` — the per-test time budget, in seconds, as a positive decimal (§bin/run-validate.sh, *The time budget*). No member is derived, so a suite with none set reads no budget.
- `EVIDENCE_KIT_FLAKE_RUNS_<suite>` — the number of observation re-runs, a positive integer (§bin/run-validate.sh, *The flake reading*). No member is derived, so a suite with none set is not re-run.
- `EVIDENCE_KIT_HYGIENE_ACTION` — `report` or `fail`, default `report`: what an over-budget, no-timing or flaky reading does. Under `report` the reading prints in the verdict output and the exit is unchanged; under `fail` any such reading exits 1, as a control witnessing no red does. With the two families unset no reading is taken, so the selectable set is three settings: off, `report` and `fail`.
- `EVIDENCE_KIT_CONTROL_SINCE` — the revision `check-test-control` (B) judges new tests against, and the mutation command is handed, where the state file carries no iteration start (§check-test-control, §Test controls); default empty.
- `EVIDENCE_KIT_PERMANENT_SLUGS` — blocking slugs that satisfy baseline liveness without a live queue task; default empty.
- `EVIDENCE_KIT_DONE_SECTION` — the queue section whose entries are finished, so a blocking slug found only there is stale; default `Done` (queue-kit's).
- `EVIDENCE_KIT_RUNNER_DOC` (default `README.md`, resolved against the git toplevel) — the doc whose battery-roster block `check-battery-roster` holds against the suite roster. It is gate-local: nothing in the validate run path reads it. The name mirrors gate-sdk's `GATE_SDK_RUNNER_DOC`, since in a tree vendoring both kits the two name the same physical doc for two different assertions.

**The declared families** are `EVIDENCE_KIT_RUN_<suite>`, `EVIDENCE_KIT_PARSER_<suite>`, `EVIDENCE_KIT_CONTROL_<name>`, `EVIDENCE_KIT_TIME_BUDGET_<suite>`, `EVIDENCE_KIT_FLAKE_RUNS_<suite>` and `EVIDENCE_KIT_REUSE_REACH_<suite>`, the second named to mirror the first (gate-sdk/SPEC.md §The knob file). A family is a *resolution set, never a roster*: the suite roster is `EVIDENCE_KIT_SUITES` and the control roster `EVIDENCE_KIT_CONTROLS`, and the family answers *what is this member's value*. A declared row the prefix spells is excluded from its family. `EVIDENCE_KIT_RUN_ID` is the run-id row and never a member, so a suite literally named `ID` has no run member and `--run-validate` refuses it. `EVIDENCE_KIT_CONTROL_SINCE` is the since-commit row, so a control named `SINCE` has no member, and the declaration parser names that collision rather than reporting an unresolved member.

**Suite granularity is a floor, not a ceiling.** A suite whose runner reports per-case results carries a parser that says so, while its siblings keep the global adapter. The kit ships five parser arms a consumer names in the knob instead of authoring a script, `--emit parse-gates-log`, `--emit parse-smoke-log`, `--emit parse-libtest-json`, `--emit parse-status-records` and `--emit parse-junit`. Each declares an empty knob roster and reads its operands off argv, so a consumer has no enabling configuration to forget (gate-sdk/SPEC.md §The non-gate arm). A log that does not resolve is exit 2 for any of them (3 where it is there and unreadable), and an argument vector the arm cannot parse is exit 2.

**A value naming neither bundled adapter stays a consumer command the tools word-split and spawn** (§The evidence adapters), so an adopter points the knob anywhere. The shipped arms are reached as such values. Compiling them in as adapters would privilege them over a consumer's own and make the `--emit parse-*` arms unreachable through the path documented here.

**`parse-gates-log`** is the value `bash gate-sdk/bin/run-gates.sh --emit parse-gates-log`. It maps the verbose `run-gates` log to one scenario per registered gate. An existing gate turning red then diffs as a new failure even while a sibling gate is legitimately held red, which the whole-battery `exit-code` scenario cannot tell apart.

- It reads the two-space-indented `PASS:`, `FAIL:` or `SKIP:` tail line and its gate name, and nothing else. A `SKIP:` line is a `skipped` scenario, never green, so a member skipped after a red prerequisite diffs against a baseline pass as a new failure.
- A signalled child renders in the `(exit 128+n)` shape, never as a further tail spelling.
- The battery flushes the lines in registry order, not completion order, so one run's scenario record diffs against another's (gate-sdk/SPEC.md §run-gates).

**`parse-smoke-log`** emits **one scenario per arm** of a consumer smoke: arm names, not test names. The per-suite override admits that because it names a command over a log and says nothing about what a scenario must be. The arm roster is **not listed in the parser**. It is derived from the driver, so an arm added or reworded moves the scenario set with it. That derivation makes the driver's printed headers a parsed contract rather than narration, and the driver says so where it writes them. The roster arrives in one of two forms, and every other rule here holds for both:

- **The driver form**, `bash gate-sdk/bin/run-gates.sh --emit parse-smoke-log <driver>`. The driver is the consumer's own file, so it is the arm's leading positional and the arm holds no default for it. A driver that does not resolve is exit 2 before any line of the log is judged. The roster is the smoke script's own top-level headers.
- **The log-only form**, for a compiled driver, which has no `printf` headers. Given the log alone, the arm reads the roster off the log's own `smoke-roster: <name>` lines, in order, the last naming the completion marker. Each must precede the first header, so a header or the marker ahead of the last one is exit 3. The driver prints those lines first, from the table it prints its headers from, so the two cannot differ.

The log arrives **last**, after everything the knob value spells, which §The evidence adapters' appended-log rule fixes.

**A header is a top-level `printf '<literal>\n'` with no redirect, and its name is the literal up to its parenthetical**, so a header carrying an interpolated profile still names one stable scenario. Two headers name no stable scenario and are skipped: one whose literal is empty, and one that is entirely a format specifier.

**The completion marker is positional: a driver's *last* top-level header is its completion announcement, and the ones before it are its arms.** The derivation yields the driver's clean line by construction, with no literal held in the parser.

- **A hazard with no oracle.** A header printed *after* the completion line would silently become the marker and demote the real one to an arm, so the driver carries the clause beside its clean line too.
- **Fail-closed.** Fewer than two headers, or roster lines, cannot yield an arm and a marker, so a header shape the derivation cannot read is exit 3, as is a log declaring no roster. `--run-validate`'s produced-no-result guard stands behind it.

**The suite's fail-fast shape is what makes per-arm rows assert.** The smoke exits at its first failure, so arms behind that point never print, and §bin/diff-baseline.sh's directional rule reds a baselined `pass` scenario that is red **or absent**. An early abort reds every arm behind it instead of hiding them.

**The attribution leans on fail-fast, not on the verdict, and that is its honest limit.** An arm is judged failed when the log reaches its header and neither a later header nor the run's own clean line follows. A smoke that gained a *non-fatal* failure path would read that arm as passing. The suite's verdict would still be right, because the arms behind a real abort are absent either way, and the blame would be wrong.

**`parse-libtest-json`** is the value `bash gate-sdk/bin/run-gates.sh --emit parse-libtest-json`. It maps libtest's JSON event stream (`--format json`) to one scenario per test.

- It reads each line that parses as a JSON object with `"type": "test"` and a terminal `event`: `ok` is `pass`, `failed` and `timeout` are `fail`, and `ignored` is `ignore`.
- It appends `time=` from the event's `exec_time` where the event carries one, which is under `--report-time`.
- Every other line is skipped: a `suite` event, a `started` event, and cargo's own build output interleaved in the log.
- A test is one line in first-seen order, its status its last terminal event, so a `timeout` the test outlives reads its final `ok`.
- A log holding no test event is no error here; `--run-validate`'s produced-no-result guard owns it.

**Honest limits.** libtest's JSON form and `--report-time` are unstable options (`-Z unstable-options`), so a consumer reaches them through a toolchain that admits them. A runner with a stable machine form reaches the same field through `--emit parse-junit` where it writes a JUnit report, else through a consumer command. A name two test binaries share collapses to its last event, as with `libtest`.

**`--emit parse-junit`** is the value `bash gate-sdk/bin/run-gates.sh --emit parse-junit`. It maps a JUnit XML report to one scenario per testcase, whatever runner wrote it.

- **What it reads.** Each top-level `<testsuites>` or `<testsuite>` element in the log, from its start tag to its matching end tag. Text outside such an element is skipped: an XML declaration, cargo's build output and the runner's own stderr interleaved in the log. A `<testsuite>` nests inside either.
- **A scenario** is one `<testcase>` element directly inside a `<testsuite>`, named `<classname>/<name>` from its attributes, or `<name>` alone where `classname` is absent or empty. In either part, each whitespace character, `%` and `/` is written as `%` and two uppercase hex digits of its UTF-8 bytes. The name is then one word of the line grammar whose only `/` is the join, so two testcases share one only where both attributes match.
- **Its status.** A `<failure>` or `<error>` child is `fail`, and outranks a `<skipped>` child, which is `ignore`. A testcase with none of the three is `pass`. Every other child is read no further, so a runner's retry record (nextest's `flakyFailure` and `rerunFailure`) leaves a testcase that passed on retry a `pass` and one that failed every try a `fail`.
- **`time=`** is the testcase's `time` attribute where it is a decimal of the line grammar's form, and is omitted otherwise.
- A repeated name collapses as under `parse-libtest-json`: it keeps the place it was first seen and takes its last testcase's status.
- **The XML read.** Entities are the five predefined ones and decimal or hex character references. Comments, CDATA sections and processing instructions are skipped whole, outside a root too, so a root inside one is no report. A root or such markup left unclosed at the log's end is exit 3 with no line printed, naming the log and the byte offset, as are an undefined entity, a malformed tag and a testcase with no `name` or an empty one. A repeated attribute and two attributes with no whitespace between them are malformed tags. A truncated report then fails the run through `--run-validate`'s produced-no-result guard, never reading as the testcases before the cut.
- A log holding no root element prints nothing and exits 0; the produced-no-result guard owns it, as for `parse-libtest-json`.

**Honest limits.** A runner that writes its report to a file reaches the arm through a run command that prints the report into the log once the run ends, nextest's `cargo nextest run --profile <p>` followed by printing the profile's `junit.xml` say, its exit status carried through. The arm reads no report path of its own: the log is written fresh by every run, a control and a flake re-run included, where a report file a failed build never rewrote would read as this run's result. The reader is a well-formedness subset: it reads no DTD and validates no schema, and a report whose testcases sit under another element name yields no scenario.

**`parse-status-records`** maps a log of status records to one scenario per record. Its value spells the record grammar, so a consumer's whole configuration lives in its `EVIDENCE_KIT_PARSER_<suite>` value:

`bash gate-sdk/bin/run-gates.sh --emit parse-status-records --scenario <key>[,<key>…] [--verdict <key> --map <value>=<status>[,…]] [--rc <key> --rc-map <code>=<status>[,…]] <log>`, the log appended last as every parser value's is (§The evidence adapters).

- **A record** is a line whose whitespace-separated `<key>=<value>` tokens carry a non-empty value for every `--scenario` key. Any other line is skipped. Where a key repeats on a line, its last value counts.
- **The scenario** is the `--scenario` keys' values joined by `/`, in the order given. A scenario two records name is one line in first-seen order, its status the last record's.
- **The status** comes from the verdict where the record carries the `--verdict` key: an exact `--map` entry, else the entry for the value's part before its first `:`, so a `--map FAIL=fail` maps every `FAIL:<class>`. A record carrying no verdict key reads its `--rc` value through `--rc-map`, an exact entry. A `<status>` is `pass`, `fail` or `ignore`.
- **A value neither map reads is `fail`**, named on stderr, the arm still exiting 0. So is a record carrying neither the `--verdict` key nor the `--rc` key, named as carrying no status, so a log whose records stopped carrying one reds. A record carrying a verdict the map does not know is `fail` even where its rc maps, so a new verdict class reds as a new failure rather than passing behind its exit code.
- **An argument vector it cannot parse is exit 2**, the message naming the argument at fault. The grammar's own faults are no `--scenario` or an empty key in it, a `--verdict` without `--map` or the reverse, the same for `--rc`, and neither pair given. So is a map entry not of the `<value>=<status>` shape or whose status is not one of the three. The vector's faults are a flag given twice or lacking its value, an unknown flag, and no log or a second one.

- **Why an arm, not knobs.** Each parse arm reads its configuration off argv, so the parser value is the one place it lives and there is no enabling knob to forget. A consumer whose records outgrow the grammar keeps authoring its own command.
- **Why no ingest writes the baseline.** §Baseline manifest's rows are human commits. The arm makes the records scenarios a run diffs. A row a reader commits from that run is then a claim flip causation judges, as any suite's is.
- **Honest limit, the collection.** The kit fetches nothing from a build host. The records reach the arm as the log a suite's run command captures, a command that copies or prints them, or as the file `--diff-baseline` is handed on the host itself. A change-time diff is as fresh as the records that command reaches.
- **Honest limit, one status per record.** A record carrying several verdicts, one per side, yields one scenario. A consumer wanting a scenario per side names its verdict key in one suite per side, or writes a record per side keyed on a side field.

## Per-component contracts

### The evidence adapters

`native/src/evidence.rs` is the kit's sole holder of its adapters and of the readers its gates share. They are values and adapters only, never tool structure, and the knobs they read are the kit's table (§Layout and configuration):

- the suite's configured run command, looked up in the `EVIDENCE_KIT_RUN_` family by suite;
- the data-line filter;
- the queue-iteration, run-key and cursor readers, self-contained so the kit reads lifecycle state without a lifecycle-kit dependency.

The two axes come from two surfaces: the queue header names the iteration, and the state file's **last data line** is the stage cursor. The cursor reader answers no stage on both no-cursor shapes, an absent state file and a file truncated to its preamble with no data line yet. A caller reads an empty stage for either. Both surfaces' shapes are lifecycle-kit's (lifecycle-kit/SPEC.md §The state machine).

**The run key** is the queue header's iteration where it names one, else `EVIDENCE_KIT_RUN_ID`. lifecycle-kit's unnamed-iteration placeholder (lifecycle-kit/SPEC.md §check-stage-evidence) names none, so it never reaches a manifest line, and a run with no key is refused at the guards' exit 2 (§bin/run-validate.sh).

**The parser adapters** map a captured log to `<scenario> <pass|fail|ignore> [time=<seconds>]` lines. `<seconds>` is a non-negative decimal: digits, with an optional `.` and more digits. A line whose third field is not of that form carries no time, and the diff reads the first two fields alone, so a timed line diffs as an untimed one. The field is the kit's one timing format: a runner reaches it through whichever parser maps its output, and its one reader is the time budget (§bin/run-validate.sh). The adapters:

- `libtest` reads per-test result lines (a Rust `cargo test` suite);
- `exit-code` emits one scenario per suite, keyed off the suite command's exit status;
- any other value is a consumer command run on the log.

`exit-code` is the only adapter the suite's exit status reaches. Under `libtest` or a consumer command, two distinct non-zero exits are indistinguishable in the row. A suite that means to separate *failed* from *could-not-run* says so **in its log**, where its parser can read it.

**`libtest` ships and no suite is owed it.** Pointed at a mature crate suite, it turns one row into one row per test, over the fastest-moving surface a repository has. A renamed or deleted test is routine work, and each one reds the baseline for a non-defect. That is the hand-maintained roster §Baseline manifest refuses. What the adapter would buy is per-test absence detection, since the absent-row rule already catches a red in the suite, and absence is what churn produces. The trigger that re-opens the call is a measurement: once a suite's test names stop churning, so that a baseline row survives an iteration, `libtest` is the right answer and the rows follow a run as §Baseline manifest requires.

**Which adapter a suite gets** is the per-suite resolution: `EVIDENCE_KIT_PARSER_<suite>`, else the global `EVIDENCE_KIT_PARSER`. The dispatch sits behind it, so both callers, `--run-validate` and `--diff-baseline`, inherit per-suite parsing. The resolution is a named helper because `--run-validate`'s produced-no-result diagnostic must name the *effective* parser. Naming the global while an override produced the empty result would misreport the guard the per-gate baseline leans on.

**A consumer parser command** binds any value written against it in four ways:

- It receives the log path alone, with no suite name and no exit status. A field most parsers never read is not passed, and a consumer needing exit-code semantics for a suite leaves that suite on the global adapter.
- The value word-splits: the dispatch splits it on whitespace and spawns the words with no shell. So **no argument a value spells may contain a space**, and a value needing to pass one passes a rule that derives it instead.
- The log path is **appended after everything the value spells**: a value carrying its own operands spells them first and the log arrives last.
- Its exit status is not read: the scenario lines are its stdout whatever it exits with. A command that prints none, or cannot be spawned, leaves the produced-no-result guard to fail the run (§bin/run-validate.sh).

**A third bare-name adapter beside `exit-code` and `libtest` is refused.** A kit-shipped parser is an `--emit` arm reached through the front-end, the convention gate-sdk/SPEC.md §The knob file names, which is how a parser value reaches each shipped parser arm. A consumer whose parser the kit does not ship keeps authoring a command, and that command extends the set rather than replacing a working default, since `exit-code` is the default.

**Coverage.** Neither adapter is a gate, so their branches are covered by `gate-tests/evidence-lib.test.sh`, driven through the front-end. This repo's own wiring of the knob has a second suite, `scripts/gate-tests/evidence-parser-values.test.sh`, driven the same way. It drives the *configured value* rather than a hardcoded arm, so it notices a change that deletes a value's target.

- Both read the dispatch's answer out of `--diff-baseline`'s findings against a fixture baseline, which is what a caller can observe: a scenario the parser failed to produce reds as an absent row.
- They cover the per-suite dispatch with its global fall-through, and the absent-from-baseline triple.
- The triple's `ignore` edge carries a test of its own, since the narrow side is the half a later session widens by accident.

**A dual-held helper's parity is compared by classification, never by representation.** The comparison drives one canned corpus through each holder and compares what each classifies. One side may answer in exit codes and a stdout line and the other in an enum, and a difference of representation is no disagreement. It commits no expected file: a maintained golden is a third copy to drift, and the failure the comparison catches is one side edited without the other. context-kit's floor predicate takes the same shape (context-kit/SPEC.md §bin/env-probe), reusing the rule and no part of this kit's mechanism, and this paragraph is the rule's one home.

### Baseline manifest

Held-constant, edited by human commit only. It is a tracked checked projection of the workflow directory, so its first line is the pointer-form header `# contract: evidence-kit/SPEC.md §Baseline manifest — held-constant validate baseline: <suite> <scenario> <status> [<slug> [reproduces-at=<rev>]]` (the form ruled by gate-sdk/SPEC.md §The workflow directory, whose em-dash tail carries the line grammar). Below it, one line per known scenario, `<suite> <scenario> <status> [<slug> [reproduces-at=<rev>]]`:

- **`<slug>`**, the blocking slug, is required exactly when status is `fail` or `ignore` and forbidden when `pass`. Each slug resolves to a live task (§check-evidence-baseline) or a configured permanent marker.
- **`reproduces-at=<rev>`** records a commit at which the row's red reproduces. It is allowed only after a slug, `<rev>` is 7 to 40 lowercase hex characters, and §check-evidence-baseline says when a row owes it. The token is optional, so a baseline with no flips never mentions it and an older row needs no migration.
- A `pass` row carrying `reproduces-at=` is red, and a fifth field of any other shape, or a sixth field, is a grammar error.

Tooling never writes the file: a promotion, a held-constant red recovering to pass, is a human commit, which keeps the baseline honest. Any row move also stales the suite's recorded evidence line; the deferral recipe that re-records it is §check-evidence-manifest's.

**The fail-closed rule keys on `fail`, never on non-pass.** For a scenario with no baseline row:

- observed `fail` is a new failure, so a missing `pass` row loses no enforcement;
- observed `pass` is no red. Its cost is classification: a later regression reads as a new scenario, not as a silent green;
- observed `ignore` is **silent**: an ignored test is a non-verdict, with no assertion here to converge on.

Widening to non-pass would redden a libtest consumer's newly-added `#[ignore]` test. A fail-closed appetite for absent `ignore` is a separate argued change with its own delta to this section, never a rider. The skip demotion (§bin/diff-baseline.sh) stays a baseline-row concern and does not reach absent scenarios: a skip-demoted observed `pass` absent from the baseline falls under the classification-cost rule.

So an observed set carrying no baseline rows and no observed `fail` produces **no findings and exit 0**. That is the honest answer for a suite nobody has baselined yet, and a *wrong* one for a suite name that was never a suite. The two are indistinguishable at this layer, which is the ground for the argv-shape refusal §bin/diff-baseline.sh states.

**A row is a claim about one scenario, and a suite's scenarios come from its parser.** The row asserts that *that scenario* is held at the recorded status, and a scenario is whatever the suite's configured parser emits (§The evidence adapters).

- A suite carrying a single scenario has a baseline that asserts about the suite as a whole and nothing finer: **adequate** where the suite's arms are not independently meaningful, and **empty** where they are.
- Finer coverage is bought by **configuring a parser**, never by hand-authoring rows. The rows follow the parser's output, so they are recorded from a run rather than maintained against one, and under-coverage is a parser question, not a row-count one.
- A gate `gates.list` declares `# unregistered:` (gate-sdk/SPEC.md §Layout and configuration) is not a scenario of the gates suite. Its row leaves in the deregistering commit, since a row left behind is an absent `pass` scenario and reads as a new failure (§bin/diff-baseline.sh).
- Prose quoting a row copies that claim, bound through §The baseline-claims arm.

**An `exit-code` suite baselined at `fail` asserts nothing at all.** The suite has one scenario, its whole verdict. Any non-zero matches the baselined `fail`, and a zero is an unpromoted recovery, which is not a red either, so every outcome reads clean. That is no coverage wearing a verdict. The remedy is the rule above: give the suite a parser, so its arms become scenarios a `pass` row can hold.

**Which task a slug names, when more than one could.** The slug names the **standing** unpaid price the row was written to hold visible, never the topmost cause of the latest run. A transient condition that also fails the scenario (a polluted corpus, a half-applied fix, a dirty worktree) is diagnosed in its own entry and leaves this row alone, on two grounds:

- a slug that changes identity whenever someone cleans the tree is not held-constant;
- re-attributing to the transient makes every clean-tree run read as an unpromoted recovery and the next dirty one as a new failure. §bin/diff-baseline.sh splits on the row's status and cannot see which of two stacked causes produced it.

### Evidence manifest

Committed, written once per run. It is the versioned record a run's Statement is built from (§The gate-run predicate), and the Statement, not the manifest, is the payload an attestation verifier reads. The file header is `# contract: evidence-manifest v2`; the `v<n>` marker names the major alone, since the manifest has no minor, and a line kind every v2 reader skips can be added without moving it.

- **The third field names the line's kind.** A field starting `sha256=` makes a **suite line**, one starting `control=` a **control line** and one starting `mutation=` a **mutation line**. Any other third field is a grammar error.
- **A suite line is twelve fields:** `<run-key> <suite> sha256=<log-hash> pass=<n> fail=<n> ignore=<n> verdict=<clean|new-failures> <date> commit=<hex> tree=<clean|modified> cmd=<command-digest> origin=<local|imported>`. A run supersedes that key's prior line for every suite it ran. `<log-hash>` and `<command-digest>` are 64 lowercase hex characters, each `<n>` is decimal digits, and `<date>` is the `YYYY-MM-DD` digit shape, held as a shape and never parsed as a calendar date. `<hex>` is 40 or 64 lowercase hex characters, or `-` on an unborn branch, and `tree=` is `-` exactly when `commit=` is. `cmd=` is the command digest (§The gate-run predicate), and `origin=imported` marks a line §import-gate-run recorded from a Statement produced elsewhere.
- **`commit=` and `tree=` are read per suite**, after its pre-hook and before its run and, for a suite run beside others, once more after it (§bin/run-validate.sh, *Suites side by side*). They are read by `git rev-parse HEAD` and `git status --porcelain --untracked-files=no`, the reads the provenance block makes (gate-sdk/SPEC.md §run-gates, *The provenance block*), so untracked files are left out. Under `EVIDENCE_KIT_TREE_UNTRACKED=count` the tree read is `git status --porcelain --untracked-files=all` instead, and an untracked path that is not ignored, and that is neither under `EVIDENCE_KIT_TMP_DIR` nor the Statement's path, reads `modified`. An untracked link is judged where it sits, its parent resolved and its leaf kept, never by its target. A pre-hook that rewrites a tracked file therefore shows as `tree=modified` on that suite's line alone. The fold follows every read, so a run from a clean tree reads `clean`, but a rerun over an uncommitted fold reads `modified` on every line, truly, since the gates suite reads the tracked manifest. Commit the fold before a rerun meant to record `clean`.
- **A control line is nine fields:** `<run-key> <suite> control=<name> scenario=<scenario> witnessed=<red|green|absent> <date> commit=<hex|-> cmd=<command-digest> assign=<assignments-digest>`, one per test control the run witnessed (§Test controls). `commit=` and `cmd=` repeat the values on the suite line it follows and `assign=` digests the assignments the control ran under, so the line says which run of which command it witnessed under which declaration. It sits directly after its suite's line, in `EVIDENCE_KIT_CONTROLS` order, and a control line with no suite line of its key and suite above it is malformed.
- **A mutation line is seven fields:** `<run-key> - mutation=<clean|survivors|failed> survivors=<n|-> <date> commit=<hex|-> cmd=<command-digest>`, written once per run whose `EVIDENCE_KIT_MUTATION_CMD` is set, after the last suite's lines (§Test controls, *Surviving mutants*). The second field is `-`, since the run spans every suite. `survivors=` is `-` exactly when the outcome is `failed`. `commit=` is `HEAD` as the spawn reads it.
  - Its `cmd=` is the SHA-256 of one newline-terminated line, `mutation <elements>`, the argv elements re-joined with single spaces. One function in `native/src/evidence.rs` serves the writer and §check-evidence-manifest (A), so an edited command reads as a new one.
  - A run supersedes the key's prior mutation line, and a run without the command leaves it standing.
  - Every v2 reader knows the kind: the fold, `check-evidence-manifest`'s grammar arm, and `check-test-control`, which skips it. The header stays v2, since no field of an existing kind moved.
- **Supersession follows the suite.** A run or an import that supersedes a suite's line drops that suite's control lines with it, since they witnessed the superseded run. An imported suite therefore carries no control line until a local run witnesses one.
- **The first eight fields keep v1's order and spelling on purpose.** The trajectory extractor reads historical manifests of both majors through the `sha256=` third field and the line's last `fail=` (drift-kit/SPEC.md §The published-evidence extractor), and the appended fields never spell `fail=`. A control or mutation line's third field keeps it out of that extractor's count.
- The captured log stays uncommitted under the tmp dir. Its digest pins the log the counts came from; `cmd=` pins the command behind it. The binding digest that joins them is derived from the line's own fields and never stored on it.
- The run key scopes the line, so the boundary-truncate knob can clear the manifest at the start of the next iteration.

**The migration from v1.** The writer writes v2 only. `--run-validate`, finding a `# contract: evidence-manifest v1` header at its fold, rewrites the header to v2 and drops every v1 data line, since a v1 line carries neither a commit nor a command. A partial run straight after an upgrade therefore leaves the suites it did not run without a line, and §check-evidence-manifest's close-entry assertion asks for a full run before close: those suites have no v2 evidence.

**Any other header refuses.** The guard that refuses an absent manifest reads its first line. A v1 header is rewritten at the fold and a v2 header is kept. Anything else refuses at exit 3 before the claim, a store that does not parse, naming the header it found or its absence: another major, a first line that is no `# contract:` header, an empty file. So no suite runs and nothing is written, since the writer never guesses which grammar a file it cannot name holds. A manifest whose mode denies the write refuses there at exit 3 too, since a run whose result cannot be recorded is not worth its time. `check-evidence-manifest` reads both majors, each under its own grammar, so a v1 file whose lines are v1 stays green and an adopter upgraded by `init` is not red before its next run. `init` seeds new trees at v2, and the boundary truncation keeps whatever header it finds.

**The spine touches this file only after its last suite has run**, and that is contract. The `--run-validate` arm accumulates its rows in a batch file under the tmp dir and folds them in as a single write. The fold drops this iteration's prior line for each suite the run covered and re-appends the batch in configured-suite order. The write **publishes by rename**, which is what keeps the torn read §The producer-liveness lock calls unreachable out of reach. The lock's destructor claims the batch file too, so an aborted run leaves no orphan under the scratch dir.

The single fold leaves a suite free to sit anywhere in the roster even when its own precondition is a clean worktree. A spine writing per suite dirties the tree before such a suite's turn, so every full run reddens it for its roster position alone. Pinning it to the front of the roster is mitigation, not a fix: nothing asserts the position, so a second such suite re-breaks it silently.

**Line order follows the configured roster, not run history.** A repeat run rewrites this iteration's rows where they already were, so a run whose counts and date are unchanged leaves the file byte-identical. A concurrent or repeated producer therefore surfaces no diff without content behind it.

**An aborted run writes nothing.** It leaves the manifest as it found it, which is what the abort's own diagnostic claims. A partial manifest is inadmissible anyway: §check-evidence-manifest's close-entry assertion wants a clean line for every configured suite.

**A run killed from outside lands in the same place and prints nothing**: a `timeout`, a SIGTERM, a cancelled session. The fold is the only write, so a kill at the roster's last suite discards every earlier suite's clean row as a kill at its first one does. A caller therefore leaves the spine unbounded, and a deadline short enough to fire is the caller's defect.

**The header is a wire-format version marker, not a doc pointer.** gate-sdk/SPEC.md §The workflow directory rules that as one of the two payload forms a checked projection may carry, and this section is the statement that form requires. `check-evidence-manifest` owns it, reading the header's major and applying that major's grammar. A consumer that also runs canon-kit's `check-spec-pointer` over its workflow dir whitelists **this** file there (`CANON_KIT_COMMENT_WHITELIST`), since a version marker resolves as no path. The baseline is pointer-form and needs no whitelist entry.

### The gate-run predicate

The one definition of the Statement this kit writes and reads, so a validate run is readable by an attestation verifier or a transparency log, tied to the commit it tested and the command that produced its counts.

**The Statement** is an in-toto Statement v1, with `_type` `https://in-toto.io/Statement/v1` and `predicateType` `https://checkwright.dev/gate-run/v1`. Its `subject` holds one resource descriptor, `{"digest": {"gitCommit": "<hex>"}}`, the commit the run tested, 40 or 64 lowercase hex characters as in-toto's digest set defines `gitCommit`. A Statement serializes as one JSON object with sorted keys and no insignificant whitespace, so the same run gives the same bytes.

**The predicate** carries these fields, each required:

| Field | Holds |
| --- | --- |
| `contract` | the predicate's version, a Semantic Versioning 2.0 string, `1.1.0` at this major |
| `run` | the run key (§The evidence adapters): the iteration, else `EVIDENCE_KIT_RUN_ID` |
| `provenance` | the provenance block, gate-sdk/SPEC.md §run-gates' one definition, embedded whole and never restated here |
| `suites[]` | one object per suite the run ran, in configured-suite order |
| `suites[].name` | the suite |
| `suites[].command.sha256` | the command digest (below) |
| `suites[].log.sha256` | the captured log's digest, the manifest line's `sha256=` |
| `suites[].counts` | `{pass, fail, ignore}`, integers |
| `suites[].verdict` | `clean` or `new-failures` |
| `suites[].date` | the line's `YYYY-MM-DD` |
| `suites[].tree` | `clean` or `modified`, the worktree state when the suite started, and for a suite run beside others when it ended too, under `EVIDENCE_KIT_TREE_UNTRACKED` |
| `suites[].binding.sha256` | the binding digest (below) |

**The command digest** is the SHA-256 of two lines: `run <words>` and `parser <words>`, each newline-terminated. `<words>` is the suite's resolved `EVIDENCE_KIT_RUN_<suite>` value, then its effective parser value, each split on whitespace and re-joined with single spaces, which is the argv the spine spawns. The pre-hook is left out, since it prepares the tree and produces no count. The value is hashed as resolved, so a host that spells the same command differently, such as an absolute `GATE_SDK_NATIVE_BIN`, binds differently, and the verify arm reports that as a command mismatch, never as a pass.

**The binding digest** is the SHA-256 of the newline-terminated lines `gate-run-binding v1`, `<suite>`, `<command digest>`, `<commit>`, `<pass> <fail> <ignore>`, `<verdict>` and `<log digest>`. It joins the command, the source commit and the counts in one value a hash-only log entry can carry. The predicate carries it and the manifest line does not, because every input is already on the line.

**The predicate's version follows the verdict contract's rule** (gate-sdk/SPEC.md §run-gates, *The verdict contract's version*): the same major, minor and patch triggers, and the same reader's half. The major is also spelled in `predicateType`, so a `v2` predicate is a new type URI, which a generic in-toto policy can match without parsing `contract`. A reader refuses a type URI or a `contract` major it does not know, and ignores fields it does not know.

**The published schema and golden.** `docs/contracts/gate-run/v1/` holds `schema.json`, a JSON Schema (draft 2020-12) for the Statement, and `statement.json`, a Statement rendered from a fixed manifest batch and a fixed provenance block. A unit test in the module that renders the Statement byte-compares the golden and holds the schema's predicate and suite property names and `required` sets equal to the fields the renderer writes, so neither file moves without the other. A sibling test holds the `contract` pattern to the reader's SemVer check, so the schema admits no version the reader refuses. They are fixtures held by a test, never a regenerated projection. The schema is published because any producer may write a Statement (§verify-gate-run).

**The kit emits and never signs.** The DSSE envelope, its `payloadType` `application/vnd.in-toto+json`, and the signature are the signer's. A signature the kit made would be made by the same process the committing agent runs, which is exactly the identity an attestation has to be independent of, and holding a key would break the adopter constraints (gate-sdk/SPEC.md §The adopter constraints). A keyless, identity-bound signer in the consumer's CI wraps the Statement as it stands. A signer that builds its own Statement takes the `predicate` member alone *(inferred: the signer side is outside the tree)*.

**The Statement carries no origin.** It is written at run time from the suites that run ran, so each of its suites is the producer's own. Whether a suite line in this tree was run here or imported is the manifest's `origin=`, and the verify arm judges a Statement's fields whoever produced it.

**Honest limits.** An unsigned Statement proves its binding is consistent, never that the run happened: anyone holding the fields can recompute every digest, and that proof is the signer's. A `tree: modified` suite ran on content that is not the subject commit or, run beside others, may have, and the Statement says so rather than hiding it. The command digest binds the argv and not the programs it names, so a binary that changed under the same argv is visible only through `provenance`. It binds the configured parser words and not the log path the spine appends to the parser's argv at spawn, which is the run's own scratch path and no part of the command. And it binds neither the baseline file nor the skip file, though both decide `verdict`: a `clean` verdict is clean against the baseline the producing tree held, which the subject commit carries only where that file is tracked and the suite's `tree` is `clean`.

**The untracked policy is the producer's.** The Statement records `tree` and check 5 reds `modified`, so a verifier gains the strictness by reading a Statement produced under `EVIDENCE_KIT_TREE_UNTRACKED=count`. The provenance block's `worktree` stays gate-sdk's tracked-only read (gate-sdk/SPEC.md §run-gates), so a `clean` block may sit beside a `modified` suite, and verify judges the suite's field. **Its honest limit:** the Statement does not record which policy produced its `tree` values. A consumer whose predicate depends on the count binds the knob in its tracked knob file, where producer and verifier read the same value.

### The producer-liveness lock

Uncommitted, under `EVIDENCE_KIT_LOCK_FILE`. A stage stamp proves invocation and an evidence line proves a green result, but neither can say a producer is *still running*: a file read at an instant cannot carry that. The manifest's own guarantees do not reach it either. §check-evidence-manifest's assertion A asserts suite-roster completeness at a close cursor, and the spine's single fold makes a torn read unreachable. The gap is liveness alone, and the lock is the artifact that closes it.

**The record** opens with one line, `pid=<n> run=<key>[ handoff=<path>]`, fields in that fixed order, where `<key>` is the evidence-line key the run-key reader yields. `<n>` is a positive decimal with no leading zero, one whitespace byte separates each pair of fields, `<key>` carries no whitespace, and the line ends in a newline. `<path>` is rooted in either path dialect (gate-sdk/SPEC.md §The path-dialect contract), non-empty, UTF-8 and free of whitespace. Any other first line does not parse: an empty file, an unterminated line, a relative or empty path, a repeated or reordered field and any other field included. Every field has a named reader; the optional third field's reader is delegation-kit's turn-end hook under its `resume-wait` member (§Producers and consumers). The crate parses the grammar in one place, so every reader of a record, this kit's and guard-kit's alike, takes the same verdict on the same line. A start timestamp is refused: under a PID-liveness stale policy it has no reader.

**A second line, `tree=<path>`, may name the one work tree the run depends on.**

```
pid=4242 run=ci-long
tree=/work/repo-a
```

The writer declares that the run reads and writes that tree and no state another tree can move: no branch by name, no stash, no second tree. A run that depends on more writes the line empty, `tree=`, the explicit whole-clone statement, or leaves it out, which says the same. A run that touches no tracked path, ref or stash in any work tree writes `tree=none`, the none statement. A guard that asks every launch to state its tree accepts all three (guard-kit/SPEC.md §Layout and configuration, `GUARD_KIT_RECORD_TREE`). `<path>` is the whole rest of the line, so it may hold a space. It is UTF-8, rooted in either path dialect, and names the tree's root or a directory in it. The line ends in a newline, and one carriage return before that newline is dropped. On a Windows host `/<letter>/…` is read as `<letter>:/…`, since a launcher under an MSYS shell spells its own directory so.

**The line never makes a record malformed.** A second line that is absent, empty, unterminated, relative other than the word `none`, or of any other shape holds the whole clone, and the record says what its first line says. It is a line of its own for that reason: a reader that stops at the first line keeps its verdict, and one that meets a half-written record reads it as holding the whole clone. A field on the first line would make the record unparseable to every reader that does not know it, and a guard that skips an unparseable record would stop holding anything.

It has two readers. guard-kit rule `git_mutation_under_producer` (guard-kit/SPEC.md §The generic ruleset) holds the named tree, nothing for the none statement, and the whole clone otherwise. delegation-kit's turn-end hook (delegation-kit/SPEC.md §The turn-end liveness hook) releases a session from runs in work trees other than its own, by the rule that section states, and from nothing else. Every other reader judges liveness on the first line alone, so a none record is as live to it as any other, and no kit writer writes the second.

**A later line, `session=<id>`, may name the session that launched the run**: the harness's session id, which it exports to every shell it starts (gate-sdk/SPEC.md §The hook contract). `<id>` is non-empty and holds no blank, and the line is terminated as the `tree=` line is. It may stand second or third. Like the `tree=` line it never makes a record malformed: an absent, malformed or repeated line names no session. Its one reader is context-kit's clear verdict (context-kit/SPEC.md §The clear verdict), and no kit writer writes it: its producer is whoever launches the run. An agent's shells carry its main session's id, so its records name that session.

**The grammar has a second writer class, so a change to the record shape has both callers in view.** A session that backgrounds a shell child writes a launch-time liveness record in this same grammar. Whoever arrives after the session dies can then still ask whether the orphan is writing (delegation-kit/SPEC.md §The delegation model owns that rule). The two writers share the grammar and the predicate below, and nothing else. The atomic create-exclusive claim is this lock's alone, since a launcher recording its own child's PID has no second claimant to exclude.

**The lock is held if and only if the recorded PID is alive**, so a leaked lock self-invalidates. An **age-based TTL is refused**: a long validate run outlives any honest TTL, and a long run is the case the lock exists for. A TTL short enough to reclaim a crashed run promptly declares a healthy long run dead, restoring the false green the lock removes.

**The liveness predicate** is the one all three readers share. A pid is held when any leg says held, and the reading it must never give is a false **free**: a producer running under another uid exists but cannot be signalled. A pid that is not a positive decimal with no leading zero names no process and reads gone before any leg is asked.

- **unix.** Signal 0 is the cheap existence probe: the predicate calls `kill(2)` and reads `EPERM` as held and `ESRCH` as gone. A pid past the width of the platform's pid type reads gone unprobed.
- **Windows, the native leg, asked first.** It opens the process for limited query. A process that has not exited, or whose exit code cannot be read, is held. An open denied for access is held too, the `EPERM` reading carried over. Any other answer is gone.
- **Windows, the MSYS legs behind it.** The shell's `kill -0` builtin runs first, whose exit status conflates the two readings. `ps -p` is the fallback, where any evidence of existence means held.

The native leg exists because a Windows record names a pid in one of two namespaces: an MSYS shell's, from a Git Bash launch, or Windows's own, from a PowerShell launch. The MSYS legs read a live Windows pid as gone, which the native-Windows leg's liveness step measured. Reading `/proc` to confirm process *identity* is refused separately: it is unportable, and the OS-reach constraint (gate-sdk/SPEC.md §The adopter constraints) makes a Linux-only predicate a cost.

**A reader's own pid is never a held reading.** No reader is the producer its record names: the writer reads before it claims, and its release compares pids without the predicate. A record naming the reader's own pid therefore names a recycled id, and the producer it recorded is gone.

- **unix.** One namespace, so the predicate answers gone without a probe.
- **Windows.** The reader's pid is Windows's own, while a record may name an MSYS pid of the same number. Only the native leg is skipped, and the MSYS legs still answer.

**On a non-unix build an absent `ps` leaves the predicate unable to answer, and every reader, the writer's own claim included, refuses rather than reads free.** `ps` is reached only when the native leg and `kill -0` both read gone. Without the fallback, a process that exists but cannot be signalled is indistinguishable from one that is gone. Reading the unanswerable case as free would restore the false free the fallback closes. The refusal takes the guards' exit 2 wherever the reader has one.

**PID reuse is a named, accepted residual.** A recycled PID yields a false *held* reading, which refuses a stage entry that could have proceeded. That direction fails closed and costs one file deletion to clear, against a defect that would cost the next session an evidence file changing underneath it. These cases are instances of the same residual, with the same direction and clearance:

- the writer's own refusal reads the identical predicate, so a recycled PID makes `--run-validate` over-refuse;
- on Windows, an MSYS pid that numerically matches a live Windows process reads held through the native leg;
- on Windows, each MSYS leg is a spawned process holding an MSYS pid of its own for the length of its probe, so a record naming that pid reads held through that leg.

The reader's own pid is the one recycling the residual does not cover (above).

**The claim is atomic create-exclusive, never check-then-write**, and the asserted property is two-part: it succeeds for exactly one producer, *and* the record publishes whole. The idiom builds the record in a temp file under the same scratch dir, then `ln` it into place, which fails if the target exists. `mkdir` and a `set -C` redirect are atomic on the first half only: each leaves a window where the lock exists and its record does not. Because the record publishes whole, a reader never interprets a partial lock or an empty one, so an unparseable lock is corruption and fails closed rather than reading free.

The writer-side refusal (§bin/run-validate.sh) is what makes the atomicity *required*. A read-then-claim would let two producers both observe a clear lock and both claim, the second's record overwriting the first's. That is the two-producer case the refusal closes, and it defeats conditional release too: "still ours" cannot be answered from a record another producer overwrote. The claim's success *is* the check, so there is no interval between them to lose.

**The release is conditional: remove only if the lock is still ours.** The writer compares the recorded PID against its own and removes nothing on a mismatch. The property is the comparison, whatever mechanism runs it. With an unconditional release, whichever of two producers exits first deletes the survivor's lock, and a preflight then reads free with a producer still live.

Atomicity does not make the condition redundant. The case the condition closes is a lock removed by a path *other than* the reclaim below: an operator deleting an apparently-stuck lock, or a future code path. Producer A is still alive and unaware, producer B claims the freed slot, and A's unconditional release would delete B's live lock. A producer correctly identified as stale is not that case, because its release runs synchronously within its own exit and a `SIGKILL` skips the release rather than deferring it. Atomicity makes "still ours" *answerable*; conditional release acts on the answer.

**The reclaim path** a runtime artifact owes is three layers, and all three are asserted:

1. the writer's destructor, which covers every exit path the spine has;
2. the readers' PID-liveness predicate, which makes a leaked file inert;
3. the consumer's scratch-boundary wipe, which removes it.

The one honest limit is that a destructor does not run on a `SIGKILL`, and that residual is inert through the second and third layers. No close-surface declaration is owed: that obligation attaches to capture-tier members of the workflow directory, and this lock lives in the scratch tier.

**evidence-kit owns the lock at both ends; lifecycle-kit contributes only the hook it already ships.** The lock is a property of the *producer's run*, and this kit owns the producer and the scratch directory it lives under. `LIFECYCLE_KIT_ENTRY_PREFLIGHT` is a generic per-stage hook naming no evidence surface, so a second evidence-kit gate on that roster adds no cross-kit dependency. The consumer wires it as it wires the manifest gate (§lifecycle-kit integration).

A lock held by lifecycle-kit is refused. That kit would have to know this one's scratch knob, a downward dependency onto one producer kit. It would also have to model every producer's lock rather than offer one hook any producer's gate can hang from.

### bin/run-validate.sh

The codified spine, bounded by the producer-liveness lock. In order:

1. the guards, then the claim;
2. per suite, first the reuse read where the consumer selects it (below). Only where it answers no does the suite run, alone or beside others where the consumer selects it (*Suites side by side*, below). The order is the optional pre-hook, then the suite run, its log parsed, diffed per-scenario against the baseline's suite slice and read against its time budget. Its flake re-runs follow, then each of its test controls (§Test controls);
3. one evidence line per suite that ran, whose verdict is `clean` unless the diff finds a new failure, followed by one control line per control it ran.

The lines batch under the tmp dir and reach the manifest in the single fold §Evidence manifest rules, so a suite never runs against a tree the spine has already written to. The spine never edits the baseline and surfaces a non-zero suite exit verbatim. It never retries: a flake re-run observes and never decides (*The flake reading*, below). A log with no parseable result is a run failure, not an empty diff.

**A suite may be reused instead of run.** Where `EVIDENCE_KIT_REUSE_SUITES` names the suite, the spine reads the manifest's line for it under the current run key, local or imported. It reuses that line when all of these hold:

- its `verdict` is `clean` and its `tree` is `clean`;
- its `cmd=` equals the suite's command digest as this tree resolves it;
- its `commit=` is `HEAD` or an ancestor of it;
- `git diff --quiet <commit> HEAD -- <reach>`, with one `:(exclude)<pathspec>` per `EVIDENCE_KIT_REUSE_IGNORE` element, exits 0, and the tracked worktree reads clean over `<reach>`. The reach is the suite's `EVIDENCE_KIT_REUSE_REACH_<suite>` pathspecs, or `.` for the diff and the whole worktree for the clean read where it has none. So the content the suite would run on is the content that line judged, over its reach and outside the ignored paths;
- its date is no later than the run's date and at most `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS` days before it, and, where the cursor yields the iteration's earliest validate stamp, no earlier than that stamp's date, the floor assertion (A) of §check-evidence-manifest reads;
- no `EVIDENCE_KIT_CONTROLS` entry names the suite, since an imported line carries no control line and a reused one would leave the control unwitnessed;
- no `EVIDENCE_KIT_TIME_BUDGET_<suite>` or `EVIDENCE_KIT_FLAKE_RUNS_<suite>` member is set for the suite, since a line carries neither reading and a suite carrying a budget or flake member is not reused: its readings are always taken from a run.

Any condition unmet runs the suite. A `git` the read cannot start is exit 3, and a `git` answering non-zero is a condition unmet.

**A reach fails closed.** A member the read cannot take as a reach, one holding no plain pathspec word or one with a word naming no path `git ls-files` tracks, is read as the whole tree, never as a narrower reach. The run says so on stderr: `run-validate: EVIDENCE_KIT_REUSE_REACH_<suite> <reason> — <suite> is read over the whole tree`. The table validator refuses the first shape before the read, so the second is the one a valid config reaches: a reach naming a path renamed away would otherwise hold still forever.

A reused suite is no suite the run covered. Its line stays where it is, it adds no line to the batch, and it is left out of the run's Statement. The run prints `run-validate: <suite> reused — clean at <short-commit>, content equal outside EVIDENCE_KIT_REUSE_IGNORE`, and where the suite's reach was read, `run-validate: <suite> reused — clean at <short-commit>, content equal over EVIDENCE_KIT_REUSE_REACH_<suite> outside EVIDENCE_KIT_REUSE_IGNORE`. A run whose every suite is reused folds no suite line and renders no Statement, and says so on stderr, since a Statement with no suite is no run. Its mutation line, where `EVIDENCE_KIT_MUTATION_CMD` is set, folds alone (§Test controls, *Surviving mutants*).

**Why the tree and not the commit.** A verdict is about the content a suite ran on, and the commit validate runs at is never the commit CI ran at: its own entry stamp is a commit. Equal content outside a declared set is the narrowest key that survives that stamp. The declared set is the consumer's statement that the reused suites do not read those paths, a claim the kit cannot check, so it ships empty and an empty set keys on identical content. A reach is the same unverifiable claim made from the other side, the paths a suite does read, so an unset reach keys on the whole tree. It narrows the clean read too, since a dirty path the suite never reads no more changes its run than a committed one, while the ignored set stays out of that read, so an unset reach reads the worktree exactly as before.

**Why the manifest and not the verdict store.** `GATE_SDK_VERDICT_STORE` holds per-gate battery verdicts keyed on a tree, a different subject on a different record. The suite's line is already the record every reader of validate's evidence reads, and an imported line already says where it came from.

**The reuse read's honest limit.** The date condition is conservative at its default. With `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS` at `0`, a CI line dated the day before the run is not reused, and the suite re-runs. A wider window reuses it, but never below assertion (A)'s floor, since a reused line (A) refuses would cost the close entry a suite the run could have covered. Where the cursor yields a floor, the window past it only bites where validate's own runs cross midnight, and with no cursor the window alone bounds it. The command digest binds the argv and not the host or the environment, so a CI verdict reused here was judged on CI's host. That is the reuse the knob selects, and `origin=imported` keeps it visible.

**Suites side by side.** Where `EVIDENCE_KIT_JOBS` is above 1, neighbours in `EVIDENCE_KIT_SUITES` that `EVIDENCE_KIT_PARALLEL_SUITES` names form a **group**, and at most that many of a group run at once. They start in roster order, each as a place frees. Every other suite runs alone, once all before it have ended. So does a suite the reuse read never asks about for its control, budget or flake member, since a control wants the tree its suite just ran on and the other two read the clock. A name the roster repeats opens a group of its own, since its two runs share one log.

Where that would put two suites in one group and `EVIDENCE_KIT_PRE_HOOK` is set, every suite runs alone instead, since a hook may write the tree under a running sibling. Stderr then says `run-validate: EVIDENCE_KIT_PRE_HOOK is set — every suite runs alone`.

- **What a reader sees is the serial run's.** A suite alone takes its reuse read as its turn comes. A group takes its members' reads in roster order before its first suite starts, so a group is the suites to run, and one left with a single suite runs it alone. Reuse lines, verdict lines, batch, fold and Statement stand in roster order whatever order the suites end in, and each suite has its own log. One claim of the lock covers the run. A group with more than one suite left to run prints `run-validate: <suite>, <suite> run side by side, at most <n> at once` before its first starts.
- **The tree is read twice for each suite run beside others**, before it starts and after it ends. `commit=` is the first read's. `tree=` is `modified` where either read is, or where the two name different commits, so a sibling that moved the tree costs both their claim to a clean one. The refusal of a suite whose commit is not the Statement's subject reads the first.
- **A failure to run stops the rest.** Where a suite gives an error that ends the run, no further suite starts, the running ones are waited for, and the run ends with the first such error in roster order. A suite that ends in new failures is a verdict, and stops nothing.
- **A suite run beside others has no terminal.** On unix it leads a session of its own with an empty standard input, so a read there ends at once and an open of `/dev/tty` fails. A suite that wants a typed answer is therefore left unnamed. On Windows its standard input is empty and the console stays in its reach. A suite alone keeps the run's standard input, and its terminal where that input is one (*A stop reaches the program the run waits on*).
- **An interrupt stops them all.** `SIGINT`, `SIGTERM`, `SIGHUP` or `SIGQUIT` sent to the run goes on to the process group each of them leads. They share one grace of 35 seconds, and what is still running past it is killed. The run then ends by the signal, with nothing folded. On Windows each suite is a job, which the console handler ends. The grace is above the 30 seconds a battery gives its own members (gate-sdk/SPEC.md §run-gates), so a suite that is a battery stops those first, where that battery is in the suite's group and receives the signal.

**Its honest limits.** Independence is the project's claim and the kit cannot check it: two suites that write one path need not move the tracked tree, and a sibling that changes a file and restores it between the two reads is not seen. The count bounds suites and not processes, so a suite's own fan-out, `GATE_SDK_JOBS` for a battery or a build's threads, is set where that suite reads it. And a suite sensitive to load may fail beside a sibling, which is a red to look at, never one the run retries.

On unix a stop reaches them only through the run. `SIGKILL` cannot be caught, so a run it ends leaves the suites it had started side by side running to their own end. A terminal's suspend stops the run alone: those suites go on, and no other starts until the run continues.

**A stop reaches the program the run waits on.** A suite that runs alone, its pre-hook, its flake re-runs, its control and the consumer's parser are each stopped as suites side by side are, one program at a time. On a caught signal the run sends that same signal on, waits up to the same 35 seconds, kills what remains, and ends by the signal with nothing folded. No later program starts. What a program leaves running at its own exit is untouched. A signal the run was started ignoring stays ignored.

- **Which processes it reaches turns on the run's standard input.** Where that is no terminal, the program leads a session of its own, and the whole of its process group is stopped. An open of `/dev/tty` there fails, and the program still reads the run's standard input. Where it is a terminal, the program stays in the run's own process group, since a session of its own would lose the terminal a suite may ask for a typed answer on. The parser reads its log and no terminal, so it is always run as in the first case. On Windows each program is a job, which the console handler ends at once.
- **Honest limits at a terminal.** The terminal sends its interrupt to the whole group, so every process of the program gets it. A signal sent to the run alone is passed to the program itself and no further, and what that program started is its own to stop. On Linux the run can tell the two apart and does not send a terminal's signal on a second time. Off Linux it cannot, and the program may get it twice.
- **Honest limits of the grace.** A battery the program starts in a session or group of its own is stopped only by the program. One that is a member of another battery has 30 seconds inside 30, so the outer kill can end it before it has killed its own members, and those that ignore the signal then run on.
- **What a stop does not cover.** `SIGKILL` cannot be caught, so it leaves a program in its own session running to its own end. A terminal's suspend does not reach such a program either. The Statement write command runs after the manifest is published and is not covered: a signal then ends the run as it would any program, and the command may run on.

**The time budget.** For a suite with an `EVIDENCE_KIT_TIME_BUDGET_<suite>` member, every scenario of the suite's own run whose `time=` exceeds the budget is an **over-budget** reading: `run-validate: <suite> <scenario> over budget: <time>s > <budget>s`. A budgeted suite whose parsed lines carry no `time=` at all reads `run-validate: <suite> no timing under EVIDENCE_KIT_TIME_BUDGET_<suite>`, so a budget never passes silently over a parser that cannot time. The budget is a per-test ceiling. It is not a trend, so a consumer sets it with the slowest machine that runs the suite in mind.

**The flake reading observes; it never retries.** A suite with an `EVIDENCE_KIT_FLAKE_RUNS_<suite>` count is spawned that many more times straight after its own run and before its controls. Each re-run uses the suite's resolved argv and environment, and the pre-hook does not run, as for a control. The `k`th re-run's log is `validate-<suite>.rerun-<k>.log` under the tmp dir, which the suite's effective parser maps to `validate-<suite>.rerun-<k>.parsed`.

- A scenario whose status differs across the runs is **flaky**: `run-validate: <suite> <scenario> flaky: <status>,<status>,…`. The statuses are listed in run order, each run's last observation of the scenario winning, and an unobserved scenario reads `absent`.
- The suite's `verdict=`, its baseline diff, its counts and its log digest are the **first run's** alone. A re-run that passes never clears a first run that failed, which is what *never retries* holds.
- The produced-no-result guard holds for a re-run as for its suite.
- The budget reads the first run's times.

**Cost.** Each re-run is a whole suite run, so a consumer observing a slow suite declares a narrower one, as §Test controls advises.

**What a hygiene reading does** is `EVIDENCE_KIT_HYGIENE_ACTION`'s answer (§Layout and configuration): under `report` it prints and the exit is unchanged, and under `fail` the run exits 1 and says how many readings it took. A reading writes no manifest line and enters no Statement; a hygiene field is a minor addition to each when a reader asks for one, as §Test controls says of the predicate.

It is not a gate. It is a tool exercised end-to-end in `smoke/`, with the lock's own behavior pinned by `gate-tests/producer-lock.test.sh`, the pre-hook's ordering and abort by `gate-tests/pre-hook.test.sh`, the control run by `gate-tests/test-control-run.test.sh`, the hygiene readings by `gate-tests/hygiene-readings.test.sh`, and suites side by side by `gate-tests/parallel-suites.test.sh`. The interrupt and the missing terminal of suites side by side are pinned by the crate test `native/tests/pooled_stop.rs`, and the stop of a program run alone by `native/tests/serial_stop.rs`.

**It is the arm-table member `--run-validate`**, reached through `bash gate-sdk/bin/run-gates.sh --run-validate` and dispatched to `native/src/emit/run_validate.rs`. The heading keeps the tool's file name because sibling sections and code directives cite it.

**The exit contract is four-state, which is why the spelling is its own rather than `--emit-`:**

- 0, every suite clean, every control witnessed red, no survivor and no failed mutation run, and no hygiene reading taken under `fail`;
- 1, a suite recorded `new-failures`, a control witnessed no red, the mutation run read `survivors` or `failed`, or a hygiene reading was taken under `EVIDENCE_KIT_HYGIENE_ACTION=fail`: the verdict;
- 2, a refused invocation, split from 3 by gate-sdk/SPEC.md §Output contract's cut. It covers a malformed or unset argument, knob or control declaration, a run with no key, a set mutation command with no since commit, an absent manifest, a held lock, a pre-hook that moved `HEAD`, and a Statement path whose directory does not exist;
- 3, a run that could not start or could not finish its writes. It covers a manifest that cannot be read or whose header is neither major (§Evidence manifest), and a lock that does not parse or cannot be classified. It covers a failed pre-hook, suite or mutation-command spawn, a `git` the reuse read could not start, and a Statement that cannot be staged or published.

The `--emit-` family maps onto `exit(0)` for a document and 2 or 3 for a failure, so it can never return 1. An `--emit-` spelling would rewrite the verdict to the refusal code, making *a suite regressed* indistinguishable from *the run could not start* on the tool whose product is that distinction, and nothing in the battery would report it. gate-sdk/SPEC.md §The bin/-tool contract states the rule, and its §The non-gate arm owns the family test and this member's placement in the class. A refusal is a start-time verdict about the world, not a result, so it takes the guards' codes and not the verdict's.

**It takes no positional argument at all.** Its whole input is the resolved `EVIDENCE_KIT_*` knobs, so the argv-shape refusal and the `--` escape have no free text to bind on. The `-h`/`--help` arm lives in the front-end, as it does for every member of the class. Any argument is refused at exit 2 before the lock is claimed, so a `--help` handed to the member starts no run. That settles this one member and rules nothing for another tool taking no positionals.

**The declared knob roster** is the run's `EVIDENCE_KIT_SUITES`, `EVIDENCE_KIT_RUN_*`, `EVIDENCE_KIT_PARSER`, `EVIDENCE_KIT_PARSER_*`, `EVIDENCE_KIT_BASELINE_FILE`, `EVIDENCE_KIT_MANIFEST_FILE`, `EVIDENCE_KIT_SKIP_FILE`, `EVIDENCE_KIT_QUEUE_FILE`, `EVIDENCE_KIT_TMP_DIR`, `EVIDENCE_KIT_LOCK_FILE`, `EVIDENCE_KIT_RUN_ID`, `EVIDENCE_KIT_PRE_HOOK`, `EVIDENCE_KIT_STATEMENT_FILE`, `EVIDENCE_KIT_STATEMENT_WRITE_CMD`, `EVIDENCE_KIT_TREE_UNTRACKED`, `EVIDENCE_KIT_REUSE_SUITES`, `EVIDENCE_KIT_REUSE_IGNORE`, `EVIDENCE_KIT_REUSE_REACH_*`, `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS`, `EVIDENCE_KIT_PARALLEL_SUITES`, `EVIDENCE_KIT_JOBS`, `EVIDENCE_KIT_STATE_FILE`, `EVIDENCE_KIT_CONTROLS`, `EVIDENCE_KIT_CONTROL_*`, `EVIDENCE_KIT_TIME_BUDGET_*`, `EVIDENCE_KIT_FLAKE_RUNS_*`, `EVIDENCE_KIT_HYGIENE_ACTION`, `EVIDENCE_KIT_MUTATION_CMD`, and `EVIDENCE_KIT_MUTATION_TIMEOUT`. Beside them it reads `GATE_SDK_KIT_DIRS`, the gate-sdk row the provenance block reads for the kit roots. It is a declared roster rather than a set of hardcoded flags because every value is the kit table's, resolved against the consumer's knob file. A hardcoded flag would resolve platform defaults and silently ignore every consumer override. The `*` names are the kit's declared families (gate-sdk/SPEC.md §The non-gate arm).

**Two consumer seams word-split and spawn by design, and neither is an implementation detail:**

- A `EVIDENCE_KIT_PARSER_<suite>` value that names neither bundled adapter is a consumer command the arm spawns against the log (§Layout and configuration states why it is never short-circuited).
- `EVIDENCE_KIT_PRE_HOOK` runs once per suite, before it, with the suite as operand. A failing pre-hook aborts the run at exit 3 with no evidence appended. That ordering is contract, because it keeps a refused run from writing a line.

So the arm's spawned-program set is the consumer's roster and not the arm's: `bash`, `git` for each suite's `commit=` and `tree=` read, each suite's own run command, and whatever the parser, pre-hook, Statement write command and mutation command values name.

**The Statement.** Where `EVIDENCE_KIT_STATEMENT_FILE` names a path, or `EVIDENCE_KIT_STATEMENT_WRITE_CMD` names a command, the run renders one Statement (§The gate-run predicate) covering the suites it ran. It writes the Statement to the path, hands it to the command, or does both. With both empty, the default, it renders none. Writing at run time, rather than from an emitter reading the manifest later, is what lets `provenance` describe the binary, the kits and the tree that actually ran.

- **Its subject is `HEAD` read at the run's start**, after the claim, and its provenance block is read at the same point. A run on an unborn branch renders no Statement and says so on stderr; its exit stays the run's own.
- **Every suite runs at the subject.** A suite whose `commit=` read differs from the subject, because its pre-hook moved `HEAD`, refuses the run at exit 2 before that suite runs, naming the suite and both commits. The batch is dropped with the claim, so nothing is folded or published, and a Statement never attests a suite at a commit other than its subject.
- **Built before the fold, published after it, inside the claim.** The Statement is staged under the tmp dir before the manifest fold, so a staging failure aborts at exit 3 with nothing written. A Statement path whose directory does not exist is refused at exit 2 before staging, with nothing written, a knob naming something absent. The manifest publishes first and the Statement file second, each by rename. The write command runs last, with the staged bytes on stdin, its trailing newline included, and the subject commit's full hash appended as its last argument, the store's natural key, which the command could not otherwise learn without parsing the Statement. A failed rename, or a write command that fails to spawn or exits non-zero, exits 3 and names each destination already published, so a reader knows which writes exist. The command's stderr passes through and its stdout is discarded; on success the run prints `run-validate: Statement stored by EVIDENCE_KIT_STATEMENT_WRITE_CMD`. The store is last because it is the one write that leaves the tree, which the claim cannot roll back. The staged file joins the claim's destructor, as the batch file does.
- **A run that exits 1 still writes and stores its Statement**, a `new-failures` run and one whose control witnessed no red alike. It attests what happened, and its verdicts are inside it: the exit 1 is the run's verdict, never a write failure.

**Storing Statements in git notes.** A consumer keeping Statements out of its tree binds the two command knobs to a notes ref, with the ref name its own choice, one argv element per indexed line:

```
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = git
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = notes
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = --ref=gate-run
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = add
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = -f
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = -F
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = -
EVIDENCE_KIT_STATEMENT_CMD[] = git
EVIDENCE_KIT_STATEMENT_CMD[] = notes
EVIDENCE_KIT_STATEMENT_CMD[] = --ref=gate-run
EVIDENCE_KIT_STATEMENT_CMD[] = show
EVIDENCE_KIT_STATEMENT_CMD[] = HEAD
```

The write stores stdin as the note on the appended subject. `-f` replaces an earlier run's note, so the latest run at a commit is the one stored, as with the file. The note lives in the repository's object store, so it leaves the worktree clean and never enters the commit it attests. The read prints `HEAD`'s note, so `--verify-gate-run` with no operand judges the checked-out commit. A Statement of another commit is read by `git notes --ref=gate-run show <commit> | checkwright-gates --verify-gate-run -`.

The pair is a documented value and not an `--emit` arm. Each half is one `git` invocation whose argv the command knob already carries, and git is the floor, so an arm would re-implement `git notes` in the crate for no gain in reach. It is the shipped working member gate-sdk/SPEC.md §The knob file asks of a selecting knob. The smoke runs it, so it cannot drift from the arm it feeds. Both knobs stay empty by default, since a notes ref is a store an adopter opts into and never one a fresh install creates.

**Honest limits.** A notes ref is neither pushed nor fetched by default. A store meant to outlive the clone is pushed with `git push <remote> refs/notes/gate-run`, and a verifier's clone fetches it with `git fetch <remote> refs/notes/gate-run:refs/notes/gate-run`. The write makes a notes commit, so it needs a committer identity, and with none the store fails at exit 3 after the manifest publishes. A commit with no note makes the read exit 1, which the verify arm reports as no Statement read, at exit 3. Each run adds a commit to the notes ref, so the ref's history grows by one per run.

**`sha256sum` is outside the spawn set, and `ps` is outside it on unix.** The per-suite log's digest is computed in-crate (`native/src/sha256.rs`). Its hex encoding is byte-compatible with `sha256sum`'s first field, so a manifest line written from either digest source reads the same. `ps` stays only on a non-unix build, reached through the pid predicate's fallback leg. §The producer-liveness lock rules that leg the content of the rule rather than incidental spelling (gate-sdk/SPEC.md §The port-candidate criteria, criterion 7).

**The claim's placement is asserted, not left to the implementer.** It sits after the preflight guards and the scratch directory's creation, since a run that refuses to start must not claim. It sits before the batch file is created, so no evidence work happens outside the lock's cover.

**Release is a destructor**, `impl Drop`, conditional on the record still being ours (§The producer-liveness lock owns both properties and their grounds). A tail-line release would leak the lock on every failure path, because the arm returns from many guard and fail-closed sites besides its terminal one. That population matters most, since a crashed run is when a stale lock appears. The property is reclaim on every exit path, the one `--enter-stage`'s `impl Drop for Scratch` (`native/src/emit/enter_stage.rs`) carries for its temp files. The **batch file joins that same destructor**, so a run that dies between the last suite and the fold leaves no batch behind.

**The front-end resolves the tree, so a caller in a scratch directory owes two things.** `bin/run-gates.sh` changes to the git toplevel and refuses outside a repository, and it resolves the binary through `GATE_SDK_NATIVE_BIN`, whose default is repo-relative. A harness driving this arm against a scratch tree therefore makes that tree its own toplevel (`git init`) and crosses an **absolute** `GATE_SDK_NATIVE_BIN`. A tree that is merely a subdirectory of a repository resolves every relative knob against the *enclosing* tree while still exiting 0, the failure those two steps prevent. `gate-tests/producer-lock.test.sh`, `gate-tests/pre-hook.test.sh` and `smoke/install.sh` are the in-tree harnesses that do it.

**It refuses to start while a live lock is held**, and the refusal is the atomic claim's failure branch rather than a second mechanism: a claim that succeeds found no holder. On a failed claim it reads the existing lock, and each refusal below takes the guards' exit 2, save the two the tool cannot read past, which take 3:

- A **live** PID refuses immediately, naming the blocking run key, with no reclaim attempted.
- A **dead** PID, or a lock that has vanished since the claim failed, is reclaimed by removing the lock and retrying **exactly once**. A second failure refuses rather than loops, which resolves the two-contender stale case without an unbounded retry: both contenders may remove and relink, exactly one `ln` succeeds, and the loser's re-read finds a live PID.
- A lock that does not parse refuses outright, at 3.
- On a non-unix build where `ps` is absent the lock cannot be classified, and that refuses too, at 3. A holder that cannot be read as free must not be reclaimed, which is the readers' own disposition applied to the writer.

The writer checks the lock because the entry-side reader cannot see a producer that never enters a stage. A session can run this tool without entering one, so an entry-side red alone would leave two producers able to race the manifest with every stage entry green. A lock the producer itself does not check is not a mutex.

### Test controls

A fixture pair proves that a gate can fail (gate-sdk/SPEC.md §Fixture-pair discipline), and nothing else proves the same of a test a validate suite records, so a recorded run of a test that cannot fail still supports a done claim. A **test control** closes that: the consumer names a test and the environment that re-introduces the defect the test exists to catch, the spine re-runs the suite under that environment, and the manifest records whether the test went red. `check-test-control` then holds that each newly baselined test carries a control and each control was witnessed red before close. The feature is off unless a consumer declares a control.

**The declaration.** `EVIDENCE_KIT_CONTROLS` names the controls in order, and each name's `EVIDENCE_KIT_CONTROL_<name>` value is `<suite> <scenario> <VAR>=<value> [<VAR>=<value> …]` (§Layout and configuration). `<suite>` is a member of `EVIDENCE_KIT_SUITES` and `<scenario>` a scenario that suite's effective parser emits. Each assignment names an environment variable as a shell identifier, with a value carrying no whitespace, the word-split rule §The evidence adapters states for every spawned value.

- **What a control means.** The assignments switch on the defect the scenario exists to catch, and the scenario must fail under them. The kit gives the assignments no meaning: the consumer's code or its test harness reads the variable, so a control is stated in environment variables and test names and in no consumer's vocabulary.
- **A malformed declaration refuses.** One parser in `native/src/evidence.rs` serves the spine and `check-test-control` (A). A name with no declaration, a value naming a suite outside `EVIDENCE_KIT_SUITES`, one carrying no assignment, and an assignment that is not `<identifier>=<value>` each refuse `--run-validate` at the guards' exit 2 before the claim, so no suite runs and nothing is written. A control named `SINCE` refuses by name, since its declaration would be the since-commit row (§Layout and configuration's family rule).

**The control run.** The spine runs a suite's controls straight after the suite, in `EVIDENCE_KIT_CONTROLS` order. Each is a spawn of the suite's resolved argv with the control's assignments added to the inherited environment, each overriding a same-named variable. The pre-hook does not re-run, because a control runs on the tree its suite just ran on. Its log is captured under the tmp dir as `validate-<suite>.control-<name>.log`, beside the suite's `validate-<suite>.log`, and the suite's effective parser maps it to `validate-<suite>.control-<name>.parsed`. A family suffix carries no `.`, so neither name can collide with a suite's. The produced-no-result guard holds for a control as for its suite.

**The witness is the scenario's observed status**, the last observation winning: `fail` is `red`, `pass` is `green`, and an `ignore` or an unobserved scenario is `absent`. The control line (§Evidence manifest) records it after the suite's line, with the **assignments digest**: the SHA-256 of the declaration's assignments in declared order, each `<VAR>=<value>` newline-terminated, one function in `native/src/evidence.rs` serving the spine and `check-test-control` (C). Whitespace between assignments never reaches it, and any edit to an assignment, its order included, changes it.

**A control that witnesses no red fails the run** at exit 1, and the verdict output names each such control with its witness. The suite's own `verdict=` is unchanged, since that is the baseline diff's answer. The lines are written either way, so the manifest shows the failed control, and the Statement publishes as it does for any run that exits 1.

**Cost.** A control re-runs its suite's whole command. A consumer controlling a test in a slow suite declares a narrower suite for it, which is roster configuration and needs no new mechanism.

**The predicate carries no control.** The predicate at this major (§The gate-run predicate) has no control field, so a Statement attests the suite runs alone. A control field is a minor addition when a verifier asks for one.

**Honest limits.** The kit witnesses that the scenario fails under the assignments, never that the assignments re-introduce *the* defect the scenario names: a control whose flag breaks the build reds the scenario too. A consumer reading a control's variable in shipped code carries that switch into its product, and keeping it in test-only code is the consumer's choice.

**Surviving mutants.** A control proves a test the consumer named can fail. A changed line no test can fail on is found by mutating it: a mutant that every suite still passes is a **survivor**, a missing control. `EVIDENCE_KIT_MUTATION_CMD` names the consumer's mutation command; empty, the default, runs none and arms no assertion below.

- **The spawn.** After the last suite and its controls, `--run-validate` spawns the command once from the toplevel, with the **since commit** appended as its last argument. The since commit is the iteration start, else `EVIDENCE_KIT_CONTROL_SINCE`, the revision §check-test-control (B) reads, each as the subject tree resolves it, since the command measures that tree. The run is bounded by `EVIDENCE_KIT_MUTATION_TIMEOUT` seconds and, on expiry, killed with every process it started. It runs in a process group of its own, which a terminal interrupt does not reach, so an interrupt to `--run-validate` kills the group the same way before the run ends by that signal. The bound is the one place a hang becomes a record, since the fold follows the spawn and a caller leaves the spine unbounded (§Evidence manifest). Its stderr goes to `validate-mutation.err` beside the log and is never parsed, so only stdout is the survivor capture.
- **A command knob.** Its argv is one element per indexed line, spawned directly with no shell, as `EVIDENCE_KIT_STATEMENT_WRITE_CMD` is (§Layout and configuration), never a word-split scalar. The command scopes its mutants to the lines changed since the since commit, which keeps the kit out of any language's diff mapping.
- **The refusals.** With the knob set and no since commit, the run refuses at the guards' exit 2 before the claim, naming `EVIDENCE_KIT_CONTROL_SINCE`. A non-empty `EVIDENCE_KIT_CONTROL_SINCE` that resolves to no commit refuses the same way naming the revision, as §check-test-control's fail-closed read does.
- **Reuse never skips it.** The spawn runs whether or not every suite was reused (§bin/run-validate.sh, *A suite may be reused instead of run*), and the mutation line folds even where no suite line does. Its stdout is captured under the tmp dir as `validate-mutation.log`.
- **The line grammar.** A blank line is skipped. Every other line is one survivor, `<path>:<line>: <text>`, split at the first `:` followed by decimal digits and `: `: `<path>` a tree-relative path, `<line>` its line, `<text>` the mutant's description. No survivor line is **clean**.
- **The outcome** is `clean`, `survivors` or `failed`. A command that exits non-zero, cannot be spawned, outlives its bound, or leaves a capture that cannot be read is `failed`, and so is one that prints a line the grammar does not parse. Its verdict output names the cause: the exit status, the spawn error, the bound, the read error, or the first unparsed line and its number. A `failed` run records no survivor count, since a tool that broke midway reported a partial set.
- **The verdict.** Each survivor prints as `missing control: <path>:<line>: <text>`. `survivors` or `failed` fails the run at exit 1, as a control that witnesses no red does, save a command that cannot be spawned, which is exit 3. The mutation line is written in every case. The suites' own `verdict=` is unchanged.

**The mutants' honest limits.** An equivalent mutant, one no test can tell from the original, prints as a survivor; the consumer filters it in its own tool's configuration, which the kit never reads. Whether the command scoped itself to the since commit is the command's to honour.

### bin/diff-baseline.sh

The situational runtime diff, not a precommit gate: it takes captured logs as arguments, parses each, and diffs against the baseline slice per-scenario.

- A baseline `pass` scenario red-or-absent is a new failure.
- A baseline `fail` or `ignore` scenario running green is an unpromoted recovery.
- An observed `fail` with no baseline row at all is a new failure (§Baseline manifest's fail-closed rule, which keys on `fail` alone).

The split is per-scenario, so a regression and a recovery cannot net to zero. The shared diff returns non-zero the moment a new failure fires, which is also how `--run-validate` derives its verdict.

**The skip channel.** The tool reads the skip side-channel (`EVIDENCE_KIT_SKIP_FILE`, truncated per run) and demotes a self-skipped scenario from pass before the pass/fail branch, so a self-skip cannot masquerade as a pass. The kit ships no producer for the skip file: a *consumer harness* that self-skips a scenario writes it (§Layout and configuration). A skip record is a `<suite> <scenario>` line. A final line is read with or without its newline, in the skip file and in a parser's output alike.

**Each argument group is `<suite> <logfile> [<status>]`, and the status is optional only where the parser can do without it.** A log-parsing suite derives its scenarios from the log, so the pair form is complete for it. An `exit-code` suite's verdict *is* the status and appears nowhere in the log, so a group naming one without a status is **refused at exit 2** rather than run. Assuming success there would report pass for every log the tool is ever handed, clearing reds it structurally cannot observe. That is the fail-closed reading of §Baseline manifest's rule applied to the tool's own input.

The optional third token is unambiguous rather than heuristic: a suite name suffixes `EVIDENCE_KIT_RUN_<suite>`, so it is a shell identifier and can never be all digits, and a status can never be anything else. `--run-validate` does not go through this path: it holds each suite's status at the point it ran it, and passes it to the parser dispatch itself.

**It is the arm-table member `--diff-baseline`**, reached through `bash gate-sdk/bin/run-gates.sh --diff-baseline` and dispatched to `native/src/emit/diff_baseline.rs`. The heading keeps the tool's file name because the compiled diff's own directive and sibling sections cite it. The kit ships no `bin/` directory.

**It is an `Arm::Run` although it prints a report.** What excludes `--emit-` is the **exit contract**, not the document test. The emitting family collapses to `{0, 2, 3}`. Here 1 is the verdict, *NEW failures against the baseline*. Exit 2 is the refusal: a bad argument shape, a log that does not exist, or an `exit-code` suite named without its status. Exit 3 is the tool's own: a log or parser that cannot be read or run, or a scratch write that fails. Collapsed, a real regression would be indistinguishable from *the tool was called wrong*, on a tool whose one functional caller is a CI leg that reads nothing but the status.

**The declared knob roster is five names:** `EVIDENCE_KIT_BASELINE_FILE`, `EVIDENCE_KIT_SKIP_FILE`, `EVIDENCE_KIT_TMP_DIR`, `EVIDENCE_KIT_PARSER` and the `EVIDENCE_KIT_PARSER_*` family, all declared on the same forced-family test its sibling states. **It declares no suite roster and needs none**: its suites arrive on argv, one group at a time, which is what distinguishes it from the spine.

**The argv-shape half of gate-sdk/SPEC.md §The bin/-tool contract binds here**, in three behaviours:

- a positional beginning with `-` that is not a recognized option is refused, usage on stderr, exit 2;
- `--` is the escape that admits one as free text;
- the `-h`/`--help` arm is the front-end's, where the class keeps usage.

The ground is the exit 0 §Baseline manifest's rule gives an observed set with no baseline rows and no observed `fail`. A check of arity alone absorbs a first argument of `--help` as a *suite name* and proceeds against whatever the second argument is. The tool then prints `diff-baseline: clean`, and the CI leg that reads its status goes green.

**Two orderings interact, and the naive one breaks the disambiguation.** The shape refusal is applied to a positional **before** the group parser consumes it, so `-x` in a suite slot is refused rather than resolved as a parser name. The all-digit test stays **inside** the group, because a status is not free text and a leading `-` cannot appear in it. The other order would refuse a negative-looking token where a well-formed group was meant.

### verify-gate-run

**`--verify-gate-run [--json] [<file> | -]`** judges one Statement against this tree and its commit, dispatched to `native/src/emit/verify_gate_run.rs`. It reads one Statement, or one DSSE envelope whose `payloadType` is `application/vnd.in-toto+json` and whose base64 `payload` is a Statement, from the file or from stdin for `-`. Given no positional, it reads the stdout of the command `EVIDENCE_KIT_STATEMENT_CMD` names, so a Statement stored outside the tree is fetched by a command the consumer owns. With no positional and an empty knob it refuses at exit 2, naming both. A second positional, or one beginning `--` other than `--json`, is refused at exit 2. A Statement that cannot be read, a command that fails to start or exits non-zero, and a `git` read that fails are exit 3 (gate-sdk/SPEC.md §Output contract). It checks, in order:

1. **Shape.** `_type`, `predicateType`, a `contract` major this binary knows, one `gitCommit` subject, and every predicate field typed as §The gate-run predicate states, the provenance block to gate-sdk/SPEC.md §run-gates' table. A suite named twice or an empty `suites` is no Statement of a run. A failure is an `input` error at exit 3: the input is not a Statement this reader can judge.
2. **The subject.** The `gitCommit` names a commit in this repository, and it is `HEAD` or an ancestor of it (`git merge-base --is-ancestor`). `provenance.commit` equals it, and `provenance.treeId`, where present, is that commit's tree, since a block naming another tree did not judge its subject's content.
3. **Each suite's binding.** `binding.sha256` recomputes from the suite's own fields and the subject.
4. **Each suite's command.** `command.sha256` equals the digest of the suite as this tree resolves it. A suite this tree does not configure is a contradiction.
5. **Each suite's tree.** `tree` is `clean`.
6. **The consumer's requirements.** Each word in `EVIDENCE_KIT_VERIFY_REQUIRE` adds a check: `head`, that the subject is `HEAD` itself, and `verdict`, that every suite's `verdict` is `clean`. Empty, the default, adds none.

Exit 0 means every check held. Exit 1 means a contradiction, with one line per finding naming the suite and the field, or the requirement it failed. Exit 2 means the request was refused: an argument vector, an empty `EVIDENCE_KIT_STATEMENT_CMD` with no positional, a malformed `EVIDENCE_KIT_VERIFY_REQUIRE`, or a `HEAD` naming no commit, which the caller fixes by committing, as a run outside a repository is refused. Exit 3 means the Statement could not be read or judged. A Statement that passes check 1 and fails a later check is exit 1.

The verdict line names the subject, the suite count, and how many commits `HEAD` is ahead of the subject (`ahead=-` where the subject is no ancestor). A reader wanting a merge predicate selects `head verdict` instead of parsing it. A requirement's finding names the knob: `head` reds a subject `<n>` commit(s) behind `HEAD`, and a subject that is no ancestor carries check 2's finding alone; `verdict` reds each suite whose verdict is not `clean`. **A DSSE signature is never checked:** the line says `signature not checked`, because a signature is checked by the signer's verifier against the signer's identity policy, which this kit does not hold (§The gate-run predicate). The arm writes nothing.

**`--json` replaces the verdict line with one JSON document**, for a caller that gates on the result. The checks and the exit statuses are unchanged. On exit 0 or 1 the arm prints one object on stdout, its keys sorted and no insignificant whitespace, ending in a newline:

| Key | Value |
| --- | --- |
| `contract` | the document's version, `1.1.0` |
| `verdict` | `clean` on exit 0, `contradiction` on exit 1 |
| `subject` | the Statement's `gitCommit` |
| `ahead` | the number of commits `HEAD` is ahead of the subject, an integer; absent where the subject is no ancestor of `HEAD` |
| `suites` | one object per suite, in the Statement's order: `name`, `tree` and `verdict`, copied from the suite |
| `findings` | one string per finding, in the order the text form prints them; empty on exit 0 |

The document's shape and meanings are the contract: its keys, their types, the value sets of `verdict`, and the order of `suites` and `findings`. A finding's text is not, and changes freely, as a SARIF message's does. The version follows the verdict contract's rule (gate-sdk/SPEC.md §run-gates, *The verdict contract's version*): a removed or renamed key, a changed meaning or a narrowed value set is a major, an added key or value a minor. A reader refuses a major it does not know and ignores a key it does not know. On exit 2 or 3 the arm prints the error document (gate-sdk/SPEC.md §The non-gate arm). The document has no signature key, because its value would be constant: this arm never checks a signature, as above.

`ahead` is absent rather than `-` or `null` because an integer key that is sometimes a string forces every reader to branch on type, and absence is the provenance block's convention for a key that does not apply. The suites are copied rather than judged, since the judgment on them is already in `findings` and `verdict`. The findings stay strings because the caller reads the verdict and the suite fields, never a finding's structure, and a finding object would mint keys no reader reads (gate-sdk/SPEC.md §The non-gate arm).

**The goldens** are `docs/contracts/verify-gate-run/v1/clean.json`, a two-suite Statement judged clean at `ahead` 0, and `contradiction.json`, a subject that is no ancestor, with a suite whose `tree` is `modified`, and `error.json`, an unreadable Statement file at exit 3. They are published at `/contracts/verify-gate-run/v1/`. A unit test in the arm's module byte-compares each against the renderer's output on a fixed judgment or a fixed fault, so they are fixtures a test holds, never a regenerated projection.

**Any producer may write the Statement.** The arm judges its fields and never asks who wrote it, so a Statement from an external orchestrator, from CI or from another host verifies on the same terms as this tree's own.

**It is an `Arm::Run`** because a contradiction (exit 1) and an unreadable Statement (exit 3) are different answers, which the `--emit-` mapping would merge (gate-sdk/SPEC.md §The non-gate arm). It is a network spawner, since `EVIDENCE_KIT_STATEMENT_CMD` may fetch, and spawns `git` for the subject's lookup, ancestry and distance. **The declared knob roster** is `EVIDENCE_KIT_STATEMENT_CMD`, `EVIDENCE_KIT_SUITES`, `EVIDENCE_KIT_RUN_*`, `EVIDENCE_KIT_PARSER` and `EVIDENCE_KIT_PARSER_*`, those four for the command digest the command check resolves, and `EVIDENCE_KIT_VERIFY_REQUIRE` for check 6.

### import-gate-run

**`--import-gate-run [<file> | -]`** takes the verify arm's input forms and runs checks 1 to 5, dispatched to `native/src/emit/import_gate_run.rs`. It refuses `--json` as an operand, since no caller reads its result (gate-sdk/SPEC.md §The non-gate arm). Check 6 stays the verify arm's: an import records an older or failing run as history, and §check-evidence-manifest's close-entry green block already judges each line it records. When every check holds it records each suite as a manifest line with `origin=imported`, under this tree's current run key, with the Statement's counts, verdict, date, log digest, commit, tree and command digest. It writes the manifest as the spine does: it claims the producer-liveness lock (§The producer-liveness lock), takes §Evidence manifest's header guard and v1-to-v2 rewrite, folds by the spine's supersede rule and publishes by rename, so an import and a validate run can never race. The supersede drops each recorded suite's control lines (§Evidence manifest).

Exit 0 means recorded. Exit 1 means a verify contradiction, with nothing written. Exit 2 means the request was refused: an argument vector, imports off, a run with no key, a held lock, a knob malformed or unset. Exit 3 means the tool's own: a Statement that cannot be read or judged, a manifest or lock that cannot be read, a failed write, as §bin/run-validate.sh and §verify-gate-run split them.

**Off unless the consumer selects it.** `EVIDENCE_KIT_IMPORTED_RUNS` takes `refuse`, the default, or `accept`. Under `refuse` the arm exits 2 before reading, naming the knob. An imported line counts toward §check-evidence-manifest's close-entry green block like a local one, so a consumer that never selects `accept` never has one, which is why the selection sits on the import and not on the gate.

**Honest limit.** An imported line is as good as the Statement it came from. Unsigned, it proves that its command, commit and counts agree with each other and with this tree's configuration, never that the run happened. A consumer accepting imports verifies the signature with its signer's tooling before it imports, and the line's `origin=imported` keeps the import visible to every later reader.

**It is an `Arm::Run`** because 1 nothing recorded on a contradiction, 2 a refusal and 3 a tool error are different answers (gate-sdk/SPEC.md §The non-gate arm), and a network spawner on the verify arm's ground. Its declared knob roster is the verify arm's input and command-digest rows, without `EVIDENCE_KIT_VERIFY_REQUIRE`, with `EVIDENCE_KIT_IMPORTED_RUNS` and the spine's manifest, queue, tmp-dir, lock and run-id rows.

### The baseline-claims arm

`--emit baseline-claims` prints each baseline row as a `measured:` oracle line, `baseline-<suite>--<scenario>`⇥`<status>`, in the file's order. Each part is lowercased with every character outside `[a-z0-9]` turned to a hyphen, so the key is slug-shaped. A consumer whose governed prose quotes a row names the arm in `CANON_KIT_MEASURED_CLAIMS_CMD`, or appends its output to its own emitter, and binds each quoting sentence with `<!-- measured: <key>=<status> -->`. canon-kit's `check-measured-claim` then reds the sentence the day the row moves (canon-kit/SPEC.md §check-measured-claim), and a claim class under `check-unmarked-claim` makes the marker owed rather than voluntary.

**A sentence recording a *retired* row cannot carry a marker**, since the oracle contradicts it or emits no such key. It takes that gate's `unmarked-claim-exempt:` valve naming the retired row. A tense predicate is refused, because tense is not decidable. Two rows mapping to one key, an unreadable file or a row short of three fields exit 3, the collision naming both rows.

**The arm reads the baseline alone and declares no canon-kit knob**, so naming it in a canon-kit command knob cannot recurse (canon-kit/SPEC.md §The shared spec adapters). A new canon-kit gate reading this kit's file was refused: it would be a second mechanism for the class `check-measured-claim` and `check-unmarked-claim` already hold, and a canon-kit member reading another kit's knob.

### The test-scope plan

**`--emit test-scope-plan [--base <ref>] [--head <rev>] [--root <dir>] [--map <file>] [--reach <file>] (<metadata> | -)`** is an `Arm::Emit` member (gate-sdk/SPEC.md §The non-gate arm), dispatched to `native/src/emit/test_scope_plan.rs`. It orders a Rust workspace's tests for a branch: first the packages the branch touches, or the test targets of one a caller states the change reaches, and the packages depending on them, then the full suite. It reads the output of `cargo metadata --format-version 1 --no-deps`, from the file `<metadata>` or from stdin for `-`. The caller runs that command at plan time against the head checkout, under its own pinning flags (`--locked --offline`, say). The arm runs no cargo, since the toolchain, the lockfile and the network are the caller's to pin.

**The document is read strictly.** Each rule below that the document breaks is an `input` error at exit 3 naming the rule, never a plan that scopes everything:

- It is one JSON object whose `version` is `1`, with a `workspace_root` string, a `workspace_members` array of strings and a `packages` array. A field the arm does not name is ignored.
- `workspace_members` is non-empty, and each member is the `id` of exactly one package.
- Every package is a member, and no two members share a `name`. A document made without `--no-deps` is therefore refused, never read as a larger workspace.
- Each member's `manifest_path` names a `Cargo.toml` inside `workspace_root`. Its **directory** is the manifest's parent relative to `workspace_root`, with `\` read as `/`, and is the empty path for a package at the root itself.
- Each member's directory, placed under `--root`, holds a `Cargo.toml` in the head commit's tree. A document whose member layout the head tree does not hold is therefore refused, never mapped by accident.
- Each entry of a package's `dependencies` is an object with a `name` string, a `kind` of `null`, `"dev"` or `"build"`, and, where present, a `path` string. A `path` equal to a member's directory under `workspace_root` is an **internal edge** of that kind. Any other path, or none, is external and read no further.

This reader and the owner rule of class 2 below are shared with gate-sdk/SPEC.md §The since-base corpus' `--emit stale-literals --metadata`, which checks each member's `Cargo.toml` in the working tree instead of the head commit and asks for none of the `targets` the reach document needs.

`--root <dir>` places `workspace_root` in the repository, relative to its top; the default is `.`. An absolute root, or one holding `..`, refuses at exit 2, as does a second positional, an unknown flag or a second `--map` or `--reach`. `--base` and `--head` are gate-sdk/SPEC.md §The since-base corpus's. The head defaults to `HEAD`, and the corpus is always read in its head-commit mode, so the arm reads no working tree. The arm declares `GATE_SDK_BASE_REF`.

- **Why a fed document and not the manifests.** How a workspace resolves (globbed members, exclusions, inherited fields, renamed dependencies) is cargo's own rule, and a second reader of it would drift from the toolchain the caller pins. The document is that toolchain's answer.
- **Why `--no-deps`.** It needs no registry and no lockfile resolution, so it runs offline in the caller's image. The workspace's internal edges are all the plan reads, and a path dependency on a member is one.

**The changed paths** are the corpus's, which lists a rename as a delete and an add, so both spellings count, and a path deleted from a member the head still has counts toward it. Each path falls in the first class below that holds it:

1. A **trigger**, a path that can change how every member builds. Its reason is `lock` for `<root>/Cargo.lock`, `workspace-manifest` for `<root>/Cargo.toml`, and `toolchain` for a file named `rust-toolchain` or `rust-toolchain.toml`, or any file under a `.cargo/` directory, held directly in `<root>` or in a directory above it up to the repository's top, `<root>` being `--root`. Cargo and rustup read those files from the directory they run in and every directory above it.
2. A path under a member's directory. It maps to the member whose directory is its deepest prefix at a path-component boundary, so a path under two nested members belongs to the inner one alone. A member that only the merge base holds is no member here: its files map to none, and the manifests of its dependents that the same diff changes map to their own members.
3. Any other path under `--root`, which maps to none and has the reason `no-member`.

A path outside `--root`, bar the toolchain files of class 1 and a mapped path (below), is not read. A trigger and a `no-member` path scope no unit; the plan records each in `unscoped`. The changed packages are the members class 2 names and those the map names.

**Where any trigger is among the changed paths the scoped stage is omitted**, and the plan records which triggers. The full stage always runs, so scoping every member in a trigger's place would only run the suite twice.

**The path map** is the caller's statement that a member's tests read a path its own directory does not hold: a fixture under no member, or a file a member includes from beyond its directory. It is off unless `--map <file>` names one. The map is one JSON object, each key a path relative to the repository's top and each value an array of member names. A key names the path it spells and every path under it at a component boundary, as a member's directory does. Each rule the map breaks is an `input` error at exit 3 naming the rule:

- the map cannot be read, or is not one JSON object;
- a key is empty or absolute, ends in `/`, or holds a `.` or `..` component;
- a value is not a non-empty array of distinct strings;
- a name is no member's `name` in the fed document.

**A mapped path** is a changed path some key names, wherever it lies, outside `--root` among them. Its class above stands, so a trigger stays a trigger, and every member its keys name is a changed package beside any member its directory names. A mapped path is never `no-member`, and one outside `--root` is read where an unmapped one is not. A member the map alone names is a `changed` unit, so a `changed` unit's `path` is the first changed path under the member or mapped to it.

- **Why an operand and not a knob.** The map moves what the plan scopes. As an operand it sits in the argument vector the caller logs, with `inputs.map` binding the plan to its bytes, where a knob would scope from an environment no reader of the plan sees.
- **Why every mapped path is listed.** A reader holding a plan to its change sees which paths the caller's statement moved into scope, and which members it moved them to, without the map in hand.
- **Honest limit.** The map is believed. A key naming a path no listed member's tests read runs those tests for nothing, and a reader the map leaves out stays the limit below.

**The reach document** is the caller's statement of which paths each test target of a member reads. It is off unless `--reach <file>` names one. It is one JSON object, each key a member's name and each value an object. That object's keys are the member's **test targets**, each spelled `<kind>/<target>`, and its values are arrays of paths relative to the repository's top. A path names the path it spells and every path under it at a component boundary, as a map's key does.

A member's test targets are read from the metadata document's `targets`: each one whose `test` is true, its kind spelled as §The test shards' list spells it, and `doc/<library target>` where the library target's `doctest` is true. A library's unit tests are the one target `lib/<name>`.

Under `--reach` the metadata document is held to one more rule: each member has a `targets` array of objects, each with a `name` string, a non-empty `kind` array of strings, `test` and `doctest` booleans and a `src_path` string. A target whose `test` is true has a kind that list spells, so no test target is left out of the plan unsaid.

Each of these in the reach document is refused as an `input` error at exit 3, its rule named:

- it cannot be read, or is not one JSON object;
- a key is no member's `name` in the fed document;
- a member's value is not a non-empty object;
- a target key is not one of that member's test targets;
- a target's value is not a non-empty array of distinct strings;
- a path breaks a rule the path map holds its keys to;
- a path does not belong to the member, so no change could select by it: the owner rule of class 2 gives what lies under it to no member or to another. The member's own directory belongs to it;
- a target's paths leave its own source file unnamed, its `src_path`, where that file belongs to the member. A change to that file would pass the target by.

**A changed unit is refined** where the reach document names its member and none of the fallbacks below holds. Its selection is every target one of whose paths names a changed path of the member, and every test target of the member the document does not list. The unit then carries `targets`. A selection that is every test target is the whole package, and the unit carries none.

**A unit stays at the package** where any of these holds:

- it is a `dependent` unit, or its member is a changed one that would be a dependent of another changed package were it unchanged itself;
- the reach document does not name its member;
- a changed path of the member is named by no entry of it;
- a changed path is the member's `Cargo.toml` or its build script, the `src_path` of its `custom-build` target;
- a mapped path names the member.

A plan under a reach document carries `inputs.reach`, and there a unit with no `targets` states that its whole package is owed.

- **Why the caller states it.** What a target reads follows module, macro and include rules that are the language's. A kit that read them in part would leave out a test it could not see, and the plan would not say so.
- **Why an unlisted target runs.** A test file added since the document was written is in the metadata and not in the document. Running it costs time, and skipping it would hide it.
- **Why the document may name only targets the package's own run holds.** `cargo test -p <name>` runs the targets whose `test` is true. A refined unit is a subset of that run and never adds to it.
- **Why a path deleted or renamed away falls back.** The corpus lists it by its old spelling, which a document written at the head does not name. A document that still names it, or names its directory, selects its readers.
- **Honest limit.** The reach document is believed past each target's own source file. An entry that leaves out a path its target reads leaves that target unselected when another entry names the path. The full stage covers it.
- **Honest limit.** A target may read a changed file its member does not hold: one under another member, under none, or outside `--root`. No entry can name such a path, so a member refined by another of its changed paths leaves that reader out, where the package's run would have held it by chance. A path map naming the member keeps it whole, and the full stage covers it.
- **Honest limit.** A refined unit builds only its targets. An example or a benchmark the change broke, which the package's run would have built, is found by the full stage.
- **Honest limit.** Cargo skips a target whose `required-features` are off in a package's run and refuses it where it is named. The refusal is cargo's, at the caller's dispatch, and the caller passes the features or leaves the member out of the document.

**The dependents.** A member is a dependent when it reaches a changed package by following internal edges in reverse. Every edge of every kind is read, target-specific ones among them. A normal or build edge carries the reach on, since the depending member's library compiles against the dependency. A dev edge ends the reach: the depending member's tests build the dependency, but nothing depending on that member does. So a dev edge counts only as the last hop of a reach, never an earlier one.

**The order.** The changed packages come first, by name. The dependents follow, by their fewest hops to a changed package and then by name. No package is listed twice.

- **Honest limit.** A file a member reads from outside its own directory (an `include_str!` target, a build script's input) maps to whichever member's directory holds it, or to none, and the plan cannot tell the member that reads it. The full stage covers it, and a caller that knows the reader states it in a path map.
- **Honest limit.** A workspace root that is also a package reads an edit to its own manifest as a `workspace-manifest` change, and omits the scoped stage, since the arm reads no TOML to tell the package's tables from the workspace's.
- **Honest limit.** A change the plan records as unscoped, and an unmapped path outside `--root`, scope nothing, and the full stage covers each.
- **Honest limit.** The arm holds the document to the head tree's layout alone, never to the checkout it was made in. A stale or foreign document whose members sit where the head's do is read as fed, though its package names or internal edges differ, and a plan read from it can omit dependents. The caller makes the document at the head checkout and holds the plan to it through `inputs.metadata`.
- **Honest limit.** A unit is named `-p <name>`. Cargo refuses that name as ambiguous where a package outside the workspace, somewhere in the build graph, shares it, and a document read with `--no-deps` cannot see such a package. The refusal is cargo's, at the caller's dispatch.

**The plan** is one object on stdout, keys sorted and no insignificant whitespace, at contract `1.0.0` under gate-sdk/SPEC.md §run-gates' verdict-contract rule, or the higher minor its added keys give it (below):

| key | value |
|---|---|
| `contract` | the document's version |
| `inputs` | `base`, the merge base the corpus was read from; `head`, the head commit (both full hex object names); and `metadata`, the SHA-256 in lowercase hex of the document's bytes as read |
| `stages` | exactly two, in order: the scoped stage and `{"kind":"full"}`. The scoped stage is `{"kind":"scoped","omitted":[…],"units":[…]}` and always carries both arrays: `units` empty where a trigger omits the stage, `omitted` empty where none does, never both non-empty |
| `unscoped` | one `{"path":…,"reason":…}` per changed path the classes above leave unscoped, in path byte order. `reason` is `lock`, `no-member`, `toolchain` or `workspace-manifest`. It is empty when every changed path under `--root` maps to a member |

`omitted` holds the distinct trigger reasons among `unscoped`'s, sorted: `lock`, `toolchain`, `workspace-manifest`. Where it is non-empty `units` is empty, and the full stage still follows, so the caller's run is the full suite alone, with the omission recorded as its own step. Where nothing maps and no trigger is present, the scoped stage carries both arrays empty.

Each unit is an object with three keys, one companion and, where it is refined, a fifth key:

- `package`, the member's name.
- `args`, `["-p","<name>"]`, the arguments the test tool takes it by.
- `reason`, which is `changed` or `dependent`. A `changed` unit's companion is `path`, the first changed path under the member in byte order. A `dependent` unit's is `of`, the first package by name that is one hop nearer a changed package and that this member has an edge to.
- `targets`, on a refined unit alone: one `{"args":[…],"kind":…,"target":…}` per selected target, non-empty and in strictly ascending byte order of `kind` and `target`, spelled as §The test shards' plan spells a target. `args` on the unit stays the whole package's, so a reader that does not know `targets` runs more and never less.

**The keys a run adds.** Where `--root` names a directory other than the top, the plan carries `inputs.root`, the root as the arm read it, with no `./` and no trailing `/`. Where a map is given, it carries `inputs.map`, the SHA-256 in lowercase hex of the map's bytes as read, and `mapped`, one `{"members":[…],"path":…}` per mapped path in path byte order, `members` every name its keys give, sorted. Where a reach document is given, it carries `inputs.reach`, the SHA-256 in lowercase hex of that document's bytes as read, and each refined unit carries `targets`. A plan with `inputs.reach` is at contract `1.2.0`, and one with `inputs.root` or `inputs.map` and no `inputs.reach` at `1.1.0`. A run at the top without either document carries none and stays at `1.0.0`. Each is byte for byte the plan the arm printed before the later keys existed.

- **Why the root is recorded.** A plan reads no path outside its root. A reader holding the plan to a change it read itself, as the stack merge does (§The test stack), tells the paths the plan never read only by knowing where the root was. At the top every path is read, so there is nothing to record.

**The scoped stage is an ordering and never a substitute, except inside a stack.** A run passes only on its full stage. A caller runs the scoped stage first, to fail early, and records it as its own step; a scoped stage that passes proves nothing about the full one. Inside a stack verification (§The test stack) a head's scoped stage stands in for its full stage, on that section's premises, and only where the plan records no unowned path and no refined unit, unless the merge was told otherwise. The full stage carries no arguments, because the full suite is the caller's command.

**`inputs.base` is the merge base, never the base ref's tip**, because the corpus is read from it. A tip carrying commits the head never had would name content the plan did not read.

The exits are the `Arm::Emit` family's:

- 0: a plan.
- 2: a refusal. That covers a malformed argument vector, a refused `--root`, and a base or head that gate-sdk/SPEC.md §The since-base corpus refuses.
- 3: an `input` fault or a `tool` fault. An `input` fault is a document that cannot be read or parsed, or that breaks a rule above. A `tool` fault is a failed git read, or a changed path that is not UTF-8.

At exit 2 or 3 the arm prints the error document (gate-sdk/SPEC.md §The non-gate arm), the arm being minted for a machine caller alone and so printing it with no `--json` option. An `Arm::Emit` fault reaches stdout through `Fault::with_stdout`, which the front end prints before its diagnostic.

- **Why a unit carries `args`.** The caller dispatches in the test tool's own spelling, and parses nothing out of a name.
- **Why the full stage is in the document.** A plan holding only the scoped units would let a caller read the scope as the run. A plan that always ends on the full stage says the order is all the plan decides.

**The published contract** is `docs/contracts/test-scope-plan/v1/`, served at `/contracts/test-scope-plan/v1/`:

- `schema.json`, a JSON Schema (draft 2020-12) for the plan. `stages` is a two-item `prefixItems` closed by `items: false`, and the scoped stage requires both `units` and `omitted` and holds at most one of them non-empty. `reason` selects its one companion key, and `unscoped`'s `reason` is held to its four values. `base` and `head` are 40 or 64 lowercase hex digits, and `contract` is held to major `1`. `inputs.root`, `inputs.map`, `inputs.reach`, `mapped` and a unit's `targets` are required by none; `mapped` is present exactly where `inputs.map` is, and `targets` only on a `changed` unit and only where `inputs.reach` is. The `description` states the scoped-stage rule above, its stack exception among it.
- Goldens rendered from one fixed workspace document, a nested pair of members among its members, with fixed changed paths for each. All but `root.json`, `mapped.json` and `refined.json` are at `1.0.0`, the plan a run at the top without a map or a reach document writes:
  - `plan.json`, holding a changed unit, a dependent two hops away over normal edges, and a dependent over a dev edge whose own dependents are not listed.
  - `empty.json`, no changed path: the scoped stage is empty and `unscoped` is empty.
  - `outside-only.json`, changed paths under no member alone (a docs file and a CI script): the scoped stage is empty and `unscoped` lists each as `no-member`.
  - `lock-omitted.json`, `Cargo.lock` changed beside a path under a member: the scoped stage is `omitted` with `["lock"]`, and `unscoped` lists the lockfile.
  - `nested.json`, a path under the inner of two nested members: the inner member is the changed unit, and the outer one is listed only where it depends on the inner.
  - `rename.json`, a file moved from one member's directory into another's: both members are changed units, each with its own side's path.
  - `root.json`, the workspace placed under a root below the top, with a changed path outside it: the plan carries `inputs.root` and reads no path outside it.
  - `mapped.json`, the same workspace under `path-map.json`, with a changed path under each key: a fixture directory under no member mapped to two members, and a file outside the root mapped to one. Each mapped path scopes its members and is listed in `mapped`.
  - `refined.json`, a copy of that workspace whose packages carry `targets`, under `reach.json`: one changed unit refined to two targets, one of them unlisted by the document, one changed unit at its package by a path no entry names, and a dependent.
- `path-map.json`, the map `mapped.json` was planned under, and `reach.json`, the reach document `refined.json` was.
- `error.json`, the error document for an unreadable document, at exit 3.
- `malformed/`, plans a strict reader refuses. Each breaks the one rule its name says:
  - `contract-major.json`, at `2.0.0`.
  - `no-full-stage.json`.
  - `full-first.json`.
  - `dependent-without-of.json`.
  - `metadata-digest.json`, whose digest is not 64 hex digits.
  - `omitted-with-units.json`, a scoped stage holding both non-empty.
  - `scoped-key-missing.json`, a scoped stage with no `omitted` key.
  - `unscoped-reason.json`, a reason outside the four.
  - `omitted-unexplained.json`, an `omitted` naming a reason no `unscoped` entry carries.
  - `mapped-without-map.json`, a `mapped` with no `inputs.map`.
  - `targets-without-reach.json`, a unit's `targets` with no `inputs.reach`.
  - `targets-empty.json`, a refined unit that selects nothing.

A unit test in the arm's module byte-compares each golden against the renderer. It also holds the schema's property names and `required` sets equal to the fields the renderer writes, so neither file moves without the other. A sibling test reads the rules the schema states, and the one it cannot state (`omitted` is the sorted distinct trigger reasons of `unscoped`). It checks the goldens and every malformed plan against them: each malformed file breaks exactly its named rule, and the goldens break none. These are fixtures a test holds, never a regenerated projection. A byte change to a golden is judged against the verdict-contract rule and lands with its version.

- **Why malformed plans are published.** A caller that pins `1.x` parses strictly. A strict parser is proved only by what it refuses, and a caller cannot build these refusals from the schema alone without reading it the same way the arm does.

### The test-function plan

The test-scope plan stops at a package, so a changed test that never ran reads as covered by its package's green run. Two arms close that gap: a plan naming the test functions a branch changed and the runner filter selecting them, and a verdict naming every listed test with no result line in the run. What a test function is, and how a diff reveals one, is language knowledge, so it stays behind the consumer's command.

**`--test-function-plan [--base <ref>] [--head <rev>] [--filter libtest|regex]`** is an `Arm::Run` member dispatched to `native/src/emit/test_function_plan.rs`. It takes a bare-flag spelling because it spawns a consumer's command, which may reach the network, so it stays out of the fence-safe set (gate-sdk/SPEC.md §The non-gate arm). `--base` and `--head` are gate-sdk/SPEC.md §The since-base corpus's. The head defaults to `HEAD`, and the corpus is always read in its head-commit mode, as §The test-scope plan's is, so the arm reads no working tree and its plan names the commit it was computed from. Each flag is given at most once, with a non-empty value. The arm declares `GATE_SDK_BASE_REF`.

**The lister.** `EVIDENCE_KIT_TEST_FUNCTIONS_CMD` names the consumer's command. It is spawned from the repository's top with no shell. Two operands are appended: the merge base and the head commit, each a full hex object name. Its stderr passes through to the arm's. Its stdout is one test name per line, and the line terminator, `\n` or `\r\n`, is stripped. A name is spelled exactly as the scenario the consumer's parser prints for that test (§The evidence adapters), so the verdict below compares bytes and never interprets a name. The command reads the diff itself, since what a test function is, and which hunk changed one, is its language's to answer.

**The lister's output is read strictly.** Each rule it breaks is an `input` fault at exit 3 naming the line, never a plan over the rest:

- A line that is empty or holds whitespace is refused, since a scenario is a whitespace-free field.
- Output that is not UTF-8 is refused.
- Output over §The test shards' read cap is refused.

A name given twice is listed once. An empty output is a plan with no names.

**Fail-closed.** Each of these is a `tool` fault at exit 3 with no plan:

- a lister that cannot be spawned;
- a lister that exits non-zero, since a lister that failed partway can list too few names;
- a lister killed by a signal.

An empty knob is a refusal at exit 2 naming the knob. A malformed argument vector, or a `--filter` outside the two forms, `none` among them, is also a refusal at exit 2.

**The filter** is the arguments the consumer's runner selects the names by. The kit ships a set of forms, and the consumer selects one with `--filter`. With no `--filter`, the form is `none`.

- `none`: `args` is empty, and the plan is a list of names alone.
- `libtest`: `args` is `--exact` followed by each name. The caller passes it after the test tool's `--`.
- `regex`: `args` is one pattern, `^(<n1>|<n2>|…)$`. Each name's regex metacharacters `\ . + * ? ( ) | [ ] { } ^ $` are backslash-escaped, so a runner whose name filter is a regular expression matches each name whole.

**A plan with no names selects nothing.** The caller runs nothing at function grain. A `libtest` or `regex` filter over no names would select every test, so its `args` is empty. Empty `names` with empty `args` is the plan's whole statement that the run is skipped.

**The plan** is one object on stdout at contract `1.0.0`, with keys sorted and no insignificant whitespace:

| key | value |
|---|---|
| `contract` | the document's version |
| `inputs` | `base`, the merge base; `head`, the head commit; and `names`, the SHA-256 in lowercase hex of the lister's stdout bytes as read |
| `names` | the distinct names, in byte order |
| `filter` | `{"form":…,"args":[…]}`, the form and the arguments above |

At exit 2 or 3 the arm prints the error document, as §The test-scope plan's does, since its caller is a machine.

- **Why a command and not a parser in the kit.** A test function's boundary is the language's syntax, and its runner's naming is the toolchain's. Any reader of either in the kit would carry one language into a kit whose plan already leaves the toolchain to the caller (§The test-scope plan, *Why a fed document*).
- **Why the names are the parser's spelling.** The verdict compares the two byte for byte. A name spelled any other way would need a mapping, and the kit would then own a language's naming.
- **Why the filter is an operand and not a knob.** It is a choice of output, bound where the caller dispatches its runner, and the argument vector the caller logs records it.
- **Honest limit.** The plan is the lister's word. A lister that misses a changed function lists too few names, and the verdict cannot see the omission. Running the package's whole suite stays the caller's floor, and the function plan is an ordering inside it, as the scoped stage is.
- **Honest limit.** `libtest` matches a name against each test binary's tests. A name two binaries share selects both, and `parse-libtest-json` collapses them into one scenario.

**`--test-function-verdict <plan> (<scenarios> | -)`** is an `Arm::Run` member dispatched to `native/src/emit/test_function_verdict.rs`. It reads a function plan, and the scenario lines a parser printed for the run (§The evidence adapters), from a file or from stdin. Both inputs are read under §The test shards' read cap. The plan is read strictly, by the published schema's rules and the byte order it cannot state, and a field the reader does not name is ignored. A scenario line is read by its first two fields, and a blank line is skipped; a line whose second field is not `pass`, `fail` or `ignore` is an input fault naming the line, never a line read around.

- A name **ran** when a scenario line's first field equals it byte for byte.
- A name is **ignored** when its only status is `ignore`.
- A name is **unrun** when no line names it.

**What it prints.** One `unrun: <name>` line per unrun name, then one `ignored: <name>` line per ignored name, each group in byte order. Then the summary: `test-function-verdict: <n> name(s), <r> ran, <i> ignored, <u> unrun`.

**Exit:**

- 0 when no name is unrun;
- 1 when one or more names are unrun;
- 2 on a malformed argument vector;
- 3 on an input fault: a plan that breaks the published schema's rules, at a contract major other than 1, or unreadable scenarios.

Exit 1 is a verdict, so the arm takes the bare-flag `Arm::Run` spelling (gate-sdk/SPEC.md §The non-gate arm). A plan with no names is clean.

- **Why presence and not status.** A failed test fails its suite's own verdict. What the suite's verdict cannot see is a listed test with no line at all: the filter missed it, the runner skipped its binary, or the lister named it in a spelling the parser does not print. The verdict owns that gap and no other.
- **Why ignored is no failure.** A test the run reports ignored was accounted for, as the shard merge reads it (§The test shards). It is printed so a reader sees a changed test that did not execute. A caller that treats it as a failure reads the summary's count.

**The published contract.** `docs/contracts/test-function-plan/v1/` holds:

- `schema.json`, the plan's JSON Schema, draft 2020-12. It holds `names` distinct, `filter.form` to its three values, `args` empty for `none` and wherever `names` is empty, `base` and `head` to 40 or 64 lowercase hex digits, and the contract to major `1`. Byte order is a rule the schema cannot state, so its description states it and a strict reader holds it.
- Goldens from one fixed lister output, whose names carry a `::` and a `.` and one name twice:
  - `plan.json`, form `none`;
  - `libtest.json`;
  - `regex.json`, the escaping visible;
  - `empty.json`, no names under `libtest`, `args` empty;
  - `error.json`, the error document for a lister exiting non-zero.
- `malformed/`, plans a strict reader refuses, each breaking the one rule its name says: `contract-major.json`, `names-unsorted.json`, `names-duplicate.json`, `form-unknown.json` and `args-without-names.json`.

§The test-scope plan's golden rule applies. A unit test in the plan arm's module byte-compares each golden with the renderer, and holds the schema's property names and `required` sets equal to what the renderer writes. A sibling test checks each malformed file against the schema rules and the byte order with the crate's schema-rules reader: each breaks exactly its named rule, and the goldens break none. The verdict arm's unit tests read the goldens as their plans. `gate-tests/test-function-plan.test.sh` runs both arms over a throwaway repository and a bash lister, holding the plan's bytes to the goldens.

### The test shards

**A test shard run** spreads one suite over N shards and proves it ran whole. Two arms bound it. `--emit test-shard-plan` splits a caller-built test list into a plan, and `--merge-test-shards` judges the plan against the shards' results. Everything between them is the caller's: which host runs which shard, how a shard dispatches its tests, and how its output becomes a result document. Neither arm runs cargo or reads git.

**The test list** is JSON Lines: one JSON object per line, each line ending in a newline, UTF-8, and no blank line. Each object names one **unit**, the thing the split assigns and the merge accounts for:

| key | value |
|---|---|
| `package` | the package's name |
| `kind` | the target's kind: `lib`, `bin`, `test`, `bench` or `example`, or `doc` for the package's doctests. Cargo metadata gives a target's kind as an array: a target with any library-family member (`lib`, `rlib`, `dylib`, `cdylib`, `staticlib`, `proc-macro`) is spelled `lib`, so one spelling is selected by `--lib`; any other target takes its one kind as cargo spells it |
| `target` | the target's name. For `doc` it is the library target's name |
| `test` | the test's path as libtest prints it, `module::name`. Present for every kind but `doc`, and absent for `doc` |

A `doc` unit is the whole doctest target, never one doctest. A doctest's name carries its source line, which moves with any edit above it, and a doctest run is one invocation over the target, so a doctest is identified, split and merged only by its target.

**The list is canonical.** Each line is its unit's **key**: the object rendered with keys sorted, no insignificant whitespace, and strings escaped minimally. Minimal escaping backslashes `"` and `\`, and writes U+0008, U+0009, U+000A, U+000C and U+000D as `\b`, `\t`, `\n`, `\f` and `\r`. Any other character below U+0020 is `\u00xx` in lowercase hex. Every other character is written literally, a non-ASCII one as its UTF-8 bytes and never as a `\u` escape. The lines are in strictly ascending byte order of their keys. A list is therefore a function of its set of units: one set has one list, and so one `inputs.list` digest.

**The list is read strictly.** A line breaking any rule below refuses the whole list as an `input` error at exit 3 that names that line (the file, for the cap), never a plan over the rest:

- Each line parses as one JSON object with exactly the keys its kind takes, each a non-empty string. `kind` is one of the six.
- Each line is byte-for-byte its key. A line that parses but is spelled otherwise is refused, since two spellings of one unit would be two digests.
- Each line is greater than the line before it. A line that is less is out of order, and a line that is equal names a unit twice.
- The list holds at least one line. An empty list would plan a run that proves nothing.
- The list is at most 4 194 304 bytes (4 MiB), the cap on every input of both arms (below).

**Read caps.** `--emit test-shard-plan` reads no more than 4 194 304 bytes of the list, and `--merge-test-shards` no more than that of the plan and of each result. The cap is a fixed, stated constant and no knob, since a reader that bounds untrusted input before it parses it must state the bound its writers are held to; at about 200 bytes a unit line it holds some twenty thousand units. An input over the cap, a stdin stream included, is an `input` error at exit 3 naming the file, or `-`, and the arm reads no further than one byte past the cap.

- **Why JSON Lines.** A doctest's name, and a test path a macro builds, can hold a space, and a tab-separated field can only be escaped by a rule each side spells for itself. A JSON string is escaped by a rule both sides' readers already hold, and a line per unit lets a caller stream the list from its own build.
- **Why canonical and ordered.** Each shard host may build, list and split for itself, and the plan digest then proves every host saw one list. That holds only where the list is a function of the unit set alone. A list spelled or ordered by its builder's enumeration would give each host's plan a digest of its own, and a refusal at the split turns that disagreement into a failure at the host that caused it. The caller sorts its keys with a byte-order sort.
- **Why the library family is one kind.** Cargo's library-family kinds are the crate types one target produces, and all of them run their unit tests through one `--lib` selection. Spelled apart, a `proc-macro` or `cdylib` target's tests would have no `args` the plan could carry.
- **Why a caller-built list and not libtest's output.** How a workspace's targets and tests are enumerated (cargo metadata for targets, a listing run per test binary) is the caller's toolchain's answer under the caller's pinning, as §The test-scope plan's fed document is. The arm reads the answer and never re-derives it.

**`--emit test-shard-plan --shards <n> [--scope <scope-plan>] [--full] (<list> | -)`** is an `Arm::Emit` member (gate-sdk/SPEC.md §The non-gate arm), dispatched to `native/src/emit/test_shard_plan.rs`. It reads the list from the file `<list>` or from stdin for `-`. `<n>` is a decimal from 1 to 1024 with no leading zero. A missing, repeated or malformed `--shards`, a repeated `--scope` or `--full`, a second positional and an unknown flag refuse at exit 2. The arm reads no knob and needs no repository.

**The stage** is what the caller declares its list to be, recorded in the plan as `inputs.stage` before any shard runs:

| flags | `inputs.stage` |
|---|---|
| neither | `{"kind":"none"}` |
| `--full` | `{"kind":"full"}`, the list is the full suite |
| `--scope <scope-plan>` | `{"base":…,"head":…,"kind":"scoped","mapped":[…],"root":…,"scope":…,"unowned":[…]}`, the list is the scoped stage's units, a refined unit's being its `targets` |
| `--scope <scope-plan> --full` | `{"base":…,"head":…,"kind":"full","scope":…}`, the full suite, run where that scope plan scoped the head |

The stage's keys, each read off the scope plan:

- `base` and `head`, its `inputs.base` and `inputs.head`, and `scope`, the SHA-256 in lowercase hex of its bytes as read.
- `unowned`, the `path` of each `unscoped` entry whose `reason` is `no-member`, in the plan's order, `[]` where it has none: the changed paths the scoped list cannot have run.
- `root`, its `inputs.root`, `.` where it has none, and `mapped`, the `path` of each of its `mapped` entries, `[]` where it has none. With them a reader tells the changed paths the scope plan read from those it never read.
- `refined`, the `package` of each unit that carries `targets`, in ascending byte order. It is present only where there is one, and only in a scoped stage. A plan that carries it is at contract `1.2.0`, and every other plan stays at `1.1.0` with its bytes unchanged.

The arm reads the scope plan under the list's 4 MiB cap and as §The test-scope plan's reader rules have a reader read, refusing each of these as an `input` fault at exit 3:

- a contract major other than 1;
- a `base` or `head` that is not 40 or 64 lowercase hex digits, or a `metadata` that is not 64;
- a `stages` other than two, the scoped stage first and the full stage second;
- an `unscoped` that is not an array of objects with a string `path` and a `reason` among the four;
- a unit whose `targets` is present and is not a non-empty array of objects, each with a `kind` among the six, a `target` string and an `args` array of strings;
- `--scope` without `--full` where the scoped stage's `omitted` is non-empty, since a trigger runs the full suite and the caller declares it.

A scoped stage with `unowned` is no fault here, since a scoped run is an ordering step outside a stack too; the stack merge is what judges it (§The test stack).

- **Why the split records the stage.** The plan digest is what every result and the verdict carry, so a stage recorded in the plan is bound to the run before any shard starts. A caller cannot read a scoped run as a full one afterwards without splitting again, and a reader proves a verdict full from the plan its digest names, never from a label beside it.
- **Honest limit.** The arm holds the declaration, never the list. Whether a list declared `full` holds every test, or one declared `scoped` holds every test of the scoped packages, and of the selected targets where a unit is refined, is the caller's, as the list's completeness always is. The arm drops no line of a list to fit a scope plan: a list wider than its scope is a sound run, and a silent filter would hide a caller's mistake in building it.

**The assignment is a hash of the unit's identity.** A unit's shard is the first eight bytes of its key's SHA-256, read as a big-endian unsigned integer, modulo `<n>`. A unit's shard depends on that unit and `<n>` alone, so adding a test moves no other test, and a caller can recompute any assignment without the arm.

**The plan** is one object on stdout, keys sorted and no insignificant whitespace, ending in a newline, at contract `1.1.0`, or `1.2.0` where its stage carries `refined`, under gate-sdk/SPEC.md §run-gates' verdict-contract rule:

| key | value |
|---|---|
| `contract` | the document's version |
| `inputs` | `list`, the SHA-256 in lowercase hex of the list's bytes as read, `shards`, `<n>`, and `stage`, the declared stage (above) |
| `shards` | exactly `<n>` objects in `id` order, each `{"id":<i>,"targets":[…]}` for `<i>` from 0. A shard no unit hashes to has an empty `targets` |
| `units` | the number of units in the list |

Each target object groups one shard's units of one target, the targets of a shard in strictly ascending order of `package`, `kind` and `target`:

- `package`, `kind` and `target`, the list's values.
- `args`, the arguments the test tool selects the target by: `["-p","<package>","--lib"]` for `lib`, `["-p","<package>","--doc"]` for `doc`, and `["-p","<package>","--<kind>","<target>"]` for the other kinds.
- `tests`, the target's tests in that shard, non-empty and in strictly ascending byte order, for every kind but `doc`. A `doc` target carries no `tests` key, and appears in exactly one shard.

**The plan is a function of the unit set, `<n>` and the declared stage.** Every key of it derives from the canonical list's bytes, `<n>` and the stage. Two hosts that build the same units and pass the same `<n>` and stage print the same plan, and so compute the same digest.

**The plan digest** is the SHA-256 in lowercase hex of the plan's bytes as the arm printed them, the final newline included. A caller stores the plan unchanged and hands each shard both the plan and its digest.

The exits are the `Arm::Emit` family's: 0, a plan; 2, a refusal of the argument vector; 3, an `input` fault, a list or a scope plan that cannot be read or breaks a rule above. At exit 2 or 3 the arm prints the error document, as §The test-scope plan's does.

- **Why a hash and not a balanced partition.** A partition balanced by count or by recorded runtime moves units between shards whenever the list changes, so a shard's history means nothing from one run to the next. A hash moves only the units added or removed.
- **Honest limit.** The split balances by expectation over unit count, never by runtime. A shard holding a slow test runs long, and a `doc` target is indivisible. The caller picks `<n>`.
- **Why the plan carries `args`.** The caller dispatches in the test tool's own spelling and parses nothing out of a name, as §The test-scope plan's units do. How it passes `tests` (one `--exact` filter per test, or a target run filtered afterwards) is its scheduling.

**The shard result** is the document a caller writes for one shard's run, one JSON object at contract `1.0.0`. The kit publishes its shape and never writes one. Its keys:

| key | value |
|---|---|
| `contract` | the document's version |
| `plan` | the plan digest of the plan the shard ran |
| `head` | the commit the shard's checkout held, a full hex object name of 40 or 64 lowercase digits |
| `shard` | the shard's `id` in that plan |
| `host` | the host that ran it, a name: dot-separated labels of lowercase ASCII letters, digits and inner hyphens, each 1 to 63 bytes, 253 bytes at most in all |
| `log` | the shard's captured log, a rooted path in either dialect (gate-sdk/SPEC.md §The path-dialect contract) |
| `counts` | `passed`, `failed` and `ignored`, non-negative integers |
| `results` | the shard's entries, in any order |

An entry is one of two shapes:

- A **test entry**, `package`, `kind`, `target` and `test`, as the list names a unit, and `outcome`: `pass`, `fail` or `ignore`. Its kind is never `doc`.
- A **target entry**, `package`, `kind` and `target` with no `test`, and `outcome`. For a `doc` target it is the unit's result: `pass`, `fail`, `crash`, `build-fail` or `timeout`. For any other kind it is `crash`, `build-fail` or `timeout`, the outcome of a test binary that did not finish printing its tests. It accounts for every test of that target in the shard that no test entry names.

`counts` tallies the entries that are unit results, every one the document holds, assigned to its shard or not: each test entry under its outcome, and each `doc` target entry under `passed` for `pass` and `failed` for any other outcome. A target entry of another kind is no unit result and is not counted.

- **Why the result carries its own counts.** The merge recomputes them from the entries. A tally that disagrees with them says entries were lost between the shard's run and its document, which no entry can say by itself.
- **Why the host is a name and not free text.** It is compared and printed by the merge, and a free-text host carries whatever its producer's environment held, a path or an account among them.
- **Why `ignore` is its own outcome.** A test the caller listed and the run reported `ignored`, when run without `--include-ignored`, is accounted for and not failed, so it is `ignore`, counts under `ignored`, and does not fail its shard. A caller that treats an ignored test as a failure reads the verdict's `counts.ignored`, and the merge takes no knob for it.
- **Honest limit.** The merge judges the entries as written. Reading libtest's output into them, a crash among them, is the caller's, and a caller that writes `pass` for a test that never ran is believed.

**`--merge-test-shards <plan> <result>...`** judges one plan and its shards' results, dispatched to `native/src/emit/merge_test_shards.rs`. It reads the plan's bytes and at least one result file, and takes no option, so an operand beginning with a dash refuses at exit 2. It needs no repository and reads no knob.

**It reads before it refuses, and refuses before it judges.** The plan and every result are read first, each strictly as below, so a file that cannot be read is exit 3 whatever else is wrong with the set. The set is refused next, at exit 2:

- a result whose `plan` is not the SHA-256 of the plan's bytes;
- results that do not share one `head`;
- a result whose `shard` the plan has no shard for;
- a plan whose stage names a `head` that is not the results' shared `head`, since a scope plan's head and the commit the shards ran are one commit.

A set mixing plans or commits has no single run to judge.

**It reads as the verdict-contract rule has a reader read.** A contract major other than 1 is an input fault, and a field the contract does not name is ignored (gate-sdk/SPEC.md §run-gates). **It reads strictly** within what the contract names. A plan or a result over the read cap, that cannot be read, or breaks its contract's schema or a rule stated above, an order among them, is an `input` error at exit 3 naming the file and the rule. So is a plan whose `args` are not the split's for their target, whose assignment is not the split's hash of its own units, or whose `units` is not their count: the merge recomputes the plan rather than trusting it. So is a plan holding no unit, which the schema's `units` minimum of 1 refuses and the split never writes: a merge over it would be a pass with nothing run.

**The stage is read strictly**, one of the four shapes above. A plan at contract `1.0.x` has no stage and is read as `{"kind":"none"}`, so a plan a `1.0.0` split wrote still merges. A plan at `1.1.0` or above with no stage is an `input` error. A `refined` that is present in any stage but a scoped one, is empty, or is not in strictly ascending order is an `input` error. A count or an id is read as any integral number the schema's `integer` admits, so `1.0` reads as 1, and a number with a fraction is refused. The number is judged on its own text, so a fraction too small for a float to keep is refused all the same.

**Each plan shard is judged once:**

- `missing`, where no result names it. Every unit it holds merges as `missing`.
- `duplicated`, where two or more results name it. Every unit it holds merges as `duplicated`, since each ran more than once.
- Otherwise its one result is judged, and the shard is `pass` or `fail`.

**Each unit of a judged shard takes one outcome.** A test entry or a `doc` target entry naming it gives its own outcome. A target entry of another kind gives its outcome to each of the target's tests that no test entry names. A unit no entry accounts for is `missing`, and a unit two entries account for is `duplicated`: two test entries naming it, or, where no test entry does, two target entries of its target.

**A judged shard fails** where a unit it holds has any outcome but `pass` and `ignore`, so an `ignore` entry passes its shard and a verdict whose only non-`pass` outcomes are `ignore` is `pass`. It fails too where an entry names a unit the plan does not assign to that shard, or a target entry names a target of which the shard holds no test (`unassigned`), and where its `counts` disagree with the tally of its entries (`count-mismatch`).

**The verdict** is `pass` where every plan shard is `pass`, and `fail` otherwise. The arm prints one object on stdout, keys sorted and no insignificant whitespace, ending in a newline, at contract `1.1.0`, or `1.2.0` where its `stage` carries `refined`, on exit 0 or 1:

| key | value |
|---|---|
| `contract` | the document's version |
| `verdict` | `pass` on exit 0, `fail` on exit 1 |
| `plan` | the plan digest |
| `head` | the results' shared `head` |
| `stage` | the plan's `inputs.stage`, unchanged, and `{"kind":"none"}` for a `1.0.x` plan |
| `counts` | `passed`, `ignored` and `failed` over every plan unit, and `units`, the plan's count. `failed` counts every outcome but `pass` and `ignore`, so the three sum to `units` |
| `shards` | one object per plan shard in `id` order: `id`, `status` (`pass`, `fail`, `missing` or `duplicated`), and for a judged shard its `host` and `log`, copied from its result |
| `failures` | one object per unit that did not pass or ignore, in ascending order of its key: the unit's `package`, `kind`, `target` and, where it has one, `test`, its `shard`, and `outcome` (`fail`, `crash`, `build-fail`, `timeout`, `missing` or `duplicated`). Then one per `unassigned` entry, `outcome` `unassigned` with the shard that wrote it, ordered by that shard's `id` and then by the entry's key |
| `findings` | one string per shard that is not `pass`, naming it and its cause, in `id` order, each also printed to stderr |

The document's keys, their types, the value sets and the orders are the contract. A finding's text is not, as §verify-gate-run's are not. A finding names a judged result by its `host` and `log`, never by the path the arm was handed, so one set of results gives one verdict wherever its files sit.

**It is an `Arm::Run`**, because a failed run (exit 1) and an unreadable result (exit 3) are different answers, which the `--emit-` mapping would merge (gate-sdk/SPEC.md §The non-gate arm). Exit 0 means the verdict is `pass`. Exit 1 means it is `fail`. Exit 2 means a refusal: the argument vector (no plan, no result, or an option), or a set refused above. Exit 3 means a plan or a result could not be read or judged. At exit 2 or 3 the arm prints the error document.

- **Why an ignored unit passes.** The merge proves each listed unit was accounted for exactly once, and an ignored test was. Whether an ignored test is acceptable is the caller's policy over `counts.ignored`, which the verdict carries, so the merge needs no knob for it.
- **Why a missing unit fails.** A unit no shard reports is a unit nobody saw pass. A merge that read it as skipped would let a lost log or a dropped binary turn a red run green.
- **Honest limit.** The merge proves the list ran, never the workspace. A test the caller's list leaves out is never planned, and the merge cannot see it unless a shard reports it, as `unassigned`.

**The published contracts** sit beside `docs/contracts/test-scope-plan/v1/` and follow its conventions, each served at its `/contracts/<name>/v1/`. The plan's and the verdict's are at `1.1.0`, each the `1.0.0` shape with the stage added, or at `1.2.0` where that stage carries `refined`, each a minor rise an older reader ignores; the result's stays at `1.0.0`, its shape unmoved:

- `docs/contracts/test-shard-plan/v1/`:
  - `schema.json` for the plan, requiring `inputs.stage` only past contract `1.0.x`, so a plan the merge still reads holds to it.
  - `list.jsonl`, a fixed list in canonical key order holding units of a `lib`, a `test` and a `doc` target over two packages, and `plan.json`, its plan at three shards, one of them empty, with the stage `none`.
  - `scoped.json`, the same list split at three shards with `--scope` over `docs/contracts/test-scope-plan/v1/plan.json`, its `unowned` and `mapped` empty and its `root` `.`, since that plan holds no unowned path, no map and no root; and `full.json`, the same list split with `--full`. A plan with an unowned path has no golden, since no scope plan golden holds one; the arm's unit test builds it.
  - `refined.json`, that list split with `--scope` over `docs/contracts/test-scope-plan/v1/refined.json`.
  - `key-escaping.jsonl`, a one-line list whose key holds a non-ASCII character, a double quote, a tab and U+001F, spelled as the canonical form above writes them. The non-ASCII character is its literal UTF-8 bytes, the quote `\"`, the tab `\t` and U+001F `\u001f`. A writer byte-compares its escaping against it.
  - `error.json`, the error document for an unreadable list, at exit 3.
  - `malformed/`, each plan breaking the one rule its name says: `contract-major.json`, `shard-count.json` (a `shards` length not `inputs.shards`), `doc-with-tests.json`, `misassigned.json` (a unit in a shard its hash does not name) and `list-digest.json`. The stage's are `stage-kind.json` (a kind outside the three), `scoped-without-scope.json` (a scoped stage with no `scope` digest), `scoped-without-unowned.json` (one with no `unowned`), `refined-empty.json` (a `refined` naming no package) and `refined-on-full.json` (a `full` stage carrying one).
- `docs/contracts/test-shard-result/v1/`:
  - `schema.json` for the result.
  - `result.json`, a result for `plan.json`'s shard 0 holding test entries of every outcome, a `doc` target entry and a `crash` target entry.
  - `malformed/`: `contract-major.json`, `host-free-text.json`, `log-relative.json`, `doc-test-entry.json` (a test entry of kind `doc`), `target-pass.json` (a `pass` target entry of a kind other than `doc`), and `plan-digest.json`.
- `docs/contracts/test-shard-verdict/v1/`:
  - `schema.json` for the verdict.
  - `pass.json`, the verdict over results for each of `plan.json`'s shards, one test ignored, `full.json`, a pass verdict over the plan contract's `full.json`, and `refined.json`, one over its `refined.json`.
  - `fail.json`, a verdict with a missing shard, a duplicated shard, and a shard failing by a `fail` entry, an `unassigned` entry and a count mismatch.
  - `error.json`, the error document for a result from another plan, at exit 2.

The two `.jsonl` files are the ones outside the one-object-per-document convention, since the list is the split's input and is JSON Lines; the verdict contract's `.sarif` goldens are the other non-`.json` precedent.

A unit test in each arm's module byte-compares each golden it renders against the renderer, and holds each schema's property names and `required` sets equal to the fields its writer writes, the result's schema to the merge's reader. The split's module holds `key-escaping.jsonl` as its unit's key, plans it, and refuses at exit 3 each other spelling of the same key. Those are the non-ASCII character as a `\u` escape in either case, the quote as `"`, the tab as `\u0009` or raw, and U+001F in uppercase hex or raw. A sibling test reads the rules each schema states, and the ones it cannot state: the shard count and ids, the hash assignment, the `counts` tally, and the verdict's counts summing to `units`. It checks the goldens and every malformed document against them, so each malformed file breaks exactly its named rule and the goldens break none. These are fixtures a test holds, never a regenerated projection. A byte change to a golden is judged against the verdict-contract rule and lands with its version.

- **Why the result's contract is published though the kit never writes one.** The caller writes it and the merge reads it, so it is the one document whose writer the kit cannot test. Its malformed set is what the caller's writer is tested against.
- **Why an escaping golden.** The canonical form is stated in prose, and a writer whose JSON library escapes otherwise (a non-ASCII character as `é`, a control character in uppercase hex) is refused line by line at the split. One line spelling every class a writer can get wrong lets it test its escaping before its first run.

### The test stack

**A test stack** is N commits stacked on a base as a fast-forward-only train, verified as one. Two arms bound it, as two bound a shard run. `--emit test-stack-plan` checks the chain, records each head's change and names each head's anchor, and `--merge-test-stack` judges one piece of evidence per verified head into a stack verdict. Each head's run is the caller's, any CI's: a test-shard run over the units its test-scope plan scopes (§The test shards, §The test-scope plan). The verdict names the first failing head and the **green prefix**, the heads the caller may fast-forward its base to.

**`--emit test-stack-plan --base <rev> [--base-verdict <verdict>] <head>...`** is an `Arm::Emit` member (gate-sdk/SPEC.md §The non-gate arm), dispatched to `native/src/emit/test_stack_plan.rs`. The heads are given bottom first, from 1 to 1024 of them, the bound `--shards` takes. Each revision is resolved to the commit it names, as `--emit test-scope-plan`'s `--base` and `--head` are (gate-sdk/SPEC.md §The since-base corpus). `--base` is that commit itself, never a merge base, and has no knob to fall back on, the two ways it differs. A missing or repeated `--base`, a repeated `--base-verdict`, an unknown flag, no head, more than 1024, and a revision naming no commit refuse at exit 2, as does a directory outside a repository. The arm reads no knob.

**The chain is checked before anything is planned**, and each break refuses at exit 2, naming the head and the rule it broke:

- `duplicate`: a head named twice;
- `parentage`: a head with no parent or more than one, a root or a merge commit;
- `off-base`: a first head whose parent is not the base, which covers a base that is not an ancestor and one with commits between it and the first head;
- `gap`: a later head whose parent is not the head before it.

A chain break is a fault of the argument vector, never of a document, so it is exit 2 and the base verdict's faults below are exit 3.

**The base verdict** is optional. Given one, the arm reads it under the 4 MiB cap and holds it at exit 3, as an `input` error, to one of two documents, told apart by the `stage` and `land` keys; a document carrying both or neither is an `input` error:

- A **test-shard verdict** of major 1 whose `verdict` is `pass`, whose `head` is the base commit and whose `stage.kind` is `full`. A scoped verdict, or one whose plan declared no stage, is refused, since its plan never claimed the full suite. It proves the base.
- A **test-stack verdict** of major 1 whose `land` is exactly the base commit and whose own `base.status` is `proven` or `derived`. A `land` that is `null` or another commit is refused, and so is a verdict over an `unproven` base, which names no full run beneath it. Its `verdict` may be any, since `land` is a head that passed whatever lies above it. It derives the base.

**The plan** is one object on stdout, keys sorted and no insignificant whitespace, ending in a newline, at contract `1.0.0`, or `1.1.0` where its `base` carries `refined`:

| key | value |
|---|---|
| `contract` | the document's version |
| `base` | `commit`, the base's full object name, and `status`, one of three. `proven`, with the companions `verdict`, the SHA-256 in lowercase hex of the base verdict's bytes, and `plan`, its `plan` digest. `derived`, with `verdict`, the SHA-256 of the prior stack verdict's bytes, `from`, that verdict's own `base.status`, `depth`, an integer of 1 or more: 1 where `from` is `proven`, else the prior verdict's `base.depth` plus 1, so it counts the stacks back to the last `proven` base, and `scoped`, a boolean: true where the prior verdict's `unowned` is `scoped` or its `base.scoped` is true, so it is false from a `proven` base on and, once true, true in every base derived after it. A `derived` base also carries `refined`, true where the prior verdict's `refined` is `scoped` or its `base.refined` is true, and absent otherwise. `unproven`, with none of them |
| `heads` | one `{"head":…,"parent":…,"paths":[…]}` per head, bottom first, `paths` the paths the head changes against its parent in byte order, read as gate-sdk/SPEC.md §The since-base corpus reads a change, so a rename is both its paths |
| `bisect` | the first bisection probe, `{"anchor":…,"head":…}`: head *m*, the midpoint of the base and N+1 rounded down, anchored at the base (the judgment, below) |

**The two shapes.** The **parallel** shape verifies every head against its `parent`, in one round. The **bisection** verifies `bisect`, then each `bisect` the merge's verdict names, one round at a time, until the verdict names none. The caller picks; the plan holds both, and the merge judges either.

**The precondition.** A head's scoped run stands for its full suite only where its anchor passes the full suite. The base's is the caller's to hold, and the plan records whether a base verdict proved it or a prior stack derived it. Every anchor above the base is a head the stack itself verifies. The arm sets no limit on `depth`, and whether a `derived` base is enough, or a `proven` one is owed again, is the caller's policy, applied by reading `base.status`, `base.depth`, `base.scoped` and `base.refined` from the plan or the verdict.

- **Why the chain is refused, never repaired.** A head off the chain, a merge, or a gap below the first head is a commit no stack evidence verifies, and the caller would land it.
- **Why a base verdict and not a statement.** A stated precondition is believed. A verdict is a full run at that commit, whose fullness its own plan records.
- **Why a derived base carries a depth.** Each derivation rests on scoped runs whose mapping has the limits below, and they compound. A caller that wants a full run every so many stacks reads `depth` against its own number. The arm holds none, since the interval is a trade the caller prices.
- **Why each opt-out is sticky.** A stack judged under `--scoped-unowned` may have landed a change no run tested, and one judged under `--scoped-refined` a change tested only by the targets a statement chose, and every base derived above either rests on that landing. A caller whose policy refuses an opt-out reads one flag on its base, never the chain of verdicts beneath it.
- **Why a derived base needs `land` and no more.** `land` is never above a `covered`, `unowned` or `refined` head (the judgment, below), so every head to it passed its own verification. The chain of those down to a `proven` base is the one `depth` counts.
- **Why the plan records each head's change.** A scope plan's word on what a head changed is the word of the document under judgment. The merge reads the change from the plan, which read it from git, and holds each verification to it.
- **Why 1024.** The plan's size and its argument vector need a bound its writers are held to, and the shard bound is the one this family already states.

**The plan's exits** are the `Arm::Emit` family's, as §The test-scope plan's:

- 0: a plan.
- 2: a refusal, the argument vector or a chain break above.
- 3: an `input` fault, a base verdict that cannot be read or breaks a rule above; or a `tool` fault, a failed git read or a changed path that is not UTF-8, as the scope plan's is.

A plan whose bytes would pass the 4 MiB cap its readers hold is an `input` fault too, never a plan the merge refuses to read. At exit 2 or 3 the arm prints the error document.

**`--merge-test-stack [--scoped-unowned] [--scoped-refined] [--expect <head>=<digest>]... <stack-plan> <evidence>...`** judges a stack plan and at least one piece of evidence, dispatched to `native/src/emit/merge_test_stack.rs`. Its options open the argument vector: `--scoped-unowned` and `--scoped-refined` each at most once, and `--expect` once per head it names. It needs no repository and reads no knob. Any other operand beginning with a dash, a repeated `--scoped-unowned` or `--scoped-refined`, no plan and no evidence refuse at exit 2. It reads every file first, under the 4 MiB cap, then refuses the set, then judges, as §The test shards' merge does.

**Evidence** is a **verification** of one head against an **anchor**, the base or a head below it, with an outcome. It is one of two documents:

- A test-shard verdict whose `stage` names a `head`, its own `head` the same commit: the head is that, the anchor `stage.base`, and the outcome its `verdict`. A verdict whose stage is `none`, or `full` with no head, or that has no `stage`, as a `1.0.x` verdict has none, is an `input` error at exit 3: a head's evidence names the anchor it was scoped against.
- A test-scope plan whose scoped stage is empty and not omitted: a head with nothing to run. The head is its `inputs.head`, the anchor its `inputs.base`, and the outcome `pass`. It is read as the split reads `--scope`'s (§The test shards), each refusal there an `input` error at exit 3. A scope plan with a unit or a trigger is an `input` error at exit 3, its head's evidence being the shard verdict of that run.

The two are told apart by the `verdict` and `stages` keys, and a document carrying both or neither is an `input` error. The stack plan is read strictly and its chain and `bisect` re-derived, any break an `input` error. The set is refused at exit 2 where an evidence's head is not a stack head, or its anchor is neither the base nor a head below it. A head may carry several verifications.

**A head that changed an unowned path runs the full suite.** A path outside every member scopes no unit (§The test-scope plan), so a scoped run of it ran nothing that tests the path. A path the scope plan never read is unowned under the same rule, and the merge reads the change from the stack plan, never from the evidence's word. A verification's **span** is the heads above its anchor up to its head. Its **unowned paths**:

- For a shard verdict's scoped stage, its `stage.unowned`, and every path a span head changes that lies outside `stage.root` and is not among `stage.mapped`.
- For a scope plan with nothing to run, its `no-member` entries and every path a span head changes. Such a plan owns no path, so it is a clean pass only over an empty change, which the stack plan's `paths` prove.
- For a `full` stage, none, having run everything.

A **passing** verification with an unowned path is **unowned**: a pass of what it ran that lands nothing (the judgment), its head's status `unowned` and the head named in the verdict's `full`, the `--full` run that would verify it. A failing one is judged as any red is, since it fails the head whatever it left out. Under `--scoped-unowned` a passing verification with unowned paths is a pass, and the verdict states the policy and lists the paths either way.

- **Why a scope plan with nothing to run owns no path.** Every path a change holds maps to a member, which runs a unit, or is a trigger, which omits the stage, or is unowned. An empty scoped stage over a non-empty change therefore ran nothing that tests it. Read from the stack plan, that holds whatever root or map the scope plan was made under.

**A head whose run was refined runs the full suite too, unless the caller opts out.** A verification is **refined** where its stage carries `refined`: it ran the targets a reach document named, and that document is believed (§The test-scope plan). A passing refined verification is a pass of what it ran that lands nothing, its head's status `refined` and the head named in the verdict's `full`. A failing one is judged as any red is. Under `--scoped-refined` a passing refined verification is a pass, and the verdict states the policy and names the packages either way. `--scoped-unowned` and `--scoped-refined` each lift their own rule alone, so a verification that is both unowned and refined is a pass only under both.

- **Why two options.** An unowned path is a change no test was claimed to cover. A refined package is one whose coverage the caller has stated target by target. A caller may trust its statement and still refuse the gap.

**Evidence is reused only as the document it was.** A caller carries a head's evidence from one merge to the next, the bisection rounds' and the next stack's. It reuses it only where both its head and its shard plan digest are exactly the ones its current plan for that head names: the commit in full, and the digest the shard plan it would now split hashes to. A different head or a different digest is no reuse but another verification, run again. The merge never matches on the head alone. It keys a verification by its head, its anchor and its document's digest, so two verifications of one head under different shard plans are two entries, each listed with its `plan`, and a failing one still fails; the same bytes named twice are one.

**`--expect <head>=<digest>`** names the plan the caller means one head's evidence to carry, so the merge holds the reuse comparison itself. `<head>` is a full object name of 40 or 64 lowercase hex digits and `<digest>` 64 of them. A value of another shape and a head two `--expect` name refuse at exit 2 as the argument vector, and a head that is no stack head as a refused set. A verification's **plan digest** is a test-shard verdict's `plan`, and a scope plan's own digest, the plan that head ran. The set is refused at exit 2, naming the head, where an expected head has a verification whose plan digest is not `<digest>`, or has none. A head no `--expect` names is judged on whatever verifies it, and a caller that names none makes the comparison itself on `heads[].evidence[].plan`.

**The judgment.** Number the base 0 and the heads 1 to N bottom first.

1. **The green prefix** is heads 1 to *g*. *g* starts at 0, and while a passing verification of a head above *g* has its anchor at or below *g*, *g* rises to the highest such head. *g* then falls to one below the lowest head any failing verification names.
2. **The red head** *r* is the lowest head a failing verification anchored at or below *g* names: the break lies at or below it. **The first failing head** is *r* where *r* is *g*+1.
3. **Each head's status:** at or below *g*, `pass` where a passing verification that is neither unowned nor refined names it, each under the policy the merge ran with, else `unowned` where an unowned one does, else `refined` where a refined one does, else `covered`. The first failing head is `fail`, and every head above *r* `unverified`. Any other head above *g* is `missing` where no verification names it, else `unverified`.
4. **The landing head** is head *ℓ*, the highest head at or below *g* with no `covered`, `unowned` or `refined` head at or below it: *g* where there is none, else one below the lowest. A `covered` head was never verified itself, an `unowned` one was verified short of its change, a `refined` one by targets a statement chose, and a fast-forward to any of them, or past it, lands a commit no run fully saw. *ℓ* is never above the first failing head, which is above *g*.
5. **The verdict** is `pass` where *ℓ* is N, `fail` where a first failing head exists, and `incomplete` otherwise.
6. **The next probe** is owed on `incomplete`, and on `fail` where a head is `covered`. Take *r* as N+1 where no head is red, and *m* the midpoint of *g* and *r*, rounded down. Where *m* is above *g* the probe is head *m* anchored at head *g* (the base where *g* is 0). Otherwise it is the lowest `covered` head, anchored at the head below it (the base where that is 1), and where none is `covered` no probe is owed.
7. **The full runs owed** are one per `unowned` or `refined` head, the head anchored at the head below it (the base for head 1): its `--full` run, whose pass verifies it and lets *ℓ* rise past it.

**The verdict document** is one object on stdout, keys sorted and no insignificant whitespace, ending in a newline, on exit 0 or 1. It is at contract `1.1.0` where it carries `refined`, in itself, in an evidence entry or in its `base`, and otherwise at `1.0.0`:

| key | value |
|---|---|
| `contract` | the document's version |
| `verdict` | `pass`, `fail` or `incomplete` |
| `plan` | the stack plan's digest, the SHA-256 in lowercase hex of its bytes |
| `base` | the stack plan's `base`, unchanged |
| `land` | head *ℓ*'s commit, the one the caller fast-forwards to and never a `covered`, `unowned` or `refined` head, or `null` where *ℓ* is 0 |
| `first` | the first failing head's commit, or `null` |
| `bisect` | the next probe, `{"anchor":…,"head":…}`, where one is owed; `null` otherwise |
| `full` | the full runs owed, one `{"anchor":…,"head":…}` per `unowned` or `refined` head, bottom first; `[]` where none is |
| `unowned` | `full` or `scoped`: the policy the merge ran under, `scoped` only where `--scoped-unowned` was given |
| `refined` | `scoped`, present only where `--scoped-refined` was given: the merge let a refined run stand for the full stage |
| `heads` | one object per stack head, bottom first: `head`, `status`, and `evidence`, one `{"anchor":…,"digest":…,"kind":…,"outcome":…,"unowned":[…]}` per verification of it, in `digest` order, plus `plan`, the shard plan digest, for a test-shard verdict, and `refined`, the stage's `refined`, where it has one. `digest` is the SHA-256 of the evidence's bytes, `kind` is the stage's, `scoped` for a scope plan, and `unowned` the verification's unowned paths, `[]` where it has none |
| `findings` | one string per head neither `pass` nor `covered`, naming it and its status, bottom first, each also printed to stderr |

The keys, their types, the value sets and the orders are the contract; a finding's text is not. The error document stays at `1.0.0`.

**It is an `Arm::Run`.** Exit 0 means `pass`. Exit 1 means `fail` or `incomplete`: a head no result verifies, or one verified short of its change, fails the stack as surely as a red one. Exit 2 means a refusal, the argument vector or a set refused above, an `--expect` among them. Exit 3 means a document could not be read or is malformed, and nothing else. At exit 2 or 3 the arm prints the error document.

- **Why heads above the red head are `unverified`.** A head's verification stands on its anchor, and above a red head every anchor at or below it is red or unknown.
- **Why the red head bounds a bisection.** A failing probe anchored at or below *g* names a head the break lies at or below. Halving between *g* and that head is what moves the next probe, and a midpoint of *g* and N+1 after a red probe would name the same probe again.
- **Why a failing verification is never outweighed.** A rerun that passes beside a failure is two answers for one head; the merge keeps the red one, and a caller that judged the failure flaky drops it from the set.
- **Why `incomplete` is its own value.** A bisection round in flight, a lost result, a pass over an unowned path and one of a refined run are all short of a verdict, and none is a red head the caller should go looking for. All exit 1, so none lands.
- **Why `unowned` and `refined` are statuses and not refusals.** A pass over an unowned path, or of chosen targets, is a sound run of what it reached. Refusing it would discard that run and every verification above that rests on it, where as a status the heads above keep theirs, and the one `--full` run `full` names lands them all. A malformed document is a fault of the input; an unowned path is a fact of the change and a refined package one of its plan, each judged as one.
- **Why `land` stops before a `covered`, `unowned` or `refined` head.** A bisection probe at head *m* runs the span's change from its anchor and says nothing of the commits between. An unowned head's run left out part of its own change, and a refined head's left out every target its caller did not name. A verdict that lets the caller land any of them lands a commit no run fully saw. The safety is the verdict's, whichever shape the caller picked: a stack read at any round names a `land` of heads each verified itself. Such a head stays in `heads` as information, with the run that would verify it in `bisect` or `full`.
- **Why the two shapes reach one verdict.** Under the premise that a break persists, every head above a red head is red. The green heads are then a prefix, the parallel shape finds its end by verifying each head against its parent, and each bisection round halves the span between *g* and *r* until *r* is *g*+1. The bisection then verifies each `covered` head against its parent, which are independent and may run in one round, so its last round is the parallel shape's. Both name one `land` and one `first`, with every head at or below `land` `pass` and every head above `first` `unverified`. A caller reaches the first failing head in at most as many bisection rounds as the base-2 logarithm of N+1, rounded up, and the heads it may land after those, plus the one round that verifies the `covered` ones.
- **Honest limit.** Where a later head repairs a break below it, the premise fails, and a bisection probe above the repair can raise *g* past the red head, marking it `covered`. `land` stops below it, and the probe `bisect` names verifies it against its parent, which, where the head is red, fails it and drops *g* below it. The parallel shape verifies every head against its parent and never raises past one.
- **Honest limit.** A head's scoped run stands for its full suite only as far as §The test-scope plan's mapping holds. A file a member's tests read from under another member's directory scopes that member and not the reader, and the merge cannot see it; the caller states the reader in a path map, or declares the head's run `--full`. A path under no member, or outside `--root`, is not in this limit: it is `unowned` unless a map names it. Under `--scoped-refined` it rests on the reach document as well. An entry that leaves out a path its target reads lets a head land on tests that never ran.
- **Honest limit.** A span unions its heads' paths, never their net change, so a path one head changes and a later head in the span restores counts as unowned, though the span leaves it as it was. The count errs toward a `--full` run.
- **Honest limit.** A toolchain file outside `--root` is a trigger the scope plan reads, which omits the scoped stage and so makes the head's run `full`. It reaches a scoped verification only as a path a span changes and restores, which the union above counts as unowned.
- **Honest limit.** A base `unproven` leaves the precondition to the caller; the verdict carries the status, and whether to land on it is the caller's policy. A `derived` base rests on every stack back to its `proven` one, and the verdict's `base.depth` is the count a caller bounds, or resets with a full run at the base.

**The published contracts** sit beside the test shards' on the same conventions, each served at its `/contracts/<name>/v1/`. Their goldens are rendered from one fixed four-head stack:

- `docs/contracts/test-stack-plan/v1/`:
  - `schema.json`, holding each `status`'s companions to its own: `proven` to `verdict` and `plan`, `derived` to `verdict`, `from`, `depth` and `scoped`, with `refined` allowed to it alone, `unproven` to none. A derived base's `depth` is 1 from a `proven` one and 2 or more from a `derived` one.
  - `plan.json`, with a base proven by the shard verdict contract's `full.json`; `unproven.json`; `derived.json`, over two heads above the stack verdict contract's `pass.json`'s `land`, with that verdict as the base verdict, and `derived-refined.json`, the same over that verdict as `--scoped-refined` writes it.
  - `error.json`, the error document for a `gap`, at exit 2.
  - `malformed/`: `contract-major.json`; `chain-break.json`, a `gap`; `proven-without-verdict.json`; `derived-without-depth.json`; `derived-without-scoped.json`; `derived-from-unproven.json`, a `from` outside `proven` and `derived`; `derived-proven-past-depth-1.json`; `derived-derived-at-depth-1.json`; `bisect-off-midpoint.json`.
- `docs/contracts/test-stack-verdict/v1/`:
  - `schema.json`, its `base` and probe definitions the plan schema's.
  - `pass.json`, a parallel stack every head of which passes, one by a scope plan over an empty change, the one change such a plan passes cleanly.
  - `fail.json`, a parallel stack whose second head fails: the first head lands, and the two above are `unverified`.
  - `bisect.json`, an `incomplete` bisection over an `unproven` base after one passing probe: the head below it is `covered`, `land` is `null` and `bisect` names the next probe.
  - `unowned.json`, an `incomplete` parallel stack whose second head passes a scoped run over a root its change reaches past: the first head lands, the second is `unowned` and named in `full` against the first, and the heads above it `pass`.
  - `refined.json`, the same stack whose second head instead passes a refined run and is `refined`, named in `full`.
  - `error.json`, for an evidence naming a head outside the stack, at exit 2.
  - `malformed/`: `contract-major.json`; `pass-with-first.json`; `land-above-first.json`; `land-over-covered.json`, a `land` at or above a `covered` head; `land-over-unowned.json`, the same over an `unowned` head, and `land-over-refined.json` over a `refined` one; `unowned-without-full.json`, an `unowned` head `full` does not name, and `refined-without-full.json`, a `refined` one.

A unit test in each arm's module byte-compares each golden it renders against the renderer, and holds each schema's property names and `required` sets equal to the fields its writer writes. A sibling test checks the goldens and every malformed document against the rules each schema states and the ones it cannot: the chain, the bisection midpoint, and `land`, `first` and the statuses against the judgment. Each malformed file breaks exactly its named rule, and the goldens break none. These are fixtures a test holds, never a regenerated projection, and a byte change to a golden lands with its version.

### check-evidence-baseline

Invariant: the held-constant baseline stays grammatical and honest. `checks/check-evidence-baseline.gate` declares it, with its rule in `native/src/gates/evidence_baseline.rs`. It asserts:

- **Shape** — every row is `<suite> <scenario> <status> [<slug> [reproduces-at=<rev>]]`.
- **Blocking-slug liveness** — every `fail`/`ignore` slug resolves to a live task or a permanent marker. The task source is the queue file, or `GATE_SDK_TASK_LOOKUP_CMD` where it is set (gate-sdk/SPEC.md §The task lookup command), when neither the queue nor the queue operand is opened. A closed task is stale and red: a slug present only under the `EVIDENCE_KIT_DONE_SECTION` heading, or one the command answers `closed` for. A slug the source does not know is red, and with no command and no queue file at the default path that is every slug but a permanent marker. A permanent marker is matched first and never looked up. A lookup that fails is exit 3 with no finding printed.
- **Manifest↔disk set equality** — for every suite carrying a configured scenario glob, a baseline scenario with no matching file is red, and so is a file with no baseline line.
- **Suite coverage** — every suite in `EVIDENCE_KIT_SUITES` (§Layout and configuration) carries at least one row, and every row names a suite in it.
- **Flip causation** — a row held red that passed when the iteration opened carries `reproduces-at=<rev>` naming a commit at or before the iteration-start commit.

Argument mode `$1 $2 $3` (baseline, queue, state), each defaulting to its configured value, makes the gate fixture-capable. `gate-tests/check-evidence-baseline.test.sh` covers the liveness, coverage and flip branches beyond the one good/bad pair, and the lookup command's answers and failures. The descriptor couples `knob:GATE_SDK_TASK_LOOKUP_CMD`, so an edit to a tracked wrapper re-fires the gate.

**A filed task that matches a red is not what caused it.** A regression this iteration introduced can match a red someone filed earlier, and a hold keyed on the match commits the regression as expected. So a hold on a row that passed at the iteration start (the first state-file stamp's head, lifecycle-kit/SPEC.md §The state machine) must say where the red reproduces, and that commit must be outside the iteration. The gate checks the commit's position and **not** the reproduction, so a false commit still passes. What the rule buys is that holding a regression takes a claim the diff shows, rather than a match nobody wrote down.

**The flip assertion's corpus and branches.** A flip is a `(suite, scenario)` pair that is `pass` in the baseline as committed at the iteration-start commit and `fail` or `ignore` now.

- A scenario missing from that prior baseline is never a flip: a new scenario red from the start can be a new test for an old defect, and widening to it is a separate argued change.
- A flip row with no token is red. So is any token whose `<rev>` resolves to no commit, or is neither the start commit nor one of its ancestors.
- The resolution and ancestry checks cover every token, not only flip rows. A token valid in an earlier iteration stays valid, because each iteration starts after the one before.
- The prior baseline is read from git at the start commit, by the baseline-at-a-commit read `native/src/evidence.rs` shares with §check-test-control (B). Where a designation puts the state file in another repository, the start, the tokens and the baseline resolve there (gate-sdk/SPEC.md §Layout and configuration). A path absent there makes every row new, so there are no flips, and any other git failure is fail-closed (exit 3).

**The assertion is off wherever there is no iteration-start commit**: every case lifecycle-kit/SPEC.md §The state machine lists, a clone that cannot resolve the commit included. Resolution and ancestry go off with it, while the token's shape stays a grammar check, and the clean line says which way it went. A shallow clone is one such case, so a consumer whose CI clones shallow gets the check only from the local hook.

**`EVIDENCE_KIT_SCENARIO_GLOBS` is a keyed knob, read by key** (gate-sdk/SPEC.md §The knob file). A consumer configuring no scenario glob resolves the kit default, an empty map, so its whole battery crosses the *empty* arm and a defect in the keyed read would pass it. The non-empty arm is exercised by the coverage case in this gate's own behavioral test, which is the load-bearing evidence for it.

**A scenario glob expands unpruned, because its corpus lives where the prune set points.** A suite's scenarios are its test cases, and a kit keeps those in its tests directory, which the default prune set carries (gate-sdk/SPEC.md §Layout and configuration). Every other corpus reader bounds its `**` descent by the prune set (gate-sdk/SPEC.md §The port-candidate criteria). Doing so here would drop each scenario a `**` glob reaches through that directory, and red the set-equality arm on a tree with nothing wrong in it. The cost is the race that rule exists for: a `**` glob here stats every entry of a build directory it descends into, and a build deleting one mid-walk is exit 3. A glob whose first component is literal never descends into one.

**Suite coverage is a derived obligation, not a maintained roster.** Nothing in the gate enumerates suites: the roster is the configured one, so a suite added there acquires the obligation with no edit anywhere else, and a suite removed drops it. The fail-closed rule §Baseline manifest states still catches a rowless suite going **red**. This arm closes what that rule cannot, a suite **silently ceasing to run**, and it takes both directions because that failure has two shapes:

- A suite **renamed** under a config edit leaves the new name rowless. The forward direction, a configured suite with no row, reds it.
- A suite **dropped** from the roster leaves only its rows, which nothing runs and nothing reads. The reverse direction, a row naming no configured suite, reds it, once per suite rather than per row. The fix is deleting the rows in the commit that drops the suite.

The arm is the enforcement half of §Baseline manifest's granularity rule.

**Two branches sit at the ends of that roster, and only one of them is clean.**

- A suite set that **will not resolve**, where a baseline file exists, is **fail-closed (exit 2)**: a config the gate cannot judge is not a clean run (gate-sdk/SPEC.md §Fail-closed contract).
- A consumer configuring **no** suites at all disarms the arm, both directions, at a **declared early-out**. The reverse direction goes too because `--diff-baseline` takes its suite as an argument and reads rows without consulting the roster. A consumer running it by hand with no roster reads rows this gate has nothing to compare against.

The early-out is the shape §check-evidence-manifest's no-cursor branch takes: a gate with nothing to say says so at a named branch, never by falling through a live assertion. The clean line reports the configured suite count, which tells a reader which of the two branches a green run took.

### check-evidence-manifest

Invariant: the evidence manifest is well-formed and, where lifecycle drives the tree, coupled to the stage machine. `checks/check-evidence-manifest.gate` (`precommit`, binary-dispatched). It owns three assertions:

- **(A) close-entry** — a `close` cursor requires the full green block: a `verdict=clean` line for every configured suite, dated on or after the iteration's earliest validate stamp, whatever its `origin=`. Where `EVIDENCE_KIT_MUTATION_CMD` is set, it also requires a current-key mutation line reading `mutation=clean` whose `cmd=` is the configured command's digest (§Test controls, *Surviving mutants*). Absent, another outcome, or another command's digest is one red naming which.
- **(B) grammar** — the header names a major the gate knows, and every line is that major's shape and carries the current iteration. That is v1's eight fields under a v1 header, and under a v2 header the line-kind rule, the twelve-field suite line, the nine-field control line and the seven-field mutation line, its `survivors=` `-` exactly when its outcome is `failed`. A control line is red where no suite line of its key and suite sits above it (§Evidence manifest). A foreign iteration line means the boundary truncation was skipped. The v2 header is the marker the writer writes, and the v1 header the one legacy marker the gate accepts.
- **(C) stamp-coupling** — a validate stamp demands at least one evidence line. It arms only once the cursor has advanced past `validate`, since the entry stamp legitimately precedes the suites.

A red (B) suppresses A and C. An empty cursor disarms A and C entirely, so a consumer running no lifecycle keeps only the grammar floor. The cursor is empty when the queue header names no iteration or the state file yields no stage, and an absent or unreadable file of either reads that way rather than refusing. A queue path that was set and names nothing is refused before the gate runs (gate-sdk/SPEC.md §The knob file). Both no-cursor shapes (§The evidence adapters) disarm at a *declared* early-out. An empty stage falling through two live assertions would read as a green gate in exactly the window where the gate has nothing to say.

Argument mode `$1 $2 $3` (manifest, queue, state): each positional reaches the rule as argv and overrides its knob there. The good/bad pair carries no `args` and reaches the rule through the three path knobs, the branch the production battery takes. `gate-tests/check-evidence-manifest.test.sh` covers the positional arm and owns the close-entry and stamp-coupling assertions.

**Moving a baseline row stales every evidence line recorded before the move.** A line's verdict is relative to the baseline live when its suite ran, and the manifest records that verdict rather than recomputing it. Take a known red deferred rather than fixed, its scenario moved from `pass` to a slug-carrying `fail`/`ignore`. The suite's recorded line still carries the old baseline's non-clean verdict, so (A) keeps refusing the close entry with "no clean evidence line" though the task and the row both landed. The deferral is three steps, in order, before the close entry is stamped:

1. **File the blocking task** the row will name, so the slug resolves to a live task (§check-evidence-baseline's liveness).
2. **Move the baseline row** to `fail`/`ignore <slug>`, with `reproduces-at=<rev>` where §check-evidence-baseline's flip assertion binds it, by human commit (§Baseline manifest).
3. **Re-run the suite** with `--run-validate` and commit the fresh evidence line, which the moved baseline now diffs clean.

Both gates' help text names step 3: stopping after step 2 repeats the refusal for a reason neither landed change names.

**A pre-flight entry names this gate, never its declaration path.** `LIFECYCLE_KIT_ENTRY_PREFLIGHT` (lifecycle-kit/SPEC.md §bin/enter-stage.sh) is exec'd with **no interpreter word**, so an entry's first token rides its own exec bit. A `.gate` descriptor is a non-executable data file: an entry naming one fails the exec, the non-zero exit refuses the entry, and the stage cannot be entered at all. No gate catches it, since a pre-flight entry is an ordinary shell-out that no gate's reader enumeration covers.

So every entry names `<front-end> --only <gate>`, the battery front-end's form, with `run-gates.sh` riding its own exec bit.

- The knob is not taught to resolve a name, which would be a kit-contract change to lifecycle-kit.
- A consumer-side resolver script buys nothing beside that form: `--only` resolves the same name through the same check dirs and already carries the resolution-failure obligation below.
- The form covers the consumer's whole pre-flight roster, still-shell members included. An entry naming a path breaks the day its member ports, and re-pointing it costs nothing, because the same resolution finds the path the entry held.

**Each entry's argument rides that form through a `--` separator, mandatory on every entry.** `--enter-stage` appends `<queue>` and `<state>` to every entry's argv, and `--only` would consume each appended token as a gate name. So an entry spelled without `--` refuses, whether or not it carries an argument of its own. The grammar, its single-member bound and the sole-name resolution are gate-sdk/SPEC.md §run-gates', cited rather than restated. The appended pair lands inside the forwarded argv: `check-producer-liveness` ignores every argument past the first, and this gate reads the pair as its queue and state positionals.

**A pre-flight roster reaches a gate by *declaration*, a different claim from battery membership.** An entry-hook gate can be absent from `gates.list` by design (§check-producer-liveness rules why), so a selector resolving only registry members could not express the roster at all. That is the ground for §run-gates' sole-name widening.

**Owning the front end means owning what it does with a resolution failure it did not cause.** `gate_command` has two failure signals, told apart only by its **status** (gate-sdk/SPEC.md §lib/gate.sh). One is `return 1`, for a member resolving in no check dir. The other is an `exit`, already named on stderr, for a tool error such as a `.gate` member whose binary is absent, which is 3. Both hand the caller an empty argv. A front end that reads the argv for emptiness reports *resolves in none of* over a gate that resolved and merely could not be built. That turns a *build the binary* problem into a *this gate does not exist* problem for every caller of the roster at once. So the obligation is the front end's, not the pre-flight entry's:

- keep the resolver's status rather than reading its argv for emptiness;
- name the resolves-in-no-check-dir case itself;
- on any other non-zero status, propagate the refusal **without adding a second sentence**, since the reason is already on stderr.

**The `--only` arm discharges it.** A member resolving nowhere is reported as *listed in … but resolves in none of*, and a member that resolved and could not be run as *dispatch harness error, exit 3*. One difference is real and not load-bearing at this caller: a bash front end calling `gate_command` exits **3** on an absent binary, and with the arm's own status on any other resolution failure, where the `--only` run exits with the aggregate's non-zero status. The pre-flight caller reads zero versus non-zero and nothing else, so both refuse the entry identically.

**The data-line helper is evidence-kit's own primitive, and the crate carries a same-named one that is a different rule.** `evidence::data_lines` filters comment and blank lines and nothing else. The crate's `stages::data_lines`, the lifecycle state file's reader, takes only the lines *below a `---` separator*. Bound here it would compile, pass a thin fixture, and silently drop every manifest line in a file with no separator. So the gate keeps evidence-kit's own reader (`native/src/evidence.rs`), the independence from lifecycle-kit §The evidence adapters states.

### check-test-control

Invariant: every newly baselined test is named by a test control, and every control was witnessed red before close (§Test controls). `checks/check-test-control.gate` (`precommit`, binary-dispatched, `# install: on-surface`, `# armed-by: EVIDENCE_KIT_CONTROLS`), with its rule in `native/src/gates/test_control.rs`. `on-surface` keeps `init` from registering it while `--with-gate` still can (gate-sdk/SPEC.md §The install disposition). **Enforcement takes both selections**, registering the gate and declaring a control. While `EVIDENCE_KIT_CONTROLS` resolves empty the gate asserts nothing and prints `TEST-CONTROL: clean (not applicable: EVIDENCE_KIT_CONTROLS is empty)` at exit 0, and `doctor` names it disarmed. So a registered gate never reds a consumer's new tests before it has declared one control, and a consumer that registers it and declares none is told it enforces nothing. It owns three assertions:

- **(A) declarations** — every name in `EVIDENCE_KIT_CONTROLS` resolves to a well-formed declaration, by the parser the spine refuses with, and no two controls name the same suite and scenario. The duplicate check is the gate's alone, since two controls on one scenario run and record correctly and only the obligation they discharge is ambiguous.
- **(B) new tests** — a **new test** is a baseline `pass` row present in the working baseline and absent, by suite and scenario, from the baseline at the **since commit**, and every new test must be named by a declared control.
- **(C) close-entry witness** — a `close` cursor requires, for every declared control, a current-key control line with `witnessed=red` whose `scenario=` and `assign=` are the declaration's and whose `commit=` and `cmd=` equal the line of the suite it follows. Its date window is §check-evidence-manifest (A)'s. An empty cursor disarms (C), as it disarms that gate's (A). An assignment edited after its witness reds (C) until a run witnesses the edit.

A red (A) suppresses (B) and (C).

**The since commit** is the iteration-start commit (lifecycle-kit/SPEC.md §The state machine), as the repository holding the state file resolves it and as §check-evidence-baseline reads it. Where that yields none it is `EVIDENCE_KIT_CONTROL_SINCE`, a revision the repository the baseline is read from resolves. Both are the subject tree unless a designation moves the files (gate-sdk/SPEC.md §Layout and configuration). Where both are empty, (B) is disarmed at a declared early-out and the clean line says so. The baseline at the since commit is read by the read §check-evidence-baseline's flip assertion uses (`git ls-tree`, then `git show`), one function in `native/src/evidence.rs` that takes the commit as an argument, so the module still calls no lifecycle reader. A baseline file absent at the since commit makes every row new. **Fail-closed:** a non-empty `EVIDENCE_KIT_CONTROL_SINCE` that resolves to no commit exits 2 naming the revision, and a git failure listing or reading the baseline at the since commit exits 3, never clean and never a disarm.

**Why a baselined row is what counts as new.** A baseline row is the tree's one record of a test per suite and scenario. It lands by human commit, so *added since the iteration started* is a git fact rather than a guess about a log. **Honest limit:** a test that is never baselined is invisible to (B). A consumer selecting the gate baselines the tests it means to hold, which §Baseline manifest's parser rule already asks of finer coverage.

**A control line counts only while it follows its suite's current line.** A later line for the same suite supersedes the run the control witnessed. So **an import cannot satisfy (C)** once controls are declared, since an imported suite line carries no control line (§Evidence manifest). A controlled suite whose current line was imported reds (C) until a local run witnesses its controls, though the same line satisfies §check-evidence-manifest (A).

Argument mode `$1 … $5` (baseline, since baseline, manifest, queue, state), each overriding its knob or read where non-empty; the declarations are read from the knob file alone. The since-baseline positional replaces the git read, which is how the `good/`/`bad/` pair reaches (B), because a fixture has no history. `gate-tests/check-test-control.test.sh` covers the git read, the `EVIDENCE_KIT_CONTROL_SINCE` fall-through and its unresolvable-revision exit 2, the empty-controls not-applicable line, (B)'s disarmed early-out and (C), a witness under other assignments than the declaration's among its cases.

### check-battery-roster

`checks/check-battery-roster.gate` (`precommit`, binary-dispatched). Invariant: the configured runner doc's battery-roster block holds name-set parity with `EVIDENCE_KIT_SUITES`, both directions. The suite roster is machine-owned and the doc block is a hand copy of it. This is the `check-readme-roster` fork (gate-sdk/SPEC.md §check-readme-roster) applied to the validate battery: the register stays a human-read list carrying per-line annotation prose an emitter would have to invent, and a gate holds it honest rather than generating it.

**The marker vocabulary** follows that gate's in shape. The doc wraps its register in `<!-- battery-roster:begin -->` / `<!-- battery-roster:end -->` markers, which may carry leading indentation: the scan trims surrounding whitespace before matching, since a README nests the block inside a list item. Outside the markers nothing is scanned, so the same command appearing elsewhere in the doc for a different rhetorical job neither satisfies nor violates the gate. That is why the block, not the whole doc, is the unit.

Inside the markers a **roster line** is a line whose content begins with a command word and carries one more word:

- The command word is a bare lowercase word (`bash …`, `cargo …`) or the gate binary's door. The interpreter is not part of the grammar, so a suite whose runner is not a shell script is rosterable without widening a literal each time.
- The door is any word gate-sdk's `gate_native_bin_spelled` rule returns unchanged: `./`- or `../`-led, or rooted, a drive-rooted Windows path included. That is the shape the derived fixture-suite member takes. A bare relative path is not a door, since the rule would prefix it.
- The fenced-block delimiters and any prose fail the match by starting with neither.
- A trailing `#` annotation clause is prose the gate never reads.

A suite's **documented invocation** is `EVIDENCE_KIT_RUN_<suite>` normalized by stripping a leading `env` token and any leading `VAR=value` assignments, with or without that token. The run environment is a validate-harness concern and not something a contributor types: this repo's `gates` suite runs under gate-sdk's `GATE_SDK_VERBOSE` knob, whose value that kit's SPEC owns, to emit the per-gate tails its parser reads. What remains is compared as an exact string, whitespace-collapsed on both sides so the block's annotation alignment carries no meaning.

Two assertions over the suite set versus the roster set:

- **(A) every suite is documented** — a member of `EVIDENCE_KIT_SUITES` whose normalized invocation matches no roster line is red;
- **(B) every roster line resolves to a suite** — a roster line whose command matches no suite's normalized invocation is red, so a retired suite cannot leave a stale line telling a contributor to run a command that is not a configured suite.

Each finding names the suite (A) or the command and its line (B), and the doc. A suite with no `EVIDENCE_KIT_RUN_<suite>` configured has no documented invocation to compare and is passed over: `--run-validate` already exits 2 on it, and reporting it here would send the reader to the doc to fix a config bug.

**The overlap with `check-kit-registration` assertion B is deliberate** (gate-sdk/SPEC.md §check-kit-registration). That assertion requires every kit root with tracked `gate-tests/` files to have a runner-doc line naming `<kit>/gate-tests`. Where a consumer's config derives exactly those roots into `EVIDENCE_KIT_SUITES` through `EVIDENCE_KIT_FIXTURE_SUITES`, assertion (A) here is a superset of that arm. B is kept on a dependency direction: a gate-sdk gate may not require this kit's config. gate-sdk's enforcement-map emitter reads the suite roster where a consumer has one, but an assertion cannot, having no honest verdict when it is absent. So B is the arm that survives a gate-sdk-only adoption, the more common shape. Both sections say so, each naming the other. One omission reported from both sides is a duplicate finding, not a contradiction: the two name different sets in their output, a kit root and a suite.

Config: `EVIDENCE_KIT_RUNNER_DOC` (§Layout and configuration). The positional form `check-battery-roster [runner-doc]` overrides it against a hermetic fixture tree, the sibling meta-gates' shape. There is no empty-knob valve: a consumer keeping no runner doc opts out by not registering the gate in its `gates.list`, gate-sdk's registry opt-out shape. Each of these is a misconfiguration and fail-closed, never a false clean, at exit 2 save the marker block's, which is 3 because the doc exists and does not parse:

- a configured doc that does not exist;
- a doc carrying no marker block;
- an empty suite roster;
- a non-repo cwd with no positional argument.

`gate-tests/check-battery-roster.test.sh` covers the fail-closed branches and the normalization arms beyond the one good/bad pair. It dispatches through `gate_run` rather than by script path, the invocation shape that survives a substrate move (gate-sdk/SPEC.md §lib/test-hermetic.sh).

**The suite roster and the run family are two knobs of different kinds.** `EVIDENCE_KIT_SUITES` is the roster. `EVIDENCE_KIT_RUN_*` is a **prefix family**, a resolution set the gate looks names up in and never enumerates. Enumerating it would publish `EVIDENCE_KIT_RUN_ID` as a suite, the case behind gate-sdk/SPEC.md §lib/gate.sh's rule that a prefix is a resolution set and never a roster.

### check-producer-liveness

Invariant: no stage entry while the evidence producer is still running. `checks/check-producer-liveness.gate` declares it, with its rule in `native/src/gates/producer_liveness.rs` and the two library readers it shares with the `--run-validate` arm in `native/src/evidence.rs`. It reads `EVIDENCE_KIT_LOCK_FILE`:

- **green** when the lock is absent or names a dead PID, the clean line saying so where that PID is the reader's own (§The producer-liveness lock);
- **red** when it names a live one, printing the blocking run key, so the operator can tell *wait for that run* from *reclaim a lock whose owner is gone*. On a non-unix build the red line also names the leg that answered and the reader's pid: a held reading there has three legs over two pid namespaces, and only the line can say which one a recycled id reached;
- **exit 3** when the lock cannot be read or does not parse, or the liveness probe cannot answer; the gate's own refusal of a malformed or unset knob stays exit 2. The claim publishes the record whole (§The producer-liveness lock), so an unparseable lock is corruption and never a free reading.

The descriptor couples only `knob:EVIDENCE_KIT_LOCK_FILE`: set mode's directory is the invoker's argument. A consumer's scratch directory is gitignored, so no commit stages a record for a trigger to see.

It is its own gate rather than a fourth assertion on `check-evidence-manifest`. That gate's charter is manifest *content* (the close-entry green block, the grammar, the stamp coupling), and liveness is a different class, which earns its own fixture pair.

Argument mode `check-producer-liveness [lock-file]` makes it fixture-capable and is how the entry hook points it at the lock (§lifecycle-kit integration). It is named as a gate, since the declaring substrate is not part of the grammar. Extra arguments are ignored, so the hook's trailing `<queue> <state>` argv passes through harmlessly.

**Its subject is a record, not this lock.** Any file in §The producer-liveness lock's `pid=<n> run=<key>[ handoff=<path>]` grammar is a legal subject, whoever wrote it. The second writer class is the launch-time liveness record a session places when it backgrounds a shell child (delegation-kit/SPEC.md §The delegation model). Pointed at one, this gate answers *is that producer still running* on the same exit contract, so that rule adds a reader without adding a gate. Neither its `tree=` nor its `session=` line moves a verdict here: the question is whether the producer runs, and a stage entry ranges over the whole clone.

**The pid predicate has a named caller outside the `.run` path.** `--enter-stage` classifies a linked git worktree as live or orphaned by extracting the holding process's pid from the worktree's git **lock reason** and calling this predicate on it (lifecycle-kit/SPEC.md §bin/enter-stage.sh). The record it reads is git's, not this kit's grammar, so the *gate* does not reach it. The **predicate** is shared so that how liveness is decided has one holder, and a second lifecycle surface cannot drift from this one.

- The call is in-crate and made **only when the caller's lock-reason pattern is configured**. With the pattern unset every worktree is unclassified and the predicate is never asked, so the whole of the guard sits at the call site.
- The `EPERM`-is-held reading carries over: a holder running under another uid reads **alive** rather than free.
- The accepted PID-reuse residual carries over: a recycled pid reads **live**. The worktree caller then refuses and says wait, the same fail-closed direction.

**Set mode: a directory argument quantifies that verdict over a whole record set.** Pointed at a directory, the gate reads every `*.run` file in it. That is the naming convention delegation-kit/SPEC.md §The delegation model gives the launch-time record, which makes the set a glob rather than a path a reader must be told. The per-record verdict, the exit contract and the PID predicate are the ones above and are **not re-decided**. The aggregation rule is the mode's only new decision: **exit 3 wins over red wins over green**, so one corrupt record is never averaged away by nine clean ones.

- An empty directory is green, the verdict the absent-lock case already takes.
- A directory whose records all name dead PIDs is green.
- Any live PID reds, naming **every** blocking record and run key, so a reader waits on the set rather than discovering it one entry at a time.
- Only `*.run` is read. A stray file in the same directory is not a record and its unreadability is not corruption, which is the point of giving the record a suffix.

**Set mode cannot report corruption, exit 3, over an empty record set, and a caller rests on it.** Corruption is derived **per record**, so an empty glob offers no per-record verdict to aggregate and the empty directory takes green unconditionally. A caller that observes exit 2 or 3 alongside a zero record count is therefore reading something that is **not** record corruption: the gate failed to run at all, before it read a record. A caller may branch on that without re-deriving it (delegation-kit/SPEC.md §The turn-end liveness hook is the one that does).

**The single-path mode is left exactly as it is.** `EVIDENCE_KIT_LOCK_FILE` has one path and one writer, and routing it through a directory would be the generalization that breaks the case that already works. The two modes are told apart by the argument being a directory, not by a flag: the caller already knows which it holds.

**The `.run` suffix is deliberately not `.lock`.** A lock is claimed and released by one owner and its absence means *free*: `EVIDENCE_KIT_LOCK_FILE` is one and keeps its name. A launch record is a **statement of fact left behind**, and its absence means *nothing was recorded*, never *nothing is running*. Two meanings, two suffixes.

**It belongs on the entry hook and not in a `gates.list` battery.** Its subject is a transition, *is a producer in flight right now*, where every battery member's subject is tree state. A consumer whose validate roster includes its own gate battery (this repo's does: the `gates` suite *is* the battery) would have `--run-validate` invoke this gate while holding the lock it just claimed. Every validate run would red against its own record. So the kit ships the gate registered nowhere and wired at the entry, which is also the honest reading of its argument mode: it takes the lock path because its caller is a stage entry, not a whole-tree sweep.

An entry-hook caller has to be able to name a gate registered nowhere, so the battery front-end's `--only` resolves a sole name against the check dirs rather than the registry alone (gate-sdk/SPEC.md §run-gates). The port oracle's two registry arms walk `gates.list` and never select this member, so the fixture pair and this kit's smoke stand in for the dispatch proof those arms give (gate-sdk/SPEC.md §The port-candidate criteria).

**Coverage.** The fixture pair carries the two static verdicts, a dead PID and a live one. Its `bad/` case names PID 1, the one PID a checked-in fixture can assert the liveness of on every platform. The predicate's `EPERM` reading is what makes that reliable: under the builtin's exit status alone, an unprivileged run reads init as dead and the case would silently invert. `gate-tests/producer-lock.test.sh` covers everything the pair cannot hold:

- a live PID the test itself owns, the unparseable-lock exit, and the writer-side behavior;
- set mode's four verdicts and the suffix bound. A fixture dir holds exactly one `good/` and one `bad/` case, so four verdicts and an aggregation rule between them cannot be a pair. Three of the four also need a multi-record directory, and the red case needs a live PID the pair could only reach as init.

**The dead side of any such scenario is bought with a PID no platform can issue.** `2147483646` sits above every platform's `pid_max` ceiling, so a `.run` record or a lock naming it reads dead. Nothing is spawned, and there is no race against a reaped PID being recycled. Both witnesses spell that literal: `gate-tests/producer-lock.test.sh` for the record and lock scenarios, and the compiled gate's own unit assertion for the predicate.

**On a non-unix build it is a wrapper, and the requirement lives in the library, not the gate's own text.** There the pid predicate tries the `kill -0` builtin through `bash -c` and falls back to `ps -p`. So that build's registry row declares `bash`, and `ps` for the fallback leg. Both sit on the program floor and so go uncounted. `ps` is there because it is POSIX-mandated, and the program roster's parity test requires an adopter-side spawn to sit on the floor or the probe roster (gate-sdk/SPEC.md §The program roster). Floor membership waives no refusal: the absent-`ps` refusal below stands. On unix the predicate is one `kill(2)` call and the row declares nothing. The Windows native leg that runs ahead of the two is in-process calls and spawns nothing, so the declared set is unchanged. The lock reader spawns nothing on either.

**On a non-unix build an absent `ps` refuses at exit 3.** The refusal is on the fallback leg only, because a `kill -0` that answers never reaches the program. It is a deliberate divergence from the shell form the gate ported from, not parity with it. That form read the missing program as *not alive* and printed a clean line, the *clean because the program was missing* vacuity gate-sdk/SPEC.md §Fail-closed contract exists to close. **Its cost is real and bounded**: on a machine with no `ps`, a lock naming a *dead* PID refuses rather than printing clean, because `kill -0` fails with `ESRCH` and the disambiguator is gone. That is honest, since without `ps` nothing can tell `ESRCH` from `EPERM`, and `ps` is present on busybox, macOS and every Linux.

**A port can empty a dual-held helper's caller set, and this gate's two readers are the instance.** The pid predicate and the lock reader each had a shell holder beside the compiled one for as long as `--run-validate` was a shell tool calling both. A standing cross-substrate comparison held each pair equal (§The evidence adapters), and its discriminating case was **PID 1**, which `kill -0` alone reads as dead. Porting that arm (§bin/run-validate.sh) removed the one shell consumer, so the shell forms retired and the comparison retired with them: a comparison with one holder can only skip (gate-sdk/SPEC.md §The non-gate arm). A dual holding is a statement about a caller set at a moment, not a permanent classification.

## lifecycle-kit integration

Integration is two generic knobs on lifecycle-kit's side of the seam, each naming no evidence surface in that kit. The coupling lives entirely in the consumer's config and `check-evidence-manifest`'s optional assertions.

`LIFECYCLE_KIT_BOUNDARY_TRUNCATE` lists the files `--enter-stage` truncates back to their `# contract:` header at the iteration boundary, as it resets the state file. A consumer sets it to the evidence manifest, so a new iteration starts with a manifest carrying only its contract header. That is what makes assertion (B)'s foreign-iteration test able to catch a skipped truncation.

`LIFECYCLE_KIT_ENTRY_PREFLIGHT` carries **both** of this kit's entry-side gates, at the stage keys the paragraphs below name. `--enter-stage` runs each matching entry against the candidate temp state file, the prospective stamp appended, and the live queue. It appends that `<queue> <state>` argv to whatever the entry names, and a non-zero exit refuses the entry with nothing written.

**`check-evidence-manifest` is wired at every stage key that can follow validate, `spec=`, `align=`, `build=` and `close=`**, its command naming the *gate* rather than a path, and the manifest after it: `<stage>=<name-resolving front end> check-evidence-manifest <manifest>`. §check-evidence-manifest owns the front end and the trap an entry naming a declaration path falls into. The entry's candidate cursor arms the gate's assertions *before* the stamp is written. At `close=`, assertion (A) refuses missing green evidence, pointing at `--run-validate`. At every key, assertion (C) refuses a validate stamp with no evidence line, so a validate that recorded nothing is a refusal at its successor's entry rather than an uncommittable stamp. Unwired, each is a deadlock at pre-commit: the stamp is written, and the commit that carries it reds on the same gate. Before an iteration's validate stamp the gate holds only its grammar, so the early keys cost one invocation and refuse nothing. The wiring is belt-and-braces behind the validate skill's `--run-validate` step, not a replacement for it. `scope=` is not wired: close's entry already held the iteration, and the boundary truncation empties the manifest the next scope reads.

**`check-producer-liveness` is wired at every stage key in set mode**, each entry pointed at the consumer's scratch **directory**: `<stage>=<front end> check-producer-liveness <scratch-dir>`, the same name-resolving form. The subject is any recorded producer, and any stage can leave one. A stage that ended its turn on a backgrounded `gh run watch` leaves a record no lock-pointed entry names. Two keys carry the one-producer cases: `close=`, a lead dispatching close into a still-running producer, and `validate=`, a second validate batch entering while a first batch's `--run-validate` is live. The full roster costs one gate invocation per stage entry against a directory that is usually empty. Which keys a consumer wires is config, not asserted kit behavior.

**The lock-pointed entries stay beside the set entries rather than being replaced by them.** Set mode reads `*.run` and `EVIDENCE_KIT_LOCK_FILE` keeps `.lock` (§check-producer-liveness), so the directory pass **cannot see `--run-validate`'s own lock**. Replacing the lock entries would trade the coverage set mode adds for the coverage they already had. A consumer whose producer publishes a lock keeps that lock's entry and adds the directory.

**What this wiring is honest about: it detects, and it detects late.** An orphan is found at the *next* entry, so the turns between the orphaning and that entry are already spent. If the orphan's stage is the iteration's last, no entry follows it at all. The preventing half is a before-tool-call rule (gate-sdk/SPEC.md §The hook contract) over the harm rather than the act (guard-kit/SPEC.md §The generic ruleset, guard-kit rule `git_mutation_under_producer`); this entry is the backstop behind it.

**The read-only `--simulate` mode inherits this gate with no extra wiring.** It runs every matching preflight entry, so a lead gating an expensive dispatch with a simulated entry sees a live producer. It does **not** make a dispatch rule redundant. A simulated entry remains an instantaneous read, so a producer that starts a second later is still unseen, and the gate covers only producers that claim the lock or leave a record. A lead dispatching on artifact state is still dispatching on artifact state, with one more artifact. A dispatch rule governs what the lead waits *for*; this gate narrows what survives being wrong about it.

The validate stage records evidence on a commit later than the entry stamp (assertion C's arming): the stamp proves invocation at entry, the evidence line proves the green result once the suites have run.

## Producers and consumers

- **Evidence line** (the suite line) — produced by `--run-validate` per suite verdict and by `--import-gate-run` per imported suite. Consumed by `check-evidence-manifest` (A/B/C), by every entry past validate via that gate, by the Statement writer, by the trajectory extractor through its first eight fields, by the merge-supersede rule, and by the spine's reuse read (§bin/run-validate.sh), which reads `verdict`, the date, `commit=`, `tree=` and `cmd=`. Every field has a reader:
  - iteration (A/C scoping), suite + verdict + counts (A's green-block test), sha256 (audit pinning of the producing log), date (A's stamp-ordering floor);
  - `commit=` (the Statement's subject and the import's ancestry check), `tree=` (the verify arm's tree check), `cmd=` (its command check), and `origin=` (every reader that must not mistake an imported line for a local one).
- **The control declaration** (`EVIDENCE_KIT_CONTROLS` + `EVIDENCE_KIT_CONTROL_<name>`) — produced by consumer config; consumed by the spine's control run and its assignments digest, and by `check-test-control` (A), (B) and (C), through the one declaration parser.
- **The control line** — produced by `--run-validate` per control it ran. Consumed by `check-evidence-manifest` (B) for its grammar and placement, and by `check-test-control` (C), which reads every field. It matches `control=` to a declaration and holds `scenario=` and `assign=` to it, `witnessed=` to red, the date to the window, and `commit=` and `cmd=` to the suite line it follows. The trajectory extractor skips it by its third field.
- **The since commit** — produced by the state file's first data line through the shared iteration-start reader, else by `EVIDENCE_KIT_CONTROL_SINCE`; consumed by `check-test-control` (B), through the baseline-at-a-commit read it shares with `check-evidence-baseline`. The mutation command takes it as its last argument, as the subject tree resolves it (§Test controls).
- **The survivor lines** — produced by the consumer's `EVIDENCE_KIT_MUTATION_CMD`; consumed by the spine's survivor parser, which writes the verdict output and the count.
- **The mutation line** — produced by `--run-validate` once per run whose `EVIDENCE_KIT_MUTATION_CMD` is set. Consumed by the fold, which supersedes the key's prior one, by `check-evidence-manifest` (A) and (B), and skipped by `check-test-control` and the trajectory extractor. The Statement carries no mutation field, as it carries no control field.
- **The control run's and the mutation run's exit** — produced by the spine; consumed by its caller, as the existing exit 1 is.
- **The Statement** — produced by `--run-validate` under `EVIDENCE_KIT_STATEMENT_FILE` or `EVIDENCE_KIT_STATEMENT_WRITE_CMD`, and by any outside producer that writes the published shape; consumed by `--verify-gate-run`, `--import-gate-run`, a signer, an attestation verifier or log, and the configured write command. That command takes it on stdin with the subject appended and stores it where its author chooses, a git note under the documented pair.
- **The command digest and the binding digest** — produced by the spine at each suite line and by the Statement writer; consumed by the verify arm's checks 3 and 4, and the import arm through them.
- **`EVIDENCE_KIT_STATEMENT_CMD`**, **`EVIDENCE_KIT_IMPORTED_RUNS`** and **`EVIDENCE_KIT_STATEMENT_WRITE_CMD`** — produced by consumer config; consumed by the verify and import arms, by the import arm alone, and by `--run-validate` alone, respectively. The run renders a Statement when the write knob or `EVIDENCE_KIT_STATEMENT_FILE` is set, and spawns the write command after the fold. **The store failure** it arms reaches the caller through exit 3 and the message naming the published destinations, the channel the failed rename uses.
- **The reuse read** — produced by the spine per suite `EVIDENCE_KIT_REUSE_SUITES` names. Its inputs are the suite line, from either producer, the three reuse knobs and the suite's reach member, the state file `EVIDENCE_KIT_STATE_FILE` names and `git`. Consumed by the spine's run-or-skip decision, its stdout line and the Statement's suite set.
- **`EVIDENCE_KIT_REUSE_SUITES`**, **`EVIDENCE_KIT_REUSE_IGNORE`**, **`EVIDENCE_KIT_REUSE_REACH_<suite>`** and **`EVIDENCE_KIT_REUSE_MAX_AGE_DAYS`** — produced by consumer config, else the empty defaults and no reach member. The table validator checks them, and the reuse read alone acts on them.
- **`EVIDENCE_KIT_PARALLEL_SUITES`** and **`EVIDENCE_KIT_JOBS`** — produced by consumer config or, for the count, the environment, else the empty roster and `1`. The table validator reads the count, and `--run-validate` reads both (*Suites side by side*). The second tree read they bring is the spine's own, and its readers are `tree=`'s. The group line and the serial notice are for whoever reads the run's log, and no program parses either.
- **`time=`** — produced by the parser, whether `parse-libtest-json`, `--emit parse-junit` or a consumer command. Consumed by the time budget; the diff ignores it.
- **`EVIDENCE_KIT_TIME_BUDGET_<suite>`**, **`EVIDENCE_KIT_FLAKE_RUNS_<suite>`** and **`EVIDENCE_KIT_HYGIENE_ACTION`** — produced by consumer config, else unset and `report`. Consumed by the table validator, which holds each family suffix to `EVIDENCE_KIT_SUITES`, never to the reuse subset, by `--run-validate`'s budget, re-runs and exit, and by the reuse read, which a family member excludes the suite from.
- **The hygiene readings** — produced by `--run-validate` per budgeted or re-run suite. Consumed by the run's reader through its stdout, and by the exit under `fail`. No manifest line or Statement carries one.
- **`EVIDENCE_KIT_VERIFY_REQUIRE`** — produced by consumer config or the environment; consumed by the table validator and by the verify arm's check 6. Its findings reach the caller through exit 1 and the finding lines, as checks 2 to 5 do.
- **`EVIDENCE_KIT_TREE_UNTRACKED`** — produced by consumer config or the environment; consumed by the table validator and `--run-validate`'s per-suite tree read. The `tree=` value it shapes is read by `check-evidence-manifest` for shape only, the Statement writer, and the verify and import arms, never the knob itself.
- **The blank definition** (gate-sdk/SPEC.md §run-gates) — applied by the block's producer and the schema's pattern; consumed by both arms' check 1 and by third-party schema validators.
- **The schema and the golden** (`docs/contracts/gate-run/v1/`) — produced by the commit that changes the predicate; consumed by the renderer's golden test, and by outside producers and readers through the site.
- **The `--verify-gate-run --json` document** — produced by the verify arm under `--json`; consumed by an orchestrator gating a merge or a dispatch on a Statement, which reads `verdict`, `ahead` and each suite's `tree` and `verdict`, and in tree by `gate-tests/verify-gate-run-strict.test.sh`. Its goldens (`docs/contracts/verify-gate-run/v1/`) are produced by the commit changing the renderer and consumed by the arm's golden test and by outside readers through the site.
- **The test-scope plan** — produced by `--emit test-scope-plan` at a caller's plan step, fed a metadata document the caller made at the head checkout. Consumed by that caller's dispatcher, which reads `contract`'s major, then `stages` in order. It dispatches each unit's `args`, or each of its `targets`' where it carries them, or logs the scoped stage's `omitted` reasons in their place, logs `reason` with `path` or `of`, and runs the full stage as the step that decides the run. It records the scoped stage as its own step and `unscoped` in its log. In tree, the arm's unit tests read every key.
  - `inputs.base`, `inputs.head` and `inputs.metadata` are produced by the head-commit corpus's resolution (gate-sdk/SPEC.md §The since-base corpus) and the arm's digest of the bytes it read. The caller reads them to hold the plan to the commits and the document it fed.
  - `--head` is produced by the caller, naming the commit its checkout holds, and consumed by the corpus's resolution, whose head commit feeds the changed paths, the manifest check and `inputs.head`. `--root` is produced by a caller whose workspace sits below the repository's top, and consumed by the member mapping, the path classes, the manifest check and `inputs.root`. `inputs.root` is read by `--emit test-shard-plan` into a scoped stage's `root`, `.` where absent.
  - The path map is produced by the caller, a file it keeps beside its workspace, and consumed by the arm under `--map`, which lists each use in `mapped`. `mapped` is read by `--emit test-shard-plan` into a scoped stage's `mapped`, and `inputs.map` by the caller, which holds the plan to the map it fed.
  - The reach document is produced by the caller, kept beside its workspace or generated by its toolchain, and consumed by the arm under `--reach` alone, with the metadata document's `targets`, which `cargo metadata` produces and no other arm asks for. `inputs.reach` is read by the caller, to check which document a plan was made under. A unit's `targets` are read by the caller's dispatcher and its list step, and by `--emit test-shard-plan`, which writes the unit's `package` into a scoped stage's `refined`.
  - `unscoped` and `omitted` are produced by the path classes over the corpus's changed paths, and consumed by the caller's log and its scoped step, and in tree by the unit tests and the rules test.
  - The error document is produced at exit 2 or 3 and read by the caller after the status. A refused plan never scopes, so a fault cannot shorten a run: the caller's remaining step is the full suite.
  - Its contract (`docs/contracts/test-scope-plan/v1/`) is produced by the commit that changes the renderer, landing the goldens with it. It is consumed by the module's golden and rules tests, and by outside callers through the site, who test a strict reader against `malformed/`.
- **The test-function plan** (§The test-function plan):
  - The lister's output is produced by the consumer's command under `EVIDENCE_KIT_TEST_FUNCTIONS_CMD`, and consumed by the plan arm and its `inputs.names` digest. The knob is produced by the consumer's knob file, and consumed by the plan arm, `--emit knob-roster` and the table validator.
  - The plan is produced by `--test-function-plan`. The caller's runner step reads `filter.args` and `names`; the verdict arm reads `names`; a reader holding the plan to its branch reads `inputs`. The plan module's tests read every key.
  - The scenario lines are produced by a parser arm or the consumer's own parser, and consumed by `--test-function-verdict`, whose exit status, `unrun:` and `ignored:` lines and summary the caller reads.
  - The plan arm's error document, at exit 2 or 3, follows the status the caller reads first. A plan refused names no test, so the caller's floor stays the package's whole suite.
  - The contract (`docs/contracts/test-function-plan/v1/`) lands with the commit changing the renderer, goldens and all. Both modules' tests, `gate-tests/test-function-plan.test.sh` and outside callers through the site consume it.
- **The test shards** (§The test shards):
  - The test list is produced by a caller's list step, from its own target enumeration and test listing at the head checkout, and consumed by `--emit test-shard-plan` and its `inputs.list` digest.
  - The plan is produced by the split arm. It is consumed by the caller's scheduler, which hands shard `<i>` its targets' `args` and `tests`; by each shard's result writer, which carries the plan digest; and by `--merge-test-shards`, which recomputes its assignment and judges against it. `inputs.list` and `inputs.shards` are read by the caller, holding the plan to the list it fed, and by the merge, which recomputes the assignment at `inputs.shards`. In tree, the arm's unit tests read every key.
  - The declared stage (`inputs.stage`, then the verdict's `stage`) is produced by the split from its flags and the scope plan it reads. `--merge-test-shards` checks its `head` against the results and copies it, reading an absent one on a `1.0.x` plan as `none`. `--emit test-stack-plan` reads `kind` from a base verdict. `--merge-test-stack` reads `head` and `base` as a verification's head and anchor, `kind` into its evidence, `unowned`, `root` and `mapped` into its unowned paths, and `refined` into its standing and the head's evidence. `scope` is read by the caller, which holds the plan to the scope plan it fed, as it does `inputs.metadata`.
  - The plan digest is produced by the caller, hashing the stored plan bytes as the merge does, and consumed by each shard result's `plan` and by the merge's refusal and its verdict's `plan`.
  - The shard result is produced by the caller's shard runner, one per shard, from its libtest output. The merge consumes `plan`, `head` and `shard` in its refusals, `results` as the unit outcomes and `counts` in the `count-mismatch` check. It carries `host` and `log` into the verdict's `shards` and findings, where the caller reads them to find a failed shard's log.
  - The verdict is produced by the merge and consumed by the caller's run step, which reads the exit status and `verdict`, then `failures` and `shards` for its report. In tree, the module's unit tests read every key.
  - The error documents are produced by either arm at exit 2 or 3, and read by the caller after the status. A refused merge never passes, so a fault cannot turn a run green.
  - The contracts (`docs/contracts/test-shard-plan/v1/`, `test-shard-result/v1/` and `test-shard-verdict/v1/`) land with any commit to a renderer or a reader, its goldens beside it. They are consumed by the modules' golden and rules tests, and by outside callers through the site, who test a strict reader against each `malformed/`, a writer against the result's, and a list writer's escaping against `key-escaping.jsonl`.
- **The test stack** (§The test stack):
  - The stack plan is produced by `--emit test-stack-plan`, run by the caller's train step before any head runs. The caller reads `heads` and their `parent` for the parallel shape, or `bisect` for the bisection's first round, and runs `--emit test-scope-plan --base <anchor> --head <head>` per verification. `--merge-test-stack` re-derives the chain and `bisect`, copies `base`, and reads `heads` as the stack and each head's `paths` into the unowned paths of the spans holding it. A caller auditing a `proven` base reads `base.verdict` and `base.plan`. One applying its policy to a `derived` base reads `base.status`, `base.from`, `base.depth`, `base.scoped` and `base.refined`.
  - The evidence is produced by `--merge-test-shards` per head, and by `--emit test-scope-plan` for a head with nothing to run. `--merge-test-stack` reads a verdict's `stage`, `head` and `verdict`, its `plan` into the head's evidence and the `--expect` comparison, and a scope plan's `inputs`, its scoped stage and its `no-member` entries.
  - `--scoped-unowned` and `--scoped-refined` are produced by the caller's train step, each stating a policy, and consumed by the judgment and the verdict's `unowned` and `refined`.
  - `--expect` is produced by the caller from the shard plan it would now split for a head, and consumed by the merge's refusal.
  - The stack verdict is produced by the merge. The caller's train step reads the exit status and `verdict`, fast-forwards the base to `land`, and runs `bisect` as its next round under the bisection and each `full` entry as a `--full` run. It reports `first`, `heads` and `findings`. The next stack's plan arm reads `land`, `unowned`, `refined`, `base.status`, `base.depth`, `base.scoped` and `base.refined` as a base verdict, and the caller's policy reads `base.status`, `base.depth`, `unowned` and `refined`. A reader that does not know the `refined` status still lands only to `land`. In tree, the module's unit tests read every key.
  - Either arm writes its error document at exit 2 or 3, for the caller to read once it holds the status. A refused merge never passes.
  - The contracts (`docs/contracts/test-stack-plan/v1/` and `test-stack-verdict/v1/`) land with any commit to a renderer or a reader, its goldens beside it. The modules' own tests read them, as do callers outside the tree, through the site.
- **Suite roster** (`EVIDENCE_KIT_SUITES` + `EVIDENCE_KIT_RUN_<suite>`) — produced by consumer config, with the fixture suites and their run members derived by the kit's table. Consumed by `--run-validate` (what to run), by `check-evidence-manifest` (A's green block), by `check-battery-roster` (the doc-parity compare), and by gate-sdk's enforcement-map emitter, which drops its section on an empty roster so evidence-kit stays optional. Every one of them resolves it through the crate's knob table rather than parsing the file, so a derived suite is visible to all of them with no second parse to keep in step (gate-sdk/SPEC.md §The knob file).
- **Producer-liveness lock** — produced by `--run-validate` at the claim point, which sits on the ordinary path: the validate stage runs it, and it is the only writer of the manifest. Its enabling config carries a default in the kit's table, so it resolves in every deployed configuration rather than only under a test harness. Consumed by `check-producer-liveness` through the entry-preflight hook and, with no extra wiring, by that hook's read-only simulate mode. Every field has named readers at named transitions:
  - `pid` at three: the gate at the stage-entry transition, `--run-validate` at run start on a failed claim (the refusal), and its destructor at release, compared against its own pid to answer *is this still ours*;
  - `run key` at the two transitions where a refusal line is composed, whose reader is the operator standing at that refusal choosing between waiting and reclaiming;
  - the optional `handoff=` path at a dispatched session's turn end, read by delegation-kit's turn-end hook under its `resume-wait` member (delegation-kit/SPEC.md §The turn-end liveness hook). No kit writer writes it, `--run-validate` included: its producer is a consumer's own work engine, writing it into a launch record;
  - the optional `tree=` line, read at a git mutation in the clone by guard-kit rule `git_mutation_under_producer`, and at a dispatched session's turn end by delegation-kit's turn-end hook. No kit writer writes it: its producer is whoever launches the run, a consumer's own launcher or a session;
  - the optional `session=` line when a session asks whether it can be cleared, read by context-kit's clear verdict (context-kit/SPEC.md §The clear verdict). No kit writer writes it: its producer is whoever launches the run.

  Reclaimed by the three layers §The producer-liveness lock lists.
- **Baseline line** — produced by human commits (initial seed, promotions); consumed by `--diff-baseline` (the per-scenario diff), `check-evidence-baseline` (grammar, liveness, coverage, flip causation) and `--emit baseline-claims` (the oracle lines below). Its `reproduces-at=<rev>` token is produced by a human commit too. That is a validate session's, after reproducing a red at or before the iteration-start commit, or the closing stage's, landing the row a `used` valve line owes with the commit the valve reason names. The flip assertion alone consumes it: `--diff-baseline`, `--run-validate` and `--emit baseline-claims` read fields one to three and ignore it.
- **Baseline oracle line** — produced by `--emit baseline-claims` per run of the command that names it; consumed by canon-kit's `check-measured-claim` arms A and B through a consumer's `CANON_KIT_MEASURED_CLAIMS_CMD`, which read the key and the status at each marker. The blocking slug and `reproduces-at=` are not printed, since no prose claim reads them.
- **Skip record** — produced by a consumer harness that self-skips a scenario; consumed by `--diff-baseline`. An absent file means no skips.
- **Per-suite parser override** — produced by consumer config (`EVIDENCE_KIT_PARSER_<suite>`); read by the per-suite parser resolution, and so by the parser dispatch and `--run-validate`'s effective-parser diagnostic, reaching both spine tools.
- **Scenario line** — produced by the resolved parser from the captured log; consumed by the per-scenario diff and by the evidence line's `pass=`/`fail=`/`ignore=` counts. Per-gate granularity changes the line's population, not its shape, so those readers are unchanged.
- **Truncation** — produced by `--enter-stage` at the scope boundary reading `LIFECYCLE_KIT_BOUNDARY_TRUNCATE`; consumed by assertion (B)'s foreign-iteration test, which is what makes skipping it visible.
