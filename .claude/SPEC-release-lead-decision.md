# SPEC amendment: release-lead-decision

Pairs `release-lead-decision-trigger`. The close binding's release policy fires a release on a list of triggers, and the only one an adopter's need fits is *Explicit operator direction*. A release the lead can decide on the record therefore routes to the operator, who adds nothing to it, or is recorded as the operator's when the lead decided it. This amendment adds a trigger whose basis is a lead decision and records that class in the disposition line. It changes the close binding alone.

**What the tree does today**, each bullet with the probe that settled it:

- The trigger list is `.claude/commands/close.md`'s *release-policy*, and no other surface lists release triggers: `git grep -n -i -e 'release trigger' -e 'trigger fires' -e 'operator-direction trigger' -- ':!docs/posts' ':!TASK-QUEUE.md' ':!*/SPEC-*.md'` names only that file among release surfaces.
- lifecycle-kit ships the disposition line's grammar, `<iteration> release <version|none|deferred:<version>> — <basis>`, and no criteria list: the bump criteria are consumer release policy, and the kit wires no gate over the value (lifecycle-kit/SPEC.md §templates/stages/, the release-disposition step).
- lifecycle-kit/SPEC.md §The steering vocabulary already names the class this trigger needs: a **decision** is a lead's or a stage session's call inside its own authority, landing with no authority stamp, its landing commit its provenance. A relay states the class, and inflating a lead's call into the operator's is the misnaming that section exists to prevent.
- The binding is held under the surface ratchet at `.workflow/surface-ceiling.txt`'s `.claude/commands/close.md` row (`grep -n close.md .workflow/surface-ceiling.txt`).

lifecycle-kit is therefore unchanged: the class exists in its vocabulary, the basis is free text in its grammar, and the trigger is a criterion, which the kit leaves to the consumer.

## What changes

### (1) The adopter-need trigger {design-bearing} {user-facing: operator direction, 2026-11-29, in a lead session — "Stop relying on me for decisions where I cannot add value."}

**Not yet applied**: `.claude/commands/close.md`'s trigger list gains, after *Explicit operator direction*:

> - **An adopter's need, by lead decision** (operator direction, 2026-11-29: "Stop relying on me for decisions where I cannot add value.") — an adopter running a release needs the next one for a fix or feature this iteration lands on its ask, the ask on record in the set record or the landed entry. The lead decides it, or the close session where no lead is live, and the operator is not asked. The basis states the class and the need: `lead decision: <the need>`, naming the entry and never the adopter.

The trigger fires only for a qualifying iteration, as every trigger in the list does: one whose declarations derive a bump.

- **Why a lead decision and not a direction.** The need and the ask are both on record, so the operator would judge nothing the record does not already hold. A decision is the class for a call inside the lead's authority, and recording it as one keeps the operator-direction trigger for what only the operator can answer.
- **Why the basis names the entry and never the adopter.** The disposition file is tracked in a public tree. The entry carries the ask, so the basis can point at it without naming who asked.
- **Honest limit.** No gate tells a recorded need from an invented one, and no gate holds the basis to its class. The disposition-basis class is a later unit's gate, `disposition-basis-class`, which reads the basis this trigger writes.

### (2) The ratchet re-stamp {mechanical}

**Not yet applied**: the commit that lands delta 1 re-stamps `.workflow/surface-ceiling.txt`'s `.claude/commands/close.md` row with `bash gate-sdk/bin/run-gates.sh --emit always-loaded --ceiling`, committed with the growth (context-kit/SPEC.md §The surface ratchet).

## Producers and consumers

- **The trigger.**
  - Producer: the lead, or the close session where no lead is live, at the release-disposition step, reading the set record or the landed entry for the adopter's ask.
  - Deployed: this repo's close, under its live lead; its first use is the close of the iteration that lands it, whose set record already holds an adopter-driven cut.
  - Consumer: the close session, which runs RELEASING.md's tag, GitHub Release and badge steps when it fires, as for any trigger.
- **The `lead decision:` basis.** Producer: the close session, stamping the disposition line. Consumers:
  - lifecycle-kit's boundary require-check (`LIFECYCLE_KIT_BOUNDARY_REQUIRE`), which reads the line's first token and never the basis, so the basis passes unread.
  - The outstanding-deferral derivation, which reads the value field and never the basis.
  - A reader auditing a release's authority, who reads the class from the basis.
  - The later `disposition-basis-class` gate, a deferred entry that reads the basis class; until it lands the basis is read by the auditing reader alone.
- **Point 2, roster-holding readers.** The trigger list is the only roster of release triggers, by the probe above. The binding's other readers name its slots or its push budget and never its triggers: `git grep -n 'commands/close.md' -- ':!docs/posts' ':!TASK-QUEUE.md'` names `CLAUDE.md`, `RELEASING.md`, `.claude/agents/hotfix-session.md`, the ratchet row, and two lifecycle-kit gate tests that build their own scratch `close.md`. None moves.
- **Point 5, narrowing.** None. The change adds a trigger and narrows no reader.
- **Point 6, every member.** None. The trigger obliges no corpus.

## Existing sections updated

Roster probe: `git grep -n 'commands/close.md' -- ':!docs/posts' ':!TASK-QUEUE.md'` and `git grep -n -i -e 'release trigger' -e 'trigger fires' -- ':!docs/posts' ':!TASK-QUEUE.md' ':!*/SPEC-*.md'` over the tracked tree.

- `.claude/commands/close.md` *release-policy*, the trigger list (delta 1).
- `.workflow/surface-ceiling.txt`, the `.claude/commands/close.md` row (delta 2).

## Retired spellings

- None — the change adds a trigger and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the binding's trigger bullet carries its condition, its decider, its basis form and its authority, and no grounds.
- [ ] **Merged with no information lost** — the bullet reads as one of the trigger list's, in its form.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls .claude/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the close of the iteration that lands this stamps its disposition line with a `lead decision:` basis naming the set record's adopter-driven cut, with no operator ask.
- [ ] **Entry moved** — `release-lead-decision-trigger` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
