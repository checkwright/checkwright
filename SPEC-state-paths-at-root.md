# SPEC amendment: a state file a consumer names follows the project

Amends **gate-sdk/SPEC.md** §Layout and configuration, **canon-kit/SPEC.md** §Layout and configuration, **lifecycle-kit/SPEC.md** §Layout and configuration and **guard-kit/SPEC.md** §Layout and configuration and §check-door-binding for queue entry `split-layout-literal-knobs`, so that a project kept in a second repository has every state file it names read there.

A designation moves the project's state to the designated directory, but only for a row whose default derives from another. Five rows default to empty and take a path the consumer types, `.workflow/supersessions.txt` for one, and that path stays relative to the subject tree. Re-run on 2026-12-22 with the state moved to a second repository and the tooling clone the subject: `check-supersession` and `check-door-binding` exit 2 on files that exist in the project, and `check-audit-roster` reads as not applicable. In the other arrangement, a work repository as the subject and the tooling repository designated, `check-supersession` exits 2, and `check-merge-attrs` reds, since the `LIFECYCLE_KIT_BOUNDARY_TRUNCATE` members are demanded of the work repository's `.gitattributes`.

**Stage decisions:**

- **The rows declare the root and derive nothing.** Their kit default is empty, and empty is what keeps the gates that read them off. A default derived from `GATE_SDK_WORKFLOW_DIR` would name a file in every consumer, so `check-supersession` would refuse where none was made, and a value the consumer typed would still not follow the project. A row that declares the root needs no extra setting in either arrangement: the value already typed starts to work.
- **Five rows, two more than the entry names.** `LIFECYCLE_KIT_PREFLIGHT_VALVE_FILE` and `LIFECYCLE_KIT_BOUNDARY_REQUIRE` name files that are also `LIFECYCLE_KIT_BOUNDARY_TRUNCATE` members. Moved apart, one stage entry would truncate the project's ledger and read the subject's.
- **An indexed row may declare the root when every element is one state file's path.** A glob roster still may not, because its elements select paths in the subject tree.
- **`GUARD_KIT_DOOR_ROOTS` is judged by element.** It mixes the subject's pages with the project's release declarations, so neither base is right for the whole row.
- **Nothing moves without a designation**, where anchoring is the identity.

## What changes

### (1) Five rows declare the root {design-bearing} {user-facing: lead decision, 2026-12-22, that this limit be closed by a rule an adopter with a tooling repository beside a non-adopting work repository can use without extra settings}

In `native/src/knobs/`, `CANON_KIT_SUPERSESSION_FILE`, `LIFECYCLE_KIT_AUDIT_ROSTER_FILE` and `LIFECYCLE_KIT_PREFLIGHT_VALVE_FILE` take `.at_root()`, as `CONTEXT_KIT_CARRY_FILE` and the other empty-default file rows already do. So do the indexed rows `LIFECYCLE_KIT_BOUNDARY_TRUNCATE` and `LIFECYCLE_KIT_BOUNDARY_REQUIRE`, and `anchor()` anchors each element of an indexed row that declares the root, where today it returns the row unchanged. An empty value and an absolute one stay as they are.

gate-sdk/SPEC.md §Layout and configuration, the project's-state bullet reads (**Not yet applied**): "*The project's state* is the queue file, its roadmap page, the metric directory, every scalar row derived from a root-anchored row, and every state file a consumer names in a row with an empty default: the supersession record, the audit roster, the preflight valve ledger, and the boundary's truncated and required files." In the subject-tree bullet, "Every other path knob" stands.

In the paragraph **The anchor is declared on the knob row**, "That covers a scalar value, each word of a words row, and each value of a keyed row. An indexed row is a glob roster and never declares the root." reads (**Not yet applied**): "That covers a scalar value, each word of a words row, each value of a keyed row, and each element of an indexed row. An indexed row declares the root only where each element is one state file's path. A glob roster never does, since its elements select paths in the subject tree."

