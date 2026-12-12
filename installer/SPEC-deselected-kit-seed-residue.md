# SPEC amendment: deselected-kit-seed-residue

Pairs `deselected-kit-seed-residue`. A kit's create-once seeds outlive its deselection. After `update --without-kit evidence-kit`, the outside-the-selection note offers `git rm -r evidence-kit/`. Following it leaves the seeded `.workflow/validate-baseline.txt`, whose contract header cites `evidence-kit/SPEC.md`, and `check-spec-pointer` reds on the missing target. This amendment has the note name each seed the deselected kit wrote that is still on disk, and put those paths in the remedy it offers. A seed whose kit directory is already gone is named by a second note.

**Direction (queue entry):** the outside-the-selection note names each seed the deselected kit wrote, or the run retires an unedited one; spec settles which, `init` never deleting being the standing contract (installer/SPEC.md §Selecting kits and gates). Settled here: the note names them. Retiring a seed would make `init` delete a file, against that contract and against *Why a note, not a refusal*: the adopter may keep a seed it has grown, such as a workflow-state file holding its stamps, after dropping the kit that seeded it.

**What the tree does today**, each bullet with the probe that settled it:

- The red. In a scratch repository holding a seeded `.workflow/validate-baseline.txt` and no `evidence-kit/` directory, `check-spec-pointer` exits 1 with `target file not found: evidence-kit/SPEC.md`. With the directory present it is clean. Probe: a scratch repository run through `--scratch-run` and journaled at this stage.
- The note lists kit directories alone, and its help names `git rm -r <kit>/`. Probe: `grep -n "fn outside_listing" -A22 native/src/installer/init.rs`.
- A kit's seeds are read off the kit alone by `recipe::plan`, the seed plan over the empty tree. evidence-kit plans its two manifests, lifecycle-kit its workflow-state file, and doctrine-kit its block in the agent file. gate-sdk plans `msg-patterns.list`, but gate-sdk is never outside a selection. Probe: `grep -n "fn plan\|fn seed_in" -A3 native/src/installer/recipe.rs`, then the `seed_in` match arms.
- A seed `init` wrote carries a `files` row, and the row leaves when the file leaves the tree. Probe: installer/SPEC.md §What init seeds (*recorded unclaimed*) and §Selecting kits and gates (*a row it carries leaves when the file leaves the tree*).
- The queue file is seeded from a template over the whole selected kit set and keyed on its readers, never on one kit. Probe: installer/SPEC.md §What init seeds, *The queue file, the agent file and evidence-kit's manifest and baseline are keyed so, each on its own readers, whatever kit ships them*.

## What changes

### (1) The outside-the-selection note names each seed the kit wrote {design-bearing} {user-facing: the queue entry's direction, the outside-the-selection note naming each seed the deselected kit wrote, `init` never deleting}

**Not yet applied.** In installer/SPEC.md §Selecting kits and gates, the paragraph "**A kit directory outside the selection is named.**" is re-phrased. Its lead sentence and the heading are unchanged. The sentences from "Each line is the indented `<kit>/`" to "since `init` never deletes." become:

> Each line is the indented `<kit>/`, followed by `(removed by --without-kit)` where the recorded selection carries that removal. Beneath it, a further-indented `seeded <path>` line names each seed of the kit's plan (§What init seeds) that is on disk and carries a `files` row, so the run knows `init` wrote it. doctrine-kit's line is `seeded the doctrine block in <agent file>`, where the agent file the battery resolves (§What init seeds) carries the block's markers. A path a selected kit's plan also names is not listed. A `help:` line closes the list with the two remedies: `--with-kit <kit>` for each directory, which selects it, or `git rm -r <kit>/` followed by each listed seed path, since `init` never deletes. Where a block is listed, the help adds deleting it between its markers. A seed cites its kit, so removing the directory and keeping the seed leaves a reference nothing resolves.

A new paragraph follows the bullet *Why a note, not a refusal*:

