# SPEC amendment: foreign-run-outbound-check

Pairs `foreign-run-outbound-check`. A `--workspace` run sends a directory the caller built to a vendor, and the kit records what it sent in `sent.txt`. The record's one named reader is the caller's outbound gate, and that gate reads it only after the call returns, when the bytes have already left. An adopter engine asks for the check to run before the spawn, so a workspace holding a file the caller must not send never reaches the vendor. This amendment adds a configured command, the **outbound check**, that runs over the record and the workspace after `sent.txt` is written and before the spawn. Its non-zero exit fails the run with nothing spawned. The kit owns only the place and the verdict; what the check refuses is the consumer's rule.

**What the tree does today**, each bullet with the probe that settled it:

- A workspace run writes `sent.txt` from the snapshot, then spawns the adapter at once. A failed spawn removes the record. No consumer command runs between the two (`grep -n 'sent.txt\|remove_file(&sent)\|spawn(&s)' native/src/emit/foreign_run.rs`, lines 979 to 1008).
- The record's paragraph names the caller's outbound gate as its reader, comparing it "with what it built", with no step before the spawn (delegation-kit/SPEC.md §A caller-given workspace, **The record of what was sent**).
- No knob names a pre-spawn command: the `DELEGATION_KIT_FOREIGN_*` rows are the adapters, the resume form, the sandbox, the session marker, the harness, the tier rows, the timeout, the grace, the usage snapshot and producer, the extractor, the post-turn command and the pause thresholds (`grep -n 'DELEGATION_KIT_FOREIGN' native/src/knobs/delegation_kit.rs`).
- The usage producer that the budget read runs is followed by a walk comparing the workspace with the snapshot, and a difference fails the run before anything is written or spawned (`grep -n 'usage producer wrote' native/src/emit/foreign_run.rs`; delegation-kit/SPEC.md §A caller-given workspace, the extractor and producer paragraph).
- The post-turn command substitutes `@RUN_DIR@` then `@KEY@` in sequence over a `display()` string (`grep -n 'RUN_DIR_TOKEN\|KEY_TOKEN' native/src/emit/foreign_run.rs`). `foreign-run-edge-defects`, active in this iteration, replaces that with one pass over raw bytes.

## What changes

### (1) The outbound check and its knob {design-bearing} {user-facing: the entry's deliverable — a knob naming each adapter's outbound check command, run after `sent.txt` is written and before the spawn, a non-zero exit failing the run pre-spawn}

**Not yet applied** — a new paragraph in delegation-kit/SPEC.md §A caller-given workspace, after **The record of what was sent** and its grounds, and that paragraph's last sentence rewritten. "Its reader is the caller's outbound gate, which compares it with what it built." becomes "Its readers are the outbound check, before the spawn, and the caller's outbound gate, which compares it with what it built." The new paragraph:

> **The outbound check refuses before anything is sent.** Where `DELEGATION_KIT_FOREIGN_OUTBOUND_CMD` configures one for the adapter, it runs after `sent.txt` is written and before the spawn, so it reads exactly the record the spawn would make true. It is spawned with no shell from the toplevel. `@RUN_DIR@` is the run's absolute directory, which holds `sent.txt`, and `@WORKSPACE@` the workspace's physical path. It is bounded by `DELEGATION_KIT_FOREIGN_TIMEOUT` and stopped as a group, and its standard output and standard error are discarded. Exit 0 lets the spawn proceed. A non-zero exit, a spawn failure, the bound's expiry or a failed wait fails the run as `FAILED (outbound: <why>)` at exit 2. `<why>` is `exited <n>`, `timeout after <n>s`, `cannot run <program>: <error>` or `cannot wait for <program>`. Nothing is spawned, `sent.txt` is removed, and the line reads as for any pre-spawn failure after the budget read: `exit=-`, `wall_ms=-`, `report=none` and `sent=none`.
>
> A walk after it compares the workspace with the snapshot. A difference is `FAILED (workspace: outbound check wrote <path>)` at exit 2, `<path>` chosen as the second walk chooses it, with nothing spawned and the record removed. A paused window never reaches it, since the budget read comes first. An interrupt while it runs ends the arm as during any group, printing no line, so no `sent=` names the record left behind.

The grounds, as a bullet list under the new paragraph:

- **Why before the spawn and after the record.** A check after the call can only report what already left. The record is the snapshot the spawn hands over, so a check reading it judges the bytes the vendor would meet, and the walk after it holds them to that.
- **Why fail-closed, where the post-turn command and the extractor are fail-soft.** Those run once the turn's outcome is settled, and failing it over a cleanup or a meter would make the accounting outrank the work. The outbound check runs while nothing has happened yet. A check that could not answer has not cleared the send, and the run is the caller's to retry.
- **Why `FAILED`, not `REFUSED`.** Exit 1 says the agent broke the run's shape, and no agent ran. A refused send is the caller's configuration judging the caller's directory, the reading exit 2 gives every caller defect.
- **Why the record is removed.** `sent.txt` says what the kit handed the vendor, and on this path it handed nothing, as on a spawn that never started.
- **Why `@WORKSPACE@`.** The record carries hashes and relative paths, and a check reading content, a secret scanner for instance, needs the bytes. The knob is one argv per adapter while the workspace changes per run, so the path is substituted.
- **Why the check's output is discarded.** The line stays one line under its contract, and the reason past the verdict word is text for a person. A check that names what it refused writes its finding where its caller reads it.

