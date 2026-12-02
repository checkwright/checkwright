# SPEC amendment: member-env-prefix

Pairs `runner-member-env-prefix-strip`. `GATE_SDK_MEMBER_GIT_ENV=strip` keeps git's five repository locators from a member, and nothing else a caller exported under `GIT_` reaches the strip. An adopter's wrapper clears every exported `GIT_*` name and re-roots its temp and cache variables. Its test plants an arbitrary `GIT_ZZ` and catches it reaching a member, so the wrapper cannot retire. This amendment adds a third value, `prefix`, which strips every `GIT_`-prefixed name the runner holds, and an off-by-default knob, `GATE_SDK_MEMBER_TMP_ENV`, which re-roots named variables to each member's private directory.

**What the tree does today**, each bullet with the probe that settled it:

- `stripped` in `native/src/runner.rs` matches `inherit` and `strip` alone. `strip` yields `proc::GIT_REPO_LOCATORS`, and the hook arm keeps `GIT_INDEX_FILE` out of it. The names are `&'static str`, so a name read off the environment at run time has no slot.
- `proc::member_env` removes the unset names first, then adds `scratch_env` (`TMPDIR`, `TMP` and `GIT_CEILING_DIRECTORIES`), then the hook arm's pin (`native/src/proc.rs`). A pin or a ceiling therefore survives a strip of the same name. `ceiling_ahead` reads the inherited ceiling off the runner's own environment, not the member's.
- `--run` checks agreement only when the unset set is non-empty (`locators_agree`, called from the run arm). The check asks `git rev-parse --absolute-git-dir` at the toplevel with the five locators removed.
- `member_unset` has two callers, the run arm and `run_over` in `native/src/emit/git_hook.rs` (`git grep -n member_unset -- native/src`). `--run-gate-tests` calls `scratch_env` directly and reads neither knob.
- git 2.56.1 exports into a pre-commit and a commit-msg hook `GIT_AUTHOR_DATE`, `GIT_AUTHOR_EMAIL`, `GIT_AUTHOR_NAME`, `GIT_EDITOR`, `GIT_EXEC_PATH`, `GIT_INDEX_FILE` and `GIT_PREFIX`, and adds `GIT_DIR` in a linked worktree (a hook printing its `GIT_` names, run by this stage over a plain commit, `git commit -o` and a linked worktree). git runs with no `GIT_` name set: `env -i PATH=/usr/bin:/bin HOME=/nonexistent git rev-parse --absolute-git-dir` answers.
- `gate-sdk/lib/test-hermetic.sh` exports `GIT_CONFIG_GLOBAL` and, off Windows, `GIT_CONFIG_NOSYSTEM`. A suite's member under `prefix` loses both.
- `git grep -n MEMBER_TMP_ENV` finds no knob.

## What changes

### (1) The `prefix` value {design-bearing} {user-facing: the entry's adopter ask, a `GIT_`-prefix strip mode keeping the hook arm's `GIT_INDEX_FILE`, its work-tree pin and the runner's own ceiling, opt-in beside today's two values}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration's `GATE_SDK_MEMBER_GIT_ENV` bullet is rewritten:

> - `GATE_SDK_MEMBER_GIT_ENV` (default `inherit`): which `GIT_` variables a member starts with. `inherit` passes the runner's environment through. `strip` removes the repository locators in `proc::GIT_REPO_LOCATORS`, and `prefix` removes every name beginning `GIT_`. In the `--git-hook` arm both keep `GIT_INDEX_FILE` (§run-gates). Any other non-empty value is a refusal at exit 2 that names the knob.

§run-gates' paragraph *A caller aiming the runner with git's locators can keep them from its members* is rewritten:

> **A caller aiming the runner with git's variables can keep them from its members.** Under `GATE_SDK_MEMBER_GIT_ENV=strip` the runner removes git's five repository locators from each member, and under `prefix` every variable whose name begins `GIT_`, read off the runner's environment when the run starts. On native Windows that match ignores case, as the host's variable lookup does. The runner resolves the toplevel and the git directory from its own environment as ever. Before the first member runs, it asks `git rev-parse --absolute-git-dir` at the toplevel, with the same names removed, which git directory a member starting there would find. A different directory, or none, refuses the run at exit 2 with nothing run, naming both and helping toward running from the tree or keeping the default. Where the two agree, each member starts without those names. Every git it or its tools start from the toplevel then reaches the same repository, while a repository a tool makes under its `TMPDIR` is its own. The runner sets the ceiling and `TMPDIR` after the strip, so neither mode removes them. The ceiling keeps any inherited value joined behind the run scratch, since a ceiling bounds discovery and dropping it only widens what a member reaches. `gate-tests/run-locators.test.sh` holds the outcomes.
>
> - **What `prefix` removes beyond the locators.** It removes the commit's author variables, `GIT_EDITOR`, `GIT_EXEC_PATH`, the `git -c` and config-scope variables and any name a caller invents. git runs without each one, taking its compiled exec path and the repository's own configuration. **Honest limit:** a caller isolating git's configuration through `GIT_CONFIG_GLOBAL` or `GIT_CONFIG_NOSYSTEM`, as a test harness does, loses that isolation in every member, and a member's network git loses `GIT_SSH_COMMAND` and `GIT_ASKPASS`. Such a caller keeps `strip`.

The bullet *Why opt-in* gains a clause that `prefix` also drops a configuration the caller meant members to share. The bullet *A hook arm's `strip` keeps `GIT_INDEX_FILE`* is renamed *A hook arm's strip keeps `GIT_INDEX_FILE`* and covers both values. §git-hook's work-tree pin paragraph reads "unless `GATE_SDK_MEMBER_GIT_ENV` strips them" unchanged, since both values strip.

