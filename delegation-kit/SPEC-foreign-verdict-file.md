# SPEC amendment: foreign verdict file

Pairs `foreign-run-verdict-line`. `--foreign-run` and `--foreign-resume` print their verdict line on standard output alone, so a caller that died mid-turn cannot tell `OK` from `REFUSED` or `FAILED` afterwards, though the run directory's report survives. This amendment writes the same line to `verdict.txt` in the run directory, atomically and before the line prints, cleared and rotated with the other returns.

**What the tree does today**, each bullet with the probe that settled it:

- Each arm prints its line at one site and writes it nowhere. Probe: `grep -n 'println!("{}", v.line)' native/src/emit/foreign_run.rs`, two hits, `run` and `resume`; `grep -n "verdict.txt\|result.line" native/src/emit/foreign_run.rs`, none.
- The returns clear at one point, `clear_returns`, after the occupied-key checks, and a resume rotates the previous turn's report and standard error before its spawn. Probe: `grep -n "fn clear_returns\|clear_returns(\|\"{}.{}.txt\"\|rename" native/src/emit/foreign_run.rs`.
- A one-shot `OK` and a one-shot `FAILED` leave the same files, so the directory alone does not tell them apart: both remove the clone and keep `report.txt` and `stderr.txt`. Probe: the two `remove_dir_all(&tree)` sites before `run.failed` and `run.line("OK", 0)` in `foreign_run`.
- The crate has a sibling-and-rename writer. Probe: `grep -n "pub fn write_atomically" native/src/install.rs`.

**Why a file and not a `--forget` verb.** The entry offers both, the verb only for the clearing. The returns already clear on the key's next free run, so a file joining them needs no verb, no arm-table row and no front-end case.

**Why the file is written only by a command that cleared or rotated the returns.** A command refused before that point, an occupied key or a paused window, leaves the previous command's evidence in place by design, and a verdict overwriting it would name a command whose report is not the one beside it. So the file in a run directory is always the verdict of the report beside it, and a turn that died after the rotation leaves none: the state is unknown, as the line contract already says of a death.

## What changes

### (1) The verdict file {design-bearing} {user-facing: the entry's deliverable as filed from an adopter ask — the exact stdout line written atomically to a fixed file in the run directory before the clone's removal, cleared with the other returns on the key's next run}

**Not yet applied.** delegation-kit/SPEC.md §The foreign-vendor run, **What returns, and how it lands.**, gains a bullet after `report.txt`'s:

> - `verdict.txt` holds the line the arm prints, the same bytes and its newline, so a caller that lost standard output reads the verdict from the run directory. The arm writes it to a sibling name and renames it into place before it removes the clone and before it prints. `--foreign-run` writes it for every line it prints once it has cleared the key's returns, and it is cleared with them. `--foreign-resume` writes it for every line it prints once it has rotated the previous turn's returns, rotating `verdict.txt` to `verdict.<n>.txt` with them, and `--close` writes nothing to it, since it clears and rotates nothing and keeps every report. A command that stops before that point writes nothing, so the file is always the verdict of the report beside it, and a turn that died after the rotation leaves none.

§Resuming a session's rotation sentence re-phrases to: "Then, before the spawn, the previous turn's `report.txt`, `stderr.txt` and `verdict.txt` move to `report.<n>.txt`, `stderr.<n>.txt` and `verdict.<n>.txt`, `<n>` the turn they came from, so every turn's return survives."

§The line contract's sentence "the caller reads its run directory or stops by key" re-phrases to: "the caller reads its run directory, where no `verdict.txt` stands for that command, or stops by key." It gains, after the version rule's bullets:

> - **Why a file holding the line moves no version.** It adds no field, value or verdict word: a reader of the file splits and versions it as the printed line.

In code, `native/src/emit/foreign_run.rs`:

- One writer, beside `render`, writes the rendered line through `install::write_atomically`, the crate's sibling-and-rename write, and every path named above calls it before its clone removal. The one-shot `OK`, the `FAILED` after a spawn and the not-resumable closure compute their line before `remove_dir_all(&tree)` rather than after it.
- `clear_returns` lists `verdict.txt`, and its rotated-name loop gains the `verdict.` stem beside `report.` and `stderr.`; the resume rotation moves it. The writer runs at each `Verdict` construction after `clear_returns`, the workspace path's sites (`in_workspace`) included, which have no clone to remove, and not only before the clone's removal.
- Unit cases: a one-shot `OK` and a one-shot `FAILED` leave files that differ only in `verdict.txt`'s word; an occupied-key refusal and a paused resume leave the earlier `verdict.txt` byte-identical; a resumed turn rotates it; `--close` leaves `verdict.txt` byte-identical; the file's bytes equal the printed line.

### (2) The test-plan paragraph and the release declaration {mechanical}

**Not yet applied.**

- delegation-kit/SPEC.md §Testing's foreign-vendor-run paragraph gains the unit cases delta 1 names, in its own voice.
- `native/tests/foreign_stop.rs` gains one case: a turn stopped by its key after the rotation leaves no `verdict.txt`.
- `.workflow/release-declarations.md` gains, under Behavior changes: **`--foreign-run`, `--foreign-resume`** — the verdict line is also written to `verdict.txt` in the run directory. Problem: a caller that died mid-turn could not tell `OK` from `FAILED` afterwards. Probe: `ls <GATE_SDK_TMP_DIR>/foreign/<key>/`; a `verdict.txt` there holds the last command's line, and none means the state is unknown.

## Producers and consumers

- **`verdict.txt`.** Producer: the two arms, at the points delta 1 names. Consumers: a caller that lost standard output, a dispatcher resuming after a restart, and a consumer's post-turn command or extractor, which may read it through `@RUN_DIR@` once a turn's line is final. Cleared by `clear_returns`, rotated by the resume (delta 1).
- **Point 2.** The goldens under `docs/contracts/foreign-run/v1/` hold the line, which does not move; no golden is added, since the file's bytes are the rendered line the goldens already pin.
- **Point 5.** No corpus narrows.

## Existing sections updated

Roster probe: `grep -n "report.txt\|report.<n>.txt\|reads its run directory" delegation-kit/SPEC.md`; `grep -rn "report.txt" lifecycle-kit/templates delegation-kit/templates`, no hit, so no instruction surface lists the run directory's files.

- `delegation-kit/SPEC.md` §The foreign-vendor run, §Resuming a session, §The line contract (delta 1) and §Testing (delta 2).
- `native/src/emit/foreign_run.rs` (delta 1).
- `native/tests/foreign_stop.rs`, `.workflow/release-declarations.md` (delta 2).
- `.workflow/surface-ceiling.txt`, re-stamped with the growth it ratchets (all deltas).
- `docs/delegation-kit/SPEC.md`, `docs/llms-full.txt` (all deltas).

## Retired spellings

- None — no delta retires a spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for `verdict.txt`.
- [ ] **Instruction surfaces: instruction only** — none touched.
- [ ] **Merged with no information lost** — the run directory's returns read as one list with the file among them.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
