---
name: nested-ttl-closing
variant-of: nested-ttl
description: Fixture agent definition whose cacheTtl sits under a nested map, not in experimental itself.
model: inherit
experimental:
  cacheTtl: 1h
  nested:
    cacheTtl: 5m
autoCompactWindow: 200000
---

Fixture body. The harness reads only the map's own cacheTtl, so the nested key
binds nothing and assertion C reds.
