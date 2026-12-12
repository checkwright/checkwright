# SPEC amendment: macos-intel-floor

Pairs `macos-intel-floor`. Homebrew no longer pours bottles for x86_64 macOS, so every macOS bootstrap step on the `macos-15-intel` runner is a source build. That covers `scripts/ci-macos-floor.sh`'s `brew install bash coreutils gawk` on the producer and publish build legs, and the `brew install bash` remedy the Intel install smoke performs. The build legs red on it, and `pack` needs every build, so no tag publishes. This amendment removes the floor from the build path: the build body and the library functions it reaches hold to a stock macOS image, so a darwin build leg runs with no bootstrap. The Intel smoke stops performing the remedy, and `x86_64-apple-darwin` stays joined.

Its home is the repo root because it spans gate-sdk (the build body, the library, §Consumer payload), installer (the consumer smoke), the workflows, this repo's consumer config and the docs pages.

**Lead decisions and relayed directions:**

- **The platform stays joined (kept).** Deltas 1 and 2 take the source build off the publish path, and that build was the deferral's cause. So `x86_64-apple-darwin` stays `joined` and binds at `publish`, the status quo. The operator's platform answer is still outstanding. A *non-blocking* answer becomes its own later unit, flipping the row to `held: <precondition>` and removing the roster line in one commit. A *dropped* answer does too, removing the row, the roster and runner lines, both host detectors' arms and the Intel smoke together. Neither route makes `pack` tolerate a missing build. That would be a third join state, which §Consumer payload's refusal and the two-state join both rule out.
- **"Mac builds are non-blocking" (relayed direction)** governs push-time CI and the lead's watch, where `native/runners.list` already classes both darwin triples `advisory`. It never unships a darwin triple from `publish`.
- **The Intel smoke drops the remedy (delta 4).** The arm64 smoke keeps it, and docs/install.md is unchanged.
- **Delta 1 is distinct from the closed portability-floor rejection.** One scoping sentence says so, and the frozen figures are untouched.

**What the tree does today**, each bullet with the probe that settles it:

