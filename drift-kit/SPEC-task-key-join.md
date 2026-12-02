# SPEC amendment: task-key-join

Pairs `stage-economics-task-key-join`. Both meters key a session by the stamp that names it, so a consumer that keeps no lifecycle stamps prices nothing and ranks nothing. This amendment adds a second join, keyed by a consumer command that maps dispatched agents to the consumer's own task keys. It is selected per run with `--by task`, writes to logs of its own, and leaves the stamp join the default and its trend log unchanged.

**What the tree does today**, each bullet with the probe that settled it:

- §The stage-economics meter joins stamps, transcripts and the price table on the session, attributing a session to the `(iteration, stage)` of its last stamp. A transcript no stamp names is counted in the under-count bound and takes no row. `--emit stage-economics` reads no operand (`emit(_args)` in `native/src/emit/stage_economics.rs`).
- §The manual-operation meter's sessions are the transcripts the stage-economics attribution gives one iteration's row keys, and its usage is `--emit manual-ops [iteration]` (`USAGE` in `native/src/emit/manual_ops.rs`).
- The fan-out row's parent walk already resolves a bare agent id against `agent-<id>.jsonl` in a `subagents/` directory, `<id>.jsonl` the fallback, and walks a nested transcript to its nearest anchor through the meta record's parent id.
- Each usage-bearing transcript line the harness writes carries an ISO `timestamp`, a coupling probed on one local dispatched transcript, where the lines lacking it (the request blobs among them) carry no usage. Neither meter reads it today: `git grep -n timestamp -- native/src/sessions.rs native/src/emit/stage_economics.rs` finds nothing.
- `DRIFT_KIT_PRICE_PAGE_CMD` is the kit's command-knob precedent: one `[] = word` line per argv element, spawned with no shell, default empty (`Row::indexed` in `native/src/knobs/drift_kit.rs`).
- `smoke/install.sh` is the stage-economics meter's behavioural oracle, over fixture sets of its own.

## What changes

### (1) The task join {design-bearing} {user-facing: the entry's deliverable, a join keyed by a consumer key-source command beside the stamp join, its rows in a log of their own and the stamp keying the default, settled as a `--by task` selector, one key token per agent, and a named agent's subtree folded into its row}

**Not yet applied** — §The stage-economics meter gains a subsection after its feeding paragraphs:

> ### The task join
>
> **`--emit stage-economics --by task` keys transcripts by the consumer's tasks instead of by stamps.** `--by stage`, the stamp join above, is the default, so a bare run reads as it always has. Any other `--by` value is a usage error at exit 2, the arm's one non-zero exit.
>
> - **The key source.** `DRIFT_KIT_TASK_KEY_CMD` names a command, spawned with no shell and no operand, whose stdout lines are `<agent-id> <key>`. `<agent-id>` is a dispatched agent's id, bare or with its `agent-` prefix. `<key>` is one whitespace-free token the consumer composes from its own fields, a task, an item and a kind joined as it likes. A line of any other shape is skipped and counted.
> - **The resolution.** An agent id resolves as the fan-out walk resolves a parent id, to `agent-<id>.jsonl`, else `<id>.jsonl`, in a `subagents/` directory under `DRIFT_KIT_SESSIONS_DIR`. An id resolving no transcript, or one the source names under two keys, takes no row and is counted, never guessed.
> - **The row.** A resolved agent anchors its key, and every nested transcript whose parent walk reaches it before another anchor folds into the same row. A task spanning several agents sums into one row, the fold of The trend log. A transcript no anchor reaches, a lead's own among them, takes no row and stays in the under-count bound, since a lead's turns carry no task.
> - **The date** is the ISO day of the latest timestamped usage-bearing turn among the row's transcripts, so a re-run re-dates nothing. A row with no timestamped turn takes the run's date, counted on stdout as a stamp-less stage row is. The price in force is read on that date.
> - **The log.** One line per `(key, model)` is written to `DRIFT_KIT_TASK_ECONOMICS_LOG`, grammar `<date> <key> <model> in=<tok> out=<tok> cr=<tok> cw=<tok> cost=<usd|n/a>`. The dedup key is the pair, and the replace in place, the fold before the write and the deterministic model order are The trend log's.
>
> **Two logs, two partitions of one spend, never one sum.** The attribution invariant holds inside each log: a transcript takes one row key per join. A consumer running both joins finds a dispatched agent in a stage's fan-out row and in its task's row, and adding the logs counts it twice. So the task rows never enter the stage log, whose readers read stage-or-role values.
>
> - **Why a selector, not a second log written on every run.** A consumer with stamps and no task source would pay a spawn per run for a notice, and one with a task source and no stamps would read a stamp notice. Each run reads the inputs its join needs.
> - **Why one key token.** A fixed field count would carry one adopter's tracker into the kit's log grammar. The consumer's own reader splits the token it composed.
> - **Why the subtree folds in.** The fan-out row is separate because a stage's own burn and its delegation are both decision inputs. A task's spend is the question here, and its agents' children are part of it.
>
> **Degradation.** An empty `DRIFT_KIT_TASK_KEY_CMD` under `--by task` is a 0-exit notice naming the knob. A command that cannot be spawned or exits non-zero is a notice naming it, with no row written. The meta layer's absence costs the fold and nothing else: a named agent's own transcript still takes its row. Every other branch is the stamp join's, the price table's included.
>
> **Readers.** The arm's own dedup, and the consumer reading per-task spend. No kit reader takes the log, `/economics`, the statistics view and `kpi-stage-economics-lag` keeping the stage log alone.

§The manual-operation meter's usage `--emit manual-ops [iteration]` is rephrased as `--emit manual-ops [<iteration> | --by task <task>]`, and its *The sessions* bullet gains a sentence:

> Under `--by task <task>`, the transcripts are those the task join (§The task join) attributes to the task key `<task>`, through the same attribution run, and the log is `DRIFT_KIT_MANUAL_OPS_TASK_LOG`, its lines `<task> <kind> <key>`, its iterations column counting the logged task keys in which an operation ranked. `<rows>` is not printed, since every session is the one task's. The task operand is required under `--by task`, a usage error at exit 2 where absent.

§Layout and configuration gains three knob bullets after `DRIFT_KIT_MANUAL_OPS_LOG`:

> - `DRIFT_KIT_TASK_KEY_CMD` — the task join's key source (§The task join), a command knob like `DRIFT_KIT_PRICE_PAGE_CMD`; default empty, the task join off.
> - `DRIFT_KIT_TASK_ECONOMICS_LOG` — the task join's log; default `.metric/task-economics-log.txt`, derived under `DRIFT_KIT_METRIC_DIR`.
> - `DRIFT_KIT_MANUAL_OPS_TASK_LOG` — the manual-operation meter's log under `--by task`; default `.metric/manual-ops-task-log.txt`, derived under `DRIFT_KIT_METRIC_DIR`.

This repo leaves the key source empty.

### (2) The code {mechanical}

**Not yet applied** — `native/src/emit/stage_economics.rs` reads the `--by` operand and runs the task join: the key source spawned through the command-knob helper `DRIFT_KIT_PRICE_PAGE_CMD` uses, resolution through `native/src/sessions.rs`' `find` and the parent walk reused from `fanout_pass`, where it lives inline today, the timestamp read added to the module's own usage reader, and the writer parameterized by its log and key. The stage-economics row in `native/src/emit/mod.rs`' `ARMS` becomes `Grammar::Parsed` with a `USAGE`, as manual-ops' is, since its `Grammar::Flags(&[])` refuses any token before the arm runs. `native/src/emit/manual_ops.rs` takes `--by task <task>` and its log. `native/src/knobs/drift_kit.rs` gains `Row::indexed("DRIFT_KIT_TASK_KEY_CMD", &[])` and the two derived log rows, and both arms' declared rosters gain the knobs they read.

### (3) The fixture case {mechanical}

**Not yet applied** — `smoke/install.sh` gains a task-keyed fixture set: a lead transcript, two named agents, one of them with a child whose meta record names it, an unnamed agent, and a key-source script printing the two keys and one malformed line. It asserts one row per `(key, model)`, the child's usage folded into its parent's row, the unnamed agent and the lead in the under-count bound, the malformed line counted, a byte-identical re-run and an untouched stage log. A `--by task` manual-ops case over the same set asserts its log line, and an empty knob and a bad `--by` value assert the notice and the exit-2 usage error.

## Producers and consumers

- **`DRIFT_KIT_TASK_KEY_CMD`.** Producer: the consumer's knob file and its command (delta 1). Consumers: both meters under `--by task` (delta 2).
- **The task rows.** Producer: the task join (delta 1). Consumers: the arm's dedup and the consumer. The stage log's readers are untouched.
- **The transcript timestamp.** Producer: the harness. Consumer: the task join's date (delta 2), the same harness coupling class the meter already reads.
- **Point 2, roster-holding readers.** The knob table and the SPEC's knob roster, read by `check-knob-citation` and `check-knob-default-coupling`. Each arm's declared knob roster and its `USAGE`. The generated-projection and `.metric/` rosters do not list meter logs (`git grep -n manual-ops-log -- docs/generated-projections.md` finds nothing). Roster probe: `git grep -n -e DRIFT_KIT_MANUAL_OPS_LOG -e 'manual-ops \[iteration\]' -- drift-kit native/src`, which also finds the README's usage line.
- **Point 5, narrowing.** None: a run with no `--by` reads as today.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `drift-kit/SPEC.md` §The stage-economics meter — the task join subsection (delta 1).
- `drift-kit/SPEC.md` §The manual-operation meter — the usage and the sessions bullet (delta 1).
- `drift-kit/SPEC.md` §Layout and configuration — the three knob bullets (delta 1).
- `drift-kit/SPEC.md` §Testing — the smoke's fixture sets gain the task-keyed one (delta 3).
- `native/src/emit/stage_economics.rs` — the join and the writer's parameters (delta 2).
- `native/src/emit/manual_ops.rs` — the task scope and its usage (delta 2).
- `native/src/emit/mod.rs` — the stage-economics row's grammar and its `USAGE`, and the two comments counting the meters' knobs, which read the new ones (delta 2).
- `drift-kit/SPEC.md` §The stage-economics meter and §The manual-operation meter, on the lines that list the metric-dir members and count the smoke's fixture sets (six, which reads seven) (deltas 1 and 3).
- `native/src/knobs/drift_kit.rs` — the rows (delta 2).
- `drift-kit/smoke/install.sh` — the fixture case (delta 3).
- `drift-kit/README.md` — the manual-ops usage line, and a stage-economics line naming `--by task` (delta 1).
- `.workflow/release-declarations.md` — a knobs bullet and a behaviour-change bullet for `--by task` (delta 1).
- `docs/drift-kit/SPEC.md` — the generated mirror (all deltas).
- `docs/drift-kit/README.md` — the generated mirror (delta 1).

## Retired spellings

- `--emit manual-ops [iteration]`, the usage, becomes `--emit manual-ops [<iteration> | --by task <task>]` (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the notices name the knob or the command, and the usage error the operand.
- [ ] **Merged with no information lost** — the manual-ops usage is rephrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls drift-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `stage-economics-task-key-join` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
