---
name: openspec-propose
description: Propose a change with its artifacts in one step.
allowed-tools: Bash(openspec:*)
license: MIT
compatibility: Requires openspec CLI.
metadata:
  author: openspec
  version: "1.0"
---

Propose a change: create it and write the artifacts its schema defines.

- proposal.md, the what and the why
- `specs/<capability-path>/spec.md`, a delta and not the main spec
- tasks.md, the implementation steps

Run `openspec status --change "<name>" --json` to see which artifacts exist.