Each owning row's text says a relative value is the project's (**Not yet applied**): canon-kit/SPEC.md's `CANON_KIT_SUPERSESSION_FILE` bullet and lifecycle-kit/SPEC.md's four gain "a relative path resolves against the configuration root (gate-sdk/SPEC.md §Layout and configuration)", and in the `LIFECYCLE_KIT_BOUNDARY_REQUIRE` bullet "array of repo-relative files" becomes "array of files".

### (2) A `GUARD_KIT_DOOR_ROOTS` element under the workflow directory is the project's {design-bearing} {user-facing: the direction delta 1 names}

`Anchor` gains a third base, declared by this row alone: an element that equals `GATE_SDK_WORKFLOW_DIR`'s value or lies under it at a component boundary, both as spelled, anchors at the root. Every other element stays the subject's. So `docs` still names the work tree's pages, and `.workflow/release-declarations.md` names the project's.

`check-door-binding` folds each element, and reads one still absolute in the repository holding it: the tracked listing runs at that repository's toplevel on the relative path, through the `git_held` helper the other holder-side readers use. A finding shows the path relative to its holder. An element no repository holds, or that names nothing tracked there, is the same exit 2 as now, naming the element.

gate-sdk/SPEC.md §Layout and configuration gains after delta 1's indexed-row sentences (**Not yet applied**): "A roster that mixes the subject's surfaces with the project's state declares the per-element base instead: an element under the workflow directory, as spelled, anchors at the root, and every other stays the subject's. `GUARD_KIT_DOOR_ROOTS` is the one such row."

guard-kit/SPEC.md §Layout and configuration, the row's bullet: "array of repo-relative paths, each a tracked file or a directory" gains (**Not yet applied**) "An entry under the workflow directory is read in the repository holding the project's state, and every other in the subject tree (gate-sdk/SPEC.md §Layout and configuration)." §check-door-binding's **The corpora** paragraph says "tracked" of assertion C's entries, which reads (**Not yet applied**) "tracked in the repository that holds it".

### (3) Every reader folds what the rows now anchor {mechanical}

A value designated to its own toplevel is absolute, so each use against the subject tree is folded, as §Layout and configuration already requires. The uses, read from `git grep` over `native/src` for the six knob names and `supersede_set`:

- `stages::supersede_set` folds the truncate members as it folds its three built-ins. `check-merge-attrs`, `check-scratch-citation`, `--install-lifecycle` and `check-stage-evidence` read the set through it, and the first and third already key each member to its holder.
- `check-stage-evidence`'s permitted-path list folds the valve ledger.
- `--enter-stage` reads, checks and truncates the members at the anchored path, and names them in its report as it names the state file.
- `check-supersession` already folds the record where it is left out of the spelling corpus.
- `check-audit-roster`, `check-audit-findings`, `--emit audit-due` and `--audit-file` open the roster by its value and match it against nothing.
- `knobs::consumer_elements`, which `check-provenance-seam` searches kit prose for, takes the elements of a row declaring the root or the per-element base as spelled. An absolute path would never appear in that prose, so the roster would silently stop being searched.
- The couples expansion needs no edit, since it folds every member and drops one the subject does not hold.

The entry `split-layout-fold-accessors` adds one folded accessor to `walk` and a `git_held` form that always returns a root and a path. It lands first in this batch, so these readers call both. Were it dropped, they would call `walk::folded` and `git_held` as their siblings do.

### (4) The honest limit loses its second half {mechanical}

gate-sdk/SPEC.md §Layout and configuration's *Honest limit* keeps its first two sentences. From "A state file whose row spells its default literally" to the end reads (**Not yet applied**): "A glob roster's elements are the subject's even where one names a state file, so a roster entry for the project's own `.workflow/` file matches nothing in a subject that does not hold it. A designated project that wants the subject's copy of a state file spells that row's value absolute."

### (5) Cases and the declaration {mechanical}

