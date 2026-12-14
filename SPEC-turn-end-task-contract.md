# SPEC amendment — one turn-end contract over a session's own background tasks

Two gaps sit on one subject, a dispatched session leaving its own background task running.

- **Under `resume-wait`, a turn end over an own running task is allowed and named nothing.** That is the member's supported wait. A session whose task ends within seconds would still be better served waiting in-turn, and nothing tells it so. An adopter runs a stop hook of its own to say it.
- **Nothing refuses a handback over an own live task.** The before-tool-call payload carries no task state. After a delivered handback, the turn-end refusal reaches the close-stage triage alone (delegation-kit/SPEC.md §The delegation model, its honest limit on the stranded wait). An orphaned observer has held its session for hours.

This amendment adds two things and rules them one contract. The first is an opt-in short-wait window on the turn-end hook, under `resume-wait` only. The second is an opt-in before-tool-call member on the handback tool, which reads the child's own transcript for its own launched and uncompleted tasks. A new gate-sdk binding role names the handback tool, and the binding row spells the transcript keys the member reads.

The probe the guard rests on was run over this tree's recorded child transcripts while this amendment was drafted. Counts only, under the no-values ruling (delegation-kit/SPEC.md §What the live tasks carry):

| Measure | Count |
| --- | --- |
| Shell launches carrying a background task id | 1073 |
| ...of which a later completion or failure notification names | 1020 |
| ...of which a later stop call names | 52 |
| ...of which neither names, the transcript ending with the task live | 1 |

So the transcript does carry a launched task's end, in a readable form.

## What changes

### (1) `DELEGATION_KIT_STOP_WAIT_WINDOW` refuses one allowed turn end over an own running task {design-bearing} {user-facing: under `resume-wait` with the window set, a dispatched session ending its turn over its own running shell task is refused once and told the in-turn wait to take}

delegation-kit/SPEC.md §The turn-end liveness hook gains, after **The `resume-wait` member** paragraph and before its honest-limits list (**Not yet applied**):

> **The short-wait window.** `DELEGATION_KIT_STOP_WAIT_WINDOW` is a number of seconds, `0` by default, which changes nothing. It is read under `resume-wait` alone. Above `0`, the hook refuses a firing whose decision would be **allow** while the live tasks hold a running `shell` task the session launched, on any reading. The ownership test is the task view's whole-token match. An absent or unreadable transcript counts no task as own, as under `resume-wait` already. A firing whose loop guard is true allows, so the window refuses once per wait. A helper allows, as on every arm.
>
> The refusal names the running own task ids and the window. It names one foreground shell call, with its timeout set to the window, in either of two forms:
> - `while kill -0 <pid> 2>/dev/null; do sleep 5; done`, on the pid the task's own launch record names;
> - `until <done>; do sleep 5; done`, on the task's own artifact.
>
> A task with neither form waits on its completion notification. It keeps the task view's observer exit: a task that is the session's own wait, with nothing to make its condition true, is stopped. The session's next turn end carries the loop guard and allows, so a wait outlasting the window ends the turn on the completion path the member already rules.

- **Why refuse once, not hold.** The window is advice at the moment advice is cheapest, never a second secured set. The completion path stays the member's wait. A held refusal over a task outlasting the window would turn `resume-wait` back into `refuse` for that task, which the wait set already offers as its own member.
- **Why no duration predictor.** The payload carries no task start time, and the adopter's attested stops are `green` allows over tasks with no launch record, so the stall bound has no record to age. The window is the consumer's statement of how long an in-turn wait is worth, the reasoning *Why opt-in* gives the stall bound.
- **Why ownership errs toward no refusal here.** Elsewhere under `resume-wait` ownership licenses an allow, so the test errs toward the refusal. Here it licenses a refusal whose remedy is a wait on the session's own pid or artifact. A sibling's task gives the session neither, and the refusal is bounded to one firing either way.
- **Why the window is `resume-wait`'s alone.** Under `refuse` the task view already refuses every own running task, without a bound. The knob is validated under either member and read under one.
- **The window is no lever off.** It adds one refusal and narrows none, so *No knob turns the refusal off* stands unchanged.

The section's other text follows.