### (2) The token substitution {mechanical}

**Not yet applied** — the outbound check's words take `@RUN_DIR@` and `@WORKSPACE@` in one pass over each word's raw bytes, so a workspace path holding a token's text never re-expands, and a path that is not UTF-8 keeps its bytes. The act depends on `foreign-run-edge-defects`:

- **Where it has landed**, as the iteration's set record orders it first, the check's words go through the one-pass substitution that unit introduces for the post-turn command and the adapter, with the two tokens added to its table.
- **Where it has not**, this unit writes that one-pass substitution for the check's words alone, and moving the post-turn command and the adapter onto it stays `foreign-run-edge-defects`' act.

Either order leaves one substitution function over a token table: the later unit adopts the earlier's and writes no second.

### (3) The run's order and the exits {mechanical} {user-facing: delta 1's direction, which the order and the exit list restate}

**Not yet applied** — in delegation-kit/SPEC.md §The foreign-vendor run:

- **The stop**'s program list, "the adapter, the post-turn command, the spend extractor and the usage producer", becomes "the adapter, the outbound check, the post-turn command, the spend extractor and the usage producer". The ground bullet **Every program, the producer included.** opens "The outbound check, the post-turn command, the extractor and the producer are consumer commands".
- `wall_ms`'s list of what it never times gains "the outbound check" after "a producer".
- The exit-2 bullet's "So is a workspace that fails its shape or that a spend extractor or a usage producer wrote, or an unwritable record of what was sent." becomes "So is a workspace that fails its shape, that an outbound check refused, or that an outbound check, a spend extractor or a usage producer wrote, or an unwritable record of what was sent."

The verdict word and the exit are existing ones, and what follows the word is outside §The line contract, so the contract's version does not move.

### (4) The rosters, the knob row and the help {mechanical} {user-facing: delta 1's direction, which the rows and the help restate}

**Not yet applied** —

- §The foreign-vendor run's declared knob list gains `DELEGATION_KIT_FOREIGN_OUTBOUND_CMD` after `DELEGATION_KIT_FOREIGN_POST_TURN_CMD`, and so does `foreign_run::KNOBS`.
- §Layout and configuration gains a row after `DELEGATION_KIT_FOREIGN_POST_TURN_CMD`:

  > - `DELEGATION_KIT_FOREIGN_OUTBOUND_CMD` — each foreign adapter's outbound check (§A caller-given workspace), in the extractor's table shape and held to its validation: a word containing `@RUN_DIR@` has the run's absolute directory substituted, and one containing `@WORKSPACE@` the workspace's physical path, both in one pass. Default empty, which runs no check, and the kit ships none, since what may leave the caller's directory is the consumer's rule. A clone run never reads it. Like the extractor it is a **command knob**, spawned from the toplevel.

- `native/src/knobs/delegation_kit.rs` gains the indexed row, and the table validation `DELEGATION_KIT_FOREIGN_POST_TURN_CMD` has, with its refusal cases.
- delegation-kit/templates/delegation-config.knobs gains two commented rows after the post-turn command's, with a `spec:` line: `<adapter>=<program>` and `<adapter>=@WORKSPACE@`.
- `native/src/runner.rs`' `--foreign-run` help gains, after the post-turn sentence: "An adapter DELEGATION_KIT_FOREIGN_OUTBOUND_CMD gives a check runs it on a workspace run before the spawn, with @RUN_DIR@ and @WORKSPACE@, and its non-zero exit fails the run unsent."
- gate-sdk/SPEC.md §The non-gate arm: the network spawners' clause "each of which also spawns a consumer's `DELEGATION_KIT_FOREIGN_USAGE_CMD`, `DELEGATION_KIT_FOREIGN_POST_TURN_CMD` and `DELEGATION_KIT_FOREIGN_SPEND_CMD` where set" names `DELEGATION_KIT_FOREIGN_OUTBOUND_CMD` first among them. The per-arm sentence's "and after each spawned turn whatever `DELEGATION_KIT_FOREIGN_POST_TURN_CMD` and `DELEGATION_KIT_FOREIGN_SPEND_CMD` name for it" gains before it "before a workspace run's spawn whatever `DELEGATION_KIT_FOREIGN_OUTBOUND_CMD` names for it,".

### (5) The honest limit {mechanical}

**Not yet applied** — §The foreign-vendor run's **Honest limits** gain, after **What the record lists.**:

