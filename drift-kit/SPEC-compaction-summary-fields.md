# SPEC amendment: what a compaction's summary cost, on its log line

Amends **drift-kit/SPEC.md** §The compaction census, with §Testing, for queue entry `compaction-summary-fields`, so that a consumer who asks its harness for shorter summaries can read whether they came out shorter, what the compaction waited, and how far the session ran before the next one.

**Stage decisions:**

- **The four field names and meanings are the entry's, unchanged.** An accepted ask waits on them.
- **The one compaction reader takes the two metadata fields. The census alone reads the two between compactions.** The failure census and delegation-kit's size check call the same reader over every transcript and want neither, so a walk over the summary and the assistant records would cost them a second parse of each record for nothing.
- **`prepared=no` is rare, and that is the record's shape.** Of 1158 compactions in one project's transcripts, 1112 carry `precomputed` as `true` and 46 carry no such field. None carries `false`. An absent field reads `-`, as every absent field here does, since reading absence as `no` would turn a renamed field into a measurement.
- **The two are not one fact.** Of the 1112 prepared compactions, 518 waited over five seconds and the longest waited 111.8, so the SPEC says neither field stands for the other.
- **The printout does not change.** It counts compactions, and the log is where a consumer reads one.

## What changes

### (1) Two more fields from the record {mechanical} {user-facing: lead decision, 2026-12-25, the accepted ask's field contract}

drift-kit/SPEC.md §The compaction census, **The record**, takes five fields from `compactMetadata`. The list gains (**Not yet applied**):

> - `durationMs`, the milliseconds the harness records for the compaction;
> - `precomputed`, whether the harness had prepared the summary before the compaction, read as `yes` for `true` and `no` for `false`.

The sentence after the list reads (**Not yet applied**):

> A missing or non-integer count reads `-`, and so does a `precomputed` that is absent or no boolean. A recorded `0` reads `0`.

The sentence after it says a record whose metadata is absent counts as a compaction with every field of the metadata `-`, since `summary` and `turns` are read off other records.

### (2) The two readings between compactions {design-bearing} {user-facing: lead decision, 2026-12-25, as delta 1}

The section gains, after **One reader** (**Not yet applied**):

> **Between two compactions.** The census reads two more facts from the records after a compaction and before the next one, or the transcript's end:
>
> - **The summary's length**, the characters of the message content of the first record whose `isCompactSummary` is `true`. The record is found by its flag and never by its place, since the harness writes other records between it and the boundary. The length counts the harness's own opening and closing lines with the summary. Content that is no string reads `-`, and so does a compaction no flagged record follows. A later flagged record never stands in for a first that cannot be read.
> - **The turns**, the distinct message ids of the assistant records carrying usage, read by §The stage-economics meter's usage reader. A repeated id counts once. A compaction no such record follows reads `0`.
>
> The census alone reads these. The shared reader does not return them, so a kit that only places a compaction pays for no second pass.

### (3) The log line {mechanical} {user-facing: lead decision, 2026-12-25, as delta 1}

**The log**'s grammar reads (**Not yet applied**):

> `<date> <session8> <agent8|-> <n> trigger=<word|?|-> pre=<tok|-> post=<tok|-> summary=<chars|-> wait=<ms|-> prepared=<yes|no|-> turns=<n>`

Its bullets gain (**Not yet applied**):

> - `summary` and `turns` are the readings between compactions, and `wait` and `prepared` are the record's `durationMs` and `precomputed`.
> - A line written before a field existed lacks it, which says not measured. A re-measure of that transcript writes it.
> - The last compaction of a transcript still being written gains turns, so a later re-measure raises its `turns`.

### (4) What the fields do not say {mechanical}

**What it does not measure, stated** gains (**Not yet applied**):

> - `prepared=yes` does not say the wait was short, and `wait` does not say when the summary was written. A prepared compaction can wait over a minute.
> - `prepared=-` says the record did not state it. A harness that writes the field only where it prepared the summary reads `-` for every compaction it did not, so `no` appears only where the record says so.
> - `turns` counts messages and not work: it falls when a session ends soon after a compaction. It counts a message whose usage counts nothing, which §The task-economics arm does not take for a request.
> - The length of a summary says nothing of what it lost.