The runner's `--help` text names the three values.

This repo leaves the knob at `inherit`.

### (2) The strip set read at run time {design-bearing}

**Not yet applied** — `stripped` returns owned names. Under `prefix` it collects every name in `std::env::vars_os` whose bytes begin `GIT_`, matched ignoring ASCII case on Windows, with `GIT_INDEX_FILE` dropped for the hook arm as under `strip`. `Dispatch.unset` and `proc::member_env` take the owned set. `locators_agree` takes the set `member_unset` returned, instead of naming `proc::GIT_REPO_LOCATORS`, so the agreement check removes what the members lose. The refusal reads `must be inherit|strip|prefix`. The agreement refusal in `runner.rs` names the configured value where it now prints `strip`, since it fires under `prefix` too.

### (3) The temp-variable knob {design-bearing} {user-facing: the entry's adopter ask, a consumer-selectable list of temp and cache variables, off by default, stating what it adds beyond `scratch_env`}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains a knob bullet after `GATE_SDK_MEMBER_GIT_ENV`:

> - `GATE_SDK_MEMBER_TMP_ENV` (default empty): space-separated variable names each member of a `--run` and of the `--git-hook` arm starts with set to its private directory, beside `TMPDIR` and `TMP` (§run-gates). A name outside `[A-Za-z_][A-Za-z0-9_]*`, or one beginning `GIT_`, is a refusal at exit 2 that names the knob.

§run-gates' bullet *Per-gate scratch isolation* gains, after its `TMPDIR` and `TMP` sentence:

> `GATE_SDK_MEMBER_TMP_ENV` names further variables set to the same private directory, `TEMP`, `XDG_CACHE_HOME` or `XDG_STATE_HOME` say. A cache or state file a member's tool writes under one of them then lands in the run scratch and leaves with it, instead of in the caller's home. The list is empty by default, because a tool's cache under it is cold on every run. A `GIT_` name is refused, since the ceiling and the strip own those.

### (4) The cases {mechanical}

**Not yet applied** — `gate-tests/run-locators.test.sh` exports `GIT_ZZ=1` to the front end, and a second member prints `zz=${GIT_ZZ-unset}` and `cache=$XDG_CACHE_HOME` and makes no commit, since `prefix` drops the suite's own hermetic git configuration. New cases: under `strip`, the member prints `zz=1`, the adopter's repro. Under `prefix` it prints `zz=unset`, the aimed repository is untouched and the run exits 0. Under `GATE_SDK_MEMBER_TMP_ENV=XDG_CACHE_HOME` the printed value lies under the run scratch. `GATE_SDK_MEMBER_TMP_ENV=GIT_DIR` refuses at 2 with no member run. The unit test `member_envs` gains a `prefix` row holding `GIT_INDEX_FILE` under the hook arm and the pin set after the strip. The `bare` case keeps its assertion, and the `value` case's assertion moves to the refusal text naming three values.

## Producers and consumers

- **`prefix`.** Producer: the consumer's knob file, overlay or environment (delta 1). Consumers: the run arm and `run_over`, each through `member_unset` (delta 2), and the agreement check, which now reads the same set.
- **`GATE_SDK_MEMBER_TMP_ENV`.** Producer: as above (delta 3). Consumers: `proc::member_env` through `Dispatch`, read once per arm. Each arm's `KNOBS` roster gains it, in `native/src/runner.rs` and `native/src/emit/git_hook.rs`.
- **The refusals at 2.** Producer: `member_unset` and the temp-knob read (deltas 2 and 3). Consumer: the runner's exit contract, unchanged.
- **Point 2, roster-holding readers.** The knob table (`native/src/knobs/gate_sdk.rs`) and the SPEC's knob roster, read by `check-knob-citation` and `check-knob-default-coupling`. The release declaration surface's knobs section reads both changes. Roster probe: `git grep -n -e GATE_SDK_MEMBER_GIT_ENV -- gate-sdk native/src scripts docs .workflow`.
- **Point 5, narrowing.** `prefix` narrows what a member inherits. No gate's red condition moves, and the agreement check only reads more names removed.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the rewritten bullet and the new one (deltas 1 and 3).
- `gate-sdk/SPEC.md` §run-gates — the rewritten paragraph, its bullets and the scratch-isolation sentence (deltas 1 and 3).
- `native/src/runner.rs` — `stripped`, `member_unset`, `locators_agree`, `Dispatch.unset`, `KNOBS` and the help text (deltas 1 to 3).
- `native/src/proc.rs` — `member_env`'s owned unset set and the named variables (deltas 2 and 3).
- `native/src/emit/git_hook.rs` — `KNOBS` and the `Dispatch` it builds (delta 3).
- `native/src/knobs/gate_sdk.rs` — the words row (delta 3).
- `gate-sdk/gate-tests/run-locators.test.sh` — the cases (delta 4).
- `.workflow/release-declarations.md` — a knobs bullet for each change (deltas 1 and 3).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- `must be inherit|strip`, the refusal text, becomes `must be inherit|strip|prefix` (delta 2). The test's assertion moves with it (delta 4).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusals name the knob and its values, never the grounds.
- [ ] **Merged with no information lost** — the §run-gates paragraph and the knob bullet are rewritten, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Hosted legs read** — `run-locators.test.sh` green on the hosted platform legs of the build-end push, which validate reads.
- [ ] **Entry moved** — `runner-member-env-prefix-strip` moves to Done before the drain stage, once the hosted legs read green.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
