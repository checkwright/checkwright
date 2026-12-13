# SPEC amendment — scope sizes the unit set against the measured fixed cost

lifecycle-kit/templates/stages/scope.md's economic composition test weighs an iteration's fixed cost in prose and reads no figure. The stage-economics log already holds the figures. Read over three iterations, the stages and roles other than build (scope, spec, align, validate, close and supervision) cost about USD 25 of about USD 45 per iteration, while build cost 16 to 22, in the filer's reading. Re-read at this spec from the stage and cost columns of `.metric/stage-economics-log.txt`, the last three closed iterations summed to fixed costs of USD 22.7, 36.2 and 34.3 against build costs of 9.4, 33.9 and 18.8 (measured 2026-12-13, fan-out rows included). So an iteration pays most of its spend as fixed overhead. This amendment has drift-kit print the split per closed iteration, with the break-even unit count it implies. Scope reads those figures into its `Composition:` line and weighs the set against a batch floor the consumer selects, off by default (doctrine-kit/DOCTRINE.md, Policy-as-choice).

## What changes

### (1) `--emit iteration-cost` prints each closed iteration's fixed and per-unit cost {design-bearing}

drift-kit/SPEC.md gains a section, **The iteration-cost arm**, after §The queue-flow arm (**Not yet applied**):

- **Interface.** `bash gate-sdk/bin/run-gates.sh --emit iteration-cost [<n>]`, `<n>` a positive integer, default `5`, the number of trailing windows. Anything else is a usage error, exit 2.
- **Windows.** §The queue-flow arm's windows, read by the same function, so the two arms cannot disagree on which iterations closed. A window's label is its iteration name, and its unit count is that window's `drained` figure.
- **The split.** Each window's rows in `DRIFT_KIT_STAGE_ECONOMICS_LOG` are summed by their `<stage>` column with `DRIFT_KIT_FANOUT_SUFFIX` removed. A row whose stage `DRIFT_KIT_UNIT_STAGES` names is unit cost; every other row, `supervision` included, is fixed cost.
- **Rows.** One per window, oldest first: `<iteration> fixed <usd> unit <usd> units <d> per-unit <usd>`. The final row is `mean fixed <x> per-unit <y> break-even <b>`, where `<b>` is the smallest unit count at which the mean fixed cost per unit is at most the mean per-unit cost, the ceiling of `<x>` over `<y>`.
- **Cells that cannot price.** A sum holding a `≥usd` cell prints `≥` before its figure, and the mean then prints `≥` too. A sum holding an `n/a` cell prints `n/a`, and that window leaves the mean. A window with no log row, or with `units 0`, prints `n/a` in the cells it cannot fill and also leaves the mean. Fewer than one priced window prints `mean n/a (<reason>)`.
- **Degrade.** An absent log and every queue-flow degrade print one `n/a (<reason>)` line, exit 0. The arm is an `--emit-` member, so it registers no gate, spawns nothing past the git read queue-flow already makes, and writes nothing.
- **Honest limit.** A unit counted by `drained` is an entry that left the design-pending pool inside the window. A direct entry that never sat in the pool goes uncounted, so `per-unit` can read high for an iteration carrying one. Joining the log to a window by iteration name inherits the stamp's name. A window whose stamps were renamed finds no log row, prints `n/a`, and never mis-joins. The arm reads fixed cost as the log states it: a `supervision` row is §The stage-economics meter's attribution of a lead session, and the arm adds no second attribution.

The supervision rows of this tree's log carry an identical figure for two consecutive iterations, twice over. A lead session that spans two iterations may therefore be priced into both, which would overstate the fixed cost. That is the meter's attribution to settle, and it is filed as a gap, not built here.

§Layout and configuration gains `DRIFT_KIT_UNIT_STAGES` (default `build`): space-separated stage values whose spend scales with the unit count. A value that is not a stage-or-role token refuses at exit 2, naming the knob. §The `/economics` skill names the arm among its reads.

### (2) The composition line carries the figures, and a consumer-selected floor {design-bearing} {user-facing: the queue entry's deliverable names the batch floor}

lifecycle-kit/templates/stages/scope.md, the economic composition test, gains after "Cite it and weigh it here; do not re-derive the economics." (**Not yet applied**):

