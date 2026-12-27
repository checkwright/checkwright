---
title: Uninstalling
nav_parent: install
nav_child_order: 7
description: How to remove the whole install or one kit, and what stays behind.
---
<!-- subject: uninstall -->

# Uninstalling Checkwright

`checkwright uninstall` reverses the install in one commit, or with none for a personal install. Any release that reads your `checkwright.lock` can run it.

**Up to v0.111.0 it deletes two files that stood before the install**, unless you edited them since: a `CLAUDE.md` that `init` added its block to, and `scripts/gate-sdk-config.knobs`. Copy them first, or bring committed ones back with `git restore --source=HEAD~1 <file>`. Then delete what `init` added. From the first release after v0.111.0, `CLAUDE.md` stays without the block, and the settings file stays whole.

See the plan, then run it:

```sh
curl -fsSL https://checkwright.dev/install.sh | sh -s -- uninstall --dry-run
```

```sh
curl -fsSL https://checkwright.dev/install.sh | sh -s -- uninstall
```

[Managing](maintenance.md#managing) shows the Windows and Node forms.

It keeps and reports other files you edited. If you placed the git hooks, it ends by printing a `git config` line for you to run.

Your `PATH` changes stay. If a personal install lost its `checkwright.lock`, delete the files its block in `.git/info/exclude` lists, then run `uninstall` to clear the block.

## Removing one kit

`checkwright init --without-kit <kit>` stops that kit's checks and leaves its directory. Delete it, then commit:

```sh
git rm -r <kit>/
```
