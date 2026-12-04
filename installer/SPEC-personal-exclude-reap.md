# SPEC amendment: personal-exclude-reap

Pairs `personal-exclude-orphan-reap`. A personal install writes its block into the clone's `info/exclude`, which every worktree of the clone reads. Its blocks can outlive the install. Suppose an `uninstall` keeps an edited file, and the adopter then deletes that file and `checkwright.lock` by hand. The next `uninstall` refuses for want of a manifest and leaves the block hiding a path that no record owns. A removed worktree's block is dropped only as a side effect of another worktree's write or removal of its own block, so a clone in which no install runs again keeps the block. This amendment lets a lock-less `uninstall` remove its own worktree's block and reap the blocks of removed worktrees. It also states on the install page that the block is shared.

**Direction (queue entry; the lead leans to the reap):** the shared block is stated in docs/install.md. An `uninstall` with no lock removes its own worktree's block when nothing is left to keep, and blocks naming removed worktrees are reapable, with a case for each. The reap is chosen over a per-worktree `core.excludesFile` set in `config.worktree`. That route would shadow a user's global excludes file and would need the `extensions.worktreeConfig` extension.

**What the tree does today**, each bullet with the probe that settled it:

- Git keeps one exclude file per clone. In a linked worktree, `git rev-parse --git-path info/exclude` names the common directory's `info/exclude`, with `extensions.worktreeConfig` set or not. Probe: a scratch clone with one linked worktree on this seat's git 2.56.1, run through `--scratch-run` and journaled at this stage.
- With no `checkwright.lock`, `uninstall` refuses at exit 2 before it reads the exclude file. Probe: `grep -n "lock_path.is_file" -A7 native/src/installer/uninstall.rs`.
- Keyed blocks of gone worktrees are dropped only by `personal::prune`, which runs after `write` or `remove` of this worktree's own block. It mutates the file, so `--dry-run` has no read-only form of it. Probe: `grep -n "prune(&e, &wt)" native/src/installer/personal.rs`.
- installer/SPEC.md §The personal install's honest limits already say one worktree's install hides the same paths in the others. docs/install.md does not. Probe: `grep -n "info/exclude" docs/install.md`.

## What changes

### (1) A lock-less `uninstall` removes its own block when nothing is left to keep, and reaps gone worktrees' blocks {design-bearing} {user-facing: the queue entry's direction, an uninstall with no lock removing its own worktree's block when nothing is left to keep and gone worktrees' blocks reapable}

**Not yet applied.** In installer/SPEC.md §uninstall, the manifest precondition becomes:

> - a manifest present with a schema this build knows, else a refusal naming `init`. A personal block beside no lock is the one exception (below);

A new paragraph follows the placed-hooks paragraph:

> **With no lock, a personal install's blocks are still this verb's to remove.** The block is a personal install's record of being personal (§The personal install), so it can outlive the lock. For example, an `uninstall` that kept an edited file leaves the block over that file. If the adopter then deletes the file and the lock, the block hides a path no record owns. Where no `checkwright.lock` exists and the exclude file holds any worktree's personal block, `uninstall` first holds this worktree's markers to pairing, as the block step does. Then it:
>
> - removes this worktree's block when every path the block lists is absent from the worktree, since nothing is then left to keep. A block with a listed path still present is left in place and named;
> - drops every keyed block whose worktree git no longer records, with the prune §The personal install describes, and names and leaves a block whose markers do not pair;
> - prints one `personal:` line for each block it removes, drops or leaves.
>
> Where it removes or drops at least one block it exits 0, staging and committing nothing. Where it removes and drops nothing, the lock-less refusal stands at exit 2, and the `personal:` lines for the blocks it left are printed first. That covers a run where the only blocks belong to live worktrees other than this one, and a run where every block it reached was left. The run touches the exclude file alone. With no lock no hooks directory, update-notice cache or other file is recorded as this installer's, so none is read or removed. The placed hooks stay in place and refuse commits for want of the binary the adopter deleted. Where `core.hooksPath` names the hooks directory, the run prints the line restoring the prior value, as §uninstall's placed-hooks paragraph describes, read from the directory's chain record. `--dry-run` follows the verb's rule: it prints the blocks it would remove, drop and leave, writes nothing and exits 0 where the real run would exit 0, and refuses where the real run would.

The line for this worktree's own block reads `personal: removed this worktree's exclude block from <exclude>`. The line for one left because a listed path remains reads `personal: left this worktree's exclude block in <exclude>: <path> still exists`. The drop and leave lines for other blocks are the prune's existing lines.

`native/src/installer/personal.rs` splits `prune` into a read-only planner, which `--dry-run` prints, and the removal. `native/src/installer/uninstall.rs` takes the branch before its lock-less refusal.

### (2) §The personal install names the second reaper {mechanical}

**Not yet applied.** In installer/SPEC.md §The personal install, *One block per worktree*'s prune sentence becomes:

> After each write or removal of its own block, and in a lock-less `uninstall`, whether or not it removes a block of its own (§uninstall), a run drops every keyed block whose directory is gone and prints a line for each.

