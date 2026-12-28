# SPEC amendment: the pointer pass selects its own sources

Amends **canon-kit/SPEC.md** §Layout and configuration, §The shared spec adapters, §check-spec-pointer and §check-doc-reach, for queue entry `spec-pointer-surface-knob`. A consumer may have `spec:` and `contract:` directives resolved in a language without having `check-comment-tier` judge that language's comments.

**Why.** `check-spec-pointer`'s directive pass and `check-comment-tier` read one selection, `CANON_KIT_COMMENT_SURFACE`. Naming `**/*.rs` there reds a true doc comment that is no directive, and leaving it out passes a dead `//! spec:` pointer. The two judgments suit different sets of files, and `check-todo-task-liveness` and `check-deprecation-task` already have a selection of their own on a contract that fits.

**Refused:** a knob keyed by gate name, which §Layout and configuration refuses for the two existing knobs on grounds a third does not change; an own surface that adds to the shared one, which could not narrow and would give one family two rules; a separate knob for `check-doc-reach`, whose directive edge is defined as this gate's surface, so a second selection could call a file reached through a pointer no gate resolves.

**Landing order.** One delta set, one commit. Delta 1 first where they are split.

## What changes

### (1) `CANON_KIT_SPEC_POINTER_SURFACE` selects the directive pass {design-bearing} {user-facing: lead decision, 2026-12-28, an accepted adopter ask}

In §Layout and configuration, the bullet naming the two per-gate surface knobs becomes (**Not yet applied**):

> - `CANON_KIT_TODO_TASK_SURFACE` / `CANON_KIT_DEPRECATION_SURFACE` / `CANON_KIT_SPEC_POINTER_SURFACE` — glob arrays, default empty, selecting the files `check-todo-task-liveness`, `check-deprecation-task` and `check-spec-pointer`'s directive pass respectively draw their surface from. An empty knob takes `CANON_KIT_COMMENT_SURFACE`'s selection, derived default included, so a consumer setting none reads what it reads today. A set one replaces the shared selection for its own reader alone and never adds to it, so a consumer wanting the shared files plus more names both sets of globs in it; the shared knob still selects for every other caller. `check-doc-reach`'s `directive` edge follows the third, being that pass's surface (§check-doc-reach). Each is its own knob rather than one keyed by gate name, which would hold a gate name to the registry for a roster of three.

In §The shared spec adapters, the governed-comment-surface bullet's sentence on the second parameter becomes (**Not yet applied**):

> One parameter decides whether `templates/` sources are pruned, and a second names the selecting knob: `CANON_KIT_COMMENT_SURFACE` for `check-comment-tier` and `check-scaffold-marker`, and an own knob for `check-todo-task-liveness`, `check-deprecation-task`, `check-spec-pointer` and `check-doc-reach`, the last two sharing one, each falling back to the shared knob where its own is empty (§Layout and configuration).

In the same section, the sentence on a tree carrying a gate crate gains a second sentence (**Not yet applied**):

> A tree that sets one of the per-gate knobs names the crate's language there too, since a set knob replaces the shared selection for its reader.

In §check-spec-pointer, the paragraph opening *The directive set is what `check-comment-tier` blesses by shape* gains, after its first sentence (**Not yet applied**):

> The shape is one, and the files need not be: `CANON_KIT_SPEC_POINTER_SURFACE` selects this pass's sources where set, so a pointer resolves in a language whose comments the tier gate does not judge, and the reverse.

In the same section, the *Configuration is shared* paragraph's first sentence becomes (**Not yet applied**):

> Configuration is shared with `check-comment-tier`, the whitelist predicate and the `CANON_KIT_COMMENT_*` knobs, plus three knobs of its own: `CANON_KIT_SPEC_POINTER_TITLE_ONCE`, `CANON_KIT_SPEC_POINTER_EXTERNAL` and `CANON_KIT_SPEC_POINTER_SURFACE`, the directive pass's selection. The prose-citation pass reads the manifest set and no surface knob. The prunes, the workflow directory's tracked tier, `CANON_KIT_COMMENT_ACTIONS` and the whitelist apply to an own selection as they do to the shared one.

The same section's declaration paragraph names *both comment-surface knobs* where it names *the comment-surface knob*, and gains the pair's two new cases (**Not yet applied**):

> The pair holds the own selection from both sides: a dead pointer in a file only the shared knob selects stays green where the own knob is set, and one in a file only the own knob selects reds.

**The code.** `spec::SPEC_POINTER_SURFACE` beside the two existing constants, passed by `spec_pointer::run`. `comment_surface` already falls back, so it does not change. The knob's row is an indexed corpus row, as the two beside it are. In `native/src/gates/mod.rs`, the gate's walk roots become the manifest roots with the own-surface roots `own_surface_roots!` spells, and the knob joins its declared list. The descriptor's `couples=` gains `knob:CANON_KIT_SPEC_POINTER_SURFACE`.

