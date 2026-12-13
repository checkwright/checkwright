# SPEC amendment: session-brief-budget

Pairs `session-brief-size`. The session-context brief has no size bound. Past the harness's output limit the harness persists the brief to a file and shows only its head, so every step past that head is never read. The meter misses this because it approximates the hook body with the queue index alone.

**What the tree does today**, each with the probe that settled it:

- This tree's clean-tree brief is 10089 bytes: `bash gate-sdk/bin/run-gates.sh --hook session-context </dev/null | wc -c`. The env profile's body is about 6.3KB of that (lines 34 to 145 of the output), and a dirty tree adds a whole `pub-index` per changed component.
- The harness persists a session-start output past about 10KB and shows a 2KB preview. In this machine's transcripts, `grep -aoh 'hook success: <persisted-output>\\nOutput too large ([0-9.]*KB)'` shows 10.1KB as the smallest persisted size, and every persisted brief reads `Preview (first 2KB)`. **Inferred** for the exact limit and for harness versions those transcripts never ran. Build reads the harness documentation's figure and corrects the default in delta 1 to sit under it.
- `native/src/hook/session_context.rs` `brief()` concatenates every step with no bound. `dirty_surface` prints each changed component's whole `pub-index`.
- The meter's hook body is `CONTEXT_KIT_HOOK_CMD`, whose derived default in `native/src/knobs/context_kit.rs` `hook_cmd` is `queue-index --collapse-deferred`. `scripts/context-config.knobs` binds the same argv.

## What changes

### (1) The brief keeps under a byte budget by folding its largest blocks {design-bearing} {user-facing: the queue entry's deliverable, cap the brief under the harness preview limit and summarise the pub-index when large}

**Not yet applied.** context-kit/SPEC.md §The session-context hook gains a paragraph after the steps, before **The cursor-lag rule**:

> **The brief keeps under `CONTEXT_KIT_BRIEF_BUDGET` bytes.** A brief past the harness's output limit is persisted to a file and only its head is shown, so every step past the head is paid for and never read. The member assembles every step, then folds blocks in a fixed order while the brief is over budget. Each fold replaces a body with the one line that reaches it:
>
> 1. the dirty-surface pre-run's `pub-index` bodies, folded to the changed components and one `pub-index` command line for each;
> 2. the env profile's body, folded to one line naming the file and its size;
> 3. on the close and scope stages, the full Deferred board, folded to the collapsed tally and the `queue-index` command that prints the full board.
>
> The order runs from the block a session can most cheaply fetch on demand to the one it most needs at start. At `off` nothing folds.

§Layout and configuration gains, beside `CONTEXT_KIT_SWEEP_HORIZON_HOURS`:

> - `CONTEXT_KIT_BRIEF_BUDGET` — the byte bound the session-context brief folds under (§The session-context hook): a positive integer, or `off`; default `9000`, under the limit past which the harness persists hook output.

The validator list in that section gains a `CONTEXT_KIT_BRIEF_BUDGET` that is neither a positive integer nor off.

In the crate, `native/src/knobs/context_kit.rs` gains the row `CONTEXT_KIT_BRIEF_BUDGET`, default `9000`, and its validator. `session_context.rs` declares it in its knob list, resolves it in `knobs()` and builds the brief as a sequence of blocks, each with its folded form, so `brief()` folds in the order above.

### (2) A brief still over budget names its overrun at its head {design-bearing} {user-facing: lead direction at spec: "red a brief over the limit" is this head line, since the hook never exits non-zero, and delta 5's worst-case test holds the budget at build time}

**Not yet applied.** The same paragraph continues:

> A brief still over budget after every fold prints one line directly under its opening rule: `⚠ brief <n> bytes, over its <budget> budget — the harness may show only its head; trim <block>`, where `<block>` names the largest unfolded block. The line sits inside the head the harness shows, and the member still exits 0.

### (3) The meter reads the real brief {design-bearing} {user-facing: the queue entry's deliverable, meter the hook's real output}

**Not yet applied.** In context-kit/SPEC.md §The always-loaded meter, the sentences from "The hook body is approximated" to "would recurse and inflate." become:

> The hook body is the output of the configured hook-body command (`CONTEXT_KIT_HOOK_CMD`), whose default runs the session-context hook itself. The meter spawns it with the internal mark `CHECKWRIGHT_BRIEF_METERED` in its environment, under which the hook skips the steps that recurse or act: the drift line, which runs this meter, the scratch sweep, the env re-probe and the update notice. **Honest limit:** the reading follows the cursor's stage and the dirty surface at the moment it is taken.

§Layout and configuration's `CONTEXT_KIT_HOOK_CMD` bullet reads "the command whose output is the hook body the meter counts", and its default becomes `bash <gates-dir>/run-gates.sh --hook session-context`. The default's candidate rule, its empty answer and its `--emit knob-roster` rendering stand, with the argv respelled. `hook_cmd` in `native/src/knobs/context_kit.rs` returns that argv. `session_context.rs` reads the mark and skips the four steps under it. This tree's `scripts/context-config.knobs` drops its `CONTEXT_KIT_HOOK_CMD` rows so the default applies.

