---
title: Install
nav_id: install
nav_order: 4
---
<!-- subject: install -->

# Installing Checkwright

`init` copies the kit source into your repository and commits it, so what governs the repository is reviewable there. The [footprint page](footprint.md) prices each kit in agent context.

## Requirements

[What an install requires](requirements.md) lists the supported systems and tools for each route.

## Install

<!-- install-primary: tarball -->

Run your system's one line anywhere inside your repository, with every change committed: the files land at its top level, and the checks cover all of it. The line verifies the newest Release tarball's digest, and its build attestation where `gh` is signed in. Then it runs `init`, which checks the gate binary's digest too.

`init` writes nothing where a tool is below its minimum or the worktree is not clean. It makes one commit, which runs your own hooks: a hook that judges every file must let the kit directories pass. If a hook refuses the commit, the files stay staged and the setup commands still print.

At the top level, run what `init` prints.

Pick your route:

- **macOS or Linux:** [the one line and its steps](#macos-and-linux).
- **Windows:** [natively, in PowerShell](#windows).
- **Windows through Windows Subsystem for Linux (WSL):** the macOS and Linux line, in your WSL shell. Its hooks run the Linux gate binary, so commit from WSL too: Git for Windows cannot start it.
- **With Node:** [`npx checkwright init`](#with-node).
- **In Claude Code or Codex:** [the plugin marketplace](#from-a-plugin-marketplace).
- **With another coding agent:** [a prompt to give it](#with-another-coding-agent).

### Try it first

[`demo`](index.md#try-it-first) installs the `full` profile in a scratch repository it then removes. It runs the battery green, shows an unsupported claim caught, then withdraws the claim and runs green again.

### macOS and Linux

Stock bash on macOS is 3.2, below the floor. If your profile owes `bash` (Requirements), this block installs Homebrew's and puts it first on your `PATH`, now and in `~/.zprofile`. If your login shell is bash, use `~/.bash_profile` instead.

<!-- macos-remedy:begin -->

```sh
brew install bash \
  && echo "export PATH=\"$(brew --prefix)/bin:\$PATH\"" >> ~/.zprofile \
  && export PATH="$(brew --prefix)/bin:$PATH"
```

<!-- macos-remedy:end -->

Then, from your repository root:

```sh
curl -fsSL https://checkwright.dev/install.sh | sh
```

Read the script at <https://checkwright.dev/install.sh> before you pipe it. To pass arguments, name the verb first: end the line with `sh -s -- init --profile prose`.

One step at a time: [Installing step by step on macOS and Linux](manual-install.md#macos-and-linux).

### Windows

Neither the hooks nor the battery needs a shell: run the battery with the binary's `--run`, or `gate-sdk/bin/run-gates.ps1`.

Run this block in PowerShell first, for `demo` too. It puts Git's `usr\bin` and `bin` on your `PATH`, for this session and every later one:

<!-- windows-remedy:begin -->

```powershell
. {
  $exec = if (Get-Command git -ErrorAction SilentlyContinue) { git --exec-path }
  if (-not $exec -or $LASTEXITCODE -ne 0) { throw 'git --exec-path named no directory: install Git for Windows, then run this block again' }
  $git = Split-Path (Split-Path (Split-Path ($exec -replace '/', '\')))
  [Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', 'User') + ";$git\usr\bin;$git\bin", 'User')
  $env:PATH = "$git\usr\bin;$git\bin;$env:PATH"
}
```

<!-- windows-remedy:end -->

Then, in PowerShell, from your repository root:

```powershell
irm https://checkwright.dev/install.ps1 | iex
```

Read the script at <https://checkwright.dev/install.ps1> before you pipe it. To pass arguments, run it as a script block, the verb first: `& ([scriptblock]::Create((irm https://checkwright.dev/install.ps1))) init --profile prose`.

One step at a time: [Installing step by step on Windows](manual-install.md#windows).

### With Node

`npx checkwright init` runs the same `init` from the npm package, which carries npm's provenance attestation. On Windows run the `PATH` block above first, since npm needs its `sh`.

### From a plugin marketplace

In Claude Code, add Checkwright's marketplace and install its plugin:

```text
/plugin marketplace add checkwright/checkwright
/plugin install checkwright@checkwright
```

In Codex:

```text
codex plugin marketplace add checkwright/checkwright
codex plugin add checkwright@checkwright
```

The plugin installs no kit. Ask for its `install` skill in your repository: it chooses a profile with you and runs the same `init`. Then ask for its `adopt` skill: it fits the settings to your layout and works through the first failures with you. Other Agent Plugins clients, such as Antigravity, load the `plugin/` directory ([plugin/README.md](plugin/README.md)).

### With another coding agent

Give your agent this prompt:

```text
Install Checkwright in this repository. Choose a profile with me from https://checkwright.dev/profiles.html, then install it as https://checkwright.dev/install.html#install describes for this host, and run each command init prints. Then follow gate-sdk/templates/adopt.md. Then run checkwright prove from the repository root, through the then: line init printed, and report its last line.
```

### Choosing a profile

<a id="on-a-project-that-does-not-adopt-it"></a>Which kits to take, or an install for yourself alone: [Profiles](profiles.md).

### The git hooks

What they run, and how to place them in each clone: [Running checks](running-checks.md).

### Prove it on your tree

`checkwright prove` makes the claim `demo` shows caught on a scratch clone of your `HEAD`, a personal install copied in. It runs your battery there before and after the claim, and reports what your install enforces at commit and in CI, and what is inactive. It writes and asks nothing here. Run it through the `then:` line `init` printed.

Its last line is the verdict: `PROVE: held`, exit `0`, with the minutes since the install commit, or `PROVE: not held`, exit `1`, with the cause. `starter` keeps no task queue, so it is not held.

## Going further

- **Copying the kits yourself**: [Vendoring by hand](manual-install.md#vendoring-by-hand).
- **Running under an `AGENTS.md` harness**: [the adapter recipe](positioning.md#running-under-an-agentsmd-harness).
- **CI from the binary alone**: [Binary-only CI](binary-only.md).
- **One session hook**, no repository: the [turn-end](hooks/subagent-stop-liveness.md), [wakeup](hooks/wakeup-guard.md), [escalation](hooks/escalation-guard.md), [budget](hooks/agent-budget-guard.md), [dispatch](hooks/agent-dispatch-guard.md), [untrusted-read](hooks/untrusted-read-guard.md), [handback](hooks/handback-guard.md) or [context-size](hooks/context-size-advisory.md) hook.
