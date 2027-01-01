# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2027-01-01 scope — Where does the docs site state the problem a kit answers, and does any page give an example?
- corpus: docs/ README.md canon-kit/README.md context-kit/README.md delegation-kit/README.md guard-kit/README.md lifecycle-kit/README.md queue-kit/README.md
- oracle: grep -rlE '(^|\*\*)Why:' --include=README.md docs
- rev: beef642f68e78c7b00a93e5bbb1ace8299574998
- finding: Six kit READMEs carry a Why: paragraph (canon, context, delegation, guard, lifecycle, queue), each mirrored to docs/<kit>/README.md beside the kit page. The 11 kit pages hold 2328 words by wc and none gives an example. The one worked example is the demo on docs/index.md.
- inferred: That about half of the kit pages open on a problem is judged from their first two paragraphs.
