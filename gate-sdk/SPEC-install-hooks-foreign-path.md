# SPEC amendment: install-hooks-foreign-path

Pairs `install-hooks-foreign-path`. When `core.hooksPath` already names another directory, `--install-hooks` chains it and points `core.hooksPath` at its own directory. A consumer whose hooks another tool manages may want that path never repointed. This amendment ships the choice as a knob, `GATE_SDK_HOOKS_FOREIGN_PATH`. Its values are `chain`, the default and today's behaviour, and `refuse`, under which the arm refuses with nothing placed while the effective `core.hooksPath` names another directory. `--force` lifts the refusal for one run. The refusal's help names three routes, the first of which leaves the path alone: call the gate binary's `--git-hook` from the managing tool's own hook. This repo binds `chain`.

**What the tree does today**, each bullet with the probe that settled it:

- A bare run reads the prior hooks directory as `core.hooksPath`'s effective value at any scope, writes the `chain` record, places a forwarding hook for each live prior hook, points `core.hooksPath` at `gate-hooks`, and prints the chained line. It never refuses because a prior directory exists (gate-sdk/SPEC.md §install-hooks, *A clone already running hooks is chained, never silenced*).
- Its honest limits already say that a hook manager which writes `core.hooksPath` again on its own install step points git away from the gates, and that a re-run chains it again (same section).
- The arm takes one option, `--refresh`. Exit 2 covers a refused request, and the chain's value refusals use it (gate-sdk/SPEC.md §install-hooks, the `Arm::Run` paragraph; `native/src/emit/install_hooks.rs`, `USAGE`).
- A hook manager can run the gates itself by calling `<bin> --git-hook <hook>`, a route the Windows chain refusal's help already names (gate-sdk/SPEC.md §install-hooks, *On native Windows*).
- gate-sdk's knobs are rows of `native/src/knobs/gate_sdk.rs`, and the arm's own roster is its module's `KNOBS` (gate-sdk/SPEC.md §Layout and configuration; `grep -n 'pub const KNOBS' native/src/emit/install_hooks.rs`).

## What changes

### (1) The foreign-path knob {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — refuse, non-zero unless forced, when core.hooksPath is already set; the lead's policy-as-choice constraint, an off-by-default knob}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains a knob bullet:

> - `GATE_SDK_HOOKS_FOREIGN_PATH` (default `chain`): what `--install-hooks` does when `core.hooksPath` already names a directory other than its own. `chain` chains that directory and repoints the key (§install-hooks). `refuse` refuses the opt-in (§install-hooks). Any other value refuses the run at exit 2, naming the knob.

§install-hooks gains a bullet at the head of the chain bullets:

> - **A consumer may refuse a foreign `core.hooksPath` instead of chaining it.** Under `GATE_SDK_HOOKS_FOREIGN_PATH=refuse`, a bare run refuses at exit 2 with nothing placed and nothing written when the effective `core.hooksPath` is set and resolves to a directory other than the hooks directory. Git's default directory, with the key unset, is never foreign. The refusal names the value and the scope that set it, as `git config --show-origin` prints it. Its help names three routes: run `<bin> --git-hook pre-commit` and `<bin> --git-hook commit-msg "$1"` from that directory's own hooks, so the managing tool keeps the path; re-run with `--force` to chain it this once; or unset the key at that scope. `--force` lifts this refusal only, and under `chain` it changes nothing. `--refresh` never meets the refusal, since it acts only where the key already names the hooks directory.
>
> **Why `chain` is the default.** A tool that manages a hooks directory keeps running under the chain, since each live hook gets a forwarding hook. A refusal by default would stop every such clone from opting in until someone wires the gates into the other tool. The adopter who wants the path left alone gets the refusal with one knob line. One known hook framework installs into git's default directory and declines its own install while `core.hooksPath` is set. Under the chain, a re-run of that framework's install after this arm's opt-in fails until the gates are called from its own configuration. That is the refusal's help route, and the reason the default directory is never foreign here.

  **Inferred, cannot run before build:** — the framework's own refusal is read from its documentation, since no hook manager is installed on the authoring host; the route case in delta 3 is what this repo measures.

