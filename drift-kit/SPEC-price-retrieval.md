# SPEC amendment: price-retrieval

Pairs `price-retrieval`. drift-kit detects a stale price table but does not refresh it. `--price-coverage` names unpriced ids, malformed rows and a moved page, `kpi-price-table-age` ages the table, and then a session transcribes the rows by hand. This amendment adds an arm that runs the consumer's own parser over the fetched page, validates the parser's candidate rows against the table's row grammar, and appends the rows that change a price, each with its `effective_from`. The kit holds no provider format: the page fetch and the parse are consumer commands. It writes rows in the grammar `SPEC-price-class-grammar.md` settles, so that amendment lands first.

**Operator direction, 2026-12-11 (lead-relayed, not a ruling):** ship retrieval; the consumer's parser makes the rows, and the kit validates and appends them.

**What the tree does today**, each bullet with the probe that settles it:

- The page half's `CHANGED` line tells the session to re-verify and record the hash by hand, and the arm never writes the table. Probe: drift-kit/SPEC.md §The price-coverage arm, *The page half*.
- A command knob is spawned with no shell, and `DRIFT_KIT_PRICE_PAGE_CMD` runs under the wall-clock bound `DRIFT_KIT_PRICE_PAGE_TIMEOUT`; `DRIFT_KIT_TASK_KEY_CMD` states no bound. Probe: drift-kit/SPEC.md §Layout and configuration and §The price-coverage arm, *The page half*.
- The meter's row reader is `Prices::parse`, and the dating rule picks the latest `effective_from` on or before a session's date. So an appended dated row re-prices only the sessions on or after its date. Probe: drift-kit/SPEC.md §The stage-economics meter, input 3.
- This repo's table reads `CHANGED` on 2026-12-11, and its ten rows still match the page (`SPEC-price-class-grammar.md`, *What the tree does today*).

## What changes

### (1) `--price-refresh` {design-bearing} {user-facing: the entry's deliverable and the operator direction, the consumer's parser making the rows and the kit validating and appending them}

**Not yet applied.** drift-kit/SPEC.md gains a section, *The price-retrieval arm*, after §The price-coverage arm:

> `--price-refresh [--write]` refreshes `DRIFT_KIT_PRICE_TABLE` from the pricing page. It fetches the page with `DRIFT_KIT_PRICE_PAGE_CMD` under `DRIFT_KIT_PRICE_PAGE_TIMEOUT`, as the page half does. It then spawns `DRIFT_KIT_PRICE_PARSE_CMD`, a command knob with no shell and no operand, with the whole page on its stdin, under the same bound. The parser's stdout is **candidate rows** in the table's row grammar, one per line (§The stage-economics meter, input 3). The kit reads no page format: which models a page lists, in what units and under which names, is the parser's.
>
> **Validation.** Each candidate line is read by the meter's own row reader, so the arm and the meter cannot disagree on what a row is. A blank line or a `#` line is skipped. The run writes nothing, prints each refused line with its line number, and exits 1 when any of these holds:
>
> - a line the reader prices nothing for;
> - two lines for one model id;
> - a line whose `effective_from` falls before the latest dated row the table already holds for its id, since such a row would re-price sessions the table has already priced.
>
> The refusal is whole-run, so a half-parsed page never lands as a partial refresh.
>
> **Selection.** A candidate is taken where its id is **rostered**, that is, the table holds a row for it, or `--price-coverage`'s roster half reads it unpriced in the current window. The roster of models a consumer prices stays the consumer's, and a page listing every model the provider sells adds none the consumer never ran. Every other candidate is counted on one line, `skipped: <n> id(s) not in the table or the window`.
>
> **The append.** A rostered candidate whose prices equal the row in force today for its id, every class cell included, is unchanged. Any other rostered candidate is appended at the table's end. Its `effective_from` is its own where the parser dated it, and otherwise today. No existing row is edited or removed, so sessions before the date keep their price. The arm prints one line per appended row, `+ <row>`, then `price-refresh: <a> appended, <u> unchanged, <s> skipped`.
>
> **The headers.** Under `--write` a run that refused nothing appends the rows. It also sets the `priced-as-of:` header to today and the `# price-page-hash:` header to the section hash the page half computes, each rewritten in place or inserted after the leading comment block where absent. The arm has then re-verified every rostered row against the page, which is what both headers record. `prices-valid-through:` is the consumer's and is never written. Without `--write` the run prints what it would append and writes nothing.
>
> **Exits.** 0 when the run refused nothing, whether or not it wrote. 1 when a candidate was refused. 2 on an operand or a knob outside its shape, and on an empty `DRIFT_KIT_PRICE_PARSE_CMD` or `DRIFT_KIT_PRICE_PAGE_CMD`, the message naming the knob. 3 when the fetch or the parser fails or outlives its bound, when the hash cannot be computed, or when the table cannot be read or written. A run that exits 3 writes nothing. The write is one temporary-file rename, so an interrupted run leaves the table as it was. It is an `Arm::Run`, as `--price-coverage` is, since it spawns a consumer's fetch.
>
> **Why the consumer parses.** A provider's page format is provider content, which gate-sdk/SPEC.md §The provenance seam keeps out of a kit, and it changes on the provider's schedule. The kit's half is the half that is the same for every consumer: the grammar check, the roster selection, the dating and the atomic append.
>
> **Honest limit.** The arm is exactly as right as the parser. A parser that reads the wrong column passes validation with a wrong price. The `+ <row>` lines are the review surface, which is why `--write` is a separate step.

