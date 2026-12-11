# SPEC amendment: price-class-grammar

Pairs `price-class-grammar`. The price table prices one cache-write class, and the meter reads only the usage record's write total, so a corpus mixing 5-minute and 1-hour cache writes is priced at one rate. A consumer reading column 5 as the 5-minute price understates its 1-hour writes unflagged, and this repo, whose table binds column 5 to the 1-hour price, overstates its 5-minute ones. delegation-kit's context census prints a raw total across classes no price reads. This amendment prices five classes off the dated table alone, reads the usage record's per-TTL write split, adds a weighted reading beside `cost=`, and replaces the census's total with per-class counts. It spans drift-kit and delegation-kit, so it sits at the root.

**Directions this amendment carries (operator, 2026-12-11, lead-relayed, not rulings):** never a raw token total. The dated price table is the only source of prices, the cache classes within one model included: no fraction is hard-coded and no ratio is consumer-bound. A weighted reading derives each weight per (model, date) as the class price over the input price in force, and reads `n/a` with no row in force. The TTL split is read from `usage.cache_creation.ephemeral_1h_input_tokens` and `ephemeral_5m_input_tokens`, and a figure built on an unsplit write is marked as a lower bound, `≥`.

**What the tree does today**, each bullet with the probe that settles it:

- `Prices::parse` reads columns 2 to 5 as four prices by position and column 6 as `effective_from`; a column past 6 is ignored. Probe: `grep -n "f.get(5)\|(1..5)" native/src/emit/stage_economics.rs`.
- The shared per-record reader reads `cache_creation_input_tokens` and nothing under `usage.cache_creation`. Probe: `grep -n "cache_creation\|ephemeral" native/src/emit/stage_economics.rs`, which names the one key and no `ephemeral`.
- Every assistant record in the newest 100 transcripts under this machine's sessions dir carries the split object, and its two counts sum to `cache_creation_input_tokens`. Probe: `ls -t <sessions-dir>/*/*.jsonl | head -100 | xargs grep -a -h '"type":"assistant"' | grep -a '"cache_creation_input_tokens"' | grep -a -v -c 'ephemeral_1h_input_tokens'` prints 0 of 270272, and an awk sum over 2000 split objects matched every total. Older transcripts, and other harnesses, may carry no split.
- The census's `tokens=` sums all four usage fields. Probe: `grep -n "let tokens" native/src/emit/context_census.rs`.
- The published page's model table carries separate `5m cache writes` and `1h cache writes` columns, and each of this repo's ten rows matches it on 2026-12-11, column 5 holding the 1-hour price. Probe: the `--price-coverage` page fetch, read under its `## Model pricing` section; `--price-coverage` reads `CHANGED` there against the 2026-11-28 hash, the new hash `05998f964b5cc43d754166f0334cc590d5ca6ac5`.
- The kit template's placeholder column 5 is 1.25 times its input placeholder, a 5-minute reading. Probe: `tail -2 drift-kit/templates/price-table.tsv`.

## What changes

### (1) The row grammar: five classes, the 1-hour write appended as column 7 {design-bearing} {user-facing: the entry's deliverable, the grammar appended rather than repositioned; the lead's relayed column-7 proposal, adopted}

**Not yet applied.** drift-kit/SPEC.md §The stage-economics meter, input 3, is re-phrased so the price table maps a model id to a per-token price for each of **five classes**, its row grammar stated once:

> `<model> <input> <output> <cache_read> <cache_write_5m> [<effective_from> [<cache_write_1h>]]`, tab-separated, USD per single token.
>
> Column 5 is the **5-minute** cache-write price and column 7 the **1-hour** one. The 1-hour price is appended after `effective_from` rather than inserted, because the parse is positional and moving column 6 would re-date every existing table. A row with no column 7, or an empty one, prices no 1-hour write: it is legal, and a cell that needs the price degrades to `n/a` (delta 3). A row short of four finite non-negative prices in columns 2 to 5, a column 6 that is no calendar-valid ISO day, or a non-empty column 7 that is no finite non-negative number prices nothing and is counted in the one stdout line. Columns past 7 are ignored. No price is derived from another: each class's price is the table's cell, so the kit holds no multiplier between classes.

