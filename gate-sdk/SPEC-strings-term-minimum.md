# SPEC amendment: strings-term-minimum

Pairs `strings-term-minimum`. A deny term of two bytes hits by chance inside a built binary. Random printable runs split into short tokens, and a token equal to the term hits even under `GATE_SDK_STRINGS_FLOOR = strings`, where the floor admits no run of the term's own length. One adopter's two-byte term red four builds of four on one host and none of twenty-five on others. This amendment adds `GATE_SDK_STRINGS_TERM_MIN`, a consumer-selected minimum term length for `check-binary-strings`, off by default. Under it, this gate skips a term shorter than the minimum and reports how many it skipped, never which. check-tree-terms and check-path-names still read the term.

**Direction (the entry's deliverable, scope, lead decision, not a ruling):** refuse at load a term shorter than a documented minimum, exit 2, naming the term's index and never its value. Spec settles the minimum, kit-fixed or a consumer-selectable set, and its interaction with the derived floor. The minimum must still admit a second adopter's four-byte term, so it is four or less, or a per-term override.

**Skip, not refuse (2026-12-11, spec, lead decision on spec's escalation, not a ruling):** a term below the minimum is skipped by check-binary-strings and reported as a count, and check-tree-terms and check-path-names still read it. The ask was binary over-matching, and the adopter's two-byte term is valid in text, so a refusal would cost it that coverage. The skip report names the count and the minimum, never the term, and a malformed minimum still refuses at load at exit 2.

**What the tree does today**, each bullet with the probe that settles it:

- The gate floors a run at 4 bytes and refuses no short term at load. Probe: `git grep -n "MIN_RUN" -- native/src/gates/binary_strings.rs`.
- A term hits as a whole token, split at bytes outside `[A-Za-z0-9._-]`, so a short term matches a short token inside any longer run. Probe: `git grep -n "A term hit" -- gate-sdk/SPEC.md`.
- `GATE_SDK_DENY_TERMS` is one knob read by three gates: check-tree-terms, check-path-names and check-binary-strings. Probe: `git grep -n "check-tree-terms, check-path-names and check-binary-strings read them" -- gate-sdk/SPEC.md`.
- A term's position is its 1-based ordinal among the live terms of the lists, in knob order, and a record names a term by its position alone. Probe: `git grep -n "A term's position" -- gate-sdk/SPEC.md`.
- The chance-hit rate is the adopter's report, not a run here: this repo names no build output, so the gate is disarmed. It is inferred, and the mechanism above makes it plausible for any term short enough to equal a random token.

## What changes

### (1) The minimum and its skip {design-bearing} {user-facing: the entry's deliverable, a new knob, off by default, under which this gate skips a short term and counts it}

**Not yet applied.** gate-sdk/SPEC.md §check-binary-strings gains a paragraph after the floor's:

> **`GATE_SDK_STRINGS_TERM_MIN` bounds how short a term this gate reads.** Its value is `off`, the default, or an integer of 2 or more, a length in bytes. The knob is read before any output, and any other value refuses at exit 2. Under an integer, a live term shorter than the minimum is skipped: this gate neither matches it nor lets it lower the floor. The gate's output closes with `<k> term(s) shorter than <n> skipped`, on a clean run and after a failing run's records alike, naming the count and the minimum and never a term or its position. The knob is this gate's alone. check-tree-terms and check-path-names read the same lists and judge tokens of written text, where a token equal to a short term is a spelling someone wrote and not bytes falling together by chance, so both still read every term.
>
> - **Why a consumer's minimum, not a kit's.** A token-shaped term of two bytes equals a random token often enough to red builds at random, and one of four rarely does, but where the line falls between depends on the build's data. A kit-fixed value would be its author's guess at every consumer's binaries. The value is the consumer's, and `off` keeps today's reading (doctrine-kit/DOCTRINE.md, Policy-as-choice). A consumer holding four-byte terms selects 4 or less.
> - **Why skip rather than refuse.** The lists are shared, so a refusal would make the consumer delete the short term from every gate to run this one, and the term is a real leak in text. A skip keeps it guarded where it can be judged. The count keeps the skip visible, so a consumer never believes a term is read in its binaries when it is not.
> - **With the floor.** Under `derived` the floor is the shortest term able to hit, and a skipped term cannot hit. So `derived` with a minimum of 4 reads exactly as `strings` does, and a lower minimum lowers the floor no further than the minimum.

`native/src/gates/binary_strings.rs` reads the knob before any output, as it reads the floor's, refuses a malformed value there, and drops the short terms from its own matcher after the lists are read and before the floor is derived. `native/src/knobs/gate_sdk.rs` gains the scalar row `GATE_SDK_STRINGS_TERM_MIN`, default `off`, and the gate's knob roster in `native/src/gates/mod.rs` gains the name. gate-sdk/SPEC.md §Layout and configuration gains the knob's bullet beside `GATE_SDK_STRINGS_FLOOR`'s.

### (2) The tests {mechanical}

**Not yet applied.** `check-binary-strings.test.sh` gains the minimum's cases: a two-byte term under a minimum of 3, alone in its run and inside a longer one, hits in neither, and the output closes with `1 term(s) shorter than 3 skipped` and carries no term and no position. A four-byte term under a minimum of 4 is read and hits as before. Under `off`, the two-byte term is read as today. A value `1`, and one that is not an integer, each refuse at 2. The fixture pair's knob files bind `off` explicitly beside the floor, so their verdicts are unchanged.

## Producers and consumers

- **`GATE_SDK_STRINGS_TERM_MIN`** (new scalar knob, default `off`). Producer: the knob file or the environment. Consumer: the gate, which refuses a malformed value and skips the short terms.
- **The skip count** (new output line). Producer: the gate. Its fields are the count and the minimum, which the consumer reads to know how many of its terms its binaries are not checked for. Consumers: the reader of the battery's output. It changes no exit status.
- **Point 4 (field readers).** The deny-term lists gain this gate as a reader of each term's length. check-tree-terms and check-path-names are unchanged and still read every term.
- **Point 5 (narrowing).** Under an integer, this gate stops reading terms shorter than the minimum in built outputs. That is the knob's purpose, the count reports it, and `off` is the default, so no consumer narrows without selecting it.

## Existing sections updated

The roster is `git grep -ln "GATE_SDK_STRINGS_FLOOR" -- ':!docs/posts' ':!CHANGELOG.md' ':!TASK-QUEUE.md' ':!.workflow'`.

- `gate-sdk/SPEC.md`: §check-binary-strings' new paragraph and §Layout and configuration's knob bullet (delta 1); §check-binary-strings' test paragraph (delta 2).
- `native/src/gates/binary_strings.rs`, `native/src/knobs/gate_sdk.rs` and `native/src/gates/mod.rs`: the read, the value refusal, the skip and its count, the row and the roster name (delta 1).
- `scripts/gate-sdk-config.knobs`: the knob bound `off` beside `GATE_SDK_STRINGS_FLOOR`, which this repo binds on the same Policy-as-choice grounds (delta 1).
- `gate-sdk/gate-tests/check-binary-strings.test.sh`, `gate-sdk/gate-tests/check-binary-strings/good/scripts/gate-sdk-config.knobs` and `gate-sdk/gate-tests/check-binary-strings/bad/scripts/gate-sdk-config.knobs`: the cases and the explicit binding (delta 2).
- `docs/gate-sdk/SPEC.md`: the generated mirror, regenerated by `--emit docs-mirror --write` (all deltas).
- `.workflow/surface-ceiling.txt`: the surface ratchet's row for `gate-sdk/SPEC.md`, moved in the commit that grows it (delta 1).
- `.workflow/release-declarations.md`: *Knob changes* gains `GATE_SDK_STRINGS_TERM_MIN` (delta 1).

## Retired spellings

- None — the knob is an addition, and the floor keeps its values and default.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the knob and the skip count.
- [ ] **Instruction surfaces: instruction only**: no template, agent definition or shim is touched.
- [ ] **Merged with no information lost**: the minimum, its skip, its grounds and its relation to the floor are stated once, in §check-binary-strings.
- [ ] **Amendment deleted**: this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated**: none are declared, and `check-amendment-retired-spelling` stays clean.
- [ ] **Entry moved**: `strings-term-minimum` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the gate-sdk fixture suite, `check-binary-strings.test.sh` and the battery.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
