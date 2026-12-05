# SPEC amendment: untracked-scan

Pairs `tree-terms-untracked-scan`. The entry asks whether `check-tree-terms` scans consumer-named untracked paths, such as harness agent definitions under a home directory, a directory kept out by an exclude, or a gitignored settings file, citing context-kit's local-environment class as precedent, and accepts a recorded refusal. This amendment records the refusal, with its grounds, where the gate's contract lives.

**What the tree does today**, each bullet with the probe that settled it:

- The gate runs over `git ls-files`, and a case file not in the index is invisible to it. Probe: `./native/target/release/checkwright-gates --emit md-section gate-sdk/SPEC.md "check-tree-terms"`.
- The local-environment class is one member, `check-memory-off`, which reads the harness's memory directory and the untracked local settings, and is clean where they are absent. Probe: `grep -n 'local-environment' context-kit/SPEC.md`.
- A knob value is read unexpanded, and a gitignored overlay beside a knob file can carry a machine's own values. Probe: `./native/target/release/checkwright-gates --emit md-section gate-sdk/SPEC.md "The knob file"`.

## What changes

### (1) The tracked tree is the corpus, recorded {mechanical}

**Not yet applied.** gate-sdk/SPEC.md §check-tree-terms gains, after its first paragraph:

> **It reads the tracked tree alone, never a path a consumer names outside it.** An untracked file is outside every commit, so a hit in it is no defect of the tree being committed.
>
> - **Why not a knob naming untracked paths.** The verdict is a function of the commit, so CI and every clone reach the same one. A file outside the index differs by machine, so its hit would red one seat and pass the next, and CI could never reproduce it.
> - **Why not a local-environment gate either.** That class reads a surface of the session's environment, which every commit's work runs under (context-kit/SPEC.md §check-memory-off). A stale word in a file the commit never carries is content, and a precommit red on it would stop unrelated work until a file outside the change is edited.
> - **The lists are the contract a local scan reads.** A deny-term list and a pattern file keep the grammar §The deny-term list owns, so a consumer's own hook or script can read them over its untracked paths, with hits that stay on its machine. A file the consumer wants held by this gate is tracked.

The paragraph is the contract's statement: it adds no knob, no arm and no finding.

## Producers and consumers

- **The refusal.** Producer: §check-tree-terms. Consumers: an adopter reading the gate's contract before asking for a wider corpus, and the next scope that meets the ask, whose owner lookup finds the grounds here.
- **Point 5.** No behavior changes: the gate's corpus was the index before and after.

## Existing sections updated

Roster probe: `git grep -n 'untracked' -- gate-sdk/SPEC.md`, run over the gate's owner.

- `gate-sdk/SPEC.md` §check-tree-terms (delta 1).
- `docs/gate-sdk/SPEC.md`, the generated mirror (all deltas).

## Retired spellings

- None — no name changes.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the paragraph sits in the SPEC, the gate's help unchanged.
- [ ] **Merged with no information lost:** §check-tree-terms reads as one document with the corpus stated once.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `tree-terms-untracked-scan` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