The rest of that sentence, the unpaired block left and named, is unchanged. The closing sentence of the section's first paragraph, "Leaving a personal install is `uninstall`, then a fresh `init`", is unchanged.

### (3) The install pages state the shared block {mechanical} {user-facing: the queue entry's direction, the shared block stated in docs/install.md}

**Not yet applied.** In docs/install.md §On a project that does not adopt it, the sentence "It writes the same files untracked, lists them in this clone's `.git/info/exclude`, and commits nothing, so the project's tree and history stay as they were." gains a sentence after it:

> Every worktree of the clone reads that one file, so the listed paths are hidden in each of them.

In docs/maintenance.md, the `uninstall` paragraph gains:

> A personal install's exclude lines can outlive a deleted `checkwright.lock`. Run with no lock, `uninstall` removes this worktree's lines once no path they list remains, and those of worktrees since removed.

### (4) The cases {mechanical}

**Not yet applied.**

- A unit test in `native/src/installer/personal.rs` covers removed worktrees. In a clone whose exclude file holds the main worktree's block and two keyed blocks, one of whose worktree directories is gone, the planner names the gone block alone and the removal drops it.
- A unit test in `native/src/installer/personal.rs` covers the left block: a block listing a path that still exists is named as left, and the removal leaves it.
- The consumer smoke's personal arm (`native/src/emit/installer_smoke/personal.rs`) covers the lock-less run on a fresh consumer of its own, since the arm's final `uninstall` asserts the exclude file back at its pre-install bytes. After an `uninstall` that keeps an edited file, delete `checkwright.lock` only. A lock-less `uninstall` leaves the block, names the remaining path and exits 2. Delete the file too. A second `uninstall --dry-run` names this worktree's block and writes nothing. `uninstall` then removes the block and exits 0. A third run, with no block left, refuses for want of a lock.

## The seam

The marker grammar, the reap and its lines are kit mechanism, installer-owned. Which worktrees a clone holds, and whether an adopter deletes a manifest by hand, are the adopter's. No path, worktree name or product name enters the SPEC.

## Producers and consumers

- **The lock-less removal.** Producer: `uninstall` run where no manifest exists and the exclude file holds a personal block. Its enabling configuration is a personal install whose manifest the adopter deleted, or a clone with a removed linked worktree. Consumer: git's ignore reading, which stops hiding the paths, and the adopter, who reads the `personal:` lines.
- **The planner's output.** Producer: `personal.rs`. Consumers: `--dry-run`, which prints it, and the removal, which acts on it. Both share one reading, so the dry run and the real run cannot disagree on a block.
- **Point 2, roster-holding readers.** The marker strings are read by:
  - `is_personal`, which decides the personal mode for `init`, `prove` and `uninstall`;
  - `check`, `write`, `remove` and `prune`.

  The reap changes the file only by removing blocks, so the mode a later run reads is "personal" while any block remains, and that is unchanged. Probe: `git grep -n -e "is_personal" -e "PERSONAL_BEGIN" -- native/src`.
- **Point 5, narrowing.** The refusal narrows: a lock-less `uninstall` that used to refuse at exit 2 now exits 0 where a block was removed or dropped, and still exits 2 where it removed and dropped nothing, printing the lines for the blocks it left. No run that succeeded before starts refusing.
- **Fields.** None added.

## Existing sections updated

Roster probe: `git grep -n -e "info/exclude" -e "exclude block" -e "exclude lines" -- installer/SPEC.md docs/install.md docs/maintenance.md`, run over those three files.

- `installer/SPEC.md`:
  - §uninstall, the manifest precondition and the new paragraph (delta 1);
  - §The personal install, *One block per worktree* (delta 2);
  - §The verbs table's `uninstall` row and §uninstall's opening sentence, each of which says the verb acts on the manifest's roster and nothing else (delta 1);
  - §The consumer smoke's personal arm, its numbered steps gaining the lock-less step (delta 4).
- `native/src/installer/uninstall.rs` and `native/src/installer/personal.rs` (deltas 1 and 4).
- `native/src/emit/installer_smoke/personal.rs`, and `native/src/emit/installer_smoke/roster.rs`'s row text for the arm (delta 4).
- `docs/install.md` and `docs/maintenance.md` (delta 3). `docs/maintenance.md` is a target by addition: the roster probe does not hit it.
- `docs/llms-full.txt`, the generated projection embedding both pages, regenerated with `--emit llms --write` (delta 3).
- `.workflow/release-declarations.md`, under Behavior changes a bullet led by the bolded `uninstall` (delta 1).
- `docs/installer/SPEC.md`, the generated mirror (all deltas).

## Retired spellings

- None — no marker, verb or flag is renamed, and the prune's lines keep their text.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** each `personal:` line names the block and the exclude file, and carries no grounds.
- [ ] **Merged with no information lost:** §uninstall reads as one document with the lock-less branch in it.
- [ ] **Amendment deleted:** this file is removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `personal-exclude-orphan-reap` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
