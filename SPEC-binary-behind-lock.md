# SPEC amendment: a run says when its binary is not the lock's release

Amends **gate-sdk/SPEC.md** §run-gates and §git-hook, **installer/SPEC.md** §The binary mode and §The manifest, and `docs/upgrade.md`, for queue entry `untracked-binary-behind-lock`. Where the binary is kept out of git and its release differs from the one `checkwright.lock` records, `--run` and the pre-commit hook say so in one line on stderr and judge as before.

**Why.** Under `init --binary untracked` a pull moves the lock and leaves the binary. Read on the published v0.111.0 and v0.112.0, in a scratch repository: after the pull, `--run` exits 0 with an empty stderr and a commit prints its usual green line, while `doctor` alone reports `DIGEST MISMATCH`. The other direction reads the same: on a branch whose lock is older than the binary, `doctor` alone reports it, and `init` at the lock's version places that release's binary and commits nothing. So one remedy, fetching the lock's version, is right both ways.

**Refused:**

- **Comparing the digest in each run.** It would also catch changed bytes of the right release. It reads and hashes the whole binary each time: about 97 ms for 21.7 MB, where a one-file commit's run takes 49 ms. `doctor` and `prove` already make that comparison.
- **Refusing to run.** One teammate's upgrade would stop every other clone's commits until each had fetched a release over the network.

**Landing order.** One commit. Delta 1 is the function, delta 2 its two callers, delta 3 the pages.

## What changes

### (1) One function decides whether a line is owed, and which {design-bearing} {user-facing: lead decision, 2026-12-28, a line on stderr and never a change of exit status}

`installer::lock` gains one function, pure over its inputs: the parsed manifest, the running binary's release stamp, whether the stamp is exact, and the running target. It returns no line or one of two. A thin wrapper hands it `checkwright.lock` in the working directory and the build's own values.

In gate-sdk/SPEC.md §run-gates, after the paragraph opening *Where the release stamp comes from*, a paragraph joins (**Not yet applied**):

> **A run says when its binary is not the lock's release.** Where `checkwright.lock` records the `untracked` binary mode, a pull or a branch switch moves the lock and leaves the binary (installer/SPEC.md §The binary mode). So `--run`, under every selector, and `--git-hook pre-commit` over a non-empty staged set compare the release stamp with the lock's `version` before they read the registry, and print one line on stderr where the two differ: `note: this gate binary is release <stamp>, and checkwright.lock records <version>; run the install line again here with CHECKWRIGHT_VERSION set to <version>`. Where the lock's `digests` hold no row for the placed target, that release has no binary to fetch, and the line ends `records <version>, which has no binary for <target>` instead. The line changes no exit status and leaves stdout alone, so the `--json` document and the SARIF log are unchanged. It is printed ahead of the registry so that a refusal the older binary raises over a newer tree's settings is read beside its likely cause. Nothing prints where the stamp is not exact, since a local build is no release, where the mode is `tracked`, since the binary then moves with the lock, or where the lock is absent, does not parse, carries a schema this build does not know, or names no semantic version.
>
> - **Why the line says that the two differ and not which is behind.** On an older branch the binary is the newer one. The remedy is the same in both directions: fetch the release the lock names.
> - **Why it names a variable and no command.** The install line differs by shell. The variable's name and value are the same in each, and the page the install line comes from holds the forms.
> - **Why the version and not the digest.** The digest needs the whole binary read and hashed in every run, which costs a small commit more than its gates do. The version costs the parse of one file.
> - **Why no refusal.** One upgrade would stop every other clone's commits until each had fetched the release.
> - **Honest limits.** Changed bytes under the right release are named by `doctor` and `prove` alone. The running binary is the one that speaks, so a clone holding a release from before this line stays silent until its binary is replaced, whatever its lock records. `commit-msg`, `--measure-commit` and every arm but the two above print nothing.

**Tests**, unit cases over the pure function, each asserting the whole line or its absence:

- the stamp older than the lock, and the stamp newer: one line shape, each naming the lock's version as the one to fetch;
- the two equal; an inexact stamp; an empty stamp; the mode `tracked`; a schema the build does not know; a `version` that is no semantic version: no line;
- no `digests` row for the target: the second ending, with no fetch named;
- `libc` recorded as `musl` with a sibling row and none for the running target: the first ending, the placed target having a row.

### (2) `--run` and the pre-commit hook print it {mechanical}

`runner::battery` prints it as its first act. `git_hook::hook_run` prints it for `Hook::PreCommit` once the staged set is known to be non-empty and before any knob is read, so a mistyped knob refusal follows it too. It does not sit in `run_over`, which `--measure-commit` samples repeatedly, and `commit-msg` does not print it, so a commit shows it once.

In gate-sdk/SPEC.md §git-hook, the paragraph opening *`pre-commit` runs the triggered subset* gains (**Not yet applied**):

