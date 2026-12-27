# Checkwright

The installer for **Checkwright**, whose kits are listed in the [kit reference](https://checkwright.dev/kits.html). `init` copies the kits you choose into your repository and commits them.

## What this package is

This package is not a dependency. It adds nothing to your manifest or package lockfile, runs no install script, and fetches nothing when you build. The committed copies run unchanged until you run `update` from a newer version, so raising the package's version alone changes nothing. Each gate arrives with a passing and a failing fixture, and the gate binary is checked against a published digest.

## Installing

From your repository's root, with every change committed, run the one line for your system on the [install page](https://checkwright.dev/install.html), which installs the Release tarball. With Node, `npx checkwright init` is the same install; on Windows, run the page's [`PATH` block](https://checkwright.dev/install.html#windows) first. `npx checkwright demo` shows what an install does in a scratch repository, without touching yours. If you unpack the package yourself, do it outside the repository, because `init` refuses a worktree that is not clean.

- [Choosing Checkwright](https://checkwright.dev/choosing.html): whether it fits your repository, and the alternatives.
- [Requirements](https://checkwright.dev/requirements.html): systems, tools and install size.
- [Profiles](https://checkwright.dev/profiles.html): which kits to take.
- [Running checks](https://checkwright.dev/running-checks.html): on demand, at commit, and when one fails.
- [Maintenance](https://checkwright.dev/maintenance.html): settings and CI, with the pages for [upgrading](https://checkwright.dev/upgrade.html) and [uninstalling](https://checkwright.dev/uninstall.html).
- [Binary-only CI](https://checkwright.dev/binary-only.html): gates in a CI job that installs nothing.

## What you can run

`checkwright --help` prints this list from the binary itself.

| verb | asks |
| --- | --- |
| `init` | vendor this profile's kits into my repository |
| `doctor` | can this machine run the battery, and what is installed here? |
| `diff` | which of the files `init` wrote have I changed? |
| `update` | bring the install here up to the version this package carries |
| `uninstall` | reverse the install, keeping my own files and anything I have edited |
| `demo` | show me the adoption arc without touching my repository |
| `prove` | is a done claim caught on my own tree, and what here is enforced? |
| `impact` | what does upgrading to this release change here, and what must I fix? |

The verbs without a `--dry-run` below write nothing to your repository.

| flag | verbs | means |
| --- | --- | --- |
| `--profile` | `init`, `update` | vendor this profile |
| `--recipe` | `init`, `update` | apply this payload recipe; repeats |
| `--no-recipe` | `init`, `update` | clear the recorded recipes |
| `--dry-run` | `init`, `update`, `uninstall` | print the plan, write nothing |
| `--force` | `init`, `update`, `uninstall` | overwrite what the verb would otherwise protect |
| `--no-commit` | `init`, `update`, `uninstall` | stage the change and leave the commit to you |
| `--personal` | `init`, `update` | install untracked, for this clone alone, committing nothing |
| `--with-kit` | `init`, `update` | add this kit to the profile; repeats |
| `--without-kit` | `init`, `update` | take this kit out of the profile; repeats |
| `--with-gate` | `init`, `update` | register this gate too; repeats |
| `--without-gate` | `init`, `update` | drop this gate from the registry; repeats |
| `--without-seed` | `init`, `update` | decline this create-once seed; repeats |
| `--no-selection` | `init`, `update` | clear the recorded kit and gate selection |
| `--replace-selection` | `init`, `update` | replace the recorded kit and gate selection with this run's, instead of refusing a run that drops part of it |
| `--user` | `init`, `update`, `uninstall` | manage one session-hook arm installed for you, not for a repository |
| `--doctrine-only` | `init`, `update` | vendor the delivery doctrine alone, staged and not committed |
| `--doctrine-reference` | `init`, `update` | write the doctrine block alone, linking the doctrine at the package's commit, staged and not committed |
| `--binary` | `init`, `update` | commit the gate binary (`tracked`, the default) or keep it out of git (`untracked`) |
| `--libc` | `init`, `update` | place the binary the install ran (`auto`, the default) or, on Linux, the static musl one (`musl`) |
| `--project` | `init` | place this clone's git hooks for the project in this absolute directory, vendoring nothing |
| `--target` | `impact` | preview the upgrade to the package unpacked in this directory |

**A binary kept out of git.** `init --binary untracked` puts the gate binary in an ignored directory. Use it when your team works on several systems: a committed binary runs only on the kind of system that installed it. Each fresh clone then [fetches its own](https://checkwright.dev/running-checks.html#setting-up-a-clone).

**A binary for older Linux hosts.** `init --libc musl` places the static binary, which also runs below the glibc floor. `update` keeps the choice.

**One session hook, no repository.** `init --user <arm>` puts the binary and the arm's knob file in your per-user data directory (`~/.local/share/checkwright`, or `%LOCALAPPDATA%\checkwright`) and prints the harness settings entry for you to merge. `update --user` renews every arm it recorded. `uninstall --user` removes them, keeping your logs and any knob file you edited.

**The delivery doctrine alone.** `init --doctrine-only` vendors doctrine-kit and its block in your agent file, with no gates and no binary. `init --doctrine-reference` writes only the block, linking the published doctrine. Both leave the commit to you.

**Gates kept in another repository.** `init --project <dir>` places this clone's git hooks for the project in that directory, so each commit here runs that project's gates over this clone. First make `GATE_SDK_NATIVE_BIN` an absolute path in the project's `scripts/gate-sdk-config.knobs`.

## License

Licensed under Apache-2.0, with the text in `LICENSE` beside this file in the package.
