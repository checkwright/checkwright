# SPEC amendment — the off-turn watch names its watcher, its reap and its approval pause, and a session leaves no observer behind

The first close under the off-turn watch hit three frictions. Each comes from something the watch's procedure leaves unnamed.

- **The watcher's type.** The `push-budget` binding names no type for the watcher. `general-purpose` is undeclared, so the dispatch guard refuses it as an unisolated mutating type (delegation-kit/SPEC.md §The delegation model, D4). `audit-sweep` works, but D2 dispatches it into a linked worktree. That worktree outlived the watch and blocked the next iteration-boundary entry (lifecycle-kit/SPEC.md §bin/enter-stage.sh) until someone reaped it.
- **The approval pause.** The publish run pauses for an environment approval only the closing session gives. A watcher that waits for a conclusion waits on an act its dispatcher cannot take while it waits on the watcher.
- **The orphaned wait.** Close backgrounded a wait for the publish run's pending state and then approved in-turn. The approval made the condition unreachable, and the loop ran 2h43m past the handback until the lead stopped it. An observer writes no launch record, so no record reader saw it. The turn-end hook's refusal never reaches a session whose report a handback already delivered (delegation-kit/SPEC.md §The turn-end liveness hook, *After a delivered report*).

This amendment names the watcher and its reap in the close binding. It settles the publish pause in the close template and the binding: the watch ends on the pause, then resumes after the approval. It also adds two wait rules to delegation-kit's template and to the clause its dispatched carriers take. A session stops a wait its own act strands, and a turn end leaves no observer behind.

It is sited at the repo root because it changes the contracts of lifecycle-kit, delegation-kit and this tree's close binding and runbook.

## What changes

### (1) delegation-kit's waiting rule stops a stranded wait and reaps observers at the turn end {design-bearing}

delegation-kit/templates/agent-execution.md, the **Background + notification, never poll** bullet, gains after "**Never launch a wait to hold a turn open.**" (**Not yet applied**):

> **An act of yours that retires a live wait's condition stops that wait in the same motion.** A wait whose condition your own act makes unreachable, or settles by another route, has nothing left to end it. Stop it, by the handle its launch returned, before that act or with it. Spell the condition so no act of yours can strand it: include the subject's terminal state beside the state you wait for, a run's conclusion beside its pause. **A turn end stops every background observer you started that no later turn of yours reads.** A handback has no later turn, so before it, stop each observer you launched. An observer wrote nothing, so stopping it loses nothing. A producer is never stopped this way: await it or report it, as above.

The same bullet's moved-call sentence, "Where it names its own pid (a lock, a printed pid), write its `<key>.run` record from that pid at once.", gains this tail (**Not yet applied**): ", never from a process-table lookup, which is the pattern match refused below; a moved call naming no pid stays unrecorded, and the completion notification is its only wait."

- **Why the act stops it.** Only the acting session knows that its act retired the condition. No reader can tell an observer whose condition went unreachable from a slow one: it writes no record, and the guard reads a wait's form, never what would falsify it (delegation-kit/SPEC.md §The delegation model, *A recorded wait asks one authoring question*).
- **Why the turn end reaps.** A dispatched session's turn end over its own running shell task is refused under the wait set's `refuse` member, and the refusal names stopping an own observer as a lawful exit. After a handback that refusal reaches no one, and the harness holds the session for the task's life. A session that reaps first leaves nothing for the harness to hold.
- **Why no ps lookup.** A pid recovered by matching the process table is a guess about a table that includes the guesser. The template already refuses that for liveness. The moved call's residue (delegation-kit/SPEC.md §The delegation model, *A call the harness moves to the background on its timeout is the residue*) stays as ruled: there is no record and no idle wait, and the notification is the wait.

### (2) The `wait-owes-producer` clause carries the two rules to every dispatched carrier {mechanical}

delegation-kit/templates/clauses.md's `wait-owes-producer` body gains, before its citation (**Not yet applied**):

