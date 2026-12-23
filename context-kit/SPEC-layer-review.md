# SPEC amendment: the close-stage pass asks where each block belongs

Amends **context-kit/SPEC.md** §The close-stage brevity pass, §The load report and §The carried rules, with `templates/close-brevity.md`, for queue entry `layer-duplicate-review`.

One rule written in two layers drifts: an edit reaches one copy. The pass asks whether a block is true and whether it is terse, and never whether it is in the right layer.

**Stage decisions:**

- **A third question in the pass that exists**, never a new template, step or skill. The pass already reads the load report and walks what grew, and the review needs both.
- **No gate.** `check-duplicate-text` was run at its default width over this repository's 30 layer files. It found 48 shared runs, and one was in two pieces a single role loads. The other 47 are in files no row of the load report holds together, nearly all of them between the stage templates or the two stage-session types. A drifted copy, the defect this unit is for, shares no run at all.
- **The first pass reads everything, later passes read what grew.** A duplicate that stands today never grows, so a walk of growth alone would miss it.
- **The homes are cited, never restated.** The doctrine rule *Load-trigger residency* owns the order of homes, and the template names only the two moves the review makes.

**Always-loaded cost:** none. The template gains one bullet of about 90 words, read at a close.

## What changes

### (1) The pass asks a third question, placement {design-bearing} {user-facing: an adopter's ask, split and queued by lead decision, 2026-12-21}

`templates/close-brevity.md` step 2 opens "Walk the growth, asking three distinct questions per block" and gains a bullet after **Brevity** (**Not yet applied**):

> - **Placement** — *is it in the right layer, and only there?* On your first pass, ask this of every piece the load report names; later, of what grew. Look for the same rule, not the same words, and skip generated blocks.
>   - A role that loads both copies: keep the one more roles need, and delete the other.
>   - Copies in roles that share no piece: move the rule to the file `CONTEXT_KIT_CARRY_FILE` names and declare its roles.
>   - A block only one task or one kind of agent uses: move it to that skill or agent type.

Step 4's "with the same two questions" reads "with the same three questions" (**Not yet applied**). The numbering is unchanged.

A consumer that binds no carry file (`CONTEXT_KIT_CARRY_FILE` empty) keeps the copies of the second case and names each beside the other, so an edit to one finds the other. The template states that in one clause of the second move: "with no carry file, name each copy's twin beside it".

### (2) The SPEC states the question, its grounds and its limit {design-bearing}

§The close-stage brevity pass, step 2, reads (**Not yet applied**): "Walk the always-loaded delta and every file the growth list names, asking three distinct questions: staleness (*is it still true?*), brevity (*is each block worth its cost at every read?*) and placement (*is it in the right layer, and only there?*)." **No file is exempt** follows unchanged.

The section gains one paragraph after the lexical-share paragraph (**Not yet applied**):

> **Placement is asked and never gated.** A rule in two layers drifts because an edit reaches one copy, and a size limit on one layer can push a copy out of it while the other stands. The order of homes is the doctrine's (doctrine-kit/DOCTRINE.md, *Load-trigger residency*), and the load report shows what each role holds: the rule block names a carried rule that reaches a role through two pieces, and the row's largest pieces are where a segment to move is found. A copy whose words have drifted matches no text comparison, and a word-for-word copy in two roles that never load together costs neither role anything, so canon-kit's `check-duplicate-text` answers a narrower question, for the files a consumer declares to it. The first pass reads every piece, since a duplicate that stands never appears as growth. Whether two passages state one rule is the reviewer's judgment, and a missed pair stays missed until one of its files grows.

§The carried rules' closing sentence, "A rule kept outside the carry file has no single source, and the load report names each role it reaches through two pieces", ends "and §The close-stage brevity pass is where a second copy is found and moved" (**Not yet applied**). The replaced half claimed more than the report does: its rule block reads carried rules only.

### (3) This repository removes the one copy its probe found {mechanical}

`.claude/agents/hotfix-session.md` §Push after the closing push repeats the sentence of `CLAUDE.md` that says a pushed commit's binding runs are watched to green. A dispatched session loads `CLAUDE.md`, so the type's clause becomes "push your commit and watch it as `CLAUDE.md` says", and keeps what is its own: the `push-budget` hotfix allowance and the escalation past it.

The first pass over the other pieces is this iteration's close, by the binding in `.claude/commands/close.md` that runs the template whole. A move it finds and does not make is filed as a gap.

`.workflow/release-declarations.md` gains a line for the changed template, since a consumer that copied it re-takes step 2, with the probe: `grep -n 'Placement' context-kit/templates/close-brevity.md`.

## Producers and consumers

- **The third question.** Producer: the template step a close session reads. Consumer: that session, whose edit or move is the result. Reachable now: this repository's close runs the template whole.
- **The load report's rows and rule block.** Producer: `--emit context-load`, shipped, which step 1 of the template already runs. Where the queue entry `context-load-residue` lands first, its delivery block also names what another session-start hook delivered, and a rule in that output is a copy like any other. This unit needs no part of it.
- **Obliged members.** Each piece a role loads satisfies the question by standing once for that role. Generated blocks (the doctrine digest, the lifecycle block, delegation-kit's clause blocks) are out by the bullet's own words, each held to its source by its own gate.

## Existing sections updated

- `context-kit/templates/close-brevity.md` steps 2 and 4 (delta 1).
- `context-kit/SPEC.md` §The close-stage brevity pass and §The carried rules (delta 2).
- `.claude/agents/hotfix-session.md` §Push after the closing push (delta 3).
- `.workflow/release-declarations.md` (delta 3).
- `docs/context-kit/SPEC.md` and the other generated mirrors that `docs/generated-projections.md` lists (deltas 1, 2).

## Retired spellings

- None — no name is retired, and the step numbers stand.

## Definition of Done

- [ ] The template asks the third question, and the SPEC states its grounds, its limit and why no gate holds it.
- [ ] `.claude/agents/hotfix-session.md` no longer repeats the sentence, and still names its own allowance.
- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds.
- [ ] **Merged with no information lost** — the steps are re-phrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — cross-component gaps found during the work are filed.
- [ ] The queue entry moved to Done in a stage before the drain stage.
