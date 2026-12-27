---
title: Maintenance
nav_parent: install
nav_child_order: 3
---
<!-- subject: upgrade -->

# Managing and upgrading an install

## Managing

`checkwright <verb>` below means the one line with `<verb>` as its argument (`sh -s -- <verb>` on macOS and Linux, the script-block form on Windows, since `irm … | iex` takes none), your install recipe's `init` line with `<verb>` in place of `init`, or `npx checkwright <verb>`. Each verb answers in its exit status, so a CI step can gate on it.

- `checkwright doctor` checks this machine against [Requirements](requirements.md) and reports what is installed.
- `checkwright diff` lists the vendored files you have changed. Exit `0` means none.
- `checkwright prove` shows what your install enforces and whether a task claimed done with no evidence is caught on your `HEAD`. Exit `0` means held. The `then:` line `init` printed runs it through the binary `init` placed.
- `checkwright update` upgrades the install to the version you are running.
- `checkwright uninstall` reverses the install in one commit, or with none for a personal install.

`uninstall` needs no version: any release that reads your `checkwright.lock` runs it, so the one line reverses an install an older release made. `uninstall` removes only files `init` wrote and you left untouched. It keeps and reports any you edited, and never removes a file you wrote. An agent file you had before the install stays, with the block `init` added taken out. A `scripts/gate-sdk-config.knobs` with settings of your own stays as it is, `init` lines included, for you to delete. Run it with `--dry-run` first to see the plan. A remedy block changes your machine and not your repository, so `uninstall` leaves it in place. A personal install's exclude lines can outlive a deleted `checkwright.lock`. Run with no lock, `uninstall` removes this worktree's lines once no path they list remains, and those of worktrees since removed. If you placed the git hooks, `uninstall` ends by printing a `git config` line that you run yourself.

`checkwright init --without-kit <kit>` stops that kit's checks and leaves its directory in place. Delete it with `git rm -r <kit>/` and commit.

### Requiring the CI check

The pre-commit hook is a local backstop anyone can skip. Where your repository has a GitHub remote, `init` also commits `.github/workflows/gates.yml`, which runs the battery on every pull request and marks each red there. It also runs on pushes to the branch you installed on. Make its check required in your branch protection, so a red battery blocks the merge, and keep the workflow file where the authors it checks cannot edit it.

CI runs the release that `version` in `checkwright.lock` names. `update` changes that line, so CI runs the new checks once you push its commit. Leave the workflow's `uses:` line alone: it pins only the step that fetches the release, and `update` never rewrites it. To check pushes to more branches, add them under `branches:`. If you rename your default branch, change its name there too, since no `checkwright` command rewrites this file and pushes to the new name would otherwise go unchecked.

On another CI service, check out the full history and run `./scripts/checkwright-gates --run`, on the same kind of system the install was made on. The job fails when a check does.

## What an install leaves to you

`init` writes no coding-agent settings and no stage commands. Until you add them, no guard checks your agent's commands, and only the git hooks and CI check its work. The steps are in the READMEs of [guard-kit](guard-kit/README.md#install) and [lifecycle-kit](lifecycle-kit/README.md#install).

## What a commit checks

A commit runs only the checks its staged files trigger, and one that only deletes files runs none. So run `./scripts/checkwright-gates --run` before you push: it runs every registered check.

Checks read files as they are on disk. An unstaged edit can therefore refuse a commit of other files. The link check skips a file you have not added with `git add`.

## Failing and inert checks

A failing check prints what it found, a `help:` line and where its rule is written. A commit names a document and section; a check you run yourself gives a web address. The address comes from `GATE_SDK_SPEC_BASE_URL` in `scripts/gate-sdk-config.knobs`. Empty that setting, and your own runs name the document and section too; `update` keeps your edit. Rerun it alone with `./scripts/checkwright-gates --only <check>`. Exit `1` means a finding; `3` means a check could not run, often over a mistyped setting.

A green run that lists checks as `inert:` is not broken. They found nothing to read, or wait for a setting. The page-length check needs both lines in `scripts/canon-config.knobs`:

```text
CANON_KIT_PAGE_LENGTH_PAGES[] = docs/*.md
CANON_KIT_PAGE_LENGTH_MAX_WORDS = <number>
```

The link check reads only `README.md`, `SPEC.md` and `CLAUDE.md` files. To cover others, list every pattern, those included, as `CANON_KIT_MANIFEST_FILES[] = <pattern>` lines.

## Changing a setting

Each kit has its own settings file, such as `scripts/canon-config.knobs` for canon-kit. `./scripts/checkwright-gates --emit knob-roster` prints every setting with its default. Write values without quotes. A list takes one `NAME[] = value` line per entry.

To keep other people's code out of the link check, add this to `scripts/canon-config.knobs`:

```text
CANON_KIT_MDREF_EXCLUDE[] = third_party/**
```

It also takes the folder out of `check-docs-cmd`, which checks the commands that documents name. No setting separates the two.

If the next commit calls `scripts/CHECK-GRAPH.html` stale, run the command it prints and commit that file too.

## Upgrading

Release channel: **preview**

While the channel reads `preview`, versions are `0.x`, a minor may break things, and every GitHub Release is marked pre-release, so none shows as Latest. Take a release from the releases list, or name an explicit version. Never rely on the Latest pointer.

To preview an upgrade, run `npx checkwright@<version> impact`, or `impact --target <dir>` with a package you unpacked in that directory. On a scratch clone of your `HEAD`, it lists each gate the release reds as `red-until-fixed`, with the release-note lines that fix it. A note that reaches your gates or knobs without a red is `silent`. Exit `1` means a gate reds.

An upgrade has two phases:

1. Run `checkwright update` from the new version, verified as an install is: `curl -fsSL https://checkwright.dev/install.sh | CHECKWRIGHT_VERSION=<version> sh -s -- update`. Then run the commands it prints. Where you keep your own `gates.list`, each gate the release adds is listed with its result on your tree, so you can register the ones you want. Where that list registers `check-gate-substrate-parity`, `update` also writes each new gate there as `# unregistered:`. If a kit now ships a `.knobs` config in place of a `*-config.sh`, move your settings into the `.knobs` file and delete the old one.
2. Run the full battery. The gates that go red are your worklist. The release note says why each one moved.

Teammates get the upgrade when they pull its commit, and their hooks need no new install. An older release refuses to install over a newer one. To go back, undo the update's commit with `git revert`.

Every release note opens with **In brief**: a table linking each section below with its entry count and who acts on it, then a few plain bullets on what you get and whether you must act. Its **New and tightened gates**, **Knob changes**, **Gate-authoring changes**, **Platforms** and **Behavior changes** sections list what you reconcile. Each says "None." when there is nothing. The [releases page](releases.md) tabulates every note, with whether each needs action on upgrade. From the first release after v0.51.0, each GitHub Release's body is a machine-readable record of the same changes and assets.

An installed tree whose remotes share the upstream's host checks for a newer release once a week with `git ls-remote`, which shows that host your IP address, and `doctor` and the session-context hook say when one exists. `GATE_SDK_UPDATE_SCOPE = any-host` widens the check to every tree, one with no remote included. Set `GATE_SDK_UPDATE_CHECK = off` in your gates directory's `gate-sdk-config.knobs` to turn it off.