> Stop a wait your own act makes unreachable in the same motion as that act, and spell a condition to include its subject's terminal state. Before you hand back, stop every background observer you started; it wrote nothing, so stopping it loses nothing.

`producer-record`'s moved-call sentence gains the delta 1 tail, compressed: "record a moved call from any pid it names, never from a process-table lookup". A re-run of `--install-delegation` re-renders every carrier `DELEGATION_KIT_CLAUSE_TARGETS` names. The clause count stays ten, so §install-delegation's count sentence holds.

### (3) delegation-kit/SPEC.md rules the two waits beside the observer line {design-bearing}

§The delegation model gains a paragraph after **A recorded wait asks one authoring question, with no oracle behind it** (**Not yet applied**):

> **A wait the session's own act strands is stopped by that act, and a turn end leaves no observer behind.** An observer writes no record, so the record set's readers never see it. The guard reads its form, never its reachability. The turn-end hook's task view refuses an own running task, but after a delivered handback that refusal reaches no one, and an attested orphan ran for hours past its session's report. Only the session knows when its own act retired a wait's condition or when it is handing back, so the rule binds the session, in the template and the clause its carriers take. *Honest limit:* nothing refuses a handback over a live observer. The before-tool-call payload carries no task state, and the turn-end refusal after a handback reaches the close-stage triage alone.

### (4) close's off-turn watch reaps its watcher and ends a watch at an approval pause {design-bearing} {user-facing: the queue entry's deliverable names the waiting-approval route}

lifecycle-kit/templates/stages/close.md, item 13's paragraph **Watch off your own turn**, gains two sentences after "Its return wakes you." (**Not yet applied**):

> Once it returns, reap what its dispatch left, the worktree an isolated dispatch makes among them, before your next step. A run that pauses for an approval you give is watched to the pause: the watcher's wait ends on the pause or on the run's conclusion, you approve once it returns, then hand the rest of the run to a fresh watch.

lifecycle-kit/SPEC.md §templates/stages/, the paragraph **Why the watch takes two routes**, gains before *Honest limits* (**Not yet applied**):

> A watch that waits for a conclusion past an approval only close gives would wait on its own dispatcher, so it ends on the pause, its condition including the conclusion so no act of close's strands it. The watcher is reaped once it returns, since an isolated dispatch's worktree outlives it and the iteration-boundary entry refuses a live linked worktree.

### (5) This tree's `push-budget` binding names the watcher, its reap and the publish pause {mechanical}

In `.claude/commands/close.md`, the `push-budget` slot gains, after its watch-spelling sentence (**Not yet applied**):

> The watcher is `audit-sweep`, dispatched `isolation: worktree` at the mechanical tier, the read-only type this tree declares (`scripts/delegation-config.knobs`). Once it returns, `git worktree list` names its worktree. Remove it with `git worktree remove --force <path>` and delete its branch with `git branch -D <branch>`. The `publish` run's first watch is the loop alone: `until gh run view <id> --json status --jq .status | grep -qx -e waiting -e completed; do sleep 60; done`. It reports which of the two it reached. On `waiting`, approve the `npm-publish` environment (RELEASING.md step 5), then dispatch a fresh watcher on the same run in the slot's watch spelling.

The slot's sentence on the recorded watch spelling is the one the until-loop-trailing-command unit's binding delta extends in the same batch. Build lands both in one pass over the slot.

- **Inferred:** that a run held on an environment approval reports `status` `waiting`. GitHub's run status set carries the value, but no publish run in this tree has been read paused. This iteration's close, if it tags, is the first reading. A watch that never reaches `waiting` still ends on `completed`, so a wrong premise costs the pause and never strands the wait.

### (6) RELEASING.md's publish watch points at the paused watch {mechanical}

RELEASING.md step 5's parenthetical "(`gh run watch <id> --interval 60`, one watch for the run, never one per job, as the close binding spells it)" becomes (**Not yet applied**): "(watched first to its approval pause and then to its conclusion, one watch at a time for the run and never one per job, as the close binding spells it)".

