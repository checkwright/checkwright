# SPEC amendment: validate-reuses-ci-verdicts

Pairs `validate-reuses-ci-verdicts`. A validate run re-runs every configured suite, including those a CI run just judged on the same content. The pieces to carry a CI verdict into the manifest already exist: a CI run of `--run-validate` renders a gate-run Statement, and `--import-gate-run` records its suites as `origin=imported` lines after checking the command, the commit and the tree. What is missing is the skip: the spine never asks whether a suite's recorded verdict already covers the tree it is about to run on. This amendment adds that question as an opt-in **reuse** read, keyed on the tree: a suite the consumer names is skipped when its line under the current run key is clean, ran the same command, and ran at a commit whose content equals `HEAD`'s outside the paths the consumer declares volatile. It binds this repo's CI to produce the Statements.

**What the tree does today**, each bullet with the probe that settled it:

- The spine runs every configured suite and supersedes each suite's prior line under the run key; nothing reads a prior line before a suite runs (evidence-kit/SPEC.md §bin/run-validate.sh, the three steps; §Evidence manifest, *The spine touches this file only after its last suite has run*).
- `--import-gate-run` checks shape, subject ancestry, binding, command digest and `tree=clean`, then records `origin=imported` lines under the current run key; it is off unless `EVIDENCE_KIT_IMPORTED_RUNS = accept` (§import-gate-run). This repo binds neither that knob nor any Statement knob (`grep -n 'STATEMENT\|IMPORTED' scripts/evidence-config.knobs`).
- The close-entry assertion takes a `verdict=clean` line per configured suite, dated on or after the iteration's earliest validate stamp, whatever its `origin=` (§check-evidence-manifest, assertion A).
- CI runs the battery, the fixture suites and the guard tests in the `gates` job as plain steps, and `--installer-smoke` on each install-smoke leg; no job runs `--run-validate` or writes a Statement (`grep -n 'run-gates.sh' .github/workflows/gates.yml`).
- An indexed knob takes no environment override; the local overlay outranks the tracked file, and its locator `EVIDENCE_KIT_LOCAL_KNOB_FILE` is read from the environment (gate-sdk/SPEC.md §The knob file, *Where a static knob resolves from*).
- `GATE_SDK_VERDICT_STORE` keys the battery's per-gate verdicts on a tree, the tool version and the gate set, and is environment-only (gate-sdk/SPEC.md §run-gates).
- The validate entry's stamp commit changes `.workflow/WORKFLOW-STATE.txt`, so the commit validate runs at never has the tree a pre-validate CI run judged (lifecycle-kit/SPEC.md §bin/enter-stage.sh, the stamp commit).

## What changes

### (1) The reuse read {design-bearing} {user-facing: the entry's operator authorization, 2026-12-01 — key each suite verdict on the tree and let `--run-validate` accept a green CI verdict for an identical tree — and the lead's policy-as-choice constraint, reuse off by default}

**Not yet applied** — §bin/run-validate.sh's step 2 re-phrases: per suite, the spine first asks the reuse read, and runs the suite only where it answers no. A paragraph follows the step list:

> **A suite may be reused instead of run.** Where `EVIDENCE_KIT_REUSE_SUITES` names the suite, the spine reads the manifest's line for it under the current run key, local or imported, and reuses it when all of these hold: its `verdict` is `clean` and its `tree` is `clean`; its `cmd=` equals the suite's command digest as this tree resolves it; its `commit=` is `HEAD` or an ancestor of it; `git diff --quiet <commit> HEAD -- . ` with one `:(exclude)<pathspec>` per `EVIDENCE_KIT_REUSE_IGNORE` element exits 0, and the tracked worktree reads clean, so the content the suite would run on is the content that line judged outside the declared paths; its date is the run's date; no `EVIDENCE_KIT_CONTROLS` entry names the suite, since an imported line carries no control line and a reused one would leave the control unwitnessed; and no `EVIDENCE_KIT_TIME_BUDGET_<suite>` or `EVIDENCE_KIT_FLAKE_RUNS_<suite>` member names it (SPEC-suite-test-time-hygiene.md), since a reused suite runs nothing and its readings would be absent or never taken, which is a lead decision. A reused suite is no suite the run covered, so step 3's "one evidence line per suite" re-phrases to one per suite that ran: its line stays where it is, it adds no line to the batch, it is left out of the run's Statement, and the run prints `run-validate: <suite> reused — clean at <short-commit>, content equal outside EVIDENCE_KIT_REUSE_IGNORE`. A run whose every suite is reused renders no Statement and says so on stderr, since a Statement with no suite is no run.