- The Intel producer leg reds in the floor step alone. Run 48911470493: `native-artifacts (x86_64-apple-darwin)` failed after about 27 minutes in the floor step. The log reads `Homebrew no longer builds bottles for this configuration`, readline and libunistring upgrade from source, bash builds from source in about two minutes, and the red is gawk's `make check` failing `_timeout`. `crate-tests-unix (x86_64-apple-darwin)` passed the same floor in about 19 minutes. Every install-smoke leg was skipped behind the failed producer. Probe: `gh run view 48911470493` and its failed log, filed in the survey record.
- The `macos-15` Intel image carries bash 3.2.57 only: no GNU coreutils, gawk, sed or grep, and no MacPorts, Nix or conda. The arm64 image carries bash 3.2.57 too, and its readme names no Rosetta 2. Probe: the two runner-images readmes for those labels.
- The build path's one bash-4 construct is the `local -n` in `_gate_prebinary_file_value` (`gate-sdk/lib/gate.sh`), which every pre-binary knob read reaches. Under a `bash:3.2` container, `gate_native_crate`, `gate_native_bin`, `gate_exe_suffix`, `gate_native_rustflags`, `gate_msg_pattern_files`, `gate_native_targets` and `gate_native_runner` each print `local: -n: invalid option` and fall back to their defaults. Under `bash:5.2` each resolves from the knob files. All three files parse under 3.2 (`bash -n`). The library's other bash-4 construct is the two `mapfile` calls in `gate_native_source_stamp`, which the build path does not reach. Probe: `.tmp/spec/probe32.sh` sourced in `bash:3.2` and `bash:5.2` containers. A grep for `local -n|declare -n|mapfile|readarray|declare -A` over the build scripts, the library, `run-gates.sh`, `installer/bin` and `docs/install.sh` finds only those three sites, a comment aside.
- `scripts/ci-build-artifact.sh` already resolves its hasher for stock macOS (`shasum` where `sha256sum` is absent), and its floor reads use POSIX `awk` and `otool`. Probe: the script, lines 44 to 141.
- The floor step's three callers are `publish.yml`'s build leg and `platform-legs.yml`'s `native-artifacts` and `crate-tests-unix`, each gated `runner.os == 'macOS'`. The first two cite §Consumer payload's shared bootstrap. Probe: `grep -rn ci-macos-floor .github`.
- `check-portability-floor` already reads `gate-sdk/lib/gate.sh` and `run-gates.sh` (this repo's `GATE_SDK_PORTABILITY_PATHS`), and its roster names GNU-userland constructs and no bash-version construct. Probe: `scripts/gate-sdk-config.knobs`, `scripts/portability-patterns.list`.
- A platform's join state already decides its legs' posture. A `held: <precondition>` row is built and smoked by the producer run under `continue-on-error`, and is absent from the roster, so `publish` never builds it. `check-install-platforms` holds row, roster and both host detectors in lockstep. Probe: docs/install-parity-contracts.md's platform-block paragraph; `platform-legs.yml`'s roster step.
- `native/runners.list` classes both darwin triples `advisory`, so their push-run legs bind nothing. `publish`'s `pack: needs: build` still binds every rostered triple. Probe: `native/runners.list` lines 80 and 81; `publish.yml` lines 52 to 143.

**Inferred, not run** (no macOS host here; the push's advisory run is the oracle): the build body completing on a stock macOS image once the nameref is gone. That rests on BSD `grep` reading `-f -` and the message-pattern ERE in `bin/build-native.sh`'s scan, and on BSD `awk` running `ci-build-artifact.sh`'s floor programs. The smoke's own stock-bash behaviour is run, not inferred: the full `--installer-smoke` ran green on a Linux host with a `bash` shim first on `PATH` that answers `--version` with 3.2.57 and runs the real bash otherwise. Doctor never probed bash in any of the five profiles, since none selects a kit that owes it (the bash-less arm lists all five), so the Intel leg's `doctor` step does not red on the stock shell. The probe measured the smoke's `doctor` reading and not a macOS host, so the runner's own userland stays inferred.

## What changes

### (1) The build body holds to a stock macOS image {design-bearing}

**Not yet applied.** In gate-sdk/SPEC.md §Consumer payload, the *Widening is cheap on the publish path* paragraph is re-phrased from its third sentence:

> A roster-derived matrix widens the *set of hosts* the build body runs on, and the body runs unchanged only on a host whose image meets its floor. **The build body's floor is a stock macOS image**: bash 3.2 and a BSD userland, the oldest shell and the narrowest userland any rostered build host ships. The body and every library function it reaches hold to it, so a darwin leg needs no bootstrap, and no package manager's support for the build host's architecture is on the release path. A platform whose image misses even that floor costs a bootstrap step on the publish path, reachable **only from a tag**. So the release leg and the release-shaped producer the join bound asks for **share one build body and one bootstrap**. With two copies, the one nothing exercises until a tag is the one that drifts. On a Windows leg the bootstrap starts before the checkout. …(unchanged to the paragraph's end)

gate-sdk/SPEC.md §lib/gate.sh states no bash floor for the library today (the floor is stated in installer/SPEC.md §The `bash` floor), so it gains one bullet: *the pre-binary knob reader and the functions the build body calls (`gate_native_crate`, `gate_native_bin`, `gate_exe_suffix`, `gate_native_rustflags`, `gate_msg_pattern_files`) hold to bash 3.2, per §Consumer payload's build-body floor.* `_gate_prebinary_file_value` writes its out-variable with `printf -v`, which bash 3.1 carries, in place of the nameref. The out-variable contract and every caller are unchanged.

**The declared 4.3 floor is held, and its ground goes.** Removing the nameref removes the one construct that forced 4.3, and the highest construct the shipped shell then runs is bash 4.0. installer/SPEC.md §The `bash` floor and context-kit/SPEC.md §bin/env-probe's `bash:4.3::derived` element both name the nameref as the floor's ground. Each is re-phrased as one honest-limit change: *the 4.3 floor is held pending re-derivation, since no construct still forces it; the roster element and the declared value are unchanged*. The `4.0` candidate lowers a user-facing floor and is outside this amendment, so it is filed as a costed gap at this amendment's commit, covering installer/SPEC.md, context-kit/SPEC.md, `native/src/toolfloor.rs`, docs/requirements.md, docs/llms-full.txt and the generated mirrors.

gate-sdk/SPEC.md's *A bash portability floor was costed and rejected* paragraph gains one sentence after its rejection grounds. The figures stay frozen.

> The rejection is of a floor for **the battery**, bought for an adopter's stock-macOS install. Holding the build body to a stock image is §Consumer payload's narrower purchase, a CI host's bootstrap, and it reaches what it is bought for.

**Enforcement, in the same unit.** `scripts/portability-patterns.list` gains a bash-version group, `local -n`, `declare -n`, `mapfile`, `readarray` and `declare -A`, each spelled so a backticked mention in a comment does not match. `GATE_SDK_PORTABILITY_PATHS` gains `gate-sdk/bin/build-native.sh` and `scripts/ci-build-artifact.sh`. That knob's value is this repo's consumer config, and these two files are what a stock build host executes. The two `mapfile` sites in `gate_native_source_stamp` become `while read` loops, so the library holds whole and carries no valve. So the next bash-4 construct on the build path reds at the commit that adds it, ahead of the advisory run.

### (2) The build legs drop the bootstrap {mechanical}

**Not yet applied.** The macOS floor step is deleted from `publish.yml`'s `build` job and from `platform-legs.yml`'s `native-artifacts` job, for both darwin triples, which share the one body and the one bootstrap. `scripts/ci-macos-floor.sh` keeps one caller, `crate-tests-unix`, whose crate tests spawn bash 4.3. Its step comment re-cites gate-sdk/SPEC.md §check-crate-arms, and the script's header names that one reader. docs/install-block-contracts.md's closing sentences re-phrase *It is the `native-artifacts` build legs' runner floor, and it answers to what that job executes* to *It is the `crate-tests-unix` legs' runner floor, and it answers to what those tests execute*. The Windows bootstrap step is unchanged. Three prose surfaces state the floor as the build legs' bootstrap and re-phrase with it: the header comment in `native/targets.list` (*the platform floor and the resolved hasher … a further line on a platform class those two already bootstrap costs nothing*) keeps the hasher as the build body's one carried item and drops the floor script from it, installer/SPEC.md's *Every leg checks out full history* paragraph drops its *since a runner in it builds the macOS floor from source* ground from the producer's timeout, and §Consumer payload's *one bootstrap* clause (delta 1's paragraph above) keeps meaning the Windows one.

