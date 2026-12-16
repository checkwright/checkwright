# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-tightened-gates-grammar` — refuses a gates bullet whose probe runs the gate that bullet declares, on the release declaration surface and in the note under composition (gate-sdk/SPEC.md §check-tightened-gates-grammar). It reaches only a repository that writes release notes in this grammar and names their directory in `GATE_SDK_RELEASE_POSTS_DIR`. Problem: such a probe runs the release the reader already has, whose gate passes what the new one reds, so an affected reader was told that nothing reached them. Probe: `npx checkwright@<version> impact` lists `check-tightened-gates-grammar` as red where a bullet of yours carries such a probe. Name a command that finds the affected shape, the installer's `impact` at the new version, or `none` with the reason.

## Behavior changes

- **An Apple silicon Mac installs from a shell running under Rosetta** — where such a shell reports an x86_64 Mac, the shell bootstrap asks the hardware and takes the arm64 artifact, for a first install, for `update` and for `npx` alike (installer/SPEC.md §Platform resolution). Problem: a supported Mac was refused as an Intel one, and its remedy named an older release. Probe: `uname -m` reads `x86_64` in the shell you install from while `sysctl -n hw.optional.arm64` reads `1`. Nothing to do; a host that was sent to v0.88.0 that way can upgrade from the same shell.
