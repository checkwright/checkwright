# SPEC amendment: adopter-craft-rules

Pairs `adopter-craft-rules`. An adopter proposed three craft rules from its own delivery: rigor sized to how reversible and how reused a change is, a unit that deletes what it leaves behind, a revised direction included, and a done that waits on its outcome check. This amendment adds the three to doctrine-kit/DOCTRINE.md's craft section in generic form. Each is cuttable alone, and the deltas run in the order the set record keeps them, the first cut last.

**What the tree does today**, each bullet with the probe that settled it:

- The craft section ends at *A project shipping a tool its adopters run is that tool's first adopter*. Each rule carries *Under agent work*, *Enforced by* and its own `*Stages:*` paragraph. Probe: `grep -n '^[0-9]*\. \*\*\|Stages:' doctrine-kit/DOCTRINE.md | tail -n 4`.
- *Non-additive change ships its migration* tests a migration on a copy and never on live state, with no bound on the rigor a one-time change takes. Probe: `grep -n 'Non-additive change ships' doctrine-kit/DOCTRINE.md`.
- *Enforcement-first* ranks removing a duplicate above gating it but obliges no unit to delete what it leaves unused, duplicated or superseded; no rule sweeps what a superseded path produced when a direction is revised, and *Scope-gated intake* sends a debt-shaped gap to the closing stage's drain with no rank for a removal too large for it. Probe: `grep -n 'Enforcement-first\|closing stage.s drain' doctrine-kit/DOCTRINE.md`.
- A later stage may revise a direction on better facts, with no form for saying so. Probe: `./native/target/release/checkwright-gates --emit md-section lifecycle-kit/SPEC.md "The steering vocabulary"`.
- No rule ties an entry's done to a check of its outcome, or measures a move of code by what of its source survives. *Name the revert signal first* names a process change's baseline before it lands, never an entry's check. Probe: `grep -n 'outcome\|verbatim' doctrine-kit/DOCTRINE.md`, whose hits are that rule and *Quiet green, loud red*'s verbatim failure output.

## What changes

Each rule appends at the craft section's end, numbered on from the last rule there when it lands, in the order below. No rule is renumbered, and no new text cites a rule by its number: a rule is named by its bold name.

### (1) *Rigor matches reversibility and reuse* {design-bearing} {user-facing: a new craft rule, the adopter's first proposal; cut last}

**Not yet applied.** The craft section gains:

> **Rigor matches reversibility and reuse.** A change made once and never reused, such as a one-time repair of stored data, ships as one unit with the cheapest sound rollback: a backup taken first, and the change and its restore rehearsed once on a copy. A review of it blocks only on lost data or a rollback that fails, and records any other finding without holding the change. A change consumers receive, or one that runs again, keeps its full rigor. This bounds the rehearsal *Non-additive change ships its migration* asks to one run for a change made once, and never waives it. How many review rounds a one-time change takes is the adopter's calibration.
>
>     *Under agent work:* a reviewing agent brings the same rigor to every change it reads, so a change that runs once collects round after round of findings, each round costing more than the change's whole risk. The one risk that matters, lost data with no way back, is the one a backup and a single rehearsal retire.
>
>     *Enforced by:* convention, or a review-round cap the consumer binds. Whether a change is one-time is its author's claim, read at review.
>
>     *Stages:* spec, build

### (2) *Done means its outcome check passed* {design-bearing} {user-facing: a new craft rule, the adopter's third proposal with the survival measure folded in; cut second}

**Not yet applied.** The craft section gains:

> **Done means its outcome check passed.** An entry whose value is an outcome rather than an artifact names, when it is planned, the check that will show the outcome: an oracle that reads it, a measurement, a consultation, or its owner's acceptance. Acceptance is opt-in per entry and never the default. The entry is done when that check passes, not when its work lands, and an entry naming no check closes as before. A move of existing code is checked as a move, by what of its source survives: copied verbatim, renamed mechanically, adapted at one seam, and every other changed hunk justified. An outcome check passes a rewrite as readily as a move. This is *Name the revert signal first*'s sibling for planned work: that rule names a process change's signal before it lands, and this one names an entry's check before its work starts.
>
>     *Under agent work:* an agent closes an entry when its work lands and its gates pass, and a green gate says the artifact is well formed, never that the outcome happened. An agent asked to move code rewrites it as readily as it copies it, and the behavior tests pass either way, so only a survival measure tells the two apart.
>
>     *Enforced by:* convention. No check yet refuses a close whose named check has no recorded result. One would read the entry's named check at planning and that check's recorded result at the close.
>
>     *Stages:* scope, build, close

