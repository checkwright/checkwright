# SPEC amendment: a limit on what one work item may cost

Amends **drift-kit/SPEC.md** (a new §The item limits, §The task-economics arm, §Layout and configuration, §Testing), **lifecycle-kit/SPEC.md** §The consult inbox and **delegation-kit/SPEC.md** §The delegation model, with the protocol template, for queue entry `item-spend-limit`, so that a work item that costs more than its owner allowed, or keeps failing, is put in front of a person while it is still running.

The task-economics arm prices each of the consumer's tasks. Nothing says how much is too much, so an item's overrun is seen only by someone reading the rows.

**Stage decisions:**

- **The limit is on `cost=`, never on `wt=`.** The weighted reading counts in input tokens of the row's own model, so adding it over an item worked by two models adds unlike units. It is also never logged. The cost is the same draw in one unit, and the log keeps it.
- **One limit for every item**, set in config before any item starts. An item's own limit is no part of this unit.
- **The consumer's command says what an item is.** When its window opened, which task keys belong to it and which rounds failed are facts of the consumer's tracker, so the kit names no tracker, no key grammar and no severity vocabulary.
- **An operand picks the notice or the consult, not a knob.** Whether a person or an agent is reading differs from run to run in one tree.
- **A filed breach carries a ratio, never a sum.** The consult inbox is committed, and drift-kit/SPEC.md §The measure review already keeps sums of money out of tracked files.
- **It never blocks.** No exit code and no gate reads the state.
- **A severity is always a word.** A tracker that records none prints a fixed one, so the round line keeps one shape for every tracker (lead decision, 2026-12-24).
- **A breach is filed under the inbox's own knob**, the one case where drift-kit resolves a sibling's knob instead of its own (lead decision, 2026-12-23).

## What changes

### (1) `--task-economics --item-limits` reads each item against its limits {design-bearing} {user-facing: lead decision, 2026-12-23, that the kit ships the per-item limit with `off` among its values and the consumer's config holds the limits}

drift-kit/SPEC.md gains this section after §The task-economics arm (**Not yet applied**):

> ## The item limits
>
> **`--task-economics --item-limits [--consult]` says which work items are past what their owner allowed.** It is the per-item case of doctrine-kit/DOCTRINE.md, *Name the revert signal first*: the limit is the revert line, named in config before the item starts, each failed round is the review trigger, and the decision is whether to carry on, narrow, split or stop the item. With no limit bound, the default, it prints `item-limits: off` and spawns nothing.
>
> - **The limits.** `DRIFT_KIT_ITEM_LIMITS` is keyed by reading. `cost` is US dollars at the price table's rates, and `rounds` is the weighted count of failed rounds. Each is a positive decimal, and binding one alone leaves the other unread. An unknown key or another value is refused at exit 2, naming the key.
> - **The item source.** `DRIFT_KIT_ITEM_EVENTS_CMD`, spawned as the key source is, prints the items to read, one fact a line:
>   - `<item> open <date>`, the day its window opens, which is the day its design was decided. Of several, the latest counts.
>   - `<item> task <key>`, a task key that belongs to it, as the key or usage source spells it.
>   - `<item> round <date> <severity>`, one failed round, such as a review that asked for changes or a red gate. A tracker that records no severity prints a fixed word such as `none`, which weighs 1 like any severity the weights do not name. The field is required.
>
>   `<item>`, `<key>` and `<severity>` are whitespace-free tokens and `<date>` is a calendar-valid ISO day. A line of any other shape is skipped and counted. An item with no `open` line is not read and is counted. A key that two items claim counts for neither and is counted.
> - **The cost reading.** Where `cost` is bound, the arm's ordinary run comes first and writes its log. The item's cost is then the sum of the logged rows whose key it claims and whose date is on or after its window's day. So a task whose transcripts are gone still counts. A row at `≥` makes the sum a lower bound, and a row at `n/a` adds nothing and makes it one too. A sum with no priced row at all is `n/a`.
> - **The rounds reading.** Each failed round on or after the window's day adds its severity's weight. `DRIFT_KIT_ITEM_SEVERITIES` is keyed by severity, each value a non-negative decimal. A severity it does not name weighs 1, so with nothing bound the reading is a plain count.
> - **The line.** One per item, in the source's order: `<item> <state> since <date>: cost=<usd|≥usd|n/a>/<limit> rounds=<n>/<limit>`, an unbound reading left out. The state is `within`, or `past` followed by each reading over its limit. A lower bound over the limit is past it. An `n/a` never is.
> - **`--consult`** also files each breach to the consult inbox (lifecycle-kit/SPEC.md §The consult inbox) for a run whose reader is an agent and not the person who owns the limit. The bullet names the item, the reading, how many times its limit it stands at and the day the window opened, and asks for the decision. It carries no sum, since the inbox is committed. The item's token lands there, so compose one fit for the tracked tree.
> - **Filed once.** Each filing appends `<date> <item> <open> <reading> <limit>` to `DRIFT_KIT_ITEM_BREACH_LOG`, and a breach whose last four fields are already there is not filed again. Raising a limit or reopening a window arms it again. In a linked worktree the arm files nothing and records nothing. It prints the bullet, which the agent hands back to its dispatcher.
>
> **It asks and never blocks.** Exit is 0 whatever the states, and on an item source that is unset, cannot be spawned or exits non-zero, each a notice naming the knob. `--consult` without `--item-limits`, or `--item-limits` beside `--manual-ops`, is the usage error at exit 2. A failed write of the log, the inbox or the breach log is exit 3.
>
> **Honest limits.** A log row carries its task's last day, so a task that began before the window and ended inside it counts whole. The breach log is local, so two clones can each file one breach. Nothing runs the arm by itself: a consumer whose tracker records a failed round calls it there, and an agent follows the protocol's rule.

