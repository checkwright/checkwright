# SPEC amendment: install-hooks-linked-worktree

Pairs `install-hooks-linked-worktree`. `--install-hooks` places the hooks under the common git directory, so they run in every worktree of the clone. A personal install's registry belongs to the one worktree that wrote it, so every other worktree runs hooks for an install it does not hold. There, today, every commit is refused, because the launcher cannot find the binary or the registry. This amendment defines the verdict. A worktree whose registry is absent and untracked at `HEAD` holds no install, and its commits pass the gates with one note while a chained prior hook still runs. A registry tracked at `HEAD` and absent from the work tree is still refused. The opt-in's receipt states the clone-wide scope, and running the arm from a linked worktree stays allowed, since the hooks' reach is the same from any worktree.

**What the tree does today**, each bullet with the probe that settled it:

- The hooks directory is `gate-hooks` under `git rev-parse --git-common-dir`, chosen so every linked worktree runs the hooks (gate-sdk/SPEC.md §install-hooks, *The hooks directory*).
- A personal install's files are untracked and excluded by a per-worktree block, so a sibling worktree holds none of them (installer/SPEC.md §The personal install, *One block per worktree*).
- A placed `pre-commit` in a repository with no install refuses the commit. With no binary at the knob's default path the launcher prints `cannot start the gate binary … the hook could not run`. With the binary there but no `scripts/gates.list`, the `--git-hook` arm prints `no registry at scripts/gates.list — the hook could not run`. Probed with a hook copied from this build into a scratch repository, then with the binary placed at the default path.
- The launcher reads `GATE_SDK_NATIVE_BIN` and the gates directory through `knobs::gates_dir()`, then runs any chained prior hook, then starts the binary's `--git-hook` arm (`native/src/emit/hook_launcher.rs`, `launch`).
- The arm refuses outside a repository and prints the `Active hooks:` receipt. It does not refuse or warn from a linked worktree (gate-sdk/SPEC.md §install-hooks).

## What changes

### (1) The no-install verdict {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — a defined hook verdict in a worktree carrying no registry}

**Not yet applied** — gate-sdk/SPEC.md §git-hook gains a paragraph after the launcher's knob read:

> **A worktree holding no install commits ungated.** Before it starts the binary, the launcher looks for the registry, `gates.list` under the gates directory its knob read resolved. If that file is absent from the work tree and `HEAD` does not track it (`git cat-file -e HEAD:<path>` fails, an unborn `HEAD` included), the worktree holds no install. The launcher then runs any chained prior hook as usual and exits with that hook's status, or 0, printing one line on stderr: `<hook>: no registry at <path> in this worktree — no gate ran (the hooks serve every worktree of this clone)`. A registry that `HEAD` tracks and the work tree lacks is a deletion, not an absence. That case still starts the binary, whose arm refuses as it does today, so a commit that deletes the registry is never waved through.
>
> - **Why pass rather than refuse.** A worktree with no registry has no gate to run. One example is a personal install's sibling. Another is a branch from before a tracked install. A refusal there blocks a commit the adopter never opted in to gating, and its only remedy is `--no-verify`, which also skips any chained hook the adopter did opt in to.
> - **Why the `HEAD` test.** An absent file alone would let deleting the registry turn the gates off for the commit that deletes it. Requiring the registry to be untracked at `HEAD` limits the pass to a tree where no install was ever committed on this branch.
> - **Honest limit:** a personal install whose own registry the adopter deleted reads as no install, which matches what the adopter has done. A registry moved by a gates-directory knob set only in another worktree's untracked overlay is not seen from this one. That is the overlay's per-worktree scope.

Both served hooks take the verdict, since `commit-msg` runs the same launcher.

The launcher paragraph re-phrases to match, since the verdict makes the launcher read more than it does: its sentence "reads no knob beyond `GATE_SDK_NATIVE_BIN`, and no file beyond the knob files and the chain record" gains `GATE_SDK_GATES_DIR`, the registry and `HEAD`, and §git-hook's "A placed hook therefore never judges" paragraph states the limit that follows. A launcher left on a previous build, a hook placed as a copy or a hard link a replacing writer left behind, has no verdict and so refuses as it does today; the verdict reaches a clone once its hooks are refreshed, as every launcher change does.

