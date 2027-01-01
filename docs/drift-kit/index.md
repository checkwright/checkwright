---
title: drift-kit
nav_parent: kits
nav_child_order: 8
---

# drift-kit

An agent put a task off and no later session raised it, until `--emit drift-report` gave its age:

```text
  deferred age            oldest 178d (deferred 2026-07-07)
```

drift-kit reports what no single commit shows, such as postponed work, growing instructions, repeated incidents and what each iteration costs. It prints one line at the start of a session and never fails a commit.

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/drift-kit/SPEC.md#the-kpi-plugin-contract) · [All kits](../kits.md)