The usage string reads `--task-economics [--manual-ops <task> | --item-limits [--consult]]`. The two command-knob readers, the price cell and the inbox writer are the ones the crate has: `consumer_argv` and `spawn_cause` in `native/src/emit/price_coverage.rs`, and the append in `native/src/emit/file_consult.rs`, which moves behind a function both arms call.

### (2) The four knobs {mechanical}

Rows in `native/src/knobs/drift_kit.rs`, with the validator beside `DRIFT_KIT_KPI_TARGETS`'s. §Layout and configuration gains, after `DRIFT_KIT_MANUAL_OPS_TASK_LOG` (**Not yet applied**):

> - `DRIFT_KIT_ITEM_LIMITS` — keyed by reading, `cost` and `rounds`, what one work item may reach (§The item limits); default empty, no limit.
> - `DRIFT_KIT_ITEM_SEVERITIES` — keyed by severity, the weight of one failed round (§The item limits); default empty, each round 1.
> - `DRIFT_KIT_ITEM_EVENTS_CMD` — the item source (§The item limits), a command knob like `DRIFT_KIT_PRICE_PAGE_CMD`; default empty.
> - `DRIFT_KIT_ITEM_BREACH_LOG` — the breaches already filed (§The item limits); default `.metric/item-breaches.txt`, derived under `DRIFT_KIT_METRIC_DIR`.

The section's **A metric-dir member** roster names `DRIFT_KIT_ITEM_BREACH_LOG` (**Not yet applied**).

### (3) The task log gains a kit reader {mechanical}

§The task-economics arm (**Not yet applied**): its opening's usage names the new operands and cites §The item limits, and **Readers** reads "The arm's own dedup, §The item limits and the consumer reading per-task spend. No other kit reader takes the log", the rest unchanged.

This delta edits the section that `task-economics-usage-source` also re-phrases. That unit's build lands first and this one edits the merged text. The limit reads the log, so it works over whichever source wrote it.

That unit's **Degradation** opening and its `DRIFT_KIT_TASK_KEY_CMD` roster bullet have the arm a notice with no source set, which holds only for a run that measures. **Degradation** gains after its opening sentence (**Not yet applied**): "`--item-limits` with `rounds` alone bound measures nothing, so it reads no source and gives no source notice." The roster bullet reads "default empty, a measuring run a notice unless `DRIFT_KIT_TASK_USAGE_CMD` is set" (**Not yet applied**).

### (4) The consult inbox names the arm as a producer {design-bearing}

lifecycle-kit/SPEC.md §The consult inbox, **Producers**, gains after its first sentence (**Not yet applied**): "drift-kit's item limits are one more: an operator who binds a limit has asked in advance for advice on its breach, so the arm files a request for advice under `--consult` (drift-kit/SPEC.md §The item limits)." The section's rule that a session never files its own question as a request for advice stands, since here the question is the operator's and the arm composes it.

**The affordance** says its roster is `LIFECYCLE_KIT_CONSULT_INBOX_FILE` alone, which stays true of `--emit file-consult`. `--task-economics` declares that knob too.

drift-kit/SPEC.md §Layout and configuration, in the paragraph **A sibling kit's fact keeps drift-kit's own knob**, gains before its **A metric-dir member** sentence (**Not yet applied**): "A write into a sibling's surface reads that sibling's knob: `--task-economics` files a breach under `LIFECYCLE_KIT_CONSULT_INBOX_FILE`, since a second path knob would let a bullet land where no consultation reads it. The exception covers writes alone, and a read of a sibling's fact still takes drift-kit's own knob."

### (5) The agent half {design-bearing} {user-facing: lead decision, 2026-12-23, that delegation-kit carries the agent half of the per-item limit}

delegation-kit/templates/agent-execution.md gains one bullet after **A review read judges the whole slice** (**Not yet applied**):

> - **A failed round on a work item re-reads its limit, where the project binds one.** After you record a review that asked for changes, or a red gate, against an item, run `--task-economics --item-limits --consult` on the gate binary (drift-kit/SPEC.md §The item limits). Carry any `past` line in your report, commit the bullet it filed, and carry on: a breach asks for a decision and stops nothing.

