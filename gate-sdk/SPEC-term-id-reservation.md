# SPEC amendment: term-id-reservation

Pairs `term-retired-id-reservation`. §The lexicon promises that `--emit term-retired` printing no row means check-tree-terms records no `[TERM-RETIRED]`, but a consumer's `# rule:` line may name either lexicon id, and the gate prints a configured id beside its own. The two ids become the lexicon's alone.

**Direction (queue entry):** the lexicon's ids reserved against a pattern file's `# rule:` line, with a fixture case. **Shape (lead decision, not a ruling):** a `# rule:` line naming `TERM-RETIRED` or `TERM-COLLISION` is refused at exit 2, so "no row" holds unconditionally; narrowing the sentence was declined.

**What the tree does today**, each bullet with the probe that settled it:

- `line_ids` in `native/src/gates/tree_terms.rs` puts three kinds of id into one record set: each ERE pattern's `# rule:` id, each deny-term list term's id, and `TERM-RETIRED` for a retired name. A consumer id equal to `TERM-RETIRED` therefore prints the lexicon's record. Probe: `grep -n 'fn line_ids' -A12 native/src/gates/tree_terms.rs`.
- Both id sources check a `# rule:` token against the class shape alone. `deny_terms::parse_lines` tests `(g.id_ok)(token)`, which is `sarif::is_class` for both the `PATTERNS` grammar (the ERE pattern files) and the `CLASS` grammar (the deny-term lists and check-binary-strings' shape lists). No id is reserved. Probe: `grep -n 'pub const CLASS\|pub const PATTERNS\|id_ok' native/src/deny_terms.rs`.
- The files check-tree-terms reads are shared. The message pattern files are read by check-commit-msg through `PATTERNS`, and the deny-term lists by check-path-names and check-binary-strings through `deny_terms::read`. Probe: `grep -rn 'deny_terms::read(\|deny_terms::PATTERNS' native/src/gates`.
- This tree spells neither id on a `# rule:` line. Probe: `git grep -n 'rule: *TERM-'`, exit 1.
- The grammar and the lexicon arm are released. `native/src/lexicon.rs` and `--emit-term-retired` exist at v0.69.0, as does the `# rule:` grammar. Probe: `git cat-file -e v0.69.0:native/src/lexicon.rs`; `git show v0.69.0:native/src/emit/mod.rs | grep -c emit-term-retired`.

## What changes

### (1) The two ids are reserved in every file check-tree-terms reads ids from {design-bearing} {user-facing: tightens the `# rule:` grammar of the ERE pattern files and the deny-term lists, refusing two ids at exit 2}

**Decision (spec stage, confirmed by the lead at align, 2026-12-05, lead decision, not a ruling):** the reservation covers both id sources that `line_ids` merges, the pattern files and the deny-term lists. Reserving the pattern files alone would leave a term list's `# rule: TERM-RETIRED` forging the same record, and "no row" would still not hold. It binds each such file at its grammar, not at check-tree-terms' read. Otherwise one file would be accepted by check-commit-msg, check-path-names or check-binary-strings and refused by check-tree-terms. check-binary-strings' shape lists are left alone, since check-tree-terms never reads them.

**Not yet applied.** In gate-sdk/SPEC.md §The deny-term list, the second paragraph's `# rule:` sentences read:

> A line `# rule: <ID>`, `<ID>` matching the class grammar (§Output contract) and naming neither id the lexicon reserves, `TERM-RETIRED` and `TERM-COLLISION` (§The lexicon), names the rule id of every term after it until the next such line or the file's end; a term before the first takes the reading gate's default id. A malformed `# rule:` line, one whose id fails the grammar or names a reserved id, is exit 2, naming the file and line and never the line's id or its neighbours; a reserved id's refusal names the two reserved ids.

§The deny-term list's attribute paragraph gains, after "The ERE pattern files take `except` and `scope`": "and refuse the two reserved ids as a term list does". §The deny-term list's **The seam ruling** reads "consumer config is every term and every id but the two the lexicon reserves". §The lexicon's `--emit term-retired` sentence keeps "No row means the gate, run from the repository root, records no `[TERM-RETIRED]`", and gains a clause after it: "no consumer list can name that id (§The deny-term list)".

In `native/src/deny_terms.rs`, a grammar carries the ids it reserves. `PATTERNS` and the grammar `read` parses deny-term lists with both reserve `TERM-RETIRED` and `TERM-COLLISION`. `deny_terms::read_lists` takes the grammar as a parameter, `read` passing the reserving one and check-binary-strings' shape-list caller passing a grammar reserving none. A reserved token refuses through a `Why` arm of its own, whose `described` text names the two ids and cites §The deny-term list. The two ids are one constant pair shared with `native/src/gates/tree_terms.rs`' `RETIRED_ID` and `COLLISION_ID`, never spelled twice.

### (2) The cases {mechanical}

**Not yet applied.**

- `native/src/deny_terms.rs`' tests cover both grammars. A `# rule: TERM-RETIRED` and a `# rule: TERM-COLLISION` line are each refused, and the refusal names the line and not the term after it. `TERM-RETIRED-X` and `TERMS-RETIRED` parse, because the reservation is exact. A shape list naming either id still parses.
- `gate-sdk/gate-tests/check-tree-terms.test.sh` adds three cases. A pattern file named by `GATE_SDK_TREE_TERMS_PATTERN_FILES` holding `# rule: TERM-RETIRED` is exit 2 naming its file and line. A deny-term list holding `# rule: TERM-COLLISION` is exit 2 the same way. In the lexicon sandbox, `--emit term-retired` and the gate both refuse that list at 2, so no tree prints a clean count beside a forged record.
- §check-tree-terms' *The lexicon cases* paragraph names these cases.

### (3) The declarations {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains four bullets under *New and tightened gates*, one per gate, because the section's lead tokens are the release's allowed-red set (installer/SPEC.md §The upgrade contract) and an adopter's file can red any of the four. The `# rule:` grammar and the lexicon ids are released at v0.69.0, so each declares a tightening: a `# rule:` line naming `TERM-RETIRED` or `TERM-COLLISION` is refused at exit 2, and the remedy is to rename the rule id (gate-sdk/SPEC.md §The deny-term list). The bullets differ in the file each gate reads:

- `check-tree-terms`: an ERE pattern file or a deny-term list it reads.
- `check-commit-msg`: an ERE pattern file, which it shares with check-tree-terms by default.
- `check-path-names`: a deny-term list.
- `check-binary-strings`: a deny-term list. Its shape lists are untouched.

No *Knob changes* or *Behavior changes* bullet is owed.

## Producers and consumers

- **The reserved-id refusal.** Producer: `deny_terms::parse_lines` under a grammar reserving the two ids. Consumers: check-tree-terms (tip and range modes, through `read_patterns` and `deny_terms::read`), check-commit-msg (through `PATTERNS`), check-path-names and check-binary-strings (through `deny_terms::read`), `--emit term-retired` (through the gate's set), each at exit 2.
- **The reserved pair.** Producer: the one constant pair in the crate. Consumers: the grammars that reserve it, `line_ids`' retired record, the collision record.
- **Point 2.** No name is minted: the two ids are existing names.
- **Point 5.** One narrowing, the admitted `# rule:` ids. Red condition: a consumer list naming either id meets exit 2 where it was read. Nothing green turns red in this tree, by the `git grep` probe above.
- **Point 6.** No corpus member is newly obliged. The kits ship no pattern file or term list naming either id.

## Existing sections updated

Roster probe: `git grep -n -e 'rule: <ID>' -e 'every term and every id' -e 'No row means' -- gate-sdk/SPEC.md docs/`, run over those paths. The `docs/` hits are the generated mirror of gate-sdk/SPEC.md, a published release note, which is frozen, and an unrelated queue-kit sentence.

- gate-sdk/SPEC.md §The deny-term list: the `# rule:` and refusal sentences, the attribute paragraph, the seam ruling (delta 1).
- gate-sdk/SPEC.md §The lexicon: the `--emit term-retired` guarantee (delta 1).
- gate-sdk/SPEC.md §check-tree-terms: *The lexicon cases* paragraph (delta 2).
- `native/src/deny_terms.rs`, `native/src/gates/tree_terms.rs` (deltas 1, 2).
- `gate-sdk/gate-tests/check-tree-terms.test.sh` (delta 2).
- `.workflow/release-declarations.md` (delta 3).
- The generated projection `docs/gate-sdk/SPEC.md`, regenerated by the command `docs/generated-projections.md` rosters (delta 1).

## Retired spellings

- None — the two ids keep their spelling, and no name is minted or retired.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for the refusal and the reserved pair.
- [ ] **Instruction surfaces: instruction only:** the refusal names the file, the line and the reserved ids, and says to rename the rule id. It carries no grounds.
- [ ] **Merged with no information lost:** §The deny-term list owns the reservation once, and §The lexicon points to it.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `term-retired-id-reservation` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
