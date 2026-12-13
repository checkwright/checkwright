# SPEC amendment — a wait's tail is held to the read-only roster, and the watch reads its conclusion apart

The shell guard refused a backgrounded off-turn watch spelled `until <run state>; do sleep N; done; gh run view <id> --json conclusion` as an unrecorded producer. The same loop with no tail passed. The shape is the one this amendment settles. Rule `background_no_record`'s exemption (2) holds a wait loop's condition only to the writes its text shows, so a remote reader polls there freely. But it holds each statement outside a loop to rule `bounded_wait`'s clause (d), a read-only pipeline led by a `GUARD_KIT_RO_BINS` member. `gh` is not on that roster, so a conclusion read after the loop owes the record. A guard verdict probe on that spelling returned `block`. The same loop with an `echo` tail returned `advise`.

The deliverable leaves two repairs open, a guard reading or a binding spelling, for the spec stage to choose between. This amendment takes the spelling and keeps the guard's verdict. The tail's roster test is what refuses `until <cond>; do sleep N; done; make build`, the build that waits for its input. `guard-kit/guard-tests/background-cases.tsv` pins that refusal at line 56. Holding a tail only to its shown writes, as the condition is held, would admit that build. The text tells a remote read from a build no better in a tail than in a condition, and the condition's honest limit admits the build there. A wait needs no tail to read its own outcome, because the session reads it on waking. So the narrower spelling costs one call, and the wider reading would admit an unrecorded producer.

## What changes

### (1) Exemption (2) states why a tail takes the roster test while a condition does not {design-bearing}

guard-kit/SPEC.md §The rule roster, rule `background_no_record`, exemption (2)'s bullet **The lead and the tail are the measured wait's own shape** gains a closing sentence (**Not yet applied**):

> A tail is held to the read-only roster, where a condition is held only to the writes its text shows. A command after a wait is the work the wait was for, as a build waiting on its input is, and its text no more tells a remote read from a build than a condition's does. So a remote read in the tail, such as a CI client reading a run's conclusion, owes the record. The session reads that outcome in a call of its own once the wait returns.

### (2) The decision table pins the remote-read tail {mechanical}

`guard-kit/guard-tests/background-cases.tsv` gains one row beside the rows at lines 64 and 89, at the current verdict:

    block	true	until gh run view 12 --json status 2>/dev/null | grep -q completed; do sleep 30; done; gh run view 12 --json conclusion

No verdict moves. Rule `background_no_record` already returns `block` on this text. The row holds the ruling against a later widening of the tail test. So the close binding's rule, *A close promotes a verdict-moving guard change and never lands one*, is not engaged.

### (3) This tree's `push-budget` binding spells the wait with no tail {mechanical}

In `.claude/commands/close.md`, the `push-budget` slot's sentence naming the recorded backgrounded watch and the `gh run view <id> --json conclusion` read gains this clause (**Not yet applied**): a backgrounded wait on a run's state is the loop alone, or the loop followed only by a read-only pipeline, and the conclusion read is a call of its own once the wait returns.

That sentence is the same one the close-watch-wait-reaping unit's binding delta rewrites in the same batch. Build lands both edits in one pass over the slot, and neither unit's text displaces the other's.

## Producers and consumers

- **The refusal.** Producer: rule `background_no_record`, at before-tool-call, on a backgrounded wait whose tail fails clause (d). Consumer: the session, which re-issues the wait without the tail and then reads the conclusion in its own call. The rule's existing corrective names both shapes that owe no record.
- **The row.** Producer: delta 2. Consumer: `--run-guard-tests`, on every guard-kit fixture run and on the Windows leg's decision-table run.
- **The spelling.** Producer: delta 3. Consumer: the closing session and any watcher it dispatches, which read the slot when they launch a wait.

## Existing sections updated

- `guard-kit/SPEC.md` — §The rule roster, rule `background_no_record`, exemption (2)'s lead-and-tail bullet (delta 1).
- `docs/guard-kit/SPEC.md` — the mirror, regenerated (delta 1).
- `guard-kit/guard-tests/background-cases.tsv` — the remote-read tail row (delta 2).
- `.claude/commands/close.md` — the `push-budget` binding (delta 3).

Probe for the roster: `guard-verdict --background` on the spelling with a `gh` tail, then with an `echo` tail, plus a read of exemption (2)'s bullets and of the background-cases table.

## Retired spellings

- None — the amendment adds a sentence, a table row and a clause, and renames nothing.

## Definition of Done

- guard-kit/SPEC.md states the tail's roster test and its grounds, and its mirror is regenerated.
- The new background-cases row passes under `--run-guard-tests`, and guard-kit's fixture suite and the battery are green.
- The `push-budget` binding spells the no-tail wait and the separate conclusion read.
