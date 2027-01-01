---
title: gate-sdk
nav_parent: kits
nav_child_order: 1
---

# gate-sdk

An agent left a home path and a private name in tracked files, and `check-tree-terms` named each line:

```text
check-tree-terms: tracked file(s) match a banned pattern or deny term:
tree/leak.txt:1: [HOME-PATH]
tree/terms.txt:1: [CODENAME]
```

gate-sdk runs every kit's checks, and the ones you write, at commit and in CI, and it proves each check on a case it must pass and a case it must fail. Its own checks also cover shell scripts (`check-shellcheck`), CI workflows (`check-action-pinning` and others) and generated text that has gone stale (`check-marked-block-fresh`).

[Install](README.md#quick-start) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-gate-model) · [All kits](../kits.md)
