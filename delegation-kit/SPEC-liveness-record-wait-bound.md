# SPEC amendment: liveness-record-wait-bound

Pairs `liveness-record-wait-bound`. The turn-end liveness hook refuses a dispatched session's turn end while a launch record names a live producer, for as long as that producer lives. A producer that has hung lives on, so the refusal holds with nothing telling a hung producer from a working one: its row and its message read as any live producer's. An adopter engine bounds each background wait by a configured maximum and flags a stall. This amendment adds an opt-in maximum age for a launch record. On a `red` reading the hook names each record older than the bound, in its log line and in its refusal. The bound names; it decides nothing. Every decision stays the one the reading, the wait set and the task view give, since **no knob turns the refusal off**.

**What the tree does today**, each bullet with the probe that settled it:

- The hook reads four knobs, the log, the reader override, the scratch dir and the wait set, and no age (`grep -n 'knob_scalar\|knob_array' native/src/hook/stop_liveness.rs`; `grep -n 'DELEGATION_KIT_STOP\|LIVENESS_CMD' native/src/hook/mod.rs`).
- The log's field table is `event`, `session`, `live`, `verdict`, `spawn`, `records`, `runs`, `wait`, `decision` and `keys` (`grep -n 'const FIELDS' -A12 native/src/hook/stop_liveness.rs`).
- The section states a bound only for the reader's own call, which a hung reader meets as `error`. It states none for a producer a record names (delegation-kit/SPEC.md §The turn-end liveness hook, "The reader runs under a wait bound").
- The `red` refusal names the record set the decision was taken over and the two lawful exits, waiting on the producer's artifact or deleting the record of an exited one (delegation-kit/SPEC.md §The turn-end liveness hook, the refusal-message paragraphs; `grep -n 'fn refusal' -A30 native/src/hook/stop_liveness.rs`).
- The hook already lists the scratch dir's `*.run` records for `runs`, and under `resume-wait` reads one `metadata` per marked record (`grep -n 'fn read_run_keys\|fn marked_records' native/src/hook/stop_liveness.rs`).

## What changes

### (1) The stall bound and what it names {design-bearing} {user-facing: the entry's deliverable — an opt-in maximum age for a liveness record, past which the hook names the stall rather than holding silently}

**Not yet applied** — a new paragraph in delegation-kit/SPEC.md §The turn-end liveness hook, after the paragraph **The reader runs under a wait bound the member applies unconditionally**:

> **A record past the stall bound is named, never decided on.** `DELEGATION_KIT_STOP_STALL_AGE` is a number of seconds, `0` by default, which names nothing. Above `0`, on a `red` reading, the hook reads each `*.run` record's modification time in the listing it already takes for `runs`. It names every record older than the bound, in the log's `stalled` field and in the refusal. A record's age is the time since it was last written, and a record whose time cannot be read, or lies in the future, is not named. On every other reading no record names a live producer, so none is a stall. The bound changes no decision on any arm, under either wait-set member.

The grounds, as a bullet list under the new paragraph:

- **Why name and not allow.** A producer past the bound may be slow rather than hung, and only its writer can tell which. Allowing the turn end there would be an off switch keyed on a clock, the capped variant's class, and it would let a session leave a live producer unwatched. The refusal's subject is the live producer, and the stall is a diagnosis of it.
- **Why the record's time.** A launch record is written when its producer starts, so its age is how long the producer has run, read with no new state. The hook reads no liveness itself (**The liveness reading reuses `check-producer-liveness`**), and an age is a read of the listing, not a liveness predicate.
- **Why opt-in.** How long a producer may run is the consumer's to know: a build is minutes and a foreign turn can be the foreign run's bound. A kit default would flag one consumer's ordinary producer as stalled.
- **Why only on `red`.** On `green` no record names a live producer, so an old record there is a leftover of an exited one, which the reader already reads green. On `corrupt` and `unresolved` there is no reading for the age to qualify.

### (2) The log fields {design-bearing} {user-facing: delta 1's direction, which the log field names and places restate; the log's field set is open and readers parse it by key}

**Not yet applied** — the log line's grammar gains two fields between `runs` and `wait`:

```
… records=<n>  runs=<comma-separated run keys|->  stall_age=<seconds>  stalled=<comma-separated run keys|->  wait=<refuse|resume-wait> …
```

The field list gains two bullets after **`runs`' honest limit**:

