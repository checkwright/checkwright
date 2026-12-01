# SPEC amendment: stage-rules-remap-knob

Pairs `stage-rules-remap-knob`. `--emit stage-rules <stage>` routes a craft rule to a stage by matching the `<stage>` argument against the rule's `*Stages:*` tokens, which name the kit's default stages. A consumer whose lifecycle names its stages differently, through lifecycle-kit's `LIFECYCLE_KIT_STAGES` roster (lifecycle-kit/SPEC.md §Layout and configuration), gets empty output for every such stage. This amendment adds the remap the section deferred, `DOCTRINE_KIT_STAGE_MAP`. Each entry maps one consumer phase, a member of that consumer's configured stage roster, onto one or more kit stages, and the emitter routes the phase to every rule any of its stages names. The default is empty, the identity, so a consumer on the default stage names sees no change.

**What the tree does today**, each bullet with the probe that settled it:

- The emitter compares each parsed trailer token against the `<stage>` its caller supplies and bakes no stage vocabulary. An unknown stage is exit 0 with empty output, the honest limit, "a stage remap knob is deferred until such a consumer exists" (doctrine-kit/SPEC.md §stage-rules).
- Its declared knob roster is one knob, `DOCTRINE_KIT_DOCTRINE_FILE`, and the criterion-6 paragraph argues from that one knob's single producer (doctrine-kit/SPEC.md §stage-rules).
- doctrine-kit's knobs are static rows, all three scalars (doctrine-kit/SPEC.md §Knob defaults; `native/src/knobs/doctrine_kit.rs`).
- Each pointer line is `  • <number>. <name> — <path>` (`native/src/emit/stage_rules.rs`, `render`).
- The emitter's cases are that module's unit tests, and `emit-arm-shape.test.sh` holds its arm shape (`git grep -l 'stage-rules' -- '*.test.sh' 'native/src/**'`).

## What changes

### (1) The map {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — a knob mapping consumer phases onto kit stages, spec settling whether one phase may map to many}

**Not yet applied** — doctrine-kit/SPEC.md §Knob defaults gains a fourth knob, and its count sentence becomes "Three are scalars and one an array":

> - `DOCTRINE_KIT_STAGE_MAP` — array, default empty: entries `<phase>=<stage>[,<stage>…]`, each mapping a consumer phase onto the kit stages whose craft rules it takes (§stage-rules).

§stage-rules gains a paragraph after *The emitter*, and the honest-limit parenthesis there points to it rather than deferring:

> **A consumer with its own phase names maps them.** `DOCTRINE_KIT_STAGE_MAP` resolves `<stage>` before the match. A phase it names stands for the stages its entry lists. A phase it does not name stands for itself, so a consumer maps only what it renamed.
>
> - **One phase may map to many stages.** A consumer phase covering what the kit splits, one *implement* for build and validate, takes every rule either names. Each rule is printed once, in doctrine order, however many of its stages the phase maps to.
> - **Many phases may map to one stage**, which is no rule at all, only each entry read on its own.
> - **The entry grammar is parsed where the knob is read.** An entry with no `=`, an empty phase, an empty stage list or an empty stage, and a phase named twice are each malformed config, refused at exit 2 by the kit's table validator, new with this knob (`native/src/knobs/doctrine_kit.rs` carries none today), with the entry named.
> - **Stage names stay unvalidated**, on assertion D's ground: doctrine-kit does not depend on lifecycle-kit's stage config. A mapped stage no trailer names yields no pointer, the unknown-stage behavior one step later.
>
> The pointer line is unchanged. The phase is what the caller asked for, and the rule is what it reads.

The arm's declared roster gains the knob. The criterion-6 paragraph re-phrases from "this member's one knob" to "this member's knobs", each with one producer, the static table.

**This repo binds the empty default**: its stages are the kit's default names, so the identity is its binding and `doctrine-config.knobs` is not created.

### (2) The cases {design-bearing}

**Not yet applied** — `native/src/emit/stage_rules.rs` gains unit tests:

- a phase mapped to two stages, which prints each rule once and in doctrine order;
- an unmapped phase, which routes as itself;
- a phase mapped to a stage no trailer names, which gives empty output;
- the empty map, which matches today's output byte for byte.

The table validator's tests refuse each malformed entry form. `doctrine-kit/gate-tests/stage-rules-map.test.sh` drives the arm through a scratch knob file, mapping one phase to `build, validate`, and holds the pointer set.

## Producers and consumers

- **`DOCTRINE_KIT_STAGE_MAP`.** Producer: the consumer's knob file (delta 1). Consumers: the stage-rules emitter, and through it context-kit's session-context hook, which spawns the arm with the current stage (context-kit/SPEC.md §The session-context hook).
- **Point 2, roster-holding readers.** doctrine-kit's knob roster and the arm's declared roster (all deltas). Roster probe: `git grep -n -e 'DOCTRINE_KIT_DOCTRINE_FILE' -- doctrine-kit/SPEC.md native/src/knobs/doctrine_kit.rs native/src/emit/stage_rules.rs`.
- **Point 5, narrowing.** None: the empty map is the identity.
- **Point 6, every member.** The emitter is the one reader of `*Stages:*` routing. `check-doctrine-registration` assertion D reads the trailer's form and never a stage, so the map does not reach it.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `doctrine-kit/SPEC.md` §Knob defaults — the knob and the count sentence (delta 1).
- `doctrine-kit/SPEC.md` §stage-rules — the map paragraph, the honest-limit pointer, the roster and criterion 6 (delta 1).
- `native/src/knobs/doctrine_kit.rs` — the row and its validator (delta 1).
- `native/src/emit/stage_rules.rs` — the resolution and the unit tests (deltas 1 and 2), and the comments at its match sites that call the unknown-stage limit "preserved rather than closed" (delta 1).
- `doctrine-kit/gate-tests/stage-rules-map.test.sh` — the scenario (delta 2).
- `docs/doctrine-kit/SPEC.md` — the generated mirror (delta 1).

## Retired spellings

- `a stage remap knob is deferred until such a consumer exists` — the honest limit's deferral (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal names the malformed entry, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls doctrine-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's battery and doctrine-kit's suite run green.
- [ ] **Entry moved** — `stage-rules-remap-knob` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
