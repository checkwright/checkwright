---
name: explicit-cheap
description: Fixture agent definition naming a cheaper tier outright.
tier: mechanical
model: cheap-tier-placeholder
experimental:
  cacheTtl: 5m
autoCompactWindow: 200000
---

Fixture body. The frontmatter states the tier, and its model is the one the
case's binding gives its class, so the gate passes.