### (2) The verdicts name the arm {design-bearing} {user-facing: the entry's deliverable, a `CHANGED` or unpriced verdict naming the arm as its remedy}

**Not yet applied.** §The price-coverage arm's remedy clauses are re-phrased. Where `DRIFT_KIT_PRICE_PARSE_CMD` is non-empty, the `CHANGED` and `n/a (no price-page-hash: header)` lines end `— run --price-refresh`, and the `unpriced:` line, the per-class form `SPEC-price-class-grammar.md` adds included, ends the same way. Where it is empty, each line keeps today's hand-transcription remedy. The arm's named callers gain the session that runs the refresh.

### (3) The knob, this repo's parser and the refresh {mechanical}

**Not yet applied.**

- **The knob.** §Layout and configuration gains `DRIFT_KIT_PRICE_PARSE_CMD`, a command knob like `DRIFT_KIT_PRICE_PAGE_CMD`, default empty, which leaves the arm off. `templates/drift-config.knobs` gains its commented line. `DRIFT_KIT_PRICE_PAGE_TIMEOUT`'s entry is re-phrased to bound the parser as well as the fetch, and §The price-coverage arm's page half, which says the arm never writes the hash, says that of `--price-coverage` and names this arm as the one that does.
- **This repo's parser.** This repo binds the knob in `scripts/drift-config.knobs` to `scripts/price-parse.sh`. The script reads the page's model-pricing table and prints one row per model the page prices. It maps each model's display name to its id, converts USD per million tokens to USD per token, and writes the 5-minute write price in column 5, an empty column 6 and the 1-hour price in column 7. The name-to-id mapping and the column positions are this repo's config.
- **The refresh.** The table is then refreshed through `--price-refresh --write`. The arm only appends, so it cannot re-column the table's existing rows, and `SPEC-price-class-grammar.md` delta 7's in-place hand migration stays. Where the two land in one batch, the first refresh over the migrated table is the parser's check: every rostered row reads unchanged.

### (4) Tests and the release declaration {mechanical}

**Not yet applied.** drift-kit/SPEC.md §Testing gains a `--price-refresh` bullet. A throwaway knob file sets a `bash -c` page command printing a fixture page and a `bash -c` parser printing fixture rows. The bullet's cases:

- a changed price for a rostered id appends a row dated today;
- a parser-dated row keeps its date;
- an equal row reads unchanged;
- an id neither in the table nor in the window reads skipped;
- **refusals that write nothing and exit 1:**
  - a malformed row;
  - a duplicate id;
  - a date before the id's latest dated row;
- a dry run writes nothing, and `--write` sets both headers;
- a parser exiting non-zero, or sleeping past the bound, exits 3 with the table unchanged;
- an empty parse knob exits 2.

`--price-coverage`'s bullet gains the remedy clause under both knob states.

`.workflow/release-declarations.md` gains a behavior bullet. A new arm, `--price-refresh`, appends parser-made rows to the price table, off until `DRIFT_KIT_PRICE_PARSE_CMD` is set. Where the knob is set, the coverage verdicts name the arm.

## Producers and consumers

- **Candidate rows** (new stream). Producer: the consumer's parser. Consumer: the arm's validation, through the meter's row reader.
- **Appended rows and the two headers** (existing table, new writer). Producer: the arm under `--write`. Consumers: the meter, `--price-coverage`, `kpi-price-table-age` and the task-economics arm, all unchanged readers of the table.
- **`DRIFT_KIT_PRICE_PARSE_CMD`** (new knob). Producer: the consumer's knob file. Consumers: the arm, and `--price-coverage`'s remedy clause.
- **Point 4 (field readers).** Every reader of the table reads it through `Prices::parse` and the dating headers: `grep -rn "Prices::parse\|priced-as-of" native/src --include=*.rs`. An appended dated row is read by the dating rule each of them already applies.
- **Point 5 (narrowing).** None. The arm is off until its knob is set, and an appended row changes only the prices of sessions on or after its date.

## Existing sections updated

- `drift-kit/SPEC.md`: the new section (delta 1), §The price-coverage arm's remedy clauses and named callers (delta 2), §Layout and configuration (delta 3), §Testing (delta 4).
- `drift-kit/templates/drift-config.knobs`: the knob's line (delta 3).
- `drift-kit/smoke/install.sh`: the cases (delta 4).
- `native/src/emit/price_refresh.rs`, `native/src/emit/price_coverage.rs` and `native/src/emit/mod.rs`: the arm, the remedy clause and the registration (deltas 1 and 2).
- `scripts/drift-config.knobs`, `scripts/price-parse.sh` and `scripts/price-table.tsv`: this repo's binding and refresh (delta 3).
- `.workflow/release-declarations.md`: the behavior bullet (delta 4).
- `docs/drift-kit/SPEC.md`: the generated mirror, regenerated by `--emit docs-mirror --write` (all deltas).

## Retired spellings

- None — every delta adds an arm, a knob or a clause and renames nothing.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the candidate stream, the append and the knob.
- [ ] **Instruction surfaces: instruction only**: no instruction surface is touched beyond the knob template's line.
- [ ] **Merged with no information lost**: the arm is stated once, and §The price-coverage arm cites it.
- [ ] **Amendment deleted**: this file is removed on merge (`ls drift-kit/SPEC-*.md`).
- [ ] **Removals propagated**: `check-amendment-retired-spelling` runs clean.
- [ ] **Entry moved**: `price-retrieval` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the drift-kit smoke, the crate tests and the battery. This repo's refresh is read off one `--price-refresh` run and a following `--price-coverage` reading `unchanged`.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
