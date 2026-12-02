# SPEC amendment: tree-terms-range

Pairs `tree-terms-range-mode`. `check-tree-terms` reads the tracked tree at the tip, so a term that a commit adds and a later commit removes never meets it. The commit-message range mode covers messages only. This amendment gives `check-tree-terms` the same `--range <range>` mode, judging the lines each commit in the range adds. An adopter's engine can then run the one pattern and term set over diffs.

**What the tree does today**, each bullet with the probe that settled it:

- `check-tree-terms` takes `[<scan-root>] [<pattern-file>…]` and enumerates `git ls-files`. It has no range arm (`grep -n range native/src/gates/tree_terms.rs` prints nothing).
- The range plumbing is `range_value` and `read_range` in `native/src/gates/commit_msg.rs`, both `pub(super)`. `range_value` refuses an absent value and a leading `-` at exit 2, and `read_range` resolves the range through `git rev-list --reverse`. `check-commit-subject` already reuses both (`grep -n 'commit_msg::' native/src/gates/commit_subject.rs`).
- This repo's `gates` job runs the range mode for `check-commit-msg` and `check-commit-subject` over each push's commits (`.github/workflows/gates.yml`, the step *commit messages over the pushed range*).

## What changes

### (1) The range mode {design-bearing} {user-facing: the entry's adopter ask, a `--range` arm on the tree-terms reader over added lines}

**Not yet applied** — §check-tree-terms gains a paragraph after *The record is*:

> **`--range <range> [<pattern-file>…]` judges the lines each commit in a range adds.** The value is refused and resolved as §check-commit-msg's range mode refuses and resolves it, and an empty range is a clean skip, `(not applicable: 0 commits in <range>)`. Each commit is diffed against its first parent with renames detected, so a moved file's unchanged lines are not added lines. A root commit is diffed against the empty tree. Every `+` line of a text hunk is judged by the tip scan's rule, through the same patterns, terms and ids. A path the tip scan would skip, a pruned directory or a self-exempt list, is skipped here too. The record is `<short-sha>:<path>:<line>: [<ID>]`, where `<line>` is the line's number in that commit's version of the file. It never prints the line, the same redaction the tip scan applies.
>
> - **Why per commit, not the range's net diff.** A net diff drops a term that one commit adds and a later one removes, which is the case the mode exists for.
> - **A binary change carries no lines.** It is skipped and counted in the clean line, `<k> binary change(s) unread`. The tip scan reads a binary at the tip.
> - **A merge commit's own lines are not read.** Its diff against the first parent repeats the merged branch's commits, which the range already holds. **Honest limit:** a line written only in a merge's conflict resolution is not judged.
> - **The help names the rewrite**, from the function §check-commit-msg exports, since the commits already exist. The exit contract is that mode's.

The section's invariant sentence gains *and, in the range mode, no line a commit in the range adds*.

### (2) The reader {design-bearing}

**Not yet applied** — `native/src/gates/tree_terms.rs` dispatches `--range` as `commit_msg.rs` does. It reuses `range_value` and `read_range`, the commit list, whose message field the reader leaves unread, and reads each commit's diff with one `git diff-tree -p -U0 -M --no-color --root <commit>` spawn. A hunk header `@@ … +<start>[,<n>] @@` sets the line counter, and `Binary files … differ` counts a binary change. The pattern set is compiled once for the run, the tip scan's split. The per-path filter (prune dirs, the self-exempt set) is the tip scan's, factored into one function both modes call.

### (3) This repo binds the mode {mechanical}

**Not yet applied** — the `gates` job's range step adds `check-tree-terms` to its loop, and the step's name and `# spec:` line name the added lines beside the messages. §check-commit-msg's paragraph *This repo binds the mode in its `gates` job* names the third gate.

### (4) The cases {mechanical}

**Not yet applied** — `gate-sdk/gate-tests/commit-msg-range.test.sh` gains the tree-terms cases over its scratch repository. The cases are a term added and removed inside the range, which reds with the adding commit's sha and the line, and a renamed file carrying no new line, which is clean. A pruned path carrying a term is also clean, and so is a binary change, counted. The empty range is a clean skip, and a leading `-` refuses at 2. Unit tests hold the hunk-header line counting, including the `+<start>` form with no count.

## Producers and consumers

- **The range record.** Producer: `check-tree-terms --range` (deltas 1 and 2). Consumers: a CI log, here the `gates` job (delta 3), and an adopter's engine running the one-gate form `bash gate-sdk/bin/run-gates.sh --only check-tree-terms -- --range <range>`.
- **The binary count.** Producer: the reader (delta 2). Consumer: the clean line, read by the person running the mode.
- **Point 2, roster-holding readers.** The range-mode prose in §check-commit-msg names its members, and this amendment widens that roster (delta 3). Roster probe: `git grep -n -e '--range' -- gate-sdk/SPEC.md .github/workflows`.
- **Point 5, narrowing.** None: the tip scan is unchanged, and the mode adds a corpus.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §check-tree-terms — the range paragraph and the widened invariant (delta 1).
- `gate-sdk/SPEC.md` §check-commit-msg — the binding paragraph names the third gate (delta 3). The range-mode sentences that name the mode's members are widened with it: the opening that says it judges every commit message, `Both gates print it from the one function`, and `It covers the two members that judge a message alone` (delta 3).
- `native/src/gates/tree_terms.rs` — the range arm and the shared path filter (delta 2), the unit tests (delta 4).
- `.github/workflows/gates.yml` — the range step's loop (delta 3).
- `gate-sdk/gate-tests/commit-msg-range.test.sh` — the tree-terms cases (delta 4).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — the mode is an addition, and the step's old name is no tracked spelling a reader cites.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help names the rewrite and never the matched text.
- [ ] **Merged with no information lost** — the range paragraph re-phrases nothing §check-commit-msg owns; it cites it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's `gates` job runs the third gate over its range green.
- [ ] **Entry moved** — `tree-terms-range-mode` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
