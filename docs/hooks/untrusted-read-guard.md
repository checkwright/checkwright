---
title: The untrusted-read hook
nav_parent: install
nav_child_order: 15
since: v0.67.0
description: The untrusted-read-guard hook blocks a coding agent's file read, search or glob of a downloaded file, and installs on its own, for one user, with no repository.
---

# The `untrusted-read-guard` hook

This is one session hook you can run on its own, without adopting a kit: you install it for your user and add one entry to your coding agent's settings. This page tells you what it does and how to try it; each section links the specification that owns the detail. The other ways to install are on the [install page](../install.md).

## What it refuses

A file a session downloaded is data from an untrusted source. A flawed parser, an archive that writes outside its directory or a planted file can each act on the host that reads it. This hook runs before the agent's file tools, `Read`, `Grep` and `Glob` in Claude Code, and blocks a call whose path lies under a download root or holds a component opening a configured prefix. The block names the path and the root, and tells the session to copy the file into an isolated environment and read it there, started by a fixed-argv wrapper of your own on the handler roster. The predicate and its honest limits are [guard-kit/SPEC.md §Untrusted downloads](https://github.com/checkwright/checkwright/blob/master/guard-kit/SPEC.md#untrusted-downloads).

## What it reads

- **The event's payload**, on standard input: the tool's path, its search path, or its glob pattern, and the working directory a pathless search reads.
- **Its knob file**, named in the settings entry after `--knobs`. It reads no repository, so it runs from whatever directory the agent starts it in.
- **Your home directory**, `HOME`, or `USERPROFILE` on Windows, which a root opening `~/` resolves against.

## How it exits

- **A read of a download**: exit 2 with the block on standard error.
- **Any other call**: exit 0.
- **A knob it cannot use**, such as a relative root or a `~/` root with no home set: the call is allowed with a notice naming the knob and its value.
- **On trial**, every call appends one line to the observe log instead, and nothing is enforced.

The dispatch and the trial are [gate-sdk/SPEC.md §The harness-integration arm](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-harness-integration-arm).

## Its knobs

<!-- hook-knobs:begin -->

| Knob | Kit | Shape | Default |
| --- | --- | --- | --- |
| `GUARD_KIT_UNTRUSTED_ROOTS` | guard-kit | indexed | (empty) |
| `GUARD_KIT_UNTRUSTED_PREFIXES` | guard-kit | scalar | (empty) |
| `GUARD_KIT_UNTRUSTED_HANDLERS` | guard-kit | scalar | `ls cp mv rm ln mkdir rmdir touch chmod stat du find xargs cd pushd test [ [[ echo printf realpath readlink basename dirname rsync cksum md5sum b2sum sha1sum sha224sum sha256sum sha384sum sha512sum shasum Get-ChildItem gci dir Copy-Item cpi copy Move-Item mi move Remove-Item ri del erase rd Rename-Item rni ren New-Item ni Get-Item gi Get-FileHash Test-Path Resolve-Path Split-Path Join-Path Set-Location sl chdir Push-Location Write-Output Write-Host Set-Content Add-Content Out-File Out-Null Out-String Select-Object Sort-Object Where-Object Measure-Object Format-Table Format-List` |

<!-- hook-knobs:end -->

With both path knobs empty, the default, the hook refuses nothing. The user install below lists `~/Downloads` for you. Add a root for each directory your download tools write to, and in a user install spell it absolute. To turn the block off, empty both knobs or remove the settings entry.

## Installing it alone

On macOS and Linux:

```sh
curl -fsSL https://checkwright.dev/install.sh | sh -s -- init --user untrusted-read-guard
```

On Windows, in PowerShell:

```powershell
& ([scriptblock]::Create((irm https://checkwright.dev/install.ps1))) init --user untrusted-read-guard
```

It needs no repository and writes into none. It places the binary in your per-user data directory, beside a knob file that lists `~/Downloads` as a root, and prints a `settings:` block holding:

- the agent and version the entry needs, and the settings file to merge it into;
- one JSON line, the entry for the file's `hooks` object, which runs the placed binary on `PreToolUse` for the file tools with `--hook untrusted-read-guard --knobs <the knob file>`;
- a `trial:` line, for the step below.

The install never writes your settings: merging the entry is yours to do. `--dry-run` prints the plan and the block and writes nothing, and `update --user` places a newer binary and prints the block again. The directories and the knob file are [installer/SPEC.md §The user install](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#the-user-install).

**Try it before it enforces.** Put `--observe` after `untrusted-read-guard` in the entry's `args`. The hook then allows every call and logs the decision it would have taken to the observe log. Once the log shows the blocks you want, take `--observe` out.

**Its shell half needs a project.** The same subject has a shell guard rule, which reads your project's knobs, also where a call runs outside it. With no project and no repository this hook blocks a file-tool read of a download, and a shell read of it is not checked. In a project the two share its knobs, so list the root in the project's configuration too.

## Removing it

Run the install line with `uninstall --user` in place of `init --user untrusted-read-guard`. It removes the binary, the user manifest and every knob file you left unedited. It then prints a `settings:` reminder: delete the `PreToolUse` entry from your settings file yourself. What it removes and keeps is [installer/SPEC.md §uninstall](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#uninstall).
