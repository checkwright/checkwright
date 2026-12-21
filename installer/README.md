# Checkwright

The activation path for **Checkwright**, whose kits are listed in the [kit reference](https://checkwright.dev/kits.html).

## What this package is

A one-shot vendoring installer. It copies pinned kit source out of its own payload into your repository and commits it, then prints the commands that finish the setup. What governs your tree afterwards is committed and auditable: every gate arrives with its declaration and the one-line invariant that declaration carries, its `# spec:` pointer, and its `good/`+`bad/` fixture pair, and a gate whose implementation is compiled arrives as a digest-verified binary rather than as source. The specification section behind each pointer is published rather than packed ([gate-sdk/SPEC.md §Consumer payload](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#consumer-payload), which rules that and bounds it).

What it is not: a dependency channel. Nothing resolves at your build time and the installer writes no dependency reference, no registry lockfile entry and no install-time lifecycle script — the contract and what it costs are [`installer/SPEC.md` §The dependency boundary](SPEC.md#the-dependency-boundary).

## Before you run it

Each transport carries its own requirement, and each belongs to the delivery path alone. The Requirements page's prerequisites block lists each transport's tools and their floors, per system. The gate battery this vendors uses none of them, and no delivery-path tool joins the toolchain roster.

The toolchain the battery *does* assert, with its version floors, is on the Requirements page. `checkwright doctor` renders it as an exit status and `init` gates on that before any file is written, so a machine below the floor is refused rather than half-installed.

## Quick start

From your repository's root, in a new project or an existing one with every change committed, run the one line for your system on the install page: [macOS and Linux](https://checkwright.dev/install.html#macos-and-linux) or [Windows](https://checkwright.dev/install.html#windows). The Release tarball recipe on the [Manual steps](https://checkwright.dev/manual-install.html) page is the step-by-step alternative. Either unpacks outside the repository, because `init` refuses a worktree that is not clean.

With Node already present the same install is one command, `npx checkwright init` — same payload, same `init`, same `checkwright.lock`; only the fetch differs, and on Windows the [`PATH` block](https://checkwright.dev/install.html#windows) runs first. `npx checkwright init --profile prose` picks a profile ([Choosing a profile](#choosing-a-profile) below), and `npx checkwright demo` shows the adoption arc in a scratch repository first, without touching yours ([what it runs](https://checkwright.dev/install.html#install)).

The kits, their `.gate` descriptors and a `gates.list` ship only in this package and the Release tarball that carries the same payload. A Release's per-target archive, `checkwright-gates-<version>-<target>.tar.gz`, holds the gate binary and its sidecar alone, and from the first release after v0.41.0 the Release carries the archive's own `.sha256` and build attestation beside it. On its own the archive runs one compiled-in gate and has no set to `--run`. A CI job holding only the binary runs one gate directly, or a set through a registry it builds from the tarball's descriptors ([Binary-only CI](https://checkwright.dev/binary-only.html)).

`init` vendors the selected profile's kit directories, writes a `gates.list` seeded with each kit's starting gates alongside the config seam those kits need and, where the repository has a GitHub remote, a CI workflow, and makes **one commit** naming the install and the version. That commit runs the clone's own hooks, and if one refuses it the files stay staged and the setup commands still print. It ends by printing the commands that finish the setup, each with its reason — deliberately not copied here, because what `init` prints is `init`'s to say ([`installer/SPEC.md` §init](SPEC.md#init)).

Re-running is idempotent and non-destructive. `init` reads the per-file hash `checkwright.lock` recorded: a file still at its recorded hash is rewritten, and one you have changed since is **reported rather than overwritten** unless you pass `--force`. A registry or config file `init` never wrote is kept and reported the same way. A gate the release adds is run on your tree, and where your registry registers `check-gate-substrate-parity` it is declared `# unregistered:` with its result, so the update's commit lands. Register it or keep it out. `--dry-run` prints the file plan and the manifest and writes nothing.

## What you can run

`init` makes an install; the rest manage one after it exists. Each is an arm of the gate binary the payload carries, reached through the bootstrap, and the roster's owner is the binary — `checkwright --help` reads it off the artifact rather than off a list beside it, so it cannot promise a verb this build does not implement.

| verb | asks |
| --- | --- |
| `init` | vendor this profile's kits into my repository |
| `doctor` | can this machine run the battery, and what is installed here? |
| `diff` | which of the files `init` wrote have I changed? |
| `update` | bring the install here up to the version this package carries |
| `uninstall` | reverse the install, keeping anything I have edited |
| `demo` | show me the adoption arc without touching my repository |
| `prove` | is a done claim caught on my own tree, and what here is enforced? |
| `impact` | what does upgrading to this release change here, and what must I fix? |

`doctor` and `diff` write nothing, so neither takes a `--dry-run`, and nor do `demo`, `prove` and `impact`, whose only writes are to a scratch repository each removes. Every verb that does write takes one, and it means the same thing in each: print the plan, write nothing, exit 0.

`uninstall` reverses an install against the roster `init` recorded, keeping and reporting any file you edited rather than removing it — which is what lets an evaluation you decide against leave nothing of its own behind.

The flags each verb takes, owned by the binary as the verbs are:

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

`init --user <arm>` installs one session-hook arm with no repository at all: the gate binary and the arm's knob file go in your per-user data dir (`~/.local/share/checkwright`, or `%LOCALAPPDATA%\checkwright`), the arm's scratch and log in your per-user state dir, and the harness settings entry for the arm is printed for you to merge, never written. `update --user` re-places every arm it recorded, and `uninstall --user` removes them, keeping the state dir and any knob file you edited ([`installer/SPEC.md` §The user install](SPEC.md#the-user-install)).

`init --doctrine-only` vendors doctrine-kit alone, with its block in your agent file, and stages it for you to commit: no gate battery, registry or binary. `init --doctrine-reference` writes the block alone, its link naming the doctrine at the commit this package was built from, and vendors nothing of the kit ([`installer/SPEC.md` §The doctrine installs](SPEC.md#the-doctrine-installs)).

`init --project <dir>` serves a clone whose gate battery lives in another repository: it places this clone's git hooks for the project in that directory and vendors nothing, so each commit here runs that project's gates over this clone ([`installer/SPEC.md` §The project install](SPEC.md#the-project-install)).

`init --binary untracked` keeps the gate binary out of git: it goes in an ignored directory and the lock records every target's digest. A fresh clone gets its binary by running the one-line install's `init` with `CHECKWRIGHT_VERSION` set to the lock's `version`, which verifies the binary against the lock and commits nothing ([`installer/SPEC.md` §The binary mode](SPEC.md#the-binary-mode)). `init --libc musl` places the static musl binary on Linux, so a tree's binary also runs on hosts below the glibc one's floor, and `update` keeps the choice ([`installer/SPEC.md` §The libc preference](SPEC.md#the-libc-preference)).

`npx checkwright@<version> impact` previews the upgrade to that release over a scratch clone of your `HEAD`: each gate it reds, as `red-until-fixed` with the release-note bullets that name it as fix lines, and each note bullet reaching your registry or knobs as `silent`. It exits 1 while any gate reds. Pass `--target <dir>` to preview an unpacked package instead ([`installer/SPEC.md` §impact](SPEC.md#impact)).

## Choosing a profile

`starter`, `workflow`, `delegation`, `prose`, `full`. Not rungs on one ladder: the profiles are ordered by kit-set containment, so moving to one that contains yours only ever adds, and two that contain neither the other — `prose` and either of `workflow` and `delegation` — are alternatives rather than steps.

- **`starter`** — the gate SDK on its own: a battery, a pre-commit hook, and gates that red on real defects in your tree with no configuration outside your gates directory.
- **`workflow`** — `starter` plus the stage machine and the recorded test runs, the least on which `prove` catches a done claim; it keeps `starter`'s gates.
- **`delegation`** — adds to `workflow` the rest of the kits whose subject is the agent session itself.
- **`prose`** — adds canon-kit instead, for a repository whose artifacts are documents rather than code.
- **`full`** — everything in the payload.

`starter`, `workflow`, `delegation` and `prose` are rosters in `profiles.list`, each membership recorded beside the criterion behind it; `full` is derived from the payload at run time rather than listed. `--recipe <name>` applies a recipe the package carries, for a tree another tool lays out, such as a spec toolkit's.

`--with-kit`, `--without-kit`, `--with-gate` and `--without-gate` adjust a profile per install, `--without-seed` declines a create-once file such as the CI workflow, and a gate file of your own under a kit gate's name, in your gates directory, replaces it ([SPEC.md §Selecting kits and gates](SPEC.md#selecting-kits-and-gates)).

## Where the design lives

`installer/SPEC.md` in the repository, published at
<https://checkwright.dev/installer/SPEC.html> — the install boundary the
bootstraps hand to, each verb's contract, the manifest's wire shape, the packer
and the consumer smoke.

<https://checkwright.dev> and <https://github.com/checkwright/checkwright>.

## License

Licensed under Apache-2.0, with the text in `LICENSE` beside this file in the package.
