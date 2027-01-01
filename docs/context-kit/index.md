---
title: context-kit
nav_parent: kits
nav_child_order: 7
---

# context-kit

An agent added to the file every session loads, and `check-surface-ratchet` held it to its committed size:

```text
SURFACE-RATCHET: 2 governed surface(s) past their ceiling in surface-ceiling.txt:
  CLAUDE.md — 214cp, above its committed ceiling of 150cp
```

context-kit measures what every session loads before it starts work and holds it to sizes you commit. It also opens each session with a short brief, prints the outline or one section of a long file, and keeps the agent's own untracked memory switched off (`check-memory-off`).

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/context-kit/SPEC.md#the-surface-ratchet) · [All kits](../kits.md)
