# SPEC amendment: a writer that lowers a ceiling file and never raises it

Amends **canon-kit/SPEC.md** for queue entry `ceiling-lower-only-writer`, so that two branches that each lowered one file's ceiling row merge without a hand-settled conflict.

**Stage decisions:**

- **It is a non-gate arm, not a gate flag.** A gate judges and writes nothing, and `--emit md-wrap` is the precedent for a gate's remedy. So the two sections' sentences that the gate never writes the file stay true.
- **One arm serves both ceilings, its operand the gate.** The two files share one format and differ only in what is counted. The operand picks the measure, and the ceiling file is the one that gate's knob names.
- **It needs no history.** Its candidates are the rows in the file in front of it, conflict markers included. It reads no merge base and no branch, so it works the same in a merge, a rebase and a plain pass.

## What changes

### (1) `--emit lower-ceiling [--write] <gate>` {design-bearing} {user-facing: lead decision, 2026-12-24, for a lower-only write mode over the existing ceiling knobs}

canon-kit/SPEC.md §check-prose-bounds gains, after **The ceiling** (**Not yet applied**):

> **`--emit lower-ceiling [--write] <gate>`** lowers the rows of a ceiling file, for `check-prose-bounds` or `check-docs-page-length`, a non-gate arm sharing that gate's corpus, measure and knobs (gate-sdk/SPEC.md §The non-gate arm). It prints the lowered file or, with `--write`, rewrites the one the gate's ceiling knob names. It never raises a row and never adds a path:
>
> - A row above its file's current count is written at that count.
> - A row whose file needs none is dropped: a file with no finding, or a page within its bound.
> - A row below its file's current count stands, so the gate stays red on the growth.
> - A governed file over its bound with no row gets none, and stays red.
> - A row naming a file outside the corpus stands, as the gate ignores it.
>
> **A file with conflict markers in it is read as its two sides**, each the lines outside every hunk plus that side's own; a base section between `|||||||` and `=======` is read by neither. A path both sides carry takes the smaller count as its row, and one a single side carries takes that side's. The rules above then apply. Each hunk is written as its comment lines, each distinct one once, then its rows sorted by path, and no marker is left. A path with rows in two hunks is written once, in the first. Every other line keeps its bytes.
>
> No change writes nothing and exits 0. **Exit 2:** an operand that is neither gate, an empty ceiling knob, a ceiling file that is absent, a page bound of `off`, under which that ceiling is not read, or any value the gate itself refuses. **Exit 3:** an unreadable file, a hunk missing one of its markers, a side that does not parse as a ceiling, or a failed write. Each refusal comes before any write, so it leaves the file as it was.

A full re-stamp stays refused: a writer that set every row to its count would raise the row of a file that grew, and so pass the regression the ceiling exists to catch.

### (2) The merging rule {mechanical}

canon-kit/SPEC.md §check-prose-bounds gains, after delta 1's passage (**Not yet applied**):

> **Merging:** resolve the governed files first, then run `--emit lower-ceiling --write <gate>` over the ceiling file with its markers in, and commit the result in the merge. Never settle a hunk by its larger row. Run the gate after a merge with no conflict too, since a merged file can hold fewer findings than either row, or more.

§check-docs-page-length's **The ceiling** bullet points at that passage for both the writer and the merge, after its sentence that the gate never writes the file.

### (3) The two gates name the writer {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1}

Each gate prints the arm on the `help:` line it already prints for a row above its file's count, spelled through `door_command`, so the consumer's own launcher form is shown. `check-prose-bounds` adds it to the lowered-row help, and `check-docs-page-length` to its ceiling help. No verdict moves and no finding line changes.

### (4) The crate {mechanical}

- `native/src/emit/lower_ceiling.rs` holds the arm, an `Arm::Emit` row in `native/src/emit/mod.rs` whose declared knobs are the two gates' own, and a row in `native/src/emit/feature_roster.rs`.
- Each gate's module exposes its corpus walk with the count per file as one function, which the gate and the arm both call, so the two cannot count differently.
- `native/src/ledger.rs` parses a ceiling from text as well as from a path, so each side of a conflicted file goes through the reader the gates use. The markers are read in the arm alone: a gate still refuses a file carrying them at exit 3.