### (4) The memory line in §Out of scope retires {mechanical}

**Not yet applied.** In context-kit/SPEC.md §Out of scope, the memory bullet becomes:

> - Memory **content**, by construction: the memory-off gates govern presence (the dir stays empty) and pins (the disabling keys hold). A session polluted mid-flight is caught by the tree the gates hold.

### (5) Tests {mechanical}

**Not yet applied.**

- `session_context.rs` unit tests: a brief over budget folds the pub-index first, then the profile, then the board; one still over budget carries the head line naming its largest block; `off` folds nothing.
- **The budget held at build time.** A `session_context.rs` unit test builds a worst-case tree: a dirty surface whose pub-index is large, an env profile with a long hand-authored block, a full Deferred board at a scope stage, and every brief command and footer populated. It asserts that the brief under the default budget is at most 9000 bytes and carries no head line. A fold that stops fitting reds at build time, before any session meets the overrun line.
- `native/src/knobs/context_kit.rs`: the validator refuses `0` and a word other than `off`.
- `context-kit/gate-tests/session-context-spawn.test.sh`: a scratch repository with a low budget and an env profile reads the profile folded to its one line.
- The meter's index-test case in `native/src/emit/run_index_tests.rs` keeps its `cat <file>` argv, which still stands for a consumer's own hook-body command.

## Producers and consumers

- **`CONTEXT_KIT_BRIEF_BUDGET`.** Producer: context-kit's knob table, default `9000`; a consumer's knob file overrides it. Consumer: `session_context.rs`'s fold. Roster-holding readers of the knob surface: the knob table and its validator, the derived knob roster `--emit knob-roster` (generated, so no edit), and `check-knob-citation`, which needs the SPEC row delta 1 adds.
- **The folded forms and the head line.** Producer: the hook. Consumer: the session reading the brief. No program parses the brief.
- **`CHECKWRIGHT_BRIEF_METERED`.** An internal signal, no knob, on `CHECKWRIGHT_HOOK_OBSERVED`'s precedent (gate-sdk/SPEC.md §The harness-integration arm). Producer: the meter's spawn of the hook-body command, in `native/src/emit/always_loaded.rs`. Consumer: `session_context.rs`. It also reaches a consumer's own hook-body command, which ignores it.
- **The meter's figures.** Readers: `--emit always-loaded`'s line, the baseline file written at close, and drift-kit's `kpi-always-loaded` in `native/src/emit/drift_report.rs`, which declares `CONTEXT_KIT_HOOK_CMD`. The figure rises in the next reading, about 13.4K to about 17K code points here. No gate holds the meter's figure to a bound: `check-surface-ratchet` governs files and leaves the hook body out. The first close after this lands re-stamps the baseline with `--update-baseline`.

## Existing sections updated

- `context-kit/SPEC.md` — §The session-context hook (deltas 1 and 2), §The always-loaded meter (delta 3), §Layout and configuration (deltas 1 and 3), §Out of scope (delta 4).
- `native/src/hook/session_context.rs` — knob list, `knobs()`, `brief()`, `dirty_surface`, the metered skips and tests (deltas 1, 2, 3 and 5).
- `native/src/knobs/context_kit.rs` — the budget row, its validator and `hook_cmd` (deltas 1, 3 and 5).
- `native/src/emit/always_loaded.rs` — the metered mark on the spawn (delta 3).
- `scripts/context-config.knobs` — the `CONTEXT_KIT_HOOK_CMD` rows dropped (delta 3).
- `context-kit/gate-tests/session-context-spawn.test.sh` — the fold case (delta 5).
- `docs/context-kit/SPEC.md` — the on-site mirror, regenerated with `--emit docs-mirror --write` (all deltas).
- `TASK-QUEUE.md` — the entry's deliverable quotes the memory line delta 4 drops, and leaves the tree at the entry's Done move (delta 4).

Probe for the roster: `git grep -n 'HOOK_CMD\|BRIEF_FOOTER_FILE\|no scannable surface\|never runs the session-context hook'` over the tracked tree.

## Retired spellings

- `no scannable surface` — the memory line's claim delta 4 drops (delta 4).
- `never runs the session-context hook itself` — the meter's old boundary, which delta 3 replaces (delta 3).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Merged with no information lost** — the merged sections read as one document, their grounds placed in their prose.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls context-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `check-amendment-retired-spelling` green over the tracked tree.
- [ ] **Gaps filed** — cross-component gaps found during the work filed as debt.
- [ ] **Entry moved** — `session-brief-size` moves to Done in a stage before the drain stage, once the battery, context-kit's suites and the crate tests are green and this tree's brief measures under its budget.
