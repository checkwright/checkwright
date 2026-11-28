---
title: a front-matter `tool jbo` is never read
---

# Guide

Run `tool job pool run` to start a pool, or `tool job --dry-run` to rehearse it.
Close one with `tool item close <id> --force`, and `make all install` builds everything.
Journal a finding with `tool --emit journal "a finding"`, or close with `FOO=1 tool item close 42`.
The builtin `cd somewhere` resolves, as `git status` does on any host.

## The `tool job` heading is read

| Command | Use |
|---|---|
| `tool item close` | close an item |

- a list item naming `tool job pool`
- a second item naming `tool item`
