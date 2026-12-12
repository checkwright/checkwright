# SPEC amendment — check-tree-terms reads a lexicon where it was in force

`check-tree-terms` misjudges a lexicon in two ways. `--range` judges every commit's added lines against the lexicons as HEAD holds them. A retirement that lands mid-range therefore reds lines that earlier commits added before the row existed, with no remedy short of rewriting history. And a kit's shipped `templates/lexicon.list` records retired spellings by design, yet it is judged as tree prose unless the consumer names it as a tool lexicon. This amendment judges each commit against its own tree's lexicons, and makes the shipped lexicon template self-exempt.

## What changes

### (1) `--range` judges a commit's retired names against that commit's own lexicons, always {design-bearing} {user-facing: the queue entry's deliverable, always on settled here}

For the `[TERM-RETIRED]` arm, the range mode reads each path `GATE_SDK_LEXICONS` names as the judged commit's own tree holds it. It uses §check-commit-msg's per-revision reader: one `git ls-tree` per commit and one `git cat-file --batch` for the run's distinct blobs. A path absent from a commit's tree contributes no retired name to that commit. The knob's value is still resolved once, from the root, as the mode resolves every knob.

- **The commit's own tree, not its parent's.** The message arm reads the parent, because a message describes the change. An added line belongs to the commit's own tree, so the retiring commit's own additions of the retired name still red.
- **Patterns and deny terms keep the HEAD reading.** The section's add-then-remove case reds on purpose, and only a lexicon row has a revision at which it came into force.
- **Always on, with no knob.** Under the HEAD reading, a range spanning a retirement reds lines that HEAD no longer carries, and the only remedy is rewriting published history. No tree would choose that, so there is no set to select from, and Policy-as-choice mints no knob for a reading without a second legitimate member.
- **The tip scan is unchanged.** It reads HEAD, which is the commit it judges.

### (2) A kit's shipped lexicon template is self-exempt {design-bearing} {user-facing: the lead's lean, self-exempt over an `update`-registered tool lexicon}

§check-tree-terms' self-exempt list gains `lexicon.list` beside the starter rosters. It is exempt under the same declared-kit-root prefix, `<kit root>/templates/lexicon.list`. The ground is the starter rosters' ground: a kit template records names, including the names it retired, and is never the tree's prose. The rival, `update` registering each vendored lexicon template in `GATE_SDK_TOOL_LEXICONS`, is refused for three reasons. It writes a consumer knob file on every update. It leaves a vendoring tree that never runs `update` red. And it makes a kit's own scaffolding depend on the installer.

### (3) Tests {mechanical}

- **The range case.** `check-tree-terms.test.sh`'s lexicon sandbox gains a range case. Commit A adds a line naming `foo`, commit B adds a lexicon row retiring `foo` and respells A's line, and commit C adds a new `foo`. The range over A..C reds only C. A variant where B also adds a `foo` reds B and C.
- **The template exemption.** The pair's `good/` gains `<kit root>/templates/lexicon.list` carrying a retired name, and an own lexicon retiring that name is in force. A crate unit test on the per-commit lexicon read holds the absent-path case.

## Producers and consumers

- **The retired names.** The per-revision reader in `native/src/gates/commit_msg.rs` produces them, shared and unchanged. The range mode in `native/src/gates/tree_terms.rs` consumes them.
- **The exemption.** `tree_terms.rs`' per-path filter, which both modes call, consumes the self-exempt list.

## Existing sections updated

- `gate-sdk/SPEC.md` — §check-tree-terms' `--range` paragraph gains the per-commit lexicon reading (delta 1), and its self-exempt list names `lexicon.list` (delta 2). §Layout and configuration's `GATE_SDK_TOOL_LEXICONS` roster line stops offering the vendored template as its example (delta 2).
- `docs/gate-sdk/SPEC.md` — the mirror, regenerated (deltas 1, 2).
- `native/src/gates/tree_terms.rs` — the per-commit read and the exemption (deltas 1, 2).
- `gate-sdk/gate-tests/check-tree-terms.test.sh` — the range cases (delta 3).

## Retired spellings

- None — the amendment changes a reading and extends a list, renaming nothing.

## Definition of Done

- A range spanning a lexicon retirement is clean where every adding commit predates the row, and reds the retiring or a later commit's additions.
- A tree whose own lexicon retires a name the kit lexicon template records is clean on that template, with no tool-lexicon knob.
- gate-sdk's fixture suite is green.
