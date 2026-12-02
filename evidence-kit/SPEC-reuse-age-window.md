# SPEC amendment: reuse-age-window

Pairs `run-validate-reuse-age-knob`. `--run-validate` reuses a suite's line only when the line is dated the run's own day. Content equality, the command digest and the ancestor test already carry the contract, so a validate crossing midnight re-runs every suite a still-valid line covers. This amendment adds `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS`, an age window in days, `0` by default, which keeps today's behaviour. It also bounds every window by the floor §check-evidence-manifest's close-entry assertion reads, so a reused line is never one the close entry would refuse.

**What the tree does today**, each bullet with the probe that settled it:

- The reuse read compares the line's date field with the run's date: `f[7] == r.today` in `native/src/emit/run_validate.rs`, the date from `kpi::today_iso`. evidence-kit/SPEC.md §bin/run-validate.sh lists the condition *its date is the run's date*, and its honest limit names the day-before CI line that is not reused.
- Assertion (A) of §check-evidence-manifest requires, at a `close` cursor, a clean line per suite dated on or after the iteration's earliest validate stamp, read by `evidence::earliest_validate` (`native/src/gates/evidence_manifest.rs`). A cursor-less consumer disarms it.
- A reused line stays where it is with its own date (§bin/run-validate.sh), so (A) reads the reused line's date, not the run's.
- `native/src/emit/kpi/mod.rs` holds a private `civil_days`, which reads an ISO day as a day count.
- `git grep -n REUSE_MAX_AGE` finds no knob.

## What changes

### (1) The age window {design-bearing} {user-facing: the entry's deliverable, a consumer-selectable window named `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS`, defaulting to today's same-day behaviour, and bounded by the close-entry floor}

**Not yet applied** — §bin/run-validate.sh's reuse condition *its date is the run's date* is rewritten:

> - its date is no later than the run's date and at most `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS` days before it, and, where the cursor yields the iteration's earliest validate stamp, no earlier than that stamp's date, the floor assertion (A) of §check-evidence-manifest reads;

The honest limit's sentence *The date condition is conservative …* is rewritten:

> The date condition is conservative at its default. With `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS` at `0`, a CI line dated the day before the run is not reused, and the suite re-runs. A wider window reuses it, but never below assertion (A)'s floor, since a reused line (A) refuses would cost the close entry a suite the run could have covered. Where the cursor yields a floor, the window past it only bites where validate's own runs cross midnight, and with no cursor the window alone bounds it.

§Layout and configuration gains a knob bullet after `EVIDENCE_KIT_REUSE_IGNORE`:

> - `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS` (non-negative integer, default `0`): how many days before the run's date a reused line may be dated (§bin/run-validate.sh). `0` reuses a line of the run's own date alone.

The table validator's refusal list gains: *`EVIDENCE_KIT_REUSE_MAX_AGE_DAYS` is not a non-negative decimal integer.*

This repo leaves the knob at `0`.

### (2) The read {mechanical}

**Not yet applied** — `civil_days` becomes `pub(crate)`. `Reuse` gains the window and the floor: the window from the knob table, the floor from `evidence::earliest_validate` over the state file `EVIDENCE_KIT_STATE_FILE` names, the file assertion (A) reads, empty where the cursor yields none. `run_validate.rs`' `KNOBS` roster and its `config()` read neither the state file knob nor the window today, so both join them, and §bin/run-validate.sh's declared knob roster in evidence-kit/SPEC.md gains both. The date compare reads both days through `civil_days`, and an unparseable line date is a condition unmet. `native/src/knobs/evidence_kit.rs` gains `Row::scalar("EVIDENCE_KIT_REUSE_MAX_AGE_DAYS", "0")` and its validator line.

### (3) The cases {mechanical}

**Not yet applied** — the reuse unit test in `run_validate.rs` gains rows: at `0`, a line dated the day before is not reused; at `1`, it is, and one dated two days before is not; a line dated after the run's date is not; a line dated before a set floor is not, under any window. The validator's unit test gains a refused `-1` and `x`. The shell case of the reuse read is `evidence-kit/smoke/install.sh`' same-day reuse assertion, which keeps asserting the default. The unit rows above are the case per value, since a windowed line needs a dated line the smoke does not stage.

## Producers and consumers

- **`EVIDENCE_KIT_REUSE_MAX_AGE_DAYS`.** Producer: the consumer's knob file (delta 1). Consumer: the reuse read (delta 2).
- **The floor.** Producer: `evidence::earliest_validate`, unchanged. Consumers: assertion (A) and now the reuse read (delta 2).
- **Point 2, roster-holding readers.** The knob table and the SPEC's knob roster, read by `check-knob-citation` and `check-knob-default-coupling`. §Producers and consumers' reuse-knob bullet names the knobs the reuse read acts on, and gains this one. Roster probe: `git grep -n -e EVIDENCE_KIT_REUSE_IGNORE -- evidence-kit native/src`.
- **Point 5, narrowing.** None at the default: a line of the run's own date never predates a validate stamp already written. Under a wider window, the floor refuses a reuse (A) would refuse at close, and the suite runs.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `evidence-kit/SPEC.md` §bin/run-validate.sh — the date condition and the honest limit (delta 1).
- `evidence-kit/SPEC.md` §Layout and configuration — the knob bullet and the validator's refusal (delta 1).
- `evidence-kit/SPEC.md` §Producers and consumers — the reuse knobs bullet, and *The reuse read*'s inputs sentence, `the two reuse knobs and git`, which gains the window and the state file (delta 1).
- `evidence-kit/SPEC.md` §bin/run-validate.sh — the declared knob roster gains the window and `EVIDENCE_KIT_STATE_FILE` (delta 2).
- `native/src/emit/run_validate.rs` and `native/src/emit/kpi/mod.rs` — the read, its `KNOBS` roster and `config()`, and the day reader (delta 2).
- `native/src/knobs/evidence_kit.rs` — the row and the validator (delta 2).
- `native/src/emit/run_validate.rs`' reuse unit test and `native/src/knobs/evidence_kit.rs`' validator test — the cases (delta 3).
- `.workflow/release-declarations.md` — a knobs bullet (delta 1).
- `docs/evidence-kit/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- `its date is the run's date`, the reuse condition, becomes the windowed condition (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the validator's refusal names the knob and the value.
- [ ] **Merged with no information lost** — the condition and the honest limit are rewritten, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `run-validate-reuse-age-knob` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
