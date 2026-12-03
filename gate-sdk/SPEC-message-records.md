# SPEC amendment: message-records

Pairs `commit-msg-historyless-records`. The two message gates judge a hook's message file or a range git resolves. A `--run` battery over a tree with no history, or an exported tree with no `.git` of its own, therefore judges no message at all. This amendment adds a knob naming a file of message records a host writes. On a plain `--run`, both gates read the records and judge each one as the range mode judges a commit, under the width-only and trailer settings too (gate-sdk/SPEC.md §check-commit-subject, gate-sdk/SPEC-trailer-block-ban.md).

**What the tree does today**, each bullet with the probe that settled it:

- A historyless tree reads clean. `GATE_SDK_VERBOSE=1 bash gate-sdk/bin/run-gates.sh --run --only check-commit-msg` passes here with `COMMIT-MSG: clean (not applicable: no message file argument …)`. The battery hands the gate no argument in any tree, so a tree with no history reads the same skip, whatever messages its host holds.
- The range mode reads its commits through one spawn, `git rev-list --reverse --format=%x00%h%x00%B%x00 <range> --`, into a list of short sha and message that both gates judge. Probe: `grep -n rev-list native/src/gates/commit_msg.rs`.
- A verdict store keys on the tree id, the tool version and the gate set. Probe: gate-sdk/SPEC.md §run-gates, the `GATE_SDK_VERDICT_STORE` paragraph. A file outside the tree is not in that key.

## What changes

### (1) The records mode {design-bearing} {user-facing: the entry's deliverable, a knob naming a host-written file of NUL-separated sha and message records, read by both gates in a plain `--run` and reported in the range mode's redacted form}

**Not yet applied** — §check-commit-msg's no-argument sentence *A no-argument run (the whole-tree battery) is a clean skip, since the battery names no message.* is rephrased, and a paragraph follows the range mode's bullets:

> A no-argument run (the whole-tree battery) is a clean skip while `GATE_SDK_COMMIT_MSG_RECORDS` is empty, since the battery names no message.
>
> **`GATE_SDK_COMMIT_MSG_RECORDS` names a file of message records**, judged on a no-argument run by this gate and §check-commit-subject. It serves a tree with no history to judge, such as a parentless or exported one. The file is what `git log -z --format=%H%n%B <range>` writes: records separated by a NUL byte, each a sha of 4 to 64 lowercase hex digits, a line feed, then the message. A trailing NUL or line feed after the last record is allowed. The path is relative to the repository root unless it is absolute. Each record is judged exactly as the range mode judges a commit, with the same records, cut to the sha's first seven hex digits, and the same rewrite remedy. An empty file is a clean skip, `(not applicable: 0 records in <file>)`. A named file that is absent is exit 2, one present and unreadable is exit 3, and a record whose sha is malformed is exit 2, naming the record's 1-based ordinal and never its text. A message-file argument or `--range` wins over the knob, so the hook and the range mode never read it.
>
> - **Why a file the host writes.** The host holds the history the tree lacks, and `git log -z` is the one reader it already has. A host running no git can write the same bytes.
> - **Why no-argument runs only.** The battery is the one caller that names no message. A hook names its own message and a range names its commits, so neither has a gap for the records to fill.

### (2) The verdict store {mechanical}

**Not yet applied** — §run-gates' `GATE_SDK_VERDICT_STORE` paragraph adds a fifth condition to the four under which a run stores its verdict: `GATE_SDK_COMMIT_MSG_RECORDS` resolves empty. A run judging records judged messages that the tree id does not cover, so a later lookup on the same tree could return a verdict over different records.

### (3) The knob row {mechanical}

**Not yet applied** — gate-sdk's table gains `GATE_SDK_COMMIT_MSG_RECORDS`, a scalar defaulting to empty. §Layout and configuration's knob list gains its bullet after the message-pattern knobs: *`GATE_SDK_COMMIT_MSG_RECORDS` (default empty, none read): the message-records file both message gates judge on a no-argument run (§check-commit-msg).* Both gates' row lists in `native/src/gates/mod.rs` gain the name.

## The acceptance case

Adopter-confirmed, carried as asked: **in a tree with no history, `--run --only check-commit-msg`, with the knob naming a message that carries a banned pattern, yields a finding.** It rides `commit-msg-range.test.sh`, in a scratch repository with no commit, whose records file holds one record whose message carries a fixture pattern's shape. The run exits 1 with one `<short-sha>:<line>: pattern <position>` record. The same file under `--only check-commit-subject`, with a subject over a set width and the grammar `off`, reds on the width. An empty records file, a malformed sha and an absent named file pin the edges.

## Producers and consumers

- **The records file.** Producer: the host, which writes it with `git log -z --format=%H%n%B` before it exports or gates a tree, and sets the knob through its environment or knob file. Consumers: `check-commit-msg` and `check-commit-subject` on a no-argument run (delta 1).
- **The verdict store's fifth condition.** Producer: delta 2. Consumer: `--verdict-lookup`, which then finds no stored verdict for a records run.
- **Point 2, roster-holding readers.** gate-sdk's knob table and the two gates' row lists (delta 3). Probe: `git grep -n -l COMMIT_WIDTH_SPACELESS` over the tracked tree.
- **Point 5, narrowing.** The verdict store narrows: a records run stores nothing. Its reader, `--verdict-lookup`, reports no stored verdict for that tree, as it does for a selection. No existing consumer sets the knob.
- **Fields.** Each record's sha is read for the redacted record, and each message is read for the judgment.

## Existing sections updated

Roster probe: `git grep -n -e "no-argument run" -e "VERDICT_STORE" -- gate-sdk/SPEC.md` over the tracked SPEC.

- `gate-sdk/SPEC.md` §check-commit-msg — the no-argument sentence and the records paragraph (delta 1).
- `gate-sdk/SPEC.md` §check-commit-subject — its edges sentence *a no-argument run is a clean skip* gains *unless the records knob names a file (§check-commit-msg)* (delta 1).
- `gate-sdk/SPEC.md` §run-gates — the verdict store's fifth condition (delta 2).
- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 3).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- `A no-argument run (the whole-tree battery) is a clean skip, since the battery names no message` — the unconditional skip becomes conditional on the knob (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — no new instruction surface.
- [ ] **Merged with no information lost** — the no-argument sentence is rephrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `commit-msg-historyless-records` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
