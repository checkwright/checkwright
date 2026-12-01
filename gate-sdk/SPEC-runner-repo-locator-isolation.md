# SPEC amendment: runner-repo-locator-isolation

Pairs `runner-repo-locator-isolation`. If a caller exports `GIT_DIR` and `GIT_WORK_TREE` to aim `--run` at a tree, every member inherits both. So does every git a member's tools start, including in repositories those tools create for themselves. This amendment adds a consumer-selectable knob, `GATE_SDK_MEMBER_GIT_ENV`. Its values are `inherit`, the default and today's behaviour, and `strip`. Under `strip` the runner still resolves the tree from the locators, then starts each member with git's repository locators removed, so each member discovers the repository from its working directory, the toplevel. Where that discovery would find a different git directory, the runner refuses before any member runs. This amendment also settles `TMPDIR`. The runner already hands each member a private `TMPDIR`, and it stays. The knob documentation states that a member's tools inherit it, and states the honest limit for a run scratch on a bind mount.

**What the tree does today**, each bullet with the probe that settled it:

- `proc::GIT_REPO_LOCATORS` is `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_PREFIX` and `GIT_COMMON_DIR`. The crate removes them where individual gates spawn tools (`check-crate-arms`, the installer's `prove`, `--run-config-variant`), never in the runner (`git grep -n 'GIT_REPO_LOCATORS' -- native/src`).
- The runner reads an inherited `GIT_DIR` for its own discovery (`grep -n 'GIT_DIR' native/src/walk.rs`). It starts each member with `proc::scratch_env`, which sets a private `TMPDIR` and `TMP` under the run scratch and puts the run scratch at the head of `GIT_CEILING_DIRECTORIES`. Every other variable is inherited (`native/src/proc.rs`, `scratch_env`; `native/src/runner.rs`, the runner's call site; `native/src/emit/run_gate_tests.rs` calls it too, and this amendment leaves that call as it is).
- gate-sdk/SPEC.md §run-gates' per-gate scratch bullet states the private `TMPDIR` and `TMP` and the ceiling. It does not say that a member's own tools inherit them.
- The `--git-hook` arm runs under git's hook environment. In a linked worktree it adds `GIT_WORK_TREE` to each member's environment, and under `git commit -o` git sets `GIT_INDEX_FILE` to a temporary index that index-reading members must see (gate-sdk/SPEC.md §git-hook, *Before any member runs, it pins the work tree git implied*).

## What changes

### (1) The locator knob {design-bearing} {user-facing: the entry's adopter repro and the lead's direction, 2026-12-01 — opt-in, the runner resolves the tree from the locators and starts each member with them removed}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains a knob bullet:

> - `GATE_SDK_MEMBER_GIT_ENV` (default `inherit`): which of git's repository locators a `--run` member starts with. `inherit` passes the runner's environment through. `strip` removes every name in `proc::GIT_REPO_LOCATORS` from each member's environment (§run-gates). Any other value refuses the run at exit 2, naming the knob.

§run-gates gains a paragraph after the per-gate scratch bullets:

> **A caller aiming the runner with git's locators can keep them from its members.** Under `GATE_SDK_MEMBER_GIT_ENV=strip`, the runner resolves the toplevel and the git directory from its own environment as it does today. Before the first member runs, it asks git which git directory a process starting at the toplevel with no locator set would find: `git rev-parse --absolute-git-dir` there, with the locators removed. If that names a different directory, or none, the run refuses at exit 2 with nothing run. The refusal names both directories, and its help says to run from the tree or keep the default. If the two agree, each member starts without the locators. Its working directory, the toplevel, then leads every git it or its tools start to the same repository, while a repository a tool makes under its `TMPDIR` is its own. The ceiling and `TMPDIR` are unchanged.
>
> - **Why opt-in.** A git directory that cannot be discovered from the work tree is a layout the locators exist for. One example is a bare repository with a separate work tree. Under `strip` such a tree refuses, and under `inherit` it runs as today.
> - **Why the agreement check and not a re-export.** Setting the locators again for each member is today's leak. The check is what lets the stripped member find the same repository on its own.
> - **Why no `--git-dir` option.** The exported locators already aim the runner. Under `strip` they aim it alone, so an option would be a second spelling of the same aim.
> - **The `--git-hook` arm is not reached.** git's hook environment is part of a commit's contract: under `git commit -o` the index a member must read is the one `GIT_INDEX_FILE` names. The knob is read by `--run` alone.

The runner's member start applies the strip beside `scratch_env`. The knob joins the arm's knob roster.

### (2) What a member's tools inherit {mechanical} {user-facing: the lead's direction, 2026-12-01 — a docs line that a command gate gets the runner's TMPDIR}

**Not yet applied** — gate-sdk/SPEC.md §run-gates' per-gate scratch bullet gains a sentence and an honest limit:

> A member's own tools inherit its private `TMPDIR` and `TMP`, so a member that wants the system temp dir sets it itself. **Honest limit:** on a run scratch inside a bind mount, the device number a process reads for a file it locks can differ from the one `/proc/<pid>/fdinfo` reports, so a test that compares them to find its own lock fails there. Pointing `GATE_SDK_TMP_DIR` at a directory outside the bind mount moves the run scratch.
>
> **Inferred, cannot run before build:** — the bind-mount mismatch is the adopter's report, pending its confirmation, and no host here runs a bind-mounted tree.

### (3) The cases {design-bearing}

**Not yet applied** — `gate-tests/` gains `run-locators.test.sh`, on a scratch repository and a fixture registry whose one command member runs `git init` in its `TMPDIR` and commits there:

- Run from outside the tree with `GIT_DIR` and `GIT_WORK_TREE` exported, under `strip`, the member's commit lands in its own repository, and the aimed repository gains no `index.lock` and no object.
- The same run under `inherit` keeps today's behaviour. Its commit lands in the aimed repository's git directory, and the case asserts that, pinning the default.
- A bare git directory with a separate work tree refuses under `strip` at exit 2, naming both directories, with no member run.
- An unknown value refuses at exit 2 naming the knob.

A unit case in the runner holds that a stripped member's environment carries none of the five names and keeps `TMPDIR`.

## Producers and consumers

- **`GATE_SDK_MEMBER_GIT_ENV`.** Producer: the consumer's knob file or overlay, or the environment (delta 1). Consumer: the `--run` arm's member start and its pre-run agreement check.
- **The stripped environment.** Producer: the runner (delta 1). Consumers: every member and every tool it starts.
- **Point 2, roster-holding readers.** The knob rosters, the surfaces stating what a member inherits, and the crate's locator strip sites (all deltas). Roster probe: `git grep -n -e 'GIT_REPO_LOCATORS' -e 'scratch_env' -- native/src; git grep -n -e 'private dir under the run scratch' -- gate-sdk/SPEC.md`.
- **Point 5, narrowing.** None by default. Under `strip`, a git directory that cannot be discovered from the work tree is refused, which the consumer chose. The default reaches it.
- **Point 6, every member.** The knob covers every member `--run` starts: a `.gate` member, a shell member and a command member. The per-gate strips already in the crate are unchanged, since they remove what is already removed. The hook arm's members are left out, on delta 1's grounds.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §run-gates — the locator paragraph (delta 1) and the inherited-scratch sentence with its limit (delta 2); §Testing library's "private dir under the run scratch" sentence, which states the same scratch and is read for the inheritance sentence (delta 2).
- `native/src/runner.rs` — the strip, the check and the knob read (delta 1), the unit case (delta 3).
- `native/src/knobs/gate_sdk.rs` — the knob's row (delta 1).
- `native/src/proc.rs` — unchanged: `GIT_REPO_LOCATORS` and `scratch_env` are read as they stand. <!-- update-target-exempt: read, not changed -->
- `gate-sdk/gate-tests/run-locators.test.sh` — the cases (delta 3).
- `docs/gate-sdk/SPEC.md` — the generated mirror (deltas 1 and 2).

## Retired spellings

- None — the knob and the paragraph are additions, and no name is removed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal's help names the two routes, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's legs run the new suite green on every joined host.
- [ ] **Entry moved** — `runner-repo-locator-isolation` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
