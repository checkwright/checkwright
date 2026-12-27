---
title: Home
nav_order: 1
---

# Checkwright

<!-- product-statement:begin -->

**Reproducible checks that catch unsupported claims in coding-agent delivery before merge:** a task marked done with no recorded test run, a skipped lifecycle stage, a spec naming a file the tree lacks. They prove the evidence a claim rests on exists, not that the code is correct.

<!-- product-statement:end -->

It is for the maintainer of a repository that coding agents mostly write, who must say at merge time whether work is done and cannot read every diff.

## Try it first

`demo` runs in a scratch repository and leaves yours untouched. On Windows, with Node too, run the [`PATH` block](install.md#windows) once first. On macOS with Apple silicon, v0.112.0 has no binary: until a later release has one, put `CHECKWRIGHT_VERSION=0.110.0` before `sh`, or write `npx checkwright@0.110.0`. Then:

```sh
curl -fsSL https://checkwright.dev/install.sh | sh -s -- demo                  # macOS and Linux
```

```powershell
& ([scriptblock]::Create((irm https://checkwright.dev/install.ps1))) demo      # Windows, in PowerShell
```

```sh
npx checkwright demo                                                           # with Node
```

<a id="what-that-buys-you"></a>It commits a task marked done with no recorded test run, and shows the claim caught:

<!-- demo-proof:begin -->

```text
  | EVIDENCE-MANIFEST: 1 issue(s) coupling .workflow/validate-evidence.txt to .workflow/WORKFLOW-STATE.txt:
  |   iteration 'first-release' has a validate stamp but no evidence line — validate ran and recorded nothing
  |   FAIL: check-evidence-manifest (exit 1)
  → caught. Registered as a hook, this would have refused the commit.
```

<!-- demo-proof:end -->

## Install

From your repository's root, with every change committed, one of these installs the kits as one commit, the first two from the Release tarball. On Windows, the `PATH` block above comes first. Pick your line:

```sh
curl -fsSL https://checkwright.dev/install.sh | sh                             # macOS and Linux
```

```powershell
irm https://checkwright.dev/install.ps1 | iex                                  # Windows, in PowerShell
```

```sh
npx checkwright init                                                           # with Node
```

## Find your page

- Decide whether it fits your repository: [Choosing](choosing.md)
- Check your system and tools: [Requirements](requirements.md)
- Pick an install route, or hand it to your coding agent: [Install](install.md)
- Choose which kits to take: [Profiles](profiles.md)
- Run the checks, set up a clone, read a failure: [Running checks](running-checks.md)
- Write a check of your own: [Writing gates](authoring-gates.md)
- Change a setting, or make CI block a merge: [Maintenance](maintenance.md)
- Move to a newer release: [Upgrading](upgrade.md)
- Remove a kit or the whole install: [Uninstalling](uninstall.md)
- <a id="the-kits"></a>See what each kit checks: [Kit Reference](kits.md)
- Keep using Spec Kit or OpenSpec: [Spec toolkits](spec-toolkits.md)

<a id="start-here"></a><a id="positioning"></a>The design: [why Checkwright](methodology.md), [where it sits](positioning.md), [what each kit is worth](value.md), [domain-driven design](ddd.md), [agent orchestration](orchestration.md), the [coupling graph](check-graph.html) and the [roadmap](https://github.com/checkwright/checkwright/blob/master/ROADMAP.md).
