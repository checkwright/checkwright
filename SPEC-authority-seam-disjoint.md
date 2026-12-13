# SPEC amendment — the seam corpus and the authority-claim surfaces are disjoint

A file on both `check-provenance-seam`'s corpus and `check-authority-claim`'s surfaces has no passing wording. Arm B of `check-authority-claim` requires `, <YYYY-MM-DD>` after a stamped class, and the dated-attribution arm of `check-provenance-seam` refuses an authority marker and a date in one sentence. An adopter measured 21 such lines in 2 files. The two surfaces have opposite roles: a seam surface is published undated, and an authority-claim surface records who decided what and when. This amendment states them disjoint in both SPECs and has `check-provenance-seam` refuse an overlap at exit 2. It spans canon-kit and lifecycle-kit, so align is owed.

## What changes

### (1) `check-provenance-seam` refuses a file its corpus shares with the authority-claim surfaces {design-bearing} {user-facing: the queue entry's deliverable, an overlap refusing at exit 2 naming both knobs}

After it derives its corpus and before it reads a line, the gate matches the corpus against `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS`, the way `check-authority-claim` walks those globs. A corpus file the globs match is exit 2. Each such file prints one line naming the file and the two knobs that put it on both surfaces: `CANON_KIT_SEAM_SURFACE_GLOBS`, or `CANON_KIT_SCAN_KIT_ROOTS` for a kit SPEC, and `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS`. A `help:` line follows, telling the consumer to narrow one of the globs.

- **Why this gate holds it.** One side of the overlap is derived and the other is a bare glob list. The seam corpus is the kit SPECs, derived from the kit roots, `CANON_KIT_SPEC_NAME` and `CANON_KIT_SCAN_KIT_ROOTS`, plus the seam globs. Only this gate computes that set. The authority-claim surfaces for arm B are `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` alone. So this gate reads one knob from the other kit, while `check-authority-claim` would have to read four and repeat the kit-SPEC derivation. Reading another kit's static knob in process has precedent: `check-enforcement-fresh` couples drift-kit's and context-kit's knobs, and drift-kit's `kpi-deprecated-surface` reads two canon-kit knobs (drift-kit/SPEC.md §Bundled KPIs). Where lifecycle-kit is not vendored, the knob keeps its empty default and the refusal does nothing. This gate declares no `# armed-by:`, so the refusal reaches every consumer that binds both sets.
- **Why the whole corpus, kit SPECs included.** With `CANON_KIT_SCAN_KIT_ROOTS` at `1`, a kit SPEC takes the provenance arms exactly as a seam surface does, so an authority-claim glob reaching one strands it the same way.
- **Why unconditional on the claim patterns.** The rule is about the roles of the two surfaces, not about which patterns are bound today. An overlap with no pattern bound is the same conflict waiting for its first pattern, and refusing it then would red a commit that never touched either glob.
- **Why a refusal.** This is a configuration that contradicts itself, the class `check-authority-claim` already refuses at 2 for a claim pattern bound with no ruling record. No finding at 1 could name a line the consumer can fix.
- **It tightens an upgrading consumer.** A tree binding overlapping sets turns from carrying unpassable reds to exit 2. The change is declared on the release declaration surface under gate-sdk/SPEC.md §upgrade-smoke's grammar.

### (2) canon-kit states the disjointness at the corpus {mechanical}

§check-provenance-seam's **Corpus** paragraph gains, after its sentence on a file both sets reach, this text (**Not yet applied**):

> The corpus and `check-authority-claim`'s surfaces (lifecycle-kit/SPEC.md §check-authority-claim) are disjoint: a file the authority-claim globs match carries dated stamps, which the dated-attribution arm refuses. A corpus file those globs match is exit 2, naming the file and both knobs.

The **Fail-closed** list gains the item `a corpus file LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS also matches, at exit 2` (**Not yet applied**).

### (3) lifecycle-kit states the disjointness at the claim surfaces {mechanical}

§check-authority-claim's **Honest limits** paragraph is preceded by a paragraph of its own (**Not yet applied**):

> **The glob surfaces are disjoint from the provenance seam's corpus.** A surface `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` names records who decided what and when, and the seam's corpus is published undated, so no wording passes both. canon-kit's `check-provenance-seam` refuses a file on both (canon-kit/SPEC.md §check-provenance-seam); this gate reads no canon-kit knob.

The `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` line under §Layout and configuration gains `disjoint from canon-kit's seam corpus` after its default clause (**Not yet applied**).

### (4) Tests {mechanical}

A pair's `bad/` case exits 1, so the refusal rides `check-provenance-seam.test.sh`. Its seam sandbox gains three cases. A seam glob and an authority-claim glob matching one file are exit 2, naming the file and both knobs. With `CANON_KIT_SCAN_KIT_ROOTS=1` and an authority-claim glob matching a kit SPEC, the gate is exit 2 naming the kit-roots knob. Disjoint globs stay clean. The pair's `good/` binds an authority-claim glob in its `scripts/lifecycle-config.knobs` that matches no corpus file, so the clean case reads both knobs.

## Producers and consumers

- **The overlap refusal.** Producer: `rule` in `native/src/gates/provenance_seam.rs`, from its derived corpus and `walk::glob_corpus` over the lifecycle-kit glob, the walk `native/src/gates/authority_claim.rs` takes. Consumer: the exit contract, read by `run-gates`, the hooks and CI as every exit 2 is; the line's one reader is the consumer fixing its globs.
- **The knob read.** `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` is lifecycle-kit's static row, read through the knob layer. The member's `# graph:` manifest gains a `knob:LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` token, so an edit to the lifecycle-kit knob file re-runs this gate, as `check-enforcement-fresh` couples another kit's knob.
- **The release declaration.** Producer: the build session landing delta 1. Consumer: the close composing the release note.

## Existing sections updated

- `canon-kit/SPEC.md` — §check-provenance-seam: the Corpus paragraph and the Fail-closed list (deltas 1 and 2).
- `lifecycle-kit/SPEC.md` — §check-authority-claim's new paragraph and §Layout and configuration's glob knob line (delta 3).
- `docs/canon-kit/SPEC.md`, `docs/lifecycle-kit/SPEC.md` — the mirrors, regenerated (deltas 2 and 3).
- `native/src/gates/provenance_seam.rs` — the refusal (delta 1).
- `canon-kit/checks/check-provenance-seam.gate` — the coupled knob (delta 1).
- `canon-kit/gate-tests/check-provenance-seam.test.sh`, `canon-kit/gate-tests/check-provenance-seam/good/scripts/lifecycle-config.knobs` — the cases (delta 4).
- `.workflow/release-declarations.md` — the tightening (delta 1).

This tree's own binding is disjoint: `grep -n 'SEAM_SURFACE_GLOBS\|SCAN_KIT_ROOTS' scripts/canon-config.knobs` and `grep -n AUTHORITY_CLAIM_GLOBS scripts/lifecycle-config.knobs` return three `*/SPEC.md` seam globs with the kit roots scanned, and ten claim globs none of which matches a `SPEC.md`, so the refusal reds nothing here.

## Retired spellings

- None — the amendment adds a refusal and two statements, renaming nothing.

## Definition of Done

- A tree binding a seam glob and an authority-claim glob over one file exits 2 at `check-provenance-seam`, naming the file and both knobs; disjoint bindings pass.
- Both SPECs state the disjointness, each pointing at the other's section.
- canon-kit's and lifecycle-kit's fixture suites are green, and the release declaration surface names the tightening.
