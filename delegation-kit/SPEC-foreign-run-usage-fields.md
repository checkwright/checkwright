# SPEC amendment: foreign-run-usage-fields

Pairs `foreign-run-usage-fields`. A foreign run's spend shows up only in the vendor's own output, and the kit reads that output as bytes. No field on the line a commit message quotes carries it. This amendment adds five fields to both arms' lines: the turn's plain input, output, cache-read input and cache-write input tokens, and its cost. They are filled by a consumer-configured per-adapter **spend extractor**, a command that reads the turn's run directory and prints the fields. The kit parses no vendor stream and mints no second result format. Its part is to run the command, check the shape of what it prints and put that on the line.

**What the tree does today**, each bullet with the probe that settled it:

- Neither line carries a token or cost field (`grep -n '"foreign-run: adapter={}\|"foreign-resume: adapter={}' native/src/emit/foreign_run.rs`). The kit reads `report.txt` as bytes and parses no vendor stream, and the SPEC states that as its ground and as an honest limit (`grep -n 'parses no vendor' delegation-kit/SPEC.md`).
- The line is the machine result, and a JSON form is refused for want of a reader (`grep -n 'A JSON form would be' delegation-kit/SPEC.md`).
- The one existing per-adapter consumer command is `DELEGATION_KIT_FOREIGN_USAGE_CMD`. It is indexed `<adapter>=<word>` elements, spawned with no shell from the toplevel, bounded by `DELEGATION_KIT_FOREIGN_TIMEOUT`, and its output is discarded. Its `@FAILED_RUN@` word carries a run directory (`grep -n 'DELEGATION_KIT_FOREIGN_USAGE_CMD' delegation-kit/SPEC.md native/src/hook/verdict.rs`). The crate has a bounded spawn that captures output to a file, `proc::run_bounded_capture` (`grep -n 'pub fn run_bounded_capture' native/src/proc.rs`).
- The validator's `numeric` shape is `^[0-9]+(\.[0-9]+)?$` (`grep -n 'fn numeric' -B1 native/src/knobs/delegation_kit.rs`).
- drift-kit's stage-economics meter writes `cost=<usd|n/a>`. That cost is USD, priced from the consumer's price table and printed to four places (`grep -n 'cost=<usd' drift-kit/SPEC.md`; `grep -n '{:.4}' native/src/emit/stage_economics.rs`). So the meter's `cost=` and this line's share a unit. This line spells absence `-`, as every field on it does, and the meter spells it `n/a`.
- gate-sdk/SPEC.md attributes `DELEGATION_KIT_FOREIGN_USAGE_CMD`'s spawns to `--foreign-run` and `--foreign-resume` twice, in its network-spawner sentence and in its per-arm program attribution (`git grep -n 'DELEGATION_KIT_FOREIGN_USAGE_CMD' -- gate-sdk/SPEC.md`).
- The line's readers are the two SPEC line definitions, their generated mirror and the arm's own format sites and unit tests (the scope-stage survey of 2026-11-28, its witness re-run at this stage with the corpus unchanged since its rev).

## What changes

### (1) The spend extractor: a consumer's command per adapter {design-bearing} {user-facing: lead dispatch, 2026-11-28 — a consumer-config per-adapter extractor on `DELEGATION_KIT_FOREIGN_USAGE_CMD`'s terms, the kit parsing no vendor stream}

After every spawned turn of either arm, the executor runs the adapter's spend extractor where `DELEGATION_KIT_FOREIGN_SPEND_CMD` configures one. A spawned turn is one whose `exit` is not `-`, and it may end `OK`, `REFUSED` or `FAILED`, a timeout included. The extractor runs after the shape check, a sweep's patch write included, and before the clone is removed. It is spawned with no shell from the toplevel, bounded by `DELEGATION_KIT_FOREIGN_TIMEOUT`, and its standard error is discarded. A word carrying `@RUN_DIR@` has the run's directory substituted, absolute, so the extractor reads the turn's `report.txt` and `stderr.txt`, the rotated reports of earlier turns and the clone where it stands.

**Not yet applied** — after the verdict-line paragraph of delegation-kit/SPEC.md §The foreign-vendor run, one paragraph:

> **The spend extractor reads what a turn cost, and the kit only checks its shape.** Where `DELEGATION_KIT_FOREIGN_SPEND_CMD` configures one for the adapter, it runs after every spawned turn, after the shape check, a sweep's patch write included, and before the clone is removed. It is spawned with no shell from the toplevel, with `@RUN_DIR@` the run's directory, and is bounded by `DELEGATION_KIT_FOREIGN_TIMEOUT`, which bounds everything the two arms spawn. Its standard output is whitespace-separated `<field>=<value>` tokens, each of `tokens_in`, `tokens_out`, `tokens_cached`, `tokens_cache_write` and `cost` at most once. A field it omits, or prints as `-`, reads `-` on the line. Mapping a vendor's usage events to those fields is the consumer's command, on the ground the kit reads a report as bytes: a vendor's event schema in a kit literal crosses the provenance seam (gate-sdk/SPEC.md §The provenance seam). An extractor reads the clone and writes nothing in it, since a write persists in a resumable adapter's kept clone into the session's next turn, whose shape check reads it as `audit wrote` or folds it into the sweep's patch.