**Tests.**

- `check-spec-pointer/good/`: the shared knob also selects a language the own knob leaves out, and a file of it holds a dead pointer. The own knob names the other languages the case holds today. The clean line's counts move with it.
- `check-spec-pointer/bad/`: the own knob names one language more than the shared selection, and a file of it holds a dead pointer that reds. The case's present findings stay.
- The selector unit test in `native/src/spec.rs` gains the third knob beside the two it holds, empty and set.
- `check-comment-tier`'s and `check-scaffold-marker`'s pairs are unchanged, which shows that the new knob does not reach them.

### (2) `check-doc-reach` follows the same selection {mechanical}

The gate passes the new constant where it passes the shared one. In §check-doc-reach the `directive` bullet becomes (**Not yet applied**):

> - `directive` — a `spec:` or `contract:` pointer on §check-spec-pointer's directive surface, `CANON_KIT_SPEC_POINTER_SURFACE`'s selection where set and the shared one otherwise, resolved to its path.

Its **Honest limits** paragraph gains (**Not yet applied**):

> A set `CANON_KIT_SPEC_POINTER_SURFACE` that leaves a source out drops that source's directive edges, so a doc reached only through them is reported unreached.

Its walk roots in `native/src/gates/mod.rs`, its declared knobs and its descriptor's `couples=` gain the knob as delta 1's do.

**Test.** `check-doc-reach/good/`: the own knob selects a source of a language the shared selection leaves out, and a doc is reached only by that source's directive, the source itself being reached or a root. `bad/` keeps its findings with the knob unset, so the fallback stays covered.

## Producers and consumers

- **`CANON_KIT_SPEC_POINTER_SURFACE`** — set by a consumer in its canon-kit knob file; read by `check-spec-pointer`'s directive pass and `check-doc-reach`'s directive edge, both through `comment_surface`, and by the two descriptors' `couples=`, so a commit that edits a file only this knob selects triggers both gates.
- **Seam.** The knob and its fallback are kit mechanism. The globs are consumer config. This repository binds nothing: its crate is on the shared knob and both judgments are wanted there.
- **Every other caller of `comment_surface`** — `check-comment-tier`, `check-scaffold-marker`, `check-todo-task-liveness`, `check-deprecation-task` and drift-kit's deprecated-surface reading keep the knob they pass today.
- **Narrowed corpus: none by default.** An empty knob is today's selection. A consumer that sets it chooses the corpus, and the honest limit above says what it gives up.

## Existing sections updated

The roster comes from `git grep -nE "comment_surface\(|CANON_KIT_(TODO_TASK|DEPRECATION|COMMENT)_SURFACE"` over the tracked tree at this amendment's parent commit.

- `canon-kit/SPEC.md` — §Layout and configuration, §The shared spec adapters, §check-spec-pointer (delta 1); §check-doc-reach (delta 2).
- `canon-kit/checks/check-spec-pointer.gate` — `couples=` (delta 1).
- `canon-kit/checks/check-doc-reach.gate` — `couples=` (delta 2).
- `canon-kit/gate-tests/check-spec-pointer/` — both cases (delta 1).
- `canon-kit/gate-tests/check-doc-reach/` — the `good/` case (delta 2).
- `native/src/spec.rs` — the constant and the selector test (delta 1).
- `native/src/gates/spec_pointer.rs` — the selector it passes (delta 1).
- `native/src/gates/doc_reach.rs` — the selector it passes (delta 2).
- `native/src/gates/mod.rs` — both gates' walk roots and declared knobs (deltas 1, 2).
- `native/src/knobs/canon_kit.rs` — the knob's row (delta 1).
- `docs/check-graph.html` — generated, from the two descriptors (deltas 1, 2).

gate-sdk/SPEC.md's rows for the two gates name the shared primitive and stay true, since the crate's language reaches both through the fallback.

## Retired spellings

- None — every present name keeps its meaning.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the knob and its two readers.
- [ ] **Instruction surfaces: instruction only** — the knob is described in canon-kit/SPEC.md alone; `canon-kit/README.md`'s line on `check-comment-tier` stays.
- [ ] **Merged with no information lost** — each replacement re-phrases the text it refines; the merged spec reads as one document alone.
- [ ] **Released changes declared** — `.workflow/release-declarations.md` names the new knob, its empty default and that `check-doc-reach` follows it.
- [ ] **Amendment deleted** — this file removed on merge; none remain in the kit's directory (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `check-amendment-retired-spelling` is clean over the declaration above.
- [ ] **Gaps filed** — a gap found on the way is filed, a causal one closed in the session.

**Known limits.** A consumer that sets the own knob to add one language names its whole set again, and a language later added to the shared knob does not follow. This is the contract the two existing knobs carry.
