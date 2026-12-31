# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-31 scope — Why does delete_root pass a git directory and an unsaved work tree on Windows?
- corpus: native/src/walk.rs native/src/guard/list.rs native/src/hook/workflow_state.rs gate-sdk/SPEC.md
- oracle: grep -n 'canonicalize\|strip_extended_prefix' native/src/walk.rs native/src/guard/list.rs
- rev: 5b43961286ec5953bee472c6ea507169d3f151c9
- finding: on_disk and the WorkTree fields keep the verbatim prefix, and walk::child joins with a slash Windows does not split there, so root_loss reads every probe as absent and passes. workflow_state.rs resolve joins with the native separator, so it is a different case.
- inferred: Read from source, not run on Windows; whether a linked tree also mismatches on short names is unproved.
