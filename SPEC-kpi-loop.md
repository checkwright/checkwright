# SPEC amendment: a bound measure owes a decision at its review

Amends **doctrine-kit/DOCTRINE.md** rule *Name the revert signal first*, **drift-kit/SPEC.md** §The KPI plugin contract, §The external series form, §Bundled KPIs and §Layout and configuration, and **lifecycle-kit/SPEC.md** §bin/enter-stage.sh, for queue entry `kpi-loop-doctrine`.

This tree reports fifteen measures. None has a target, a review or a record of what it decided, and nothing retires one. The always-loaded baseline is re-stamped at most closes, so each reading starts again from the last.

**Stage decisions:**

- **The rule is extended, not joined by a second one.** The loop's parts are one act, naming what will judge a change.
- **The hold is a required line at the iteration boundary, not a gate and not a prose duty.** The boundary already refuses for a missing line, so no new check registers.
- **The boundary asks for a decision, never for a value.** A measure past its revert line still has four exits, so a bad number alone holds nobody. This repository refuses a gate over its health figures because their exits are judgments; this keeps those judgments and asks only that one is written. It gates no value, so it fits that refusal (lead ruling, 2026-12-23).
- **One event type is enough.** A measure supplies its own list of events, so a consumer's measure can count releases or incidents, and no period is a date.
- **Three measures are bound here**, all from expectations the operator has already stated. A fourth waits for the handover trial's own review.
- **The priced share replaces the byte share.** The byte share counts transcript bytes, swung between 55 % and 89 %, and decided nothing. The iteration-cost arm already prices the same question.

**Always-loaded cost:** none. The rule sits in the doctrine's linked craft section, the step in a skill template, and the bindings in a knob file and a close binding.

## What changes

### (1) The rule holds the whole loop {design-bearing} {user-facing: operator direction, 2026-12-11 and 2026-12-19}

The rule's text reads (**Not yet applied**):

> 38. **Name the revert signal first.** A process change, or a measure bound to steer one, names before it lands the objective it serves, its baseline, its target, its revert line and its review trigger. The operator sets the objectives. The session chooses the measures, the targets and the means, reads each measure at its review and adjusts. The trigger is a sample count, the review running once N of the events the metric counts are in, or a named event, such as a release or a landing. A calendar date is no trigger.
>
>     **A review ends in one decision:** work changed, reverted, measure fault, or no change with its reason. Past the revert line, "no change" is refused. Means rank: remove the cause, derive the fact, check it deterministically, have it read. A measure pauses with its objective, and one whose reviews decide nothing is aimed anew or retired. How many measures, which numbers, whether a guard metric stands beside one, and how many empty reviews retire one are the adopter's calibration.
>
>     *Under agent work:* the session that lands a process change judges it afterwards from the same context that chose it, so with no baseline named beforehand every outcome reads as the change working. A session shown a number that asks for no decision reports it and moves on.
>
>     *Enforced by:* convention for the naming, a session act that scope writes down. A consumer that binds drift-kit's measure targets gets the review as a tool's duty (drift-kit/SPEC.md §The measure review), and lifecycle-kit's boundary can require its line.
>
>     *Stages:* scope, close

### (2) A measure lists its events {design-bearing} {user-facing: lead direction, 2026-12-23}

drift-kit/SPEC.md §The KPI plugin contract gains a third mode after **`--trend`** (**Not yet applied**):

> - **`--review`** — one line per counted event, oldest first, `<event><TAB><value>`: the event a name without blanks, the value a decimal number with an optional sign. A member with nothing to list prints nothing. §The measure review is the mode's one caller, and runs it only for a member the consumer bound.

A series file answers from its points, each date an event (§The external series form). The bundled members that answer:

