# SPEC amendment — the count adapter's collection nouns take an extra that appends

Amends `canon-kit/SPEC.md` for queue entry `count-collections-append`. canon-kit/SPEC.md says a consumer appends its governed plurals to `CANON_KIT_COUNT_COLLECTIONS`, but a knob file's value replaces an array knob whole, so a consumer following the SPEC silently drops the seven bundled nouns: an adopter's planted "two rules" passed with only `panels` set. The knob joins the bundled vocabularies that are extended, never restated: `CANON_KIT_COUNT_COLLECTIONS_EXTRA` appends, and the base keeps its replace semantics as the valve that drops a bundled noun.

**Append through an extra, the base still replacing (scope decision, carried).** Both readings are a consumer's choice: one adding `panels` wants the bundled nouns kept, and one whose tree has no stages wants `stages` gone. The extra pair is the shape canon-kit already ships for that choice, read by the one union function every such pair goes through, so no new mechanism is owed.

Refused:

- *Making the base itself append.* A consumer could then never drop a bundled noun, and the one array in the kit with append semantics would read differently from every other array knob.

## What changes

### (1) The extra joins the bundled-vocabulary pairs {design-bearing} {user-facing: a consumer adds its own governed plurals with CANON_KIT_COUNT_COLLECTIONS_EXTRA and keeps the bundled ones; setting CANON_KIT_COUNT_COLLECTIONS still replaces them}

`canon-kit/SPEC.md` §Layout and configuration, the list under "**A bundled vocabulary is extended, never restated.**", gains a first bullet (**Not yet applied**):

> - `CANON_KIT_COUNT_COLLECTIONS` and `CANON_KIT_COUNT_COLLECTIONS_EXTRA`;

The paragraph after the list, "A temporal or authority marker set whose base and extra are both empty is malformed config.", reads (**Not yet applied**):

> A temporal or authority marker set, or the collection nouns, whose base and extra are both empty is malformed config.

The knob bullet opening "`CANON_KIT_COUNT_COLLECTIONS` — array of collection-noun plurals" replaces ", to which a consumer appends its own governed plurals." with (**Not yet applied**):

> ; a consumer adds its own governed plurals in `CANON_KIT_COUNT_COLLECTIONS_EXTRA`, default empty, and sets the base only to drop a bundled one.

### (2) Every reader takes the union {mechanical}

The count adapter's resolve step, the one place the nouns are read, reads them through `spec::vocabulary` over the pair, so both its callers, `check-manifest-count` and `check-comment-tier`'s count override, take the union. The kit's validator refuses the nouns only where the base and the extra are both empty, as it does the marker sets. Each gate's knob roster in the crate's gate table names the extra beside the base.

Three statements that name the base as where the nouns enter name the pair instead (**Not yet applied**):

- §The shared spec adapters, the count adapter's bullet: "so a consumer's `CANON_KIT_COUNT_COLLECTIONS` vocabulary enters once" reads "so a consumer's collection nouns, `CANON_KIT_COUNT_COLLECTIONS` and its extra, enter once".
- §check-manifest-count: "Collection nouns are `CANON_KIT_COUNT_COLLECTIONS`, default the plurals …. It is the one place consumer vocabulary enters, and it enters as config." reads "Collection nouns are `CANON_KIT_COUNT_COLLECTIONS`, default the plurals …, followed by `CANON_KIT_COUNT_COLLECTIONS_EXTRA`. The pair is the one place consumer vocabulary enters, and it enters as config."
- §check-comment-tier: "over the same `CANON_KIT_COUNT_COLLECTIONS`" reads "over the same collection nouns", and "the nouns enter through `CANON_KIT_COUNT_COLLECTIONS`" reads "the nouns enter through `CANON_KIT_COUNT_COLLECTIONS` and its extra, and the wedge through `CANON_KIT_COUNT_WEDGE_WORDS`", the comma keeping "its extra" from reading as a third source of the wedge.

### (3) This repo stops restating the default {mechanical}

`scripts/canon-config.knobs` sets `CANON_KIT_COUNT_COLLECTIONS` to its seven bundled nouns, the default spelled again. The seven lines are deleted, so the tree reads the bundled default; no verdict moves, since the value is unchanged.

### (4) Cases {mechanical}

`canon-kit/gate-tests/check-manifest-count.test.sh` gains two cases over its sandbox: the extra set to `contracts` with the base unset, where a restated total of a bundled noun and one of `contracts` both red; and the base and extra both set empty, refused at exit 2 naming the knob. Its existing case, the base set to `contracts`, stays as the replace reading. A unit test of the adapter's resolve step pins the base followed by the extra.

## Producers and consumers

- **Producers:** the consumer's `scripts/canon-config.knobs` sets the extra; the adopter who reported the defect binds `panels` there.
- **Consumers:** `spec::CountGrammar::resolve` (`native/src/spec.rs`), called by `native/src/gates/manifest_count.rs` and `native/src/gates/comment_tier.rs`; the kit's validator; each gate's knob roster.
- **Red on narrowing:** none. The base reads as today, and a tree that leaves the extra empty reads the same nouns.
- **Release surface:** `.workflow/release-declarations.md` gains one `Knob changes` bullet for the new knob, saying the base replaces and the extra appends, with the probe: a knob file that sets `CANON_KIT_COUNT_COLLECTIONS` and meant to append moves its own nouns to the extra.

## Existing sections updated

The roster is from `git grep -n "COUNT_COLLECTIONS"` and `grep -rn "CountGrammar::resolve" native/src` over the tracked tree outside `docs/posts`, read for each statement of where the nouns enter and each reader of them.

- `canon-kit/SPEC.md` §Layout and configuration — delta 1.
- `canon-kit/SPEC.md` §The shared spec adapters, §check-manifest-count and §check-comment-tier — delta 2.
- `native/src/spec.rs` — the resolve step, delta 2.
- `native/src/knobs/canon_kit.rs` — the extra's row and the both-empty validation, deltas 1 and 2.
- `native/src/gates/mod.rs` — the two gates' knob rosters, delta 2.
- `scripts/canon-config.knobs` — delta 3.
- `canon-kit/gate-tests/check-manifest-count.test.sh` — delta 4.
- `.workflow/release-declarations.md` — delta 1.
- `docs/canon-kit/SPEC.md` — deltas 1 and 2, regenerated.
- `docs/check-graph.html` — delta 2, regenerated where a gate's coupling moves.

## Retired spellings

- None — "to which a consumer appends its own governed plurals" is a sentence and leaves with its rewrite; no name is retired.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
