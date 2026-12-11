# SPEC amendment: installer-libc-preference

Pairs `installer-libc-preference`. On a Linux host where the glibc artifact runs, an install places the glibc artifact, and the tree's tracked binary then fails on every host below that artifact's glibc floor. One adopter runs the tracked binary both on a coordinator with a current glibc and inside a pinned build image below the floor. Its data-free repro: `docker run --rm ubuntu:22.04 ./checkwright-gates --help` exits 1 on a missing GLIBC symbol version, while the musl artifact runs. A copy baked into the image drifts from the tree's version. This amendment adds an opt-in preference, `init --libc musl` and `update --libc musl`, recorded in the manifest so a re-run keeps it. Under it, placement takes the static musl artifact first wherever the payload carries one for the running artifact's architecture.

**Direction (the entry's envelope, a lead decision under the adopter-ask delegation, not a ruling):** narrow §Platform resolution's refusal rather than reverse it. Musl as every host's default stays refused, and an opt-in `--libc musl`, recorded in the manifest so `update` keeps it, is admitted. The preference only reorders which candidate is taken first. Neither bootstrap reads a libc name or version off the host, and the "the loader answers" grounds stand. The dispatch adds: cover both bootstraps, update persistence and the selection grammar.

**Behind the invoke, a top-level key (2026-12-11, spec, lead decision on spec's escalation, not a ruling):** the preference is placement's, behind the invoke, with both bootstraps unchanged and the flag reaching the artifact through their verbatim forwarding. It is recorded as a top-level `libc` key beside `binary`, never inside `selection`. The case the adopter needs is stated in delta 1 and held by delta 2's smoke: `update` with no `--libc` keeps a recorded `musl`, and no later run passing selection flags drops the key.

**What the tree does today**, each bullet with the probe that settles it:

- No `--libc` flag exists in the installer or the crate. Probe: `git grep -n -e "--libc" -- installer native/src ':!*/SPEC-*.md'` returns nothing.
- §Platform resolution refuses musl as every host's artifact with glibc on request, on the grounds that the selector is one nobody would set. Probe: `git grep -n "a selector nobody would set\|an adopter-facing selector nobody would set" -- installer/SPEC.md`.
- Each bootstrap's candidates on a Linux host are the glibc triple, then its static musl fallback, taken only when the verified glibc artifact does not run. Probe: `git grep -n "fallback_of_target\|Get-FallbackTarget" -- installer/bin`.
- `init` places the payload artifact the bootstrap ran: the package's target is the running artifact's directory name. Probe: `git grep -n "fn resolve_package" -- native/src/installer/mod.rs`.
- Both bootstraps forward every argument after the verb verbatim to the artifact, so a new `init` flag needs no bootstrap change to arrive. Probe: `git grep -n "forwarded verbatim" -- installer/bin`.
- The `binary` key is the precedent for an install-wide choice: a top-level manifest key, absent at its default, re-applied by a re-run passing no flag. Probe: `git grep -n "The manifest's top-level \`binary\` key" -- installer/SPEC.md`.
- Under `untracked`, three readers take "the host's target" as the running binary's compiled triple: `doctor`'s re-verification, `prove`'s carried binary, and `init`'s fetch check. Probe: `git grep -n "CHECKWRIGHT_TARGET\|verify_locked(&locked_digests" -- native/src/installer`.
- The baseline Linux leg runs both x86_64 Linux artifacts in an `alpine:3.22` and a `debian:12-slim` container, asserting that the musl artifact runs in both and that the glibc artifact does not run in the second. Probe: `git grep -n "also runs both Linux artifacts on foreign hosts" -- installer/SPEC.md`.

## What changes

### (1) The preference and its placement {design-bearing} {user-facing: the entry's deliverable, a new `init` and `update` flag, off until passed}

**Not yet applied.** installer/SPEC.md gains a subsection, `### The libc preference`, after §The binary mode:

> **`init --libc <pref>` takes `auto`, the default, or `musl`**, and any other value refuses at exit 2. Under `auto`, placement takes the artifact the bootstrap ran, as it always has. Under `musl`, placement's candidates are the running artifact's libc sibling, then the running artifact. The sibling is the rostered triple differing from the running one only in its last component, `musl` in place of `gnu`. The manifest's top-level `libc` key records `musl` and is absent for `auto`. A re-run passing no `--libc` re-applies the recorded preference, and `--libc auto` clears it. So `update` with no `--libc` keeps a recorded `musl`, and a run passing selection flags, `--no-selection` or `--replace-selection` leaves the `libc` key as it found it: only `--libc` writes it. `update` takes the flag as `init` does, `--personal` beside it is accepted, and `--doctrine-only` or `--doctrine-reference` beside it refuses (§The doctrine installs). The `--user` form takes no other flag, so it refuses `--libc` already.
>
> **The sibling is taken as the bootstrap takes a candidate.** Its pair is resolved in the payload, and its digest is verified in-process against its sidecar before it runs. It is then probed with `<artifact> --help`, its output discarded. A sibling the roster lacks, or one verified that does not run, passes to the running artifact, as an unrostered or failing candidate passes to its fallback in §Selection. A broken pair or a digest mismatch refuses at exit 3, since serving the running artifact would hide a publisher defect behind a working install. A host whose running triple has no `gnu` component, macOS or Windows, has no sibling, so the preference is recorded and changes nothing there. That keeps one recorded preference true for every host a shared tree is installed from.
>
> - **Why behind the invoke and not in the bootstraps.** A re-run passing no flag must find the recorded preference in `checkwright.lock`, which the crate's own parser alone reads (§Implementation), and a bootstrap reading it would need a JSON reader written twice, in POSIX sh and in PowerShell. A reorder in the bootstraps would hold the flag on its first run and drop it on every `update` after. Behind the invoke the crate's own parser reads the key, the flag reaches the artifact through step 5's verbatim forwarding in both bootstraps alike, and the two halves stay identical by construction. The bootstraps still select, verify and run the artifact that starts the install, and the preference chooses only among what the install places.
> - **Why a top-level key and not the `selection` object.** The selection adjusts the kit and gate set, and a run passing any selection flag states the whole of it, under a drop refusal and `--replace-selection`. The libc preference is no part of that set. Inside the object it would be dropped by any run stating a new selection without it, and refused by the drop check as a removed entry. As a sibling of `binary`, it is re-applied, replaced and cleared on that key's contract.
> - **Why only a reorder.** The preference never removes the running artifact from the candidates. A tree whose preference cannot be honored on a host still installs the artifact that host runs, and the loader still answers whether an artifact runs.

§Platform resolution's closing sentence is re-phrased to narrow the refusal:

> Making musl every host's default artifact, with glibc on explicit request, is refused too: most installs run where the glibc artifact runs, and such a default would publish a glibc build no install takes. The opposite opt-in is admitted, because a tree whose tracked binary runs on hosts below the glibc floor needs the static artifact placed whatever host installed it (§The libc preference).

§The gate binary's opening paragraph is re-phrased so selection keeps the bootstrap's role and placement gains the preference:

> Selecting and verifying the artifact that runs the install is the **bootstrap's** job, because the binary cannot select itself. Placing an artifact in the consumer's tree is `init`'s, behind the invoke, and under a libc preference that artifact may be the running one's verified sibling (§The libc preference).

§The binary mode's `untracked` bullets and §The manifest's `artifact` row are re-phrased: wherever "the host's target" names the `digests` row a placed binary is verified against, it becomes the placed target. The placed target is the running target's libc sibling when the manifest records `musl` and `digests` holds a row for the sibling, and the running target otherwise. `doctor`, `prove` and `init`'s fetch check resolve it through one function in `native/src/install.rs`, beside `verify_locked`.

- **Honest limit, stated in the subsection:** under `untracked`, a sibling rostered in `digests` that did not run at placement leaves the running artifact placed, and `doctor` and `prove` then verify it against the sibling's row and refuse. A static musl artifact that does not run on a Linux kernel at its floor is the only way to reach this, and the refusal names the re-run with `--libc auto`.

§The manifest's field table gains the `libc` row:

> | `libc` | `musl` for that preference, or absent for `auto` (§The libc preference) | a re-run of `init` re-applies it when no `--libc` is passed; placement orders its candidates by it; `doctor` reports it beside the binary mode, and `doctor` and `prove` resolve the placed target through it under `untracked` |

The residual manifest's list of dropped keys gains `libc`.

`native/src/installer/mod.rs`'s `FLAGS` table gains `("--libc", &["init", "update"])`. `init`'s parser, its USAGE text, `update`'s USAGE text and the doctrine-install refusal list gain the flag. `native/src/install.rs` gains the sibling derivation and the placed-target resolution. `installer/README.md`'s flag table gains the row, and its binary-mode paragraph gains one sentence naming `--libc musl`.

### (2) The smoke and the foreign-host oracle {mechanical}

**Not yet applied.** §The consumer smoke's artifact arm gains a libc case, run where the hand-off carries both Linux artifacts of one architecture, as the baseline Linux leg's does. An install with `--libc musl` places the musl artifact, its `artifact` key naming the musl triple and its manifest recording `libc`. The musl triple is the one the bootstrap's own fallback map names for the host (`fallback_of`), so the crate's derived sibling is held to that map. A re-run with no flag keeps both, and so do an `update` with no flag and a re-run passing `--with-kit` and `--replace-selection`, and `--libc auto` places the glibc artifact and drops the key. A value outside the two refuses at exit 2, and `--libc` beside `--doctrine-only` refuses at exit 2. Under `untracked` the same install verifies the placed binary against the musl row.

The baseline Linux leg gains one assertion beside its foreign-host step. After a `--libc musl` install on the runner, a glibc host where the glibc artifact runs, the tree's placed binary runs `--list` inside the `debian:12-slim` container and exits 0 with a non-empty listing. That container sits below the glibc floor, so the assertion witnesses the adopter's case end to end. The foreign-host step runs before the install smoke packs the tarball, so the install is made after it, in the hosted one-liner step, whose `pipe init …` form forwards its arguments verbatim and installs from the packed tarball, and the container run follows that install. The assertion names the triples through `host-target.sh` as the foreign-host step already does.

The Windows PowerShell install-smoke leg gains a `--libc musl` install that places the msvc artifact and records the preference, the no-sibling case through the second bootstrap. No CI leg runs the PowerShell bootstrap on Linux, so its Linux path is covered by step 5's verbatim forwarding, which the leg's existing flags already exercise.

### (3) The release declaration {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains a *Behavior changes* bullet for the preference and a flag bullet for `--libc` on `init` and `update`, each naming the probe: `uname -s` reports Linux and the tree's binary is run on a host below the glibc floor.

## Producers and consumers

- **`--libc <pref>`** (new flag on `init` and `update`). Producer: the adopter's command line, through either bootstrap's verbatim forwarding. Consumers: `init`'s parser and the placement's candidate order.
- **The `libc` manifest key** (new optional top-level key, additive within `checkwright-lock v1`). Producer: `init`. Consumers: a re-run of `init` or `update` re-applying it, the placement, `doctor`'s report and its `untracked` re-verification, `prove`'s carried binary, and the residual manifest's key drop.
- **The placed target** (new derivation). Producer: the function in `native/src/install.rs`. Consumers: `doctor`, `prove` and `init`'s fetch check under `untracked`; under `tracked` the `artifact` key already names the placed target.
- **Point 4 (field readers).** Every reader of "the host's target" under `untracked` is rostered above, from the probe `git grep -n "CHECKWRIGHT_TARGET" -- native/src/installer`. The `impact` verb's own reading of the running triple picks which artifact of the package it previews runs the preview, not a placed binary, so it is unchanged.
- **Point 5 (narrowing).** No existing install changes: the default is `auto`, and a manifest without the key reads as `auto`. A release built before the key ignores it and places the running artifact, the honest limit of any additive key.
- **Point 6 (both halves).** The bootstraps are unchanged, so the bash and PowerShell halves cannot diverge on the flag. `check-install-platforms` reads the same triple maps as before.

## Existing sections updated

The roster is `git grep -ln "The manifest's top-level \`binary\` key\|an adopter-facing selector nobody would set\|\"--binary\"\|| \`--binary\` |" -- ':!docs' ':!*/SPEC-*.md' ':!TASK-QUEUE.md' ':!.workflow'`, with the generated mirrors below it. `native/src/emit/foreign_run.rs` matches git's own `--binary` diff flag, and `scripts/gate-tests/check-front-door-verbs/good/head/installer/README.md` is a fixture input carrying its own table, so neither changes.

- `installer/SPEC.md`: §The libc preference, and the re-phrased §Platform resolution, §The gate binary, §The binary mode and §The manifest (delta 1); §The consumer smoke's artifact arm and foreign-host step (delta 2).
- `.workflow/surface-ceiling.txt`: the surface ratchet's row for `installer/SPEC.md`, moved in the commit that grows it (delta 1).
- `installer/README.md`: the flag table row and the binary-mode paragraph's sentence (delta 1).
- `native/src/installer/mod.rs`, `native/src/installer/init.rs`, `native/src/installer/update.rs`, `native/src/installer/doctor.rs`, `native/src/installer/prove.rs` and `native/src/install.rs`: the flag, the key, the placement order and the placed-target resolution (delta 1).
- `native/src/emit/installer_smoke/artifact.rs`, `native/src/emit/installer_smoke/untracked.rs` and `native/src/emit/installer_smoke/roster.rs`: the libc case, its `untracked` verification and its roster line (delta 2).
- `.github/workflows/platform-legs.yml`: the foreign-host assertion and the PowerShell leg's install (delta 2).
- `docs/installer/SPEC.md` and `docs/installer/README.md`: the generated mirrors, regenerated by `--emit docs-mirror --write` (all deltas).
- `.workflow/release-declarations.md`: the behavior and flag bullets (delta 3).

## Retired spellings

- None — §Platform resolution's refusal is narrowed by re-phrasing, and no name or flag is removed.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the flag, the key and the placed target.
- [ ] **Instruction surfaces: instruction only**: no template, agent definition or shim is touched.
- [ ] **Merged with no information lost**: the preference, its grounds and its honest limit are stated once, in §The libc preference, and the narrowed refusal points to it.
- [ ] **Amendment deleted**: this file is removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated**: none are declared, and `check-amendment-retired-spelling` stays clean.
- [ ] **Entry moved**: `installer-libc-preference` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is remote: the baseline Linux leg's foreign-host assertion and the Windows PowerShell leg, read on the mid-iteration push this entry shares with `macos-intel-advisory-timeout`, with the local installer smoke and the battery before it.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