> Weigh it with the measured figures: `--emit iteration-cost` prints each closed iteration's fixed cost, its per-unit cost and the break-even unit count. Weigh the proposed set's size against the batch floor `LIFECYCLE_KIT_SCOPE_BATCH_FLOOR` selects. Under `off` there is no floor and the figures inform the argument alone. Under `break-even` the floor is the arm's `break-even`. Under `<n>` it is that count. A set below its floor is no refusal, since a lone urgent unit can still stand alone, but it argues why it stands below the floor, and Options offers the bundle that reaches it.

The `Composition:` line's two forms each gain a trailing clause, `; fixed <x> per-unit <y> floor <f|off>`, the first two figures copied from the arm's `mean` row, never hand-counted. Where the arm prints `n/a`, the clause carries its reason. Where the set's size is below a floor, the line adds why, as it already does where `<k>` is not above `<m>`.

lifecycle-kit/SPEC.md §Layout and configuration gains `LIFECYCLE_KIT_SCOPE_BATCH_FLOOR` (default `off`): `off`, `break-even`, or a positive integer. Anything else refuses at exit 2, naming the knob and the three forms. §templates/stages/'s scope bullet names the clause. The kit selects no floor: the right one depends on what a consumer's stages cost, which only its own log measures.

### (3) The lead's presence check covers the clause {mechanical}

lifecycle-kit/templates/lead.md §Opening an iteration, the presence check, reads the `Composition:` line as carrying its figures clause. An escalation whose line lacks the clause goes back to scope as one lacking the line does (**Not yet applied**). The check stays presence, never quality.

### (4) This tree binds its floor {mechanical}

`scripts/lifecycle-config.knobs` binds `LIFECYCLE_KIT_SCOPE_BATCH_FLOOR = break-even` under a `spec:` comment pointing at the scope template's test. The lead ruled `break-even` for this tree (2026-12-13, a lead envelope call, relayed at align), so the binding lands at that value. `off` would have left this tree with the figures alone.

## Producers and consumers

- **The arm's rows.** Producer: `--emit iteration-cost`, from the stage-economics log and the queue-flow windows. Consumers: scope's composition test, the `/economics` skill, and the operator ruling on a set.
- **The floor.** Producer: the consumer's lifecycle config. Consumers: scope's composition test, and the lead's presence check through the line's clause.

## Existing sections updated

- `drift-kit/SPEC.md` — §The iteration-cost arm, §Layout and configuration's knob, §The `/economics` skill's reads (delta 1).
- `docs/drift-kit/SPEC.md` — the mirror, regenerated (delta 1).
- `native/src/emit/iteration_cost.rs` — the new arm and its unit tests (delta 1).
- `native/src/emit/queue_flow.rs` — `windows`, shared with the new arm (delta 1).
- `native/src/emit/mod.rs` — the arm's registration (delta 1).
- `native/src/knobs/drift_kit.rs` — `DRIFT_KIT_UNIT_STAGES` and its validator (delta 1).
- `native/src/knobs/lifecycle_kit.rs` — `LIFECYCLE_KIT_SCOPE_BATCH_FLOOR` and its validator (delta 2).
- `lifecycle-kit/templates/stages/scope.md` — the economic composition test and the `Composition:` line (delta 2).
- `lifecycle-kit/SPEC.md` — §Layout and configuration's knob, §templates/stages/'s scope bullet (delta 2).
- `docs/lifecycle-kit/SPEC.md` — the mirror, regenerated (delta 2).
- `lifecycle-kit/templates/lead.md` — §Opening an iteration's presence check (delta 3).
- `scripts/lifecycle-config.knobs` — the floor binding (delta 4).

Probe for the roster: `git grep -n "Composition:"` and `git grep -n "queue_flow::windows\|economic composition"` over the tracked tree, excluding the queue and released posts. Its consumers are the scope template, its SPEC bullet, the lead template's presence check and the queue-flow module.

## Retired spellings

- None — the `Composition:` line gains a clause and keeps both its forms.

## Definition of Done

- drift-kit/SPEC.md states the arm and its knob, and lifecycle-kit/SPEC.md states the floor knob and the clause; both mirrors are regenerated.
- The arm prints the rows and the mean over this tree's log, degrades on each named shape, and its unit tests cover the split, the `≥` and `n/a` cells, and the break-even ceiling.
- The scope template and the lead's presence check carry the clause, and this tree's floor is bound at `break-even`.
- The native crate builds, and the battery, drift-kit's and lifecycle-kit's fixture suites, and the crate's tests are green.