> Over a non-empty set it first prints the line §run-gates owes a binary that is not the lock's release, once a commit, `commit-msg` printing none.

**Tests.**

- A gate-sdk shell test runs `--run --json --only <name>` and one commit through a placed hook in a scratch repository whose lock records `untracked` and a version no build carries. It reads from the run's SARIF log whether the stamp is exact: `tool.driver.semanticVersion` is present only then. Where it is, stderr holds the line once for the run and once for the commit. Where it is not, neither prints it. In both, stdout parses as the document alone and each status is the one the same run gives with the lock removed.
- The installer smoke's untracked arm asserts, in the clone that fetched, that a commit whose binary and lock agree prints no such line, wherever the payload's version equals the stamp.
- **At the build stage, once:** a binary built with `CHECKWRIGHT_BUILD_VERSION` set runs the shell test, so the printing side is exercised and not only its absence. The result is recorded in the journal.

### (3) The installer's text and the upgrade page {mechanical} {user-facing: the page follows delta 1}

In installer/SPEC.md §The binary mode, after the bullet *A fresh clone fetches by re-running `init` at the locked version*, a bullet joins (**Not yet applied**):

> - **A clone whose binary is not the lock's release is told so.** A pull or a branch switch moves the lock and leaves the ignored binary. `--run` and the pre-commit hook then print one line naming both versions and the fetch, and judge with the binary they have (gate-sdk/SPEC.md §run-gates, *A run says when its binary is not the lock's release*). The fetch is the fresh clone's, and it is right in both directions, since `init` compares its version with the lock's and never with the binary's.

In §The manifest, the *Read by* cell of `version` gains (**Not yet applied**):

> under `untracked`, `--run` and the pre-commit hook compare it with the running binary's release stamp

and the cell of `binary` gains (**Not yet applied**):

> it admits that comparison

In `docs/upgrade.md`, *a pull leaves the old one in place, and only `doctor` says so* becomes (**Not yet applied**):

> a pull leaves the old one in place. `doctor` says so. So does a `note:` on each check run and commit, unless the old binary is from a release that did not have the note yet.

The sentence after it, on running the install line again in each clone, stays.

## Producers and consumers

- **The line** — produced by the function in `installer::lock`; read by a person at a terminal, or an agent reading a run's stderr. No arm parses it. `impact` and `prove` read a battery's output for its summary, its reds and a gate's own block, and the line is none of these.
- **The release stamp and its exactness** — baked by the build, read today by the provenance block and the peer channel. This adds a reader and changes neither value.
- **`version`, `binary`, `digests` and `libc`** — written by `init` and `update`, read through `installer::lock`'s accessors and `install::placed_target`, as `doctor` and `prove` read them.
- **Seam.** The mechanism is the kit's. No knob joins: the line never blocks, and it stops when the clone fetches.
- **Narrowed corpus: none.** No check reads less than it did.

## Existing sections updated

The roster comes from `git grep -nE "overlay_notes|DIGEST MISMATCH|says so. Run the install line"` and a read of every `untracked` line in the two SPEC files and `docs/`, over the tracked tree at this amendment's parent commit.

- `gate-sdk/SPEC.md` — §run-gates (delta 1); §git-hook (delta 2).
- `installer/SPEC.md` — §The binary mode, §The manifest (delta 3).
- `docs/upgrade.md` — the paragraph on teammates (delta 3).
- `native/src/installer/lock.rs` — the function, its wrapper and the unit cases (delta 1).
- `native/src/runner.rs` — `battery` (delta 2).
- `native/src/emit/git_hook.rs` — `hook_run` (delta 2).
- `native/src/emit/installer_smoke/untracked.rs` — the fetched clone's commit (delta 2).
- `gate-sdk/gate-tests/` — the shell test, a new file or a case of the run document's (delta 2).

`docs/running-checks.md` §Setting up a clone and `docs/binary-only.md` stay true: they speak of a clone with no binary and of a container's own copy.

## Retired spellings

- None — no name leaves.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the line and its two callers.
- [ ] **Instruction surfaces: instruction only** — `docs/upgrade.md` says what an adopter sees and does; the grounds stay in gate-sdk/SPEC.md.
- [ ] **Merged with no information lost** — each replacement re-phrases the text it refines; the merged spec reads as one document alone.
- [ ] **Released changes declared** — `.workflow/release-declarations.md` names the line, that it changes no status and that it starts with the release after the one that ships it.
- [ ] **The printing side was run** — on a binary built with an exact stamp, with its output in the journal.
- [ ] **Amendment deleted** — this file removed on merge; none remain at the repository root (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `check-amendment-retired-spelling` is clean over the declaration above.
- [ ] **Gaps filed** — a gap found on the way is filed, a causal one closed in the session.

**Known limits.** No published pair of releases can show the line until the release after the one that ships it. A binary the consumer placed by hand from another release prints the line too, which is true of it, though the fetch places a copy at the mode's own path and not at theirs.
