# SPEC amendment: a suite declares the paths its reuse reads

Amends `evidence-kit/SPEC.md` §Layout and configuration (the knob list, the table validator and the declared families) and §bin/run-validate.sh (the reuse read), for queue entry `suite-reuse-reach`. `--run-validate` reuses a suite only over content equal outside one global list of ignored paths, `EVIDENCE_KIT_REUSE_IGNORE`, so a fix anywhere outside that list reruns every reused suite.

**The ruled shape, kept.** A suite may declare the paths it reads, and its line is reused while those hold still.

**A ruling at this stage, the lead's on the question this stage asked:** this unit ships the declared path reach alone. A reach derived from the crate's module edges is split off as its own costed Deferred entry, `suite-reuse-module-reach`. The ground is a soundness finding at authoring. A textual closure over `use`, `crate::` and `super::` edges misses an `impl` block, which may sit in any module of the crate and is reached by method resolution with no path naming it. So a closure-derived reach would reuse a suite over changed behaviour, a false pass that only the remote oracle at push would catch. A probe at authoring over the last 260 `fix` commits: 30 touch nothing under `native/`, which the declared reach spares; 133 touch only leaf modules, which only a sound module reach would spare.

**Stage decisions, inside the ruled envelope:**

- *The reach is a per-suite family, the hygiene families' shape.* `EVIDENCE_KIT_REUSE_REACH_<suite>` resolves a member per suite as `EVIDENCE_KIT_TIME_BUDGET_<suite>` does. A suite with no member keeps today's read over the whole tree, so the default changes nothing.
- *The reach narrows both halves of the read.* The diff and the clean-worktree test each read the reach, since a dirty path the suite never reads no more changes its run than a committed one.
- *The exclusions still apply inside a reach.* `EVIDENCE_KIT_REUSE_IGNORE`'s elements stay `:(exclude)` pathspecs after the reach's, so one global statement of what no suite reads serves every reach.

## What changes

### (1) The reach family {design-bearing} {user-facing: a suite declaring the paths its reuse reads is the operator's direction on the queue entry, lead-relayed, and its knob spelling is the lead's ruling on this stage's question}

`evidence-kit/SPEC.md` §Layout and configuration, after the `EVIDENCE_KIT_REUSE_IGNORE` knob (**Not yet applied**):

> - `EVIDENCE_KIT_REUSE_REACH_<suite>` — the paths a reused suite reads, space-separated plain tree-relative pathspecs (§bin/run-validate.sh). No member is derived, so a suite with none set is read over the whole tree. A pathspec holding a space cannot be spelled, and such a path is reached through its parent directory.

The declared-families paragraph is re-phrased to drop its count and name the new family (**Not yet applied**):

> **The declared families** are `EVIDENCE_KIT_RUN_<suite>`, `EVIDENCE_KIT_PARSER_<suite>`, `EVIDENCE_KIT_CONTROL_<name>`, `EVIDENCE_KIT_TIME_BUDGET_<suite>`, `EVIDENCE_KIT_FLAKE_RUNS_<suite>` and `EVIDENCE_KIT_REUSE_REACH_<suite>`, …

with the rest of the paragraph kept. The mutation knobs' "outside the five declared families" becomes "outside the declared families".

The table validator gains a refusal at exit 2 (**Not yet applied**): an `EVIDENCE_KIT_REUSE_REACH_<suite>` member that is empty, holds a word that is no plain tree-relative pathspec by `EVIDENCE_KIT_REUSE_IGNORE`'s test, or has a suffix naming no suite in `EVIDENCE_KIT_SUITES`.

In `native/src/knobs/evidence_kit.rs` the family is declared beside the budget prefix and validated with the ignore test, and §The declared knob roster and the consumer map name it.

### (2) The reuse read reads the reach {design-bearing}

`evidence-kit/SPEC.md` §bin/run-validate.sh, the diff condition of the reuse read is replaced by (**Not yet applied**):

> - `git diff --quiet <commit> HEAD -- <reach>`, the suite's `EVIDENCE_KIT_REUSE_REACH_<suite>` pathspecs or `.` where it has none, with one `:(exclude)<pathspec>` per `EVIDENCE_KIT_REUSE_IGNORE` element, exits 0, and the tracked worktree reads clean over the same pathspecs, so the content the suite would run on is the content that line judged, over its reach and outside the ignored paths;

The reuse line it prints names the reach where one is set: `run-validate: <suite> reused — clean at <short-commit>, content equal over EVIDENCE_KIT_REUSE_REACH_<suite> outside EVIDENCE_KIT_REUSE_IGNORE`. With none set the line is unchanged. The **Why the tree and not the commit** paragraph gains: a reach is the consumer's statement of what a suite reads, the same unverifiable claim the ignored set makes from the other side, and an unset reach keys on the whole tree.

In `native/src/emit/run_validate.rs`, the reuse read takes the suite's reach for both the diff and the clean read. Unit cases: a change outside a reach reuses, inside it reruns, inside it under an ignored path reuses, a dirty path outside the reach reuses, and an unset reach reruns on any change.

## Producers and consumers

- **`EVIDENCE_KIT_REUSE_REACH_<suite>`** (new family). Producer: the consumer's evidence-kit knob file; unset, nothing changes, and this repo binds none in this unit. Consumers: the reuse read, and the table validator.
- **Roster-holding readers:** the knob table in `native/src/knobs/evidence_kit.rs`, the declared knob roster and the consumer map in `evidence-kit/SPEC.md`, found by `git grep -n "REUSE_IGNORE" native/src evidence-kit`.
- **Point 5, narrowing.** The rerun set narrows only under a consumer's reach, by changes outside it. The reuse read's other conditions are unchanged.

## Existing sections updated

- `evidence-kit/SPEC.md` §Layout and configuration — the knob, the declared families and the validator (delta 1); §bin/run-validate.sh — the reuse read (delta 2).
- `native/src/knobs/evidence_kit.rs` — the family and its validation (delta 1).
- `native/src/emit/run_validate.rs` — the reuse read (delta 2).
- `docs/evidence-kit/SPEC.md` — the generated SPEC mirror, regenerated by the command its freshness gate prints (all deltas).

## Retired spellings

- `five declared families` — the count is dropped as the sixth family lands (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the reach family.
- [ ] **Merged with no information lost** — the reuse read's diff condition and the families paragraph re-phrased in place.
- [ ] **Behaviour pinned** — the unit cases pass, and the validator's refusals hold.
- [ ] **Entry moved** — `suite-reuse-reach` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `five declared families` gone from every surface.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
