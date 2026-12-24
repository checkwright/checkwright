# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-24 scope — Which gates resolve a task slug against the queue file, and which already take a lookup command?
- corpus: native/src/gates native/src/spec.rs
- oracle: grep -rlE 'live_slugs|done_slugs|queue_entries|TaskResolver|_QUEUE_FILE' native/src/gates
- rev: 85eebe3dcf7373d7a461187589ff69661d439e2c
- finding: Take CANON_KIT_TASK_LOOKUP_CMD through TaskResolver: check-todo-task-liveness, check-deprecation-task, check-supersession, check-scaffold-marker. Resolve a slug with no command: check-gate-exemption-tasks (until, port-until and task: bindings, one live map; unreadable queue is an empty map, so reds), check-evidence-baseline (blocking slugs; absent queue reds every non-permanent one), check-finding-classes ([task] disposition, live or done; absent queue refused). Never look one up: evidence-manifest and test-control (iteration header), md-line-width and spec-fence-balance (path only), amendment-queue ([spec:] pairing), provenance-seam (lists every live slug).
- inferred: Judged by reading each gate named; a hit on the oracle alone does not mean a slug is looked up.
