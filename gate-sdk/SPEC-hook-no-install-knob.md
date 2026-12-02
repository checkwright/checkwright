# SPEC amendment: hook-no-install-knob

Pairs `hook-registryless-knob`. A placed git hook passes a worktree holding no install: the launcher finds no registry in the work tree or in `HEAD`, runs any chained prior hook, prints one note and exits 0. No setting lets an adopter refuse such a worktree instead. This amendment adds `GATE_SDK_HOOKS_NO_INSTALL`, `pass` by default and `refuse` to refuse the commit, and states the honest limit on where a `refuse` setting can reach.

**What the tree does today**, each bullet with the probe that settled it:

- `launch` in `native/src/emit/hook_launcher.rs` resolves the binary, runs the chained hook, then calls `holds_no_install` and on a true answer prints `<hook>: no registry at <path> in this worktree — no gate ran (the hooks serve every worktree of this clone)` and returns 0. No knob is read on that path.
- The launcher reads one knob through `bin_knob` and `bin_from`: the environment, then the overlay or the file `GATE_SDK_LOCAL_KNOB_FILE` names, then the tracked file or the one `GATE_SDK_KNOB_FILE` names, each parsed only on lines naming `GATE_SDK_NATIVE_BIN`. gate-sdk/SPEC.md §git-hook says the launcher reads no knob beyond that one and `GATE_SDK_GATES_DIR`.
- `git grep -n NO_INSTALL -- native/src gate-sdk` finds no knob. The override ledger holds no ruling on the pass, per the entry.
- `gate-tests/native-git-hooks.test.sh` case 19 holds the pass in a linked worktree whose `HEAD` tracks no registry, its chained prior hook run first.
- The knob files a no-install worktree could read sit under its gates directory, beside the absent registry, or are named by the environment. The overlay is gitignored and per worktree (§git-hook's honest limits). So a `refuse` written in another worktree's files does not reach it.

## What changes

### (1) The knob and the refusal {design-bearing} {user-facing: the entry's deliverable, a `pass|refuse` knob with `pass` the default; lead ruling, 2026-12-02: `refuse` reaches a worktree with no install only from the environment or a knob file the environment names, stated as the knob's honest limit, with no clone-wide carrier this iteration}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains a knob bullet after `GATE_SDK_HOOKS_FOREIGN_PATH`:

> - `GATE_SDK_HOOKS_NO_INSTALL` (default `pass`): what a placed git hook does in a worktree holding no install. `pass` commits with a note, and `refuse` refuses the commit at exit 2 (§git-hook). Empty takes the default. Any other value refuses the hook at exit 2, naming the knob.

§git-hook's launcher paragraph sentence *The launcher reads no knob beyond …* is rewritten:

> The launcher reads `GATE_SDK_NATIVE_BIN` and `GATE_SDK_GATES_DIR`, the second from the environment alone, and `GATE_SDK_HOOKS_NO_INSTALL` only in a worktree holding no install. It reads nothing beyond the knob files, the chain record, the registry's presence and `HEAD`.

§git-hook's paragraph *A worktree holding no install commits ungated* is retitled *A worktree holding no install commits ungated by default*, and its sentence from *The launcher then runs any chained prior hook* is rewritten:

> The launcher then runs any chained prior hook as usual, a failing one ending the hook as above. Then it reads `GATE_SDK_HOOKS_NO_INSTALL`, with the precedence and the line-by-line parse it reads the binary's knob with. Under `pass`, the default, it exits 0 and prints one line on stderr: `<hook>: no registry at <path> in this worktree — no gate ran (the hooks serve every worktree of this clone)`. Under `refuse` it exits 2 and prints `<hook>: no registry at <path> in this worktree, and GATE_SDK_HOOKS_NO_INSTALL is refuse — the commit is refused`, with a help line naming the two remedies: install in this worktree, or bypass once with `git commit --no-verify`. Any other value refuses at exit 2, naming the knob and its two values.

The bullet *Why pass rather than refuse* is renamed *Why `pass` is the default*, its text kept. A bullet follows it:

> - **Honest limit, where `refuse` reaches.** A worktree holding no install usually holds no knob file either: the tracked file sits beside the absent registry, and the overlay is per worktree. So `refuse` reaches such a worktree from the environment, or from a knob file `GATE_SDK_KNOB_FILE` or `GATE_SDK_LOCAL_KNOB_FILE` names by an absolute path. Written in another worktree's knob files, it does not reach this one. A setting carried by the clone itself is not offered.

The `--git-hook` arm reads the knob through the general table and refuses a value outside the two at exit 2, so a mistyped value refuses in an installed worktree too, where the launcher never reads it. Its `KNOBS` roster gains the name.

This repo leaves the knob at `pass`. Each of its worktrees tracks its registry.

### (2) The read {mechanical}

**Not yet applied** — `bin_from` and `in_file` in `native/src/emit/hook_launcher.rs` take the knob name as a parameter, so one read serves both knobs. The binary's knob keeps its computed default. `launch` reads `GATE_SDK_HOOKS_NO_INSTALL` after `holds_no_install` answers true and never before. The row is `Row::scalar("GATE_SDK_HOOKS_NO_INSTALL", "pass").empty_takes_default()` in `native/src/knobs/gate_sdk.rs`, and `native/src/emit/git_hook.rs` validates it at the arm's start.

### (3) The cases {mechanical}

**Not yet applied** — `gate-tests/native-git-hooks.test.sh` case 19 gains three runs in its worktree, each with the knob exported. Under `refuse`, the commit fails, the refusal line prints, the chained prior pre-commit has run, and no commit lands. Under `pass`, the note prints as today. Under `refsue`, the commit fails, naming the knob. A fourth run in the installed checkout, under `refsue`, fails at the arm's refusal. The launcher's read test gains rows reading the new knob past a line naming the binary's.

## Producers and consumers

- **`GATE_SDK_HOOKS_NO_INSTALL`.** Producer: the environment, or a knob file the environment names, in the worktrees it reaches (delta 1). Consumers: the launcher on the no-install path, and the `--git-hook` arm's validation (delta 2). A deployed configuration sets it where an adopter wants every commit gated, exported in the shell or the harness that commits.
- **The refusal at 2.** Producer: the launcher (delta 1). Consumer: git, which aborts the commit on a non-zero hook status.
- **Point 2, roster-holding readers.** The knob table and the SPEC's knob roster, read by `check-knob-citation` and `check-knob-default-coupling`. The `--git-hook` arm's `KNOBS` roster. Roster probe: `git grep -n -e GATE_SDK_HOOKS_FOREIGN_PATH -- gate-sdk/SPEC.md native/src scripts`.
- **Point 5, narrowing.** None. `pass` keeps today's verdict, and `refuse` adds a refusal only where no gate could run.
- **Version skew.** A launcher from before this change passes whatever the knob holds. §git-hook's *keeps its own build's verdicts* sentence already covers it, and a hook refresh brings the knob.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §git-hook — the launcher's knob sentence, the no-install paragraph, its bullets and the honest limit (delta 1).
- `native/src/emit/hook_launcher.rs` — the shared read and the no-install branch (delta 2).
- `native/src/emit/git_hook.rs` — `KNOBS` and the validation (delta 2).
- `native/src/knobs/gate_sdk.rs` — the row (delta 2).
- `gate-sdk/gate-tests/native-git-hooks.test.sh` — the cases (delta 3).
- `.workflow/release-declarations.md` — a knobs bullet (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — `pass` keeps the note's text, and the knob is an addition.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal names the knob, the registry path and the two remedies, never the grounds.
- [ ] **Merged with no information lost** — the no-install paragraph is rewritten, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `hook-registryless-knob` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
