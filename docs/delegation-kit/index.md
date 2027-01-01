---
title: delegation-kit
nav_parent: kits
nav_child_order: 6
---

# delegation-kit

An agent excused its own file from a check in the commit that check would have stopped, and `check-gate-tamper` refused it:

```text
check-gate-tamper: self-serving exemption — a newly added path/glob exemption matches a file staged in the same commit:
  call-service/src/*.rs -> call-service/src/lib.rs
```

delegation-kit is for a session that hands work to sub-agents: it gives them rules for sharing one checkout, and `--usage-verdict` says whether your usage limit leaves room for another. Its optional hooks refuse a dispatch past that limit, and refuse to let a sub-agent finish while a job it recorded still runs.

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#the-delegation-model) · [All kits](../kits.md)
