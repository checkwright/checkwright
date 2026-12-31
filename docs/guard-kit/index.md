---
title: guard-kit
nav_parent: kits
nav_child_order: 5
---

# guard-kit

A guard that refuses a short list of commands that lose work, grants a pipeline that only reads, and leaves every other call to the harness.

It ships that list, a scanner for where prompts originate, tracked-versus-local allowlist curation, an optional wakeup guard, and a close-stage step that triages the friction a session actually hit. It registers no gates.

## Install

The steps are the kit README's [Install](README.md#install) section. `checkwright init` does them for you — see the [install page](../install.md).

## Quick start

Run this arm as the kit [README](README.md#use) spells it, PowerShell included:

```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --run-guard-tests    # decision-table over the generic ruleset
```

## Contracts

The guard decision model and the friction-triage step are defined in the kit's [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/guard-kit/SPEC.md#the-shell-guard); its [`README.md`](README.md#guard-kit) lists the mechanism. Back to the [kit map](../kits.md).
