# SPEC amendment: backup-outside-tree

Pairs `doctrine-backup-outside-tree`. An agent's backup copy of a file under edit, left in a working tree a scanner reads, carries the original's content without the original's exemption: a deny scan exempting the live file by path refuses every commit that stages the copy. No craft rule covers where a copy is left. This amendment adds it to rule 21 as a corollary.

**What the tree does today**, each bullet with the probe that settled it:

- Rule 21, *Config edits are merges, not rewrites*, governs an edit's scope and routes to build alone. Probe: `grep -n '^21\.' -A3 doctrine-kit/DOCTRINE.md`.
- A craft rule's stage pointer is one line per rule in the session brief. Probe: `bash gate-sdk/bin/run-gates.sh --emit stage-rules build | wc -l`.

## What changes

### (1) Rule 21 gains the backup corollary {design-bearing} {user-facing: the entry's direction, settled as rule 21's corollary}

**Not yet applied.** In doctrine-kit/DOCTRINE.md rule 21, after the sentence ending "not damaged content." and before *Under agent work:*, insert:

> The corollary is an edit's footprint: a backup copy of a file under edit is never left inside a working tree a scanner reads. The copy carries the original's content without its exemptions, which a scan grants by path. It goes outside the tree, or version control is the backup.

The *Under agent work* line gains, at its end: "And it leaves a backup beside the file it edits, which the next commit's scan reads as new content."

The *Enforced by* line gains, at its end: "A stray copy is caught only when its content trips a scan, which is the failure itself, not a check."

- **Why a corollary and not a rule of its own.** Both halves keep an edit to what it was asked to touch, the write's scope and the copy's place, and both are build-stage acts. A rule of its own adds a pointer line to every build brief; the corollary adds none.
- **Why not *A second source of a fact*.** Those rules govern a fact kept twice by intent. A backup is an artefact nobody means to keep, and the harm is the scan reading it, not the two copies drifting.

## Producers and consumers

- **Rule 21's corollary.** Producer: doctrine-kit/DOCTRINE.md. Consumers: `--emit stage-rules build`, whose pointer line names rule 21 unchanged; the docs mirror.
- **Point 5.** No trailer, digest or rule name changes, so every derived surface but the mirror is byte-identical.

## Existing sections updated

Roster probe: `git grep -n 'Config edits are merges' -- .`, run over the tracked tree.

- `doctrine-kit/DOCTRINE.md`, rule 21 (delta 1).
- `docs/doctrine-kit/DOCTRINE.md`, the generated mirror (all deltas).

## Retired spellings

- None — rule 21 keeps its name.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the corollary states the practice, its grounds in *Under agent work*.
- [ ] **Merged with no information lost:** rule 21 reads as one rule with its corollary.
- [ ] **Amendment deleted:** this file is removed on merge (`ls doctrine-kit/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `doctrine-backup-outside-tree` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
