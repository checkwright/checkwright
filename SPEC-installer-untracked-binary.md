# SPEC amendment: installer-untracked-binary

Pairs `installer-untracked-binary`. A tracked install commits the gate binary, so every upgrade adds about one binary's size to the history every clone carries. This amendment adds a consumer-selectable **binary mode**, `tracked`, the default and today's behaviour, or `untracked`. Under `untracked` the binary is placed in a self-ignoring directory, the lock records every published target's digest, and a fresh clone gets its binary by re-running `init` at the locked version, which fetches, verifies against the lock and commits nothing. The hook path needs no change, and the CI path takes a deletion alone: the runner already names the running binary to the members it runs, so the CI action's "committed copy" limit goes.

**What the tree does today**, each bullet with the probe that settled it:

- The placement op writes the binary into the gates directory and points `GATE_SDK_NATIVE_BIN` at it in `<gates-dir>/gate-sdk-config.knobs`. The binary is carried in `files`, claimed and removed by `uninstall`, and the lock's `artifact` holds the installing host's `target` and `digest` alone (installer/SPEC.md §Placement, *The install location has one owner*; §What runs behind the invoke; §The manifest, the `artifact` row).
- A re-run skips the copy when the recorded target, the recorded digest and the on-disk digest all agree with the payload artifact's, and copies otherwise (installer/SPEC.md §Placement, *The non-destructive re-run*).
- `GATE_SDK_TMP_DIR` ignores itself: whatever creates it writes a `.gitignore` holding `*` there, so no consumer file is edited to hide it (gate-sdk/SPEC.md §Layout and configuration).
- `--install-hooks` hard-links each served hook to the file `GATE_SDK_NATIVE_BIN` names, or copies it, into `gate-hooks` under the common git directory, and refuses at exit 3 when that file is absent (gate-sdk/SPEC.md §install-hooks).
- The CI action runs the bootstrap with `CHECKWRIGHT_VERSION` set to the lock's `version` and `--run`, so the battery runs on the published binary for the runner. Its honest limits say that a shell member reaching the binary through `GATE_SDK_NATIVE_BIN` runs the committed copy (installer/SPEC.md §The CI action).
- `GATE_SDK_NATIVE_BIN` is a scalar knob, so an exported value outranks every file layer (gate-sdk/SPEC.md §The knob file, *Where a static knob resolves from*).
- The tracked install measures 14.9 MB of binary on `linux x86_64` at v0.63.0 (docs/requirements.md, the install size; `grep -n '14.9' docs/requirements.md`).

## What changes

### (1) The binary mode {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — a gitignored binary fetched at the locked version and verified against the lock's digest — and the lead's policy-as-choice constraint, tracked by default}

**Not yet applied** — installer/SPEC.md §The gate binary gains a subsection after §Placement, *The binary mode*:

