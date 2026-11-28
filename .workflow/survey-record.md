# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-11-28 scope — Which surfaces read the --foreign-run / --foreign-resume verdict line grammar?
- corpus: .
- oracle: git grep -n -e 'foreign-run: adapter=' -e 'foreign-resume: adapter='
- rev: c30a322bb180c38ca66c7b587f7ad6fb9ed16dd8
- finding: delegation-kit/SPEC.md (The foreign-vendor run, Resuming a session), its generated docs/delegation-kit/SPEC.md mirror, and native/src/emit/foreign_run.rs (two format sites and their test asserts); no other kit parses the line, so a field addition is single-component.
- inferred: none
