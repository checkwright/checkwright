---
title: Upgrading
nav_parent: install
nav_child_order: 6
description: How to preview a release on your tree, move to it, undo the move, and turn the weekly update check off.
---
<!-- subject: upgrade -->

# Upgrading an install

Release channel: **preview**

While the channel reads `preview`, versions are `0.x`, a minor may break things, and every GitHub Release is marked pre-release, so none shows as Latest. Take a version from the [releases page](releases.md), which tabulates every release note and whether it needs action. Never rely on the Latest pointer.

## Previewing a release

Run `npx checkwright@<version> impact`, or `impact --target <dir>` with a package you unpacked in that directory. On a scratch clone of your `HEAD`, it lists each check the release turns red as `red-until-fixed`, with the release-note lines that fix it. A note that reaches your checks or settings without a red is `silent`. Exit `1` means a check turns red.

## Moving to a release

Run `update` from the new version, which is verified as an install is:

```sh
curl -fsSL https://checkwright.dev/install.sh | CHECKWRIGHT_VERSION=<version> sh -s -- update
```

[Managing](maintenance.md#managing) shows the Windows and Node forms.

Then run the commands it prints. The checks that turn red are your worklist, and the release note says why each one moved.

If you keep your own `gates.list`, `update` lists each check the release adds with its result on your tree, so you can register the ones you want. If that list registers `check-gate-substrate-parity`, `update` also writes each new one there as `# unregistered:`.

If a kit now ships a `.knobs` file in place of a `*-config.sh`, move your settings into it and delete the old file.

Teammates get the upgrade when they pull its commit, and their hooks need no new install. If the binary is [kept out of git](running-checks.md#setting-up-a-clone), a pull leaves the old one in place. `doctor` says so. So does a `note:` on each check run and commit, unless the old binary is from a release that did not have the note yet. Run the install line again in each clone, with the new `CHECKWRIGHT_VERSION`. An older release refuses to install over a newer one. To go back, undo the update's commit with `git revert`.

## Reading a release note

**In brief** opens every note: what you get, and who must act on each section below it. **New and tightened gates**, **Knob changes**, **Gate-authoring changes**, **Platforms** and **Behavior changes** list what you reconcile, and say "None." when there is nothing. From v0.52.0 on, a GitHub Release's body is a machine-readable record of the same changes.

## The weekly update check

If a remote of your repository is on the upstream's host, `doctor` and the session-context hook check for a newer release once a week with `git ls-remote`, which shows that host your IP address. In your gates directory's `gate-sdk-config.knobs`, `GATE_SDK_UPDATE_CHECK = off` turns it off, and `GATE_SDK_UPDATE_SCOPE = any-host` widens it to every repository, one with no remote included.
