---
title: Profiles
nav_parent: install
nav_child_order: 2
description: Which kits each install profile takes, how to add or drop a kit or a check, and how to install for yourself alone.
---
<!-- subject: profiles -->

# Install profiles

A profile is a set of kits. Name one as you [install](install.md#install):

```sh
curl -fsSL https://checkwright.dev/install.sh | sh -s -- init --profile <name>
```

[Managing](maintenance.md#managing) shows the Windows and Node forms, and what `checkwright <verb>` stands for below. The profiles:

- `starter` — gate-sdk alone;
- `workflow` — `starter` plus lifecycle-kit (the stage machine) and evidence-kit (the recorded test runs): the least that catches a task claimed done with no evidence;
- `delegation` — `workflow` plus the agent-session kits: queue-kit, delegation-kit, context-kit, guard-kit, doctrine-kit;
- `prose` — `starter` plus canon-kit, for a repository of documents;
- `full` — every kit.

With no `--profile`, a first install takes `starter` and a re-run keeps the recorded one. [What an install places](requirements.md#what-an-install-places) sizes each. If another toolkit writes your specs, pass `--recipe` and its name, as [Spec toolkits](spec-toolkits.md) shows.

`--dry-run` prints the plan and writes nothing. Re-running `init` is safe: files you wrote or edited are reported, not overwritten, unless you pass `--force`. Moving to a profile that contains yours only adds.

## Choosing kits and checks

Each of these flags repeats:

- `--with-kit` and `--without-kit` add or drop a kit;
- `--with-gate` and `--without-gate` add or drop one check;
- `--without-seed` skips a file `init` seeds, such as the CI workflow.

`checkwright.lock` records them, and re-runs keep them. A run that names only some of them is refused: repeat them all, or pass `--replace-selection`. `--no-selection` clears them.

To replace a check, put your own of that name in your gates directory, which `init` never overwrites.

## On a project that does not adopt it

`checkwright init --personal` installs the checks for you alone. It commits nothing: the files stay untracked, listed in this clone's `.git/info/exclude`, which every worktree of the clone reads. Your hooks and `--run` check your commits in this clone, and the project's CI runs none of it. If a hook manager runs this clone's hooks, `--install-hooks` keeps them running, ahead of the checks where they share a hook.

It takes `starter` or `prose`. The other profiles carry the workflow, which commits its own record, so they are refused.
