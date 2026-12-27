---
title: Uninstalling
nav_parent: install
nav_child_order: 7
description: How to remove the whole install or one kit, and what stays behind.
---
<!-- subject: uninstall -->

# Uninstalling Checkwright

`checkwright uninstall` reverses the install in one commit, or with none for a personal install. Any release that reads your `checkwright.lock` can run it. See the plan first with `--dry-run`:

```sh
curl -fsSL https://checkwright.dev/install.sh | sh -s -- uninstall --dry-run
```

On Windows or with Node, spell it as [Managing](maintenance.md#managing) shows.

It removes only files `init` wrote and you left untouched, and reports the ones it keeps. If you placed the git hooks, it ends by printing a `git config` line for you to run.

From the first release after v0.111.0, an agent file you had before the install stays, with the block `init` added taken out, and a `scripts/gate-sdk-config.knobs` with settings of your own stays whole, its `init` lines for you to delete.

It leaves in place any `PATH` change you made to install. If a personal install lost its `checkwright.lock`, delete its files, then run `uninstall` to clear their exclude lines.

## Removing one kit

`checkwright init --without-kit <kit>` stops that kit's checks and leaves its directory. Delete it, then commit:

```sh
git rm -r <kit>/
```