- **The contract sentence.** The `resume-wait` half of **The contract under `refuse`…** gains: "and, with the window above `0`, once on an allowing reading while the session launched a running `shell` task".
- **The table.** Its `resume-wait` column takes one note under the table, rather than a cell on every row: with the window set, an allowing row refuses once over an own running task.
- **The ownership paragraph.** "The transcript is read only when the view holds a running `shell` element, under `resume-wait` only on `red`" gains: "or on any allowing reading with the window set".
- **The honest limit "An own task the harness never completes holds the session…".** It narrows. With the window set, that turn end is refused once and names stopping the task, the exit `refuse` named. The hold remains after the second turn end.
- **The log.** The log line gains `window=<seconds>` immediately before `wait`, the bound the firing was taken under, `0` where none was set. Its reader is the triage, on the ground `stall_age` gives: one append-only log spans a change of the bound.
  - Under `resume-wait`, a `decision=refuse` beside a non-refusing verdict marks a window refusal and no other arm.
  - **Honest limit.** Beside `verdict=red`, a window refusal and a refusal over a detached producer share a row. The session's next row tells them apart, since only the window's is followed by an allow carrying no record change.
- **The refusal message rules.** They gain the window arm: the finding, the own task ids, the window and the three exits above. It shares the `red` arm's record-set rendering where the reading is `red`.

delegation-kit/SPEC.md §Layout and configuration gains, after `DELEGATION_KIT_STOP_STALL_AGE` (**Not yet applied**):

> - `DELEGATION_KIT_STOP_WAIT_WINDOW` — the turn-end hook's short-wait window, in seconds (§The turn-end liveness hook), read under `resume-wait` alone. Default `0`, which refuses nothing. The table validator refuses a value that is not a non-negative integer at exit 2, and at the hook a malformed value declines with the operator notice, as `DELEGATION_KIT_STOP_WAIT`'s does. **Honest limit:** a harness caps a foreground call's timeout, and a window above that cap names a wait the harness will move to the background. The cap is the harness's, so no validator here reads it.

### (2) `handback-guard` refuses a handback over an own live task {design-bearing} {user-facing: a dispatched session calling the handback tool while a background task it launched is live is refused, with the two exits named}

delegation-kit/SPEC.md gains a section, **The handback guard**, after §The turn-end liveness hook's subsections. Its rule (**Not yet applied**):

> `handback-guard` is an opt-in before-tool-call member on the handback tool (gate-sdk/SPEC.md §The hook contract), inert until a consumer registers it. It **refuses a dispatched session's handback while a background task the session launched is live**, on the template's own rule that a dispatched agent never hands back over running work (`templates/agent-execution.md`, **Background + notification, never poll**). It reads the emitting child's own transcript, located through the binding's transcript row. An **own live task** is a launch whose result carries a background task id, where no later line carries a completion notification naming that id and no later stop call names it. A producer or an observer refuses alike: the producer is awaited and the observer is stopped. The member tells neither apart, since only the session knows which it launched.
>
> The refusal names the live task ids and both exits:
> - **await it in-turn** on its own artifact, as the template's waiting rule says;
> - **stop it** by its id, where it is an observer.
>
> It names no exit that hands back over the task.
>
> **Outside a child it makes no decision.** Only a dispatched session holds the handback tool, and the child id's presence marks the nesting. **An unreadable transcript fails open but loud.** A missing path, a read error or a line that does not parse is no decision with the operator notice naming it: an exit 2 the harness's drift caused would refuse every handback. This is guard-kit/SPEC.md §The shell guard's fail-open-but-loud posture. The member reads the transcript once per firing, logs nothing and takes no knob. It is tree-free: the transcript's path arrives absolute in the payload.
>
> **Honest limits.**
> - **The transcript is uncontracted harness state.** The member's whole subject rests on it, as the task view's ownership test does. A revision renaming the launch key or the notification's id element fails the member open; one dropping the stop call's id leaves a stopped observer refusing, and the refusal still names the await exit. Only a fresh live check catches either.
> - **That a before-tool-call event fires on the handback tool is inferred.** No recorded firing shows it. Until a live check shows it, wiring the member may enforce nothing.
> - **A task stopped by a route the transcript does not record still refuses**, for example one killed from a shell by its pid. The session's exit is the await, which returns at once on an exited pid.

