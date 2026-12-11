# SPEC amendment: cache-ttl-pricing-arm

Pairs `cache-ttl-pricing-arm`. Choosing a dispatched agent type's prompt-cache TTL is a trade: the 1-hour write costs more than the 5-minute one, and a 5-minute cache that expires during a wait is rewritten on the next request. No arm prices that trade, so a consumer choosing the TTL hard-codes class weights or guesses. This amendment adds an arm that reads every dispatched agent's transcript per request, re-prices each request at both TTLs from the price table's row in force for its model and day, and prints per agent type its cost at each, the cheaper one, and a flag where the type's declared TTL measures dearer. It supplies the measurement `agent-cache-ttl-binding` binds from, whose amendment adds delegation-kit/SPEC.md §The context binding.

**Lead decisions, 2026-12-11 (not rulings, recorded in the set record):** every cache class is priced from the dated price-table row in force per model and request time, never from fixed weights; and the arm prints a `<type>/<stage>` sub-row per stage the stamp join resolves, so stages sharing one agent type are read apart.

**What the tree does today**, each bullet with the probe that settles it:

- The meter's reader keeps the last usage per message id and splits the cache write into `write_5m`, `write_1h` and `write_unsplit`. Its record carries the timestamp's first ten characters as a day and no instant, so no arm can measure the gap between two requests. Probe: `native/src/emit/stage_economics.rs`, `Record` and `record`.
- The row in force is `Prices::in_force(model, day)`, and column 7 holds the 1-hour write price, optional. Probe: drift-kit/SPEC.md §The stage-economics meter, input 3.
- Each dispatched transcript's sibling meta record carries `agentType`. Probe: every `*.meta.json` under this repo's sessions dir names one, `stage-session` the most frequent among ten types.
- A transcript records the TTL its writes ran at: a request's write lands in `ephemeral_5m_input_tokens` or `ephemeral_1h_input_tokens`. Probe: this session's own transcript carries 1-hour writes and no 5-minute ones.
- Every stage session here is one agent type, `stage-session`, so a per-type reading alone cannot price close and validate apart from build. The stamp join can, since it maps a dispatched transcript to its stage. Probe: `LIFECYCLE_KIT_STAGE_SESSION_TYPES` in `scripts/lifecycle-config.knobs`; drift-kit/SPEC.md §The stage-economics meter, input 2.
- A definition's `experimental:` map is read by no crate reader: `agent_tiers::field` reads a top-level key alone. Probe: `native/src/emit/agent_tiers.rs`, `field`.

## What changes

### (1) `--emit cache-ttl` {design-bearing} {user-facing: the entry's deliverable and the lead decision, each type priced at both TTLs from the row in force per model and request time, a suggested TTL and a dearer-than-declared flag}

**Not yet applied.** drift-kit/SPEC.md gains a section, *The cache-TTL arm*, after §The price-refresh arm. This unit merges first, and the section `agent-cache-ttl-binding` adds, delegation-kit/SPEC.md §The context binding, does not yet exist. So the section's one citation of the binding reads §The tier binding as it merges, and the sibling's merge re-points it to §The context binding (that amendment, delta 1), the citation's sentence then reading "the session choosing a type's TTL and compaction window". The section as it merges:

> `--emit cache-ttl` prices each dispatched agent type's spend at both prompt-cache TTLs a harness offers, so a consumer choosing a type's TTL reads the trade off its own transcripts. Its reader is the session binding a type's definition (delegation-kit/SPEC.md §The tier binding). It is advisory: it never joins `gates.list` and writes nothing. No log is kept, under the field rule (§The stage-economics meter): the binding is chosen off stdout and no reader would take a logged line.
>
> **The population.** Every transcript in a `subagents/` directory under `DRIFT_KIT_SESSIONS_DIR` modified within the last `DRIFT_KIT_CACHE_TTL_DAYS` days, `0` reading every one, through the shared two-tier scan (§The overhead meter). A lead's own transcript is not read: a top-level session's TTL is no agent definition's to set. A transcript is grouped by its sibling meta record's `agentType`, or `-` where it has none. A transcript the stamp join resolves (§The stage-economics meter, inputs 1 and 2, the last stamp under the attribution invariant) also counts into a `<type>/<stage>` sub-row, so a consumer whose stages share one type still reads each stage apart.
>
> **The request.** A request is one message id. Its usage is the last record carrying the id, the meter's dedup, and its model is that record's. Its **start** is the first such record's timestamp and its **end** the last's. Its **gap** is its start less the end of the request before it in the same transcript. A transcript's first request has no gap, and so does a request either side of which carries no timestamp. Such a request is counted on one stdout line. Its **recorded TTL** is `5m` where its write carries only the 5-minute split, `1h` where it carries only the 1-hour split, and none otherwise.
>
> **The re-pricing at a TTL.** A request is **alive** at a TTL when it has a gap and the gap is at most that TTL. For each of `5m` and `1h`, a request's classes are:
>
> - **as recorded** where it has no recorded TTL or no gap, or is alive at both TTLs or at neither: its cache read stays a read, and its whole write is a write at this TTL;
> - **carried** where it is alive at this TTL and not at its recorded one: the part of its write the cache would have held, the lesser of its write and the previous request's read plus write, moves from write to read;
> - **rewritten** where it is alive at its recorded TTL and not at this one: its read becomes a write at this TTL, the gap over five minutes re-priced as a rewrite.
>
> Each class is priced from the row in force for the request's model on its start's ISO day, the run's day where it has none (§The stage-economics meter, input 3): input, output, the cache read at its price, and every write at this TTL's write price, column 5 for `5m` and column 7 for `1h`. The order is the cost cell's. A type's cost at a TTL is its requests' sum, and reads `n/a` where any request with usage has no row in force or no price for a class its re-pricing carries, a 1-hour write against a row without column 7 among them.
>
> **The declared TTL** is the `cacheTtl:` key in the `experimental:` map of the type's definition, found under `DRIFT_KIT_AGENT_DIR` as delegation-kit's definition lookup finds one: the first frontmatter `name:`, else the file's stem (delegation-kit/SPEC.md §The delegation model, D5). The reader is delegation-kit's own frontmatter reader, shared in-crate after the knob resolves. A type with no definition, a harness built-in among them, or a definition without the key, declares `-`.
>
> **The output.** A head line, `cache-ttl: <t> type(s), <a> agent transcript(s), <r> request(s) of the last <d>d`, then one line per type in name order, each type's sub-rows indented below it in stage name order:
>
> `<type> agents=<n> requests=<n> recorded=<5m|1h|mixed|-> declared=<5m|1h|-> 5m=<usd|n/a> 1h=<usd|n/a> suggest=<5m|1h|->`
>
> - `recorded` is the one recorded TTL its requests carry, `mixed` where they carry both, and `-` where none carries one.
> - `suggest` names the cheaper TTL, and reads `-` where either cost is `n/a` or the two are equal.
> - The line ends ` dearer` where `declared` names the TTL whose cost is higher.
> - A sub-row is `<type>/<stage>` with the same fields, `declared` its type's.
>
> A line `recorded <x> where declared <y>: <type>[, <type>…]` follows where a type's recorded TTL is a single value differing from a declared one. It names no cause: a control the harness ranks above a definition, an environment variable or a user-level setting, writes every request at its own TTL, and a declaration landed mid-window reads the same. The incomplete-pricing caveat counts the `n/a` costs where any is.
>
> **Exit.** It is an `Arm::Emit` and exits 0 on any report, empty included. A sessions dir that is not a directory prints `no sessions dir <dir> — set DRIFT_KIT_SESSIONS_DIR`, exit 0, as §The price-coverage arm does. It exits 2 on any operand and on a knob outside its shape, and 3 on a transcript or a definition it cannot read. It spawns `git` for the stamps' history and no interpreter. Its declared knobs are `DRIFT_KIT_SESSIONS_DIR`, `DRIFT_KIT_CACHE_TTL_DAYS`, `DRIFT_KIT_PRICE_TABLE`, `DRIFT_KIT_STATE_FILE` and `DRIFT_KIT_AGENT_DIR`.
>
> **Why the price row, never weights.** A weight is a ratio of two prices fixed when it was written, and a price change moves the ratio. The row in force on the request's day is the meter's own pricing, so the arm and the meter cannot disagree on what a request cost.
>
> **Honest limits.**
>
> - The carried part assumes a request's cached prefix holds the previous request's, so it overstates after a compaction, whose prefix is shorter.
> - A prefix another session kept warm is not seen. A read the rewrite turns into a write may have hit there, so the shorter TTL's cost is an upper bound where agents share a prefix.
> - The gap runs between records, not between the harness sending a request and the cache serving it, so a gap within a response's streaming time of a TTL can fall either side.
> - The window is by modification time, as `--price-coverage`'s is.
> - A TTL the harness never wrote is a counterfactual. Only the recorded TTL's cost is a measurement.

### (2) The knobs {mechanical}

**Not yet applied.** §Layout and configuration gains two knobs, and its sentence naming the integer-shaped knobs the table validator refuses names `DRIFT_KIT_CACHE_TTL_DAYS`:

> - `DRIFT_KIT_CACHE_TTL_DAYS` — non-negative integer, default `28`; the modification-time window `--emit cache-ttl` reads transcripts over, `0` reading every transcript (§The cache-TTL arm).
> - `DRIFT_KIT_AGENT_DIR` — the agent-definition directory `--emit cache-ttl` reads declared TTLs from; default `.claude/agents`.

*A sibling kit's fact keeps drift-kit's own knob* names `DRIFT_KIT_AGENT_DIR` beside `DRIFT_KIT_SESSIONS_DIR`: it re-derives delegation-kit's `DELEGATION_KIT_AGENT_DIR`, and a consumer moving the one moves the other. The knob template is a pointer to the roster, so it takes no line.

