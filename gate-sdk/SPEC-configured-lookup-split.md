# SPEC amendment: configured-lookup-split

Pairs `read-configured-lookup-split`. §Output contract states how an optional configured file's failed lookup is read, but not how a required one's is. Each site improvises. `exit::read_configured` and `Fault::reading` test `Path::is_file`, so an unsearchable parent or a link loop reads as absent, at 2. `--emit term-overlap`'s operand read and the lexicon read split on the error kind, so a path under a regular file reads as input, at 3. This amendment rules one reading and matches every required-file site to it.

**Direction (queue entry):** a ruling sentence in §Output contract for the required split's failed lookup, saying which errors read as absent and which as input. Both helpers and `read_operand` then match on `std::fs::metadata`. The unit tests cover a file behind an unsearchable directory, skipped where the account reads past permissions, and one under a regular file.

**What the tree does today**, each bullet with the probe that settled it:

- `Fault::reading` classifies by `path.is_file()`, and `read_configured` refuses at 2 whenever `!p.is_file()`. `is_file` is false on any metadata error, so a permission or loop failure reads as absent. Probe: `grep -n 'pub fn reading' -A3 native/src/exit.rs`; `grep -n 'pub fn read_configured' -A7 native/src/exit.rs`.
- `read_operand` in `native/src/emit/term_overlap.rs` refuses `NotFound` and a non-file at 2, and reads every other error as input at 3. That includes `NotADirectory`, so an operand under a regular file is 3. `lexicon::read_one` splits the same way over `symlink_metadata`. Probe: `grep -n 'fn read_operand' -A10 native/src/emit/term_overlap.rs`; `grep -n 'fn read_one' -A10 native/src/lexicon.rs`.
- check-tree-terms' `own_files` tests `is_file` for `GATE_SDK_TREE_TERMS_PATTERN_FILES`, so it is a third site of the first reading. Probe: `grep -n 'fn own_files' -A15 native/src/gates/tree_terms.rs`.
- §Output contract's *A configured file splits on whether it is there* paragraph names the optional arm's lookup failure ("a lookup that fails other than as not-found") and is silent on the required arm's. Probe: `grep -n 'lookup that fails' gate-sdk/SPEC.md`.
- 48 files outside `native/src/exit.rs` call one of the two helpers. All of them move with the helpers, and one branches on the result's kind (Point 5). Probe: `grep -rln 'read_configured(\|Fault::reading(' native/src --include=*.rs | grep -v exit.rs | wc -l`. The queue entry records that no outside reader is known to branch on 2 against 3.
- All five sites are released: `read_configured`, `read_operand` and `read_one` exist at v0.69.0. Probe: `git show v0.69.0:native/src/exit.rs | grep -c 'fn read_configured'`; `git show v0.69.0:native/src/emit/term_overlap.rs | grep -c 'fn read_operand'`.

## What changes

### (1) The required arm's failed lookup, ruled {design-bearing} {user-facing: moves two exit classes, a required file behind an unsearchable directory or a loop from 2 to 3, and one under a regular file from 3 to 2}

**Decision (spec stage, confirmed by the lead at align, 2026-12-05, lead decision, not a ruling):** a lookup that says the path names nothing reads as absent. Not-found says so, and so does not-a-directory: no file can stand under a regular file. Any other failed lookup reads as input, because the path may name a file the tool cannot reach. Permission, a loop and an I/O error are such failures. The optional arm keeps its sentence. Its not-a-directory case stays input, because the queue entry's scope is the required arm, and the optional arm's reading is ruled and released.

**Not yet applied.** In gate-sdk/SPEC.md §Output contract, *A configured file splits on whether it is there*, the sentence "Where the file is required, no regular file at the path is an operand naming something absent, refused at 2, a directory or a dangling link included." reads:

> Where the file is required, no regular file at the path is an operand naming something absent, refused at 2, a directory or a dangling link included. So is a path whose lookup fails as not-found or as not-a-directory, one under a regular file. A lookup that fails any other way, behind an unsearchable directory or through a link loop, is input at 3, since a file may stand there unreached.

The paragraph's last helper sentence reads: "`exit::read_configured` makes the required split in one place, and `Fault::reading` classifies a read error a site raised itself by the same lookup."

In `native/src/exit.rs`, one private classifier matches `std::fs::metadata`:

- `Err` of kind `NotFound`, or on unix one whose `raw_os_error()` is `libc::ENOTDIR`, is absent. The kind `NotADirectory` postdates the crate's `rust-version`, so the classifier spells it as `proc::reaped_already` spells `ECHILD`;
- any other `Err` is input;
- `Ok` with a non-file is absent;
- `Ok` with a file is present.

`read_configured` and `Fault::reading` both read it. `read_operand` in `native/src/emit/term_overlap.rs` and `own_files` in `native/src/gates/tree_terms.rs` call it in place of their own tests. In `native/src/lexicon.rs`, `read_one` reads a not-a-directory failure through the same spelling as its missing case and keeps its `symlink_metadata` lookup, which the link refusal needs.

**The sibling unit.** `lexicon-linked-parent-read` (Technical Debt) also edits `read_one`. It refuses a lexicon whose named path passes through a linked parent. This amendment changes what `read_one`'s lookup failure reads as, and adds no link test. The sibling adds a linked-parent refusal and changes no failure's reading. The two touch different decisions of the one function, and whichever lands second keeps the other's change.

### (2) The cases {mechanical}

**Not yet applied.**

- `native/src/exit.rs`' tests, for `read_configured` and `Fault::reading`, use a file under a regular file and a file behind a directory with its search bit cleared. The first is `Kind::Refused` and the second `Kind::Input`. The unsearchable case skips and says so where the account reads past permissions (a root account), or on a host with no unix permission bits.
- `native/src/emit/term_overlap.rs`' tests: an operand under a regular file is refused. `gate-sdk/gate-tests/check-tree-terms.test.sh` keeps its `overlap-unsearchable-operand` case at 3 and gains an `overlap-operand-under-file` case at 2.
- `native/src/lexicon.rs`' tests: a lexicon named under a regular file is refused as missing.
- The under-a-regular-file cases above are unix-gated, since the not-a-directory spelling is.
- `native/src/gates/tree_terms.rs`' tests: a `GATE_SDK_TREE_TERMS_PATTERN_FILES` entry under a regular file is refused, and one behind an unsearchable directory is input.

### (3) The declarations {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains one bullet under *Behavior changes*, **required configured files**. A required configured file whose lookup fails other than as absent, behind an unsearchable directory or a link loop, now exits 3, as input. One named under a regular file now exits 2, as absent, for `--emit term-overlap`'s operands and a named lexicon among the rest. Nothing is to be done, since both classes fail closed (gate-sdk/SPEC.md §Output contract). No pass becomes a failure, so no break is declared.

## Producers and consumers

- **The required-lookup classifier.** Producer: the one classifier in `native/src/exit.rs`. Consumers: `read_configured` and `Fault::reading`, with the 48 calling files behind them; `read_operand`; `own_files`; and `read_one`'s missing arm by the same rule.
- **Point 2.** No name is minted.
- **Point 5.** The refusal-versus-input split moves for two lookup failures. Red condition: no exit turns from 0 to non-zero or back, and the class of a fail-closed exit moves between 2 and 3. One in-tree reader branches on the kind: `registry_of` in `native/src/runner.rs` prints its gate-name steer for a refused registry under an explicit gates directory, so an unsearchable gates directory, now input, loses a steer it never earned, and one under a regular file keeps it. Every `--json` arm's error document names the kind word, `refused` or `input`, so the same two failures change that word with the status. Probe: `grep -rn 'Kind::Refused' native/src/runner.rs`; `grep -rn 'error_document' native/src`. No reader outside the tree is known.
- **Point 6.** No corpus member is newly obliged.
- **The optional arm.** `read_optional` and every optional-file reader are unchanged.

## Existing sections updated

Roster probe: `git grep -n -e 'splits on whether it is there' -e 'by the same test' -- gate-sdk/SPEC.md docs/gate-sdk/SPEC.md native/src`, run over those paths.

- gate-sdk/SPEC.md §Output contract: the required arm's sentence and the helper sentence (delta 1).
- `native/src/exit.rs`, `native/src/emit/term_overlap.rs`, `native/src/gates/tree_terms.rs`, `native/src/lexicon.rs` (deltas 1, 2).
- `gate-sdk/gate-tests/check-tree-terms.test.sh` (delta 2).
- `.workflow/release-declarations.md` (delta 3).
- The generated projection `docs/gate-sdk/SPEC.md`, regenerated by the command `docs/generated-projections.md` rosters (delta 1).

## Retired spellings

- None — no name is retired, and the helper sentence's "by the same test" is prose, not a name.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for the classifier and its callers.
- [ ] **Instruction surfaces: instruction only:** each refusal and input message keeps its wording, and none gains grounds.
- [ ] **Merged with no information lost:** §Output contract states both arms' failed lookups once.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `read-configured-lookup-split` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
