---
title: The context-size hook
nav_parent: install
nav_child_order: 11
since: v0.75.0
description: The context-size-advisory hook tells a dispatched agent, on its next tool call, that its context is past the hand-off size you set, blocks nothing, and installs on its own, for one user, with no repository.
---

# The `context-size-advisory` hook

This is one session hook you can run on its own, without adopting a kit: you install it for your user and add one entry to your coding agent's settings. This page tells you what it does and how to try it; each section links the specification that owns the detail. The other ways to install are on the [install page](../install.md).

## What it advises

This hook runs before every tool call. On a call made by a dispatched agent, it reads the agent's own transcript for its context size: the input, cache-write and cache-read tokens of its newest assistant record. When that size first passes the hand-off size you set, and again at each band past it, a quarter of the size apart by default, the call goes through with an advisory as added context. The advisory names the context, the size and the knob, and tells the agent to finish the step in hand, land its findings and hand back. It never blocks. The reading, the bands and the stated limits are [delegation-kit/SPEC.md §The context-size check](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#the-context-size-check), and the wiring is [§Layout and configuration](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#layout-and-configuration).

## What it reads

- **The hook's payload**, for whether the call is a dispatched agent's and where its transcript is. A top-level session's calls are left alone.
- **The transcript's tail**, read backward only as far as its two newest assistant records, within a bounded window.
- **Its knob file**, named in the settings entry after `--knobs`. It reads no repository, so it runs from whatever directory the agent starts it in.

## How it exits

- **Always exit 0.** A call below the size, or in a band it already advised on, gets nothing.
- **A transcript it cannot read, or a knob it cannot use**: the call goes through with a notice naming the failure, since the size went unchecked.
- **On trial**, every call appends one line to the observe log instead, and nothing is enforced.

## Its knobs

<!-- hook-knobs:begin -->

| Knob | Kit | Shape | Default |
| --- | --- | --- | --- |
| `DELEGATION_KIT_CONTEXT_HANDOFF` | delegation-kit | scalar | (empty) |
| `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` | delegation-kit | scalar | `4` |

<!-- hook-knobs:end -->

The size is off until you set it: with `DELEGATION_KIT_CONTEXT_HANDOFF` empty, the hook stays silent on every call. Set it in the knob file to a token count your own hand-off rule names. `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` sets how many advisories each further size past it brings. Before you wire the hook, you can see how your dispatched agents run against a size by running the gate binary with `--emit context-census --all`.

## Installing it alone

On macOS and Linux:

```sh
curl -fsSL https://checkwright.dev/install.sh | sh -s -- init --user context-size-advisory
```

On Windows, in PowerShell:

```powershell
& ([scriptblock]::Create((irm https://checkwright.dev/install.ps1))) init --user context-size-advisory
```

It needs no repository and writes into none. It places the binary and the knob file in your per-user data directory and prints a `settings:` block holding the agent and version the entry needs, the settings file to merge it into, one JSON line running the placed binary on `PreToolUse`, with no matcher, with `--hook context-size-advisory --knobs <the knob file>`, a `hand-off size:` line naming the knob to set, and a `trial:` line. The install never writes your settings: merging the entry is yours to do. The directories and the knob file are [installer/SPEC.md §The user install](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#the-user-install).

**Try it before it advises.** Put `--observe` after `context-size-advisory` in the entry's `args`, and take it out once the observe log shows the advisories you want.

## Removing it

Run the install line with `uninstall --user` in place of `init --user context-size-advisory`, then delete the `PreToolUse` entry from your settings file yourself, as its `settings:` reminder says. What it removes and keeps is [installer/SPEC.md §uninstall](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#uninstall).
