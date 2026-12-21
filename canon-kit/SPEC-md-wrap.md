# SPEC amendment: md-wrap, the line-width gate's remedy

Amends `canon-kit/SPEC.md` §check-md-line-width and §check-md-unwrapped, for queue entries `md-wrap-remedy` and the debt `md-unwrap-setext-short` riding the same unit. `check-md-line-width` reds an over-width line and has no remedy arm, so each finding is re-filled by hand. And `md_unwrapped::is_rule` asks three characters of a setext underline, so `--emit md-unwrap` joins a paragraph's text with a `=`, `==` or `--` underline under it, turning a heading into paragraph text.

**The ruled shape, kept.** `--emit md-wrap [--write] <file>…`, sharing the gate's governance resolution through one extracted helper. It refuses an ungoverned or overlapped file at exit 2. It re-fills only the finding-bearing stretches of `md_unwrapped::scan` paragraphs, greedily: a code span is unbreakable, an over-width token takes a line of its own, and the break backs off a line-start hazard: a block opener, a setext underline of any length, a trailing odd backslash. It plans every file before writing any, and refuses a line it cannot fill at exit 2 naming `file:line`. Invariants: the gate is clean after, the words are preserved, a second run changes nothing, and a clean file is byte-identical. One setext predicate is shared by `md_unwrapped::scan` and the re-fill.

**Stage decisions, inside the ruled envelope:**

- *The hazard test is the unwrap scanner itself.* A candidate break is a hazard where `md_unwrapped::scan`, reading the two lines it would make, reads the second as anything but a soft continuation of the first, or reads the first as ending in a hard break. So the re-fill and the unwrap gate agree on what opens a block, the declared leads (`CANON_KIT_UNWRAP_DECLARATION_LEADS`) included, with no second roster of block openers.
- *A config fault anywhere refuses the run, as the gate refuses.* The arm's postcondition is the gate's clean verdict, which a refused configuration cannot give. So two widths on one file, an overlap with the unwrapped set, or a malformed element refuses at exit 2 whichever file it names, and an operand no element governs refuses at exit 2 naming it.
- *An operand is named as `git ls-files` names it.* The gate's queue-path fold, the one reduction of a spelling to a toplevel-relative path, is the helper's, so `./docs/a.md` and its absolute spelling reach the same governed entry, and the queue file, held out of the gate, is ungoverned here.
- *A finding the re-fill does not own refuses.* A reasonless `line-width-exempt` valve is fixed by its reason, and a finding inside an interior the unwrap scanner does not read, an HTML block, has no paragraph to re-fill. Each refuses at exit 2 naming `file:line` and why.

## What changes

### (1) One governance helper for the gate and the arm {mechanical}

`canon-kit/SPEC.md` §check-md-line-width gains after the **queue file** paragraph (**Not yet applied**):

> **The governance read is one function**, which the gate and `--emit md-wrap` both call: the elements, the exclusions, the queue file held out, the two refusals, and the governed files each with its width. An operand the arm names is reduced as the queue path is, so any spelling of a tracked file reaches its entry.

In `native/src/gates/md_line_width.rs`, the governance half of `rule`, from the element read to the overlap refusal, becomes a `pub(crate)` function answering the governed map or the refusal, and `queue_path`'s fold becomes the operand reduction the arm calls. `scan` becomes `pub(crate)`, answering each finding's line, width and valve state. The gate's output is unchanged, which its fixture pair and `check-md-line-width.test.sh` hold.

### (2) The arm {design-bearing} {user-facing: the arm, its grammar, refusals and output are the lead's decision on the queue entry}

`canon-kit/SPEC.md` §check-md-line-width gains before the fixture paragraph (**Not yet applied**):

> **`--emit md-wrap [--write] <file>…`** is the gate's remedy, a non-gate arm sharing its governance read and its scan (gate-sdk/SPEC.md §The non-gate arm). Each operand is held to the width its element declares. The arm re-fills each paragraph stretch carrying a finding and leaves every other byte as it was. It prints the rewritten text, or with `--write` rewrites each changed file in place, checked, naming a failed path at exit 3, as `--emit md-unwrap` does. It plans every operand before writing any, so a refusal writes nothing. It refuses at exit 2, naming the cause: a configuration the gate refuses, an operand no element governs, and a finding it cannot fill, named as `file:line`. Its postcondition is the gate's clean verdict on its output. A second run changes nothing, and a file with no finding is written back byte-identical, both held by unit tests over the gate's fixture trees.

`native/src/emit/md_wrap.rs` holds the arm, registered in `native/src/emit/mod.rs`' arm table with its usage and the knobs it reads: `CANON_KIT_LINE_WIDTH`, `CANON_KIT_LINE_WIDTH_EXCLUDE`, `CANON_KIT_QUEUE_FILE`, `CANON_KIT_UNWRAP_GLOBS`, `CANON_KIT_UNWRAP_EXCLUDE` and `CANON_KIT_UNWRAP_DECLARATION_LEADS`. `native/src/emit/feature_roster.rs` gains its row. The gate's red prints the arm's command through `door_command`, as `check-md-unwrapped`'s does.

