# SPEC amendment: init-doctrine-only-mode

Pairs `init-doctrine-only-mode`. `init` always vendors a profile, every profile carries gate-sdk, and the install ends in a commit, so a consumer wanting only the delivery doctrine takes a gate battery, a registry, a gate binary, the seeds and a commit, then unwinds them. This amendment adds a **doctrine-only mode**, `init --doctrine-only`: doctrine-kit vendored alone, its agent-file block written, the install recorded, nothing else seeded and nothing committed. It is a mode and not a profile because a profile carries gate-sdk by contract, and a profile without it would put a second member at the bottom of the lattice.

**What the tree does today**, each bullet with the probe that settled it:

- Every profile carries gate-sdk, a `--without-kit gate-sdk` is refused, and exactly one profile sits below every other (installer/SPEC.md §Profiles, *The contract is the lattice* and *The profiles split two halves*).
- `--no-commit` stages the vendored files, leaves the commit to the adopter and waives the clean-worktree and identity preconditions (installer/SPEC.md §init, the clean-worktree bullet).
- Besides the kit directories, `init` writes `gates.list`, each kit's config seam, gate-sdk's knob seam through the placement op, the gate binary, the create-once seeds, the scratch directory and the manifest (installer/SPEC.md §init, §What init seeds, §Placement).
- doctrine-kit ships `DOCTRINE.md`, `README.md` and one gate, `check-doctrine-registration`, and no `templates/` config seam (`ls doctrine-kit`, payload-withheld members aside). Its block is written by the `--install-doctrine` arm, idempotently (doctrine-kit/SPEC.md §install-doctrine).
- doctrine-kit/SPEC.md §Layout and configuration says the kit is vendored beside gate-sdk and its gate registered in `gates.list`.
- The manifest's `profile` key is read by `init`'s re-run, `doctor`, `prove` and `uninstall` (`grep -rn 'field("profile")' native/src/installer`).

## What changes

### (1) The mode {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — vendor doctrine-kit with no other seeds and no commit; and the lead's ruling that `--binary` beside the mode is refused, as written below}

**Not yet applied** — installer/SPEC.md §init gains a subsection after §The user install, *The doctrine-only install*:

> `init --doctrine-only` vendors doctrine-kit alone. It writes the `doctrine-kit/` directory from the payload, seeds the agent file where absent, writes the doctrine block into it as every install selecting doctrine-kit does, and writes the manifest. It writes nothing else: no `gates.list`, no config seam, no gate binary and no gate-sdk seam, no other create-once seed and no scratch directory. It stages what it wrote and commits nothing, as `--no-commit` does, so the clean-worktree and identity preconditions are waived with that valve's grounds. The `doctor` precondition holds the floor of a kit set with no battery.
>
> - **The mode is the whole selection.** `--profile`, `--recipe`, any selection flag, `--binary` (the placement flag of the `installer-untracked-binary` amendment, SPEC-installer-untracked-binary.md, which places a binary this mode does not write), `--personal` and `--user` beside it are refused at exit 2, the help naming the mode. `--no-commit` is accepted and redundant; `--dry-run` and `--force` keep their meanings.
> - **It is recorded and re-applied.** The manifest's `profile` key holds `doctrine-only`, a name `profiles.list` may not take, which the profile module refuses as a row. A re-run passing no profile or mode flag re-applies the mode, and one passing `--profile` leaves it, vendoring that profile as any profile move does (§Profiles). `doctor` and `uninstall` print and read the key unchanged; `prove` refuses on such a tree as on any tree whose `HEAD` carries no gate binary (`native/src/installer/prove.rs`), its help unchanged, and `update` re-applies the mode as `init` does.
> - **What it prints.** The `INIT:` reports name the install `doctrine-only`. No follow-up block and no `then:` line follow, since no setup is left but the commit, and the closing line is `init: doctrine-only — staged, not committed; commit it under your own message.`
> - **Why a mode and not a profile.** A profile carries gate-sdk, since `--enter-stage` and the battery run on it, and the lattice has one bottom. A profile without gate-sdk would be a second bottom, and a profile carrying it would vendor what the mode exists to leave out.
> - **Honest limit:** no gate holds the block in lockstep with `DOCTRINE.md` on such a tree. `update` rewrites the block with the doctrine it vendors, so they agree after every run of it, but a hand edit to either drifts unnoticed until the adopter registers `check-doctrine-registration`, which needs a profile.

