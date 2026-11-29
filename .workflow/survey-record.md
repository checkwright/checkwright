# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-11-29 spec — Does a shipped gate's bad/ fixture growth track its gates-section declaration?
- corpus: '*/gate-tests/*/bad/*' docs/posts
- oracle: per consecutive tag pair v0.40.0..v0.51.0: git diff --name-only <prev> <tag> -- '*/gate-tests/*/bad/*' with scripts/ dropped, each gate looked up in the tag's note sections
- rev: 24476e32488231ad06f1c950ae40609ca75bc6c5
- finding: 12 gate-steps with kit bad/ changes, 11 named under New and tightened gates; the one unnamed (check-gate-substrate-parity at v0.42.0) is a one-line expect.txt reword, line count unchanged
- inferred: whether a case added for a red the gate already raised occurs; none met
