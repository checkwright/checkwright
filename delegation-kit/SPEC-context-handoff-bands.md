# SPEC amendment: context-handoff-bands

Pairs `context-handoff-bands`. The context-size advisory re-advises a dispatched agent once per further quarter of `DELEGATION_KIT_CONTEXT_HANDOFF` past the size. The quarter is the literal 4 in the band arithmetic, and the check's contract holds at any cadence, so it is a baked calibration (doctrine-kit/DOCTRINE.md, Policy-as-choice). This amendment makes the count of bands per size a knob, default 4, so the shipped cadence is unchanged.

**Direction (the entry's deliverable, scope, not a ruling):** a `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` knob, default 4, its table validation, and the quarter sentence in delegation-kit/SPEC.md §The context-size check moved with it.

**What the tree does today**, each bullet with the probe that settles it:

- `band` in `native/src/hook/context_size.rs` multiplies the context past the size by the literal 4 and divides by the size, in `u128`; `crossed` compares the two newest records' bands. Probe: `git grep -n "fn band\|fn crossed" -- native/src/hook/context_size.rs`.
- The census reads the size and no band. Probe: `git grep -n "context_size::" -- native/src`, whose census hit is `size()` alone.
- The hook table's row for `context-size-advisory` lists one knob, `DELEGATION_KIT_CONTEXT_HANDOFF`. That list feeds the `--emit hook-knobs` block on the hook's docs page, and `hook::knob_reads`, which the user install's test fires each member under, reads the size alone. Probe: `git grep -n "hook::knobs(\|knob_reads(\|context_size::KNOB" -- native/src`.
- `DELEGATION_KIT_CONTEXT_HANDOFF` is validated in delegation-kit's knob table through `delegation_kit::positive`, the parser `knob-parse-respells` routes through gate-sdk's. Probe: `git grep -n "fn positive" -- native/src/knobs`.

## What changes

### (1) The knob {mechanical} {user-facing: the entry's deliverable, a `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` knob defaulting to 4}

**Not yet applied.** delegation-kit/SPEC.md §Layout and configuration gains, after the `DELEGATION_KIT_CONTEXT_HANDOFF` bullet:

> - `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` — how many bands the advisory counts per size past the size (§The context-size check); default 4, an advisory at each further quarter. A value that is not a positive integer, empty included, is refused at validation. The cadence is a consumer's choice, so the kit ships a default and no single setting.

The knob is a scalar row in delegation-kit's knob table at `4`, validated by the same parser the hook reads it with. **Where `knob-parse-respells` lands first**, as the build order sets, that parser is the positive-integer parser it leaves delegation-kit calling. **Where it is cut or lands later**, the parser is `delegation_kit::positive`, which that unit's build then reroutes with `DELEGATION_KIT_CONTEXT_HANDOFF`'s. Either way the validator and the reader share one parser. `templates/delegation-config.knobs` gains the knob beside `DELEGATION_KIT_CONTEXT_HANDOFF`, commented at its default.

### (2) The band rule {mechanical} {user-facing: the entry's deliverable, the advisory's cadence set by the new knob}

**Not yet applied.** delegation-kit/SPEC.md §The context-size check, *When it advises*, opens "The first band is the size itself, and each further quarter of the size is another band." It is re-phrased as:

> **When it advises.** The first band is the size itself, and each further `1/N` of the size is another band, `N` being `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS`. The newest record **crosses a band** when it sits in a higher band than the assistant record before it, and a record below the size sits in no band. So the advisory fires at the crossing and again at each band past it, a quarter of the size apart at the default, not on every call. A compaction drops the context, so a later re-crossing advises again.

*The reading's* paragraph naming the size gains nothing: the bands are read only when the size is set. A refused bands read is the loud notice a refused size gives, naming the bands knob, since the hook blocks nothing (*Fail-open-but-loud*, as it stands).

*Fail-open-but-loud* gains one bullet after the refused size's:

> - a bands count that is not a positive integer, naming the knob;

`band` in `native/src/hook/context_size.rs` takes the band count as its third operand and keeps its `u128` arithmetic: the context past the size and the count are each below 2^64, so their product cannot overflow it. `decide` reads the count beside the size. The hook table row lists both knobs, so the `--emit hook-knobs` block on the hook's page gains a row, regenerated. The census reads no band and is unchanged.

### (3) The adopter-facing prose {mechanical} {user-facing: the cadence sentences follow the entry's knob, and the default cadence they name is unchanged}

**Not yet applied.** Two pages say "each quarter":

- `delegation-kit/README.md`, step 6: "once the agent's context passes the size and again at each quarter past it" becomes "once the agent's context passes the size and again at each band past it, a quarter of the size apart unless `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` says otherwise".
- `docs/hooks/context-size-advisory.md`, *What it advises*: "and again at each quarter of the size past it" becomes "and again at each band past it, a quarter of the size apart by default". The page's knob block is the generated one delta 2 moves. The paragraph after it gains one sentence: `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` sets how many advisories each further size past it brings.

### (4) The cases {mechanical}

**Not yet applied.**

- The crate's band test holds the default, `[99, 100, 124, 125, 149, 150, 200]` at 4 bands to `[0, 1, 1, 2, 2, 3, 5]`, and the same contexts at 2 bands to `[0, 1, 1, 1, 1, 2, 3]`. A count of 1 gives one band per size, and a context and a count each at `u64::MAX` returns without overflow.
- The knob table's tests refuse `0`, an empty value and `1.5` for the bands knob, each naming it.
- `delegation-kit/gate-tests/context-size-advisory.test.sh` gains a case under `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS=2`: the 120 to 130 step it advises on at the default is silent, and a 140 to 155 step advises. A refused bands value gives the loud notice naming the bands knob.

delegation-kit/SPEC.md §Testing's sentence on the advisory script, which counts "the four silences and the two loud notices", is re-phrased to name the two-band case beside "a quarter past" and the refused bands value beside the refused size, and drops both counts, since the new silence and the new notice would each leave one stale.

## Producers and consumers

- **`DELEGATION_KIT_CONTEXT_HANDOFF_BANDS`.** Producer: the consumer's knob file, or the table's default 4, which every install that wires the hook runs. Consumers: the hook's `decide`, through `band`; the knob table's validator; `--emit knob-roster`; and `--emit hook-knobs`, through the hook table row.
- **The band.** Producer: `band`, over the two newest contexts, the size and the count. Consumer: `crossed`, which decides the advisory. No other reader: the census reads no band.
- **Point 2, roster-holding readers.** The hook table row, the knob table, the template, the hook page's generated knob block and the user install's knob-read test. Probe: `git grep -n "DELEGATION_KIT_CONTEXT_HANDOFF\b\|context_size::KNOB" -- native/src delegation-kit docs/hooks`.
- **Point 5, narrowing.** None at the default: the cadence is unchanged until a consumer sets the knob.

## Existing sections updated

Roster probe: `git grep -l -e "further quarter of" -e "at each quarter" -e "DELEGATION_KIT_CONTEXT_HANDOFF" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts'`.

- `delegation-kit/SPEC.md` §The context-size check — the band sentence and the refused-bands notice (delta 2).
- `delegation-kit/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `delegation-kit/SPEC.md` §Testing — the two-band case and the refused bands value (delta 4).
- `.workflow/surface-ceiling.txt` — the row for delegation-kit/SPEC.md, re-stamped with `--emit always-loaded --ceiling` (deltas 1, 2 and 4).
- `delegation-kit/templates/delegation-config.knobs` — the knob, commented at its default (delta 1).
- `delegation-kit/README.md` — step 6's cadence (delta 3).
- `docs/hooks/context-size-advisory.md` — the cadence sentence, the knob sentence and the regenerated knob block (deltas 2 and 3).
- `native/src/knobs/delegation_kit.rs` — the row, its validation and its tests (deltas 1 and 4).
- `native/src/hook/context_size.rs` — `band`'s third operand, the count read in `decide`, its comments and tests (deltas 2 and 4).
- `native/src/hook/mod.rs` — the row's knob list and `knob_reads` (delta 2).
- `delegation-kit/gate-tests/context-size-advisory.test.sh` — the two-band and refused-bands cases (delta 4).
- `.workflow/release-declarations.md`, Knob changes: `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` — new, default 4, the advisory's cadence past the hand-off size. Problem: the cadence was fixed at a quarter of the size. Probe: none decides it, since the default keeps the cadence (delta 1).
- `docs/delegation-kit/SPEC.md` — the generated mirror (all deltas).
- `docs/delegation-kit/README.md` — the generated mirror (delta 3).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (delta 3).

## Retired spellings

- `further quarter of` — the band sentence and the band function's comment, each naming the fixed quarter (delta 2).
- `at each quarter` — the README's and the hook page's fixed cadence (delta 3).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the advisory's text is unchanged, and the template's comment states the knob's meaning and default alone.
- [ ] **Merged with no information lost** — the band rule is stated once, with the default named beside it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `context-handoff-bands` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