The arm's `KNOBS` gains the knob. `USAGE` becomes `usage: --install-hooks [--refresh | --force]`, and `--force` beside `--refresh` is refused with usage at exit 2. The `Arm::Run` paragraph's exit-2 list gains the refusal.

### (2) This repo's binding {mechanical}

**Not yet applied** — none written: this repo runs no other hook manager and keeps the default, `chain`. `scripts/gate-sdk-config.knobs` carries no line for the knob, and the binding is stated by the default.

### (3) The cases {design-bearing}

**Not yet applied** — `install_hooks`' unit cases, each over a scratch repository:

- Under `refuse`, a local `core.hooksPath` naming a directory with a live `pre-push` is refused at exit 2. The key is unchanged, no `chain` record is written and no hook is placed, and the refusal names the local scope.
- Under `refuse` with `--force`, the same repository chains as today.
- Under `refuse`, git's default directory holding a live `pre-commit` chains, since it is never foreign.
- Under `refuse`, a key already naming the hooks directory re-runs as today.
- An unknown value refuses at exit 2 naming the knob, and `--force --refresh` refuses with usage.

`gate-tests/native-git-hooks.test.sh` gains a case: under `refuse`, a hooks directory whose `pre-commit` calls `<bin> --git-hook pre-commit` runs the gates on a commit, with the key left pointing at it. That is the help's route, proven end to end.

## Producers and consumers

- **`GATE_SDK_HOOKS_FOREIGN_PATH`.** Producer: the consumer's knob file or overlay, or the environment (delta 1). Consumer: `--install-hooks`' bare run.
- **`--force`.** Producer: the invoker. Consumer: the bare run's refusal (delta 1).
- **Point 2, roster-holding readers.** The knob rosters, the arm's usage and exit lists, and the surfaces describing the chain (all deltas). Roster probe: `git grep -n -e 'chained, never silenced' -e 'usage: --install-hooks' -e 'install-hooks \[' -- gate-sdk native/src installer docs/*.md`.
- **Point 5, narrowing.** None by default. Under `refuse` the opt-in is narrowed by the consumer's own choice, and `--force` gets it back for one run.
- **Point 6, every member.** The knob governs the bare run's prior-directory branch: a set foreign value, a set value naming the hooks directory, and the unset default. Each is named in delta 1, and `--refresh` meets none of them.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §install-hooks — the refusal bullet, its grounds, `--force` and the exit-2 list (delta 1), the cases (delta 3).
- `gate-sdk/SPEC.md`'s second `--install-hooks` exit-2 list (the exit-code roster beside `--merge-test-stack` and `--run-config-variant`) — the refusal (delta 1).
- `installer/SPEC.md` §The personal install, "What installing it changes in your clone" — the chain bullet's "Where the clone already runs hooks, they keep running from the placed ones" states the chain as unconditional; it names the knob (delta 1).
- `native/src/emit/install_hooks.rs` — the read, the refusal and the flag (delta 1), the unit cases (delta 3).
- `native/src/knobs/gate_sdk.rs` — the knob's row (delta 1).
- `gate-sdk/gate-tests/native-git-hooks.test.sh` — the route case (delta 3).
- `native/src/runner.rs` — the front end's `--install-hooks` help line names `--force` (delta 1).
- `scripts/gate-sdk-config.knobs` — unchanged: this repo keeps the default (delta 2). <!-- update-target-exempt: the default is the binding -->
- `docs/gate-sdk/SPEC.md` — the generated mirror (delta 1).

## Retired spellings

- `usage: --install-hooks [--refresh]` — the arm's usage line gains `--force` (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal's help names the routes, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's legs run the native-git-hooks suite and the crate's unit tests green on every joined host.
- [ ] **Entry moved** — `install-hooks-foreign-path` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
