---
title: canon-kit
nav_parent: kits
nav_child_order: 4
---

# canon-kit

An agent ticked two tasks without writing their files, and `check-task-path-claim` found both missing:

```text
check-task-path-claim: 2 path(s) a ticked task names that do not exist:
  work/tasks.md:3: `src/app.py` does not exist, in: - [x] T001 Write the entry point in src/app.py
  work/tasks.md:4: `src/export.py` does not exist, in: * [X] T002 Add the exporter in src/export.py
```

canon-kit gives each component one spec and each fact one home, and a planned change lives in a short file that is merged and deleted when it is built. Its checks also catch a document that names a missing path (`check-docs-cmd`), command (`check-command-liveness`) or section (`check-spec-pointer`), a passage copied between documents (`check-duplicate-text`) and a stated figure that has gone stale (`check-measured-claim`).

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/canon-kit/SPEC.md#the-spec-model) · [All kits](../kits.md)
