# SPEC amendment: foreign-run-wall-time

Pairs `foreign-run-wall-time`. The foreign-vendor run already bounds an adapter's wall-clock with `DELEGATION_KIT_FOREIGN_TIMEOUT`, and its verdict line reports the adapter's exit, never how long it ran. A caller comparing adapters therefore times each run outside the executor, around more than the adapter, and that wrapper drifts from the bound the executor applies. This amendment puts the executor's own measurement on both arms' lines as `wall_ms=`.

**What the tree does today**, each bullet with the probe that settled it:

- The run line is `foreign-run: adapter= mode= class= sandbox= key= budget= exit= report= patch= -> <VERDICT>`, and the resume line adds `turn=` after `key=` (`grep -n '"foreign-run: adapter={}\|"foreign-resume: adapter={}' native/src/emit/foreign_run.rs`). Neither carries a wall-clock field, and `native/src` holds no `wall_ms` (`git grep -n wall_ms -- native/src`).
- The adapter is spawned by `proc::run_bounded_redirected`, which polls the child's exit on an interval, and at the deadline kills the child and reaps it, returning no status. The line's `exit` then reads `timeout` (`grep -n 'pub fn run_bounded_redirected' -A38 native/src/proc.rs`; `grep -n 'run.exit = \|t.exit = ' native/src/emit/foreign_run.rs`).
- `exit` stays `-` on every line printed before the spawn, and on a spawn that returned an error, where `report` reads `none` (`grep -n 'exit: "-"' native/src/emit/foreign_run.rs`, and the `Err(e) =>` arms after `spawn(&s)` and `spawn(&sp)`).
- The line's readers are the SPEC's two line definitions, their generated mirror and the arm's format sites with their unit-test prefix assertions. No other kit parses the line (the scope-stage survey of 2026-11-28, `git grep -n -e 'foreign-run: adapter=' -e 'foreign-resume: adapter='`, its witness re-run at this stage with the corpus unchanged since its rev). lifecycle-kit's host protocol quotes the whole line into a journal and a commit message (lifecycle-kit/templates/host-protocol.md step 7) and reads no field of it.

## What changes

### (1) `wall_ms=` on both lines: the adapter's own wall-clock {design-bearing} {user-facing: the entry's deliverable — the field on both arms' line, `-` where nothing was spawned; its place and its timeout value settled here under the lead's dispatch}

The field sits directly after `exit=`, since the two describe one spawn and a reader finds the status and its duration together. It times the adapter alone, from its spawn to its exit or to its reap after the kill, on a monotonic clock, in whole milliseconds. It reads `-` exactly where `exit` does. On a timeout it is the measured time through the kill, so it reads at or past the bound beside `exit=timeout`.

**Not yet applied** — in delegation-kit/SPEC.md §The foreign-vendor run, the verdict line's grammar becomes `foreign-run: adapter=<adapter> mode=<mode> class=<class|-> sandbox=<policy|-> key=<key> budget=<OK|RESET-OK|STALE|OFF|PAUSE|-> exit=<status> wall_ms=<ms|-> report=<path|none> patch=<path|none> -> <VERDICT>`, and the sentence opening "`exit` is the adapter's status" is re-phrased to:

> `exit` is the adapter's status, `timeout` when the bound expired, and `-` when nothing was spawned, where `report` reads `none`. `wall_ms` is how long the adapter ran, in whole milliseconds on a monotonic clock, from its spawn to its exit or, on a timeout, to its reap after the kill, so a timed-out run reads at or past the bound. It is `-` exactly where `exit` is. It times the adapter alone, never the clone, the budget read, a producer or the shape check, so its reader, the dispatcher comparing adapters, reads the run the bound applied to. The executor sees the exit on a poll, so the value overstates it by up to one poll interval.

**Not yet applied** — in delegation-kit/SPEC.md §Resuming a session, the line becomes `foreign-resume: adapter=<adapter> mode=<mode> class=<class|-> sandbox=<policy|-> key=<key> turn=<n> budget=<word|-> exit=<status> wall_ms=<ms|-> report=<path|none> patch=<path|none> -> <VERDICT>`, and its following sentence names `wall_ms` as this turn's, never the session's total:

> … on the run's exit codes, `class` and `sandbox` being the session's recorded ones, `budget` the run line's field, and `wall_ms` this turn's alone. A field the arm could not read before the spawn reads `-`.

- **Why after `exit=` rather than at the line's end.** A caller acts on `key=value` pairs, never on positions, so a position is a matter of reading. Beside `exit` it reads as one fact about the spawn. The cost is that a prefix assertion running past `exit=` moves, and the survey above found those only in the arm's own unit tests.
- **Why the measured value on a timeout, not `-` or the bound.** The turn spent that wall-clock. `-` would make a hung adapter look like one that never ran, and the bound alone misstates it by the kill and reap.
- **Why the adapter alone.** The clone and the budget read cost the same whichever adapter runs, and a producer's run belongs to the budget machinery. Timing them in would blur the comparison the field exists for.
- **Why per turn on a resume.** Each turn is one spawn with its own exit, and the dispatcher that wants a session's total sums its turns' lines. The executor keeps no per-session tally, as it keeps no conversation.

### (2) The rows that hold the field {mechanical}

**Not yet applied** — delegation-kit/SPEC.md §Testing's foreign-vendor-run list gains one bullet after the `FAILED` bullet:

> - the wall-clock: an `OK` line's `wall_ms` an integer, the one-second timeout row's at least 1000 beside `exit=timeout`, a pre-spawn failure's `-` beside `exit=-`, and a resumed turn's its own;

The unit tests in `native/src/emit/foreign_run.rs` whose prefix assertions run past `exit=` take the field.

## Producers and consumers

- **`wall_ms=`.** Producer: both arms in `native/src/emit/foreign_run.rs`, on every spawn, through the clock read around the bounded spawn, so no configuration enables it and every deployed adapter, this repo's own overlay's among them, produces it. Consumers: the dispatcher that picks an adapter for a unit, reading it off the line it already reads, and the commit message that lands a foreign run's work, which quotes the line (lifecycle-kit/SPEC.md §The host protocol). The field is read at both arms' every line, and populated wherever a spawn happened.
- **Point 2, roster-holding readers.** The line's grammar sits in the two SPEC sections and their mirror. No gate or roster holds the line's field set. The survey above found no parser outside the arm's own tests.
- **Point 5, narrowing.** None.
- **Point 6, every member.** None: the field obliges no corpus.

## Existing sections updated

Roster probe: `git grep -n -e 'foreign-run: adapter=' -e 'foreign-resume: adapter=' -e 'exit=<status>'` over the tracked tree.

- delegation-kit/SPEC.md §The foreign-vendor run — the verdict line and its field sentences (delta 1).
- delegation-kit/SPEC.md §Resuming a session — the line and its field sentence (delta 1).
- delegation-kit/SPEC.md §Testing — the wall-clock bullet (delta 2).
- native/src/emit/foreign_run.rs — the clock read around both spawns, both lines' format sites, and the unit tests (deltas 1 and 2).
- docs/delegation-kit/SPEC.md — the generated mirror (all deltas).

## Retired spellings

- None — the field is added between `exit=` and `report=`, and no name retires.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Run live** — one `--foreign-run` on this repo's own adapter prints an integer `wall_ms=`.
- [ ] **Entry moved** — `foreign-run-wall-time` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