> - **`stall_age`** — the bound the firing was taken under, `0` where none was set. The triage reads it beside `stalled`, because one append-only log spans a change of the bound, as `wait` is read for the wait set: a `stalled=-` row says nothing was past a bound only where `stall_age` is above `0`.
> - **`stalled`** — the run keys of the records past the bound, as `runs` derives its keys, sorted and comma-joined, `-` where none was or no bound was set. The triage reads it for **a hung producer holding a session**, the case a refusal row cannot tell from a working producer's. Its honest limit is `runs`': above `records=1` a named record may be one whose producer already exited, beside a live one, since the hook does not know which record the reader matched.

The ordering paragraph's sentence on `runs` gains: "`stall_age` and `stalled` follow it, the bound immediately before the set it explains, as `wait` precedes `decision`." The writer's field table in `native/src/hook/stop_liveness.rs` gains both names in that place.

### (3) The refusal names the stall {design-bearing} {user-facing: delta 1's direction, which the refusal's clause restates}

**Not yet applied** — the paragraph **The `red` and `corrupt` arms also name the record set the decision was taken over** gains a closing sentence:

> On `red` with a record past the stall bound, the refusal also names those records and the bound, says their producer may be hung, and names its exit: inspect the producer, stop it if it is hung, then delete its record once it has exited. Waiting stays the exit for a producer that is only slow.

Under `resume-wait`, a `red` turn end the completion path allows prints no refusal. Its row's `stalled` is the stall's one reader, the triage.

### (4) The knob's row and rosters {mechanical} {user-facing: delta 1's direction, which the row and the page restate}

**Not yet applied** —

- §Layout and configuration gains a row after `DELEGATION_KIT_STOP_WAIT`:

  > - `DELEGATION_KIT_STOP_STALL_AGE` — the turn-end hook's stall bound, in seconds (§The turn-end liveness hook): a record older than it is named on a `red` reading, and no decision changes. Default `0`, which names nothing. The table validator refuses a value that is not a non-negative integer at exit 2, and at the hook a malformed value declines with the operator notice, as `DELEGATION_KIT_STOP_WAIT`'s does.

- The paragraph **No knob turns the refusal off, and unwiring the hook is the valve.** gains, after the wait-set sentence: "The stall bound is not a lever: it names records and decides nothing."
- `native/src/hook/mod.rs`' declared knobs for the member gain `DELEGATION_KIT_STOP_STALL_AGE` after `DELEGATION_KIT_STOP_WAIT`, which `--emit hook-knobs` projects into docs/hooks/subagent-stop-liveness.md's generated table and into gate-sdk/gate-tests/check-hook-knobs-fresh/good/hooks/subagent-stop-liveness.md, whose good tree must stay fresh against the binary.
- `native/src/knobs/delegation_kit.rs` gains the scalar row with its default and the non-negative-integer validation, with its refusal case.
- `native/src/hook/stop_liveness.rs`' `Inputs` gains the bound, read with the other four knobs.
- docs/hooks/subagent-stop-liveness.md's prose under the table gains: "`DELEGATION_KIT_STOP_STALL_AGE`, in seconds, names a launch record older than it in the refusal and the log, so a hung producer is told from a working one; it never lets a turn end." Its **Every firing** bullet's field list gains "any records past the stall bound".
- delegation-kit/README.md's hook step names the bound beside the wait set where it names that knob, and scripts/delegation-config.knobs stays unset, the default.

### (5) The cases {design-bearing}

**Not yet applied** — §The turn-end liveness hook's stub-driven lane paragraph gains the stall cases:

> It takes the stall bound on both sides. Under a bound, a `red` reading over two records, one written before the bound and one after it, names the old one's key in `stalled`, beside `stall_age` and in the refusal, and the decision is the one the same firing takes with no bound. A `green` reading over an old record names nothing. Under `resume-wait` an allowed `red` names the old record in the row. With the bound `0` every row reads `stall_age=0 stalled=-`.

The arity cases cover the two new fields as they do every field. The case ages a record by writing its modification time into the past through the same floor program the usage tests spawn for it, or by handing the firing its clock, a choice for the build.

## Producers and consumers

