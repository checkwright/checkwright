# SPEC amendment: one fence scratch per run, and each member's bytes written

Amends **canon-kit/SPEC.md** §check-fence-run and **gate-sdk/SPEC.md** §run-gates and §check-kit-roots-dialect for queue entry `battery-write-cost`.

One battery on this tree writes 1,058,721,792 bytes. `check-fence-run` writes 1,035,898,880 of them, 98 %: it copies the tracked tree and the binary once per marked doc. Both figures are the kernel's block count for the reaped children, read once on 2026-12-23 with `check-crate-arms` answered from its cache.

**Stage decisions:**

- **The restore rebuilds the scratch's git directory.** A fence can commit, set a config key or write an exclude file, so `git reset` and `git clean` over the fence's own git directory restore less than they appear to.
- **The restore compares contents, never file times.** A same-size edit within the clock's grain passes a time comparison.
- **The count is read when the runner reaps the member**, from `wait4`'s resource usage. The entry proposed the process's own accounting file; the kernel refuses that file for an exited child that is not yet reaped, tried on Linux 6.18.
- **Linux alone writes the file.** macOS counts block operations of no stated size, and Windows counts through a job object the runner does not make. An estimate under the same label would mislead.
- **No KPI row and no limit.** The file answers one question, asked rarely: which member is worth moving off the device.

**Always-loaded cost:** none.

## What changes

### (1) One scratch per run, restored before each doc {design-bearing}

canon-kit/SPEC.md §check-fence-run, **The run**, item 1's "**One scratch per doc**" reads "**One scratch per run**", and the item gains (**Not yet applied**):

> It is restored before every doc after the first, so no doc sees another's files or git state. The seed's git directory is kept beside the scratch, where no fence stands. A restore:
>
> 1. removes the scratch's git directory and makes a new one that borrows the kept one's objects, with `HEAD` at the seed;
> 2. reads the seed into a fresh index and compares every file's content with it, so an unchanged file is not written again;
> 3. resets what differs, and removes every other file, ignored files and nested repositories included;
> 4. places the binary again only where its bytes differ, and makes item 4's `HOME` anew.
>
> A restore that fails removes the scratch and builds a new one. **Honest limit:** git records the execute bit alone, so another permission bit a fence changes stays changed for the next doc.

Item 5 reads "**The scratch and the kept git directory are removed on every exit path.**" In **The nesting marker**, "how many fence scratches deep a run sits" stands. The clean line still counts scratches, which reads 1 where anything ran, or more where a restore fell back.

The scratch comes from §Consumer smoke's builder unchanged. The restore is this gate's own function: `--run-config-variant` resets and cleans in place, and its variants change no git state.

### (2) The runner keeps each member's bytes written {design-bearing} {user-facing: the queue entry's deliverable, adopter ask accepted by the lead, 2026-12-22}

gate-sdk/SPEC.md §run-gates gains after **The timings file is not a contended writer** (**Not yet applied**):

> - **The bytes each member wrote** go to `<tmp-dir>/gate-writes.txt` on Linux, under the timings file's condition, order and grammar: `<gate> <bytes>` per line and `TOTAL` last. Read it to find the member whose scratch is worth moving with `GATE_SDK_RUN_SCRATCH_DIR`. The number is what the kernel charged the member and every descendant it waited for, taken as the runner reaps it. It is **bytes written, not device writes**: a file removed before the kernel flushed it is counted and may never reach the device. A write to a memory filesystem counts nothing, so a run whose scratch lies on one reads near zero. A descendant that outlives its parent is not counted. No other host writes the file.

The bullet on `GATE_SDK_RUN_SCRATCH_DIR` in §Layout and configuration gains one sentence: "On Linux `gate-writes.txt` names the members that write the most (§run-gates)." A member skipped or never started has no row, as in the timings file.

The runner's Linux wait takes the resource usage in the call that reaps the child. Both the plain wait and the stop path reap, so both carry it.

### (3) The kit-roots gate's scratch is a private temporary {mechanical}

gate-sdk/SPEC.md §check-kit-roots-dialect. "The gate vendors a kit tree twice under `GATE_SDK_TMP_DIR`" reads (**Not yet applied**) "The gate vendors a kit tree twice under its private temp dir (§run-gates)". The Config paragraph's first sentence, "`GATE_SDK_TMP_DIR` is the scratch base, shared with §upgrade-smoke so one value repoints both", is removed, and the knob leaves the gate's declared-knob row in `native/src/gates/mod.rs`.

The base is `proc::temp_base`. The vendorings are an anonymous temporary, private by §run-gates' own rule. They then follow `GATE_SDK_RUN_SCRATCH_DIR`, and the gate's cases stop leaving a scratch directory with an ignore file in both fixture trees.

### (4) Cases and the declaration {mechanical}

- The crate's unit tests hold the restore. One doc's fence edits a tracked file, deletes one, adds an ignored one, commits, sets a config key and writes an exclude rule; the next doc's fence checks that each is gone. A second case breaks the restore and expects a new scratch. A third expects one scratch for two docs.
- `gate-tests/check-fence-run/good/` gains a second marked doc whose fence fails where the first one's file is present.
- The runner's file is held by unit tests of its rows, its `TOTAL` and its condition. The count itself depends on the filesystem under the test, so no test asserts a value.
- `.workflow/release-declarations.md`: the file and the fence gate's new scratch rule, each in the section its class takes.

## Producers and consumers

- **`gate-writes.txt`.** Producer: the runner's own reap, on an unfiltered Linux run. Consumer: whoever chooses a run-scratch base, through the sentence at the knob. No gate and no KPI reads it.
- **The restore.** Producer: a doc that follows another. Consumer: that doc's fences. A trial over this tree restored every content and the execute bits after such changes, and wrote 1.7 MB where nothing had changed, 9.8 MB with `docs/` deleted, in 0.3 seconds. That a whole run then stays under a tenth of today's bytes is inferred.
- **A doc that relied on a fresh path.** The scratch's path no longer changes between docs. `git grep -l fence-runnable` names the marked docs, and the battery that lands this delta runs them all.
- **No narrowed corpus.** The marked fences, the static pass and the red conditions stay as they are.

## Existing sections updated

- `canon-kit/SPEC.md` §check-fence-run (delta 1).
- `gate-sdk/SPEC.md` §run-gates and §Layout and configuration's `GATE_SDK_RUN_SCRATCH_DIR` row (delta 2), §check-kit-roots-dialect (delta 3).
- `canon-kit/README.md` and `gate-sdk/README.md`, where they describe the gate, the runner's files or the knob (deltas 1, 2).
- `.workflow/release-declarations.md` (delta 4).
- `docs/canon-kit/SPEC.md`, `docs/gate-sdk/SPEC.md` and the other generated mirrors and catalogs that `docs/generated-projections.md` lists (all deltas).

This lands after `scratch-repo-git-locators`, which edits the same scratch builder.

## Retired spellings

- `One scratch per doc` — prose (delta 1)
- `is the scratch base, shared with §upgrade-smoke` — prose (delta 3)

## Definition of Done

- [ ] A battery's `gate-writes.txt` on this tree shows `check-fence-run` below a tenth of 1,035,898,880 bytes, and the reading is named in the closing commit.
- [ ] No case of `check-kit-roots-dialect` leaves a file in its fixture tree.
- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds.
- [ ] **Merged with no information lost** — the sections are re-phrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Removals propagated** — each retired spelling is gone from the tree.
- [ ] **Gaps filed** — cross-component gaps found during the work are filed.
- [ ] The queue entry moved to Done in a stage before the drain stage.
