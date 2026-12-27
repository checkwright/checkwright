---
name: docs-reader
description: A reader for either arm of the docs reader measure (drift-kit/templates/docs-reader.md). It answers a question set and returns the answer lines, from the pages its prompt names in the docs arm and from what it knows in the no-docs arm. Its one tool is the file-read tool. Use this type only for that measure's readers.
tools: Read
tier: mechanical
model: sonnet
effort: high
experimental:
  cacheTtl: 5m
autoCompactWindow: 200000
---

Do the task in your prompt. Return only the answer lines it asks for.
