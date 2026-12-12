# SPEC amendment: guard-primer

Pairs `post-compact-cold-start`. A session re-learns the shell guard's refusals after every compaction: a transcript audit found tool and hook errors two to three times as frequent in the first ten requests after a compaction, most of them shell-guard refusals the session had already met once. The brief re-arms the session at each compaction, so it carries the guard's most-hit refused forms with their allowed forms. The unit spans guard-kit, which owns the forms, and context-kit, whose brief carries them, so it is sited at the root.

**What the tree does today**, each with the probe that settled it:

- The refusals are heavy-tailed. Over this repo's transcripts, `grep -aoh 'shell-guard: [a-z][^.;—(]\{0,50\}' <transcripts> | sort | uniq -c | sort -rn` gives about 260 refusals, and the top eight classes cover about 200 of them: an expansion or assignment (97), a `sed` file read (34), a `sed` stream range (19), a backgrounded child with no liveness record (15), a bare `cat` (14), the repo-root absolute prefix (13), `cd` in a compound (11), and an `awk` line range (6).
- No arm prints the guard's correctives. Each rule builds its message inside its test function (`native/src/guard/rules/`), and `Rule` in `native/src/guard/engine.rs` carries no message field.
- The brief already runs a consumer's own arms. `CONTEXT_KIT_BRIEF_COMMANDS` elements whose first word begins `--` run as this binary's arguments (context-kit/SPEC.md §The session-context hook), and this tree binds `--usage-verdict` and `--emit consult-count` there (`scripts/context-config.knobs`).
- The audit's figures (608 compactions, the two-to-three-times rate) are the filer's. **Inferred** until delta 4's before reading.

## What changes

### (1) `--emit guard-primer` prints the most-hit refused forms with their allowed forms {design-bearing} {user-facing: the queue entry's deliverable, the guard's refused forms and their nearest allowed forms, compact}

**Not yet applied.** guard-kit/SPEC.md gains a section `## guard-primer` before `## guard-verdict`:

> `run-gates.sh --emit guard-primer` prints the shell guard's most-hit refusals as one header line, `Shell guard — refused form → allowed form:`, then one line per row, `  • <refused> → <allowed>`. Each row is keyed to the rule that refuses its form. The rows are the kit's ranking of which refusals recur. They are generic shell spellings, no project's vocabulary, and the table holds about eight so the block stays a few hundred bytes. A session meets the full corrective at the refusal itself, so a row is the short form and never a copy of the message. A consumer that wants none leaves the arm out of its brief.
>
> It is an arm-table member, `Arm::Emit`, reading no knob and exiting 0 (gate-sdk/SPEC.md §The non-gate arm).

In the crate, a `PRIMER` table of `(rule name, refused, allowed)` rows sits beside the roster in `native/src/guard/rules/mod.rs`, and the arm in `native/src/emit/` prints it. The rows, each keyed to the roster rule whose message the build finds for that class by grepping the rule modules:

| Refused | Allowed |
|---|---|
| `$VAR`, `${…}`, `$(…)`, `<(…)` or `NAME=value` | the literal value or path, inline |
| `sed -n 'A,Bp' <file>` | the Read tool with offset and limit |
| `<cmd> \| sed -n 'A,Bp'` | `<cmd> \| head -n B \| tail -n +A` |
| `<cmd> &` with no liveness record | launch it and write `.tmp/<key>.run` in the same call |
| `cat <file>` | the Read tool |
| `<repo root>/<path>` | the repo-relative path |
| `cd <dir> && <cmd>` | absolute paths, or `git -C <dir>` |
| `awk 'NR>=A' <file>` | the Read tool with offset and limit |

A unit test reds a row whose key names no roster rule.

### (2) The brief carries the primer {mechanical} {user-facing: the queue entry's deliverable, the post-compact brief carries the forms}

**Not yet applied.** In context-kit/SPEC.md §The session-context hook, step 3's **Brief commands** bullet gains, after its first sentence: "`--emit guard-primer`, guard-kit's arm, is one value it takes (guard-kit/SPEC.md §guard-primer)." This tree's `scripts/context-config.knobs` appends `CONTEXT_KIT_BRIEF_COMMANDS[] = --emit guard-primer`. The hook fires on every compaction, so the brief re-arms each one.

Where `session-brief-size` lands in the same build batch, the block is one of the brief's unfolded blocks and counts against `CONTEXT_KIT_BRIEF_BUDGET`. Where it does not, the block sits behind the queue index and the drift line in a brief this tree persists past the harness limit, so a session meets it only by opening the persisted file. Build lands this delta after that entry either way.

### (3) Tests {mechanical}

**Not yet applied.** The arm's unit test asserts the header and one line per row. `guard-kit/gate-tests/guard-primer.test.sh` runs `--emit guard-primer` through the front end and asserts exit 0, the header line and the row count.

### (4) The first-ten-request error rate, read before and after {mechanical}

**Not yet applied.** Before delta 2 lands, build measures, over this repo's top-level transcripts, the share of tool results that are errors among the first ten tool results after each compaction record, and the same share over the rest. It records the figures and the command in the delta-2 commit message. At the Done move it files, with `--emit file-gap`, a costed gap to re-run the same command after at least twenty further compactions, comparing the two readings. No arm ships for the reading: it is one comparison, and the command recorded in the commit re-runs it.

## Producers and consumers

- **The primer rows.** Producer: the `PRIMER` table, kit content. Consumer: `--emit guard-primer`. The arm-table row in `native/src/emit/mod.rs` is a roster reader: it needs the row, and `check-gate-substrate-parity` and the knob-file derivation read it with an empty knob roster.
- **The printed block.** Producer: the arm, spawned by the session-context hook as a brief command. Consumer: the session reading the brief. No program parses it.
- **The rule-name key.** Its one reader is the unit test, which ties each row to a live rule so a renamed or retired rule cannot leave a stale row.
- **The before and after figures.** Producer: build's measurement, then the filed gap. Reader: the session that re-runs the measurement.

## Existing sections updated

- `guard-kit/SPEC.md` — the new §guard-primer (delta 1).
- `guard-kit/README.md` — the arm's line in the command block beside `scan-prompts` (delta 1).
- `native/src/guard/rules/mod.rs` — the `PRIMER` table and its test (deltas 1 and 3).
- `native/src/emit/mod.rs` and a new `native/src/emit/guard_primer.rs` — the arm row and the arm (delta 1).
- `guard-kit/gate-tests/guard-primer.test.sh` — new (delta 3).
- `context-kit/SPEC.md` — §The session-context hook, step 3 (delta 2).
- `scripts/context-config.knobs` — the brief-command element (delta 2).
- `docs/guard-kit/SPEC.md` and `docs/context-kit/SPEC.md` — the on-site mirrors, regenerated with `--emit docs-mirror --write` (deltas 1 and 2).

Probe for the roster: `git grep -n 'BRIEF_COMMANDS\|emit-scan-prompts\|## guard-verdict'` over the tracked tree.

## Retired spellings

- None — no delta of this amendment retires a spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Merged with no information lost** — the merged sections read as one document, their grounds placed in their prose.
- [ ] **Amendment deleted** — this file removed on merge; none remain at the root (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `check-amendment-retired-spelling` green over the tracked tree.
- [ ] **Gaps filed** — the after-reading gap of delta 4, and any cross-component gap found during the work.
- [ ] **Entry moved** — `post-compact-cold-start` moves to Done in a stage before the drain stage, once the battery, guard-kit's and context-kit's suites and the crate tests are green and the before figure is recorded.