- **The stall reading.** Producer: the hook, on a `red` reading under a bound above `0`, from the record listing it takes for `runs` and one `metadata` per record (delta 1). The enabling configuration is the consumer's knob file setting a bound, which a consumer whose producers have a known ceiling, a foreign turn's timeout say, sets. Consumers: the `stalled` field and the refusal (deltas 2 and 3).
- **`stall_age`.** Producer: the hook, from the knob (delta 2). Consumer: the close-stage triage, at the close-surface drain, reading whether a `stalled=-` row was taken under a bound.
- **`stalled`.** Producer: the hook (delta 2). Consumer: the close-stage triage at the same transition, reading for a hung producer holding a session.
- **The stall clause of the refusal.** Producer: the `red` refusal arm, under either wait-set member, where a record is past the bound (delta 3). Consumer: the refused session, which reads its stderr as the blocking reason and decides whether to wait or to inspect and stop its producer.
- **`DELEGATION_KIT_STOP_STALL_AGE`.** Producer: the consumer's knob file. Consumers: the hook's inputs (delta 1), the table validator, the member's declared knobs and so `--emit hook-knobs` and `check-hook-knobs-fresh`, and `--emit knob-values` (delta 4).
- **Point 2, roster-holding readers.** The knob lands in the member's declared knobs, which the generated hook page, its gate's good fixture and `docs/llms-full.txt`, which projects that page, roster; in the knob table and its validator; in the README's hook step and in §Layout and configuration (delta 4). The fields land in the field table, the grammar and the field list (delta 2). Roster probe: `git grep -n -l -e 'DELEGATION_KIT_STOP_WAIT' -e 'decision=refuse'` over the tracked tree less `docs/posts/`.
- **Point 5, narrowing.** None. The bound narrows no decision, and the line's field set is open, so a reader parsing by key meets two fields it ignores (**The record's field set is OPEN**). The real-reader lane's expectations name fields by key and a subset of them (`grep -n 'want ' scripts/gate-tests/subagent-stop-reader.test.sh`), so they hold unchanged.
- **Point 6, every member.** The naming ranges over the records of a `red` reading's set, each named or not by its own age (delta 1).

## Existing sections updated

Roster probe: `git grep -n -l -e 'DELEGATION_KIT_STOP_WAIT' -e 'decision=refuse'` over the tracked tree, less `docs/posts/`.

- delegation-kit/SPEC.md §The turn-end liveness hook — the stall paragraph (delta 1), the grammar, the field list and the ordering paragraph (delta 2), the record-set refusal paragraph (delta 3), the no-knob paragraph (delta 4) and the stub-lane paragraph (delta 5).
- delegation-kit/SPEC.md §Layout and configuration — the knob row (delta 4).
- delegation-kit/README.md — the hook step (delta 4).
- docs/hooks/subagent-stop-liveness.md — the generated table, the prose under it and the **Every firing** bullet (delta 4).
- gate-sdk/gate-tests/check-hook-knobs-fresh/good/hooks/subagent-stop-liveness.md — the fixture's generated table (delta 4).
- gate-sdk/gate-tests/check-hook-knobs-fresh/bad/hooks/subagent-stop-liveness.md and its expect.txt — unchanged unless the gate's first-difference line moves: the stale `DELEGATION_KIT_STOP_WAIT` row stays the first line differing when a row is added after it, which the fixture suite's run settles. <!-- update-target-exempt: a stale table stays stale when a knob is added -->
- native/src/hook/mod.rs — the declared knobs (delta 4).
- native/src/hook/stop_liveness.rs — `Inputs`, the stall reading, the field table, the refusal and the cases (deltas 1, 2, 3, 4 and 5).
- native/src/knobs/delegation_kit.rs — the row and its validation (delta 4).
- native/src/emit/installer_smoke/user.rs, native/tests/hook_knobs.rs, native/tests/hook_tree_free.rs — unchanged: each asserts `decision=refuse` by substring, and none rosters the knob set or the field set. <!-- update-target-exempt: no knob or field roster is held there -->
- scripts/gate-tests/subagent-stop-reader.test.sh — unchanged: its expectations name a subset of fields by key. <!-- update-target-exempt: subset-by-key expectations hold over an open field set -->
- scripts/delegation-config.knobs — unchanged: this tree keeps the default. <!-- update-target-exempt: the default is this tree's binding -->
- docs/delegation-kit/SPEC.md, docs/delegation-kit/README.md, docs/llms-full.txt — the generated projections (all deltas).

## Retired spellings

- None — the change adds a knob and two log fields, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the hook page's sentence and the README step carry the knob's shape, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — `scripts/gate-tests/subagent-stop-reader.test.sh` green, and one firing of this repo's wired hook under a small bound, over a record naming an always-alive PID written before it, refuses and names the record's key in `stalled` and in its message.
- [ ] **Entry moved** — `liveness-record-wait-bound` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
