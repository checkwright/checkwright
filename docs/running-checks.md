---
title: Running checks
nav_parent: install
nav_child_order: 4
description: How to run one check or all, what a commit runs, how to set up a clone, and what a failing or inert check means.
---
<!-- subject: running-checks -->

# Running checks on your repository

`init` places the gate binary, `scripts/checkwright-gates`. Run it from your repository's top level:

- `./scripts/checkwright-gates --run` runs every registered check;
- `./scripts/checkwright-gates --only <check>` runs one that `scripts/gates.list` names.

## What a check reads

A check reads all the files it covers, as they are on disk, and has no option to read only your change. The exceptions are checks of a change itself, such as `check-gate-tamper`. So:

- It reports old findings too. Fix them, or exclude the path where the check [has a setting for it](maintenance.md#changing-a-setting).
- An unstaged edit can refuse a commit of other files.
- The link check skips a file you have not added with `git add`.

## What a commit runs

A commit runs only the checks its staged files trigger, and one that only deletes files runs none. So run them all before you push. `git commit --no-verify` skips the hooks once.

By default, neither a commit nor a full run contacts a server. These do, flags for developing the kits aside:

- the install line and `npx`, any verb;
- the [weekly update check](upgrade.md#the-weekly-update-check) in `doctor` and the session-context hook;
- `--usage-poll` and `--run-annotations`, when you call or wire them;
- a command you set that does, run by a check or a flag such as `--cache-ttl`.

## Setting up a clone

Linked worktrees share their clone's hooks. A new clone has none until you run `./scripts/checkwright-gates --install-hooks` in it. That changes no tracked file. It places the binary as `pre-commit` and `commit-msg` in `gate-hooks` under the clone's git directory, and points `core.hooksPath` there. A hook you already had keeps running. `git config --unset core.hooksPath` turns them off.

**If `init --binary untracked` kept the binary out of git**, a fresh clone lacks it. First run the install line there, with `CHECKWRIGHT_VERSION` set to the `version` in `checkwright.lock`:

```sh
curl -fsSL https://checkwright.dev/install.sh | CHECKWRIGHT_VERSION=<version> sh
```

It places the binary in `scripts/.checkwright-bin/`, checks it against the lock and commits nothing. Use it in the commands above. On Windows, take the form in [Managing](maintenance.md#managing), with `init`.

## When a check fails

It prints what it found and a `help:` line. Run by hand, it also prints the web address of its rule. For its document and section instead, empty `GATE_SDK_SPEC_BASE_URL` in `scripts/gate-sdk-config.knobs`.

Exit `1` means a finding. Exit `3` means a check could not run, often over a mistyped setting.

## Inert checks

Checks a green run lists as `inert:` found nothing to read, or wait for a setting. The page-length check needs both lines in `scripts/canon-config.knobs`:

```text
CANON_KIT_PAGE_LENGTH_PAGES[] = docs/*.md
CANON_KIT_PAGE_LENGTH_MAX_WORDS = <number>
```

The link check reads only `README.md`, `SPEC.md` and `CLAUDE.md` files. To cover others, list every pattern, those included, as `CANON_KIT_MANIFEST_FILES[] = <pattern>` lines.

These checks read the kits' own files alone, so over an unedited, pinned package their result never changes: `check-assertion-strength`, `check-front-end-fail-open`, `check-install-disposition`, `check-knob-default-coupling`, `check-readme-roster`, `check-template-registry-parity` and `check-test-hermetic`. Keep them if your repository commits the kits, you edit one, or `GATE_SDK_KIT_DIRS` names a kit of your own. Otherwise drop each in one of two ways:

- delete its line from `scripts/gates.list`;
- where that list registers `check-gate-substrate-parity`, which refuses an unexplained absence, replace the line with `# unregistered: <check> — <reason>`.