### (3) The re-fill {design-bearing} {user-facing: the re-fill's shape is the lead's decision on the queue entry}

`canon-kit/SPEC.md` §check-md-line-width, after delta 2's paragraph (**Not yet applied**):

> **A stretch opens at a paragraph's first finding and runs to the paragraph's end**, the paragraph as `md_unwrapped::scan` reads it, or to an earlier line ending in a hard break, whose marker stays at the stretch's end. Its words are re-filled greedily at the width, counted in code points as the gate counts. The first line keeps its own prefix, its indentation, quote markers and list marker. Every later line takes the first line's quote markers as written and spaces up to its content column, so a list item continues at its content. A re-fill stops early where a filled line ends on the word a source line ends on past the last finding, and the rest of the paragraph stays as written.
>
> - **A code span is one word**, never broken inside, and so is any whitespace-free token. One wider than the width takes a line of its own, which the gate's longest-token exemption already exempts. A code span holding whitespace and wider than the width cannot be filled.
> - **A break backs off a hazard** to the nearest earlier break that makes none: a line the unwrap scanner reads as opening a block, a setext underline of any length among them, or a line ending in an odd run of backslashes, which would make a hard break. Where no break in the stretch avoids one, the line cannot be filled.
> - **Words are preserved**: the file's whitespace-separated words, read past each line's prefix, are the same sequence before and after.

The arm's unit tests carry a case per clause: a stretch in a list item and in a block quote, a code span kept whole, an over-width token alone, a back-off from a `-`, a `#`, a `1.` and a `=` line start, a back-off from a trailing backslash, an unfillable span refused naming its line, and the early stop.

### (4) One setext predicate {design-bearing} {user-facing: an unwrap no longer joining a short setext heading is the lead's decision on the debt entry}

`canon-kit/SPEC.md` §check-md-unwrapped, the block-scanner bullet's rule clause, "a thematic break or setext underline (`---`, `***`, `___`, `===`)", is replaced by (**Not yet applied**):

> a thematic break (`---`, `***`, `___`, three or more, spaces allowed between), or a setext underline under paragraph text: a run of one or more `=`, or of one or more `-`, with up to three spaces before it and blanks after it

In `native/src/gates/md_unwrapped.rs`, a `setext` predicate beside `is_rule` answers the underline, read by `scan` where the line follows paragraph text and by the re-fill's hazard test through `scan`. Unit cases: `=`, `==`, `-` and `--` under paragraph text each end the paragraph, so `--emit md-unwrap` leaves the heading; `= =` under paragraph text is a soft line, and `--` with no paragraph above it is no underline.

## Producers and consumers

- **The governance helper** (new interface). Callers: `check-md-line-width`'s rule and `--emit md-wrap`, each at its run.
- **The arm** (new interface). Producer: an adopter or session running it, the gate's red printing it; it reads the gate's knobs from the consumer's canon-kit knob file and enables nothing. Consumers of its output: the operand files under `--write`, stdout otherwise. Roster-holding readers of the arm's name: `native/src/emit/mod.rs`' arm table and `native/src/emit/feature_roster.rs`, found by `git grep -n "md-unwrap" native/src`; the read-only arm roster, `READ_ONLY_ARMS` in `native/src/emit/mod.rs`, names `--emit-md-section` alone, and a writing arm takes no row there.
- **The setext predicate.** `is_rule` keeps its thematic-break reading and its readers, `native/src/gates/prose_bounds.rs` among them (`git grep -n "is_rule" native/src`), unchanged. Readers of the new predicate: `scan`, and through it `check-md-unwrapped`, `--emit md-unwrap`, the re-fill's hazard test and §check-md-line-width's table reading, which reads `scan`'s spans.
- **Point 5, narrowing.** `check-md-unwrapped`'s soft-break corpus narrows by the short setext underlines. Its red condition is unchanged for every other line, which its fixture pair holds.

## Existing sections updated

- `canon-kit/SPEC.md` §check-md-line-width — the governance paragraph (delta 1), the arm (delta 2), the re-fill (delta 3).
- `canon-kit/SPEC.md` §check-md-unwrapped — the scanner's rule clause (delta 4).
- `native/src/gates/md_line_width.rs` — the extracted helper and the remedy line in the red (deltas 1 and 2).
- `native/src/gates/md_unwrapped.rs` — the setext predicate (delta 4).
- `native/src/emit/md_wrap.rs` — the arm and the re-fill (deltas 2 and 3).
- `native/src/emit/mod.rs` — the arm table row (delta 2).
- `native/src/emit/feature_roster.rs` — the roster row (delta 2).
- `docs/canon-kit/SPEC.md` — the generated SPEC mirror, regenerated by the command its freshness gate prints (all deltas).

## Retired spellings

- None — the deltas add an arm and a predicate, and rename nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the helper, the arm and the predicate.
- [ ] **Merged with no information lost** — the scanner's rule clause re-phrased in place.
- [ ] **Invariants pinned** — the gate clean after, words preserved, a second run unchanged, a clean file byte-identical, over both of the gate's fixture trees.
- [ ] **Entries moved** — `md-wrap-remedy` and `md-unwrap-setext-short` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