The dating rules, the in-force rule and the two dating headers are unchanged. `price_notices`' skipped-row notice names the column-7 cell beside the four prices and the date.

`drift-kit/templates/price-table.tsv` is re-phrased to the grammar: its column header comment names `cache_write_5m` in column 5 and `cache_write_1h` in column 7, a sentence says column 5 is the 5-minute price and column 7 the 1-hour one, each a cell of the published table and never a multiple of another, and its two placeholder rows gain an empty column 6 and a column-7 placeholder.

### (2) The usage reader: the write split {design-bearing}

**Not yet applied.** §The stage-economics meter, input 2, is re-phrased: the meter sums the matched session's usage per model id into **six counts**, `input`, `output`, `cache_read`, `write_5m`, `write_1h` and `write_unsplit`, carried as one value everywhere they travel.

> `write_5m` and `write_1h` are the record's `usage.cache_creation.ephemeral_5m_input_tokens` and `ephemeral_1h_input_tokens`, each 0 where absent. `write_unsplit` is `cache_creation_input_tokens` less their sum, where that is positive, and 0 otherwise. A record with no split object therefore counts its whole write as unsplit. A record's write total, the trend log's `cw`, is the three write counts' sum.

The context reading of delegation-kit/SPEC.md §The context-size check sums the write total in place of `cache_creation_input_tokens`, so its value is unchanged. `--price-coverage`'s roster half sums all six counts per id.

### (3) The cost cell, the lower bound and the weighted reading {design-bearing} {user-facing: operator direction 2026-12-11, the table the only price source and an unsplit write's figure marked `≥`; the entry's deliverable, the weighted reading beside `cost=`}

**Not yet applied.** §The stage-economics meter's Degradation paragraph and its pricing sentence are re-phrased:

> A cell's cost is each count times its class's price in the row in force, summed in the order input, output, cache read, 5-minute write, 1-hour write, unsplit write. Appending terms in that order leaves a corpus with no 1-hour or unsplit write, priced by an unchanged column 5, costing exactly what it cost before. An unsplit write is priced at the lesser of the row's two write prices and marks the cell `cost=≥<usd>`, a lower bound. A cell whose counts are all zero prices `0.0000` at any rate. A cell degrades to `cost=n/a` where no row is in force for its model on its date, or where a class with a non-zero count has no price in that row: a 1-hour write against a row with no column 7, or an unsplit write against a row lacking either write price. `n/a` wins over `≥`. The incomplete-pricing caveat counts every `n/a` cell and, on its own line, every `≥` cell.
>
> **The weighted reading.** Beside `cost=` the stdout row prints `wt=<n|≥n|n/a>`, the cell's tokens in input-token equivalents: each class's count times its **weight**, the class's price over the input price in the same row in force, summed and rounded to a whole token. The unsplit write's weight is the lesser write price's. The weights are derived per (model, date) from the table each run, so a re-priced class moves its weight with no kit change, and no weight is stored. It reads `n/a` wherever `cost` does, and wherever the row's input price is zero. It is `≥` wherever `cost` is.

The stdout row of §The stage-economics meter and of §The task-economics arm gains the split and the weighted reading: `in=<n> out=<n> cr=<n> cw=<n> (5m=<n> 1h=<n> unsplit=<n>) cost=<c> wt=<w>`.

### (4) The logs keep their grammar; `cost` admits `≥` {design-bearing} {user-facing: operator direction 2026-12-11, an unsplit write's figure marked `≥`}

**Not yet applied.** The trend log's grammar, and the task-economics log's, are re-phrased to `... cw=<tok> cost=<usd|≥usd|n/a>`. `cw` is the write total of delta 2, so its value is unchanged. The split and `wt` stay on stdout, under the field rule: no log reader takes either, and a later reader that does adds its field in its own amendment. `parse_row` admits the `≥` prefix, so the statistics view's row parse keeps a lower-bound line.

