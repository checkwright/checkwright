# SPEC amendment — check-surface-duplication reads the colon inside the bold run

Amends `canon-kit/SPEC.md` for queue entry `surface-dup-inner-colon`. `check-surface-duplication` reads four definition lead-ins, `**Term.**`, `**Term**:`, `**Term** —` and `**Term** -`, and not `**Term:**`, the colon inside the bold run. A definition duplicated in that form passes. The form fails twice over: a surface's `**Widget:** a unit of work.` is no lead-in, and a glossary written as `**Widget:** …` yields the term `widget:`, colon kept, which no surface's term ever equals.

**The inner colon joins the set (stage decision).** The open question was whether it should. It should: the dotted form already reads its period inside the run, and a writer places a colon inside or outside the bold as house style, never as a different statement. The term derivation drops the trailing colon as it drops the period, so the glossary's term set and the surface scan agree whichever side of the closing stars the colon sits.

Refused:

- *Any punctuation before the closing stars.* A question mark or an exclamation inside a bold run marks emphasis, never a definition, so the set widens by the one form a definition takes and no further.

## What changes

### (1) The fifth lead-in {design-bearing} {user-facing: check-surface-duplication flags a glossary term defined on another surface as **Term:**, and a glossary written that way yields its terms without the colon}

`canon-kit/SPEC.md` §check-surface-duplication, the paragraph opening "**A bold lead-in**", is replaced with (**Not yet applied**):

> **A bold lead-in** is a line opening a block (after a blank line, a heading, or as a list item), comments and the bullet stripped, that begins with a bold run in one of five definition punctuations: `**Term.**`, `**Term:**`, `**Term**:`, `**Term** —` and `**Term** -`. The term is the bold run's text, backticks and one trailing period or colon dropped, compared case-insensitively. Narration that bolds a phrase without one of the five, mid-sentence or bare, is not a lead-in. **Honest limit:** a label such as `**Note:**` opening a block is a lead-in, so it reds where its word is a glossary term, and the surface's valve passes it.

`native/src/gates/surface_duplication.rs`: `definition_lead_in` takes a colon as the byte before the closing stars as it takes a period, and `lead_in_head`, the one derivation both scans share, drops one trailing `.` or `:`.

### (2) Cases {mechanical}

- The fixture pair's `bad/` case gains a fifth term defined in the inner-colon form, in its glossary's table and body and on its vision surface, and `expect.txt` gains its finding line.
- The unit test `only_the_four_definition_punctuations_are_lead_ins` is renamed for five and gains `**Widget:** a unit of work.` and `**Widget:**` as lead-ins and `**:**` as none; a unit test pins `lead_in_head` reading `Widget:` as `widget`.
- The unit test comment naming "the three definition punctuations" names five.

## Producers and consumers

- **Producers:** a consumer's glossary and its configured non-glossary surfaces, written in the inner-colon form.
- **Consumers:** `definition_lead_in` for the surface scan and `lead_in_head` for both scans, in `native/src/gates/surface_duplication.rs`. No other gate reads them.
- **Red on narrowing:** the gate reds where it passed: an inner-colon definition of a glossary term on a configured surface, and, in a glossary written in that form, every surface definition its terms now match. This tree registers the gate nowhere, so its battery does not move.
- **Release surface:** `.workflow/release-declarations.md` gains one `New and tightened gates` row for `check-surface-duplication`, with the probe: run the gate, and value or reword each new finding.

## Existing sections updated

The roster is from `git grep -n -i -E "definition punctuation|bold-lead-in|Term\*\*:"` over the tracked tree outside `docs/posts`, read for each statement of the lead-in set; the other bold-lead-in readers it finds, in queue-kit, doctrine-kit and the rule-citation gate, read their own shapes and are untouched.

- `canon-kit/SPEC.md` §check-surface-duplication — delta 1.
- `native/src/gates/surface_duplication.rs` — `definition_lead_in`, `lead_in_head`, their spec comments and unit tests, deltas 1 and 2.
- `canon-kit/gate-tests/check-surface-duplication/bad/GLOSSARY.md`, `canon-kit/gate-tests/check-surface-duplication/bad/VISION.md` and `canon-kit/gate-tests/check-surface-duplication/bad/expect.txt` — delta 2.
- `.workflow/release-declarations.md` — delta 1.
- `docs/canon-kit/SPEC.md` — delta 1, regenerated.

## Retired spellings

- None — the lead-in set widens and no name leaves; the unit test's rename is a function name no other surface cites.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