- **Why after the shape check and before the cleanup.** The shape step already includes a sweep's patch write (delegation-kit/SPEC.md §The foreign-vendor run, **The shape**), so running after it means an extractor's write into the clone neither turns that turn's audit into `audit wrote` nor reaches a sweep's `change.patch`. Running it before the cleanup leaves the clone there for an extractor that finds the vendor's session by its working directory.
- **Why every spawned turn, a failed one included.** A turn that timed out or exited non-zero still spent tokens, and a dispatcher pricing an adapter needs that spend most.
- **Why a command and not a pattern table.** A pattern knob would need a grammar for every vendor's report, and some vendors keep their usage in a session store outside the report. A command reads whatever its vendor writes, as the snapshot producer does.
- **Why a second knob and not a mode of `DELEGATION_KIT_FOREIGN_USAGE_CMD`.** That command writes a window snapshot and its output is discarded. This one prints a turn's spend, and an adapter may want either one without the other.

### (2) Five fields on both lines {design-bearing} {user-facing: the adopter's direction, adopted by the lead 2026-11-28 — `tokens_in=`, `tokens_out=` and `tokens_cached=` (cached input), each an integer or `-`, no single `tokens=` field; `cost=` USD as a decimal string or `-`, present only where the vendor or the extractor reports it, never derived from a price table inside the kit. The lead's decision on the adopter's answer, 2026-11-28 — the counts disjoint, plus `tokens_cache_write=`, an integer or `-` where the vendor reports no cache writes, kept out of `tokens_in`; whole input is `tokens_in` + `tokens_cache_write` + `tokens_cached`; an unsplit vendor's `tokens_in` stated as a limit, never a guarantee}

**Not yet applied** — delegation-kit/SPEC.md §The foreign-vendor run's verdict line, as `foreign-run-wall-time`'s amendment leaves it, gains five fields after `wall_ms=`: `… exit=<status> wall_ms=<ms|-> tokens_in=<n|-> tokens_out=<n|-> tokens_cached=<n|-> tokens_cache_write=<n|-> cost=<usd|-> report=<path|none> …`. Should this entry land in a batch before `foreign-run-wall-time`, the fields go directly after `exit=`, and that amendment's `wall_ms=` then goes between `exit=` and `tokens_in=`. §Resuming a session's line gains the same five at the same place. Its field sentence names them as this turn's, never the session's total. After the paragraph delta 1 adds:

> `tokens_in` counts the turn's input tokens neither read from a cache nor written to one. `tokens_cached` counts the input tokens read from a cache, `tokens_cache_write` those written to one, and `tokens_out` every output token the vendor bills, reasoning included. The input counts are disjoint, so a turn's whole input is `tokens_in` plus `tokens_cache_write` plus `tokens_cached`, and an extractor whose vendor nests either cache count inside its input total subtracts it. A vendor that reports no cache-write split leaves `tokens_cache_write` `-`, and its `tokens_in` is then whatever input the vendor counted, cache writes possibly inside it. The line cannot tell the two apart, so `tokens_in` times a plain-input rate is exact only where `tokens_cache_write` is an integer. `cost` is US dollars, the unit of drift-kit's stage-economics `cost=` (drift-kit/SPEC.md §The stage-economics meter), as a decimal string the extractor prints and the line carries verbatim. A token count is decimal digits, and a cost is digits with an optional fraction. The kit derives no cost: an extractor prints one its vendor reported, or one it priced from the consumer's own rates, and otherwise omits it. Every field reads `-` where the adapter has no extractor or nothing was spawned. The sentence naming what `wall_ms` times, which `foreign-run-wall-time` adds, also lists the extractor among what it never times. Their reader is the dispatcher comparing what adapters cost per unit, and the commit message that lands a foreign run's work, which quotes the line (lifecycle-kit/SPEC.md §The host protocol).