§The statistics view's spend figure is re-phrased: a row whose `cost` is `n/a` adds nothing, a row marked `≥` adds its bound, and either marks its iteration's bar incomplete. The model ranking sums a `≥` cost's bound. `kpi-stage-economics-lag` reads the iteration field alone and is unchanged.

`drift-kit/templates/economics.md`'s stage-economics step gains one instruction: a `cost` marked `≥` is a lower bound, reported as one.

### (5) `--price-coverage` prices per class {design-bearing} {user-facing: the entry's deliverable, five classes priced off the table}

**Not yet applied.** §The price-coverage arm's roster half is re-phrased: an id counts when any of its six summed counts is non-zero, and it is **priced** when `DRIFT_KIT_PRICE_TABLE` holds a row in force today pricing every class its window usage carries. The `unpriced:` line lists an id whose row in force lacks a class price as `<id> (no <class> price)`, the class named `1h-write` or `5m-write`, beside the ids with no row in force. The row half's `unpriced row(s):` line names a row the grammar of delta 1 prices nothing for, so a malformed column 7 is reported there; a six-column row is not malformed.

### (6) The census reads per class {mechanical} {user-facing: the entry's deliverable, the census's `tokens=` replaced by the per-class reading}

**Not yet applied.** delegation-kit/SPEC.md §The context census's line becomes:

`<session8> <agent8> <agent-type> peak=<n> in=<n> out=<n> cr=<n> cw=<n> wall=<seconds> past=<yes|no> after=<n> compacted=<n> <ok|no-handoff>`

and its field bullet is re-phrased: `peak` is the largest context, and `in`, `out`, `cr` and `cw` are the per-class sums over the deduplicated records, the trend log's four fields with `cw` the write total (drift-kit/SPEC.md §The stage-economics meter). No field sums across classes. The census reads no price table, so it carries no weighted reading. `delegation-kit/README.md`'s census line names per-class tokens.

### (7) This repo's table migrates {mechanical}

**Not yet applied.** `scripts/price-table.tsv` moves each row's 1-hour price from column 5 to column 7, writes the 5-minute price into column 5 and leaves column 6 empty. Its column header comment becomes `# model	input	output	cache_read	cache_write_5m	effective_from	cache_write_1h`. The block stating that column 5 encodes the 1-hour price is deleted, and the header block is re-verified against the page: `priced-as-of:` and `# price-page-hash:` take the re-verification's date and hash. The rows, verified against the page section hashing to `05998f964b5cc43d754166f0334cc590d5ca6ac5` on 2026-12-11, in USD per token, columns 2 to 5 then 7:

| model | input | output | cache_read | 5m write | 1h write |
| --- | --- | --- | --- | --- | --- |
| claude-fable-5-2 | 0.000008 | 0.00004 | 0.0000002 | 0.00001 | 0.000016 |
| claude-fable-5-1 | 0.00001 | 0.00005 | 0.00000025 | 0.0000125 | 0.00002 |
| claude-fable-5 | 0.00001 | 0.00005 | 0.000001 | 0.0000125 | 0.00002 |
| claude-opus-5-5 | 0.000004 | 0.00002 | 0.0000002 | 0.000005 | 0.000008 |
| claude-opus-5 | 0.000005 | 0.000025 | 0.0000005 | 0.00000625 | 0.00001 |
| claude-opus-4-8 | 0.000005 | 0.000025 | 0.0000005 | 0.00000625 | 0.00001 |
| claude-sonnet-5-5 | 0.000002 | 0.00001 | 0.0000001 | 0.0000025 | 0.000004 |
| claude-sonnet-5 | 0.000002 | 0.00001 | 0.0000002 | 0.0000025 | 0.000004 |
| claude-haiku-5-5 | 0.0000001 | 0.0000005 | 0.00000001 | 0.000000125 | 0.0000002 |
| claude-haiku-4-5-20251001 | 0.000001 | 0.000005 | 0.0000001 | 0.00000125 | 0.000002 |

Build re-runs `--price-coverage` at landing and re-reads the section if its hash has moved since. The migration is this delta's hand transcription in every case, because it re-columns rows in place and `price-retrieval`'s arm only appends dated rows and edits none. Where `price-retrieval` lands in the same batch, its parser is checked against this table: the first `--price-refresh` run over the migrated table reads every rostered row unchanged, and a row it would append is a parser or transcription defect found before landing.

