---
title: Maintenance
nav_parent: install
nav_child_order: 5
---

# Maintaining an install

## Managing

`checkwright <verb>` stands for your install route's form, its arguments after the verb:

- macOS and Linux: `curl -fsSL https://checkwright.dev/install.sh | sh -s -- <verb>`
- Windows, in PowerShell: `& ([scriptblock]::Create((irm https://checkwright.dev/install.ps1))) <verb>`, after the [`PATH` block](install.md#windows)
- Node: `npx checkwright <verb>`

To name a release, put `CHECKWRIGHT_VERSION=<version>` before `sh`, run `$env:CHECKWRIGHT_VERSION = '<version>'` first in PowerShell, or use `npx checkwright@<version>`. Each verb answers in its exit status, so a CI step can gate on it.

- `checkwright doctor` checks this machine against [Requirements](requirements.md) and reports what is installed.
- `checkwright diff` lists the vendored files you have changed. Exit `0` means none.
- `checkwright prove` shows [what your install enforces](install.md#prove-it-on-your-tree).
- <a id="upgrading"></a>`checkwright update` moves the install to a newer release: [Upgrading](upgrade.md).
- `checkwright uninstall` removes it: [Uninstalling](uninstall.md).

<a id="what-a-commit-checks"></a><a id="failing-and-inert-checks"></a>The checks themselves run through the gate binary: [Running checks](running-checks.md).

### Requiring the CI check

The pre-commit hook is a local backstop anyone can skip. Where your repository has a GitHub remote, `init` also commits `.github/workflows/gates.yml`, which runs the battery on every pull request and marks each red there. It also runs on pushes to the branch you installed on. Make its check required in your branch protection, so a red battery blocks the merge, and keep the workflow file where the authors it checks cannot edit it.

CI runs the release that `version` in `checkwright.lock` names. `update` changes that line, so CI runs the new checks once you push its commit. Leave the workflow's `uses:` line alone: it pins only the step that fetches the release, and `update` never rewrites it. To check pushes to more branches, add them under `branches:`. If you rename your default branch, change its name there too, since no `checkwright` command rewrites this file and pushes to the new name would otherwise go unchecked.

On another CI service, check out the full history and run `./scripts/checkwright-gates --run`, on the same kind of system the install was made on. The job fails when a check does.

## What an install leaves to you

`init` writes no coding-agent settings and no stage commands. Until you add them, no guard checks your agent's commands, and only the git hooks and CI check its work. The steps are in the READMEs of [guard-kit](guard-kit/README.md#install) and [lifecycle-kit](lifecycle-kit/README.md#install).

## Changing a setting

Each kit has its own settings file, such as `scripts/canon-config.knobs` for canon-kit. `./scripts/checkwright-gates --emit knob-roster` prints every setting with its default. Write values without quotes. A list takes one `NAME[] = value` line per entry.

To keep other people's code out of the link check, add this to `scripts/canon-config.knobs`:

```text
CANON_KIT_MDREF_EXCLUDE[] = third_party/**
```

It also takes the folder out of `check-docs-cmd`, which checks the commands that documents name. No setting separates the two.

If the next commit calls `scripts/CHECK-GRAPH.html` stale, run the command it prints and commit that file too.
