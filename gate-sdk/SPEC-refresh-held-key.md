# SPEC amendment: refresh under a held key

Pairs `refresh-under-foreign-chain`. `--install-hooks --refresh` re-places a clone's hooks only where `core.hooksPath` names the hooks directory (gate-sdk/SPEC.md §install-hooks). A clone that opted in and then let a foreign hook manager take the key, its own hooks starting the placed launchers from the gate hooks directory, keeps launchers a build's refresh never reaches. This amendment widens `--refresh` to a hooks directory holding a served hook, whoever holds the key, and says so when the key is held elsewhere.

**What the tree does today**, each bullet with the probe that settled it:

- The refresh target is the opted-in predicate alone. Probe: `grep -n "fn refresh_target" -A 12 native/src/emit/install_hooks.rs`, its match arm on `hook_launcher::opted_in`.
- A placed hook never judges: it resolves `GATE_SDK_NATIVE_BIN` and starts that binary, so a lagging hook keeps its own build's launcher behaviour, never its verdicts. Probe: gate-sdk/SPEC.md §git-hook, **A placed hook therefore never judges**. The entry's "its verdicts the previous build's" is therefore narrower in fact: the no-install verdict, the overlay switch and the chain run are what lag.
- The refusal's first route, a foreign hook calling `<bin> --git-hook`, places nothing in the hooks directory and starts the binary itself, so it has no hook to lag. Probe: §install-hooks, the `GATE_SDK_HOOKS_FOREIGN_PATH=refuse` bullet, and the route case in `gate-tests/native-git-hooks.test.sh`.
- The lag needs an opt-in followed by the key moving: a manager repointing `core.hooksPath` after `--install-hooks` ran, its hooks calling the gate hooks directory's launchers. A build's refresh then exits 0 silently. Probe: `native-git-hooks.test.sh` case 16 holds the silent exit for a clone not opted in, case 15 the replaced-binary refresh; no case moves the key after an opt-in.
- The installer's placement rewrites the binary's file in place, so a hook linked to it follows an `update` with no refresh; the lag needs a writer that replaces the file, the crate build among them. Probe: §git-hook's paragraph naming installer/SPEC.md §Placement.

**Why widen the refresh and not add a doctor line.** The entry offers both. The refresh is already called unconditionally by the one writer that replaces the binary here, `build-native.sh`, so widening its target closes the lag where it opens, in one component. A doctor line would report the lag and leave its repair a manual step, and it would cross into installer/SPEC.md §doctor for a reading the refresh makes moot.

**Why the predicate is a served hook in the hooks directory.** The hooks directory is created by an opt-in alone, so a served hook there is the evidence that a launcher of this binary was placed for this clone, whatever the key says now. A clone that never opted in has none and stays silent. One whose key was unset by hand keeps files no git hook starts, and re-placing them costs a link and changes no reach.

## What changes

### (1) The widened refresh {design-bearing} {user-facing: the entry's deliverable as filed by a close from an adopter's report — --refresh reaching a clone whose recorded or routed hooks directory the gates serve with the key held elsewhere}

**Not yet applied.** gate-sdk/SPEC.md §install-hooks' paragraph "**`--refresh` re-places the files of a clone already opted in and changes nothing else**" re-phrases to:

> **`--refresh` re-places the files of a clone whose hooks directory holds a served hook, and changes nothing else**: no config write, no identity rung, no receipt. The files are the served hooks and a forwarding hook for each live hook in the recorded directory, and the record is not rewritten. It prints `install-hooks: refreshed <hooks-dir>`. Where `core.hooksPath` does not name the hooks directory it prints a second line, `install-hooks: core.hooksPath names <value>, so these hooks run only where that directory's hooks start them`, `<value>` the key as git prints it. Where the key is unset the line reads `install-hooks: core.hooksPath is unset, so these hooks run only where another tool's hooks start them`. A hooks directory holding no served hook, or a working directory that is not the work-tree top, is a silent exit 0, so a build script may call it unconditionally.

Its first bullet, **Opted in**, stays: the bare run, `uninstall` and `doctor` cite it, and its closing sentences about the option's caller and the three skipped things move to the bullet added beside it:

> - **A served hook in the hooks directory** is the refresh's predicate, not the key, since a clone that opted in and then let another tool take `core.hooksPath` may still start the placed launchers from that tool's hooks. The directory is created by an opt-in alone, so the option's caller never opts a clone in. None of the three things it skips changes when a file is re-placed.