### (8) Tests and the release declaration {mechanical}

**Not yet applied.** drift-kit/SPEC.md §Testing's stage-economics bullet gains: a transcript whose records carry the split prices each TTL at its column; a record with no split object prices at the lesser write price and logs `cost=≥`; a 1-hour write against a six-column row reads `n/a` with the caveat; and `wt` is asserted against a hand-computed sum. The `--price-coverage` bullet gains a six-column row reading `<id> (no 1h-write price)` for an id with 1-hour writes, and a malformed column 7 in the row half. The smoke's price-table fixtures move to the seven-column grammar where a case does not test the six-column one. `parse_row` and `Prices::parse` gain crate cases for `≥` and column 7. `delegation-kit/gate-tests/context-census.test.sh` pins the per-class line.

`.workflow/release-declarations.md` gains behavior bullets: column 5 is the 5-minute write price and column 7 the 1-hour one, so a table holding a 1-hour price in column 5 moves it to column 7, probe `grep -v '^#' <table> | awk -F'\t' 'NF<7'` listing every row with no 1-hour price, and a non-empty seventh cell that is no price now prices its row nothing, probe `grep -v '^#' <table> | awk -F'\t' 'NF>=7 && $7!=""'`; a cost built on an unsplit write reads `≥`; the stage and task rows gain `wt=`; and the census's `tokens=` becomes `in= out= cr= cw=`.

## Producers and consumers

- **Column 7, the 1-hour write price** (new optional column). Producer: the consumer's table, hand-written or appended by the retrieval arm. Consumers: `Prices::parse`, then the cost cell, the weighted reading and `--price-coverage`'s per-class verdict.
- **The write split** (new counts `write_5m`, `write_1h`, `write_unsplit`). Producer: the shared per-record reader, over every harness record carrying usage. Consumers: the cost cell, the weighted reading, the stdout row's split, `--price-coverage`'s per-class verdict, and the write total that `cw`, the census and the context reading take.
- **`≥` on `cost`** (new value form in an existing log field). Producer: the cost cell. Consumers: `parse_row`, then the statistics view's spend figures and model ranking; the `/economics` narrative; the operator. `kpi-stage-economics-lag` never reads the field.
- **`wt=`** (new stdout field). Producer: the cost cell's sibling. Consumers: the `/economics` narrative reading stdout and the operator. It is no log field, under the field rule.
- **The census's `in=`, `out=`, `cr=`, `cw=`** (new fields replacing `tokens=`). Producer: the census over the shared reader. Consumer: the operator or a consumer's rule reading the census, no kit reader.
- **Point 4 (field readers).** Every reader of the shared record's write count is rostered from `grep -rn "cache_write\|Tokens {" native/src --include=*.rs`: `stage_economics.rs`, `task_economics.rs`, `price_coverage.rs`, `hook/context_size.rs`, `context_census.rs` and `statistics.rs`, whose log-row reader sums the four fields for its non-zero test and takes `cw` as the write total unchanged. The grep's other hits, `guard/bash.rs`' unrelated `Tokens` trait and `runner.rs`, are no readers of the shared record. `foreign_run.rs`' `tokens_cache_write` is an adapter-reported field of delegation-kit's foreign-run line, read off no transcript, and is unchanged.
- **Point 5 (narrowing).** A six-column row stays legal. A cell that priced before now reads `n/a` only where its usage carries a 1-hour or unsplit write and its row has no column 7, which is the honest reading under the direction, and `--price-coverage` names the id before a meter run does. A consumer whose column 5 held a 1-hour price reads its 1-hour writes as `n/a` until it adds column 7, and its 5-minute writes at the 1-hour price until it moves that cell; the release declaration's probe lists such rows. A row of a consumer's that already carries a non-numeric seventh cell, a note column among them, was ignored before and now prices nothing, counted in the one stdout line and named by `--price-coverage`'s row half; the declaration's second probe, `grep -v '^#' <table> | awk -F'\t' 'NF>=7 && $7!=""'`, lists a seventh cell to check.
- **Point 6 (every member).** This repo's ten rows each take the value delta 7's table names. The two template placeholder rows each take an empty column 6 and a column-7 placeholder.