> - **A clone run is unchecked.** The outbound check reads a workspace run alone. A clone holds committed state the caller's own gates already judged, and the adapter's working directory there is the clone, so no record of files sent is written to check. A check that passed judges the record and the workspace's bytes, never what the vendor's program reads outside them (**What the record lists.**).

### (6) The cases {design-bearing}

**Not yet applied** — §Testing's foreign-vendor list gains:

> - the outbound check: a stub check recording its `@RUN_DIR@` and `@WORKSPACE@`, and whether `sent.txt` exists, exits 0 and the run spawns and prints `OK`. A check exiting 1 fails `FAILED (outbound: exited 1)` at exit 2, with `exit=-`, `sent=none`, no adapter spawned (its marker absent) and no `sent.txt`. A check outliving the bound fails as `timeout after <n>s`, and an unspawnable one as `cannot run`. A check writing into the workspace fails as `outbound check wrote <path>`, unspawned. A clone run with a check configured never runs it, and a paused window never reaches it. A workspace path holding `@RUN_DIR@`'s text substitutes once.

The validator's rows gain the malformed and the unconfigured-adapter cases.

## Producers and consumers

- **The outbound check's run.** Producer: the `--foreign-run` arm's workspace path, after the record is written and before the spawn, where the knob configures the adapter (delta 1). The enabling configuration is the consumer's overlay, as the extractor's is: an adopter engine that runs a secret scan or an allow-list over what it built sets it. Consumer: the consumer's command, through its argv and the two tokens (deltas 1 and 2).
- **`DELEGATION_KIT_FOREIGN_OUTBOUND_CMD`.** Producer: the consumer's knob file. Consumers: the workspace path (delta 1), the table validator, the arm's declared knob roster, `foreign_run::KNOBS` and `--emit knob-values` (delta 4).
- **`@WORKSPACE@`.** Producer: the arm's substitution into the check's words, from the resolved operand (deltas 1 and 2). Consumer: the check. `@RUN_DIR@` is the token the extractor and the post-turn command read already, so only one token is minted.
- **`FAILED (outbound: <why>)` and `outbound check wrote <path>`.** Producer: the arm, on the check's failure or its write (delta 1). Consumer: the dispatcher reading the verdict word and the exit, which are the existing `FAILED` and 2, and a person reading the reason. No reader parses the reason, which is outside the contract (§The line contract).
- **The record's removal on a refused send.** Producer: the arm (delta 1). Consumer: the caller's outbound gate, which finds `sent=none` and no record, as after a spawn that never started.
- **Point 2, roster-holding readers.** The knob lands in the declared knob list, `foreign_run::KNOBS`, the knob table, the template, the help and gate-sdk's spawn list (delta 4). Roster probe: `git grep -n -l 'FOREIGN_POST_TURN_CMD'` over the tracked tree less `docs/posts/`, which names every surface that rosters the post-turn command's knob, the outbound check's twin: delegation-kit/SPEC.md, gate-sdk/SPEC.md, the template, the two native modules and runner.rs, and the generated mirrors.
- **Point 5, narrowing.** None. A consumer with no element meets the arm as before.
- **Point 6, every member.** The obligation "runs before the spawn" ranges over the arms' spawns that send a caller's directory: the workspace run alone, since a clone run and a resumed turn spawn in a clone (delta 5).

## Existing sections updated

Roster probe: `git grep -n -l -e 'FOREIGN_POST_TURN_CMD' -e 'outbound gate' -e 'spend extractor or a usage producer wrote'` over the tracked tree, less `docs/posts/`.

- delegation-kit/SPEC.md §A caller-given workspace — the record paragraph's reader sentence and the new outbound paragraph (delta 1).
- delegation-kit/SPEC.md §The foreign-vendor run — **The stop**'s list and its ground bullet, `wall_ms`'s list, the exit-2 bullet (delta 3), the declared knob list (delta 4) and the honest limit (delta 5).
- delegation-kit/SPEC.md §Layout and configuration — the knob row (delta 4).
- delegation-kit/SPEC.md §Testing — the outbound bullet (delta 6).
- delegation-kit/templates/delegation-config.knobs — the commented rows (delta 4).
- gate-sdk/SPEC.md §The non-gate arm — the network spawner clause and the per-arm spawn sentence (delta 4).
- native/src/emit/foreign_run.rs — the check's run and walk in `in_workspace`, the substitution, `KNOBS`, the config field and the cases (deltas 1, 2, 4 and 6).
- native/src/knobs/delegation_kit.rs — the row and its validation (delta 4).
- native/src/runner.rs — the help sentence (delta 4).
- docs/delegation-kit/SPEC.md, docs/gate-sdk/SPEC.md — the generated mirrors (all deltas).

## Retired spellings

- None — the change adds a knob, a token and a pre-spawn step, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help sentence and the template rows carry the check's shape, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one live `--foreign-run --workspace` on an adapter this repo's overlay configures, with an outbound check refusing a planted file, prints `FAILED (outbound: exited 1)` and spawns nothing; with the file removed it runs.
- [ ] **Entry moved** — `foreign-run-outbound-check` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