- The unit test `no_indexed_row_declares_the_root` becomes one holding the exact set of indexed rows that declare it, so a new one is a decision.
- `a_scalar_row_declares_the_root_exactly_when_its_designated_default_lies_under_the_root` skips an empty value, so a sibling test sets each of the six rows to a relative path, and reads it under a designation to a second repository, to the subject's own toplevel, and with none.
- Each of the six rows gets a two-repository case at its gate or arm: `check-supersession` reads a record in the second repository; `check-audit-roster` judges a roster there; `--enter-stage` truncates and requires members there, and consumes a valve line there; `check-merge-attrs` demands the truncate members of the second repository's attributes and none of the subject's; `check-door-binding` reds on an undeclared door in the second repository's declarations file while still sweeping the subject's `docs`, and exits 2 on an element neither holds.

`.workflow/release-declarations.md` gains a behavior bullet in the building commit (gate-sdk/SPEC.md §upgrade-smoke), saying (**Not yet applied**): under a project designation, a relative value of the six rows now names a file in the designated project, `GUARD_KIT_DOOR_ROOTS` only for an entry under the workflow directory. A project that kept such a file in the subject tree spells its path absolute. With no designation nothing moves.

## Producers and consumers

- **The rows' new base.** Producer: the resolver, at every read, from the designation. Consumers: the readers delta 3 lists.
- **The per-element base** (new state). Producer: the row's declaration in `native/src/knobs/guard_kit.rs`. Consumers: the resolver and, through it, `check-door-binding` and `--emit knob-values`. The gate's declared knob roster gains `GATE_SDK_WORKFLOW_DIR`, which the row now reads.
- **Values.** No default and no value grammar changes. This repo's own knob files stay as they are.
- **Not moved.** `LIFECYCLE_KIT_RULING_RECORD`, `LIFECYCLE_KIT_FINDING_LEDGER_FILE` and `EVIDENCE_KIT_STATEMENT_FILE` name documents of the corpus, and the glob rosters select in it.

## Existing sections updated

- `gate-sdk/SPEC.md` §Layout and configuration — the project's-state bullet and the anchor paragraph (deltas 1 and 2), and the honest limit (delta 4).
- `canon-kit/SPEC.md` §Layout and configuration — the supersession bullet (delta 1).
- `lifecycle-kit/SPEC.md` §Layout and configuration — the four bullets (delta 1).
- `guard-kit/SPEC.md` §Layout and configuration — the door-roots bullet (delta 2).
- `guard-kit/SPEC.md` §check-door-binding — the corpora paragraph (delta 2).
- `native/src/knobs/mod.rs` — the third base, `anchor()`, `consumer_elements` and the unit tests (deltas 1, 2, 3 and 5).
- `native/src/knobs/canon_kit.rs`, `native/src/knobs/lifecycle_kit.rs`, `native/src/knobs/guard_kit.rs` — the row declarations (deltas 1 and 2).
- `native/src/stages.rs` — the supersede set (delta 3).
- `native/src/gates/door_binding.rs` — the holder read (delta 2).
- `native/src/gates/stage_evidence.rs`, `native/src/emit/enter_stage.rs` — the folded uses (delta 3).
- `native/src/gates/mod.rs` — the door gate's knob roster (delta 2).
- `canon-kit/gate-tests/`, `lifecycle-kit/gate-tests/` and `guard-kit/gate-tests/` — the two-repository cases (delta 5).
- `.workflow/release-declarations.md` — the behavior bullet (delta 5).
- `docs/gate-sdk/SPEC.md`, `docs/canon-kit/SPEC.md`, `docs/lifecycle-kit/SPEC.md` and `docs/guard-kit/SPEC.md` — the generated mirrors, regenerated by the command their freshness gate prints (all deltas).

## Retired spellings

- None — no knob, value or token is renamed, and a relative value keeps its spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the two new bases.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Both arrangements work** — with the state in a second repository, and with a work repository as the subject, the refusals and the merge-attribute finding named above are gone with no setting added.
- [ ] **Undesignated bytes unchanged** — `--emit knob-values` and the full battery print what they printed before, with no designation.
- [ ] **Behaviour pinned** — every case of delta 5 passes.
- [ ] **Declared** — the behavior bullet lands in the building commit.
- [ ] **Entry moved** — `split-layout-literal-knobs` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
