# SPEC amendment: content written to the cache again, apart from new content

Amends **drift-kit/SPEC.md** §The task-economics arm, with §Testing, for queue entry `task-log-cache-rewrites`, so that a reader of a task's cache write can tell new content from content written again after the cache lost it.

**Stage decisions:**

- **The two field names, their place and their meanings are the entry's, unchanged.** An accepted ask waits on them.
- **A message whose usage counts nothing is no request.** The harness writes some assistant messages itself, with every token count at zero. Taken as the previous request, such a message reads as a cache that held nothing and hides the rewrite after it. One project's transcripts hold five, and four hide such a pair.
- **No threshold.** Over the same transcripts, 109142 of 109404 requests that are neither first nor after a compaction read exactly what the previous request read and wrote, and 255 read less. Two of those shortfalls are under 20000 tokens, so nothing needs filtering out.
- **A message id held by two transcripts of one key does not arise today.** Every shared id found was a session the harness had copied whole into a second session id, its agents' transcripts byte for byte the same. The key source's agent id resolves to one of the two copies, and a copy's children climb to their own copy, so one key never folds both. The fields sum per transcript, as `cw=` does, so they stay parts of it whatever a harness does later.
- **The price and the stage log stay as they are.** The two counts are inside `cw=`, which the price table already prices.

## What changes

### (1) The two counts {design-bearing} {user-facing: lead decision, 2026-12-25, the accepted ask's field contract}

drift-kit/SPEC.md §The task-economics arm gains, after **The date** (**Not yet applied**):

> - **What was written again.** Two counts split the row's cache write, each summed per transcript over its requests in order, and billed to the model of the request that wrote. A request is one message id at its first record's place with its last record's usage. A message whose usage counts nothing is no request.
>   - **`cwre`, content the cache had held and lost.** For each request that is not its transcript's first and has no compaction since the one before it, the part of its write the cache would have served: the lesser of its write and what the request before it read and wrote less what this one read, never below zero.
>   - **`cwcp`, the write after a compaction.** The whole write of the first request after a compaction (§The compaction census). It stands apart because it mixes a new summary with content sent before, and no record says how much is which.
>
>   What `cw=` holds beyond the two is content written for the first time as far as the transcript shows. It is not printed, being derivable. Both counts lie inside `cw=` and are priced there, so neither moves the cost.

### (2) Where they print {mechanical} {user-facing: lead decision, 2026-12-25, as delta 1}

**The log**'s grammar reads (**Not yet applied**):

> `<date> <key> <model> in=<tok> out=<tok> cr=<tok> cw=<tok> cwre=<tok|n/a> cwcp=<tok|n/a> cost=<usd|≥usd|n/a>`

The bullet gains (**Not yet applied**):

> The two counts sit before `cost=`, which stays the last field, where §The item limits reads it. The stdout row carries them in the same place, after the split of `cw=`. A fed row reads `n/a` in both, since its source gives totals and no order of requests. A line written before the fields existed lacks them, which says not measured, and a re-measure of its key writes them.

The phrase "its cost cell and stdout row the stage-economics meter's" gains "with the two counts added". The stage-economics meter's own row and log carry neither.

### (3) What they do not say {mechanical}

The section gains, before **Degradation** (**Not yet applied**):

> **Honest limits of the two counts.** A transcript's first write may repeat a prefix another transcript had cached, and counts as new. The counts give an amount and never a cause: an expired cache, a changed prefix and a change of model read alike. A compaction the harness did not record lands in `cwre`. Where a harness reports its own cache misses per agent, that report replaces both.

### (4) The crate {mechanical}

- One ordered walk over a transcript's requests, shared by `native/src/emit/cache_ttl.rs`, which holds it today, and the task join. It carries each request's line, so a request is placed against `sessions::compactions`. `--cache-ttl` prints what it prints today, its zero-usage requests still counted.
- `native/src/emit/task_economics.rs`: `fold` keeps the two counts per model beside the tokens, and `TaskLog::put` writes them, a fed row as `n/a`. `se::fields_text` is shared with the stage meter's row, whose text must not change.