> **A seed whose kit directory is gone is named too.** A seed of a payload kit outside the selection, whose directory is not on disk, that is on disk and carries a `files` row (for the block, the agent file's), is listed under the heading `<n> seed(s) on disk from kits outside the selection:`. Each line is the indented `<path> (<kit>)`, or `the doctrine block in <agent file> (doctrine-kit)`. A `help:` line names `--with-kit <kit>` for each kit, or `git rm` of each path and deleting the block. It is a note on the same terms and range as the one above, and follows it.
>
> - **Why only a recorded seed.** A file at a seed's path with no `files` row is one `init` never wrote, so it is the adopter's own and cites nothing of the kit's.
> - **Honest limit:** the queue file is seeded for its readers and not for one kit, so it is never listed. lifecycle-kit's agent-file block is written by that kit's own arm, never by `init`, so it is no seed and is not listed.

Under `--personal`, the seed lines print and the help is unchanged, offering `--with-kit` alone.

`native/src/installer/init.rs` widens `outside_selection` to return each kit with its listed seeds, read through `recipe::plan` and the prior manifest's `files` rows, and widens `outside_listing` to print them and the second note.

### (2) The cases {mechanical}

**Not yet applied.**

- A unit test beside `outside_listing`'s in `native/src/installer/init.rs` covers the new lines. A kit with two listed seeds prints both under its line, and the help's `git rm -r` names the directory and then both paths. A kit whose directory is gone prints under the second heading. The personal help is unchanged.
- A new arm of the installer consumer smoke (installer/SPEC.md §The consumer smoke), in a module of `native/src/emit/installer_smoke/` beside `queue_seed`, carries the end-to-end case, because it needs the real payload: `native/tests/seed_census.rs` is a census over this tree and `native/tests/installer_commit.rs`'s scratch package holds one toy kit. The arm reads off the package a payload kit whose seed plan names a path a `--with-kit` install of it records, and names no kit literally. The package ships one, and finding none is a named failure. It runs `update --without-kit` for that kit and asserts the note names each seed path. It then runs the help's `git rm`, commits, and asserts the battery's `check-spec-pointer` is clean. A re-run after `git rm -r <kit>/` alone prints each path under the second heading. §The consumer smoke gains a paragraph for it in the shape of its neighbours, each assertion a named failure.

## The seam

The note, its heading, its lines and the seed set read off `recipe::plan` are kit mechanism, installer-owned. Whether an adopter keeps or removes a seed is the adopter's. No path outside the seed plans enters the SPEC.

## Producers and consumers

- **The seed lines.** Producer: `init` and `update` at every run reaching the plan, `--dry-run` and `--personal` included, where a payload kit outside the selection has a recorded seed on disk. Its enabling configuration is a `--without-kit` or narrowing profile move over a tree that installed that kit, which any adopter dropping a kit makes. Consumer: the adopter, who reads the remedy.
- **The second note.** Producer: the same runs, for a recorded seed whose kit directory is gone. Consumer: the adopter.
- **Point 2, roster-holding readers.** The note's text is read by `outside_listing`'s unit test, the init tests that assert it and the selection arm's `names_outside` in `native/src/emit/installer_smoke/moves.rs`. That reader matches the kit's `<kit>/` line and the `--with-kit` help line, so the lines the note gains leave it unchanged. Probe: `git grep -n "outside the selection" -- native/src native/tests`. The release note for v0.63.0 quotes the old heading as history, and history is not re-written.
- **Point 5, narrowing.** None: the note only gains lines, and the run's exit is unchanged.
- **Point 6, every member of the corpus.** Each deselected kit's seed is listed or excluded by a stated rule: no `files` row, not on disk, also planned by a selected kit, or the queue file.
- **Fields.** None added to the manifest.

## Existing sections updated

Roster probe: `git grep -n -e "outside the selection" -e "git rm -r" -- installer/SPEC.md installer/README.md docs/install.md docs/maintenance.md`, run over those files.

- `installer/SPEC.md` §Selecting kits and gates, the outside-the-selection paragraph and the new one after *Why a note, not a refusal* (delta 1).
- `native/src/installer/init.rs` (deltas 1 and 2).
- `installer/SPEC.md` §The consumer smoke, the new arm's paragraph, and the arm's module under `native/src/emit/installer_smoke/` (delta 2).
- `.workflow/release-declarations.md`: a Behavior changes bullet led by `init` and `update`, with its Problem: and Probe: fields (delta 1).
- `docs/installer/SPEC.md`, the generated mirror (delta 1).

## Retired spellings

- None — the heading `<n> kit director(y|ies) on disk outside the selection:` and its lines keep their text; the note only gains lines.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** each `help:` line names its remedies and carries no grounds.
- [ ] **Merged with no information lost:** §Selecting kits and gates reads as one document with the seed lines in it.
- [ ] **Amendment deleted:** this file is removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `deselected-kit-seed-residue` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
