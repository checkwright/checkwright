# SPEC amendment: suite-test-time-hygiene

Pairs `suite-test-time-hygiene`. `--run-validate` diffs each suite's parsed statuses against the baseline and never retries. So a test that slowed tenfold, or one that fails one run in five, gives no signal until someone reads the logs. This amendment adds two readings over a suite run. Both are off by default and selected per suite:

- a **per-test time budget**, read from a timing field the parsed-line grammar gains;
- a **flake reading**, from re-runs that observe and never decide.

It settles the timing format first. The parsed line gains an optional `time=<seconds>` field. A new kit arm, `--emit parse-libtest-json`, maps libtest's JSON event form to it, and any other runner reaches it through a consumer parser command.

**What the tree does today**, each bullet with the probe that settled it:

- A parser maps a log to `<scenario> <pass|fail|ignore>` lines. `libtest` reads the plain `test <name> ... ok` text form, which carries no time (evidence-kit/SPEC.md §The evidence adapters; `native/src/evidence.rs`, `libtest_lines`).
- The diff reads the first two fields of a parsed line and ignores any further field, so a third field reaches no reader today (`native/src/evidence.rs`, `diff`).
- A third bare-name adapter is refused. A kit-shipped parser is an `--emit` arm, as `parse-gates-log` and `parse-smoke-log` are (evidence-kit/SPEC.md §The evidence adapters; §Layout and configuration).
- The spine "never retries, and surfaces a non-zero suite exit verbatim". A test control re-runs its suite's argv under added environment, without the pre-hook, and a control witnessing no red exits 1 while the suite's `verdict=` stays the diff's answer (evidence-kit/SPEC.md §bin/run-validate.sh; §Test controls).
- The kit has three declared families, and the evidence manifest's line kinds are the suite line and the control line (evidence-kit/SPEC.md §Layout and configuration; §Evidence manifest).
- Owner lookup: `git grep -n -i -e 'flake' -e 'time budget' -e 'exec_time' -- evidence-kit native/src` returns nothing.

## What changes

### (1) The timing field and the libtest JSON arm {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — spec first settles the consumer runner's per-test timing format, libtest's JSON form one}

**Not yet applied** — the parsed-line grammar becomes `<scenario> <pass|fail|ignore> [time=<seconds>]`, wherever §Layout and configuration and §The evidence adapters state it.

- `<seconds>` is a non-negative decimal: digits, with an optional `.` and more digits.
- A line whose third field is not of that form carries no time, and the diff reads it as it does today.
- The field is the timing format. A runner reaches it through whichever parser maps its output, so the kit names one format, not one per runner.

§Layout and configuration gains a third shipped arm after `parse-smoke-log`:

> **`parse-libtest-json`** is the value `bash gate-sdk/bin/run-gates.sh --emit parse-libtest-json`. It maps libtest's JSON event stream (`--format json`) to one scenario per test.
>
> - It reads each line that parses as a JSON object with `"type": "test"` and a terminal `event`: `ok` is `pass`, `failed` and `timeout` are `fail`, and `ignored` is `ignore`.
> - It appends `time=` from the event's `exec_time` where the event carries one, which is under `--report-time`.
> - Every other line is skipped: a `suite` event, a `started` event, and cargo's own build output interleaved in the log.
> - Like its siblings, it declares an empty knob roster and reads the log off argv. A log that does not resolve is exit 2, and one that is unreadable is exit 3.
> - A log holding no test event is no error here; `--run-validate`'s produced-no-result guard owns it.
>
> **Honest limits.** libtest's JSON form and `--report-time` are unstable options (`-Z unstable-options`), so a consumer reaches them through a toolchain that admits them. A runner with a stable machine form, nextest's or a JUnit report, reaches the same field through a consumer command. A name two test binaries share collapses to its last event, as with `libtest`.

### (2) The time budget {design-bearing} {user-facing: as delta 1 — a per-test time budget over a suite run}

**Not yet applied** — §Layout and configuration gains a family:

> - `EVIDENCE_KIT_TIME_BUDGET_<suite>` — the per-test budget, in seconds, as a positive decimal. It is a declared family with no derived member. An unset suite reads no budget.

§bin/run-validate.sh gains a paragraph after *The control run*:

> **The time budget.** For a suite with a budget, every scenario of the suite's own run whose `time=` exceeds the budget is an **over-budget** reading: `run-validate: <suite> <scenario> over budget: <time>s > <budget>s`. A budgeted suite whose parsed lines carry no `time=` at all reads `run-validate: <suite> no timing under EVIDENCE_KIT_TIME_BUDGET_<suite>`. So a budget never passes silently over a parser that cannot time. The budget is a per-test ceiling. It is not a trend, so a consumer sets it with the slowest machine that runs the suite in mind.

### (3) The flake reading {design-bearing} {user-facing: as delta 1 — a flake reading over a suite run}

**Not yet applied** — §Layout and configuration gains a family:

> - `EVIDENCE_KIT_FLAKE_RUNS_<suite>` — the number of observation re-runs, a positive integer. It is a declared family with no derived member. An unset suite is not re-run.

§bin/run-validate.sh gains a paragraph after the time budget:

> **The flake reading observes; it never retries.** A suite with a re-run count is spawned that many more times straight after its own run and before its controls. Each re-run uses the suite's resolved argv and environment, and the pre-hook does not run, as for a control. Each re-run's log is `validate-<suite>.rerun-<k>.log` under the tmp dir, parsed by the suite's effective parser.
>
> - A scenario whose status differs across the runs is **flaky**: `run-validate: <suite> <scenario> flaky: <status>,<status>,…`. The statuses are listed in run order, and an unobserved scenario reads `absent`.
> - The suite's `verdict=`, its baseline diff, its counts and its log digest are the **first run's** alone. A re-run that passes never clears a first run that failed, which is what *never retries* holds.
> - The produced-no-result guard holds for a re-run as for its suite.
> - The budget reads the first run's times.
>
> **Cost.** Each re-run is a whole suite run, so a consumer observing a slow suite declares a narrower one, as §Test controls advises.

The spine paragraph's *never retries* re-phrases to name the flake reading as an observation (see Retired spellings).

### (4) The action and the exit {design-bearing} {user-facing: as delta 1 — the lead's policy-as-choice: off, report or fail selectable, default report}

**Not yet applied** — §Layout and configuration gains:

> - `EVIDENCE_KIT_HYGIENE_ACTION` — `report` or `fail`, default `report`: what an over-budget, no-timing or flaky reading does. Under `report` the reading prints in the verdict output and the exit is unchanged. Under `fail` any such reading exits 1, as a control witnessing no red does.

The selectable set is three settings: off (no family member set), `report` and `fail`. The exit contract's verdict bullet gains the `fail` reading. The readings write no manifest line and enter no Statement. A hygiene field is a minor addition to each when a reader asks for one, as §Test controls says of the predicate.

The table validator refuses each of the following at exit 2, before the claim:

- a budget that is not a positive decimal;
- a re-run count that is not a positive integer;
- an action that is neither word;
- a member of either family whose suffix names no suite in `EVIDENCE_KIT_SUITES`, since a mistyped suite would otherwise arm nothing.

The declared-families sentence and the arm's roster grow to five families, and `--run-validate`'s declared knob roster gains the three names.

**This repo binds none of the three.** Its native crate suite runs on the stable toolchain under `exit-code`, so it has no time to read. Its fixture suites are one scenario per suite. So the default is its binding.

### (5) The cases {design-bearing}

**Not yet applied:**

- **The arm's unit tests:**
  - each terminal event's status;
  - `exec_time` present and absent;
  - interleaved non-JSON lines and non-test events skipped;
  - a malformed JSON line skipped.
