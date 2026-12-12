# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-12 scope — Does write-confinement-guard allow a backslash-led relative write off Windows?
- corpus: native/src/walk.rs native/src/guard
- oracle: ./native/target/release/checkwright-gates --scratch-run .tmp/probe-bs.sh
- rev: 8de7ef490c53b3a805f908456aafd16088b60235
- finding: From a scratch main checkout with a child declared to a linked worktree, session cwd the main checkout: docs/x.md exits 2; \notes.md and \docs\x.md exit 0, so the leading-backslash escape holds (confinement-backslash-root)
- inferred: none

## 2026-12-12 scope — Which advisory legs red on the macOS Intel floor, and why?
- corpus: none
- oracle: gh run view 48911470493 --log-failed
- rev: 8de7ef490c53b3a805f908456aafd16088b60235
- finding: Advisory runs 48891384107 and 48911470493 (attempt 2) red on native-artifacts x86_64-apple-darwin alone: no Homebrew bottles for that configuration, GNU source fetch timeouts, then gawk make check failing _timeout (macos-intel-floor)
- inferred: none

## 2026-12-12 spec — Which macOS build-path constructs need a bash>=4 or GNU floor, and what do the macOS runner images ship
- corpus: gate-sdk/lib/gate.sh gate-sdk/bin/build-native.sh scripts/ci-build-artifact.sh gate-sdk/bin/run-gates.sh installer/bin docs/install.sh
- oracle: the library functions sourced in bash:3.2 and bash:5.2 containers; bash -n under 3.2; grep -nE 'local -n|declare -n|mapfile|readarray|declare -A' over the corpus
- rev: 6bcbf0490278fd4b1a509ac7912d2e7e4cb74702
- finding: The build path's only bash-4 construct is the local -n in _gate_prebinary_file_value, whose knob reads fall back to defaults under 3.2; gate.sh's other is mapfile twice in gate_native_source_stamp, off the build path. Both macOS images ship bash 3.2.57 and no GNU userland, MacPorts, Nix or conda; the arm64 readme names no Rosetta.
- inferred: BSD grep reading -f - and BSD awk running the build body's scan and floor programs, no macOS host here; the runner-image facts are read off the macos-15 Intel and macos-15-arm64 runner-images readmes, not run