### (3) The record's instant and the shared reader {mechanical}

**Not yet applied.** The crate's record gains the timestamp's whole value beside its day, read by the request's start and end. The stage arms keep reading the day. The `experimental:` map reader is authored here, in delegation-kit's frontmatter reader, as the key's one reader: `agent-cache-ttl-binding` builds after this unit and takes it for its generator and its assertion (that entry's amendment, delta 2). The map is the indented block under an `experimental:` line with no value of its own, inside the first frontmatter block.

### (4) Tests, usage and the release declaration {mechanical}

**Not yet applied.** §Testing gains a bullet:

> - **The cache-TTL arm** runs through the front end over `smoke/cache-ttl-fixture/`, a sandbox sessions dir with its own state file, agent dir and price tables. One lead holds three dispatched transcripts. Type `alpha` records `5m` writes, with a request after a two-minute gap and one after a ten-minute gap. Type `beta` records `1h` writes after a ten-minute gap. A third transcript has no meta record. A stamp resolves `alpha`'s transcript to a stage. `alpha`'s definition declares the TTL its costs read dearer, and `beta` has none. The smoke asserts:
>   - each type's two costs against hand-computed sums: the carried part at `1h` for `alpha`'s ten-minute gap, the rewrite at `5m` for `beta`'s;
>   - `suggest`, the `dearer` flag, the `<type>/<stage>` sub-row, the `-` type and the `recorded … where declared …` line;
>   - against a six-column table, every `1h` cost `n/a` with the caveat;
>   - an untimed request counted, an operand exiting 2, and a sessions dir that is not a directory printing its line.
>
>   The re-pricing's three cases, a transcript's first request and a request with a mixed write are crate tests.

§Layout and configuration's tree lists `smoke/cache-ttl-fixture/`. `drift-kit/README.md`'s usage block gains the arm's line. `.workflow/release-declarations.md` gains the behavior bullet.

## Producers and consumers

- **Producer:** the arm, reading the transcripts and meta records the harness writes, the stamps the lifecycle writes, the consumer's price table and agent definitions. Every input has a producer already reachable: the meter reads each but the definitions, which delegation-kit's tier binding reads (delta 1).
- **Consumers:** the session choosing a type's TTL binding reads `suggest`, the costs and the `dearer` flag (`agent-cache-ttl-binding`'s amendment, delta 5). The operator reads the `recorded … where declared …` line, the one evidence that a control above the definition still sets a type's TTL. The sub-row's reader is the same session, binding stages that share a type apart.
- **Point 4, every field has a reader:** `agents` and `requests` size the evidence a suggestion rests on; `recorded` feeds the override line; the costs feed `suggest` and the flag. No field is logged.
- **Point 5, no narrowing:** the arm adds a reading and changes no existing output, so no existing reader reds.
- **Point 6:** this repo's knob values are the defaults: its sessions dir is derived, and its definitions live at `.claude/agents`.

## Existing sections updated

- `drift-kit/SPEC.md`: the new section (delta 1), §Layout and configuration's knob roster, the integer-shape sentence, the sibling-fact paragraph and the tree (deltas 2 and 4), §Testing (delta 4).
- `native/src/emit/cache_ttl.rs` and `native/src/emit/mod.rs`: the arm and its registration (delta 1).
- `native/src/knobs/drift_kit.rs`: the two rows and the window's validator (delta 2).
- `native/src/emit/stage_economics.rs`: the record's instant (delta 3).
- `native/src/emit/agent_tiers.rs`: the `experimental:` map reader (delta 3).
- `drift-kit/smoke/install.sh` and `drift-kit/smoke/cache-ttl-fixture/`: the cases and the fixture (delta 4).
- `drift-kit/README.md`: the usage line (delta 4).
- `.workflow/release-declarations.md`: the behavior bullet (delta 4).
- `docs/drift-kit/SPEC.md` and `docs/drift-kit/README.md`: the generated mirrors, regenerated by `--emit docs-mirror --write` (all deltas).

## Retired spellings

- None — the arm and its knobs are new, and no spelling is replaced.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the arm, its two knobs and the record's instant.
- [ ] **Instruction surfaces: instruction only**: no instruction surface is touched beyond the README's usage line.
- [ ] **Merged with no information lost**: the arm is stated once in drift-kit/SPEC.md, and delegation-kit's binding cites it.
- [ ] **Amendment deleted**: this file is removed on merge (`ls drift-kit/SPEC-*.md`).
- [ ] **Removals propagated**: `check-amendment-retired-spelling` runs clean.
- [ ] **Entry moved**: `cache-ttl-pricing-arm` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the drift-kit smoke, the crate tests and the battery, and one `--emit cache-ttl` run over this repo's transcripts read for a line per dispatched type.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
