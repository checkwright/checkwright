# SPEC amendment — a selector sets how far check-direction-entries' assertion A reads

Amends `doctrine-kit/SPEC.md` and `doctrine-kit/README.md` for queue entry `direction-reach-selector`. An adopter asked to arm `check-direction-entries` without its assertion A reading every class match outside a named entry as an unrecorded direction. Their surfaces mention the class in running prose ("the order follows operator direction") far more often than they stamp one, so binding the class reds on every mention and the gate stays unarmed. A selector sets A's reach: every match, only a match a date begins after, or none.

**The `dated` predicate is the one the code-span reading applies (scope decision, carried).** A code span outside an entry's stamp is already held out unless its text opens with the class then `, ` and a digit. `dated` applies that test to every match outside an entry, so one predicate tells a stamp from a mention in prose and in a span alike.

Refused:

- *A second class pattern for A alone.* It would spell the class twice, drifting apart at the first edit, where the date after the match tells a stamp from a mention with no second spelling.
- *Skipping B or C under `off`.* They read only named entries, which a consumer wrote as directions, so they cost no false finding on a mention.

## What changes

### (1) The selector `DOCTRINE_KIT_DIRECTION_REACH` {design-bearing} {user-facing: a consumer may arm check-direction-entries with assertion A reading only dated class matches outside an entry, or not at all}

`doctrine-kit/SPEC.md` §check-direction-entries, assertion A's bullet, is replaced with (**Not yet applied**):

> - **A — a stamp outside a named entry.** Red where a class match on a bound surface is not in a named entry's parenthesised stamp. Fenced blocks are held out, and so is a code span outside an entry's stamp unless its text opens with the class then `, ` and a digit. A stamp in backticks is still a stamp, mistyped or not; a mention with a placeholder date is not. `DOCTRINE_KIT_DIRECTION_REACH` sets which matches outside an entry A reads:
>   - **`every`**, the default: each one.
>   - **`dated`**: only a match that `, ` and a digit follow, backticks read as absent, the test a code span already takes. A mention in prose then passes, and a dated stamp outside an entry still reds. **Honest limit:** a stamp whose separator is mistyped, such as a missing space or a semicolon, reads as a mention and goes unseen.
>   - **`off`**: none, so A asserts nothing, while B and C still run over the named entries.
>
>   Any other value exits 2 naming the knob and its three values.

The paragraph opening "**Both knobs default empty, so the gate is clean and inert**" opens instead "**The globs and class knobs default empty, so the gate is clean and inert**"; the selector takes part in no half-binding test, since assertion A reads it only once both are bound, while the knob table's validator refuses an unknown value at exit 2 bound or not, as it does a malformed stage map.

The **Honest limits** paragraph's last sentence, "On a surface both gates bind, a class match no dated stamp follows reds here and at `check-authority-claim`'s arm B, which is meant: …", is replaced with (**Not yet applied**):

> On a surface both gates bind, a class match no dated stamp follows reds here under `every` and at `check-authority-claim`'s arm B, which is meant: arm B's glob knob also carries its other arms, and a consumer binding the kits apart keeps each whole. Under `dated` or `off` this gate leaves that match to arm B.

### (2) The knob {mechanical}

`doctrine-kit/SPEC.md` §Knob defaults gains, after the `DOCTRINE_KIT_DIRECTION_CLASS_RE` bullet (**Not yet applied**):

> - `DOCTRINE_KIT_DIRECTION_REACH` — scalar, default `every`: which class matches outside a named entry §check-direction-entries' assertion A reads, `every`, `dated` or `off`. How far a stamp outside an entry is looked for is a calibration on a consumer's own prose, and `every` keeps the shipped reading (doctrine-kit/DOCTRINE.md, Policy-as-choice).

Its closing sentence "The two direction knobs' empty defaults leave §check-direction-entries inert until a consumer binds them." reads "The direction globs and class knobs' empty defaults …", the rest unchanged. The sentence "The stage map and the two direction knobs are arrays, and the rest scalars" reads "The stage map and the direction globs and class knobs are arrays, and the rest scalars".

doctrine-kit's knob table gains the scalar row, empty taking the default, and its validator refuses any other value at exit 2 naming `every|dated|off`, as it refuses a malformed stage map. The gate's knob roster in the crate's gate table names it beside the globs and class knobs, so `--emit knob-roster` and the graph manifest's coupling read it.

### (3) The README names the selector {mechanical}

`doctrine-kit/README.md`, the paragraph opening "`check-direction-entries` is inert until you bind", gains (**Not yet applied**):

> Where your prose mentions the class far more than it stamps one, set `DOCTRINE_KIT_DIRECTION_REACH` to `dated`, and a mention with no date after it passes.

### (4) Cases {mechanical}

`doctrine-kit/gate-tests/check-direction-entries.test.sh` gains three cases over a bound tree whose prose holds an undated class mention outside any entry and a second named entry reusing a name:

- **`reach-dated`** — the undated mention passes and a dated class match outside an entry reds at A.
- **`reach-off`** — no A finding, and the reused name still reds at C.
- **`reach-unknown`** — a value outside the three exits 2 naming `DOCTRINE_KIT_DIRECTION_REACH`.

The header comment's case list and the closing count move with them. The good/bad pair runs at the default and is unchanged.

## Producers and consumers

- **Producers:** the consumer's `scripts/doctrine-config.knobs` sets the selector; the adopter who asked binds `dated`. This repo keeps `every`, under which the gate is green on its bound surfaces today.
- **Consumers:** `native/src/gates/direction_entries.rs`, whose A loop reads the selector, and the knob table's validator. lifecycle-kit's landing check reads `flat_units` and never assertion A, so it is unchanged (lifecycle-kit/SPEC.md §The direction forms).
- **Red on narrowing:** `dated` and `off` narrow A. A consumer's verdict moves only where it binds the selector; under `dated` a mistyped stamp outside an entry, red today, passes.
- **Order:** after `ordered-list-marker`, which changes the unit reading this gate shares, so these cases are written against the fixed marker.
- **Release surface:** `.workflow/release-declarations.md` gains one `Knob changes` bullet for the new knob, its default and the probe (none, since the default reads as before).

## Existing sections updated

The roster is from `git grep -n -E "check-direction-entries|DIRECTION_CLASS_RE|two direction knobs|Both knobs default empty"` over the tracked tree outside `docs/posts`, read for each statement of assertion A's reach and each knob roster the selector joins.

- `doctrine-kit/SPEC.md` §check-direction-entries — delta 1.
- `doctrine-kit/SPEC.md` §Knob defaults — delta 2.
- `doctrine-kit/README.md` — delta 3.
- `native/src/gates/direction_entries.rs` — delta 1.
- `native/src/knobs/doctrine_kit.rs` — the row and its validation, delta 2.
- `native/src/gates/mod.rs` — the gate's knob roster, delta 2.
- `doctrine-kit/gate-tests/check-direction-entries.test.sh` — delta 4.
- `.workflow/release-declarations.md` — delta 2.
- `docs/doctrine-kit/SPEC.md` and `docs/doctrine-kit/README.md` — all deltas, regenerated.
- `docs/check-graph.html` — delta 2, regenerated where the gate's coupling moves.

## Retired spellings

- None — the selector is added and A's default reach stands, so no name leaves.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