- `kpi-iteration-cost`, a new lead member over §The iteration-cost arm: the fixed cost's share of each closed iteration's spend, in percent to one decimal. Its row is `<share>% fixed (mean of <n> closes)`, its trend fragment `fix <share>%`. An iteration the arm cannot price is no event.
- `kpi-queue-net-delta`: each closed iteration's filed less drained, from §The queue-flow arm.
- `kpi-always-loaded`: the surface count in the baseline row each closed iteration left. The row's total holds the hook output too, which moves with a session's state.

A bound member that does not take the mode, a consumer's older plugin included, lists no event. The review shows that.

### (3) The targets, the review and the decision {design-bearing} {user-facing: lead direction, 2026-12-23}

drift-kit/SPEC.md gains §The measure review after §The external series form (**Not yet applied**):

> ## The measure review
>
> A bound measure is read against its target once enough events are in, and each review ends in one recorded decision (doctrine-kit/DOCTRINE.md, *Name the revert signal first*). Binding none, the default, turns the review off.
>
> **The binding.** `DRIFT_KIT_KPI_TARGETS` is keyed by registry member. A value is `key=value` words:
>
> - `baseline=`, `target=`, `revert=` — decimal numbers. The side of the target the revert line lies on says which direction is worse, so the two differ.
> - `every=` — the number of new events that makes a review due.
> - `from=` — the last event the baseline covers. Counting starts after it, or after the last decision where that is later.
> - `read=` — `mean`, the default, or `last`: how the new events become one reading.
> - `state=` — `live`, the default, or `paused`, for a measure whose objective is paused.
> - `objective=` — last, and the rest of the line.
>
> A row missing a number, `every=`, `from=` or `objective=`, or naming no registry member, is refused at exit 2, naming the key.
>
> **The review.** `--emit kpi-review` prints one line per bound measure: `<name> <state>: <reading> (baseline <b>, target <t>, revert <r>), <k>/<n> events since <event>; <objective>`, and under it the last decision with its reason. The states are:
>
> - `waiting`, fewer events than `every=`;
> - `due`, with `past revert` after it where the reading is beyond the line;
> - `unread`, where the member lists no event newer than the count's start and `every=` iterations have closed since then, or where it does not list the event the count starts from: the measure itself has stopped or changed;
> - `paused` and `retired`.
>
> **The decision.** `--emit kpi-decide <name> <type> "<why>" [<ref>]` appends one line to `DRIFT_KIT_KPI_DECISIONS`, a tracked file: `decision: <name> <type> <iteration> <event> <reading> <ref> <why>`, `-` for an absent field. The types:
>
> - `changed` — work was changed or filed to move the measure. It takes a `<ref>`, a live queue entry or a commit.
> - `reverted` — the change the measure judged was undone. It takes a `<ref>`, the commit or the entry that undoes it.
> - `fault` — the measure does not measure its objective. It takes a `<ref>`, the entry that repairs or replaces it.
> - `none` — no change, and why. It is refused past the revert line, for an `unread` measure, and once `DRIFT_KIT_KPI_IDLE_LIMIT` decisions in a row since `from=` were `none`.
> - `retired` — the measure is dropped, and why. Any registry member takes it, bound or not. The session then removes its registry line and its binding; until it has, the review prints `retired: remove its lines`.
>
> A refusal is exit 2, names the types still open, and writes nothing. A decision on a measure that is not due is accepted and starts its count anew.
>
> **The line the boundary reads.** `--emit kpi-review --record` appends `<iteration> reviewed <name>=<state>[ …]`, `<iteration>` the one the state file's last stamp names. It is refused at exit 2 while a measure is `due` or `unread`, naming each. A consumer that lists the decisions file in `LIFECYCLE_KIT_BOUNDARY_REQUIRE` cannot start the next iteration without that line (lifecycle-kit/SPEC.md §bin/enter-stage.sh).
>
> **Honest limits.** A reason is free text, and nothing judges whether it is a good one. A target can be loosened by editing its row, which the diff shows. The file is tracked, so bind no measure whose reading must stay private: a share, never a sum of money.

