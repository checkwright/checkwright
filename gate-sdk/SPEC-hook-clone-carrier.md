# SPEC amendment: hook-clone-carrier

Pairs `hook-no-install-clone-carrier`. `GATE_SDK_HOOKS_NO_INSTALL=refuse` cannot reach every worktree of a clone from one setting. A worktree holding no install usually holds no knob file, and the overlay is per worktree. This amendment adds a carrier the clone itself holds: a git config key that the launcher reads after the knob files, and only in a worktree holding no install.

**Direction (queue entry):** a carrier the clone itself holds, either a git config key the launcher reads or a line beside the chain record in the hooks directory, with its fixture case. The seam is the set record's: the carrier is gate-sdk mechanism, and its value is consumer config.

**What the tree does today**, each bullet with the probe that settled it:

- The launcher reads `GATE_SDK_HOOKS_NO_INSTALL` only in a worktree holding no install. It reads it with a scalar's precedence: the environment, then the overlay, then the tracked knob file, then the default `pass`. Probe: `grep -n 'fn knob_from' -A21 native/src/emit/hook_launcher.rs`; gate-sdk/SPEC.md §git-hook, *A worktree holding no install commits ungated by default*.
- Setting `refuse` in the tracked knob file reaches no sibling worktree on a branch from before the install. This premise was the queue entry's inferred marker, and it was run at this stage. In a scratch clone, the hooks were placed, and master tracked `scripts/gates.list` and `scripts/gate-sdk-config.knobs` holding `GATE_SDK_HOOKS_NO_INSTALL = refuse`. A linked worktree of a pre-install branch committed at exit 0 with the `pass` note, its tree holding no `scripts/`. In the control, the same worktree as master with the knob file present and the registry dropped, the commit was refused. Both runs are journaled.
- §git-hook's honest-limit bullet says so: "A setting carried by the clone itself is not offered." Probe: `grep -n 'carried by the clone itself' gate-sdk/SPEC.md`.
- The launcher already starts git in that branch (`git cat-file -e HEAD:<path>` in `holds_no_install`), so reading one config key there adds a process only to a worktree holding no install. Probe: `grep -n 'fn holds_no_install' -A10 native/src/emit/hook_launcher.rs`.
- No kit reads a git config key of its own today. Every key the crate reads is git's: `core.hooksPath`, `remote.*.url`, `user.email`, `trailer.separators` and `filter.*`. Probe: `grep -rn '"config"' native/src --include=*.rs`, the reads among its hits beside the writes of test scaffolding.
- The knob and the launcher verdict are released at v0.65.0. Probe: `git show v0.69.0:native/src/emit/hook_launcher.rs | grep -c NO_INSTALL_KNOB`.

## What changes

### (1) The `gate-sdk.hooksNoInstall` git config key {design-bearing} {user-facing: new clone-scoped carrier for an existing knob, read below the knob files}

**Decision (spec stage, confirmed by the lead at align, 2026-12-05, lead decision, not a ruling):** the carrier is a git config key, not a line beside the chain record. Git already owns a clone-scoped store, and every worktree of a clone reads its local config. Its scopes reach further where an adopter wants that: `--global` reaches every clone, and `--worktree` reaches one worktree under `extensions.worktreeConfig`. `git config --show-origin` reports where a value came from. A line beside the chain record would need an `--install-hooks` option to write it and its own uninstall step. It would also be readable only by a tool that knows the hooks directory. This choice follows Adopt-then-feed-back.

The key sits below the knob files, never above them. A worktree that holds a knob file says something about itself, and the clone's setting is the fallback for one that holds none.

**Not yet applied.** In gate-sdk/SPEC.md §git-hook, *A worktree holding no install commits ungated by default*, the sentence "Then it reads `GATE_SDK_HOOKS_NO_INSTALL`, with the precedence and the line-by-line parse it reads the binary's knob with." reads:

> Then it reads `GATE_SDK_HOOKS_NO_INSTALL`, with the precedence and the line-by-line parse it reads the binary's knob with. Where no layer carries the knob, it reads the clone's git config key `gate-sdk.hooksNoInstall` (`git config --get`, every scope git reads) before the default. A layer's empty value is an answer that takes the default, as the knob's own rule has it, so it does not fall through to the key. The key takes the knob's two values, and an empty value takes the default. Any other value refuses at exit 2, naming the key and `git config --show-origin --get gate-sdk.hooksNoInstall` as the way to find it. A config git cannot read refuses at exit 3.

The honest-limit bullet *Honest limit, where `refuse` reaches.* reads:

> **Where `refuse` reaches.** A worktree holding no install usually holds no knob file either: the tracked file sits beside the absent registry, and the overlay is per worktree. So `refuse` reaches every such worktree of a clone through `git config gate-sdk.hooksNoInstall refuse`, run once in any of them. It also reaches one worktree from the environment, or from a knob file `GATE_SDK_KNOB_FILE` or `GATE_SDK_LOCAL_KNOB_FILE` names by an absolute path. Written in another worktree's knob files, it does not reach this one.

