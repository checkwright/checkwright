# SPEC amendment: foreign-shells-trail-ci

`--with-foreign-shells` provisions PowerShell 7.4.2 and no analyzer, while CI runs 7.6.10. A fault in the PowerShell twin therefore first shows on a push. After this change the arm provisions the release and the analyzer CI uses, and CI takes both from the arm, so one pin serves the two.

**The seam.** The fetch and the knobs are kit mechanism. The CI workflow and the scratch keep-list line are this repo's configuration.

## What changes

### (1) PowerShell and its analyzer come from release archives

**Not yet applied.** `pwsh` is unpacked from the upstream release archive, and PSScriptAnalyzer from its release package beside it. {design-bearing} {user-facing: the queue entry's Deliverable for the release and the analyzer, and the lead's decision that release archives replace the image knob}

- `GATE_SDK_FOREIGN_PWSH_ARCHIVE`, default `https://github.com/PowerShell/PowerShell/releases/download/v7.6.10/powershell-7.6.10-linux-x64.tar.gz@sha256:e261cabc91c78a9afe8d1e5f24731ab0d38204735ab2ec94b0af55102652e10d`. Empty provisions no `pwsh` and no analyzer.
- `GATE_SDK_FOREIGN_ANALYZER_ARCHIVE`, default `https://github.com/PowerShell/PSScriptAnalyzer/releases/download/1.25.0/PSScriptAnalyzer.1.25.0.nupkg@sha256:14e634c828eb98efb9f40b2918ba90f139ed5eccdf663a2a747736d996995d60`. Empty provisions no analyzer.
- `GATE_SDK_FOREIGN_PWSH_IMAGE` joins the knob table's `retired` pairs, so a file or an environment that sets it is refused with the new name.

The steps:

1. A value that is no `<url>@sha256:<64 hex digits>` is exit 2. So is a PowerShell archive whose name does not end `-<arch>.tar.gz` for the host's architecture, `x64` or `arm64`. Both refuse before any download, naming the knob and the form to set: `<release url>/powershell-<version>-linux-arm64.tar.gz@sha256:<digest>`. The build's own target picks the one word, so no table is kept.
2. `curl` fetches each archive, and the crate's own sha256 checks it before anything unpacks. A mismatch refuses. `tar` unpacks PowerShell. The new `pwsh` unpacks the analyzer with `Expand-Archive`, less `compatibility_profiles`, which serves only opt-in rules and is 279 of its 286 MB. The downloads are then deleted.
3. The command runs with `PSModulePath` naming the copy's modules first, then the user's and the shared directory. *PowerShell puts those two ahead of any path that leaves them out, so a module the host already carries would win.*
4. The probe imports the analyzer and compares its directory with the copy's.
5. The copies stand in `<GATE_SDK_TMP_DIR>/foreign-shells/` itself, with no directory per pin. The marker holds the three knob values and the number of files copied. A run reuses the copy only where all of them match. Otherwise it deletes the whole directory and builds again, so one copy is on disk at a time. *A sweep by age takes the unpacked files, whose times are the release's, and leaves the fresh marker, which is why it counts them.*

`docker` serves `dash` alone. It is asked for only where `GATE_SDK_FOREIGN_DASH_IMAGE` is set, so the skip on a missing `docker` goes with that knob. A failed fetch, digest, unpack or probe is exit 3 and names the archive, never the skip.

*Grounds:* the container registry's newest family is 7.5, so no image matches CI. The unpacked copy is 179 MB, and both downloads are 88 MB.

**Who notices when a pin ages.** The Windows legs do, for PowerShell. On each push the x64 leg runs the comparison under the runner image's own `pwsh`, which its owner updates and which is already one patch release ahead of this pin. A comparison that fails there and passes on the pinned copy says a newer release behaves differently, and the pin moves with the fix. A release that changes nothing gives no signal. For the analyzer nobody does: no Windows leg runs it, so its pin moves with PowerShell's. No gate is added for either.

**Honest limits.** An arm64 Linux host sets the archive knob itself. The image default had no arm64 variant either, read from its manifest, so no such host loses a working default. The arm64 archive has not been started. Two runs at once with different values would delete each other's copy, so they need different scratch directories. The comparison is not run a second time on an older release, since the Windows leg runs Windows PowerShell 5.1 itself.

