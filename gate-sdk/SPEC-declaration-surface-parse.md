# SPEC amendment: declaration-surface-parse

Pairs `declaration-surface-parse`. The release declaration surface admitted a Behavior changes bullet with no bold lead token, which the note grammar refuses. No gate reads that section's grammar at the surface's own commit, so the defect surfaced at close's composition rather than where it was appended. This amendment widens the one gate already holding the surface to the grammar at every commit, `check-tightened-gates-grammar`, from the gates section to every section the surface carries.

**What the tree does today**, each bullet with the probe that settled it:

- `check-tightened-gates-grammar` reads the surface at every commit, but only its gates section, and reports a gates bullet whose lead token is unreadable. Probe: `grep -n "release-declarations.md\|section_tokens" native/src/gates/tightened_gates_grammar.rs`.
- `check-release-declaration-parity` reads the surface's every section, but only while a note is under composition, and compares token sets rather than holding each bullet to the grammar. Probe: installer/SPEC.md §The upgrade contract, the parity paragraph, and `grep -n "fn rule" native/src/gates/release_declaration_parity.rs`.
- `check-release-change-declared` reads the behavior and authoring bullets' tokens at pre-commit for removed tools and changed templates, and an unreadable bullet is no token to it, never a finding. Probe: gate-sdk/SPEC.md §upgrade-smoke, the four-transitions paragraph.
- Each role's token rule is already a method on the role, read through one holder. Probe: `grep -n "fn token_rule" native/src/release_sections.rs` and `grep -n "pub enum TokenRule" native/src/declaration.rs`.

## What changes

### (1) The surface arm reads every section {mechanical} {user-facing: a commit appending a knobs, authoring or behavior bullet with no readable lead token to the release declaration surface goes from pass to red}

**Not yet applied** — installer/SPEC.md §The upgrade contract, the gates-section paragraph's sentence "It also holds the release declaration surface's gates-section bullets to the same lead-token grammar at every commit." becomes:

> It also holds the release declaration surface's bullets to the note grammar at every commit, in every section the surface carries, each by its role's lead-token rule from the roster table: a gate name in the gates section, a backticked token in Knob changes, a bolded one in Gate-authoring changes and Behavior changes. The Platforms role is not read from the surface, which carries none because composition derives it. A bullet whose lead token is unreadable is a finding naming the surface, the section and the bullet, with that section's rule as the remedy.

The rest of that paragraph stands: an absent or empty section is accumulation, and registry membership is not asserted. gate-sdk/SPEC.md §upgrade-smoke's four-transitions paragraph, ending "`check-tightened-gates-grammar` holds the published corpus's gates sections to it.", gains: "and the surface's every section at each commit." The gate keeps its name: its claim is the declaration grammar the smoke and close read, and a second gate reading the same file through the same holder would split one claim in two.

The gate's help line names each section's rule, read off the roster, never a literal per section. Its clean line counts the surface's sections read.

### (2) The fixtures and unit tests {mechanical}

**Not yet applied** — `scripts/gate-tests/check-tightened-gates-grammar/bad/` gains a surface whose Behavior changes section carries a bullet with no bold lead token, and whose Knob changes section carries one with an unbackticked lead. `good/` gains a surface carrying one well-formed bullet in each of the gates, knobs, authoring and behavior sections. A unit test in `native/src/gates/tightened_gates_grammar.rs` pins a surface section under an alias heading read by its role's rule.

## The seam

Kit mechanism: none moves; the gate is this repo's `scripts/` member of the declaration cohort. The grammar stays installer/SPEC.md §The upgrade contract's, read through gate-sdk/SPEC.md §lib/declaration.sh's holder.

## Producers and consumers

- **The surface finding.** Producer: `check-tightened-gates-grammar` at pre-commit, through `scripts/gates.list`. Consumer: the session appending the bullet, which reads the section's rule.
- **Point 2, roster-holding readers.** The surface's sections, read from `release_sections::roster()`; no section literal is added. Probe: `grep -n "roster()" native/src/gates/tightened_gates_grammar.rs`.
- **Point 5, widening, no narrowing.** New red: a knobs, authoring or behavior bullet on the surface with no readable lead token. Probe: `bash gate-sdk/bin/run-gates.sh --only check-tightened-gates-grammar` over today's surface, which must stay green at merge.
- **Fields.** None added.

## Existing sections updated

Roster probe: `git grep -n "check-tightened-gates-grammar" -- . ':!docs'` over the tracked tree.

- `installer/SPEC.md` §The upgrade contract, the gates-section paragraph (delta 1).
- `gate-sdk/SPEC.md` §upgrade-smoke, the four-transitions paragraph (delta 1).
- `native/src/gates/tightened_gates_grammar.rs` (deltas 1 and 2).
- `scripts/gate-tests/check-tightened-gates-grammar/` (delta 2).
- `docs/installer/SPEC.md` and `docs/gate-sdk/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — the gate keeps its name and output prefix.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help line names each section's rule and carries no grounds.
- [ ] **Merged with no information lost** — the surface read is stated once, in §The upgrade contract.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `declaration-surface-parse` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