§git-hook's launcher paragraph, "It reads nothing beyond the knob files, the chain record, the registry's presence and `HEAD`", reads "It reads nothing beyond the knob files, the chain record, the registry's presence, `HEAD` and, in a worktree holding no install, the one git config key below". In §Layout and configuration, the `GATE_SDK_HOOKS_NO_INSTALL` bullet gains "a clone sets it for every worktree with `git config gate-sdk.hooksNoInstall refuse` (§git-hook)".

In `native/src/emit/hook_launcher.rs`, the no-install branch of `launch` reads the key when no layer carries the knob. `knob_read` returns `None` for an unset layer and for an empty one alike, so the branch reads the layers through a variant that keeps the two apart, and only an unset knob reaches the key. The key's spelling is one constant beside `NO_INSTALL_KNOB`. The read is a `git -C <root> config --get <key>`. Exit 1 reads as unset, any other non-zero status is the exit-3 refusal, and the value goes through `no_install_refuses` with the key named in place of the knob.

### (2) The cases {mechanical}

**Not yet applied.**

- `gate-sdk/gate-tests/native-git-hooks.test.sh`'s no-install arm gains these cases:
  - with `git config gate-sdk.hooksNoInstall refuse` set in the main checkout, a commit in the linked worktree holding no install is refused at exit 2 with the existing refusal line;
  - `GATE_SDK_HOOKS_NO_INSTALL=pass` in the environment overrides the key, and the commit passes with the note, as an empty value does;
  - a key valued `refsue` is exit 2, naming the key and the `--show-origin` command;
  - in an installed worktree, the key set to `refuse` changes nothing, and the gates run.
- `native/src/emit/hook_launcher.rs`' tests: the key's value parses through `no_install_refuses` with the key named in the error.
- §git-hook's cases paragraph names these cases.

### (3) The declarations {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains a bullet under *Knob changes*, `GATE_SDK_HOOKS_NO_INSTALL` — tightened, opt-in. A clone now sets it for every worktree with `git config gate-sdk.hooksNoInstall refuse`, which is read after the knob files, so a worktree's own setting still wins. Nothing is to be done unless every worktree should refuse. A clone's hooks take the key once they are refreshed (gate-sdk/SPEC.md §git-hook). Nothing that passed before is refused unless the key is set, so no break is declared.

## Producers and consumers

- **The `gate-sdk.hooksNoInstall` key.** Producer: the adopter's `git config`, at any scope. Consumer: the launcher's no-install branch, alone. Roster readers: §git-hook's launcher read list, §Layout and configuration's knob bullet.
- **Point 2.** One name is minted, the git config key. It is no knob, so the knob table, `--emit knob-roster` and the declared-knob lists do not carry it. Its readers are the two SPEC sentences above and the one constant in `hook_launcher.rs`.
- **Point 5.** No narrowing at the default. With the key set to `refuse`, the red condition is a commit in a worktree holding no install whose environment and knob files set nothing, which turns from a pass with the note to exit 2. That is the asked behavior, reached only by opting in.
- **Point 6.** No corpus member is newly obliged. This repo sets no key.
- **The launcher's own build.** A clone whose hooks predate this change ignores the key until its hooks are refreshed, as §git-hook's *A placed hook therefore never judges* paragraph already states for every launcher verdict.

## Existing sections updated

Roster probe: `git grep -n -e 'HOOKS_NO_INSTALL' -e 'carried by the clone itself' -e 'reads nothing beyond the knob files' -- gate-sdk/ installer/ docs/*.md`, run over those paths. The `docs/` hits outside the generated mirror are a published release note, which is frozen.

- gate-sdk/SPEC.md §git-hook: the launcher read list, the no-install paragraph, the reach bullet, the cases paragraph (deltas 1, 2).
- gate-sdk/SPEC.md §Layout and configuration: the `GATE_SDK_HOOKS_NO_INSTALL` bullet (delta 1).
- `native/src/emit/hook_launcher.rs` (deltas 1, 2).
- `gate-sdk/gate-tests/native-git-hooks.test.sh` (delta 2).
- `.workflow/release-declarations.md` (delta 3).
- The generated projection `docs/gate-sdk/SPEC.md`, regenerated by the command `docs/generated-projections.md` rosters (delta 1).

## Retired spellings

- None — the key is a new name, and the honest-limit sentence it replaces names nothing.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for the key and its read.
- [ ] **Instruction surfaces: instruction only:** the refusal names the key and the command that finds its origin, and carries no grounds.
- [ ] **Merged with no information lost:** §git-hook owns the key once, and §Layout and configuration points to it.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `hook-no-install-clone-carrier` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
