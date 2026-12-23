Execute the template at delegation-kit/templates/agent-execution.md, applying the bindings below.

## Bindings

**shared-file-roster** — the generated `docs/check-graph.html` (regenerate through the owning unit, never hand-edit); `scripts/gates.list` with the `scripts/*-config.knobs` knob files; `TASK-QUEUE.md` with `.workflow/WORKFLOW-STATE.txt`; and any `SPEC-*.md` amendment a unit is mid-merge on — the git index and HEAD besides, shared by every committing agent regardless of source disjointness.

**validate-battery** — `scripts/carried-rules.md` §Committing. The commit reaches the kit **owning each gate whose behaviour or output text it changed**, not always a kit it edited. When the owning set is unclear, run every row; the full roster is README.md §This repo, governed. After a rename, re-run `check-graph` and confirm the renamed gate's fixture pair still resolves.
