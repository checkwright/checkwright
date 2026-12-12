# SPEC amendment: command-liveness-operand-path

Pairs `command-liveness-operand-path`. check-command-liveness's tree arm reds an operand at a verb path that has children, so a tool whose verb takes either a sub-verb or an operand (`tool land go`, `tool land <branch>`) can be documented only by its placeholder spelling or under a valve. This amendment lets a placeholder token in a verbs-list line mark the path before it as also taking an operand, the line's tokens after the placeholder being unread. At a marked path a word naming a child still descends, and any other word ends the walk resolved, as a leaf's operand does.

**Settled here, within the entry's deliverable (spec's to settle, not a ruling):** a misspelt child at a marked path is **not** caught. It reads as the operand. The tree carries no grammar that tells an operand from a misspelt verb, so the only discriminator left is resemblance. A resemblance bound such as an edit distance is a calibration. It would red a real operand that resembles a verb (a branch `dop` beside `drop`), it still misses a misspelling past the bound, and it would owe a consumer-selectable set rather than one threshold (doctrine-kit/DOCTRINE.md, Policy-as-choice). The mark is opt-in per path, so the loss is confined to the paths the consumer's own list declares as operand-taking, and a misspelt child at every other path still reds.

**What the tree does today**, each bullet with the probe that settles it:

- The red the entry reports is real. A scratch repo holding the verbs list `tool land`, `tool land go` and `tool land drop` and a doc with three spans reds `tool land BRANCH` with `` `tool land` has no verb `BRANCH` (its verbs: drop, go) `` and `tool land dorp` the same way, and passes `tool land <branch>`. Probe: `bash gate-sdk/bin/run-gates.sh --only check-command-liveness` there, with `GATE_SDK_NATIVE_BIN` and `GATE_SDK_KIT_DIRS` pointing back at this tree. The knobs were set in the scratch repo's `scripts/canon-config.knobs`, because `CANON_KIT_COMMAND_LIVENESS_GLOBS` is indexed and the environment sets no indexed knob.
- A list line's every token is a path segment, a placeholder included. `parse_verbs` makes each whitespace-split token a child. So a line `tool land <branch>` today makes `<branch>` a verb of `tool land`. It is listed in a finding's `its verbs:`, and `tool land BRANCH` still reds beside it. Probe: `native/src/gates/command_liveness.rs`, `parse_verbs` and `walk_tree`.
- `walk_tree` has two readers: this gate's `classify` and §check-procedure-declaration's arm D. Probe: `grep -rn "walk_tree\|load_verbs" native/src`.
- Neither fixture verbs list holds a placeholder line. This repo arms no verb source. Probe: `canon-kit/gate-tests/check-command-liveness/{good,bad}/scripts/verbs.txt`, `canon-kit/gate-tests/check-procedure-declaration/{good,bad}/scripts/verbs.txt`; `grep -n COMMAND_LIVENESS_VERBS scripts/*.knobs`, no hit.

## What changes

### (1) The operand mark {design-bearing} {user-facing: the entry's deliverable, a placeholder token in a verbs-list line marks the path before it as also taking an operand, spec settling the misspelt child as above}

**Not yet applied.** In canon-kit/SPEC.md §check-command-liveness, the **verb tree** bullet is re-phrased:

> - **The verb tree** is the prefix closure of the verb source's lines (below). Each line is one verb path, a program then the verbs under it, as in `tool job pool run`, and every prefix of a line is a path too. A path's first token is a **root**. A one-token line makes a program a root with no verbs, so a consumer resolves its toolchain's names with no `PATH` read. A **placeholder** token (`<…>`, `[…]`, `{…}`) in a line is no verb. It **marks** the path before it as taking an operand, and the line's tokens after it are unread, as a span's tokens after an operand are. So `tool land <branch>` beside `tool land go` declares that `tool land` takes either.

The **tree arm** bullet is re-phrased:

> - **The tree arm** reads a span whose first token is a root, walking its tokens in order. At a path with children, a token naming a child descends. A **word** is a token of ASCII letters, digits, `_` and `-` not opening with `-`. At a marked path, a word naming no child is the operand and ends the walk resolved. At any other path, it reds. Any other token also ends the walk resolved: a flag, a placeholder (`<…>`, `[…]`, `{…}`), an expansion, a quoted token, one carrying `/`, `.` or `=`, an elision, or a shell operator. The span's end and a leaf end it resolved too, a leaf's further tokens being operands. So `tool job --dry-run` and `tool item close <id>` resolve, and `tool jbo run` reds naming `tool` and `jbo`. With `tool land <branch>` listed, `tool land main` resolves and `tool land go` descends. A flag is a path segment only where a line spells it, as `tool --emit journal` does, and then `tool --emit jornal` reds as a verb would. §check-procedure-declaration's arm D walks a declared command down the same tree, through this arm's walk and verb-source reader, so it reads the mark too.

In the **Honest limits** paragraph, the sentence *A path with children that also takes an operand reds on the operand.* is replaced by:

> At a marked path a misspelt child reads as the operand and resolves, since the tree holds no grammar telling the two apart. A path with children that takes an operand no line marks still reds on the operand.

The **Exit 3** sentence gains one case, in its list of verb-source faults: *a line opening with a placeholder, which marks no path*. Such a line is a broken generator's output, the kind of fault the empty-source refusal also catches, and reading it as a root would make every span opening with that placeholder walk a path nobody declared.

