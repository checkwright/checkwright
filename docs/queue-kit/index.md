---
title: queue-kit
nav_parent: kits
nav_child_order: 3
---

# queue-kit

An agent wrote that a task must wait, but left out the tag that holds it back, and `check-queue-prose-precondition` refused the entry:

```text
check-queue-prose-precondition: active entry states a forward precondition in prose
but carries no [blocked-by:] tag — selection trusts tags, so it is latently blocked
yet mechanically pickable as 'first unblocked':
  TASK-QUEUE.md:7: ### precondition-latent
```

queue-kit keeps your tasks in one Markdown file in the repository, where tags tell an agent which task is ready and which is blocked. Its checks also catch a task that vanished (`check-task-conservation`), two tasks with one name (`check-task-names`) and a link to a retired task (`check-queue-slug-liveness`), and it can publish a roadmap from the same file.

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/queue-kit/SPEC.md#the-queue-format) · [All kits](../kits.md)
