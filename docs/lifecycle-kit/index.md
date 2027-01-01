---
title: lifecycle-kit
nav_parent: kits
nav_child_order: 2
---

# lifecycle-kit

An agent went to close work that was never validated, and `check-stage-entry` refused:

```text
STAGE-ENTRY: 1 prior-stage readiness issue(s) entering 'close' of 'demo-iteration':
  entering 'close' but no 'demo-iteration validate' stamp in .workflow/WORKFLOW-STATE.txt — the mandatory predecessor stage was never invoked (run /validate, or correct the entry stamp)
```

lifecycle-kit takes work through stages you configure, from scope to close, each one a skill your agent runs. Entering a stage stamps a tracked file, so a new session reads there where the last one stopped, and the checks you register refuse a skipped stage.

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#the-state-machine) · [All kits](../kits.md)
