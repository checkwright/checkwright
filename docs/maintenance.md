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

`uninstall` needs no version: any release that reads your `checkwright.lock` runs it, so the one line reverses an install an older release made. `uninstall` removes only files `init` wrote and you left untouched. It keeps and reports any you edited, and never removes a file you wrote. Run it with `--dry-run` first to see the plan. A remedy block changes your machine and not your repository, so `uninstall` leaves it in place. A personal install's exclude lines can outlive a deleted `checkwright.lock`. Run with no lock, `uninstall` removes this worktree's lines once no path they list remains, and those of worktrees since removed.

### Requiring the CI check

The pre-commit hook is a local backstop anyone can skip. Where your repository has a GitHub remote, `init` also commits `.github/workflows/gates.yml`, which runs the battery on every push and pull request at the release you installed and marks each red on the pull request. Make its check required in your branch protection, so a red battery blocks the merge, and keep the workflow file where the authors it checks cannot edit it.

## Upgrading

Release channel: **preview**

While the channel reads `preview`, versions are `0.x`, a minor may break things, and every GitHub Release is marked pre-release, so none shows as Latest. Take a release from the releases list, or name an explicit version. Never rely on the Latest pointer.

To preview an upgrade, run `npx checkwright@<version> impact`, or `impact --target <dir>` with a package you unpacked in that directory. On a scratch clone of your `HEAD`, it lists each gate the release reds as `red-until-fixed`, with the release-note lines that fix it. A note that reaches your gates or knobs without a red is `silent`. Exit `1` means a gate reds.

An upgrade has two phases:

1. Run `checkwright update` from the new version, verified as an install is: `curl -fsSL https://checkwright.dev/install.sh | CHECKWRIGHT_VERSION=<version> sh -s -- update`. Then run the commands it prints. Where you keep your own `gates.list`, each gate the release adds is listed with its result on your tree, so you can register the ones you want. Where that list registers `check-gate-substrate-parity`, `update` also writes each new gate there as `# unregistered:`. If a kit now ships a `.knobs` config in place of a `*-config.sh`, move your settings into the `.knobs` file and delete the old one.
2. Run the full battery. The gates that go red are your worklist. The release note says why each one moved.

Every release note opens with **In brief**: a table linking each section below with its entry count and who acts on it, then a few plain bullets on what you get and whether you must act. Its **New and tightened gates**, **Knob changes**, **Gate-authoring changes**, **Platforms** and **Behavior changes** sections list what you reconcile. Each says "None." when there is nothing. The [releases page](releases.md) tabulates every note, with whether each needs action on upgrade. From the first release after v0.51.0, each GitHub Release's body is a machine-readable record of the same changes and assets.

An installed tree whose remotes share the upstream's host checks for a newer release once a week with `git ls-remote`, which shows that host your IP address, and `doctor` and the session-context hook say when one exists. `GATE_SDK_UPDATE_SCOPE = any-host` widens the check to every tree, one with no remote included. Set `GATE_SDK_UPDATE_CHECK = off` in your gates directory's `gate-sdk-config.knobs` to turn it off.
