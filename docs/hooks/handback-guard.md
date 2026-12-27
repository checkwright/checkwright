---
title: The handback hook
nav_parent: install
nav_child_order: 17
since: v0.85.0
description: The handback-guard hook refuses a dispatched session's handback while work it launched is still live, and installs on its own, for one user, with no repository.
---

# The `handback-guard` hook

This is one session hook you can run on its own, without adopting a kit: you install it for your user and add one entry to your coding agent's settings. This page tells you what it does and how to try it; each section links the specification that owns the detail. The other ways to install are on the [install page](../install.md).

## What it refuses

A dispatched session delivers its report through a handback call, `SubagentHandback` in Claude Code. This hook runs before that call and **refuses it while work the session launched is still live**: a background command, a monitor or an agent, with neither a completion notification nor a stop call naming it since. The refusal names each one and the ways forward: wait for a command or a monitor in-turn on its own artifact, in a loop with a time limit, end the turn without the handback to await an agent, or, where one is the session's own wait and nothing will end it, stop it by its id. It names no way to hand back over the work. The rule is [delegation-kit/SPEC.md §The handback guard](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#the-handback-guard).

## What it reads

- **The event's payload**, on standard input: the dispatched session's id and the path of its transcript.
- **The session's own transcript**, for the work it launched and what ended. It reads no repository, so it runs from whatever directory the agent starts it in.
- **Its knob file**, named in the settings entry after `--knobs`. It declares no knob of its own.

## How it exits

- **A handback over live work**: exit 2, the refusal on standard error, which the agent shows the session.
- **Any other call**: exit 0. A call made outside a dispatched session is never refused.
- **A transcript it cannot read, or a line in it that does not parse**: it allows the call and prints a notice naming the fault.
- **On trial**, every call appends one line to the observe log instead.

The dispatch and the trial are [gate-sdk/SPEC.md §The harness-integration arm](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-harness-integration-arm).

## Its knobs

<!-- hook-knobs:begin -->

This hook declares no knob of its own.

<!-- hook-knobs:end -->

The knob file the install writes carries the scratch directory alone, where the observe log derives.

## Installing it alone

On macOS and Linux:

```sh
curl -fsSL https://checkwright.dev/install.sh | sh -s -- init --user handback-guard
```

On Windows, in PowerShell:

```powershell
& ([scriptblock]::Create((irm https://checkwright.dev/install.ps1))) init --user handback-guard
```

It needs no repository and writes into none. It places the binary and the knob file in your per-user data directory and prints a `settings:` block holding the agent and version the entry needs, the settings file to merge it into, one JSON line running the placed binary on `PreToolUse` for the handback tool with `--hook handback-guard --knobs <the knob file>`, and a `trial:` line. The install never writes your settings: merging the entry is yours to do. The directories and the knob file are [installer/SPEC.md §The user install](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#the-user-install).

## Removing it

Run the install line with `uninstall --user` in place of `init --user handback-guard`, then delete the `PreToolUse` entry from your settings file yourself, as its `settings:` reminder says. What it removes and keeps is [installer/SPEC.md §uninstall](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#uninstall).
