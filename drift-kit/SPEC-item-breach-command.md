# SPEC amendment: a limit breach handed to the consumer's own store

Amends **drift-kit/SPEC.md** §The item limits, with **gate-sdk/SPEC.md** §The non-gate arm and one bullet of `delegation-kit/templates/agent-execution.md`, for queue entry `item-breach-command`, so that a consumer whose decisions live in its own store receives each breach there and no agent files a bullet nobody reads.

**Stage decisions:**

- **The command replaces the inbox write and nothing else.** What counts as a breach, what makes one new and the log that remembers it stay as they are, so setting the knob on a tree with a breach log hands over only what that log does not hold.
- **A linked worktree hands over too.** The inbox is a tracked file, which a worktree must not write in the main checkout's place. The store is outside every checkout, and the breach log is anchored to the main checkout already, so neither reason applies.
- **A failure is loud, and the breach stays new.** An unlogged breach is offered at the next run, so nothing is lost by stopping, and an exit of 0 would hide a store that receives nothing.

## What changes

### (1) `DRIFT_KIT_ITEM_BREACH_CMD` and its bound {mechanical} {user-facing: lead decision, 2026-12-24, for both knobs and their defaults}

drift-kit/SPEC.md §Layout and configuration gains, after `DRIFT_KIT_ITEM_BREACH_LOG` (**Not yet applied**):

> - `DRIFT_KIT_ITEM_BREACH_CMD` — a command knob, default empty: the consumer's command that receives a breach (§The item limits). Empty, `--consult` files to the consult inbox.
> - `DRIFT_KIT_ITEM_BREACH_TIMEOUT` — positive integer seconds bounding each breach command; default `30`. The table validator refuses any other value at exit 2 naming the knob.

### (2) What `--consult` does with it {design-bearing} {user-facing: lead decision, 2026-12-24, as delta 1}

In drift-kit/SPEC.md §The item limits, the **`--consult`** bullet opens "files each breach to the consult inbox, or hands it to the consumer's command", and this bullet follows it (**Not yet applied**):

> - **A breach command.** With `DRIFT_KIT_ITEM_BREACH_CMD` set, `--consult` spawns it once per breach the log does not hold, in the order the states print, and neither reads nor writes the inbox. It runs with no shell, standard input null, the repository's toplevel as working directory, and is killed with every process it started at `DRIFT_KIT_ITEM_BREACH_TIMEOUT` seconds.
>   - **The operands** are `<item> <open> <reading> <limit> <question>`, appended after the argv's last element. The first four are the breach log's key, spelled as the log spells it. The question is one argument, the text the inbox bullet carries after its date, so it holds a ratio and no sum.
>   - **Exit 0** is the hand-over, whatever the command printed: the breach is logged and the run prints `handed over: <item> <reading>`.
>   - **A command that cannot run, exits non-zero or outlives its bound** stops the run at exit 3, naming the knob, the item and the cause. The states and the hand-overs before it are printed first and stand. The breach it failed on, and each after it, stays unlogged and is offered again at the next `--consult`.
>   - **A linked worktree** hands over as the main checkout does, since the store is outside both and the breach log is the main checkout's. No bullet is printed to hand back.

**Filed once** takes the command in: a hand-over is logged as a filing is. Its sentence on a linked worktree is held to a run with no breach command.

### (3) Where the arm may now fail {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1}

**It asks and never blocks** reads (**Not yet applied**):

> **It asks and never blocks.** Exit is 0 whatever the states, and on an item source that is unset, cannot be spawned or exits non-zero, each a notice naming the knob. `--consult` without `--item-limits`, or `--item-limits` beside `--manual-ops`, is the usage error at exit 2. A failed write of the log, the inbox or the breach log is exit 3, and so is a breach command that fails, since a breach that reached nobody is no answer.

**Honest limits** gains (**Not yet applied**):

> Two sessions at once can each hand over one breach, and one whose log write fails after the hand-over is offered again, so the store deduplicates on the first four operands.

### (4) A class limit and a breach command together {mechanical}

The `<limit>` operand is the limit that applied to the item. Under a class row, which `item-limit-classes` adds, that is the class row's. The class is no operand, since the item names it in the consumer's own tracker. A class row of `off` yields no breach, so it spawns nothing. A class change is a new breach, and is handed over, where the item is past the limit it gives and the log holds no breach under that limit. Whichever unit lands second reads its passage against the other's.

### (5) The protocol bullet {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1}

In `delegation-kit/templates/agent-execution.md`, the last sentence of the bullet on a failed round reads (**Not yet applied**):

> Carry any `past` line in your report, commit the inbox bullet where the run filed one, and carry on: a breach asks for a decision and stops nothing.

### (6) The spawner rosters {mechanical}

