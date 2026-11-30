# SPEC amendment: foreign-run-post-turn

Pairs `foreign-run-post-turn-command`. A caller that tags what a turn starts by its run key, a container mounting the tree or a scheduler job, can stop it today only after the call returns, and by then a one-shot clone, or a resumable open's after a failure, is gone. An adopter engine asks for a configured command, of the spend extractor's and the usage producer's kind, that runs after every spawned turn and before the tree is read or removed, given the run directory and the key. This amendment adds that command as the knob `DELEGATION_KIT_FOREIGN_POST_TURN_CMD` and fixes its place in the turn: after the group stop that `foreign-run-group-kill` adds, and before the shape check. The kit owns only the ordering; what the command stops is the consumer's.

**What the tree does today**, each bullet with the probe that settled it:

- After the spawn, a clone run checks the shape and writes the patch. It then runs the extractor. On a failure it removes the clone and only then runs the failed-turn usage producer; on a one-shot `OK` it removes the clone; on a resumable `OK` it records the session. A refusal runs the extractor and keeps the clone (`grep -n 'shape(\|spend(\|remove_dir_all\|after_failed_turn' native/src/emit/foreign_run.rs`, lines 1050 to 1092).
- A resumed turn runs the shape check, the patch, the extractor and, on a failure, the producer. A refusal removes `session.txt` (same probe, lines 1261 to 1281).
- A workspace run takes its second walk, runs the extractor and a third walk, then the failed-turn producer and a walk after it (same probe, lines 914 to 925).
- No configured command runs between the adapter's exit and the shape check: the knob table rows `DELEGATION_KIT_FOREIGN_*` name no such command (`grep -n 'DELEGATION_KIT_FOREIGN' native/src/knobs/delegation_kit.rs`).
- The extractor substitutes `@RUN_DIR@` and nothing else, and its failure notice is `<arm>: spend: <adapter>: <why>` on standard error (`grep -n 'fn spend' -A9 native/src/emit/foreign_run.rs`; `grep -n 'RUN_DIR_TOKEN' native/src/emit/foreign_run.rs`).

## What changes

### (1) The post-turn command and its knob {design-bearing} {user-facing: the entry's calibration direction (lead, 2026-11-30) — the command before the shape check, and an explicit `@KEY@` token over one derived from the run directory}

**Not yet applied** — a new paragraph in delegation-kit/SPEC.md §The foreign-vendor run, before **The spend extractor reads what a turn cost**:

> **The post-turn command stops what the caller tagged.** Where `DELEGATION_KIT_FOREIGN_POST_TURN_CMD` configures one for the adapter, it runs after every spawned turn of an open or a resume, whether the turn ends `OK`, `REFUSED` or `FAILED`, a timeout and a lost status included. It runs before anything reads or removes the tree: the shape check, the patch, the extractor and the cleanup. It is spawned with no shell from the toplevel, with `@RUN_DIR@` the run's absolute directory and `@KEY@` the run's key. It is bounded by `DELEGATION_KIT_FOREIGN_TIMEOUT`, and its standard output and standard error are discarded. Nothing runs it where no turn was spawned: a pre-spawn failure, a spawn that never started, the `--budget` form and `--close`.
>
> It is fail-soft on the extractor's terms. A non-zero exit, a spawn failure, the bound's expiry or a failed wait leaves the verdict, its exit and every field as the turn left them, and the arm prints one line on its standard error, `<arm>: post-turn: <adapter>: <why>`.
>
> It writes nothing in the clone or the workspace. A write there is read as the turn's: the shape check reads it as `audit wrote` or folds it into the sweep's patch, and a workspace's second walk reads it as `workspace wrote`.

A new row in §Layout and configuration, after `DELEGATION_KIT_FOREIGN_SPEND_CMD`:

> - `DELEGATION_KIT_FOREIGN_POST_TURN_CMD` — each foreign adapter's post-turn command (§The foreign-vendor run): indexed `<adapter>=<word>` elements read as the adapter table's are, one argv per adapter. A word containing `@RUN_DIR@` has the turn's run directory substituted, absolute, and one containing `@KEY@` the run's key. Default empty, which runs nothing. A malformed element and an adapter `DELEGATION_KIT_FOREIGN_ADAPTERS` does not configure are each refused at validation. It is a **command knob** on `DELEGATION_KIT_REFRESH_CMD`'s terms, run from the toplevel. The kit ships none, since what a turn starts and how it is tagged are the consumer's.

- **Why before the shape check and not only before the cleanup.** The shape check, the patch and a workspace's second walk all read the tree. A container or job the turn started may still be writing into it until the caller stops it. Run first, the command makes every read see a tree nothing of the turn is still writing, and the cleanup comes after the reads anyway.
- **Why `@KEY@` explicitly.** The caller tagged its work by the key, and deriving it from the run directory's last component would bind every consumer to the scratch layout. The key is one path component already (§The foreign-vendor run), so it substitutes as it was given.
- **Why fail-soft.** The turn's outcome is settled by the adapter's exit and the shape check. A cleanup that failed is the caller's to retry by key after the call, so failing a finished turn over it would make the cleanup outrank the work. The notice exists because a silent failure would leave the caller believing its work was stopped.
- **Why a post-turn write reads as the turn's.** The command runs in the window where the turn's own late writes land, and no walk can tell the two apart. Charging the write to the turn keeps the reads as they are; the obligation to write nothing is the consumer's.
- **Why not on an interrupt.** An interrupted arm ends by its signal before any turn-end step (§The foreign-vendor run, **The stop**), and the caller that interrupted it already holds the key to stop by.

