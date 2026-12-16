# SPEC amendment — merging two branches that each moved a ceiling

Two branches that each grew a governed surface conflict in the ceiling file, and the surface ratchet says nothing about resolving it. Taking the larger row is the obvious rule and the wrong one, since a file both sides grew can exceed both rows. Adopters that merge branches each made up a rule of their own.

**The rule is the writer the kit already ships (stage decision, not a ruling).** `--emit always-loaded --ceiling` writes every row from the merged tree and never reads the old file, so it resolves the conflict whatever the file holds, conflict markers included. Run on real merges in a scratch clone of this tree:

- Both sides grew one file by different amounts. The ceiling file conflicted, and the gate reported growth over either side's row. The re-stamp wrote the summed size, with the same rows from our side, from their side and from the conflicted file.
- Both sides grew one file by the same amount. The two rows were equal, so the ceiling file merged with no conflict, and the gate still reported growth. A rule for conflicts alone misses this case.
- Each side grew a different file, on neighbouring rows. The ceiling file conflicted though no governed file had.
- One side held a row 500 code points above its file. The re-stamp set it to the file's size.

**Refused: a growth-only merge arm.** It would take each side's row change and add them, keeping a row deliberately set above its file. What it protects does not last: the next ordinary re-stamp, in any growing commit or at close, drops the same slack. So the arm would add a second writer to keep a state the first one ends.

## What changes

### (1) The surface ratchet states the merge rule {mechanical} {user-facing: the 2026-12-16 lead lean on this unit, the documented re-stamp over a new arm}

context-kit/SPEC.md §The surface ratchet gains a bullet after **Writers** (**Not yet applied**):

> - **Merging:** resolve the governed files first, then re-stamp the merged tree with `--ceiling` and commit the ceiling file in the merge. The writer reads no old row, so either side of a conflict, or the file with its markers in, gives the same rows. Never take the larger row: a file both sides grew can exceed both. Run the gate after a merge with no conflict too, since two equal growths leave equal rows and one file above them. The re-stamp prices every governed file at its merged size, so it takes in any growth the resolution added and drops any row set above its file, as every re-stamp does. Both show in the merge commit's diff of the ceiling file.

### (2) The gate's test holds the writer to it {mechanical}

`context-kit/gate-tests/check-surface-ratchet.test.sh` gains two cases (**Not yet applied**): a ceiling file holding conflict markers is refused by the gate at exit 3, and `--ceiling` over that file exits 0 and writes what it writes over a well-formed one. No code changes: the writer behaves so today, and nothing holds it there.

## Producers and consumers

- **Producers.** The merging session runs the writer. No new writer, knob or row form exists.
- **Consumers.** The gate reads the rows, and the close-stage growth walk reads the file's history. A merge commit's rows are ordinary rows to both.
- **Red on narrowing.** None: the rule narrows no check. A merge left un-stamped reds on the gate as it does today.
- **Release surface.** Documentation of shipped behaviour. No verdict moves.

## Existing sections updated

Read off `git grep -n 'surface ratchet\|--ceiling' -- '*.md'`, posts and generated text aside. The meter's `--ceiling` item, the knob roster and the close steps state the writer and point here, so they stand:

- `context-kit/SPEC.md` §The surface ratchet — delta 1.
- `context-kit/gate-tests/check-surface-ratchet.test.sh` — delta 2.
- `docs/context-kit/SPEC.md` — delta 1, by regenerating the mirror.

## Retired spellings

- None — one bullet and two test cases are added.

## Definition of Done

- [ ] The bullet is merged into §The surface ratchet and every **Not yet applied** marker is gone.
- [ ] The two cases pass, and the second fails when the writer is made to read the old file.
- [ ] The battery is green, and so is context-kit's fixture suite.
- [ ] The Done move lands at a stage before the drain stage.
