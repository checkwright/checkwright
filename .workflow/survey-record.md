# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-05 scope — which v0.69.0 candidate units touch a surface unreleased since v0.68.0
- corpus: native/src/lexicon.rs native/src/emit/term_overlap.rs native/src/gates/tree_terms.rs native/src/adopt.rs native/src/emit/peer_channel.rs drift-kit/templates/clauses.md delegation-kit/templates/liveness-reader.md delegation-kit/smoke/install.sh
- oracle: git diff --stat v0.68.0..HEAD -- native/src drift-kit/templates delegation-kit/templates delegation-kit/smoke
- rev: 851761e848654bb712e4d1fb24c50aaf33c0eb60
- finding: Unreleased since v0.68.0: the lexicon reader (symlink, blank-collapse, collision-help bullets and the lexicon-adopter-follow-ups lead), term-overlap (is_file bullet), the target clause selection (alias bullet), the peer v2 follow-up (same-second retry bullet), drift-kit clauses.md (kfric-clause-log-grammar). Already released: check-tree-terms range mode below the root (v0.68.0 calls prepare with an empty prefix too), the liveness smoke 10s bound, both liveness readers, check-brevity's kit-block judgment.
- inferred: none