> **Why the tree and not the commit.** A verdict is about the content a suite ran on, and the commit validate runs at is never the commit CI ran at: its own entry stamp is a commit. Equal content outside a declared set is the narrowest key that survives that stamp. The declared set is the consumer's statement that the reused suites do not read those paths, a claim the kit cannot check, so it ships empty and an empty set keys on identical content.

> **Why the manifest and not the verdict store.** `GATE_SDK_VERDICT_STORE` holds per-gate battery verdicts keyed on a tree, a different subject on a different record. The suite's line is already the record every reader of validate's evidence reads, and an imported line already says where it came from.

**Honest limit.** The date condition is conservative: a CI run dated the day before the run is not reused though assertion A might accept it, and the suite re-runs. The command digest binds the argv and not the host or the environment, so a CI verdict reused here was judged on CI's host; that is the reuse the knob selects, and `origin=imported` keeps it visible.

### (2) The knobs {mechanical} {user-facing: as delta 1 — the reuse a consumer selects, off by default}

**Not yet applied** — §Layout and configuration gains two rows after `EVIDENCE_KIT_IMPORTED_RUNS`:

> - `EVIDENCE_KIT_REUSE_SUITES` (array, default empty): the suites the spine may reuse instead of run (§bin/run-validate.sh). Empty reuses nothing.
> - `EVIDENCE_KIT_REUSE_IGNORE` (array of git pathspecs, default empty): the paths whose difference between a line's commit and `HEAD` does not stop a reuse. Empty requires identical content.

`native/src/knobs/evidence_kit.rs` gains both, and the spine's declared knob roster names both. A `EVIDENCE_KIT_REUSE_SUITES` element outside `EVIDENCE_KIT_SUITES`, and a `EVIDENCE_KIT_REUSE_IGNORE` element that is no valid pathspec, is refused at exit 2 by the knob validator, as the suite list's own members are (evidence-kit/SPEC.md §Layout and configuration, the validator list). §Producers and consumers gains the reuse read as a consumer of the suite line.

### (3) The cases {design-bearing}

**Not yet applied** — unit tests in `native/src/emit/run_validate.rs` over a scratch repository: a clean line at `HEAD` is reused; a line one commit behind whose commit touched only an ignored path is reused; one whose commit touched another path runs; a `cmd=` mismatch, a `tree=modified` line, a `new-failures` line, an earlier date, a suite outside `EVIDENCE_KIT_REUSE_SUITES` and a suite with a declared control each run; an empty `EVIDENCE_KIT_REUSE_SUITES` runs every suite and reads no line. `evidence-kit/smoke/install.sh` gains one end-to-end case: a run, a commit touching only an ignored path, a second run reporting the suite reused and the manifest byte-identical.

### (4) This repo's binding {design-bearing} {user-facing: as delta 1 — the operator authorization to accept a green CI verdict for an identical tree}

**Not yet applied** —

- `scripts/evidence-config.knobs` binds `EVIDENCE_KIT_IMPORTED_RUNS = accept`, `EVIDENCE_KIT_REUSE_IGNORE[] = .workflow/` and `EVIDENCE_KIT_REUSE_IGNORE[] = TASK-QUEUE.md`, the two paths validate's own stamps and Done moves write, and `EVIDENCE_KIT_REUSE_SUITES` naming the suites CI runs below. `gates` is never named: the battery reads both ignored paths.
- `.github/workflows/gates.yml`'s `gates` job replaces its fixture-suite and guard-test steps with one `--run-validate` whose `EVIDENCE_KIT_LOCAL_KNOB_FILE` points at an overlay the step writes, naming the fixture suites and `guard_tests`, the suites that job already runs, and an `EVIDENCE_KIT_STATEMENT_FILE` under the runner's temp directory; the job uploads the Statement as the artifact `gate-run-gates`. The `x86_64-unknown-linux-gnu` install-smoke leg runs its smoke the same way for `installer_smoke` and uploads `gate-run-installer-smoke`; under the `macos-legs-non-blocking` amendment (SPEC-macos-legs-non-blocking.md) that leg lives in the called platform workflow, and this step moves with it unchanged. Where this amendment lands first, the step sits in `gates.yml` and moves at that one's landing. An overlay's indexed `EVIDENCE_KIT_SUITES` replaces the tracked value whole (`EVIDENCE_KIT_LOCAL_KNOB_FILE=<overlay naming one suite> checkwright-gates --emit-knob-values EVIDENCE_KIT_SUITES` prints that suite alone).
- `scripts/ci-gate-run.sh` prints, one per line, each Statement artifact of the `gates` run for a commit, its operand, fetched with `gh run download`. `.claude/commands/validate.md`'s suites binding re-phrases, in the order a lead decision settled so that validate still runs beside CI (lifecycle-kit/SPEC.md §The state machine, the handed-forward read of the `validate-concurrent-with-ci` amendment, lifecycle-kit/SPEC-validate-concurrent-with-ci.md): first run the suites CI does not run, through an `EVIDENCE_KIT_LOCAL_KNOB_FILE` overlay naming them, while the push's run is still going; then, once that run is read, import each Statement with `--import-gate-run -`, commit the import (it writes the tracked manifest, and the reuse read requires a clean tracked worktree), then run `--run-validate`, which reuses each line the import or the first run recorded and runs nothing twice. `EVIDENCE_KIT_REUSE_SUITES` names the CI-run suites and the local-only ones for that reason.