### (5) Tests and declaration {mechanical}

- `canon-kit/gate-tests/check-prose-bounds.test.sh`: a row lowered, a row dropped at no finding, a row below its count left and the gate red after, a missing row not added, an out-of-corpus row kept, a print that writes nothing, a second run that changes nothing. Over a conflicted file: two lowered sides taking the smaller, a count under both, a count above both left red, a path in one side alone kept where its file still needs a row and dropped where it needs none, a base section ignored, an unfinished hunk and a duplicate row in one side each refused with the file unchanged. An empty knob and an unknown operand refused at exit 2.
- `canon-kit/gate-tests/check-docs-page-length.test.sh`: a page's row lowered, a row dropped at the bound, two conflicted sides, and a bound of `off` refused.
- Unit tests hold the hunk reader: two hunks, a side with no line, and a path moved between hunks written once.

The unreleased declaration records the arm and the two help lines. No verdict changes and no gate is added.

## Producers and consumers

- **The lowered ceiling file** — producer: the session that shortened a file or is resolving a merge, running the arm, enabled by `CANON_KIT_PROSE_BOUND_CEILING_FILE` or `CANON_KIT_PAGE_LENGTH_CEILING_FILE` naming a file. Consumer: the gate that knob belongs to, at pre-commit and in the battery.
- **Every field has a reader.** The count and the path are the gate's row. The operand picks the measure. The printed form is read by the session before it writes.
- **No corpus narrows.** A row leaves only where the gate would itself be red until it was deleted, so nothing the gate caught goes uncaught.

## Existing sections updated

The roster was drawn from `grep -rn 'CEILING_FILE\|never writes\|check-prose-bounds\|check-docs-page-length'` over the kits' `*.md`, `scripts/`, `.claude/` and `native/src`. The generated docs mirrors are not listed, since they regenerate.

- `canon-kit/SPEC.md` §check-prose-bounds — the arm, the merging rule and the test line (deltas 1, 2, 5).
- `canon-kit/SPEC.md` §check-docs-page-length — the pointer at the arm and the merging rule, and the help line (deltas 2, 3).
- `canon-kit/README.md` — the arm beside the two gates' entries (delta 1).
- `native/src/emit/mod.rs` — the table row (delta 4).
- `native/src/emit/feature_roster.rs` — the roster row (delta 4).
- `native/src/gates/prose_bounds.rs` — the shared count and the help line (deltas 3, 4).
- `native/src/gates/docs_page_length.rs` — the shared count and the help line (deltas 3, 4).
- `native/src/ledger.rs` — a ceiling read from text (delta 4).
- `canon-kit/gate-tests/check-prose-bounds.test.sh` — the arm's cases (delta 5).
- `canon-kit/gate-tests/check-docs-page-length.test.sh` — the arm's cases (delta 5).

**Honest limit.** Where one branch deleted a row because its file came to need none and the other only lowered it, the surviving row is the candidate. So a merged file holding up to that row's count passes, its row lowered to what it holds, though one branch had brought it to need no row. The row still never exceeds what one of the branches had committed.

## Retired spellings

- None — the ceiling knobs, the row format and every section keep their names.

## Definition of Done

- [ ] **Causal completeness.** Every row, operand and marker the arm reads is written by a named producer and read by a named consumer above.
- [ ] **Instruction surfaces: instruction only.** Each merged passage states the rule and its reason, with no history of how it was reached.
- [ ] **Declared.** The unreleased declaration carries the arm and the two changed help lines.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Removals propagated.** Nothing retires. The two sections' sentences that the gate never writes the file still hold.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit.
- [ ] **Entry moved.** `ceiling-lower-only-writer` is moved to Done in a stage before the drain stage.
