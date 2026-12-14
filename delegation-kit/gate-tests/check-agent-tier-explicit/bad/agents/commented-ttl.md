---
name: commented-ttl
description: Fixture agent definition whose experimental map opens with a comment indented past its entries.
model: inherit
experimental:
    # a comment indented past the map's entries
  nested:
    cacheTtl: 5m
autoCompactWindow: 200000
---

Fixture body. A comment fixes no indent, so the map's entries sit at the
indent of `nested:` and the deeper cacheTtl binds nothing: assertion C reds.
