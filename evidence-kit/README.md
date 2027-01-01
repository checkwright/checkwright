# evidence-kit

A held-constant test baseline and a committed per-run evidence manifest for the validate stage: a stage stamp proves a stage was *invoked*, evidence-kit proves it produced its green result. The manifest is a versioned, hashable record (`# contract: evidence-manifest v2`), and a run can publish it as an in-toto Statement an attestation verifier reads, written to a file or handed to `EVIDENCE_KIT_STATEMENT_WRITE_CMD` to store outside the tree (a git-notes pair is documented in [SPEC.md §bin/run-validate.sh](SPEC.md#binrun-validatesh)), so the kit is adoptable with or without an iteration lifecycle. The problem this kit answers, by example: [evidence-kit on the site](https://checkwright.dev/evidence-kit/).

The gates: `check-evidence-baseline` (baseline grammar, blocking-slug liveness, scenario coverage, flip causation), `check-evidence-manifest` (manifest grammar and, where lifecycle drives the tree, close-entry green block + validate-stamp coupling), `check-battery-roster` (the runner doc's battery block against the suite roster), `check-test-control` (every newly baselined test names a declared control, and every control was witnessed red before close) and `check-producer-liveness` (no stage entry while the producer is still running). The tools that drive it are non-gate arms of the gate binary, reached through gate-sdk's front end: `--run-validate` (the codified spine that runs the suites, re-runs each under its declared test controls, and records evidence), `--diff-baseline` (the situational runtime diff), `--verify-gate-run` and `--import-gate-run` (judge a gate-run Statement against the tree, the first in a versioned JSON document under `--json`, with `EVIDENCE_KIT_VERIFY_REQUIRE` selecting a merge predicate's run-of-`HEAD` and every-suite-clean requirements, and record a verified one produced elsewhere), `--emit baseline-claims` (each baseline row as a `measured:` oracle line, for prose that quotes one), `--emit test-scope-plan` (a branch's tests ordered, the changed and dependent packages before the full suite, from a fed `cargo metadata` document), `--emit test-shard-plan` and `--merge-test-shards` (a caller-built test list split into N shards by a hash of each test's name, and the shards' results merged into one verdict that every listed test ran once), and `--emit test-stack-plan` and `--merge-test-stack` (a stack of single-parent heads each recorded with its changed paths, and one verification per head judged into the head the base may fast-forward to). See [SPEC.md](SPEC.md) for the full contracts.

This file ships in the installer payload; what that payload withholds, and where this page's `SPEC.md` links then resolve, is [gate-sdk/SPEC.md §Consumer payload](../gate-sdk/SPEC.md#consumer-payload).

## Install

Procedure: steps

Vendor the kit beside [gate-sdk](../gate-sdk/), which it requires, or elsewhere [with the kit set declared](../gate-sdk/README.md#quick-start), then:

1. Register the gates — add each to your `gates.list` except `check-producer-liveness`, which you wire at stage entry instead, and `check-test-control`, which the optional test-controls step selects:

   <!-- gate-roster:begin -->
   ```
   check-evidence-baseline
   check-evidence-manifest
   check-battery-roster
   check-test-control        # opt-in, with your first test control
   check-producer-liveness   # entry hook only — never gates.list
   ```
   <!-- gate-roster:end -->

   The pre-commit hook runs the gates their `# graph:` manifests trigger, read at commit; `--install-hooks` on the gate binary `GATE_SDK_NATIVE_BIN` names places both hooks in a clone once, and a gate registered later is reached with no re-install.

2. Seed the two surfaces — `.workflow/validate-baseline.txt`:

   ```text
   # contract: evidence-kit/SPEC.md §Baseline manifest — held-constant validate baseline: <suite> <scenario> <status> [<slug> [reproduces-at=<rev>]]
   ```

   and `.workflow/validate-evidence.txt`:

   ```text
   # contract: evidence-manifest v2
   ```

   (override the paths with `EVIDENCE_KIT_BASELINE_FILE` / `EVIDENCE_KIT_MANIFEST_FILE`).

3. Configure the suites — copy `templates/evidence-config.knobs` into your gates dir as `evidence-config.knobs`, naming `EVIDENCE_KIT_SUITES` (one `EVIDENCE_KIT_SUITES[] = <suite>` line each, or `EVIDENCE_KIT_SUITES[] <- EVIDENCE_KIT_FIXTURE_SUITES` for the derived fixture suites, whose run commands are derived too), an `EVIDENCE_KIT_RUN_<suite>` command per other suite, and the `EVIDENCE_KIT_PARSER` adapter (`exit-code` for a whole-suite pass/fail, `libtest` for per-test result logs, or your own log-parsing command).

4. Record evidence at validate — run `--run-validate` on the gate binary `GATE_SDK_NATIVE_BIN` names; it runs each suite, diffs the baseline, and records one evidence line per suite — written to the manifest in a single fold once the whole roster has run, so a suite needing a clean worktree may sit anywhere in it.

5. Wire `check-producer-liveness` on `LIFECYCLE_KIT_ENTRY_PREFLIGHT` rather than in `gates.list`, its command naming the lock file through a name-resolving front end rather than a path (`<stage>=<front end> check-producer-liveness <lock-file>`; [SPEC.md §check-evidence-manifest](SPEC.md#check-evidence-manifest) owns why a preflight entry names the gate), at whichever stage entries must not begin while `--run-validate` is still running. It asks whether a producer is in flight, not whether the tree is consistent, so a battery that `--run-validate` itself invokes would red every run against that run's own lock. See [SPEC.md §check-producer-liveness](SPEC.md#check-producer-liveness).

### Recording a first test run

After a `full` install, name your test command in `scripts/evidence-config.knobs`:

```text
EVIDENCE_KIT_SUITES[] = unit
EVIDENCE_KIT_RUN_unit = <your test command>
```

Add the line `unit unit pass` to `.workflow/validate-baseline.txt`, and name your work after `## Iteration:` in `TASK-QUEUE.md`. Then run `./scripts/checkwright-gates --run-validate` and commit what changed.

If the tests fail, read `.tmp/validate-unit.log`. To accept a known failure, change the line to `unit unit fail <slug>`, where `<slug>` is an open task, and run it again.

A suite runs again after every commit. To reuse a clean result, that day, across a commit to paths your tests do not read, add `EVIDENCE_KIT_REUSE_SUITES[] = unit` and an `EVIDENCE_KIT_REUSE_IGNORE[]` line for each such path, `README.md` and `.workflow` among them.

### Optional

1. Lifecycle integration — set `LIFECYCLE_KIT_BOUNDARY_TRUNCATE` to the evidence manifest so a new iteration starts from the contract header, and the manifest gate's close-entry and stamp-coupling assertions arm automatically. Then wire `check-evidence-manifest` on `LIFECYCLE_KIT_ENTRY_PREFLIGHT` at `spec=`, `align=`, `build=` and `close=`, spelled as the `check-producer-liveness` wiring spells its entries, so an entry past a validate that recorded nothing refuses instead of writing a stamp its commit cannot carry.

2. Test controls — to prove a recorded test can fail, name it in `EVIDENCE_KIT_CONTROLS` with an `EVIDENCE_KIT_CONTROL_<name> = <suite> <scenario> <VAR>=<value>` declaration whose assignments re-introduce the defect it catches, and register `check-test-control`. `--run-validate` then re-runs the suite under those assignments and records whether the test went red. To find the changed lines no test can fail on, name your mutation tool in `EVIDENCE_KIT_MUTATION_CMD`: the run hands it the since commit and fails on each survivor it prints. See [SPEC.md §Test controls](SPEC.md#test-controls).

3. Test-time hygiene — to read a suite's slow or flaky tests, set `EVIDENCE_KIT_TIME_BUDGET_<suite>` to a per-test ceiling in seconds, under a parser that emits `time=` (`--emit parse-libtest-json` for libtest's JSON form, `--emit parse-junit` for a JUnit report), and `EVIDENCE_KIT_FLAKE_RUNS_<suite>` to a number of observation re-runs. `--run-validate` prints each reading and, with `EVIDENCE_KIT_HYGIENE_ACTION = fail`, exits 1 on one. See [SPEC.md §bin/run-validate.sh](SPEC.md#binrun-validatesh).

4. Test scoping — `--emit test-scope-plan` on the gate binary plans a Rust workspace's tests for a branch from `cargo metadata`'s output: the changed packages first, then their dependents, then the full suite. State which files each test target reads in a document fed by `--reach`, and a changed package narrows to the targets that read the change, staying whole wherever the document is silent. See [SPEC.md §The test-scope plan](SPEC.md#the-test-scope-plan).

## Test

Run this arm with the gate binary `GATE_SDK_NATIVE_BIN` names, where `init` places it. In PowerShell, spell the line `./scripts/checkwright-gates <arm>` at the repository root, with `.exe` on native Windows:

<!-- fence-runnable -->
```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --run-gate-tests evidence-kit/gate-tests evidence-kit/checks
```

## License

Licensed under Apache-2.0, with the text in `LICENSE` beside this file in an installed copy and at the repository root in the source tree.