### (5) Tests and declaration {mechanical}

- Crate tests over the two counts, on synthetic transcripts: a request reading all of the previous one adds nothing. A partial read adds the shortfall. A shortfall above the write adds the write. A read above the previous total adds nothing. A first request adds nothing to either. The first request after a compaction adds its whole write to `cwcp` and nothing to `cwre`, and the one after that is measured against it. Two compactions with no request between them count one write. A compaction as the first record counts the first request's write in `cwcp`. A zero-usage message between two requests changes nothing. A repeated id takes its last usage. A change of model bills the later model.
- `drift-kit/smoke/install.sh`: the measured rows gain the two fields, `task-1` with a non-zero `cwre`, and one agent's transcript gains a compaction, so a row carries a non-zero `cwcp`. The fed rows read `n/a` in both. The cost cells, the item-limits cases and the untouched stage log keep their assertions.
- One item-limits case reads a log holding a line without the fields and a line with them, and sums both.

The unreleased declaration records the two fields and says that a reader taking `cost=` by its position from the left must take it by key or as the last field.

## Producers and consumers

- **`cwre=`, `cwcp=`** — producer: `--task-economics`, on every row it writes and prints. Consumer: the consumer reading per-task spend.
- **The log's readers** — drawn from `git grep -n 'TASK_ECONOMICS_LOG\|task-economics-log'`: the arm's dedup, which matches a line by its key and model up to `in=`, and §The item limits, which takes the last field. Neither reads the new fields or moves for them.
- **The shared walk** — producer: the module that holds it. Consumers: `--cache-ttl` and the task join.
- **No corpus narrows.** The same transcripts and rows are read.

## Existing sections updated

The roster was drawn from `git grep -nE 'TASK_ECONOMICS_LOG|task-economics'` and `git grep -n 'stdout_fields\|fields_text\|usage_dated' native/src`. The generated docs mirror regenerates, and is listed for the retired spelling it holds.

- `drift-kit/SPEC.md` §The task-economics arm — the counts, the log line and the limits (deltas 1, 2, 3).
- `drift-kit/SPEC.md` §Testing — the arm's bullet and its fed cases name the two fields (delta 5).
- `drift-kit/README.md` — the task join's paragraph says a row splits its cache write into new and rewritten content (delta 2).
- `docs/drift-kit/SPEC.md` — regenerated from its source (delta 2).
- `native/src/emit/task_economics.rs` — the fold, the log line and the stdout row (delta 4).
- `native/src/emit/cache_ttl.rs` — the ordered walk it shares (delta 4).
- `native/src/emit/stage_economics.rs` — the row text both meters print, if the walk or the added fields land there (delta 4).
- `native/src/emit/item_limits.rs` — the case over both line forms (delta 5).
- `drift-kit/smoke/install.sh` — the rows and the fixtures (delta 5).

**Refused:** a field for the remaining write, which a reader derives. A knob for a threshold, since the shortfalls need none. A `cwre=` given by the usage source, whose store holds totals.

## Retired spellings

- `<date> <key> <model> in=<tok> out=<tok> cr=<tok> cw=<tok> cost=<usd|≥usd|n/a>` — the task log's line without the two counts (delta 2).

## Definition of Done

- [ ] **Causal completeness.** Each field has the producer and the consumer named above.
- [ ] **Instruction surfaces: instruction only.** Each merged passage states the rule and its reason, with no history of how it was reached.
- [ ] **The contract holds.** The two names, their place between `cw=` and `cost=` and the fed row's `n/a` are the entry's.
- [ ] **Nothing else moves.** Cost cells, the stage log, the stage meter's stdout row and `--cache-ttl`'s output are unchanged over the smoke's fixtures.
- [ ] **Declared.** The unreleased declaration carries the two fields and the note on position, in the building commit.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Removals propagated.** No text still gives the task log's line without the two counts.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit.
- [ ] **Entry moved.** `task-log-cache-rewrites` is moved to Done in a stage before the drain stage.