`native/src/gates/command_liveness.rs`: `parse_verbs` records the mark on the node before a line's first placeholder and stops reading the line there. It returns a `Node` today, so it becomes a `Result` whose `Err` is a `Fault::input` naming a line that opens with a placeholder, and `load_verbs` propagates it. `walk_tree` ends resolved on a non-child word at a marked node. The walk has no placeholder predicate today: a placeholder span token resolves only as a non-word, and the crate's one other bracket test, in `fence_command_head.rs`, reads the angle pair alone. The change adds one predicate for the three bracket pairs, which `parse_verbs` and `walk_tree` share, so the verb source and the span read a placeholder by one spelling.

### (2) The fixture cases {mechanical}

**Not yet applied.**

- `canon-kit/gate-tests/check-command-liveness/good/`: the verbs list gains `tool land go`, `tool land drop` and `tool land <branch>`. The doc gains `tool land main`, `tool land go` and `tool land dorp`. The last pins the settled limit: a misspelt child at a marked path reads as the operand.
- `bad/`: the verbs list gains `tool land go` and `tool land <branch>`, the same marked path as `good/`. The doc gains `tool job BRANCH`, a word at a path with children that no line marks, which still reds. It also gains `tool job pool BRANCH`, the same at depth. Its existing spans walk only unmarked paths, so none changes verdict. Both `expect.txt` files restate their fixture's span counts, and `good/`'s counts its three new verb-tree spans, so each is re-derived from a run, and `bad/` gains two findings, each naming the unmarked path and the word.
- `check-command-liveness.test.sh` gains a verb list holding a line opening with a placeholder, exit 3 naming the line.
- A unit test beside `the_tree_arm_walks_while_a_token_names_a_child` holds the mark, the descent past it, and a line's tokens after its placeholder being unread.

§check-command-liveness's fixture paragraph names the new `good/`, `bad/` and test-script cases in its rosters by re-phrasing the sentence each joins, not by appending a sentence.

### (3) The release declaration {mechanical} {user-facing: the entry's deliverable}

**Not yet applied.** `.workflow/release-declarations.md` gains:

- under *Behavior changes*: **A placeholder token in a verbs-list line marks the path before it as taking an operand**. `check-command-liveness` and `check-procedure-declaration` then read a non-child word there as the operand, and a misspelt child there passes (canon-kit/SPEC.md §check-command-liveness). Problem: a verb taking a sub-verb or an operand could be documented only by its placeholder spelling or under a valve. Probe: none. Nothing to do. To lift a valve, list the path's placeholder line.
- under *New and tightened gates*: `check-command-liveness` refuses a verb source line opening with a placeholder, exit 3 naming the line (canon-kit/SPEC.md §check-command-liveness). Problem: such a line read as a root that only a span opening with the same placeholder could walk. Probe: `checkwright-gates check-command-liveness`. A line it names is a generator to fix.

## Producers and consumers

- **Producer:** the consumer's verb source, a list file or the command knob's output, by a placeholder token in a line. It is a deployed config, since the adopter's own list is the request's origin. `parse_verbs` is the one reader that turns the line into the mark (delta 1).
- **Consumers:** `walk_tree`, read by this gate's tree arm and by §check-procedure-declaration's arm D. Both take the mark with no change of their own. The roster's probe: `grep -rn "walk_tree\|load_verbs" native/src`.
- **Roster-holding readers:** a finding's `its verbs:` list stops naming a placeholder as a verb, since a placeholder is no child any more. No other surface lists a path's children.
- **Point 4, every field has a reader:** the mark is a node's one new field, read by `walk_tree` alone.
- **Point 5, the narrowing and its red:** the tree arm's red set narrows at marked paths. A non-child word there, a misspelt child included, is no longer a finding. Unmarked paths keep every red. The verb-source reader's accepted set narrows by the line opening with a placeholder, whose red is exit 3 naming the line.
- **Point 6, per-member values:** no consumer here lists a placeholder line, so no member changes verdict on merge. Probe: the fixture lists and this repo's knob files, as above.

## Existing sections updated

- `canon-kit/SPEC.md`: §check-command-liveness's verb-tree and tree-arm bullets, its honest limits and its exit-3 sentence (delta 1), and its fixture paragraph (delta 2).
- `native/src/gates/command_liveness.rs`: `parse_verbs`, `Node`, `walk_tree` and their unit tests (deltas 1 and 2).
- `canon-kit/gate-tests/check-command-liveness/`: the fixture cases and the test script (delta 2).
- `.workflow/release-declarations.md`: the behavior and tightened-gate bullets (delta 3).
- `docs/canon-kit/SPEC.md`: the generated mirror, regenerated by `--emit docs-mirror --write` (all deltas).

## Retired spellings

- None — the mark is a reading of an existing token class, and no name, knob or report form is removed. The replaced honest-limit sentence is prose, never a spelling a reader types.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the mark and the new verb-source refusal.
- [ ] **Instruction surfaces: instruction only**: no template, agent definition or shim changes.
- [ ] **Merged with no information lost**: the verb-tree and tree-arm bullets carry the mark once each, re-phrased in place, and §check-procedure-declaration cites the walk rather than restating it.
- [ ] **Amendment deleted**: this file is removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated**: `check-amendment-retired-spelling` runs clean.
- [ ] **Entry moved**: `command-liveness-operand-path` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the fixture pair, the test script, the crate tests and the battery.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
