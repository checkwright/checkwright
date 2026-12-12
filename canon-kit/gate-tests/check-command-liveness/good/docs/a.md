---
title: a front-matter `tool jbo` is never read
---

# Guide

Run `tool job pool run` to start a pool, or `tool job --dry-run` to rehearse it.
Close one with `tool item close <id> --force`, and `make all install` builds everything.
Journal a finding with `tool --emit journal "a finding"`, or close with `FOO=1 tool item close 42`.
The builtin `cd somewhere` resolves, as `git status` does on any host.
Land a branch with `tool land main`, take the fast path with `tool land go`, and note that a misspelt child at a marked path reads as its operand: `tool land dorp`.

## The `tool job` heading is read

| Command | Use |
|---|---|
| `tool item close` | close an item |

- a list item naming `tool job pool`
- a second item naming `tool item`

## Scripts

Attach with `attach.sh`, rehearse with `./attach.ps1 --dry-run`, or host it as `bash attach.sh`.

<!-- command-liveness-exempt: a file name mentioned, never a command -->
The release notes live in `notes.sh`.
