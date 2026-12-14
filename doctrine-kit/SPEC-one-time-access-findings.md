# SPEC amendment — the one-time waiver reaches only what a rollback reverses

*Rigor matches reversibility and reuse* lets a review of a one-time change block only on lost data or a failed rollback. A one-time access or permissions repair that grants the wrong principal loses no data and rolls back cleanly, yet the restore does not undo the exposure the grant opened, so the rule as written lets such a repair ship over an unheld finding. This amendment bounds the waiver to the effects a rollback reverses and keeps a finding that the change is wrong blocking.

## What changes

### (1) The review waiver is bounded by what the rollback reverses {mechanical} {user-facing: the entry's deliverable, kept by the lead's unit-set ruling of 2026-12-14 in the set record}

Replacement for doctrine-kit/DOCTRINE.md *Rigor matches reversibility and reuse*, its statement paragraph (**Not yet applied**):

> **Rigor matches reversibility and reuse.** A change made once and never reused, such as a one-time repair of stored data, ships as one unit with the cheapest sound rollback: a backup taken first, and the change and its restore rehearsed once on a copy. The waiver reaches only what that rollback reverses. A review of such a change blocks on lost data, on a rollback that fails, and on a finding that the change is wrong — it does not do what it claims, or it grants access to a principal that should not hold it — since what was read or exposed before a restore stays read or exposed after it. It records any other finding without holding the change. A change consumers receive, or one that runs again, keeps its full rigor. This bounds the rehearsal *Non-additive change ships its migration* asks to one run for a change made once, and never waives it. How many review rounds a one-time change takes is the adopter's calibration.

The rule keeps its list position; its number moves with any methodology rule inserted ahead of it, so it is named, never numbered, wherever it is cited.

Replacement for the rule's *Under agent work* paragraph (**Not yet applied**):

> *Under agent work:* a reviewing agent brings the same rigor to every change it reads, so a change that runs once collects round after round of findings, each round costing more than the change's whole risk. Lost data with no way back is retired by a backup and a single rehearsal. An exposure is not: a wrong grant loses no data and restores cleanly, so a reviewer holding only the data-loss test waves it through.

The *Enforced by* and *Stages:* trailers are kept as written.

## Producers and consumers

- **Producer:** doctrine-kit/DOCTRINE.md *Rigor matches reversibility and reuse*.
- **Consumers:** sessions at the stages its `*Stages:*` trailer names, through `--emit stage-rules`; a consumer's review-round cap where it binds one. No digest line: the rule is engineering-craft, so the always-loaded file does not change.

## Existing sections updated

The roster is from `git grep -n "Rigor matches reversibility"` over the tree at the spec stage's entry, dated release posts excluded; every hit outside the rule itself names it without restating its waiver.

- `doctrine-kit/DOCTRINE.md` *Rigor matches reversibility and reuse* — delta 1.
- `docs/doctrine-kit/DOCTRINE.md` — delta 1, by regenerating the mirror (docs/generated-projections.md).

## Retired spellings

- `A review of it blocks only on lost data or a rollback that fails` — replaced by delta 1's bounded waiver.

## Definition of Done

- [ ] *Rigor matches reversibility and reuse* carries the replacement text and every **Not yet applied** marker here is gone.
- [ ] The docs mirror regenerated.
- [ ] Battery and suites — the full battery green and the doctrine-kit fixture suite run.
- [ ] The entry moves to Done at a stage before the drain stage, in the build commit that lands the last item.