gate-sdk/SPEC.md §The non-gate arm names the knob in both clauses on `--task-economics`: the network spawners, and the bullet on what a consumer's drift knob changes. Each reads "`DRIFT_KIT_ITEM_BREACH_CMD` under `--consult`, where set".

drift-kit/SPEC.md §Layout and configuration's paragraph on a sibling kit's knob says the arm files a breach under `LIFECYCLE_KIT_CONSULT_INBOX_FILE` where no breach command is set.

### (7) The crate {mechanical}

- `native/src/emit/item_limits.rs`: `settle` takes one of two sinks, the inbox or the command, and logs after either. The spawn is `proc::consumer_spawn`, as `--audit-file`'s is.
- `native/src/emit/task_economics.rs`: the two knobs join the arm's declared set, and a fault carrying output prints it before the message.
- `native/src/knobs/drift_kit.rs`: the two rows, the timeout under the check its price-page twin takes.

### (8) Tests and declaration {mechanical}

- Unit tests: `settle` over a command sink records each breach after its hand-over, stops at the first failure with the earlier ones recorded, and hands over from a linked worktree. The two inbox cases stand unchanged.
- `drift-kit/smoke/install.sh`, with a stub that appends its operands to a file: one breach handed over with the five operands, the inbox untouched, a second run spawning nothing, and a raised limit that is passed handed over again. A stub that exits 1 is exit 3 naming the item, with the states printed and the breach log without it, and a passing stub then receives it. A stub that sleeps past a bound of 1 is killed at exit 3. A stub that is not there is exit 3. A run without `--consult` spawns nothing. A bound of `0` is refused at exit 2.
- One smoke run binds a class row and the command together, and its operand is the class row's limit. The unit that lands second adds it.

The unreleased declaration records the two knobs, the `handed over:` line, the new exit-3 cause and the protocol bullet's text. No gate is added, and a tree that sets neither knob sees no change in output or exit.

## Producers and consumers

- **`DRIFT_KIT_ITEM_BREACH_CMD`, `DRIFT_KIT_ITEM_BREACH_TIMEOUT`** — producer: the consumer's knob file. Consumer: `--task-economics --item-limits --consult`.
- **The five operands** — producer: the arm, one set per new breach, enabled by the command. Consumer: the consumer's command. The first four are its deduplication key and the fifth is what its reader answers.
- **The breach log line** — producer: the arm, after exit 0. Consumer: the arm's next run, which leaves the breach out.
- **The `handed over:` line and the exit-3 message** — producer: the arm. Consumer: the agent running the protocol's bullet, which reports them.
- **No corpus narrows.** The breaches found are the same with the knob set or empty.

## Existing sections updated

The roster was drawn from `grep -rn 'ITEM_BREACH\|ITEM_EVENTS_CMD\|--consult\|consult inbox'` over the kits' `*.md`, `delegation-kit/templates/`, `drift-kit/smoke/`, `.claude/` and `native/src`. The generated docs mirrors are not listed, since they regenerate.

- `drift-kit/SPEC.md` §The item limits — the `--consult` bullet, the breach command, the logging rule, the exits and the limits (deltas 2, 3, 4).
- `drift-kit/SPEC.md` §Layout and configuration — the two knobs and the sibling-knob paragraph (deltas 1, 6).
- `drift-kit/SPEC.md` §Testing — the breach-command cases (delta 8).
- `drift-kit/README.md` — the sentence on `--consult`, and its line in the command list (delta 2).
- `gate-sdk/SPEC.md` §The non-gate arm — the two roster clauses (delta 6).
- `delegation-kit/templates/agent-execution.md` — the failed-round bullet (delta 5).
- `native/src/emit/item_limits.rs` — the two sinks (delta 7).
- `native/src/emit/task_economics.rs` — the knob set and the printed output of a fault (delta 7).
- `native/src/knobs/drift_kit.rs` — the two rows and the validator (delta 7).
- `drift-kit/smoke/install.sh` — the breach-command runs (delta 8).

**Refused:** a non-zero exit on a breach, against the section's rule that it asks and never blocks. A command behind `--emit file-consult`, whose family runs inside a fenced session because it spawns no consumer command.

## Retired spellings

- None — the inbox path, the breach log and every line printed without the knob keep their form.

## Definition of Done

- [ ] **Causal completeness.** Each knob, operand and line is written by a named producer and read by a named consumer above.
- [ ] **Instruction surfaces: instruction only.** Each merged passage states the rule and its reason, with no history of how it was reached.
- [ ] **Declared.** The unreleased declaration carries the two knobs, the new line, the exit-3 cause and the protocol bullet.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Removals propagated.** No text still says every breach is filed to the inbox, or tells an agent to commit a bullet without the condition.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit.
- [ ] **Entry moved.** `item-breach-command` is moved to Done in a stage before the drain stage.