delegation-kit/SPEC.md §The delegation model's list **Grounds of rules the template states bare** gains the matching ground after the review-read bullet (**Not yet applied**): "**A failed round re-reads the item's limit**: an agent inside a revise loop sees one more round each time and never the sum, so a rule tied to the round, and not the agent's judgment, puts the sum before a person."

### (6) The rosters outside the owning sections {mechanical}

- gate-sdk/SPEC.md §The non-gate arm: the network-spawner roster and the list of what a consumer's drift knob changes name `DRIFT_KIT_ITEM_EVENTS_CMD` under `--item-limits` for `--task-economics`, and the second also has its `git rev-parse` tell a linked worktree under `--consult` (**Not yet applied**).
- `native/src/emit/feature_roster.rs`: the arm's row names the limits beside the task join.
- drift-kit/README.md: the arm's command line names the operands, and the paragraph on the task join gains two sentences on what the limit does and that it is off until bound (**Not yet applied**).

### (7) Cases and the declaration {mechanical}

`drift-kit/smoke/install.sh` gains cases over its task-keyed set and a stub item source:

- nothing bound: the off line, and a source that would leave a marker leaves none;
- an item within, one past `cost` and one past `rounds`, with a weighted and an unnamed severity;
- a row and a round dated before the window, neither counted;
- a lower bound over the limit read as past, and an `n/a` that is not;
- a malformed line, an item with no `open` and a key two items claim, each counted;
- `--consult` filing one bullet that holds no cost figure, a second run filing none, and a raised limit that is passed filing again;
- the rounds limit alone, with no key or usage source set;
- the usage errors at exit 2, and a refused limit value.

A crate test holds the line parser and the linked-worktree branch. `.workflow/release-declarations.md` gains a feature bullet in the building commit (gate-sdk/SPEC.md §upgrade-smoke), naming the operand, the knobs, the off default and the template bullet.

## Producers and consumers

- **The limits and weights.** Producer: the consumer's drift config. Consumer: the item reading. An adopter who binds none meets no new output.
- **The item source's lines.** Producer: the consumer's command. `open` sets the window for both readings, `task` selects log rows, `round` feeds the rounds reading.
- **The task log.** Producer: the task run. New consumer: the cost reading, which takes `<date>`, `<key>` and `cost=`.
- **The breach log.** Producer and only consumer: `--consult`.
- **The filed bullet.** Producer: `--consult`. Consumers: the consult skill, `--emit consult-count` and the session brief that prints it, all by the bullet grammar the shared writer stamps. The filing session commits it, as the inbox's rule already has it.
- **The `past` line.** Consumers: the person at the terminal, and the dispatcher through the agent's report.

## Existing sections updated

Read from `git grep -n "task-economics\|TASK_KEY_CMD\|file-consult"`, less the generated mirrors, the queue and published posts.

- `drift-kit/SPEC.md` §The item limits — new (delta 1); §The task-economics arm (delta 3); §Layout and configuration — the four bullets and the metric-dir roster (delta 2), the key knob's bullet (delta 3), the sibling-write sentence (delta 4); §Testing — the cases' bullet (delta 7).
- `drift-kit/README.md` — the command line and the paragraph (delta 6).
- `lifecycle-kit/SPEC.md` §The consult inbox — **Producers** (delta 4).
- `delegation-kit/templates/agent-execution.md` and `delegation-kit/SPEC.md` — the rule and its ground (delta 5).
- `gate-sdk/SPEC.md` §The non-gate arm — the two rosters (delta 6).
- `native/src/knobs/drift_kit.rs` — the rows and the validator (delta 2).
- `native/src/emit/task_economics.rs` — the operands and the reading (deltas 1 and 3); `native/src/emit/file_consult.rs` — the shared append (delta 1).
- `native/src/emit/feature_roster.rs` — the arm's line names the limits (delta 6).
- `drift-kit/smoke/install.sh` — the cases (delta 7).
- `.workflow/release-declarations.md` — the feature bullet (delta 7).
- `.workflow/surface-ceiling.txt` — re-stamped where the template or a SPEC outgrows it (deltas 1 and 5).
- `docs/` — the generated mirrors of the five documents and the features page, regenerated by the command each freshness gate prints (all deltas).

## Retired spellings

- None — the arm, its other operand and `--emit file-consult` keep their names and their uses.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each knob, each source line and both logs.
- [ ] **Instruction surfaces: instruction only** — the template bullet says when to run what, and its ground stands in the SPEC.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Off by default** — with no limit bound, `--task-economics` prints and writes what it did before.
- [ ] **Behaviour pinned** — every case of delta 7 passes.
- [ ] **Declared** — the feature bullet lands in the building commit.
- [ ] **Entry moved** — `item-spend-limit` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls drift-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