### (2) The turn's order {design-bearing} {user-facing: the dispatch's agreed order (lead, 2026-11-30) — the adapter's exit, the group stop, the post-turn command, the shape check and patch, then the cleanup}

**Not yet applied** — step 3 of §The foreign-vendor run, **The shape**, opens "Checked after every spawn that started and its post-turn command, …". The extractor paragraph's "It runs after the shape check, a sweep's patch write included," becomes "It runs after the post-turn command and the shape check, a sweep's patch write included,". A sentence closes **The post-turn command** paragraph:

> A turn's ends therefore run in one order. On a clone: the adapter's exit, the group's stop, the post-turn command, the shape check and the patch, the extractor, then on a failure the usage producer, and last the clone's removal or the session's record. On a workspace: the adapter's exit, the stop, the post-turn command, the second walk, the extractor and its walk, then on a failure the producer and its walk.

The failed-turn producer moves ahead of the clone's removal, so the order holds every consumer command inside the turn rather than after its tree is gone. It is handed the run directory, which holds the clone as `tree/` until the removal, as a resumed turn's producer already finds it.

The act depends on whether `foreign-run-group-kill` has landed. Where it has, as the set record orders, the command follows **The stop**, which stops the command's own group in turn, and **The stop**'s list of programs gains "the post-turn command". Where it has not, the command follows the adapter's exit, and its bound kills its own process as the producer's does.

`wall_ms`'s list of what it never times gains "the post-turn command".

- **Why the producer moves.** It puts every consumer command inside the turn, ahead of the last step, so the order states one rule rather than an exception, and a one-shot turn's producer reads the run directory as a resumed turn's does. What it gains is the clone under `tree/`.

### (3) The resumed turn {mechanical}

**Not yet applied** — §Resuming a session's sentence "**The shape** check runs against `refs.txt` from the open" opens "After the post-turn command, **the shape** check runs against `refs.txt` from the open". So a resume runs the command where an open does, the clone being kept on every outcome but `--close`.

### (4) The limit that leaves the group {mechanical}

**Not yet applied** — where `foreign-run-group-kill` has landed, the last sentence of its limit **What leaves the group**, "Stopping it is the caller's, by whatever key it tagged it with.", becomes "Stopping it is the caller's, by the key it tagged it with: in the post-turn command, or after the call." Where it has not, the limit **The kill**'s sentence "A program the adapter started may outlive it" gains ", until the post-turn command or the caller stops it by its key".

### (5) The knob's rosters and the help {mechanical} {user-facing: delta 1's direction, which the rows and help restate}

**Not yet applied** —

- §The foreign-vendor run's declared knob list gains `DELEGATION_KIT_FOREIGN_POST_TURN_CMD` after `DELEGATION_KIT_FOREIGN_SPEND_CMD`, and so does `foreign_run::KNOBS`.
- `native/src/knobs/delegation_kit.rs` gains the indexed row and the table validation `DELEGATION_KIT_FOREIGN_SPEND_CMD` has, with its refusal cases.
- delegation-kit/templates/delegation-config.knobs gains two commented rows after the extractor's, with a `spec:` line: `<adapter>=<program>` and `<adapter>=@KEY@`.
- `native/src/runner.rs`' `--foreign-run` help gains, after the extractor's sentence: "An adapter DELEGATION_KIT_FOREIGN_POST_TURN_CMD gives a command runs it after every spawned turn, before the clone is read or removed, with @RUN_DIR@ and @KEY@."
- gate-sdk/SPEC.md §The non-gate arm's spawn list: the network spawners' clause "each of which also spawns a consumer's `DELEGATION_KIT_FOREIGN_USAGE_CMD` and `DELEGATION_KIT_FOREIGN_SPEND_CMD` where set" names `DELEGATION_KIT_FOREIGN_POST_TURN_CMD` with them, and the per-arm sentence "and after each spawned turn whatever `DELEGATION_KIT_FOREIGN_SPEND_CMD` names for it" becomes "and after each spawned turn whatever `DELEGATION_KIT_FOREIGN_POST_TURN_CMD` and `DELEGATION_KIT_FOREIGN_SPEND_CMD` name for it".

### (6) The rows that hold the order {design-bearing}

**Not yet applied** — §Testing's foreign-vendor list gains:

> - the post-turn command: a stub command recording its `@RUN_DIR@` and `@KEY@` and whether the clone exists runs once after an `OK`, a `REFUSED`, a `FAILED` exit and a timeout of a one-shot open, finding the clone each time, and once after a resumed turn. It runs after the stop, finding a writer the adapter backgrounded already gone; before the extractor, whose output names the command's marker in the run directory; and before a failed turn's producer, which finds a one-shot clone still in the run directory. It does not run on a pre-spawn failure, a spawn that never started, `--budget` or `--close`. A command exiting non-zero leaves the line unchanged and prints the `post-turn` notice. A command writing into an audit's clone turns the run `REFUSED`, and one writing into a workspace reads as `workspace wrote`.

The validator's rows gain the malformed and unconfigured-adapter cases.

## Producers and consumers

- **The post-turn command's run.** Producer: each foreign arm, after every spawned turn, where the knob configures the adapter (deltas 1 and 2). The enabling configuration is the consumer's overlay, as the extractor's is: an adopter engine that tags a turn's container by key sets it. Consumer: the consumer's command, through its argv and the two tokens. What it stops is the caller's own, through the key.
- **`DELEGATION_KIT_FOREIGN_POST_TURN_CMD`.** Producer: the consumer's knob file. Consumers: both arms' turn ends (delta 1), the table validator, the arm's declared knob roster, `foreign_run::KNOBS` and `--emit knob-values` (delta 5).
- **`@RUN_DIR@` and `@KEY@`.** Producer: the arm's substitution into the command's words (delta 1). Consumer: the command. `@RUN_DIR@` is the token the extractor reads already, so no new token grammar is minted beside `@KEY@`.
- **The `post-turn` notice.** Producer: the arm, on the command's failure (delta 1). Consumer: the caller reading standard error, as for the `spend` notice. The line is unchanged, so nothing that parses it moves.
- **The order.** Producer: each arm's turn end (delta 2). Consumers: the shape check, the patch, the walks, the extractor, the producer and the cleanup, each reading a tree the command has run before. The failed-turn producer's move ahead of the clone's removal adds the clone to what its run directory holds (delta 2, point 5).
- **Point 2, roster-holding readers.** The knob lands in the declared knob list, `foreign_run::KNOBS`, the knob table, the template, the help and gate-sdk's spawn list (delta 5). Roster probe: `git grep -n -l 'FOREIGN_SPEND_CMD'` over the tracked tree, which names every surface that rosters the extractor's knob, the post-turn command's twin. `delegation-kit/README.md`'s arm block carries no knob, so it does not move.
- **Point 5, narrowing.** None. A consumer with no element meets the arm as before, the producer's move aside: a failed one-shot turn's producer now finds `tree/` in its run directory, which it never found there. Its red condition is a producer that walks the whole run directory and reads `tree/` as content. Probe for this tree's producers: `git grep -n 'FOREIGN_USAGE_CMD' -- scripts delegation-kit/templates`, which names the commented template rows alone, the gitignored overlay being outside it.
- **Point 6, every member.** The obligation "runs after every spawned turn" ranges over the arms' spawned-turn ends: the open's clone run, its workspace run and the resumed turn. Each takes the command at the place delta 2 names, and delta 3 names the resume's.

## Existing sections updated

Roster probe: `git grep -n -l -e 'FOREIGN_SPEND_CMD' -e 'after the shape check' -e 'runs after every spawned turn'` over the tracked tree, less `docs/posts/`.

- delegation-kit/SPEC.md §The foreign-vendor run — the new post-turn paragraph, step 3's opening, the extractor's order sentence, `wall_ms`'s list and the declared knob list (deltas 1, 2 and 5). Where `foreign-run-group-kill` has landed, **The stop**'s program list and the limit **What leaves the group**; else the limit **The kill** (deltas 2 and 4).
- delegation-kit/SPEC.md §A caller-given workspace — unchanged: its extractor and producer walks stand, and delta 2's workspace order is stated in §The foreign-vendor run. <!-- update-target-exempt: the walks it states are unchanged; the order sentence lives in the run section -->
- delegation-kit/SPEC.md §Resuming a session — the shape sentence (delta 3).
- delegation-kit/SPEC.md §Layout and configuration — the knob row (delta 1).
- delegation-kit/SPEC.md §Testing — the post-turn bullet (delta 6).
- delegation-kit/templates/delegation-config.knobs — the commented rows (delta 5).
- gate-sdk/SPEC.md §The non-gate arm — the network spawner clause and the per-arm spawn sentence (delta 5).
- native/src/emit/foreign_run.rs — the command's run in `foreign_run`, the workspace run and `foreign_resume`, the producer's move, `KNOBS` and the rows (deltas 1, 2, 3, 5 and 6).
- native/src/knobs/delegation_kit.rs — the row and its validation (delta 5).
- native/src/runner.rs — the help sentence (delta 5).
- docs/delegation-kit/SPEC.md, docs/gate-sdk/SPEC.md — the generated mirrors (all deltas).

## Retired spellings

- None — the change adds a knob, a token and an order step, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help sentence and the template rows carry the command's shape, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one live `--foreign-run` on an adapter this repo's overlay configures, with a post-turn command writing its tokens into the run directory, prints its line and leaves the command's record naming the run's key.
- [ ] **Entry moved** — `foreign-run-post-turn-command` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