The honest limit on the stranded wait in §The delegation model ("nothing refuses a handback over a live observer…") narrows to (**Not yet applied**):

> *Honest limit:* the refusal is `handback-guard`'s where a consumer wires it, and it reads uncontracted transcript state (§The handback guard). Unwired, nothing refuses a handback over a live observer. The before-tool-call payload carries no task state, and the turn-end refusal after a handback reaches the close-stage triage alone.

**The `resume-wait` honest limit "An undeclared handback passes"** narrows: with the guard wired, a handback over an own live task is refused whether or not a record declares one. The marker keeps its reader, the set-level refusal of a detached producer's handback, which the guard does not see when the task view holds none of the session's own.

delegation-kit/SPEC.md §Layout and configuration gains the registration paragraph beside `subagent-stop-liveness`'s (**Not yet applied**):

> `handback-guard` registers under `PreToolUse` with the handback tool as its matcher, the binary as `command` and `--hook handback-guard` as `args`. It reads no knob and runs with no repository. Registration is the whole opt-in, and a permission-surface write, so it is the consumer's own act and never an agent session's.

### (3) gate-sdk names the handback tool and the transcript's task keys {mechanical}

gate-sdk/SPEC.md §The hook contract (**Not yet applied**):

- **The tools a matcher names** gains *the handback tool* after the message tool. The *task-stop tool* is added as a role a member reads in the transcript, never one a matcher names.
- **The transcript** role gains the *child transcript name*, the *background task id* on a launch's result, the *completion notification* naming that id, and the task-stop call's *task id*.
- **The binding table, Claude Code.** The Tools row gains handback `SubagentHandback`. The Transcript row gains:
  - a child's transcript `agent-<child id>.jsonl` under `<session-id>/subagents/`;
  - a launch result's `backgroundTaskId`;
  - a user line's `<task-id>` element, inside the completion notification;
  - the task-stop tool `TaskStop` with its `task_id` input.
- **The tree-free roster sentence** under §The harness-integration arm names `handback-guard` with the other tree-free members.

`native/src/hook/binding.rs` gains the constants, and its unit test holds them to the rows. These spellings were read off recorded transcripts (see the count table above), never recalled. Which payload path names the emitting child's own transcript at a before-tool-call firing inside a child is inferred. The build's live check settles it and the row records what it finds.

### (4) One contract, no state refused twice {design-bearing} {user-facing: a consumer wiring both members meets each refusal at the act it governs}

delegation-kit/SPEC.md §The handback guard closes on (**Not yet applied**):

> **One turn-end contract, two acts.** The handback guard refuses the **handback act**. The turn-end hook refuses **turn ends**: the record set and the task view always, and the window once under `resume-wait`. A session whose handback is refused has not ended its turn, so the turn-end hook does not fire on that state. A handback the guard allows holds no own live task in the transcript's reading. So the turn-end refusal that follows a delivered handback is reached only where the two readings disagree, which is the transcript's drift. It remains a log row for the triage, the residue the delivered-report paragraphs already name.

The delivered-report paragraphs of §The turn-end liveness hook gain one sentence pointing at this one. The guard is the in-band refusal those paragraphs found missing.

### (5) The tests hold both members {mechanical}

- **`native/src/hook/stop_liveness.rs` stub-driven lane.** Under `resume-wait` with a window:
  - an allowing reading (`green`, `red` with an own task, `unavailable`) over an own running task refuses, with the window and the task id in the stderr and `window=` in the row;
  - the same firing with the loop guard true allows;
  - a helper allows;
  - a foreign task, an unreadable transcript and window `0` allow;
  - under `refuse` the window changes no row.
- **The arity cases** take the new field.
- **`scripts/gate-tests/subagent-stop-reader.test.sh`** gains a window lane through the wired arm. It covers a firing and a non-firing case of `window=`, the fixture-pair discipline transplanted, as for `runs`.
- **`native/src/hook/handback.rs` cases**, over synthetic transcripts written by the test:
  - a launch with no later notification or stop refuses, naming the id (the red case);
  - a launch with a notification, and a launch with a stop call, allow;
  - two launches with one live refuse, naming only the live one;
  - no child id allows;
  - a missing transcript and a malformed line allow with the notice.
- **The member table's own tests** take the new row, its owner held to the module's leading `spec:` binding.