## Producers and consumers

- **The stranded-wait stop and the turn-end reap.** Producer: the session that launched the observer, at the act that retires its condition or before its handback. Consumer: the harness's task set, which then holds nothing for the session. The turn-end hook's log is the one after-the-fact reader. A `decision=refuse` row no model turn follows is the signature the close-stage triage reads (delegation-kit/SPEC.md §The turn-end liveness hook).
- **The clause.** Producer: `--install-delegation`, from `templates/clauses.md`. Consumer: every dispatched session whose definition carries `wait-owes-producer` or `producer-record`, the stage, hotfix, consult and sweep types this tree declares.
- **The watcher's report.** Producer: the `audit-sweep` watcher, one line per run naming `waiting` or the conclusion. Consumer: the closing session, which approves on `waiting` and reads a conclusion as before.
- **The reap.** Producer: the closing session, once the watcher returns. Consumer: the next iteration-boundary entry, whose linked-worktree refusal then reads nothing.

## Existing sections updated

- `delegation-kit/templates/agent-execution.md` — the **Background + notification, never poll** bullet (delta 1).
- `delegation-kit/templates/clauses.md` — `wait-owes-producer` and `producer-record` (delta 2).
- `.claude/agents/stage-session.md` — re-rendered clause blocks, by `--install-delegation` (delta 2).
- `.claude/agents/stage-session-long-wait.md` — regenerated whole from its base by `--emit agent-tiers --write` after the re-render, under the name the ci-wait-agent-variant unit gives it (delta 2).
- `.claude/agents/hotfix-session.md`, `.claude/agents/consult-session.md`, `.claude/agents/edit-sweep.md` and `.claude/agents/audit-sweep.md` — each re-rendered where it carries either clause (delta 2).
- `delegation-kit/SPEC.md` — §The delegation model, the new paragraph after the recorded-wait paragraph (delta 3).
- `docs/delegation-kit/SPEC.md` — the mirror, regenerated (delta 3).
- `lifecycle-kit/templates/stages/close.md` — item 13, *Watch off your own turn* (delta 4).
- `lifecycle-kit/SPEC.md` — §templates/stages/, *Why the watch takes two routes* (delta 4).
- `docs/lifecycle-kit/SPEC.md` — the mirror, regenerated (delta 4).
- `.claude/commands/close.md` — the `push-budget` binding (delta 5).
- `RELEASING.md` — step 5's watch parenthetical (delta 6).

Probe for the roster: `DELEGATION_KIT_CLAUSE_TARGETS` in `scripts/delegation-config.knobs`, and a grep for the two clauses' begin markers over `.claude/agents/` and `CLAUDE.md`. CLAUDE.md takes only `protocol-pointer`, and the variant file carries the clauses through its base. The other targets come from a read of the template bullet, the clause file, close.md item 13, lifecycle-kit/SPEC.md lines 1931–1933, the close binding and RELEASING.md step 5. Build re-derives the carrier set from the knob before re-rendering.

## Retired spellings

- None — the amendment adds rules and procedure sentences and renames nothing. Delta 6 rewrites one parenthetical in place, and its old spelling survives nowhere else.

## Definition of Done

- The template, the two clauses and delegation-kit/SPEC.md state the stranded-wait stop and the turn-end reap. `--install-delegation` re-renders every carrier, and delegation-kit's fixture suite and the battery are green.
- close.md item 13 and lifecycle-kit/SPEC.md state the reap and the approval pause, the mirrors are regenerated, and lifecycle-kit's fixture suite is green.
- The `push-budget` binding names the `audit-sweep` watcher, its reap commands and the publish pause's loop, and RELEASING.md step 5 points at it.
- This iteration's close reaps its watcher's worktree before handing back and leaves no background observer running. If it tags, its publish watch wakes on `waiting` or states in the drain commit that it did not, which settles delta 5's inferred premise.
