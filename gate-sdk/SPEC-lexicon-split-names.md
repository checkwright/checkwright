# SPEC amendment: lexicon split names

Pairs `tree-terms-verb-flag-form`. A lexicon's retired name hits a line only as one contiguous run (gate-sdk/SPEC.md §The lexicon), so a retired command form whose flag is separated from its verb by other arguments is never found: a lexicon retiring `tool grant --release` passes a tracked line reading `tool grant --item X --release`. This amendment adds a **split** retired name, a head and a tail joined by a standalone `...`, that hits where the tail follows the head on the same command.

**What the tree does today**, each bullet with the probe that settled it:

- One matcher serves every retired-name reader. Probe: `grep -rn "lexicon::mentions\|mentions(" native/src --include=*.rs`, reaching `gates/tree_terms.rs` `line_ids` (the tip scan and `--range`, one per-path filter), `gates/commit_msg.rs` `retired_records`, `emit/term_retired.rs`, and `emit/term_overlap.rs`, which matches tool **terms**, never retired names.
- The contiguous read is the whole rule: `mentions` collapses the line's blanks and tests one window with a non-word byte on each side. Probe: `native/src/lexicon.rs` lines 50–63.
- No lexicon this repo declares holds a standalone `...` word in a retired field, so the new reading moves no current verdict here. Probe: `grep -nP "\t.*(^|[ \t])\.\.\.([ \t]|$)" gate-sdk/templates/lexicon.list`, no hit; `GATE_SDK_LEXICONS` names that file alone (`scripts/gate-sdk-config.knobs`).
- A `-` beside a name is a non-word byte, so a contiguous retired `--release` already hits `--release-all`. Probe: `word_byte` at `native/src/lexicon.rs` line 46. The split form's tail takes its own right edge for that reason (delta 1).

**Why a spelling inside the retired field and not a directive line or a new column.** The row's retired names already are the open list a verb-plus-flag form belongs to, and every reader takes them through one parser, so a field spelling reaches all four reading arms with no second grammar. A directive line, the deny-term list's attribute precedent (§The deny-term list), suits a reader an older binary may skip because skipping there refuses more. Here a skip would read less, so the cost moves to the field: an older binary reads a split name as a contiguous name that rarely hits, the honest limit stated in delta 1.

**Why `...`.** A standalone three-dot word is the ellipsis a command synopsis writes for "other arguments here", so a row reads as what it retires. A probe shows no current retired name spells it.

## What changes

### (1) The split retired name {design-bearing} {user-facing: the entry's deliverable as filed from an adopter ask — a lexicon entry kind for a verb plus a flag, spelled as a retired name holding a standalone `...` word between its head and its tail, the lead's ruling at align keeping that form, hitting where the tail follows the head on the same command, bounded by end of line or a shell separator}

**Not yet applied.** gate-sdk/SPEC.md §The lexicon's retired-name bullet re-phrases to:

> - Each `<retired name>` is a spelling the term replaced, trimmed and non-empty, compared as a term is. A name holding the standalone word `...` is a **split name**: its **head** is the text before that word and its **tail** the text after it, each non-empty, for a form whose parts other words may separate.

The malformed-row sentence, "a second row for one term and context, or a retired name equal to a term the same file defines in the same context, is malformed", becomes "a second row for one term and context, a retired name equal to a term the same file defines in the same context, or a retired name holding `...` as a word more than once or with an empty head or tail, is malformed".

The paragraph "**A name hits a line**" gains, after its worked examples:

> A split name hits where its head hits, by the rule above, and its tail occurs later in the same command: after the head, with no `;`, `|` or `&` between them, preceded by a blank and followed by the line's end, a blank, `=` or one of those three bytes. A retired `tool grant ... --release` hits `tool grant --item X --release` and `tool grant --release=now`, never `tool grant --release-all`, `tool grant x; other --release` or `other --release`.

And the bullets under it gain:

