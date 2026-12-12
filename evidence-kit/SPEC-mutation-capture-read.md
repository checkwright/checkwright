# SPEC amendment: mutation-capture-read

Pairs `mutation-capture-unread`. `--run-validate` reads the mutation command's capture through a read that turns an error into empty text, so a command exiting 0 whose log cannot be read records `mutation=clean survivors=0`. The spawn also takes no wall-clock bound, so a hung mutation tool holds the run open. The run's one write, the fold, comes after the spawn, so an operator who kills that run discards every suite's row with it.

**Direction (queue entry):** an unreadable capture records `mutation=failed`, and the spawn takes a bound knob-set as the siblings' are, or a stated reason none is owed.

**Settled here.**

- **A bound is owed.** The fold is the run's only write and follows the spawn (§Evidence manifest, *A run killed from outside*), which tells a caller to leave the spine unbounded. Only a bound inside the run turns a hung tool into a recorded `failed` with the suites' lines folded beside it.
- **The knob is `EVIDENCE_KIT_MUTATION_TIMEOUT`, positive integer seconds, empty taking the default**, the shape of gate-sdk's `GATE_SDK_MEMBER_TIMEOUT` and `GATE_SDK_BREAK_TIMEOUT`. The default is `3600`, not their `600`. A mutation run re-runs tests once per mutant, so it lasts many suite runs, where theirs bound one build or one checker. A deadline that fires on a sound run is a false `failed` at close, so the default leans long *(inferred: no consumer's mutation run time is on disk to measure)*.
- **A timeout is `failed`, exit 1**, as a non-zero exit is. The tool started, so it is no spawn failure, which stays exit 3.

**What the tree does today**, each with the probe that settled it:

- The capture read swallows its error: `grep -n 'fn read_or_empty' -A4 native/src/emit/run_validate.rs` maps a failed read to the empty string, and `mutation_run` hands that to `survivors`, which reads no line as clean.
- The spawn is unbounded: `mutation_run` calls `proc::run_to_env`, which takes no bound.
- No evidence-kit knob bounds a spawn: `grep -n 'TIMEOUT' evidence-kit/SPEC.md` prints nothing.
- The fold follows the spawn: in `native/src/emit/run_validate.rs` the `mutation_run` call precedes the `fold` call.

## What changes

### (1) An unreadable capture is `failed` {mechanical} {user-facing: the queue entry's deliverable, an unreadable capture records `mutation=failed`}

**Not yet applied.** In evidence-kit/SPEC.md §Test controls, the **The outcome** bullet becomes:

> - **The outcome** is `clean`, `survivors` or `failed`. A command that exits non-zero, cannot be spawned, outlives its bound, or leaves a capture that cannot be read is `failed`, and so is one that prints a line the grammar does not parse. Its verdict output names the cause: the exit status, the spawn error, the bound, the read error, or the first unparsed line and its number. A `failed` run records no survivor count, since a tool that broke midway reported a partial set.

In `native/src/emit/run_validate.rs`, `mutation_run` reads the log with a read whose error is the `failed` cause, naming the log path. `read_or_empty` keeps its other callers.

### (2) The spawn is bounded by `EVIDENCE_KIT_MUTATION_TIMEOUT` {design-bearing} {user-facing: the queue entry's deliverable, a bound knob-set as the siblings' are}

**Not yet applied.** In evidence-kit/SPEC.md §Test controls, the **The spawn** bullet becomes:

> - **The spawn.** After the last suite and its controls, `--run-validate` spawns the command once from the toplevel, with the **since commit** appended as its last argument. The since commit is the iteration start, else `EVIDENCE_KIT_CONTROL_SINCE`, the revision §check-test-control (B) reads, through the one reader both share. The run is bounded by `EVIDENCE_KIT_MUTATION_TIMEOUT` seconds and, on expiry, killed with every process it started. The bound is the one place a hang becomes a record, since the fold follows the spawn and a caller leaves the spine unbounded (§Evidence manifest).

The **The verdict** bullet's exit sentence stays: a timeout is `failed` at exit 1, and only a command that cannot be spawned is exit 3.

`mutation_run` adopts a bounded spawn face in `native/src/proc.rs` that leaves stdout in the log file and reports a bound expiring apart from an exit. No existing face does both, each probed at its definition. `run_bounded_capture` and its siblings return stdout in memory and delete the file, so the log and delta 1's unreadable-capture cause would be gone. `run_bounded_redirected` is the foreign run's face: it wants a stdin file, a second output file and a `Stop` grace, and its spawn catches the interrupt for that run's own stop. The build widens `proc.rs` with a face for this caller rather than building a `Command` (gate-sdk/SPEC.md §Fail-closed contract).
### (3) The knob {mechanical} {user-facing: the queue entry's deliverable, knob-set as the siblings' are}