## Existing sections updated

The roster is `git grep -ln "cache_creation\|cache_write\|tokens=\|four token\|four price\|four numeric\|four summed\|four counts" -- ':!*/SPEC-*.md' ':!SPEC-*.md' ':!.workflow' ':!native/src/emit/foreign_run.rs'`, with `TASK-QUEUE.md` and the dated posts dropped as history, and the generated mirrors below it. Reviewed and unchanged, the roster's remaining hits: `delegation-kit/gate-tests/context-size-advisory.test.sh`' fixture records, which carry the harness's own `cache_creation_input_tokens` key; `delegation-kit/templates/delegation-config.knobs`, `native/src/runner.rs` and `docs/contracts/foreign-run/`, which name the foreign-run line's adapter-reported `tokens_cache_write`; and `gate-sdk/smoke/install.sh`, whose "four counts" are a trailer's.

- `drift-kit/SPEC.md`: §The stage-economics meter's input 2, input 3, Degradation, trend log grammar and field-reader list (deltas 1, 2, 3 and 4); §The task-economics arm's log grammar (delta 4); §The statistics view's spend figure (delta 4); §The price-coverage arm's roster and row halves (delta 5); §Testing (delta 8).
- `drift-kit/templates/price-table.tsv`: the grammar comment and placeholder rows (delta 1).
- `drift-kit/templates/economics.md`: the `≥` instruction (delta 4).
- `drift-kit/smoke/install.sh`: the seven-column fixtures and the new cases (delta 8).
- `native/src/emit/stage_economics.rs`: the six counts, the reader, `Prices::parse`, the cost cell, `wt`, the stdout row, `parse_row` and `price_notices` (deltas 1, 2, 3 and 4).
- `native/src/emit/task_economics.rs`: the stdout row (delta 3).
- `native/src/emit/statistics.rs`: the `≥` cost in the spend sums and the ranking (delta 4).
- `native/src/emit/price_coverage.rs`: the six-count sum, the per-class verdict and the row-half notice (deltas 2 and 5).
- `native/src/hook/context_size.rs`: the context reading's write total (delta 2).
- `native/src/emit/context_census.rs`: the per-class line (delta 6).
- `delegation-kit/SPEC.md`: §The context census's line and field bullet (delta 6).
- `delegation-kit/gate-tests/context-census.test.sh`: the pinned lines (delta 8).
- `delegation-kit/README.md`: the census line (delta 6).
- `scripts/price-table.tsv`: the migration (delta 7).
- `.workflow/release-declarations.md`: the behavior bullets (delta 8).
- `docs/drift-kit/SPEC.md`: the generated mirror, regenerated by `--emit docs-mirror --write` (all deltas).
- `docs/delegation-kit/SPEC.md`: the generated mirror, as above (all deltas).
- `docs/delegation-kit/README.md`: the generated mirror, as above (all deltas).
- `TASK-QUEUE.md`: the entry's problem statement quotes `tokens=` and leaves with the entry's Done move (delta 6).

## Retired spellings

- `tokens=` — the census's raw total, replaced by the per-class fields (delta 6).
<!-- retired-spelling-exempt: a substring of the harness's own cache_creation_input_tokens and cache_creation usage keys, which stay; every column-header site is rostered above -->
- `cache_creation` — the price table's column-5 header name, now `cache_write_5m` (delta 1).

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for column 7, the write split, `≥`, `wt=` and the census fields.
- [ ] **Instruction surfaces: instruction only**: the `/economics` template gains one instruction and no grounds.
- [ ] **Merged with no information lost**: the grammar, the split and the weighted reading are stated once, in §The stage-economics meter, and the other sections cite it.
- [ ] **Amendment deleted**: this file is removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated**: `check-amendment-retired-spelling` runs both declarations clean.
- [ ] **Entry moved**: `price-class-grammar` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the drift-kit smoke, the delegation-kit gate tests, the crate tests and the battery.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
