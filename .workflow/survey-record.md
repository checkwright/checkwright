# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-11-30 scope — Which foreign-run spawns does the bound kill as a process tree, and which kill the child alone?
- corpus: native/src/proc.rs native/src/emit/foreign_run.rs native/src/hook/verdict.rs
- oracle: grep -n 'Tree::spawn\|child.kill()' native/src/proc.rs
- rev: 01ce0172e8edad3939d2aad6125c3986e822901e
- finding: run_bounded_capture spawns a proc::Tree (unix own process group, Windows job object) and kills the tree on expiry; the spend extractor rides it. run_bounded_redirected (the adapter) and run_bounded_in (the usage producer) kill the child alone. The group kill is therefore a reuse of Tree with Windows parity built, and the verdict line needs no field for it.
- inferred: Windows job-object behaviour under a vendor CLI that creates its own job is unprobed