- **The validator's tests** refuse each malformed value and the unknown suite suffix.
- **`evidence-kit/gate-tests/hygiene-readings.test.sh`** drives `--run-validate` against a scratch tree. Its suite is a script that prints parsed-form lines with `time=`, and a counter file makes one scenario alternate between pass and fail. The test holds:
  - an over-budget reading;
  - the no-timing reading under a parser that emits none;
  - the flaky reading;
  - the first run's `verdict=` unchanged by a passing re-run;
  - exit 0 under `report` and exit 1 under `fail`.
- **`evidence-lib.test.sh`** gains a case: a parsed line carrying `time=` diffs as one without it.

## Producers and consumers

- **`time=`.** Producer: the parser, whether `parse-libtest-json` or a consumer command (delta 1). Consumer: the budget (delta 2). The diff ignores it.
- **The two families and the action.** Producer: the consumer's knob file (deltas 2 to 4). Consumers: `--run-validate`, and the table validator.
- **The readings.** Producer: `--run-validate` (deltas 2 and 3). Consumer: the run's reader, and the exit under `fail` (delta 4).
- **Point 2, roster-holding readers.** The knob roster, the declared-families sentence, `--run-validate`'s declared roster and exit contract, and the shipped-arm list (all deltas). Roster probe: `git grep -n -e 'three declared families' -e 'Three of the names' -e 'parse-smoke-log' -e 'pass|fail|ignore' -- evidence-kit/SPEC.md`.
- **Point 5, narrowing.** None: every reading is off until a family member is set. A suite carrying a budget or flake member is excluded from the spine's reuse read (evidence-kit/SPEC.md §bin/run-validate.sh), so its readings are always taken from a run, a lead decision; this amendment's merge adds that condition to the read's list, which landed without it.
- **Point 6, every member.** The readings attach to `--run-validate`, the one spine that runs suites. `--diff-baseline` is left out. Its argv names logs, not runs, so it cannot re-run, and its one functional caller is a CI leg that reads the exit status alone. A budget over a CI log is a later minor change. The `libtest` text adapter is left out: the `<Ns>` suffix it would read needs the same unstable `--report-time` the JSON form does, and the JSON form is the machine one.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `evidence-kit/SPEC.md` §Layout and configuration — the grammar, the arm, the two families, the action, and the families sentence (deltas 1 to 4).
- `evidence-kit/SPEC.md` §The evidence adapters — the parsed-line grammar (delta 1).
- `evidence-kit/SPEC.md`'s two-arm sentences (under *Suite granularity is a floor*, "The kit ships two parser arms … Both declare", and the adapter-refusal paragraph's naming of the two arms) and §Producers and consumers (the time reading, the two families and the action) (deltas 1 to 4); `gate-sdk/SPEC.md`'s empty-roster paragraph naming `--emit-parse-gates-log` and `--emit-parse-smoke-log` (delta 1); `evidence-kit/README.md`'s optional-feature steps (delta 4).
- `evidence-kit/SPEC.md` §bin/run-validate.sh — the budget and flake paragraphs, the re-phrased spine sentence, the exit contract and the declared roster (deltas 2 to 4).
- `native/src/emit/parse_libtest_json.rs`, `native/src/emit/mod.rs` — the arm and its row (delta 1).
- `native/src/emit/run_validate.rs`, `native/src/evidence.rs` — the readings and the re-runs (deltas 2 to 4).
- `native/src/knobs/evidence_kit.rs` — the rows and the validator (delta 4).
- `evidence-kit/gate-tests/hygiene-readings.test.sh`, `evidence-kit/gate-tests/evidence-lib.test.sh` — the cases (delta 5).
- `scripts/evidence-config.knobs` — unchanged: this repo binds none of the three. <!-- update-target-exempt: the default is the binding -->
- `docs/evidence-kit/SPEC.md` — the generated mirror (deltas 1 to 4).

## Retired spellings

- `**The three declared families**` — five families (delta 4).
- `Three of the names are the kit's declared families` — the run-validate roster sentence (delta 4).
- `The spine never edits the baseline, never retries` — re-phrased to name the flake reading as an observation (delta 3).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — each reading names the scenario and the knob, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's battery and evidence-kit's suite run green.
- [ ] **Entry moved** — `suite-test-time-hygiene` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
