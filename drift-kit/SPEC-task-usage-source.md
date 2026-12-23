# SPEC amendment: per-task usage from the consumer's own store

Amends **drift-kit/SPEC.md** §The task-economics arm, §Layout and configuration and §Testing for queue entry `task-economics-usage-source`, so that a consumer that already records usage per task feeds the arm that record in place of a second measurement from transcripts.

The arm reads its keys from the consumer and its usage from transcripts. A consumer whose task store already holds the tokens and the cost of each task therefore measures them twice, and the two figures can disagree.

**Stage decisions:**

- **One run reads one source.** With the usage command set, every row comes from it. A run never fills a gap from transcripts, since one log would then mix two measures with nothing saying which row is which.
- **A cost the consumer gives stands.** Pricing it again from the table would bring back the second figure this unit removes. A row given without one is priced from the table as a measured row is.
- **The write split is optional and worth giving.** A write whose TTL is unknown prices as a lower bound, and as `n/a` where the table row has no 1-hour price (drift-kit/SPEC.md §The stage-economics meter, *The cost cell*).
- **No timeout knob.** The key source runs unbounded today and the usage source is spawned the same way. A consumer that wants a bound puts it in its own command.
- **The log does not say which source wrote a row.** No reader would take the field. A consumer that changes its source starts a new log file.

## What changes

### (1) `DRIFT_KIT_TASK_USAGE_CMD` names the usage source {design-bearing} {user-facing: lead decision, 2026-12-23, that the kit ships the usage-source knob and the consumer's config holds the command}

An indexed row in `native/src/knobs/drift_kit.rs` beside `DRIFT_KIT_TASK_KEY_CMD`, default empty. Empty leaves every run as it is today. Set, `report` in `native/src/emit/task_economics.rs` spawns it as it spawns the key source, and its stdout lines are the run's rows. The key source, the sessions directory and the under-count bound are not read for them.

§The task-economics arm gains a bullet after **The key source** (**Not yet applied**):

> - **The usage source.** `DRIFT_KIT_TASK_USAGE_CMD`, spawned as the key source is, replaces the transcripts as the measure for a consumer whose own store already holds usage per task. It is empty by default, and the transcripts are then the measure. Its stdout lines are `<date> <key> <model> in=<tok> out=<tok> cr=<tok> cw=<tok> [cw5m=<tok>] [cw1h=<tok>] [cost=<usd|≥usd|n/a>]`, in that order. `<date>` is a calendar-valid ISO day and `<key>` is the key source's token. `cw=` is the whole cache write, `cw5m=` and `cw1h=` the parts of it whose TTL is known, and what they leave is unsplit. A line of any other shape, or whose parts exceed `cw=`, is skipped and counted.
> - **A fed row.** The lines of one `(key, model)` pair sum into one row, dated by the latest of them. A given cost stands and the price table is not read for it. Where some of a pair's lines give a cost and others give none or `n/a`, the sum is a lower bound and prints `≥`, as it does where a given figure is itself `≥`. Where every line gives `n/a`, the cell is `n/a`. Where no line gives a cost and some line has no `cost=` at all, the table prices the summed row on its date. The weighted reading always comes from the table.
> - **One run reads one source.** A fed run takes its keys from its own lines, never fills a missing task from transcripts, and prints the source it read. The log holds no source field, so a consumer that changes the source starts a new log.

§Layout and configuration gains a bullet after `DRIFT_KIT_TASK_KEY_CMD` (**Not yet applied**): "`DRIFT_KIT_TASK_USAGE_CMD` — the task join's usage source (§The task-economics arm), a command knob like `DRIFT_KIT_PRICE_PAGE_CMD`; default empty, usage measured from transcripts."

### (2) The section's sentences that assume one source {mechanical}

Each reads as follows (**Not yet applied**):

- The section's bold headline reads "keys spend" where it reads "keys transcripts", since a fed run reads none.
- The opening's "since its key source is a consumer command that may reach the network" reads "since its key and usage sources are consumer commands that may reach the network", and "an empty key-source knob and a key source that cannot run or exits non-zero" reads "two empty source knobs and a source that cannot run or exits non-zero".
- **The date** opens "In a measured row", since a fed row's date is delta 1's.
- **The log**: "its cost cell and stdout row the stage-economics meter's" gains ", a fed row's given cost excepted", and a fed row's stdout line counts source lines where a measured one counts transcripts.
- **`--manual-ops <task>`** gains: "It ranks transcripts, so it always joins through `DRIFT_KIT_TASK_KEY_CMD`, under a fed run too. With that knob empty it prints the key source's notice in place of the ranking."
- **Why no record-carried key** reads: "**Why a run has one key source.** A measured run's keys come from `DRIFT_KIT_TASK_KEY_CMD` alone, and a fed run's from its own lines. A key carried on a transcript's spend record would be a second source beside the agent-id join."
- **Degradation** opens: "With both source knobs empty the arm is a 0-exit notice naming them. A source that cannot be spawned or exits non-zero is a notice naming its knob, with no row written, and a failed usage source never falls back to transcripts."

