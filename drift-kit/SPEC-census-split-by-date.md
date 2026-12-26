# SPEC amendment: the compaction log, read by period

Amends **drift-kit/SPEC.md** §The compaction census for queue entry `census-split-by-date`, so that a consumer who changed what its summaries keep can compare the log before and after that day without a script of its own.

**Stage decisions:**

- **A flag on the census, and no knob.** The dates are the caller's question and change with each asking. Without the flag the census reads, writes and prints what it does today.
- **It reads the log and nothing else.** It resolves no transcript, so it runs from a delegated session and over history whose transcripts are gone.
- **The opening period is printed.** The rows before the first date are half of the comparison the flag exists for.

## What changes

### (1) The split {design-bearing} {user-facing: lead decision, 2026-12-26, the log split by date, read only}

§The compaction census gains, after **The printout.** (**Not yet applied**):

> **`--emit compaction-census --split <date>[,<date>...]`** reads the log and prints each period's medians, to compare the days before a change with the days after it. It reads no transcript and writes nothing. The dates cut the log into periods, the first open at its start and the last at its end, and a date belongs to the period it opens. Each period prints two lines, a session's own compactions and then its dispatched agents', a period holding none included:
>
> `period=<start|->..<end|-> kind=<session|agent> compactions=<n> measured=<m> summary=<chars|-> post-measured=<p> post=<tok|-> wait-measured=<w> wait=<ms|->`
>
> - `<end>` is the first day outside the period.
> - `summary`, `post` and `wait` are medians over the rows that hold that field as a whole number, the lower of the two middle values at an even count and `-` where none does. The count ahead of each is the number of rows it rests on, since a line written before a field existed lacks it.
> - A closing line gives `compaction-census: <n> row(s), <u> undated`. A row whose first field is no calendar day is undated: it counts in `<n>` and `<u>` and in no period.
> - An absent or empty log prints a notice that names the log and `--emit compaction-census --all`, which fills it.
>
> The dates are calendar days in rising order. A word that is no such day, a date repeated or out of order, and any other operand beside the flag are usage errors.

The section's **Exit** paragraph gains (**Not yet applied**): "With `--split` it exits 0 on every report and on the notice, 2 on a usage error and 3 on a log it cannot read."

The list **What it does not measure, stated** gains (**Not yet applied**):

> - A split shows that a figure moved and never why. A shorter median after a change is no proof that the change shortened it.
> - A session whose transcript was copied under a second id is logged twice, and a split counts it twice.

Its closing paragraph reads, in place of "No kit KPI reads it: a consumer reading compaction timing is its reader, and one tuning its summaries reads `summary`, `wait`, `prepared` and `turns`." (**Not yet applied**): "No kit KPI reads it. `--split` is the kit's one reader, of the date, the kind, `summary`, `post` and `wait`. A consumer reading compaction timing reads the rest, and one tuning its summaries reads `prepared` and `turns` as well."

### (2) The crate {mechanical}

- `native/src/emit/compaction_census.rs`: `emit` takes the flag ahead of the operand grammar it shares with the failure census, which gains nothing. The split is one function from the log's text and the dates to the printout. The calendar test and the lower median are the crate's own, as `--since` and `--boundary` use them.
- `USAGE` gains the form.
- `native/src/emit/feature_roster.rs`: the arm's line says that the log can be split by date.

### (3) Tests and declaration {mechanical}

- Crate tests: no row on a boundary is counted twice; a row on the first date falls in the second period; an older line counts in `compactions` and in none of the three measured counts it lacks; an even count takes the lower middle value; both kinds print where one is empty; an undated row; a torn line; two dates make three periods; each refused operand (`2026-02-30`, a repeat, a falling pair, an empty member, a `session8` beside the flag, the flag alone, the flag twice).
- `drift-kit/smoke/install.sh`, beside the census's cases: a split of the log those cases wrote, compared whole; the log byte-identical after it; the notice on an absent log; exit 3 on a log that is a directory.
- `.workflow/release-declarations.md` records the flag, and that nothing moves without it.

## Producers and consumers

- **The log's lines** — producer: the census, unchanged. Consumer: the split, which is new. The log's other readers, drawn from `git grep -ln 'COMPACTION_LOG\|compaction-log' native/src drift-kit`, are the census's own rewrite and the smoke.
- **The printout** — producer: the split. Consumer: the person or session weighing a change to what a compaction keeps.
- **Red condition.** None: it is a reading. Its fault exits are a bad operand and a log it cannot read.
- **No corpus narrows.** Nothing existing reads less.

## Existing sections updated

The roster was drawn from `git grep -ln 'compaction-census'` over the tree, posts aside.

- `drift-kit/SPEC.md` §The compaction census — the flag, its exits, its limits and the log's reader (delta 1).
- `drift-kit/README.md` — the arm's usage line and its paragraph (delta 1).
- `native/src/emit/compaction_census.rs` — the split, with its tests (deltas 2 and 3).
- `native/src/emit/feature_roster.rs` — the arm's line (delta 2).
- `drift-kit/smoke/install.sh` — the cases (delta 3).
- `.workflow/release-declarations.md` — the declaration (delta 3).
- `docs/drift-kit/SPEC.md` — regenerated from its source, as every generated page and roster is (all deltas).

**Refused:** a drift-report row, since a report has no date of its own to split at; a table by day, which a list of dates already spells; and a test of significance, which so few rows would not carry.

## Retired spellings

- None — the flag is new, and every present spelling stands.

## Definition of Done

- [ ] **Causal completeness.** The split has the producer and the consumer named above.
- [ ] **Instruction surfaces: instruction only.** The merged text says what the flag prints and what that does not show.
- [ ] **Nothing moves without the flag.** The census's present smoke cases pass unedited.
- [ ] **Declared.** The declaration lands in the building commit.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Behaviour pinned.** The crate tests and the smoke cases hold.
- [ ] **Removals propagated.** None owed.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit: `ls drift-kit/SPEC-*.md` lists it no longer.
- [ ] **Entry moved.** `census-split-by-date` is moved to Done in a stage before the drain stage.
