# SPEC amendment: commit-msg-retired-names

Pairs `commit-msg-retired-names`. An own lexicon's retired names are refused in the tracked tree and pass in a commit message, so a retired word comes back through every message history keeps. This amendment gives `check-commit-msg` an opt-in arm that judges message text for an own lexicon's retired names under `TERM-RETIRED`. Each message is judged against the lexicon of the commit it follows, so the commit retiring a name may still say which name it retires.

**What the tree does today**, each bullet with the probe that settled it:

- `check-commit-msg` reads pattern files and no lexicon. Only `tree_terms.rs` and the `term-retired` and `term-overlap` arms call the lexicon reader. Probe: `grep -rln 'lexicon::' native/src`.
- The gate has three modes:
  - the hook mode, which judges a message file and prints `<file>:<line>:<text>`, then the re-issue remedy;
  - `--range`, which judges each commit's stored message and prints `<short>:<line>: pattern <n>`, never the text, then the rewrite remedy;
  - the records mode under `GATE_SDK_COMMIT_MSG_RECORDS`, which judges records of a sha and a message as the range mode does.
  - An empty pattern set is a clean skip in each mode.
  - Probe: `./native/target/release/checkwright-gates --emit md-section gate-sdk/SPEC.md "check-commit-msg"`; `grep -n 'fn run\|fn run_range\|fn run_records\|fn judge_commits' native/src/gates/commit_msg.rs`.
- `check-tree-terms`' range mode judges each commit's added lines against the lexicons as the tip names and holds them. A line that persists is caught again by the tip scan. Probe: `./native/target/release/checkwright-gates --emit md-section gate-sdk/SPEC.md "check-tree-terms"`.
- `GATE_SDK_LEXICONS` defaults empty, and this repo names `gate-sdk/templates/lexicon.list`, whose one row retires two spellings. Probe: `./native/target/release/checkwright-gates --emit knob-roster | grep LEXICONS`; `grep -n LEXICONS scripts/gate-sdk-config.knobs`.
- The descriptor arms the gate by content, on the two pattern-file knobs alone. Probe: `cat gate-sdk/checks/check-commit-msg.gate`.

## What changes

### (1) The knob `GATE_SDK_COMMIT_MSG_RETIRED` {design-bearing} {user-facing: a new opt-in knob, off by default}

**Not yet applied.** §Layout and configuration's knob roster gains:

- `GATE_SDK_COMMIT_MSG_RETIRED` (default `off`): whether §check-commit-msg judges a message for the retired names of the lexicons `GATE_SDK_LEXICONS` names. `off` judges none. `parent` judges each message against those lexicons as the commit it follows holds them: in the hook mode HEAD, and in the range mode the commit's first parent. Empty reads as `off`, and any other value refuses at exit 2 naming the knob and its two values.

The row sits after `GATE_SDK_LEXICON_EXEMPT`'s and is a static scalar in gate-sdk's knob table, and `check-commit-msg` declares it beside `GATE_SDK_LEXICONS`, which it now reads too. The roster's `GATE_SDK_LEXICONS` row names its readers, so it gains §check-commit-msg beside §check-tree-terms and `--emit term-overlap`. `GATE_SDK_TOOL_LEXICONS` and `GATE_SDK_LEXICON_EXEMPT` are not read: a tool's retired names are its own history, and a message has no path to exempt.

- **Why opt-in.** A message is the one surface where naming a retired word is often right, such as a migration's own account of what it renamed. Whether the consumer's history should refuse it is policy, so the arm ships as a selectable value with `off` among the set (*Policy-as-choice*).
- **Why `parent` and no `tip`.** Judging against the lexicon as the tip holds it would refuse the retiring commit's own message, and re-judging old history would red for every later retirement. A message is fixed at its commit, so the lexicon in force when it was written is the one that judges it. A stricter value can join the set later without changing this one.

### (2) The arm in the hook mode {design-bearing} {user-facing: under `parent`, a message naming a retired name is refused at commit}