> - **Why the tail has its own right edge.** A tail is a flag or an operand, which a `-` continues: a contiguous `--release` hits `--release-all` by the neighbour rule, which a flag form must not. **Honest limit:** the command boundary is a byte set, read without quoting, so a `;` inside a quoted argument ends the command early, and a line in prose is read as a command. A binary older than this reading takes a split name as a contiguous one, hitting only a line that spells the three dots.

In code, `native/src/lexicon.rs`:

- `parse` refuses the two new malformed shapes, naming the retired field, as it names the others.
- A new `retired_hits(line, name)` reads a split name as above and delegates a whole name to `mentions`; `mentions` keeps its one reading, so `--emit term-overlap`'s tool-term match is unmoved.
- `gates/tree_terms.rs` `line_ids`, `gates/commit_msg.rs` `retired_records` and `emit/term_retired.rs` call `retired_hits` where they call `mentions` on a retired name today. Each reader's record and row print the name as its row spells it, so no output shape moves.
- Unit cases beside the `mentions` tests: each hit and miss the replacement text names, a tail at the line's end, a tail before `|`, a split name folded for case, and the two malformed shapes.

### (2) The sandbox and range cases {mechanical}

**Not yet applied.** §check-tree-terms' lexicon-cases paragraph gains: "A split retired name reds a line separating its head and tail and stays clean on a line a `;` parts, and a row with two `...` words is exit 2." `check-tree-terms.test.sh` gains those three cases in its lexicon sandbox. `commit-msg-range.test.sh`'s message arm gains one: a message spelling a split name's head and tail, the commit after the retiring one, reds `[TERM-RETIRED]`. `--emit term-retired` gains one case printing a split name's row whole.

### (3) The release declaration {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains, under New and tightened gates: `check-tree-terms` — tightened: a retired name holding a standalone `...` now hits where its tail follows its head on one command. Problem: a retired command form with an argument between its verb and its flag passed. Probe: `grep -nP "\t.*(^|[ \t])\.\.\.([ \t]|$)" <each GATE_SDK_LEXICONS file>`; a hit is a row whose reading moves, and none means nothing to do.

## Producers and consumers

- **The split name.** Producer: a consumer's own lexicon row, the field it already writes. Consumers: `lexicon::parse` (the malformed shapes) and `retired_hits`, through the three retired-name readers (delta 1).
- **The hit.** Producer: `retired_hits`. Consumers: the tip scan and `--range` through `line_ids`, the message arm under `GATE_SDK_COMMIT_MSG_RETIRED`, and `--emit term-retired`, each printing as today (delta 1).
- **Point 2.** The kits' own lexicon, `gate-sdk/templates/lexicon.list`, is the one roster-holding surface a consumer copies the grammar from; its header comment states the row grammar, which the split name leaves true.
- **Point 5.** No corpus narrows: the reading widens what hits, and the probe above shows no row here whose reading moves.

## Existing sections updated

Roster probe: `grep -rn "mentions(" native/src --include=*.rs`; `grep -n "lexicon cases\|term-retired.*cases\|message arm's cases" gate-sdk/SPEC.md`.

- `gate-sdk/SPEC.md` §The lexicon (delta 1) and §check-tree-terms' test inventory (delta 2).
- `docs/ddd.md`, whose retired-name paragraph gains one sentence on the split name (delta 1).
- `native/src/lexicon.rs`, `native/src/gates/tree_terms.rs`, `native/src/gates/commit_msg.rs`, `native/src/emit/term_retired.rs` (delta 1).
- `gate-sdk/gate-tests/check-tree-terms.test.sh`, `gate-sdk/gate-tests/commit-msg-range.test.sh` (delta 2).
- `.workflow/release-declarations.md` (delta 3).
- `.workflow/surface-ceiling.txt`, re-stamped with the growth it ratchets (all deltas).
- `docs/gate-sdk/SPEC.md`, `docs/llms-full.txt` (all deltas).

## Retired spellings

- None — no delta retires a spelling; the contiguous reading stays every whole name's.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the split name and its hit.
- [ ] **Instruction surfaces: instruction only** — none touched.
- [ ] **Merged with no information lost** — §The lexicon reads as one grammar with one hit rule and its split-name clause.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
