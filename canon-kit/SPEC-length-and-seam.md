# SPEC amendment — sections and long pages get a bound that can only fall, and the seam can name a file no list holds

Amends `canon-kit/SPEC.md` for queue entries `section-and-page-ceilings` and `seam-list-completeness`. Three things pass unread today. `check-prose-bounds` holds a sentence and a unit and never a section. `check-docs-page-length` leaves an excluded page with no bound at all. `check-provenance-seam` reads the files its lists name, so a new page on neither list is held to nothing.

**Every setting ships off or empty, and an unset one changes no byte of output (lead decision).** Each delta's unset case is held by the suite that exists, unedited.

**The page ceiling takes the prose ceiling's format and its equality (stage decision, not a ruling).** One format means one parser, and the `fall` grammar that queue entry `ratchet-row-grammars` adds to gate-sdk's `check-append-only-rows` can then hold either file. Equality, not a maximum, makes a page that shrank record its new length in the same commit.

Refused:

- *A section bound as a gate of its own.* Its units, held-out blocks, valve and ceiling are the ones this gate already reads.
- *A ceiling row beside `CANON_KIT_PAGE_LENGTH_EXCLUDE` on the same page.* An excluded page is not measured, and the exclusion stays the answer for a generated page.
- *A completeness rule that reads untracked files.* It would print the name of a private local page.
- *A finding that says which of the two lists a file belongs on.* That is the judgment the consumer makes by listing it.

## What changes

### (1) The section bound {design-bearing} {user-facing: a consumer can bound the words under one heading}

`canon-kit/SPEC.md` §check-prose-bounds: assertion D, behind `CANON_KIT_PROSE_BOUND_SECTION_MAX`, bounds the words of one section. The definition of a section stands ahead of the assertions, since C and D both read it. Merged into that section and into §Layout and configuration.

### (2) The page ceiling {design-bearing} {user-facing: a consumer can let long pages stand at their present length and only shrink}

§check-docs-page-length: `CANON_KIT_PAGE_LENGTH_CEILING_FILE` names the file whose rows hold each page over the bound at its present length. Merged into that section and into §Layout and configuration.

### (3) One parser {mechanical} {user-facing: none}

`native/src/ledger.rs` reads a row for both gates and returns it with its line number. Its row reader takes the unit letters its caller admits, which the grammars of queue entry `ratchet-row-grammars` need, and these two gates admit none. Merged into §check-prose-bounds.

### (4) The completeness set {design-bearing} {user-facing: a consumer can require every page of a set to be on one of the two lists}

§check-provenance-seam gains, after the paragraph on disjoint corpora (**Not yet applied**):

> **A file can be owed on one list.** `CANON_KIT_SEAM_COMPLETE_GLOBS`, empty by default, names files the consumer wants held by one of the two gates. Each tracked file it matches, less those `CANON_KIT_SEAM_COMPLETE_EXCLUDE` matches, is in this gate's corpus or matched by `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS`. One that is neither is a finding, `unlisted: on neither CANON_KIT_SEAM_SURFACE_GLOBS nor LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS`, at the file. An untracked file is never named. Set, the globs run the assertion even where the corpus is empty, and the clean line counts the files held.
>
> **Honest limits.** It shows that a file is on a list, not that it is on the right one. A glob that matches nothing passes, with the count on the clean line.

§Layout and configuration gains both rows under the seam knobs, the exclusion marked exemption-class.

### (5) This repository binds it {mechanical} {user-facing: none}

`scripts/canon-config.knobs` sets `CANON_KIT_SEAM_COMPLETE_GLOBS[] = */SPEC.md`. Every component SPEC at the root is on a list today, so it is green, and a component added later is owed its place. The section bound and the page ceiling stay unbound here.

Implementation notes for the build, none of them contract:

- The seam gate returns early with both corpus sets empty. The new globs must pass that return.
- Expand the new globs as the two lists are, through `walk::glob_corpus`, and intersect with the tracked set.
- The exclusion joins the knobs `check-gate-exemption-tasks` declares in `native/src/gates/mod.rs`; a crate test reds without it.
- `check-docs-page-length.gate` gains a `knob:` couple for the ceiling file and `check-provenance-seam.gate` one for the new globs, so a commit that adds only a page still fires.

## Producers and consumers

- **Producers**: the consumer's knob file and ceiling file, both hand-written; the pre-commit hook and the battery, on a commit touching a governed page.
- **Consumers**: the committing session through the output contract. `check-gate-exemption-tasks` reads the new exemption-class row's `task:` binding.
- **Fields**: a ceiling row's count and path are each read by both gates.
- **Red on narrowing**: every existing case of the three gates stays green unedited. New red cases: a section over the bound; a section over it only by a valved unit, which passes; a page above, below and without its row; a stale row; an unlisted tracked file. New pass cases: an unlisted untracked file, and one the exclusion holds.
- **Every member's satisfying value**: each page held by delta 2 has one, its present count.
- **Honest limit**: stated in deltas 1 and 4.
- **Release surface**: one Knob changes row naming the four knobs as added, with no act owed.

## Existing sections updated

The roster is from `git grep` for `CANON_KIT_PROSE_BOUND`, `CANON_KIT_PAGE_LENGTH`, `CANON_KIT_SEAM_SURFACE_GLOBS` and the three gates' names over the tracked tree outside `docs/posts`.

- `canon-kit/SPEC.md` §check-prose-bounds (delta 1), §check-docs-page-length (delta 2), §check-provenance-seam (delta 4) and §Layout and configuration (deltas 1, 2 and 4).
- `gate-sdk/SPEC.md`, the provenance-seam sentence that calls the gate's disarmed default a conjunction over a switch and a list: it gains the completeness globs as a third operand (delta 4).
- `canon-kit/README.md`, the page-length line of the gate roster (delta 2).
- `native/src/gates/prose_bounds.rs` (deltas 1 and 3), `native/src/gates/docs_page_length.rs` (deltas 2 and 3) and `native/src/gates/provenance_seam.rs` (delta 4).
- `native/src/gates/mod.rs`, three registry rows and the exemption-class roster (deltas 1, 2 and 4), and `native/src/knobs/canon_kit.rs`, rows and validators (deltas 1, 2 and 4).
- `canon-kit/checks/check-docs-page-length.gate` and `canon-kit/checks/check-provenance-seam.gate` (deltas 2 and 4).
- `canon-kit/gate-tests/`: the three gates' fixture pairs, `check-prose-bounds.test.sh`, `check-provenance-seam.test.sh` and a new `check-docs-page-length.test.sh` for the ceiling arms (deltas 1, 2 and 4).
- `docs/page-authoring.md`, the page-length paragraph, which names the bound and needs no ceiling here; checked and left (delta 2).
- `scripts/canon-config.knobs` (delta 5).
- `docs/canon-kit/SPEC.md`, `docs/canon-kit/README.md`, `docs/llms-full.txt`, `docs/enforcement.md` and the graph artifact, regenerated (all deltas).
- `.workflow/release-declarations.md`, the row named above (deltas 1, 2 and 4).

## Retired spellings

- None — every knob, gate name and format stays.

## Definition of Done

- [ ] Every delta is merged into its owning section with no information lost, and each gate's output with its new knob unset is byte-identical to the last release's over its fixture pair.
- [ ] No SPEC carries a date, a version history or these units' slugs.
- [ ] The markers are gone, this amendment is deleted, the battery and the suites of canon-kit and gate-sdk are green, and what a batch leaves undone is filed.