`native/src/installer/init.rs` parses the flag and branches before the seam plan; `profile.rs` refuses `doctrine-only` as a row name; `mod.rs`'s flag table admits `--doctrine-only` for `init` and `update`.

### (2) The kit's layout sentence {mechanical}

**Not yet applied** — doctrine-kit/SPEC.md §Layout and configuration's opening re-phrases: the kit is vendored beside gate-sdk, its gate registered in the consumer's `gates.list` by name, **or alone** under `init --doctrine-only` (installer/SPEC.md §init), where no gate holds the block and `update` rewrites it. doctrine-kit/README.md's install line names the mode beside the profiles.

### (3) The cases {design-bearing}

**Not yet applied** — `--installer-smoke` gains a doctrine-only arm on a fresh repository: after `init --doctrine-only`, `git status --porcelain` lists exactly `doctrine-kit/`'s files, the agent file and `checkwright.lock`, all staged, and `HEAD` is unchanged. A re-run with no flag reports nothing to change and the manifest's `profile` is still `doctrine-only`. `--doctrine-only --profile starter` exits 2 with nothing written. A following `init --profile starter` vendors gate-sdk and commits. A `--dry-run` plan lists the same three groups of paths. Unit tests in `init.rs` cover the flag refusals; one in `profile.rs` refuses the reserved row name.

## Producers and consumers

- **The `--doctrine-only` flag.** Producer: the adopter's command line, or the manifest's recorded `profile` on a re-run. Consumers: `init`'s branch, the flag table, and `update`, which forwards its arguments verbatim (installer/SPEC.md §update).
- **The `doctrine-only` profile value.** Producer: `init` under the mode (delta 1). Consumers: the re-run's re-application, `doctor`, `prove` and `uninstall`, which print and read the key (delta 1), and the profile module's reserved-name refusal.
- **Point 2, roster-holding readers.** The readers of the profile key and of the flag table, and the surfaces stating what `init` writes or how doctrine-kit is vendored (all deltas). Roster probe: `git grep -n -e 'field("profile")' -e '"--no-commit", &\[' -- native/src/installer; git grep -n -e 'vendored beside gate-sdk' -e 'every profile carries gate-sdk' -- doctrine-kit installer`.
- **Point 5, narrowing.** None: the mode is opt-in, and every existing invocation keeps its meaning.
- **Point 6, every member.** The mode ranges over every write `init` makes. Each is named in delta 1, kept or left out, so a write added later lands in one list or the other.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `installer/SPEC.md` §init — the doctrine-only subsection (delta 1).
- `installer/SPEC.md` §Profiles — unchanged: the lattice is untouched, which is why the mode is no profile. <!-- update-target-exempt: the lattice is the mode's grounds, unchanged -->
- `installer/SPEC.md` §The manifest — the `profile` row names the reserved value (delta 1).
- `installer/SPEC.md` §The consumer smoke — the doctrine-only arm (delta 3).
- `native/src/installer/init.rs`, `profile.rs`, `mod.rs`, `native/src/emit/installer_smoke/` — the flag, the branch, the reserved name and the cases (deltas 1 and 3).
- `doctrine-kit/SPEC.md` §Layout and configuration, `doctrine-kit/README.md` — the layout sentence and the install line (delta 2).
- `installer/README.md` — the activation surface names the mode beside the profiles, and its flag table gains the row `--doctrine-only | init, update`, which `check-front-door-verbs` invariant A holds equal to `FLAGS`; invariant B's pending admission reads the iteration's release disposition (installer/SPEC.md §The front door's verbs) (delta 1).
- `native/src/installer/update.rs`'s usage line and `init`'s help — the flag (delta 1).
- `doctrine-kit/README.md`'s install line ("Vendor the kit beside gate-sdk (required)") and `docs/kits.md`'s "every install carries it" sentence naming gate-sdk — a doctrine-only install carries no gate-sdk (delta 2).
- `docs/installer/SPEC.md`, `docs/doctrine-kit/SPEC.md` — the generated mirrors (deltas 1 and 2).

## Retired spellings

- None — the layout sentence is re-phrased in place and no flag, key or name is removed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the closing line names the commit owed, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's install-smoke legs run the doctrine-only arm green, the Windows leg included.
- [ ] **Entry moved** — `init-doctrine-only-mode` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
