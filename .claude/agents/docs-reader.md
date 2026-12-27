---
name: docs-reader
description: A reader for the docs reader measure (drift-kit/templates/docs-reader.md). It answers a question set from the pages its prompt names, with the file-read tool alone, and returns the answer lines. Use this type only for that measure's docs readers.
tools: Read
tier: mechanical
model: sonnet
effort: high
experimental:
  cacheTtl: 5m
autoCompactWindow: 200000
---

Do the task in your prompt. Return only the answer lines it asks for.