Its third bullet's "so a clone not opted in stays silent whatever its knob files hold" re-phrases to "so a clone holding no served hook stays silent whatever its knob files hold".

The foreign-path bullet's last sentence, "`--refresh` never meets the refusal, since it acts only where the key already names the hooks directory.", re-phrases to "`--refresh` never meets the refusal, since it writes no key." The chain-record bullet's last sentence, "`--refresh` never meets a prior, since it acts only where `core.hooksPath` already names the hooks directory.", re-phrases to "`--refresh` never meets a prior, since it reads the record and never the key."

In code:

- `native/src/emit/install_hooks.rs` `refresh_target` answers the hooks directory where it holds a served hook, the work-tree-top test kept first; `refresh` prints the held-key line where `hook_launcher::opted_in` answers false. A unit case: a served hook present with the key naming another directory is a target, and an empty hooks directory with the key unset is none.
- `native/src/runner.rs`' `--install-hooks` help paragraph and `install_hooks.rs`' usage line re-phrase "a clone already opted in" to "a clone whose hooks directory holds a served hook".

### (2) The scenario case {mechanical}

**Not yet applied.** `gate-sdk/gate-tests/native-git-hooks.test.sh` gains a case after 16, which holds the not-opted-in silence, case 15 holding the replaced-binary refresh: opt in, point `core.hooksPath` at a directory whose `pre-commit` starts the gate hooks directory's `pre-commit`, replace the binary's file, run `--refresh`, and find both hooks byte-identical to the new binary by digest, the key unchanged, and both lines printed. Its header's `--refresh` clause names the held key. §install-hooks' case paragraph counts it.

### (3) The release declaration {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains, under Behavior changes: **`--install-hooks --refresh`** — now re-places the placed hooks where another tool holds `core.hooksPath`, and says so. Problem: a clone whose hook manager took the key after the opt-in kept launchers from the previous build. Probe: `git config --get core.hooksPath` against `git rev-parse --git-common-dir`'s `gate-hooks`; a mismatch with that directory present is a clone the refresh now reaches.

## Producers and consumers

- **The widened target.** Producer: `refresh_target` (delta 1). Consumers: `build-native.sh`'s post-build refresh (§build-native), which now reaches a held-key clone; a consumer's build script calling the option.
- **The held-key line.** Producer: `refresh` (delta 1). Consumers: the build's output reader, who learns the hooks run only through the other tool's hooks.
- **The opted-in predicate.** Unmoved: `uninstall` and `doctor`'s hooks reading keep the key test (installer/SPEC.md §doctor), so neither installer surface moves.
- **Point 5.** No corpus narrows; the refresh's reach widens to clones holding a served hook.

## Existing sections updated

Roster probe: `grep -n "acts only where\|already opted in\|not opted in stays silent" gate-sdk/SPEC.md`; `grep -rn "already opted in" native/src`; `grep -rn "hook_launcher::opted_in" native/src`.

- `gate-sdk/SPEC.md` §install-hooks (deltas 1 and 2), including its sentence that `--refresh` with `core.hooksPath` unset places nothing and leaves the key unset, which a served hook in the hooks directory now falsifies, and §build-native's two "opted-in" phrases for the one predicate and the tree it runs in (delta 1).
- `native/src/runner.rs:215`'s "a clone not opted in" and `install_hooks.rs`' usage line and its comments at the opted-in test (delta 1); the test header and clean line of `native-git-hooks.test.sh` (delta 2).
- `.workflow/surface-ceiling.txt`, re-stamped with the growth it ratchets (all deltas).
- `native/src/emit/install_hooks.rs`, `native/src/runner.rs` (delta 1).
- `gate-sdk/gate-tests/native-git-hooks.test.sh` (delta 2).
- `.workflow/release-declarations.md` (delta 3).
- `docs/gate-sdk/SPEC.md`, `docs/llms-full.txt` (all deltas).

## Retired spellings

- None — no delta retires a spelling; "opted in" keeps its meaning for the bare run, `uninstall` and `doctor`.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the widened target and the held-key line.
- [ ] **Instruction surfaces: instruction only** — none touched.
- [ ] **Merged with no information lost** — §install-hooks reads one refresh predicate, and no sentence keeps the key test for it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
