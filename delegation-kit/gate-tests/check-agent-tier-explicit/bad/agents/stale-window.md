---
name: stale-window
description: Fixture agent definition whose compaction window is not its type's bound one.
model: inherit
experimental:
  cacheTtl: 5m
autoCompactWindow: 100000
---

Fixture body. The TTL holds and the window does not, so assertion C reds.