### (2) CI runs under the same copies

**Not yet applied.** In the `gates` job, both battery steps, the designated-project one included, and the parity step run through `--with-foreign-shells`, with `GATE_SDK_FOREIGN_DASH_IMAGE` empty in each step's environment. Both battery steps arm `check-psscriptanalyzer`, so one left outside the arm would lint under whatever analyzer the runner image carries. {mechanical}

- The job's own analyzer install step goes, with `PSSCRIPTANALYZER_VERSION` and `PSSCRIPTANALYZER_SHA256`. The knob table owns both pins, and a bump is one edit there and in the SPEC, which `check-knob-default-coupling` holds equal.
- With no `docker` asked for, a Linux runner has no path to the skip, so the step cannot pass having run nothing.

### (3) This repo keeps the copies across iterations

**Not yet applied.** `foreign-shells` joins `LIFECYCLE_KIT_BOUNDARY_PRESERVE`, so the scope boundary spares the 179 MB. The age sweep is off here. {mechanical}

### (4) The tests

**Not yet applied.** {mechanical}

- Unit tests in `foreign_shells.rs`: the value grammar; a file whose digest differs refused before any unpack; an archive named for another architecture refused before any download; a changed value, or a marker whose count differs, rebuilding over the old copy; `docker` asked for only where `dash` is wanted; the module path's order.
- The parity run and the armed `check-psscriptanalyzer` under the arm, run by the build session before it commits. A prototype copy passed both: 67 cases in 42 s, and the analyzer in 3 s, which also reported a planted fault.
- The `gates` job on the push that carries this unit. Until then CI's half is not run.

## Producers and consumers

- **Producer:** `provision`, from the two archive knobs and the image knob, all defaulting non-empty.
- **Consumers:** the wrapped command, through `PATH` and `PSModulePath`. `--run-front-end-parity` starts `pwsh`, and `check-psscriptanalyzer` imports the analyzer where `GATE_SDK_POWERSHELL` arms it.
- **The marker's values and count** are read at the reuse check.
- **CI** is the second caller of the arm, enabled by the two steps of delta 2.

## Existing sections updated

The roster comes from `git grep -n -e with-foreign-shells -e FOREIGN_PWSH_IMAGE -e PSSCRIPTANALYZER_` over the tracked tree, less the exclusion knob.

- `gate-sdk/SPEC.md` — §with-foreign-shells: provisioning, reuse, the skip, the exits, the knobs, the limits and the spawns (delta 1).
- `gate-sdk/SPEC.md` — §check-psscriptanalyzer: the pin's owner is the knob table, no longer the workflow (deltas 1 and 2).
- `gate-sdk/SPEC.md` — §The program roster: `docker` serves `dash`, and the arm spawns `curl` and `tar` (delta 1).
- `gate-sdk/SPEC.md` — §The non-gate arm: the network spawners name `curl` beside `docker`, and the arm's spawn list gains `curl` and `tar` (delta 1).
- `gate-sdk/SPEC.md` — §run-gates: a contributor needs no Docker for the `pwsh` half (deltas 1 and 2).
- `native/src/emit/foreign_shells.rs` — the arm and its tests (deltas 1 and 4).
- `native/src/knobs/gate_sdk.rs` — the two rows and the retired name (delta 1).
- `.github/workflows/gates.yml` — the pins, the install step and three steps (delta 2).
- `scripts/lifecycle-config.knobs` — the keep-list entry (delta 3).
- `.workflow/release-declarations.md` — a knob entry for the replaced name, the new one and the analyzer. It says that the default is x64, that an arm64 Linux host must set the archive knob, and to what form, and that the arm now needs `curl` and `tar`, and `docker` for `dash` alone (delta 1).
- `docs/posts/2026-09-26-checkwright-v0-26-0.md` — history, left as published (delta 1). <!-- update-target-exempt: a published release note keeps the names of its release -->

## Retired spellings

- `GATE_SDK_FOREIGN_PWSH_IMAGE` — replaced by `GATE_SDK_FOREIGN_PWSH_ARCHIVE` (delta 1).
- `PSSCRIPTANALYZER_SHA256` — the digest is part of the analyzer knob's value (delta 2).
- `PSSCRIPTANALYZER_VERSION` — the version is part of the analyzer knob's value (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
