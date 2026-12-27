---
title: gate-sdk
nav_parent: kits
nav_child_order: 1
---

# gate-sdk

A self-testing lint framework for the prose, spec, and config surfaces conventional linters ignore. gate-sdk is the foundation the other kits build on: they ship their checks as gates that register into its runner, and its meta-gates hold those gates to a fixed shape.

A gate is a small script that scans a surface, emits one machine-keyable success line or names each finding with a remedy, and fails the commit when it finds a violation. gate-sdk supplies the runner, the golden-fixture test harness, the `# graph:` coupling manifests, and a pre-commit hook.

## Install

The steps are the kit README's [Quick start](README.md#quick-start) section. `checkwright init` does them for you — see the [install page](../install.md).

## Quick start

Run these arms as the kit README spells them, PowerShell included:

```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --run-gate-tests gate-sdk/gate-tests gate-sdk/checks \
  && "$gates" --install-hooks   # opt this clone into the hook
```

## Contracts

The gate contracts — the output, fail-closed, fixture-pair, and self-lint disciplines every gate keeps — are defined in the kit's [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-gate-model); its [`README.md`](README.md#gate-sdk) lists the mechanism. The README ships in the vendored `gate-sdk/` directory; the SPEC is published here. Back to the [kit map](../index.md#the-kits) or the install guide.