`DRIFT_KIT_TASK_KEY_CMD`'s roster bullet reads "default empty, the arm a notice unless `DRIFT_KIT_TASK_USAGE_CMD` is set" (**Not yet applied**).

### (3) The rosters outside the section {mechanical}

- gate-sdk/SPEC.md §The non-gate arm names `DRIFT_KIT_TASK_KEY_CMD` twice, as what makes `--task-economics` a network spawner and as the program it spawns. Both name the two knobs, "each where set". The second also has the arm spawn `git rev-parse` under `--manual-ops` alone, where every run that writes a log spawns it to place the file, so that clause reads "`git rev-parse` to place its log" (**Not yet applied**).
- drift-kit/README.md's paragraph on the arm gains one sentence (**Not yet applied**): "If your task store already records tokens per task, set `DRIFT_KIT_TASK_USAGE_CMD` instead and the arm logs your figures rather than measuring them again." Its last sentence reads "It is off until you set one of the two." The arm's command-line comment there reads "keyed by your own command instead of stamps", naming no source.

### (4) Cases and the declaration {mechanical}

`drift-kit/smoke/install.sh` gains cases beside its task-keyed set:

- a fed run over two lines of one pair, one with a cost and one without: the sum, the later date and the `≥`;
- a fed line with the write split and no cost, priced from the table without `≥`, and one with every cost given, logged as given;
- a malformed line and one whose parts exceed `cw=`, each counted;
- a fed run with no sessions directory, which still writes its rows;
- a source exiting non-zero: the notice, exit 0 and an untouched log;
- the existing set with the knob empty, unchanged.

A crate test holds the line parser. `.workflow/release-declarations.md` gains a feature bullet in the building commit (gate-sdk/SPEC.md §upgrade-smoke), naming the knob and the unchanged default.

## Producers and consumers

- **The knob.** Producer: the consumer's drift config. Consumer: `report` in `native/src/emit/task_economics.rs`, which declares it in `KNOBS`.
- **The fed line's fields.** Producer: the consumer's command. `<date>`, `<key>`, `<model>` and the four totals land in the log line. `cw5m=` and `cw1h=` are read by the price cell and printed on stdout. `cost=` becomes the row's cost cell.
- **The log.** Its grammar, path and dedup are unchanged, so its readers are too: the arm's own dedup and the consumer. The queue entry `item-spend-limit` adds a kit reader, in an amendment of its own, and reads the log whichever source wrote it.

## Existing sections updated

Read from `git grep -n "TASK_KEY_CMD\|task-economics"`, less the generated mirrors, the queue and one published post.

- `drift-kit/SPEC.md` §The task-economics arm — the new bullets (delta 1) and the re-phrased ones (delta 2).
- `drift-kit/SPEC.md` §Layout and configuration — the knob's bullet (delta 1) and its neighbour's (delta 2).
- `drift-kit/SPEC.md` §Testing — the arm's bullet names the fed cases (delta 4).
- `drift-kit/README.md` — the paragraph on the arm and its command line (delta 3).
- `gate-sdk/SPEC.md` §The non-gate arm — the two rosters (delta 3).
- `native/src/knobs/drift_kit.rs` — the row (delta 1).
- `native/src/emit/task_economics.rs` — the source, the parser and the notices (deltas 1 and 2).
- `drift-kit/smoke/install.sh` — the cases (delta 4).
- `.workflow/release-declarations.md` — the feature bullet (delta 4).
- `docs/drift-kit/SPEC.md`, `docs/drift-kit/README.md` and `docs/gate-sdk/SPEC.md` — the generated mirrors, regenerated by the command their freshness gate prints (all deltas).

## Retired spellings

- None — the key knob keeps its name and its use, and the bullet delta 2 retitles is cited by title nowhere else.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the knob and each field of the fed line.
- [ ] **Instruction surfaces: instruction only** — the README sentence says what to set and when, and leaves the grammar to the SPEC.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Default unchanged** — with the knob empty, the task-keyed smoke set's log and stdout are as before, the notice for two empty knobs excepted.
- [ ] **Behaviour pinned** — every case of delta 4 passes.
- [ ] **Declared** — the feature bullet lands in the building commit.
- [ ] **Entry moved** — `task-economics-usage-source` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls drift-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