§Layout and configuration gains three rows: `DRIFT_KIT_KPI_TARGETS` (keyed, default empty), `DRIFT_KIT_KPI_DECISIONS` (default `kpi-decisions.txt` under the workflow directory) and `DRIFT_KIT_KPI_IDLE_LIMIT` (positive integer or empty, default empty, no limit).

### (4) The boundary's refusal names a line, not a disposition {mechanical}

lifecycle-kit/SPEC.md §bin/enter-stage.sh: "lacks a disposition line for the closing iteration" reads "lacks a line for the closing iteration", and the two messages read `required boundary file not found: <file>` and `no line naming the closing iteration '<name>' in <file>`. The paragraph gains: "A second member with a meaning of its own, such as drift-kit's measure review, therefore needs no second knob." §The stamp protocol's sentence that lists the refusal text as that shape's second cost drops that cost. The `--rename` paragraph's "a disposition line's first token" reads "a line's first token".

### (5) The step that runs it {mechanical}

`drift-kit/templates/economics.md` gains one step after **Statistics view** (**Not yet applied**):

> 5. **Measure review**, where the consumer binds targets — `--emit kpi-review`. Settle each `due` or `unread` measure with `--emit kpi-decide`, then run `--emit kpi-review --record` and commit the decisions file (drift-kit/SPEC.md §The measure review).

"Chain the three reporting tools in order" drops its count. The **Overhead share** bullet stays for a consumer that reads it.

### (6) This repository's measures {design-bearing} {user-facing: lead direction, 2026-12-23}

`scripts/drift-config.knobs`:

| Measure | baseline | target | revert | read | objective |
|---|---|---|---|---|---|
| `kpi-iteration-cost` | 42.8 | 35 | 50 | mean | the share of spend no unit carries falls |
| `kpi-queue-net-delta` | 2 | 0 | 4 | mean | the queue stops growing |
| `kpi-always-loaded` | 13043 | 12500 | 13500 | last | every session pays for less standing context |

Each has `every=5`. `from=` is `handler-operands-pass` for the last two and `designation-homes-pass`, the last iteration the cost arm could price, for the first. The baselines are the last five closes the producers could read: shares of 49.1, 45.1, 46.0, 35.7 and 38.1 %, net deltas of −4, +10, −3, +2 and +5, and the current surface count. The first two rows' targets and revert lines lie inside the range of the last twelve closes; the third's target is lower than any close has read, and its revert line is a count the tree has already left behind. `every=5` matches the five closes the close binding already names. They are chosen, not measured, and their first review is what tests them. `DRIFT_KIT_KPI_IDLE_LIMIT = 3`, chosen the same way.

`.workflow/kpi-decisions.txt` opens with its contract line. `scripts/lifecycle-config.knobs` adds it to `LIFECYCLE_KIT_BOUNDARY_REQUIRE`, and `scripts/kpis.list` gains `kpi-iteration-cost`. The close binding's housekeeping gains: "Settle and record the measure review: `--emit kpi-review`, `--emit kpi-decide`, then `--emit kpi-review --record`."

**The first retirement** is `kpi-knowledge-friction`: a lower bound that reads zero, which bounds nothing by its own text, on a log the close already reads and dispositions by its own template step. It is retired with `kpi-decide`, and its line leaves `scripts/kpis.list`. The capture loop and its log stay.

### (7) The byte share leaves this repository's close {design-bearing} {user-facing: escalated; waits for the operator's answer}

**Pending the operator's answer, and not buildable until it is recorded here** (lead ruling, 2026-12-23). Nothing else waits on it: `kpi-iteration-cost` is bound and reviewed by delta 6 either way. The close binding records an operator expectation that "the share" falls, and that share is `kpi-overhead`'s byte proxy. The proposal is that the expectation reads `kpi-iteration-cost`'s priced share instead, `kpi-overhead` is retired through delta 3, and the close no longer runs the overhead meter for it. Unanswered, the text and the meter stand as they are, and the priced share is reviewed beside them.

