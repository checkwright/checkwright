# SPEC amendment — a one-shot artifact dies with its run

No doctrine rule sets a lifetime for an artifact made for one task. A script, note or copy an agent makes for one task outlives the task in an ignored scratch directory, and a later session reads it as precedent and re-edits it in place of the tool's current verb, reviving a workaround for a defect since fixed. *Spec-over-precedent* bars reading such an artifact as ground truth, and *Re-verify volatile state before a git history rewrite* names scratch outliving its session for one case; neither sets a lifetime. This amendment adds one methodology-maintenance rule, its digest line and the always-loaded bullet that follows from it.

**A standalone rule, not a clause (stage decision, not a ruling).** The candidate host clauses each govern something else: *Spec-over-precedent* governs what a reader trusts, not what a writer leaves; *Re-verify volatile state* governs one git operation; *A project shipping a tool its adopters run is that tool's first adopter* governs the tool's domain, so a one-shot script there is a gap in the tool, while an artifact's lifetime holds for every artifact, in the tool's domain or not. A clause in any of them would bind a narrower reader than the rule's. The rule is methodology-maintenance because it bears on every surface a session leaves behind, which is why the entry asks for a digest line.

## What changes

### (1) A new methodology-maintenance rule, *Artifact lifetime* {mechanical} {user-facing: the entry's deliverable, kept by the lead's unit-set ruling of 2026-12-14 in the set record}

The rule is appended to doctrine-kit/DOCTRINE.md's `## Methodology-maintenance rules` as its last rule, after *Absence statements* (**Not yet applied**):

> **Artifact lifetime.** A script, note, copy or extract made for one task is deleted when that task's run ends, never left for a later session to find. An artifact kept past its run names, beside it, what cites it or what retires it — the surface that reads it, or the event that deletes it — and one naming neither is a one-shot artifact, whatever its age. An ignored directory sets no lifetime: an ignored file outlives its session as surely as a tracked one. *Under agent work:* an agent reads any artifact it can see as precedent. A one-shot script left behind is re-run or re-edited in place of the tool's current verb, reviving a workaround for a defect since fixed, and a stale note is trusted over the tree it summarized. *Spec-over-precedent* bars trusting such an artifact; this rule removes it before anyone can. *Enforced by:* construction, where a tool provides it — context-kit's session-start scratch sweep reclaims scratch unmodified past its horizon ([context-kit/SPEC.md](../context-kit/SPEC.md) §The session-context hook), and lifecycle-kit's iteration-boundary wipe clears the scratch directory at each iteration's start ([lifecycle-kit/SPEC.md](../lifecycle-kit/SPEC.md) §bin/enter-stage.sh). Each spares a declared keep-list, the configuration form of *names what cites it*. Elsewhere convention: whether an artifact outside a swept directory was one-shot is its author's claim.
>
>     *Digest:* a one-shot script, note or copy dies with its run; a kept one names what cites or retires it.

Its number is the position it lands at. Inserting it ahead of the engineering-craft register renumbers every craft rule by one. No live surface cites a craft rule by number (the probe below), so the renumber moves no citation, but `--emit stage-rules` prints the shifted numbers and the release note names the renumber.

**If `decision-durability` lands in the same build batch**, its rule is also a methodology rule and lands after this one; the craft rules then shift by two in one renumber, and one release-note line names both. **If it does not**, this rule alone shifts them by one.

### (2) The installed digest gains one bullet {mechanical} {user-facing: as delta 1}

`--install-doctrine` re-run writes the new bullet; the always-loaded file's delta is **one line added, none changed or removed**: `- **Artifact lifetime** — a one-shot script, note or copy dies with its run; a kept one names what cites or retires it.`, after the *Absence statements* bullet in `CLAUDE.md`'s doctrine block. `check-doctrine-registration` assertions B, C, E and F hold the rule, its trailer and the bullet in lockstep. `CLAUDE.md` is a governed surface under `check-surface-ratchet`, so the landing commit carries the ceiling `--emit always-loaded --ceiling` prints for the growth.

## Producers and consumers

- **Producer:** the new rule and its `*Digest:*` trailer.
- **Consumers:** `--install-doctrine`; `check-doctrine-registration`; `--emit stage-rules`, whose printed craft-rule numbers shift; every session reading the doctrine or the installed digest.
- **Release surface:** an adopter re-vendoring `DOCTRINE.md` and re-running `--install-doctrine` meets one added digest line and renumbered craft rules; the release note names both with that probe.

## Existing sections updated

The roster is from `git grep -nE "(rule|Rule|rules) (1[6-9]|[2-4][0-9])\b"` over the tree at the spec stage's entry, dated release posts and the queue excluded, which finds no live by-number craft-rule citation, and from `git grep -ln "Absence statements"` for the surfaces carrying the methodology roster's tail.

- `doctrine-kit/DOCTRINE.md` `## Methodology-maintenance rules` — delta 1; the craft rules' numbers — delta 1.
- `CLAUDE.md` doctrine block — delta 2, by `--install-doctrine`.
- `.workflow/surface-ceiling.txt` — delta 2, the growth's ceiling (`CONTEXT_KIT_CEILING_FILE`).
- `docs/doctrine-kit/DOCTRINE.md` — all deltas, by regenerating the mirror (docs/generated-projections.md).

## Retired spellings

- None — the rule and its name are new, and a renumber is no literal substitution (canon-kit/SPEC.md §check-amendment-retired-spelling).

## Definition of Done

- [ ] The rule and its trailer land as the last methodology rule, and every **Not yet applied** marker here is gone.
- [ ] `--install-doctrine` re-run, `CLAUDE.md`'s one bullet added, its ceiling committed with it, and `check-doctrine-registration` green.
- [ ] The docs mirror regenerated.
- [ ] Battery and suites — the full battery green and the doctrine-kit fixture suite run.
- [ ] The entry moves to Done at a stage before the drain stage, in the build commit that lands the last item.