**Not yet applied.** §check-commit-msg gains:

> **`GATE_SDK_COMMIT_MSG_RETIRED=parent` judges a message for an own lexicon's retired names.** Each path `GATE_SDK_LEXICONS` names is read as HEAD holds it, from the object store, and each retired name hits a message line by §The lexicon's match. A hit prints `<file>:<line>: [TERM-RETIRED] <retired name> (now <term>)`, one record per name per line, ordered by line, then folded name. The help line names writing the term in the retired name's place, and the re-issue remedy follows. A hook mode prints the record on the committing machine, as it prints a pattern hit's line.
>
> - **Why HEAD.** In the `commit-msg` hook, HEAD is the commit the new one follows, and the index already holds the new one's tree. So a commit that retires a name in the lexicon may still name it, because HEAD's lexicon has not retired it yet.
> - **Why the record names the name.** A retired name comes from a tracked lexicon, so the record publishes nothing the tree does not, on the ground `--emit term-retired` prints its row.
> - **Honest limit.** `git commit --amend` on the commit that retired a name runs with that commit as HEAD, so its own message is refused for the name it retires. Reword the message, or skip the hook once with cause.

### (3) The arm in the range mode and the records mode {design-bearing} {user-facing: under `parent`, `--range` reds a commit whose message names a name its parent's lexicon retired}

**Not yet applied.** §check-commit-msg's range-mode list gains:

> - **Under `GATE_SDK_COMMIT_MSG_RETIRED=parent`, each commit is judged against its first parent's lexicons.** Each path the knob names is read at the parent, and a root commit has none. A hit prints `<short-sha>:<line>: [TERM-RETIRED] <retired name> (now <term>)`, after the commit's pattern records, ordered as the hook mode orders them, with the rewrite remedy. The range reader yields each commit's first parent beside its message. Each parent's lexicon paths are listed with `git ls-tree -z <parent> -- <paths>`, which gives each path's mode and blob id where `git cat-file --batch` alone reads a link as a blob holding its target. The blobs are then read through one `git cat-file --batch` for the run, each distinct blob id parsed once.
> - **The records mode judges no retired name.** A record is a sha and a message, and the tree it serves may hold no history, so no parent can be read. Its clean line says so under `parent`: `retired names unjudged: records carry no parent`.

### (4) Reading a lexicon at a revision {design-bearing} {user-facing: the refusals of a lexicon read from history}

**Not yet applied.** §check-commit-msg gains, after delta 3:

> **A lexicon at a revision is read from the object store.** A path absent at the revision contributes no retired name, since the lexicon may be added later in the range. An unborn HEAD in the hook mode, the repository's first commit, holds no path and so judges none, as a root commit does in the range mode. The hook mode lists `HEAD`'s paths with the same `git ls-tree` the range mode runs per parent. A path the revision holds as a link, a tree or a submodule refuses at exit 2, naming the revision and the path, on §The lexicon's ground for refusing a link. A blob that does not parse refuses at exit 2 with §The lexicon's malformed-row line, naming the revision. A git that cannot read the object is exit 3. Under `parent` with no lexicon named, the arm reads nothing and runs no git. With one named outside a work tree, the gate refuses at exit 2, as §Output contract puts a run outside a repository.
>
> - **Honest limit: the paths are today's.** The paths come from the knob as it resolves now, so a lexicon later renamed or moved judges older messages only where its path then was the same. A range reaching a revision whose path held a link refuses, and the remedy is a narrower range.

### (5) Clean line, skip and arming {mechanical} {user-facing: the clean line counts the retired names read}

**Not yet applied.**

- Under `parent`, the empty-pattern-set skip holds only where no retired name is read either. Otherwise the clean line adds `; <n> retired name(s) read`. In the range mode `<n>` counts distinct names across the revisions read.
- The descriptor's `# armed-by: content` line keeps its two pattern-file knobs. **Honest limit:** under `parent`, with empty pattern files and a lexicon retiring a name, `doctor` names the gate disarmed while the arm judges. The content form reads files a knob names, not a knob's value, so it cannot say this.