### (8) Cases, rosters and the declaration {mechanical}

- The crate's unit tests hold the binding's grammar and refusals, each state, each type's refusals, the idle count and its reset, the record line, and the three members' event lists over a scripted repository.
- drift-kit's smoke binds one measure from a series file and walks it: due, a refused record, a decision, a record, waiting.
- lifecycle-kit's boundary cases take the new refusal text.
- `drift-kit/templates/kpis.list` gains `kpi-iteration-cost`.
- `.workflow/release-declarations.md`: the arms, the mode, the member, the three knobs and the changed refusal text, each in the section its class takes.

## Producers and consumers

- **Events.** Producers: the stage-economics log, the queue file's history, the baseline file's history, a series file. Consumer: `kpi-review`.
- **The economics log is local to one clone.** On a clone without it `kpi-iteration-cost` lists nothing and turns `unread` after five closes. That is the intended signal here, where every close runs on one clone. An adopter that closes on several should not bind this member, and its text says so.
- **The decision line's fields.** The name, type and event drive the count, the idle limit and the retired state; `kpi-review` prints the iteration, reading, ref and reason to the next reviewer.
- **The record line.** Producer: the close. Consumer: `--enter-stage` at the next boundary, which tests its first word. A decision line's first word ends in a colon, so it matches no iteration name that is a slug, the form `--enter-stage --rename` holds a name to (lifecycle-kit/SPEC.md §bin/enter-stage.sh).
- **Satisfying value for each member obliged.** An unbound consumer writes nothing and is refused nothing. This repository's first close after this lands finds each measure `waiting` and records at once.

## Existing sections updated

- `doctrine-kit/DOCTRINE.md` rule *Name the revert signal first* (delta 1).
- `drift-kit/SPEC.md` §The KPI plugin contract, §The external series form, §Bundled KPIs, §The iteration-cost arm and §The queue-flow arm where they name their readers (delta 2), the new §The measure review and §Layout and configuration (delta 3), §The `/economics` skill (delta 5), §Testing (delta 8).
- `drift-kit/README.md`, its reading rule "trend, not level" included (deltas 2, 3).
- `lifecycle-kit/SPEC.md` §bin/enter-stage.sh, §The stamp protocol and §Layout and configuration's `LIFECYCLE_KIT_BOUNDARY_REQUIRE` row (delta 4).
- `native/src/emit/enter_stage.rs` and `lifecycle-kit/gate-tests/preflight-valve.test.sh`, the message and its case (delta 4).
- `.claude/commands/close.md` (deltas 6, 7) and `.claude/commands/economics.md` where it names the steps (delta 5).
- `scripts/drift-config.knobs`, `scripts/lifecycle-config.knobs`, `scripts/kpis.list` and the new `.workflow/kpi-decisions.txt` (delta 6).
- `drift-kit/templates/kpis.list` and `.workflow/release-declarations.md` (delta 8).
- `docs/drift-kit/SPEC.md`, `docs/lifecycle-kit/SPEC.md`, the doctrine's mirror and the other generated projections that `docs/generated-projections.md` lists (all deltas).

## Retired spellings

- `no disposition line naming the closing iteration` — prose (delta 4)
- `required boundary-disposition file not found` — prose (delta 4)

## Definition of Done

- [ ] `--emit kpi-review` prints the three measures `waiting` on this tree, and the boundary refuses without a record line.
- [ ] `none` is refused past the revert line, for an unread measure and past the idle limit.
- [ ] Delta 7 carries its answer, or is filed with the question.
- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds.
- [ ] **Merged with no information lost** — the sections are re-phrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Removals propagated** — each retired spelling is gone from the tree.
- [ ] **Gaps filed** — cross-component gaps found during the work are filed.
- [ ] The queue entry moved to Done in a stage before the drain stage.