> `init --binary <mode>` takes `tracked`, the default, or `untracked`. The lock's new top-level `binary` key records the mode, absent for `tracked`, and a re-run passing no `--binary` re-applies it, as the selection is re-applied. A tree moves between modes with one `init --binary <mode>`.
>
> - **Under `untracked` the binary is placed at `<gates-dir>/.checkwright-bin/`**, under its own name with the host's executable suffix, and the placement writes `.gitignore` holding `*` in that directory when none is there, on `GATE_SDK_TMP_DIR`'s model. The seam's `GATE_SDK_NATIVE_BIN` line names that path. The binary is not in `files` and is never staged. The lock's `artifact` gains `digests`, an object mapping every target the payload carries to its artifact's SHA-256, written from the payload's own digest table at the install.
> - **A fresh clone fetches by re-running `init` at the locked version.** The command is `CHECKWRIGHT_VERSION=<the lock's version>` before the one-line install's `init`, or the PowerShell spelling. The bootstrap fetches and verifies the release as it does for any install. The placement then verifies the host's artifact against the lock's `digests` row for its target and refuses at exit 3, writing nothing, on a mismatch or a target with no row. The re-run's tracked files are unchanged, so it commits nothing and says nothing to change. A clone that has not fetched meets the doors' missing-binary refusal (gate-sdk/SPEC.md §lib/gate.sh), whose help names this command when the lock records `untracked`.
> - **Moving `tracked` to `untracked`** removes the binary from `files` and from the index (`git rm --cached`) in the install commit, and places the untracked copy. **Moving back** places and stages the tracked copy and removes the directory. Neither rewrites history: the size an earlier tracked install added stays in it.
> - **`uninstall`** removes `<gates-dir>/.checkwright-bin/` under `untracked`, since no row of `files` names it.
> - **Why a re-run and not a new verb.** The bootstrap already fetches and verifies a pinned release, and a re-run at an unchanged version already places the binary and changes nothing tracked. A fetch verb would be a second door to the same placement, owed in both bootstraps.
> - **Why every target's digest.** The lock is tracked and shared by every clone, and a clone on another host fetches another target. Recording only the installing host's digest would leave every other clone verifying against the release alone, which is the trust the adopter asked the lock to narrow.
> - **Honest limits:** the release host still serves the bytes, and the lock pins them to the digests the installing run read from the payload it verified. A clone on a host whose executable suffix differs from the installing host's resolves a seam path missing that suffix. It sets `GATE_SDK_NATIVE_BIN` in its local overlay, and the fetch prints that line where the suffixes differ.

The manifest table's `artifact` row and a new `binary` row re-phrase; `init.rs`, `lock.rs` and the placement op take the mode, the directory and the digest check.

### (2) The CI path {design-bearing} {user-facing: as delta 1 — the limit's deletion states what a CI run already does}

**Not yet applied** — installer/SPEC.md §The CI action's honest limit sentence about the committed copy is deleted. `--run` is a binary arm, and the runner already hands every member it does not implement the running binary through `GATE_SDK_NATIVE_BIN` (gate-sdk/SPEC.md §The gate-authoring surface; `native/src/runner.rs`, the member start), so a shell member reaches the verified binary in either mode and under `untracked` finds one at all. Neither bootstrap, `docs/install.sh` nor `docs/install.ps1` changes, and no parity step is added, a lead decision. Build verifies the hand-off with a case, a shell member under `--run` reading `GATE_SDK_NATIVE_BIN` equal to the running binary. If it does not hold, build stops and asks, and does not reinstate an export in the bootstraps on its own.

### (3) The hook path {mechanical} {user-facing: as delta 1 — the refusal help names the fetch the adopter's ask makes the way to a binary}

**Not yet applied** — gate-sdk/SPEC.md §install-hooks' exit-3 refusal on an absent binary names, under `untracked`, the fetch re-run in its help. The hooks themselves need no change: each is a link to or a copy of the file `GATE_SDK_NATIVE_BIN` names, wherever it sits, and `--refresh` re-places them after a fetch moves the file, as it does after an update. A hard link across the gates directory and the common git directory falls back to the copy where they are on different filesystems, as today.

### (4) The cases {design-bearing}

**Not yet applied** — `--installer-smoke` gains an untracked arm:

- `init --binary untracked` leaves the binary out of `git ls-files` and `git status --porcelain`, the battery green, and the lock's `digests` holding a row per payload target.
- A clone of that commit refuses at the battery door, naming the fetch. The fetch re-run places the binary with its digest equal to the lock's row and makes no commit.
- A lock row edited to another digest refuses the fetch at exit 3 with nothing placed.
- `--install-hooks` after the fetch places both hooks, and a commit runs them.
- `init --binary tracked` stages the binary again.

The install-smoke legs run it on every joined host, the Windows legs included. A unit test in the placement op holds the digest refusal, and a runner case holds that a shell member under `--run` is handed the running binary through `GATE_SDK_NATIVE_BIN` (delta 2).

## Producers and consumers