### (2) The opt-in states its reach {mechanical} {user-facing: as delta 1 — the defined verdict's notice, printed so the adopter is told the reach}

**Not yet applied** — gate-sdk/SPEC.md §install-hooks' receipt paragraph gains one line, printed before `Active hooks:` on every bare run: `install-hooks: these hooks run in every worktree of this clone; a worktree with no registry commits with no gate run (gate-sdk/SPEC.md §git-hook)`. The paragraph then states its grounds.

> **Why a notice and not a refusal from a linked worktree.** The hooks directory is the same from any worktree of the clone, so a run from the main worktree reaches the linked ones as fully as a run from a linked one. A refusal keyed to where the arm runs would guard nothing. The notice is printed on every bare run, since a worktree added later has the same reach.

`--refresh` prints nothing new, since it changes no reach.

### (3) The personal install names its siblings {mechanical}

**Not yet applied** — installer/SPEC.md §The personal install's verification-half paragraph gains a sentence after *the placed hooks are per clone already*: every other worktree of the clone runs the same hooks and, holding no registry of its own, commits with no gate run (gate-sdk/SPEC.md §git-hook).

### (4) The cases {design-bearing}

**Not yet applied** — `gate-tests/native-git-hooks.test.sh` gains three cases:

- A linked worktree on a branch whose tree has no registry commits through the placed hooks. The commit lands with the note printed, and a chained prior `pre-commit` appends its name, as in the chain case.
- A commit that stages the registry's deletion is refused, as today.
- The receipt carries the reach line.

A `hook_launcher` unit case holds the `HEAD` test on an unborn branch, and another holds it on a tracked and deleted registry.

## Producers and consumers

- **The no-install test.** Producer: the launcher (delta 1). Consumer: its own branch. The test reads the gates-directory knob, the work tree and `HEAD`.
- **The note and the reach line.** Producers: the launcher and the opt-in (deltas 1 and 2). Consumer: the adopter reading the commit's or the opt-in's stderr.
- **Point 2, roster-holding readers.** The surfaces that state what a placed hook does in a worktree, and the receipt's readers (all deltas). Roster probe: `git grep -n -e 'linked worktree' -e 'Active hooks:' -- gate-sdk/SPEC.md installer/SPEC.md native/src/emit gate-sdk/gate-tests/native-git-hooks.test.sh`.
- **Point 5, narrowing.** A commit in a worktree with no registry, untracked at `HEAD`, used to be refused by accident and now passes the gates. The narrowing is the deliverable. The registry deletion stays refused.
- **Point 6, every member.** The verdict covers both served hooks. Forwarding hooks run the prior hook and nothing else, so it does not reach them.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §git-hook — the no-install verdict, and the launcher paragraph's "reads no knob beyond `GATE_SDK_NATIVE_BIN`" and "A placed hook therefore never judges" sentences (delta 1).
- `installer/SPEC.md` §The personal install's "What the hook is" paragraph — the launcher's no-install branch (delta 1).
- `gate-sdk/SPEC.md` §install-hooks — the reach line and its grounds (delta 2), the cases (delta 4).
- `installer/SPEC.md` §The personal install — the sibling sentence (delta 3).
- `native/src/emit/hook_launcher.rs`, `native/src/emit/install_hooks.rs` — the test, the note and the line (deltas 1 and 2).
- `gate-sdk/gate-tests/native-git-hooks.test.sh` — the cases (delta 4).
- `docs/gate-sdk/SPEC.md`, `docs/installer/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — the verdict is a new branch, and no message, flag or knob is removed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the note and the reach line state the fact, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's legs run the native-git-hooks suite green on every joined host.
- [ ] **Entry moved** — `install-hooks-linked-worktree` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