### (3) The crate-test leg's floor stays, and its narrowing is filed {mechanical}

**Not yet applied.** `crate-tests-unix` on the Intel runner keeps the source-built floor. It is outside the entry's legs, green on the surveyed run, and advisory-class. Whether its tests owe GNU coreutils and gawk, or bash alone, is unmeasured. The narrowing is filed as a costed gap at this amendment's commit, not done here.

### (4) The Intel smoke drops the remedy {design-bearing} {user-facing: lead ruling, the Intel smoke stops asserting the macOS remedy; the arm64 smoke keeps it and docs/install.md is unchanged}

**Not yet applied.** `install-smoke-sh-macos-intel` stops performing the macos-remedy block and its fresh-login assertion that Homebrew's bash resolves. It runs `--installer-smoke` on the runner's stock bash 3.2. `install-smoke-sh-macos` keeps both, where Homebrew pours a bottle. The block is one text on both architectures, so the arm64 leg's verbatim run still holds the page. Homebrew's support for an Intel Mac is upstream's tier, which no page here changes. The leg's hook-start probe reads `EPOCHREALTIME`, which bash 3.2 lacks, and it reports *unmeasured* there. Probe steps report and never fail (installer/SPEC.md §The consumer smoke), so the probe stays and its Intel reading is the stated fallback.

installer/SPEC.md's two other remedy sentences re-phrase with it: the leg-ordering sentence *A macOS leg probes after the page's remedy block has run* names the arm64 leg alone, and the remedy-step sentence *A macOS leg runs docs/install.md's `macos-remedy` block … The macOS step then asserts …* names the arm64 leg alone, with the Intel leg's stock-shell run stated beside it.

installer/SPEC.md's *The macOS remedy* bullet re-phrases its last sentence to:

> The arm64 macOS install-smoke leg runs the block verbatim, then opens a fresh login shell and sources the line it appended, so both the ordering and its persistence are measured. The Intel leg runs neither: Homebrew pours no bottle on that architecture, so its install would be a source build. The block is one text on both architectures, so one leg's run holds it.

docs/install-block-contracts.md's macos-remedy reader clause re-phrases *its readers are `install-smoke-sh-macos` and `install-smoke-sh-macos-intel`, and each runs* to *its reader is `install-smoke-sh-macos`, which runs*. The Intel leg is out for the reason installer/SPEC.md's bullet gives.