- **The `binary` lock key.** Producer: `init` (delta 1). Consumers: `init`'s re-run, `doctor`'s report, `uninstall`, and the doors' and `--install-hooks`' refusal help (deltas 1 and 3).
- **`artifact.digests`.** Producer: `init` under `untracked`, from the payload's digest table (delta 1). Consumer: the placement's verification (delta 1). `doctor`'s in-place re-verification reads the host's row.
- **The handed `GATE_SDK_NATIVE_BIN`.** Producer: the runner's member start, as today (delta 2). Consumers: every non-compiled member the run dispatches, through the knob's environment layer.
- **Point 2, roster-holding readers.** The readers of the binary's location and of the lock's `artifact`, and the surfaces measuring the tracked size (all deltas). Roster probe: `git grep -n -e 'field("artifact")' -e 'GATE_SDK_NATIVE_BIN' -- native/src/installer installer/bin docs/install.sh docs/install.ps1 installer/SPEC.md; git grep -n -e '14.9' -e 'committed copy' -- docs installer`.
- **Point 5, narrowing.** None by default: `tracked` is today's install. Under `untracked` a clone has no binary until it fetches, which the door names.
- **Point 6, every member.** The mode ranges over every reader of the placed binary: the battery doors, the hooks, the CI action, `doctor`, `diff` (which reads `files` and so never meets the untracked binary) and `uninstall`. Each is named above.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `installer/SPEC.md` §The gate binary — the binary-mode subsection (delta 1).
- `installer/SPEC.md` §The manifest — the `binary` and `artifact` rows (delta 1).
- `installer/SPEC.md` §The doctrine-only install — `--binary` joins the flags refused beside the mode, at exit 2, since the mode places no binary (the lead's ruling on `init-doctrine-only-mode`); `native/src/installer/init.rs`'s `BESIDE_MODE` gains it (delta 1).
- `installer/SPEC.md` §uninstall, §doctor — the directory's removal and the report (delta 1).
- `installer/SPEC.md` §The CI action — the deleted limit (delta 2). §What runs behind the invoke and §Parity between the two bootstraps — unchanged: no export is added. <!-- update-target-exempt: the runner already hands the binary, so the bootstraps are unchanged -->
- `installer/SPEC.md` §The consumer smoke — the untracked arm (delta 4).
- `installer/SPEC.md` §The install size — the tracked size names its mode (delta 1). The `<!-- install-binary:begin -->` block is release-measured, so its writer and contract are rostered with it: `docs/install-block-contracts.md` §The install-size block, RELEASING.md's measuring procedure and `native/src/gates/install_pin.rs` (delta 1).
- `installer/SPEC.md` §Placement's wire form ("every key has a reader") and its prose naming the single binary location and the residual-manifest key list, and `native/src/installer/user.rs`'s reads of `artifact` — the new keys (delta 1).
- `native/src/emit/hook_launcher.rs`'s "place or build the binary" refusal help and `gate-sdk/SPEC.md` §install-hooks' launcher paragraph — the refusal names the fetch re-run under `untracked`; in a linked worktree the gitignored binary is absent while the registry is tracked, so this help is the one such a commit meets (delta 3).
- `gate-sdk/SPEC.md` §install-hooks, §lib/gate.sh — the refusal help (deltas 1 and 3).
- `native/src/installer/init.rs`, `lock.rs`, `doctor.rs`, `uninstall.rs`, the placement op, `native/src/emit/installer_smoke/` — the mode, the digests, the check and the cases (deltas 1 and 4).
- `docs/install.sh`, `docs/install.ps1` — unchanged: they forward to the bootstraps, which are unchanged. <!-- update-target-exempt: no export is added -->
- `installer/README.md`, `docs/requirements.md` — the activation surface's flag and the measured size's mode (delta 1).
- `docs/installer/SPEC.md`, `docs/gate-sdk/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- `runs the committed copy` — the CI action's honest limit, deleted because the runner already hands the running binary (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal help names the fetch command, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's install-smoke legs run the untracked arm green on every joined host.
- [ ] **Entry moved** — `installer-untracked-binary` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
