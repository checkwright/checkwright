# SPEC amendment — close watches its push off its own turn

Close holds its turn through every run its push triggers. A release adds the publish run. Each status read is a tool call, and each call re-reads the whole closing context. That context is the iteration's largest, since close has read the drain, the release disposition and the housekeeping. The stage-economics log's recent close rows run USD 6 to 16 an iteration, about 9 at the median, and the draw is cache reads: 14 to 39 million tokens against under 140 thousand written. A close holding its turn 60 to 80 minutes and making about 250 calls is one filer's reading of one session, which the log carries neither of. That the cache reads come from re-reading the closing context on each call is inferred from the call count, not measured per call. This amendment moves the waiting out of close's turn. Close reads once per state change, either by ending its turn and resuming on a notification or by handing the watch to a mechanical-tier watcher. It binds this iteration's close. Build lands the template and binding before close is invoked, and close reads its template when invoked, so this close's stage-economics row is the first measure.

## What changes

### (1) The push precondition's watch costs one read per state change {design-bearing} {user-facing: the queue entry's deliverable names both routes}

Item 13 of `templates/stages/close.md`, *The push precondition*, gains a paragraph after the `push-budget` slot (**Not yet applied**):

> **Watch off your own turn.** A watched run takes minutes, and every status read you make in this turn re-reads the whole closing context. So the wait never runs in this turn. Read once when the watch starts and once when each run reaches a conclusion. Where no dispatcher holds you, launch each watch backgrounded, in its recorded spelling, then end your turn and resume on its completion notification. Where a dispatcher holds you and your harness takes your report through a handback call, hand the watch to one read-only watcher dispatched at the mechanical tier. Give it the commit, the run ids and the watch spelling the slot names, and have it report one line per run with the run id, its workflow and its conclusion. Then end your turn without the handback, which your **Background + notification, never poll** rule sanctions while an `Agent` child is live. Its return wakes you. A red conclusion or a watcher that fails is yours to read, and the annotation read and every later step stay yours.

- **Why two routes.** A session no dispatcher holds keeps its session across a turn end, so a backgrounded watch's notification wakes it at no cost. A dispatched session has no promised turn after a shell child's notification (delegation-kit/templates/agent-execution.md). Its one sanctioned turn end over live work is an `Agent` child of its own, so the watch becomes that child.
- **Why the mechanical tier.** Watching to a conclusion asks for no judgment. The watcher's context is its brief and its own reads, so each of its calls re-reads a few thousand tokens, not close's context. Its calls are priced at the cheapest bound class (delegation-kit/SPEC.md §The tier binding).
- **What stays with close.** The run listing that names what to watch. The `--run-annotations` read and its filings. Every hotfix push. The judgment that a red run is a red push. The watcher reports conclusions and decides nothing.
- **Honest limits.** On a harness that returns a dispatched session's last message as its report, there is no turn end over a live child. There close still waits in-turn as before, and the saving does not reach it. The watcher's spend comes from a session that carries no stamp, so the stage-economics join leaves it out of close's row (drift-kit/SPEC.md §The stage-economics meter). The before-and-after comparison adds the watcher's priced spend by hand from its transcript, which this amendment holds to be small but has not measured.

### (2) lifecycle-kit/SPEC.md states the off-turn watch with the push precondition {mechanical}

§templates/stages/'s paragraph **The push-identity precondition is per push, not per session** gains a closing sentence (**Not yet applied**):

> The watch a push owes runs off close's own turn: backgrounded with a notification where no dispatcher holds the session, else handed to a mechanical-tier watcher, since a status read in the closing turn re-reads the iteration's largest context once per call.

### (3) This tree's `push-budget` binding spells the watcher's watch {mechanical}

In `.claude/commands/close.md`, the `push-budget` slot's sentence on `gh run watch <id> --interval 60` gains this clause (**Not yet applied**): the watch runs in the recorded backgrounded spelling with its frames redirected to a scratch log, and its conclusion is read with `gh run view <id> --json conclusion`. That is the spelling a watcher or a backgrounded launch takes. The slot keeps its run listing, its interval and its one-watch-per-run rule.

## Producers and consumers

- **The watch.** Producer: the closing session, which launches it backgrounded or dispatches the watcher. Consumer: the closing session, woken by the notification or the watcher's return.
- **The watcher's report.** Producer: the watcher, one line per run. Consumer: the closing session, which reads the conclusions and acts on them.
- **The measure.** Producer: `--emit stage-economics` at close's housekeeping, writing close's row. Consumer: the operator comparing close-over-close, adding the watcher's priced spend per delta 1's honest limit.

## Existing sections updated

- `lifecycle-kit/templates/stages/close.md` — item 13, *The push precondition* (delta 1).
- `lifecycle-kit/SPEC.md` — §templates/stages/, the push-identity paragraph (delta 2).
- `docs/lifecycle-kit/SPEC.md` — the mirror, regenerated (delta 2).
- `.claude/commands/close.md` — the `push-budget` binding (delta 3).

delegation-kit/templates/agent-execution.md is unchanged. Its **Background + notification, never poll** rule already sanctions the turn end over a live `Agent` child and the backgrounded wait. guard-kit's rule `bounded_wait` arm (B) already grants the recorded launch of an allowlisted `gh run watch`, and rule `watch_interval` already advises a bare one (guard-kit/SPEC.md §The rule roster).

## Retired spellings

- None — the amendment adds a procedure and renames nothing.

## Definition of Done

- close.md's push precondition and the lifecycle-kit SPEC paragraph state the off-turn watch, and lifecycle-kit's fixture suite and the battery are green.
- This tree's `push-budget` binding spells the backgrounded watch and the conclusion read.
- This iteration's close watches its closing push off its own turn. Its stage-economics row, plus the watcher's priced spend, is read against the prior closes' rows and stated in close's drain commit message.
