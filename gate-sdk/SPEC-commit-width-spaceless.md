# SPEC amendment: commit-width-spaceless

Pairs `commit-width-every-line`. `check-commit-subject`'s body width bound skips a line holding no space, since a URL or a path cannot be wrapped. An adopter's own check judges every line, so the gate cannot replace it. This amendment adds `GATE_SDK_COMMIT_WIDTH_SPACELESS`, a two-value knob. `skip`, the default, keeps today's skip, and `judge` bounds a spaceless body line like any other.

**What the tree does today**, each bullet with the probe that settled it:

- `width_findings` in `native/src/gates/commit_subject.rs` skips a body line holding no space. The unit test `each_skipped_kind_of_line_is_not_judged` holds the skip beside the trailer, comment and scissors skips.
- gate-sdk/SPEC.md §check-commit-subject lists the four skipped kinds of body line. `git grep -n SPACELESS` finds no knob.

## What changes

### (1) The spaceless setting {design-bearing} {user-facing: the lead's ruling on the entry, 2026-12-02 — off by default, today's skip the default}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains a knob bullet after `GATE_SDK_COMMIT_BODY_WIDTH`:

> - `GATE_SDK_COMMIT_WIDTH_SPACELESS` (default `skip`): whether the body width bound skips a line holding no space (`skip`) or judges it (`judge`). Any other value refuses at exit 2, naming the knob (§check-commit-subject).

§check-commit-subject's second skipped kind is rewritten:

> - **A line holding no space, under `GATE_SDK_COMMIT_WIDTH_SPACELESS=skip`, the default**, since a URL or a path cannot be wrapped. Under `judge` such a line is bounded like any other, for a consumer whose convention moves a long URL to a reference line rather than exempting it.

The knob changes nothing while `GATE_SDK_COMMIT_BODY_WIDTH` is empty. The subject bound has no spaceless skip, so the knob does not reach it. This repo binds `GATE_SDK_COMMIT_WIDTH_SPACELESS = skip` in `scripts/gate-sdk-config.knobs`, beside its two empty widths.

### (2) The reader {mechanical}

**Not yet applied** — the knob is a scalar row in `native/src/knobs/gate_sdk.rs`, default `skip`, `empty_takes_default`. The gate reads it into its bounds beside the two widths, in both modes, and `width_findings` applies the spaceless skip only under `skip`. A value outside the two refuses before any line is judged. The width help names the third knob.

### (3) The cases {mechanical}

**Not yet applied** — the pair stays on `skip`, now bound in its knob files. `check-commit-subject.test.sh` gains a `judge` case where a spaceless body line over the bound reds, and a refusal of `x` at 2. The unit test of the skipped kinds gains the `judge` row.

## Producers and consumers

- **`GATE_SDK_COMMIT_WIDTH_SPACELESS`.** Producer: the consumer's knob file, overlay or environment (delta 1). Consumer: `check-commit-subject`, in hook and range mode (delta 2). The adopter that asked binds `judge`.
- **Point 2, roster-holding readers.** The knob table and the SPEC's roster, read by `check-knob-citation` and `check-knob-default-coupling`. Roster probe: `git grep -n -e GATE_SDK_COMMIT_BODY_WIDTH -- gate-sdk/SPEC.md native/src scripts`.
- **Point 5, narrowing.** None: `judge` widens the judged lines, and `skip` is today's.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §check-commit-subject — the rewritten skipped kind and this repo's binding sentence (delta 1), and the two sentences it stales, `except four kinds of line` (a count of skipped kinds, three under `judge`) and `the help names the two knobs` (delta 2 makes it three).
- `native/src/gates/commit_subject.rs` — the read, the conditional skip and the help (delta 2), the unit row (delta 3).
- `native/src/knobs/gate_sdk.rs` — the row (delta 2).
- `native/src/gates/mod.rs` — the member's declared-knob row gains the knob (delta 2).
- `.workflow/release-declarations.md` — a knobs bullet (delta 1).
- `gate-sdk/gate-tests/check-commit-subject/` — the pair's knob files bind `skip` (delta 3).
- `gate-sdk/gate-tests/check-commit-subject.test.sh` — the `judge` and refusal cases (delta 3).
- `scripts/gate-sdk-config.knobs` — the `skip` binding (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — the knob is an addition, and `skip` keeps today's behaviour.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help names the knobs, never the grounds.
- [ ] **Merged with no information lost** — the skipped kind is rewritten in place.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `commit-width-every-line` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