### (3) *A unit deletes what it leaves behind* {design-bearing} {user-facing: a new craft rule, the adopter's second proposal widened to a general deletion rule, the revised direction its instance, with the deletion sweep and the removal rank folded in; cut first}

**Not yet applied.** The craft section gains:

> **A unit deletes what it leaves behind.** A unit deletes, in the change that lands it, what it leaves unused, duplicated or superseded, and no later cleanup step is assumed to catch it. A revised direction is the instance most often missed. The unit that lands a direction disposes of each open entry the direction contradicts, closing or rewriting it, so no later plan is built on it. A later stage that revises a direction states the revision as one in its hand-back, and the session relaying that hand-back carries it to whoever gave the direction. A revision is never left implicit in a plan's cut. It lists what the superseded path produced, each item marked delete or keep with a reason, and it is done when the deletions land. Removing what earlier work left behind ranks by what it removes, never as a feature that adds nothing. Whether a change reports its lines added beside its lines deleted, or a gate measures dead and duplicate code, is the adopter's calibration.
>
>     *Under agent work:* an agent stops once the new path works, and the old one still compiles and passes, so nothing it reads says it is dead. An agent plans from the entries it reads, and a contradicted entry reads as live work until something closes it. A revision folded silently into a plan's cut leaves the direction's giver believing the old path stands. And dead-code deletion finds only unreachable code, so a superseded path still wired beside its replacement survives every sweep, and only the list of what it produced finds it.
>
>     *Enforced by:* convention. *Enforcement-first* ranks removing a duplicate above gating it, and this rule makes a unit's own leavings its own to remove. What a change superseded, whether an entry contradicts a direction, and whether a revision reached its giver leave nothing a check reads.
>
>     *Stages:* scope, spec, build

The revision is stated and relayed, not returned to the direction's giver before work proceeds on it. The stricter form, which narrows what a later stage may revise on its own, is filed to the gap inbox against the steering vocabulary's owner, for that owner's own unit.

## Producers and consumers

- **The rules.** Producer: doctrine-kit/DOCTRINE.md's craft section. Consumers:
  - `--emit stage-rules`, one pointer per rule its trailer names, read off the list's number. Probe: `./native/target/release/checkwright-gates --emit stage-rules build | tail -n 3`.
  - `check-doctrine-registration`'s assertion D, one well-formed trailer per rule.
  - The generated docs mirror, regenerated by the command its freshness gate prints.
- **Point 5.** No digest changes, since a craft rule carries none, so every consumer's always-loaded block stays byte-identical. No corpus narrows and no exit changes.

## Existing sections updated

Roster probe: `git grep -n 'first adopter\.\*\*' -- doctrine-kit docs/doctrine-kit`, run over the doctrine's surfaces.

- `doctrine-kit/DOCTRINE.md`, the craft section (deltas 1, 2, 3).
- `docs/doctrine-kit/DOCTRINE.md`, the generated mirror (deltas 1, 2, 3).
- `.workflow/release-declarations.md`: a *Behavior changes* bullet led by `--emit stage-rules` naming each landed rule's new pointer, with its problem-and-probe field (deltas 1, 2, 3). Where the release-note unit's own `--emit stage-rules` bullet already sits on the surface, this unit extends that bullet rather than adding a second and writes no second field. Where it does not, this unit's bullet carries the field and the release-note unit extends it.

## Retired spellings

- None — rules are added and none is renamed.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** each rule states the practice, and its grounds sit in *Under agent work*.
- [ ] **Merged with no information lost:** the craft section reads as one document, no earlier rule renumbered.
- [ ] **Amendment deleted:** this file is removed on merge (`ls doctrine-kit/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `adopter-craft-rules` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
