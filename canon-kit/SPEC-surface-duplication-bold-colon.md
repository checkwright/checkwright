# SPEC amendment — a bold term followed by a colon is a definition lead-in

`check-surface-duplication` reads a definition as a bold lead-in opening a block, in three punctuations: `**Term.**`, `**Term** —` and `**Term** -`. A page defining a glossary term as `**Term**: text`, a common markdown definition form, is not read, so two pages defining one term that way pass. This amendment widens the lead-in to the bold-then-colon form. The section also gains the shape list, which today only the crate's comment and unit test state.

## What changes

### (1) The lead-in shapes are four, `**Term**:` among them, and the section names them {design-bearing} {user-facing: a page defining a glossary term as `**Term**:` now reds where it passed, and a glossary's `**Term**:` entries join its term set}

canon-kit/SPEC.md §check-surface-duplication gains, after the invariant paragraph (**Not yet applied**):

> **A bold lead-in** is a line opening a block (after a blank line, a heading, or as a list item), comments and the bullet stripped, that begins with a bold run in one of four definition punctuations: `**Term.**`, `**Term**:`, `**Term** —` and `**Term** -`. The term is the bold run's text, backticks and a trailing period dropped, compared case-insensitively. Narration that bolds a phrase without one of the four, mid-sentence or bare, is not a lead-in. The glossary's term set and every surface's findings read the same shapes, so a glossary written in one punctuation is held against surfaces written in another.

- **Why the colon after the bold run.** `**Term**:` is the form the ask reports, and the one a markdown author reaches for where a definition list is not rendered. It is the same structure as `**Term** —`, a bold term then a separator, with the separator a colon.
- **Why the section owns the list.** The section said "bold lead-in" and left the shapes to `definition_lead_in` in `native/src/gates/surface_duplication.rs`, whose `spec:` comment cites a list the section did not hold. A widened verdict is a contract change, so the list moves into the owner doc and the comment points at it.
- **Both halves widen.** The scan reading a surface's lead-ins is the one reading the glossary's body, so a glossary's `**Term**:` entries join its term set. A glossary written in that form was unread before; it now holds surfaces to those terms.

### (2) The reader, its unit test and the fixtures take the shape {mechanical}

- **The reader.** `definition_lead_in` accepts a bold run closed by `**:`, and its `spec:` comment names the four punctuations the section now lists.
- **The unit test.** `only_the_three_definition_punctuations_are_lead_ins` is renamed for four and takes `**Widget**: a unit of work.` among its positives, and `**Widget**:` with nothing after it among them too, as `**Widget.**` alone is; the existing negatives stay.
- **The fixtures.** `bad/` adds a glossary term per lead-in shape and a non-glossary surface defining each in that shape, so each shape carries its own finding in `bad/expect.txt`; `good/` adds the colon-form term to its glossary and a valved introduction on its vision page.

## Producers and consumers

- **The shape list.** Producer: canon-kit/SPEC.md §check-surface-duplication, implemented by `definition_lead_in`. Consumers: the glossary term-set read and the surface scan, both through `scan_surface`.
- **The finding.** Producer: the gate. Consumer: the align-tier session, which removes the second definition or valves it with `vision-introduces:` / `spec-introduces:`.
- **Red conditions on the narrowing.** The widening reds a colon-form definition of a glossary term on a configured surface that passed before; a consumer meets it at its next align-tier run and valves or removes it. This tree registers the gate in no `gates.list`, so no verdict here moves.

## Existing sections updated

- `canon-kit/SPEC.md` — §check-surface-duplication, the lead-in paragraph (delta 1).
- `docs/canon-kit/SPEC.md` — the mirror, regenerated (delta 1).
- `native/src/gates/surface_duplication.rs` — `definition_lead_in`, its `spec:` comment and the unit test (delta 2).
- `canon-kit/gate-tests/check-surface-duplication/` — the `good/` and `bad/` cases (delta 2).

The roster is from `grep -rn "definition_lead_in\|check-surface-duplication" --include=*.rs --include=*.md --include=*.gate .` over the tree at rev 6d87ad720.

## Retired spellings

- None — the three existing punctuations stay lead-ins and no name changes; the unit test's rename is a test name, no spelling a reader types.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the widened shape set.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared, and none made.
- [ ] **Battery and suites** — the full battery green and the canon-kit fixture suite run.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