## Producers and consumers

- **The window.** Producer: the consumer's knob file. Consumers: the turn-end hook, its log's `window` field and the close-stage triage reading it. The adopter that asked keeps its own window at its current value and retires its own two stop hooks at the tag that ships this.
- **The handback refusal.** Producer: `handback-guard` over the child transcript, which the harness writes. Consumer: the dispatched session, at its handback call.
- **The binding spellings.** Producer: `native/src/hook/binding.rs`. Consumers: `handback-guard`, and the binding test holding the table.
- **Red conditions on the narrowing.** None narrows a refusal.
  - The window adds a refusal on allowing firings alone, and only with the knob above `0`.
  - The guard adds a refusal at an act nothing refused.
  - The two narrowed honest limits narrow claims, not refusals. Each keeps the unwired and drifted cases it still owes.

## Existing sections updated

- `delegation-kit/SPEC.md`:
  - §The delegation model, the stranded-wait honest limit (delta 2);
  - §The turn-end liveness hook: the contract sentence, the table note, the ownership paragraph, the delivered-report paragraphs, the `resume-wait` member and its honest limits, the log line, its field list and order paragraph, the refusal message rules, and the stub and real-reader lane paragraphs (deltas 1, 4, 5);
  - the new §The handback guard (deltas 2, 4);
  - §Layout and configuration, the knob list and the registration prose (deltas 1, 2);
  - §Testing, the new member's cases (delta 5).
- `delegation-kit/README.md`: the turn-end wiring step names the window, and a step wires the guard (deltas 1, 2).
- `gate-sdk/SPEC.md`: §The hook contract roles and the Claude Code table's Tools and Transcript rows; the tree-free roster in §The harness-integration arm (delta 3).
- `docs/delegation-kit/SPEC.md`, `docs/gate-sdk/SPEC.md`, `docs/delegation-kit/README.md`: the mirrors, regenerated (all deltas).
- `docs/hooks/handback-guard.md`: new, its knob block generated by `--emit hook-knobs --write`. `docs/hooks/subagent-stop-liveness.md` takes the new knob row through the same emitter, and `docs/install.md`'s session-hook list names the page (deltas 1, 2).
- `native/src/knobs/delegation_kit.rs`: the knob and its validator (delta 1).
- `native/src/hook/stop_liveness.rs`: the window arm, the log field and the refusal arm (delta 1).
- `native/src/hook/handback.rs`: new (delta 2).
- `native/src/hook/mod.rs`: the member row and the window knob in the stop member's slice (deltas 1, 2).
- `native/src/hook/binding.rs`: the role constants and the test (delta 3).
- `scripts/gate-tests/subagent-stop-reader.test.sh`: the window lane (delta 5).
- `native/src/emit/feature_roster.rs`: the new member's one-line purpose row, beside its siblings' (delta 2).
- `docs/enforcement.md`, `docs/llms.txt`, `docs/llms-full.txt`, `.workflow/surface-ceiling.txt`: the generated projections naming the member, each regenerated by its own command as `docs/generated-projections.md` rosters them (delta 2).

The turn-end roster is from `grep -n "resume-wait\|TASK_REFUSAL\|stall_age" delegation-kit/SPEC.md native/src/hook/stop_liveness.rs` at rev 174a4325d. The member roster is from `grep -rln "escalation-guard\|context-size-advisory\|agent-budget-guard"` over the tree at rev bffb8ec84, minus the files that name a member for a reason of its own (a guard-kit rule's cases, a release post, a registration the consumer writes).

## Retired spellings

- None — every existing knob, field and member keeps its name and meaning; the log gains a field, which its open field set admits.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the window, the guard and the binding role.
- [ ] **Live check** — the operator applies the guard's registration from a diff the build prepares (permission-settings edits are never made by hand), and a child handing back over a backgrounded observer is refused. That is the firing the inferred before-tool-call premise and the child-transcript path rest on. A window refusal reaching a `resume-wait` session is read off one live firing too.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — none declared, and none made.
- [ ] **Battery and suites** — the full battery green, the delegation-kit and gate-sdk suites run, `scripts/gate-tests/subagent-stop-reader.test.sh` run, and `check-crate-arms` run explicitly (§The turn-end liveness hook).
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
