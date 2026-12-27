---
title: Writing gates
nav_parent: install
nav_child_order: 9
description: What a gate you write yourself needs, in shell, PowerShell or Rust, beyond what an install requires.
---
<!-- subject: write-a-gate -->

# Writing your own gates

This page holds what a gate you write needs beyond an install's own [requirements](requirements.md). [gate-sdk/SPEC.md](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-gate-authoring-surface) owns all three forms.

## Your first shell gate

From your repository's root, with your own area name in place of `<area>`:

1. Copy the template: `cp gate-sdk/templates/check-skeleton.sh scripts/check-<area>.sh`. The copy must stay executable.
2. Edit the copy:
   - on the `# graph:` line, list the files it reads after `couples=`;
   - on the `# spec:` line, name the document and section that state your rule;
   - delete the `# no-port:` line;
   - replace the search, the messages and the name `check-skeleton`, keeping a `help:` line, the closing `<NAME>: clean (<what>)` line and the exit statuses its comments give.
3. Add `check-<area>` to `scripts/gates.list`.
4. Make two directories, `good` and `bad`, in `scripts/gate-tests/check-<area>/`. The gate runs inside each, so put there the files it reads: it must pass in `good` and fail in `bad`. In `bad/expect.txt`, write text its finding must contain.
5. Run the pair: `./scripts/checkwright-gates --run-gate-tests scripts/gate-tests scripts`.
6. Refresh the coupling graph: `./scripts/checkwright-gates --emit graph > scripts/CHECK-GRAPH.html`.
7. Commit all of it. The gate now runs with the rest.

## Writing your own shell gates

The script sources gate-sdk's library, so it needs the [`bash` floor](requirements.md#installing-and-running-the-shipped-gates) on every system, whatever your profile. `doctor` checks it once your `gates.list` registers the gate. On native Windows that bash is Git for Windows' bash, or write the gate in PowerShell instead. `check-shellcheck` lints your gate if you register it, and then the `shellcheck` row of that table binds you.

## Writing your own PowerShell gates

A PowerShell gate is two files in your gates directory: a `.gate` descriptor carrying the gate's `# graph:` line, its `# spec:` line and `# exec: <script>.ps1`, and the script it names. It needs a PowerShell host, which you name by setting `GATE_SDK_POWERSHELL` in `gate-sdk-config.knobs`: `powershell` for Windows PowerShell 5.1, which every Windows host carries, or `pwsh` for PowerShell 7 on any system. The gate runs as your shell gates do and prints the same lines; it reads a knob through `--emit knob-values <NAME>` on the binary its environment names. `check-psscriptanalyzer` lints it once you register it, and then the `PSScriptAnalyzer` module binds you. Running its fixture pair with `--run-gate-tests` also uses Git for Windows' bash.

## Writing your own Rust gates

A Rust gate is a program you build. Its `.gate` descriptor in your gates directory carries the gate's `# graph:` line, its `# spec:` line, and `# exec: <path>`, naming the built program relative to that directory with no extension. The battery adds `.exe` on Windows, so one descriptor serves every system. It needs a Rust toolchain on every machine that runs the gate. The battery runs the program at that path and never builds it, so build it before the battery runs and rebuild it after each edit: the battery does not compare it with its source. A gate not yet built fails as a gate that could not run. It prints the lines your shell gates print, and reads a knob through `--emit knob-values <NAME>` on the binary its environment names. The same descriptor starts a program built in any language.