## Producers and consumers

- **The reuse read.** Producer: the spine (delta 1). Inputs: the suite line (producers: `--run-validate`, `--import-gate-run`), the two knobs (delta 2), `git`. Consumers: the spine's run-or-skip decision, its stdout line, the Statement's suite set (delta 1).
- **`EVIDENCE_KIT_REUSE_SUITES`, `EVIDENCE_KIT_REUSE_IGNORE`.** Producer: the consumer's knob file, else the empty defaults (delta 2). Consumer: the reuse read alone.
- **The CI Statements.** Producers: the `gates` job and the Linux install-smoke leg (delta 4). Consumers: `scripts/ci-gate-run.sh`, then `--import-gate-run` (delta 4).
- **Point 2, roster-holding readers.** The spine's step list and knob roster, the kit's knob table, §Producers and consumers, the validate binding and the CI jobs (all deltas). Roster probe: `git grep -n -e 'EVIDENCE_KIT_IMPORTED_RUNS' -e 'declared knob roster' -e 'run-gate-tests' -- evidence-kit .claude .github scripts`.
- **Point 5, narrowing.** None by default: an empty `EVIDENCE_KIT_REUSE_SUITES` reads no line and runs every suite. The reuse covers only suites CI already runs: `index_tests` and `native_crate` are not moved into the `gates` job, since this iteration exists to cut CI wall-clock and cargo there is out (a lead decision), so they stay local-only and run in validate's first run. Under a binding, a reused suite is no longer re-run; assertion A still reads its line, so a reused verdict red at close is impossible by construction (it was clean to be reused).
- **Point 6, every member.** The read ranges over every configured suite, each asked through the same condition; a suite with a declared control is excluded by name in the condition rather than by convention.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `evidence-kit/SPEC.md` §bin/run-validate.sh — step 2, step 3's per-suite evidence line, the reuse paragraph, the grounds and the knob roster (delta 1).
- `evidence-kit/SPEC.md` §Layout and configuration — the two rows (delta 2).
- `evidence-kit/SPEC.md` §Producers and consumers — the reuse read (delta 2).
- `native/src/emit/run_validate.rs` and the kit's knob table — the read, the rows and the cases (deltas 1 to 3).
- `evidence-kit/smoke/` — the end-to-end case (delta 3).
- `scripts/evidence-config.knobs`, `.github/workflows/gates.yml`, `scripts/ci-gate-run.sh`, `.claude/commands/validate.md` — this repo's binding (delta 4).
- `evidence-kit/SPEC.md` §import-gate-run — unchanged: it records the lines the read reuses. <!-- update-target-exempt: the import is the read's producer, unchanged -->
- `evidence-kit/SPEC.md` §check-evidence-manifest — unchanged: assertion A reads a reused line as any line. <!-- update-target-exempt: reads lines whatever their origin -->
- `docs/evidence-kit/SPEC.md` — the generated mirror (deltas 1 and 2).

## Retired spellings

- None — the step list and the validate binding are re-phrased in place, and no name, field or knob is removed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the spine's reuse line names the knob, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's `gates` run uploads `gate-run-gates`; this iteration's validate imports it and its `--run-validate` prints a reused line for each suite CI judged.
- [ ] **Entry moved** — `validate-reuses-ci-verdicts` moves to Done at the drain stage, its tag carrying `[drain-exempt:]` for the handed-forward read its own deployment needs, or before it where the build session waits for the run.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
