# SPEC amendment: brief-clauses

Pairs `review-whole-slice-clause` and `brief-adopts-clause`, which share one mechanism. Two dispatch rules are missing. A second or later review read is briefed to check only whether the prior findings were fixed, so a defect new to the revise, or one the first read missed, goes unjudged. A build is briefed without the search doctrine-kit/DOCTRINE.md's *Adopt, then feed back* asks for, so it rebuilds what a kit or the harness already ships. This amendment adds each rule to delegation-kit's template, where it binds the dispatcher. It adds each rule's dispatched-role half as an installable clause, where it binds the reviewer or builder that never loads the template. Both clauses ride `--install-delegation` and `check-delegation-clauses` unchanged.

**Direction (the two entries' deliverables, scope, lead decision, not a ruling):** a delegation-kit review-brief clause checked beside `check-delegation-clauses`, whose content is the asking adopter's operator direction: every read gives a whole-slice ready-to-ship verdict, prior findings as input only. A build-brief clause on the same mechanism, whose content is a build brief naming what it adopts, or what was searched or asked and found lacking.

**What the tree does today**, each bullet with the probe that settles it:

- The clause set is eight sections in one template file, installed by `--install-delegation` into the targets a consumer selects, and held to parity by `check-delegation-clauses`. Probe: `grep -n "^## " delegation-kit/templates/clauses.md`.
- Neither rule exists in the template, the clauses or the parity gate. Probe: `git grep -n -i "whole slice\|Adopts" -- delegation-kit native/src/gates/delegation_clauses.rs ':!*/SPEC-*.md'` returns nothing.
- Every target this repo declares carries a selection, so an added clause reds no target until a selection names it. Probe: `grep -n "TARGET_CLAUSES" scripts/delegation-config.knobs`.
- A dispatched reviewer and a dispatched stage session fire no trigger loading `templates/agent-execution.md` unless they dispatch in turn, so §Operative residency's condition (a) holds for both rules. Probe: `git grep -n "agent-execution" -- .claude/agents/audit-sweep.md .claude/agents/stage-session.md`, where only the installed clauses' citations name it.
- `check-brief-authority`'s `require` directive can hold a brief line, and its rule files are a whitespace-list scalar the environment overrides. Probe: `git grep -n "require <ERE>\|whitespace list of rule files" -- delegation-kit/SPEC.md`.

## What changes

### (1) The two template rules {design-bearing} {user-facing: the entries' deliverables, two new dispatch rules in the delegation template}

**Not yet applied.** `delegation-kit/templates/agent-execution.md` gains two bullets after **Match the dispatched model and effort to the unit's shape**:

> - **A review read judges the whole slice.** Every review brief, the first and each re-read after a revise, asks for a ready-to-ship verdict on the whole slice and names the slice. Prior findings go in as input, never as the read's scope. A re-read briefed only to confirm the fixes leaves unjudged what the revise introduced and what the first read missed, and ships both under a verdict that never read them.
> - **A build brief names what it adopts.** Before you brief a build, search for what already serves it: the kits the tree vendors, the harness's own tools and the crates or packages the build may take. Where the search is inconclusive, ask the owner. The brief names what the build adopts, or what was searched or asked and found lacking (doctrine-kit/DOCTRINE.md, *Adopt, then feed back*). A brief that names neither leaves the builder to rebuild a capability one search would have found.

Each rule binds the dispatcher, which loads the template through its own trigger. The brief's line format, such as a `Scope:` or `Adopts:` lead, is the consumer's own.

### (2) The two clauses {mechanical}

**Not yet applied.** `delegation-kit/templates/clauses.md` gains two sections after `child-return`:

> ## whole-slice-review
>
> Reviewing, judge the whole slice your brief names and give a ready-to-ship verdict on it. Read prior findings as input, never as your scope, and report a defect the revise introduced or an earlier read missed as a finding like any other (delegation-kit/templates/agent-execution.md, the **A review read judges the whole slice** rule).
>
> ## brief-adopts
>
> Building, adopt before you author. Use what your brief names as adopted. Where it names nothing, search the kits the tree vendors, the harness's tools and the packages the build may take, or ask your dispatcher, before you write a capability. Report what you adopted or found lacking (delegation-kit/templates/agent-execution.md, the **A build brief names what it adopts** rule).

delegation-kit/SPEC.md §install-delegation's clause roster is re-phrased to name nine passages and the resident pointer, ten clauses in all, `whole-slice-review` and `brief-adopts` after `child-return`. Its placement paragraph gains one sentence: a clause binding one dispatched kind, a reviewer or a builder, goes only in the definitions that kind loads. `check-delegation-clauses` reads the clause file's sections, so it takes both with no code change, and `--install-delegation --clauses` admits both names.

### (3) The brief-line limit {design-bearing}

**Not yet applied.** delegation-kit/SPEC.md §check-brief-authority's honest limits gain one bullet:

> - **A rule binds every brief its files reach.** A line only one kind of brief carries, a review's scope line or a build's adopts line, is held by a rule file of its own. A dispatcher writing that kind's brief to a file names that rule file for the run, through the knob's environment override. Rule D7 reads every inline payload against every file the knob names, so a kind-scoped `require` cannot be held over an inline brief.

### (4) This repo's selection {mechanical}

**Not yet applied.** In `scripts/delegation-config.knobs`, the audit-sweep target's selection gains `whole-slice-review`, and the stage-session target's selection gains `brief-adopts`. The lead dispatches build stages and the build stage dispatches review reads, so these are the definitions each bound kind loads. `--install-delegation` is re-run, writing both blocks into `.claude/agents/audit-sweep.md` and `.claude/agents/stage-session.md`.

### (5) The fixtures and the smoke {mechanical}

**Not yet applied.** `delegation-kit/gate-tests/check-delegation-clauses/good/`'s worker target selects `whole-slice-review` and carries its block verbatim. `bad/` carries a `brief-adopts` block whose text differs from the template. `delegation-kit/smoke/install.sh` installs both new names through `--clauses` and reads both blocks back.

## Producers and consumers

- **The two template rules** (new obligations). Producer: `templates/agent-execution.md`. Consumers: the dispatching session, through the skill's trigger, and each clause's adjacent citation.
- **The two clauses** (new clause sections). Producer: `templates/clauses.md`. Consumers:
  - `--install-delegation`'s name validation and its writer;
  - `check-delegation-clauses`' parity read;
  - every target whose selection names them, and the bound reviewer or builder, which reads the installed block.
- **Point 2 (roster-holding readers).** These hold the clause roster: §install-delegation's passage list, the clause file, this repo's selections, the fixture selections and the smoke. Probe: `git grep -ln "child-return" -- ':!docs/posts' ':!CHANGELOG.md' ':!TASK-QUEUE.md' ':!.workflow'`. The installed copies in `.claude/agents/` follow the arm's re-run.
- **Point 5 (narrowing).** Nothing narrows. Both clauses are additions a target takes only by selection, so no installed copy reds.

## Existing sections updated

The roster is the point-2 probe above, joined with `git grep -ln "Match the dispatched model and effort" -- ':!docs/posts'`.

- `delegation-kit/templates/agent-execution.md`: the two bullets (delta 1).
- `delegation-kit/templates/clauses.md`: the two sections (delta 2).
- `delegation-kit/SPEC.md`: §install-delegation's clause roster and placement paragraph (delta 2); §check-brief-authority's honest limits (delta 3).
- `scripts/delegation-config.knobs`, `.claude/agents/audit-sweep.md` and `.claude/agents/stage-session.md`: the selections and the installed blocks (delta 4).
- `delegation-kit/gate-tests/check-delegation-clauses/good/` and `bad/`, and `delegation-kit/smoke/install.sh` (delta 5).
- `docs/delegation-kit/SPEC.md`: the generated mirror, regenerated by `--emit docs-mirror --write` (deltas 2 and 3).
- `docs/llms-full.txt`: the generated projection, regenerated with `--emit llms --write` where its freshness gate reds (deltas 2 and 3).
- `.workflow/surface-ceiling.txt`: the surface ratchet's rows for `delegation-kit/SPEC.md`, `delegation-kit/templates/agent-execution.md`, `delegation-kit/templates/clauses.md`, `.claude/agents/audit-sweep.md` and `.claude/agents/stage-session.md`, moved in the commit that grows each (deltas 1 to 4).
- `.workflow/release-declarations.md`: *Behavior changes* gains the two template rules and the two clauses (deltas 1 and 2).

## Retired spellings

- None — the rules and clauses are additions, and the re-phrased roster retires no clause name.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the two rules and the two clauses.
- [ ] **Instruction surfaces: instruction only**: each clause is the bare imperative of its rule and ends citing it (§Operative residency (b) and (c)), and the grounds stay in the template.
- [ ] **Merged with no information lost**: each rule is stated once in the template, and each clause restates its imperative alone.
- [ ] **Amendment deleted**: this file is removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated**: none are declared, and `check-amendment-retired-spelling` stays clean.
- [ ] **Entries moved**: `review-whole-slice-clause` and `brief-adopts-clause` move to Done with `--queue done` in the build batch's merge commit, before the drain stage. Their oracle is local: the delegation-kit fixture suite, the smoke and the battery's `check-delegation-clauses`.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