- **Why four counts and not one.** Cost depends on the split: a vendor prices cache reads and, often, cache writes at rates of their own, and its cache share changes what a model really costs. A single total would make the per-model figure the adopter computes unrecoverable.
- **Why disjoint counts.** Vendors disagree on whether cached input sits inside the input total. Pinning one reading at the line makes two adapters' figures comparable without the reader knowing either vendor. Disjoint counts also match how cost is computed, each count times its own rate, the shape of the stage-economics meter's `in`/`cr` columns. Cache writes take their own field because a vendor charging them above plain input would make `tokens_in` times one rate wrong if they were folded in.
- **Why `cost=` keeps the meter's name.** The unit is the same, so a reader holding both surfaces reads one word one way. Only the spelling of absence differs, and that follows each surface's own grammar.
- **Why no price table in the kit.** Prices change, and an adopter keeps its own rate config. A kit literal price would go stale with nothing to tell it, which is the reason drift-kit's meter keeps its price table as consumer config.

### (3) A failing extractor leaves the fields `-` and the verdict as it was {design-bearing} {user-facing: lead dispatch, 2026-11-28 — the lead's lean, the field reading `-` and the verdict unchanged, decided here with one stderr notice}

**Not yet applied** — the paragraph delta 1 adds closes:

> A non-zero exit, a spawn failure, the bound's expiry, or any token outside that grammar, whether an unknown field, a repeated one or a malformed value, leaves all five fields `-`. The verdict and its exit stay as the turn left them, and the arm prints one line on its standard error, `<arm>: spend: <adapter>: <why>`. A half-garbled output is never trusted in part, since a mistyped field name would otherwise read as a field the vendor did not report. The notice is there because the line's `-` cannot tell a broken extractor from an absent one.

- **Why the verdict is unchanged.** The extractor reports on a turn whose outcome is already settled by the adapter's exit and the shape check. Failing the run over its meter would make the accounting outrank the work.

### (4) The knob and the surfaces that roster it {mechanical}

**Not yet applied** — delegation-kit/SPEC.md §Layout and configuration gains, after `DELEGATION_KIT_FOREIGN_USAGE_CMD`:

> - `DELEGATION_KIT_FOREIGN_SPEND_CMD` — each foreign adapter's spend extractor (§The foreign-vendor run): indexed `<adapter>=<word>` elements read as the adapter table's are, one argv per adapter. A word containing `@RUN_DIR@` has the turn's run directory substituted, absolute. Default empty, which leaves every usage field `-`. The table validator refuses a malformed element and an adapter `DELEGATION_KIT_FOREIGN_ADAPTERS` does not configure. It is a **command knob** on `DELEGATION_KIT_REFRESH_CMD`'s terms, run from the toplevel. The kit ships no extractor, since every one reads a vendor's output, so the values usually live in the gitignored `.local` overlay beside the adapters.

Both arms' declared-knob lists add `DELEGATION_KIT_FOREIGN_SPEND_CMD`. In the honest-limits bullet "**Nothing verifies the reader's model or effort.**", the closing clause "and the kit parses no vendor stream" becomes "and the kit parses no vendor stream, so the usage fields are the extractor's claims, shape-checked and never verified". `delegation-kit/templates/delegation-config.knobs` gains the commented element shape after the producer lines:

```
# spec: delegation-kit/SPEC.md §The foreign-vendor run — the argv that prints a turn's tokens_in= tokens_out= tokens_cached= tokens_cache_write= cost=, one `<adapter>=<word>` element per word, `@RUN_DIR@` the run directory; the kit ships none (each reads a vendor's output); default empty (every field `-`)
# DELEGATION_KIT_FOREIGN_SPEND_CMD[] = <adapter>=<program>
# DELEGATION_KIT_FOREIGN_SPEND_CMD[] = <adapter>=@RUN_DIR@
```

**Not yet applied** — gate-sdk/SPEC.md's network-spawner sentence "each of which also spawns a consumer's `DELEGATION_KIT_FOREIGN_USAGE_CMD` where one is set" becomes "each of which also spawns a consumer's `DELEGATION_KIT_FOREIGN_USAGE_CMD` and `DELEGATION_KIT_FOREIGN_SPEND_CMD` where set". In its per-arm attribution, the sentence "Each first spawns whatever `DELEGATION_KIT_FOREIGN_USAGE_CMD` names for the adapter, where it names one, as the `--budget` form does alone" becomes "Each first spawns whatever `DELEGATION_KIT_FOREIGN_USAGE_CMD` names for the adapter, where it names one, as the `--budget` form does alone, and after each spawned turn whatever `DELEGATION_KIT_FOREIGN_SPEND_CMD` names for it". The arm set is unchanged, so the crate test holding network spawners disjoint from the fence-safe set moves nothing.

`native/src/runner.rs`'s `--foreign-run` help gains one clause: "an adapter DELEGATION_KIT_FOREIGN_SPEND_CMD gives an extractor fills the line's tokens_in= tokens_out= tokens_cached= tokens_cache_write= cost=".

### (5) The rows that hold the fields {mechanical}

**Not yet applied** — delegation-kit/SPEC.md §Testing's keyed-verdict list gains one bullet after **The producer.**:

> - **The spend extractor.** A `bash` stub reading `@RUN_DIR@`'s `report.txt` fills all five fields on an open and on a resume, and one printing only `tokens_out=` leaves the other four `-`. It runs after an `OK`, a `REFUSED` and a timed-out turn, and after no pre-spawn failure. A non-zero exit, a bound's expiry, an unknown field, a repeated field and a non-numeric value each leave all five `-` beside an unchanged verdict and print the `spend:` notice. An adapter with no extractor prints all five `-`.

`native/src/knobs/delegation_kit.rs` takes the row and its two refusals with unit tests.

## Producers and consumers

- **`DELEGATION_KIT_FOREIGN_SPEND_CMD`.** Producer: a consumer's knob file, usually the gitignored `.local` overlay beside its adapters. The deployed configurations that set it are the adopter that asked for the fields and this repo's own overlay, where build adds an extractor for its configured adapter and runs it live (Definition of Done). Consumers: both arms in `native/src/emit/foreign_run.rs`, after each spawned turn (delta 1), and the table validator in `native/src/knobs/delegation_kit.rs` (delta 4).
- **`@RUN_DIR@`.** Producer: a word of an extractor's argv. Consumer: the extractor's substitution, at every call (delta 1). The token belongs to this knob alone. `@FAILED_RUN@` keeps its meaning on the producer.
- **The extractor's stdout.** Producer: the consumer's command. Consumer: the arm's shape check, which fills the five fields or, on any fault, leaves them `-` and writes the notice (deltas 2 and 3).
- **`tokens_in=`, `tokens_out=`, `tokens_cached=`, `tokens_cache_write=`, `cost=`.** Producer: both arms, at every line, populated after a spawned turn whose extractor succeeded and `-` everywhere else. Consumers: the dispatcher comparing adapters' spend per unit, and the landing commit's quoted line (lifecycle-kit/SPEC.md §The host protocol). A field none of those readers reads would be removed. Each is read at the same transition, the line's print, and populated wherever that transition has a value.
- **The `spend:` notice.** Producer: either arm, on an extractor fault. Consumer: the caller's terminal or a host's captured standard error, the one place a broken extractor is told from an absent one.
- **Point 2, roster-holding readers.** The knob lands on the kit's roster (§Layout and configuration, `--emit knob-roster`, the knob table in `native/src/knobs/delegation_kit.rs`), on both arms' declared-knob lists (`KNOBS` in `native/src/emit/foreign_run.rs`), on the knob template and on gate-sdk's per-arm spawn attribution. The fields land on the two line definitions and their mirror. The roster probe is `git grep -n 'DELEGATION_KIT_FOREIGN_USAGE_CMD'` over the tracked tree, which names every surface rostering the sibling command knob. Its dated post under `docs/posts/` is history and is not moved.
- **Point 5, narrowing.** None. An empty knob leaves every behavior as it is, and the validator's refusals bind only a consumer who sets it.
- **Point 6, every member.** None: the knob obliges no corpus.

## Existing sections updated

Roster probe: `git grep -n -e 'DELEGATION_KIT_FOREIGN_USAGE_CMD' -e 'foreign-run: adapter=' -e 'foreign-resume: adapter=' -e 'parses no vendor stream'` over the tracked tree.

- delegation-kit/SPEC.md §The foreign-vendor run — the extractor paragraph, the five fields and their sentences on the verdict line, the honest-limit clause and the declared-knob list (deltas 1, 2, 3 and 4).
- delegation-kit/SPEC.md §Resuming a session — the line and its field sentence (delta 2).
- delegation-kit/SPEC.md §Layout and configuration — the knob bullet (delta 4).
- delegation-kit/SPEC.md §Testing — the extractor bullet (delta 5).
- delegation-kit/templates/delegation-config.knobs — the commented element shape (delta 4).
- gate-sdk/SPEC.md §The non-gate arm — the network-spawner sentence and the per-arm program attribution (delta 4).
- native/src/emit/foreign_run.rs — the extractor call, the token, the shape check, both lines, `KNOBS` and the unit tests (deltas 1, 2, 3 and 5).
- native/src/knobs/delegation_kit.rs — the row and its refusals with unit tests (delta 4).
- native/src/runner.rs — the `--foreign-run` help clause (delta 4).
- docs/delegation-kit/SPEC.md, docs/gate-sdk/SPEC.md — the generated mirrors (all deltas).

## Retired spellings

- None — the change adds a knob, a token, five fields and a notice, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the knob template's comment line carries the element shape, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — this repo's overlay carries an extractor for its configured adapter, the validator passes it, and one live `--foreign-run` prints integer token fields.
- [ ] **Entry moved** — `foreign-run-usage-fields` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