### (6) This repo binds `parent` {mechanical} {user-facing: none, this repo's own config}

**Not yet applied.** `scripts/gate-sdk-config.knobs` sets `GATE_SDK_COMMIT_MSG_RETIRED = parent` beside `GATE_SDK_LEXICONS`, so this repo's own commits run the arm in the hook and in the `gates` job's range step.

## Producers and consumers

- **The knob.** Producer: gate-sdk's knob table and §Layout and configuration's roster. Consumers: `check-commit-msg`'s hook mode and range mode, which declare it, and `--emit knob-roster`.
- **The record `[TERM-RETIRED]` in a message.** Producers: the hook mode and the range mode. Consumers: the committing author and a CI log. The id is already reserved (§The deny-term list), so no pattern file can print it, and no SARIF or verdict-store reader changes.
- **The lexicon read at a revision.** Producer: `native/src/lexicon.rs`' grammar, applied to a blob's bytes through `lexicon::decode` then `lexicon::parse`, `decode` made public for it. Consumers: the two modes. `check-commit-subject` shares the range reader and ignores the parent it now yields.
- **Point 5.** With the knob at `off`, every mode's output, exit and git traffic are byte-identical to today's. No fixture pair's `expect.txt` changes.
- **Cases.** `commit-msg-range.test.sh` gains a scratch history in which:
  - a lexicon retires a name;
  - a message naming the name passes in the retiring commit and reds in the next, in both modes;
  - a root commit, a commit whose parent lacks the lexicon and a first commit in the hook mode pass;
  - an amend of the retiring commit reds;
  - a parent holding the path as a link refuses at 2, and a malformed parent blob refuses at 2;
  - `off`, the empty value and an unknown value behave as delta 1 states;
  - a records run under `parent` prints the unjudged clause.

  On Windows, the link case skips and declares as the lexicon link cases do.

## Existing sections updated

Roster probe: `git grep -n 'GATE_SDK_LEXICONS\|TERM-RETIRED' -- gate-sdk/SPEC.md gate-sdk/README.md scripts/gate-sdk-config.knobs`, run over the gate's surfaces.

- `gate-sdk/SPEC.md` §Layout and configuration, the knob roster: the new row and the `GATE_SDK_LEXICONS` row's readers (delta 1).
- `gate-sdk/SPEC.md` §check-commit-msg (deltas 2, 3, 4, 5). Its exit-contract bullet adds the lexicon refusals.
- `gate-sdk/SPEC.md` §The lexicon, whose opening sentence names its readers and gains §check-commit-msg (delta 2).
- `gate-sdk/SPEC.md` §check-tree-terms, the `TERM-RETIRED` bullet, which gains a pointer that the message arm is §check-commit-msg's (delta 2).
- `native/src/knobs/gate_sdk.rs`, `native/src/gates/mod.rs`'s declaration row, `native/src/gates/commit_msg.rs` and `native/src/lexicon.rs`, whose `decode` is made public (deltas 1 to 5).
- `gate-sdk/gate-tests/commit-msg-range.test.sh`, the cases under *Producers and consumers* (deltas 1 to 4).
- `scripts/gate-sdk-config.knobs` (delta 6).
- `docs/gate-sdk/SPEC.md`, the generated mirror (all deltas).
- `.workflow/release-declarations.md`: a *Knob changes* bullet for `GATE_SDK_COMMIT_MSG_RETIRED`, opt-in, with nothing to do unless the consumer wants retired names refused in messages (delta 1).

## Retired spellings

- None — a knob and an arm are added and nothing is renamed.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the sections state the arm, and its grounds sit in their *Why* bullets.
- [ ] **Merged with no information lost:** §check-commit-msg reads as one section, with the arm beside the modes it extends.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `commit-msg-retired-names` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