The bullet on transcript content stands, and the summary is counted and never written. The closing paragraph adds that a consumer tuning its summaries reads the four fields, and that a field no consumer reads is removed.

### (5) The crate {mechanical}

- `native/src/sessions.rs`: `Compaction` gains the two metadata fields. A second function there returns, for one transcript and its compactions, the summary length and the turn count of each. It takes its assistant records from the meter's usage reader.
- `native/src/emit/compaction_census.rs`: `log_line` prints the four fields after `post=`.

### (6) Tests and declaration {mechanical}

- Crate tests over the reader: `durationMs` of `0`, absent and as a string; `precomputed` true, false, absent and as a string.
- Crate tests over the second function: a summary with records between it and its boundary; none before the next boundary; content that is an array; two flagged records, the first counted; a multi-byte summary counted in characters; a message id on several records counted once; an assistant record with no usage not counted; the last compaction counted to the end.
- `drift-kit/smoke/install.sh` asserts the full log line over `smoke/compaction-fixture/`, whose transcripts gain the two metadata fields, a summary set apart from its boundary and assistant records with usage. One compaction keeps a record with neither field. The re-measure stays byte-identical, and the stdout assertion does not change.

The unreleased declaration records the four fields. No knob is added, no line is removed, and a reader that parses the line by key or by its first seven fields is unaffected.

## Producers and consumers

- **The four fields** — producer: `--emit compaction-census`, on every line it writes. Consumer: the consumer reading its log to tune its summaries.
- **The two metadata fields in the shared reader** — producer: `sessions::compactions`. Consumer: the census. Its other callers, drawn from `git grep -n 'compactions(' native/src`, are `failure_census.rs` and `context_census.rs`, which read a compaction's line and date.
- **The log's readers** — drawn from `git grep -n 'COMPACTION_LOG\|compaction-log'`: the census's own re-measure, which keys on the second and third fields, and the consumer. No kit reader parses the line.
- **No corpus narrows.** The same compactions are counted.

## Existing sections updated

The roster was drawn from `git grep -nE 'compactions\(|COMPACTION_LOG|compaction-log|compaction-census'` over the tree. The generated docs mirror regenerates, and is listed for the retired spelling it holds.

- `drift-kit/SPEC.md` §The compaction census — the record, the readings between, the log line and the limits (deltas 1, 2, 3, 4).
- `drift-kit/SPEC.md` §Testing — the census bullet names the four fields among what the smoke asserts (delta 6).
- `drift-kit/README.md` — the census line of the command list and the census paragraph name the summary's length, the wait and the turns after it (delta 3).
- `docs/drift-kit/SPEC.md` — regenerated from its source (delta 1).
- `native/src/sessions.rs` — the two metadata fields and the second function (delta 5).
- `native/src/emit/compaction_census.rs` — the log line (delta 5).
- `drift-kit/smoke/install.sh` — the log assertion, and `smoke/compaction-fixture/` beside it (delta 6).

**Refused:** a cost share, a price for the window, a split of failures by summary size, and a limit on the length. Each is the consumer's reading of the counts.

## Retired spellings

- `The reader takes three fields from its` — the count is five (delta 1).

## Definition of Done

- [ ] **Causal completeness.** Each field has the producer and the consumer named above.
- [ ] **Instruction surfaces: instruction only.** Each merged passage states the rule and its reason, with no history of how it was reached.
- [ ] **The contract holds.** The four names, their order at the end of the line and their absent form are the entry's.
- [ ] **No transcript text is written.** The smoke's summary text appears in neither the log nor stdout.
- [ ] **Declared.** The unreleased declaration carries the four fields, in the building commit.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Removals propagated.** No text still gives the line without the four fields.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit.
- [ ] **Entry moved.** `compaction-summary-fields` is moved to Done in a stage before the drain stage.
