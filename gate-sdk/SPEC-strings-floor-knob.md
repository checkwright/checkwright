# SPEC amendment: strings-floor-knob

Pairs `binary-strings-floor-policy`. `check-binary-strings` floors a string's run length at the shortest deny term able to hit, so a two-character term reads two-byte runs and hits on table bytes in a data section. This amendment adds `GATE_SDK_STRINGS_FLOOR`, a two-value knob: `derived` keeps today's floor and is the default, and `strings` fixes the floor at the `strings(1)` default of 4. Under `strings` a short term still hits as a whole token inside a longer run.

**What the tree does today**, each bullet with the probe that settled it:

- The floor is `MIN_RUN` (4), lowered to the length of the shortest term whose bytes are all token bytes (`fn floor` in `native/src/gates/binary_strings.rs`, and its unit test `the_string_floor_derives_from_the_shortest_term`).
- gate-sdk/SPEC.md §check-binary-strings says the floor "derives from the terms alone and is no knob". `git grep -n STRINGS_FLOOR` finds no knob.
- Term hits split each string into tokens at bytes outside `[A-Za-z0-9._-]`, so a term inside a longer run hits wherever it stands as a whole token (`fn tokens`, same file).

## What changes

### (1) The floor policy {design-bearing} {user-facing: the entry's adopter ask, a knob selecting `derived` or a fixed 4, today's floor the default}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains a knob bullet beside `GATE_SDK_STRINGS_SHAPES`:

> - `GATE_SDK_STRINGS_FLOOR` (default `derived`): the shortest run `check-binary-strings` reads as a string. `derived` takes the shortest deny term able to hit when it is under 4, and `strings` takes 4, the `strings(1)` default. Any other value refuses at exit 2, naming the knob (§check-binary-strings).

§check-binary-strings' paragraph *A string is a run of printable ASCII bytes* is rewritten:

> **A string is a run of printable ASCII bytes** (0x20 to 0x7E, and tab) **at least as long as the floor `GATE_SDK_STRINGS_FLOOR` selects.** Under `derived`, the default, the floor is the `strings(1)` default of 4, or the shortest deny term able to hit (§The deny-term list) if that is shorter. A short term then reaches a string of its own length, so the scan reads every run a term could fill. Under `strings` the floor is 4 whatever the terms. A short term still hits as a whole token inside a longer run, and a run holding the term alone is not read. Shapes read at the same floor, since one string definition serves both hit kinds.
>
> - **Why `derived` is the default.** A consumer who adds a short term is covered without knowing that a floor exists. With a fixed floor, that consumer would also have to lower it, and a missed lowering is a silent pass.
> - **Why `strings` exists.** A term of two or three bytes, read at its own length, matches table bytes in a data section, and every such hit is noise a consumer cannot fix. `strings` trades the bare short run for a quiet scan. That is the consumer's choice (doctrine-kit/DOCTRINE.md, Policy-as-choice).

The section's **Honest limit** sentence widens: under `strings`, a term shorter than 4 standing alone in its run is not read.

This repo binds `GATE_SDK_STRINGS_FLOOR = derived` in `scripts/gate-sdk-config.knobs`, as it binds its other gate-sdk defaults. Its member is disarmed, so no verdict moves.

### (2) The knob row and the reader {mechanical}

**Not yet applied** — `native/src/knobs/gate_sdk.rs` gains the scalar row `GATE_SDK_STRINGS_FLOOR`, default `derived`, `empty_takes_default`. `floor` in `native/src/gates/binary_strings.rs` takes the policy beside the terms. `inner` reads the knob before it reads any output, and a value outside the two refuses at exit 2 before any output is read.

### (3) The cases {mechanical}

**Not yet applied** — the pair stays on `derived`, which its knob files now set explicitly. `check-binary-strings.test.sh` gains three cases over a constructed non-ELF file holding a two-byte term alone in a NUL-bounded two-byte run, and the same term as a token inside a longer run. Under `derived` both hit. Under `strings` only the token inside the longer run hits. A value of `3` refuses at 2. The unit test of `floor` gains the `strings` rows.

## Producers and consumers

- **`GATE_SDK_STRINGS_FLOOR`.** Producer: the consumer's knob file, overlay or environment (delta 1). Consumer: `check-binary-strings`, read once per run (delta 2). A deployed configuration sets it wherever an adopter with a short term binds `strings`. This repo binds `derived`.
- **The refusal at 2.** Producer: the reader (delta 2). Consumer: the runner's exit contract, unchanged.
- **Point 2, roster-holding readers.** The knob table (`native/src/knobs/gate_sdk.rs`) and the SPEC's knob roster. `check-knob-citation` and `check-knob-default-coupling` read both. Roster probe: `git grep -n -e GATE_SDK_STRINGS_SHAPES -- gate-sdk/SPEC.md native/src scripts`.
- **Point 5, narrowing.** `strings` narrows the corpus to runs of 4 or more. Its red condition is unchanged: a term or shape hit is one finding, and no reader reds on finding none. The member's clean line counts outputs scanned, not strings.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §check-binary-strings — the rewritten string paragraph and the widened honest limit (delta 1).
- `native/src/knobs/gate_sdk.rs` — the row (delta 2).
- `native/src/gates/mod.rs` — the member's declared-knob row gains the knob (delta 2).
- `native/src/gates/binary_strings.rs` — the policy in `floor` and its read (delta 2), the unit rows (delta 3).
- `.workflow/release-declarations.md` — a knobs bullet (delta 1).
- `gate-sdk/gate-tests/check-binary-strings/` — each case's knob file binds `derived` (delta 3).
- `gate-sdk/gate-tests/check-binary-strings.test.sh` — the three cases (delta 3).
- `scripts/gate-sdk-config.knobs` — the `derived` binding (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — `derived` keeps today's floor, and the knob is an addition.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal names the knob and its two values, never the grounds.
- [ ] **Merged with no information lost** — the string paragraph is rewritten, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `binary-strings-floor-policy` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