**Not yet applied.** evidence-kit/SPEC.md §Layout and configuration:

- The `EVIDENCE_KIT_MUTATION_CMD` bullet becomes: `EVIDENCE_KIT_MUTATION_CMD` and `EVIDENCE_KIT_MUTATION_TIMEOUT` — the mutation command §Test controls spawns once per `--run-validate` (*Surviving mutants*) and the seconds bounding its run. The command defaults empty, which runs none, and is a **command knob** on `EVIDENCE_KIT_STATEMENT_CMD`'s terms. The bound is a positive integer, default `3600`, and empty takes the default. Both are plain knobs outside the five declared families.
- The validator list gains: `EVIDENCE_KIT_MUTATION_TIMEOUT` is not a positive decimal integer, an empty value having taken the default first.
- `evidence-kit/templates/evidence-config.knobs` gains a commented `EVIDENCE_KIT_MUTATION_TIMEOUT = <seconds>` line under the command's, on the template's one-`spec:`-line-per-knob shape.

§bin/run-validate.sh's declared knob roster gains `EVIDENCE_KIT_MUTATION_TIMEOUT` after `EVIDENCE_KIT_MUTATION_CMD`.

In the crate: `native/src/knobs/evidence_kit.rs` gains `Row::scalar("EVIDENCE_KIT_MUTATION_TIMEOUT", "3600").empty_takes_default()`, the form the siblings' rows take, and the validator rule; `native/src/emit/run_validate.rs`'s `KNOBS` gains the name.

## Producers and consumers

- **The `failed` outcome for a read error and for a timeout.** Producer: `mutation_run`. Consumers: the mutation line's `mutation=failed survivors=-`, read by `check-evidence-manifest`'s close-entry assertion (`native/src/gates/evidence_manifest.rs`), which already refuses a non-clean line, and the run's exit status. No value is added to the line grammar, so no reader's parse moves.
- **`EVIDENCE_KIT_MUTATION_TIMEOUT`.** Producer: the consumer's knob file, else the kit default; the validator refuses a malformed value at exit 2 at the kit's first resolution, before the claim. Consumer: `mutation_run` alone. Roster-holding readers of the knob set: the kit table and its validator, `run_validate.rs`'s `KNOBS`, §bin/run-validate.sh's declared roster, the knob-file template, and `--emit knob-roster` (derived from the table). An added knob also takes a knobs bullet on the release declaration surface (gate-sdk/SPEC.md §upgrade-smoke), below.
- **The read error's cause text.** Reader: the operator, in the verdict output.

## Existing sections updated

- `evidence-kit/SPEC.md` — §Test controls' *The outcome* bullet (delta 1) and *The spawn* bullet (delta 2); §Layout and configuration's knob bullet and validator list, and §bin/run-validate.sh's declared knob roster (delta 3).
- `native/src/emit/run_validate.rs` — `mutation_run`'s read (delta 1), its bounded spawn (delta 2), and `KNOBS` (delta 3), each with a unit test: an unreadable log and a command outliving a one-second bound each yield `failed`.
- `native/src/proc.rs` — only if no bounded face redirects stdout to a file (delta 2).
- `native/src/knobs/evidence_kit.rs` — the row and the validator rule (delta 3).
- `evidence-kit/templates/evidence-config.knobs` — the commented knob line (delta 3).
- `.workflow/release-declarations.md` — the `EVIDENCE_KIT_MUTATION_CMD` bullet under Knob changes becomes the two-knob bullet, naming the bound and its default, on the `GATE_SDK_MEMBER_TIMEOUT` bullet's model (delta 3).
- `docs/evidence-kit/SPEC.md` — the on-site mirror, regenerated with `--emit docs-mirror --write` (all deltas).

Probe for the roster: `git grep -n 'EVIDENCE_KIT_MUTATION_CMD\|read_or_empty'` over the tracked tree.

## Retired spellings

- None — this amendment adds a knob and a `failed` cause and retires no spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Merged with no information lost** — the merged section reads as one document, its grounds placed in its prose.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls evidence-kit/SPEC-*.md`).
- [ ] **Gaps filed** — cross-component gaps found during the work filed as debt.
- [ ] **Entry moved** — `mutation-capture-unread` moves to Done in a stage before the drain stage, once the battery, evidence-kit's fixtures and smoke and the crate tests are green.
