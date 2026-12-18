# SPEC amendment — the context census shows whether the hand-off size fires, over a window

Amends `delegation-kit/SPEC.md` §The context census for queue entry `context-census-handoff-reading`. The census cannot show that a set hand-off size never fires. A peak alone misleads both ways: some agents end early, and one old outlier can carry the maximum. An agent the harness compacted before it ever reached the size is the measured case of a size that never fired, so the summary counts it, and a window drops the old outliers.

**No knob and no exit change (stage decision, not a ruling).** The entry fixes both. The advisory is one more line in the report, read by the person who ran it.

## What changes

### (1) The summary's peak and its short-of-size count {design-bearing} {user-facing: the census summary says how many agents were compacted before they reached the hand-off size, and advises where any were}

`delegation-kit/SPEC.md` §The context census replaces its summary sentence with (**Not yet applied**):

> A summary line follows, `context-census: <n> agent(s), <p> past <size>, <f> no-handoff, <s> short of <size>, peak <m>`. `<s>` counts the agents with a compaction record that comes before their first record at or past the size, or with a compaction record and no such record: the harness dropped their context before the size fired. An agent never compacted is not counted. `<m>` is the largest `peak` among the agents printed, `-` where none is. With the size empty `<p>`, `<f>` and `<s>` read `-`. Where `<s>` is above zero, one more line follows: `context-census: advisory: <s> agent(s) compacted before reaching <size>; a hand-off size at or above the context where the harness compacts never fires.`

The exit stays 0 on any report, and no knob is added.

### (2) `--since <N>h|<N>d` {design-bearing} {user-facing: the census reads only the agents active in a recent window, so an old outlier no longer carries the peak}

The section's usage gains `[--since <N>h|<N>d]`, and a bullet after the operand forms (**Not yet applied**):

> - **`--since <N>h|<N>d`** combines with `--all`, a session or paths, and with the bare form. `<N>` is a positive decimal with no leading zero. The window ends at the run's clock and reaches back `<N>` hours or days. An agent with no timestamped record inside it drops out. The token sums `in`, `out`, `cr` and `cw` count only records inside it. `peak`, `wall`, `past`, `after`, `compacted` and the flag still describe the whole agent, so a window never hides a crossing that began before it. A malformed or repeated `--since` is exit 2 naming the usage.

The arm's unit tests inject the clock, so no test reads the wall clock.

## Producers and consumers

- **Producers:** the transcripts and their compaction records, read through drift-kit's one compaction reader as now; the run's clock, for the window.
- **Consumers:** the person who runs the census. No arm or gate parses its summary line; `delegation-kit/gate-tests/context-census.test.sh` asserts it and gains the new fields.
- **Red on narrowing:** none. The per-agent line is unchanged, the summary only gains fields at its end, and a run without `--since` reads every agent as before.
- **Release surface:** `.workflow/release-declarations.md` gains one `behavior` bullet for the summary's fields and advisory, and one `added` bullet for `--since`.

## Existing sections updated

The roster is from `git grep -n -E "context-census|no-handoff"` over the tracked tree outside `docs/posts`.

- `delegation-kit/SPEC.md` §The context census — deltas 1 and 2.
- `delegation-kit/SPEC.md` §Testing — deltas 1 and 2, its sentence listing the cases `context-census.test.sh` holds.
- `delegation-kit/README.md` — delta 2, its usage line for the arm.
- `native/src/emit/context_census.rs` — deltas 1 and 2, its usage text, the summary and the window, held by its unit tests.
- `delegation-kit/gate-tests/context-census.test.sh` — delta 1, the summary's new fields and the advisory.
- `.workflow/release-declarations.md` — deltas 1 and 2.
- `docs/delegation-kit/SPEC.md`, `docs/delegation-kit/README.md` and `docs/llms-full.txt` — deltas 1 and 2, regenerated.

## Retired spellings

- None — the summary line keeps its leading fields, and no name is retired.

## Definition of Done

- [ ] Deltas 1 and 2 merged with no information lost.
- [ ] Tests hold the short-of-size count for an agent compacted before the size, one compacted after it, and one never compacted; the advisory present at one and absent at zero; the dashes with the size empty; the window dropping an agent with no record in it, summing only in-window tokens, and keeping whole-agent peak and flag; and each `--since` refusal.
- [ ] Battery, the delegation-kit suite and the crate's tests green.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, gaps filed.
