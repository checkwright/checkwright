# SPEC amendment — removing the cause outranks gating it

*Enforcement-first* ranks removing a duplication above gating it, and that ranking reads narrower than the rule means: a surface that need not exist and a convention the work need not follow are the same structural fix, and an agent holding the duplication wording reaches for a check against a recurring finding without asking whether the convention producing it need exist. This amendment widens the ranking to the cause, naming duplication, a surface and a convention as its instances, and carries the widening into the digest, the installed always-loaded line, and the two sentences elsewhere that cite the ranking.

## What changes

### (1) Enforcement-first ranks removing the cause above gating it {mechanical} {user-facing: the entry's deliverable, kept by the lead's unit-set ruling of 2026-12-14 in the set record}

Replacement for doctrine-kit/DOCTRINE.md rule 2 (*Enforcement-first*), the first paragraph's sentences from "The mechanism is bought against a budget" to its end (**Not yet applied**):

> The mechanism is bought against a budget — gate count, runtime, maintenance — so the strongest form is structural: remove the cause, so the defect class cannot recur and no gate is owed. A duplication, a surface that need not exist, and a convention the work need not follow are its instances, removed by deleting the copy, collapsing the surface or dropping the convention. A removed cause with no gate outranks a kept cause with a gate; a cause kept on purpose is the exception and carries its defence (the amendment template's sanctioned-copy rule is the model).

Replacement for the second paragraph's opening clause (**Not yet applied**): "But for a cause that must stay, such as a drift-prone surface that must exist, the gate is cheap insurance and is owed." The rest of that paragraph, the false-positive carve-out and its cadence, is kept as written: it excuses a *missing* gate on a cause that stays, and the widening moves nothing it says.

Replacement for the *Under agent work* paragraph (**Not yet applied**):

> *Under agent work:* an unenforced rule is a rule the next session cannot see; a gate is the only carrier of intent that survives a fresh context window. An agent meeting a recurring finding reaches for a check against it and never asks whether the convention producing it need exist, so the cause stays, and the check and the findings it raises are paid for on every change.

### (2) The digest and the always-loaded line follow {mechanical} {user-facing: the entry's deliverable, as delta 1}

Replacement for rule 2's trailer (**Not yet applied**):

> *Digest:* the fix and the gate that catches it land in one unit; removing the cause outranks gating it.

The installed line follows by re-running `--install-doctrine`, never by hand. The always-loaded file's delta is **one line changed, none added or removed**: in `CLAUDE.md`'s doctrine block the *Enforcement-first* bullet's `removing the duplication outranks gating it.` becomes `removing the cause outranks gating it.` §check-doctrine-registration assertion F holds the bullet to the trailer verbatim.

### (3) The two sentences citing the ranking follow it {mechanical}

- doctrine-kit/DOCTRINE.md *A unit deletes what it leaves behind*, its *Enforced by* sentence (**Not yet applied**): "*Enforcement-first* ranks removing a cause above gating it, and this rule makes a unit's own leavings its own to remove."
- gate-sdk/SPEC.md, the paragraph opening **No gate reads this rule, and that is ruled rather than deferred.**, its last sentence (**Not yet applied**): "Enforcement-first's ranking of removing the cause above gating it points at one stated rule plus behavioral coverage, never a static scanner that would green the case it was bought for."

gate-sdk/SPEC.md's sentence ending "removing the duplication outranks gating it" in its CI-step paragraph stays: it names an instance, which the widened rule keeps true.

## Producers and consumers

- **Producer:** doctrine-kit/DOCTRINE.md rule 2 and its `*Digest:*` trailer.
- **Consumers:** `--install-doctrine`, which writes the digest bullet into a consumer's always-loaded file; `check-doctrine-registration` assertion F; every session reading the doctrine or the installed digest; the two citing sentences in delta 3.
- **Release surface:** an adopter re-vendoring `DOCTRINE.md` and re-running `--install-doctrine` meets one changed digest line; the release note names it with that probe.

## Existing sections updated

The roster is from `git grep -nE "duplication outranks|removing the duplication|No duplication with no gate|removing a duplicate|duplicate above gating"` and `git grep -ln "the fix and the gate that catches it"` over the tree at the spec stage's entry, dated release posts excluded.

- `doctrine-kit/DOCTRINE.md` rule 2 — deltas 1, 2; *A unit deletes what it leaves behind* — delta 3.
- `CLAUDE.md` doctrine block — delta 2, by `--install-doctrine`.
- `gate-sdk/SPEC.md` — delta 3.
- `docs/doctrine-kit/DOCTRINE.md` — all deltas, by regenerating the mirror (docs/generated-projections.md).
- `docs/gate-sdk/SPEC.md` — delta 3, by regenerating the mirror.

## Retired spellings

- `No duplication with no gate outranks duplication with a gate` — replaced by delta 1's cause ranking.
- `removing the duplication outranks gating it` as the digest's summary — replaced by delta 2; the spelling survives in gate-sdk/SPEC.md's CI-step paragraph as an instance, per delta 3.

## Definition of Done

- [ ] Rule 2, its digest, *A unit deletes what it leaves behind*'s sentence and gate-sdk/SPEC.md's sentence carry the replacement text, and every **Not yet applied** marker here is gone.
- [ ] `--install-doctrine` re-run, `CLAUDE.md`'s one line changed, `check-doctrine-registration` green.
- [ ] The docs mirrors regenerated.
- [ ] Battery and suites — the full battery green and the doctrine-kit fixture suite run.
- [ ] The entry moves to Done at a stage before the drain stage, in the build commit that lands the last item.