## Producers and consumers

- **The build-body floor (delta 1).** Producer: the library and the two build scripts. Consumers: every darwin build leg, `publish`'s and the producer's, and `check-portability-floor` over the widened corpus. `run-gates.sh`, `installer/bin` and `docs/install.sh` are already in that corpus, and the new patterns match none of them. Probe: the grep in *What the tree does today*.
- **The pattern group (delta 1).** Reader: `check-portability-floor` alone (gate-sdk/SPEC.md §check-portability-floor). The kit's starter roster, `gate-sdk/templates/portability-patterns.list`, is unchanged, so no adopter's verdict moves.
- **`ci-macos-floor.sh` (delta 2).** Its one remaining caller is `crate-tests-unix`. Probe: `grep -rn ci-macos-floor .github`.
- **The remedy block's smoke readers (delta 4).** Producer: docs/install.md's macos-remedy block, unchanged. Readers: `install-smoke-sh-macos` alone, per docs/install-block-contracts.md, and installer/SPEC.md's *The macOS remedy* bullet, which names it. Probe: `grep -n macos-remedy .github/workflows/platform-legs.yml docs/install-block-contracts.md` finds the two legs' extraction steps and the reader clause.
- **Point 5, narrowing:** delta 1 narrows what the build scripts may spell, red as a `check-portability-floor` finding at the site. Delta 4 narrows the Intel smoke's assertions, with no red to name: the arm64 smoke keeps the verbatim run of the one text.
- **Point 6:** every member of the widened corpus holds the new patterns after delta 1's `mapfile` rewrite and nameref removal. Probe: the same grep.

## Existing sections updated

- `gate-sdk/SPEC.md`: §Consumer payload's widening paragraph, §lib/gate.sh's floor sentence, and the portability-floor rejection paragraph (delta 1).
- `gate-sdk/lib/gate.sh`: `_gate_prebinary_file_value` and `gate_native_source_stamp` (delta 1).
- `installer/SPEC.md` §The `bash` floor and `context-kit/SPEC.md` §bin/env-probe's `bash:4.3::derived` element: the floor's ground, re-phrased as held pending re-derivation (delta 1).
- `scripts/portability-patterns.list` and `scripts/gate-sdk-config.knobs`: the pattern group and the corpus (delta 1).
- `.github/workflows/publish.yml` and `.github/workflows/platform-legs.yml`: the floor steps (delta 2), and the Intel smoke's remedy step and assertion (delta 4).
- `scripts/ci-macos-floor.sh`: its header's reader (delta 2).
- `installer/SPEC.md` and `docs/install-block-contracts.md`: the remedy's smoke readers (delta 4), including installer/SPEC.md's leg-ordering and remedy-step sentences, and the latter's floor-script sentence (delta 2) with installer/SPEC.md's timeout ground.
- `native/targets.list`: the header comment's floor-script sentence (delta 2).
- `.workflow/release-declarations.md`: a behavior bullet saying gate-sdk's build body and the library reads it reaches run on a stock macOS bash 3.2 (delta 1).
- `docs/gate-sdk/SPEC.md`, `docs/installer/SPEC.md` and `docs/llms-full.txt`: the generated projections, regenerated by their own commands (all deltas).

## Retired spellings

- None — no name, knob or report form is removed; the floor script keeps its name and one caller.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the build-body floor, the pattern group and the remedy's narrowed reader roster.
- [ ] **Instruction surfaces: instruction only**: no template, agent definition or shim changes.
- [ ] **Merged with no information lost**: §Consumer payload states the build-body floor once, and §lib/gate.sh and the rejection paragraph cite it.
- [ ] **Amendment deleted**: this file is removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated**: `check-amendment-retired-spelling` runs clean.
- [ ] **Entry moved**: `macos-intel-floor` moves to Done before the drain stage, once the mid-iteration push's advisory run shows both darwin producer legs green with no floor step, and the Intel install smoke green with no remedy step. Its oracle is remote, so the move follows build's remote-oracle rule, never the merge commit.
- [ ] **Gaps filed**: the crate-test floor's narrowing (delta 3), the bash floor's re-derivation (delta 1), and any cross-component gap found during the work, filed as debt tasks.
