# SPEC amendment: waiting-clause

Pairs `waiting-paragraph-clause`. The waiting paragraph beside the `producer-record` clause, that a question is a turn end and never a wait, that a wait owes a producer, and that the backgrounded command beats the event-stream form, is hand-written in two of this repo's agent definitions. A wording fix to either copy is found by grep and pasted into the other, and an adopter's dispatched-agent definitions get no copy at all. `producer-record-clause` closed the same two-copy drift for the record's half by making it a clause.

**Direction (queue entry):** its imperatives folded into the `wait-in-turn` clause or a sibling clause in delegation-kit/templates/clauses.md, the two hand-written copies replaced by the rendered block, and delegation-kit/SPEC.md §Operative residency amended to match.

**What the tree does today**, each bullet with the probe that settled it:

- The paragraph stands outside every marker pair in `.claude/agents/stage-session.md` and `.claude/agents/audit-sweep.md`, the two copies differing only in "the lead" and "your dispatcher". Probe: `grep -n 'turn end, never a wait' .claude/agents/*.md`.
- The clause roster is `wait-in-turn`, `producer-record`, `durable-findings`, `isolated-child`, `resume-journal`, `child-return` and `protocol-pointer`, derived from the clause file's headings. Probe: `grep -n '^## ' delegation-kit/templates/clauses.md`.
- Every one of this repo's targets carries a `DELEGATION_KIT_TARGET_CLAUSES` key, so a clause added to the roster reaches only the targets whose selection names it. Probe: `grep -n 'TARGET_CLAUSES\|CLAUSE_TARGETS' scripts/delegation-config.knobs`.
- A target missing a clause's block is no parity finding, and a re-run fills an existing marker pair where it stands. Probe: `grep -n 'A target with no block\|replaces each block where it stands' gate-sdk/SPEC.md`.
- The template owns all three imperatives inside its **Background + notification, never poll** rule. Probe: `grep -c 'A question to your caller is a turn end' delegation-kit/templates/agent-execution.md`.

## What changes

### (1) A sibling clause, `wait-owes-producer` {design-bearing} {user-facing: `--install-delegation` gains a clause, appended on a target's next full run where its selection admits it}

**Decision (spec stage):** a sibling clause, over folding the imperatives into `wait-in-turn`. `wait-in-turn` is released, and a fold re-renders it, so every installed `wait-in-turn` block reds as differing from its rendering until its owner re-runs the arm. A new clause reds nothing, since a missing block is no finding. The guard-kit rule the hand-written copies cite is dropped from the clause body: it is mechanism the template owns, condition (b) of §Operative residency keeps a restatement to the imperative, and an adopter's install may carry no guard-kit.

**Not yet applied.** `delegation-kit/templates/clauses.md` gains, after `## producer-record`:

> ## wait-owes-producer
>
> A question to your dispatcher is a turn end, never a wait: ask it and end the turn. A wait owes a producer that will make its condition true, so never launch a wait to hold a turn open. Prefer a backgrounded command that exits on its condition to the harness's event-stream form, which an unbounded command keeps armed to its deadline (delegation-kit/templates/agent-execution.md, the **Background + notification, never poll** rule).

In delegation-kit/SPEC.md §install-delegation, the roster sentence names `wait-owes-producer` after `producer-record` among the passages §Operative residency sanctions. In §Operative residency, the sentence "so the clause that a wait owes a producer has an oracle" reads "so the `wait-owes-producer` clause has an oracle". In guard-kit/SPEC.md §The generic ruleset, rule `wait_no_producer`'s entry, "the waiting rule's clause that a wait owes a producer" reads "the `wait-owes-producer` clause", the same section citation kept.

### (2) This repo's two copies become the rendered block {mechanical}

**Not yet applied.** `scripts/delegation-config.knobs` adds `wait-owes-producer` to the selections of `.claude/agents/stage-session.md` and `.claude/agents/audit-sweep.md`. In each file the hand-written paragraph is replaced by an empty `delegation-kit:wait-owes-producer` marker pair where it stands, and `--install-delegation` is re-run, filling the pair in place. The other three dispatched definitions keep their selections; their roles carry no waiting paragraph today.

### (3) The cases {mechanical}

**Not yet applied.**

- `delegation-kit/gate-tests/check-delegation-clauses/good/`: `agents/worker.md` carries the rendered `wait-owes-producer` block and its selection in the case's knob file names it beside `child-return`, and `expect.txt`'s block count rises by one, so the fixture pins the clause's rendering green.
- `delegation-kit/smoke/install.sh`: the full run writes a `wait-owes-producer` block into a target with no selection, and the selection case's target, whose selection omits it, gets none.

### (4) The declaration {mechanical}

**Not yet applied.** In `.workflow/release-declarations.md`, the pending `check-delegation-clauses` bullet under *New and tightened gates*, which names the roster it checks against, gains `wait-owes-producer` beside `producer-record` and `protocol-pointer`. The pending `--install-delegation` bullet under *Behavior changes* reads that the clause file gains three clauses, adding `wait-owes-producer` (a question is a turn end, a wait owes a producer, the exiting command over the event-stream form) beside `producer-record` and `protocol-pointer`. To take it in place of a hand-written copy, put an empty marker pair where the copy stands and re-run. Nothing reds until then. Both amend unreleased bullets and are no break.

## Producers and consumers

- **The clause.** Producer: `delegation-kit/templates/clauses.md`, rendered by `--install-delegation`. Consumers: each target whose selection admits it, read by the dispatched session that loads the target; `check-delegation-clauses`, holding each block to its rendering.
- **Point 2.** One name is minted, the clause `wait-owes-producer`. Its roster is derived from the clause file's headings. The roster readers are `--install-delegation`, `check-delegation-clauses` and `DELEGATION_KIT_TARGET_CLAUSES`' validation, all through the derivation, and §install-delegation's roster sentence (delta 1).
- **Point 5.** No corpus narrows.
- **Point 6.** No member is newly obliged: a target without the block is no finding. This repo's two targets take it by their selections (delta 2).

## Existing sections updated

Roster probe: `git grep -n -e 'producer-record' -e 'owes a producer' -- delegation-kit/SPEC.md delegation-kit/README.md delegation-kit/templates/clauses.md scripts/delegation-config.knobs .claude/agents .workflow/release-declarations.md guard-kit/SPEC.md`, run over those paths. The guard-kit hit cites the clause by description and is the one added to the roster below.

- `delegation-kit/templates/clauses.md` (delta 1).
- delegation-kit/SPEC.md §install-delegation, the roster sentence, and §Operative residency, the oracle sentence (delta 1).
- guard-kit/SPEC.md §The generic ruleset, rule `wait_no_producer`'s entry (delta 1).
- `scripts/delegation-config.knobs`, `.claude/agents/stage-session.md`, `.claude/agents/audit-sweep.md` (delta 2).
- `delegation-kit/gate-tests/check-delegation-clauses/good/`, `delegation-kit/smoke/install.sh` (delta 3).
- `.workflow/release-declarations.md`, the `check-delegation-clauses` and `--install-delegation` bullets (delta 4).
- `docs/delegation-kit/SPEC.md` and `docs/guard-kit/SPEC.md`, the generated mirrors (delta 1).

## Retired spellings

- None — the clause is a new name, and the hand-written paragraphs carried none.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the clause body is imperatives and its citation, with no grounds.
- [ ] **Merged with no information lost:** §install-delegation and §Operative residency read as one document with the clause named once in the roster.
- [ ] **Amendment deleted:** this file is removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `waiting-paragraph-clause` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
