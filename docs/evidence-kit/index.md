---
title: evidence-kit
nav_parent: kits
nav_child_order: 9
---

# evidence-kit

An agent recorded a failing test as known and named no task that owns it, and `check-evidence-baseline` refused the row:

```text
EVIDENCE-BASELINE: 3 issue(s) in validate-baseline.txt:
  a 'fail' scenario requires a blocking slug (a live task or permanent marker): unit mod-a fail
```

evidence-kit runs your test suites, compares each result with a committed baseline and commits a record of the run. Where lifecycle-kit drives the work, `check-evidence-manifest` also refuses to close it without a recorded passing run.

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/evidence-kit/SPEC.md#per-component-contracts) · [All kits](../kits.md)
