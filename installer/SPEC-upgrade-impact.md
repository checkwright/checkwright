# SPEC amendment: upgrade-impact

Pairs `upgrade-impact-preview`. An adopter who reads a release note checks each bullet by hand against its own `gates.list` and knobs. This amendment adds a verb, `checkwright impact`. It previews the upgrade to a target package over a scratch copy of the consumer's `HEAD`, and prints only the changes that reach this consumer: each is `red-until-fixed` or `silent`, with a fix line. Any `red-until-fixed` makes the exit status non-zero.

**What the tree does today**, each bullet with the probe that settled it:

- Seven verbs, none of them a preview. Probe: `VERBS` in `native/src/installer/mod.rs`. `update --dry-run` prints `init`'s file plan and runs no gate (§The verbs, the classifier).
- The upgrade proof runs from a source clone only. Probe: gate-sdk/SPEC.md §upgrade-smoke, which builds each ref's binary with `cargo build --release` in a shared local clone and takes no package.
- A package carries every release note from v0.65.0 on. Probe: §Layout, `release-notes/`.
- One holder reads a note's sections. Probe: `native/src/declaration.rs`, reached through `release_sections::roster()` (§The upgrade contract).
- A verb already reads the consumer's `HEAD` through a clone of its own and runs the battery there. Probe: §prove, steps 1 and 3.
- The adopter's case reds through the oracle alone. Probe: the v0.65.0 note's gates section carries no `check-doctrine-registration` bullet. The gate is named only in a Behavior changes bullet, and the In brief bullet tells a doctrine-kit vendor to re-run `--install-doctrine` or run `update`.

## What changes

### (1) The verb {design-bearing} {user-facing: the entry's deliverable, the preview and its exit status}

**Not yet applied** — a new section `## impact` after §prove:

> `checkwright impact [<version>] [--target <dir>]` answers *what does upgrading to this release change here, and what must I fix?*
>
> **The target is a package.** `--target` names an unpacked package directory: the tarball's root, or an npm install's package directory. Without it, the target is the package the running binary sits in, so `npx checkwright@<version> impact` is the short path for a release that ships the verb. A directory that holds no `payload/` with a version stamp, or no binary for this host's target under `payload/artifact/`, is refused at exit 2. `<version>`, when given, must equal the target's version stamp, else exit 2. This is a guard against previewing a package the adopter did not mean. The verb fetches nothing.
>
> **Preconditions, each refusing at exit 2:** §prove's first three, a lock carrying a `version` included, and a target version above the lock's. A target at or below the lock's version has no upgrade to preview, and the refusal names the two versions.
>
> **The scratch** is a shared clone of `HEAD` (`git clone --shared --no-checkout`, then a detached checkout of `HEAD`'s commit, with `demo`'s local identity and maintenance settings). It is placed under `GATE_SDK_IMPACT_DIR`, resolved in the consumer's tree. A drop guard removes it on every exit path that returns. A removal that fails prints the path, with a `help:` line naming it for deletion. It is a shared clone and not a linked worktree, which would register itself in the consumer's `.git/worktrees/`, and Rust runs no destructor on a signal (gate-sdk/SPEC.md §upgrade-smoke, the same ground).
>
> **The red half, by oracle.**
>
> 1. **The current battery.** The consumer's own gate binary, found as §prove finds it, runs `--run` in the clone. Its red gates are the **baseline reds**.
> 2. **Phase A.** §The upgrade contract's phase A runs in the clone, as gate-sdk/SPEC.md §upgrade-smoke runs it: the vendored kit directories are replaced with the target's `payload/` kit roots, each shell config those kits replaced is retired, and the regen runs with the target's binary. The target's binary is placed at `GATE_SDK_NATIVE_BIN`'s path in the clone. The retire and regenerate steps are the routine the upgrade smoke runs, called by both, and only the kit-root source differs: the arm extracts the roots from a git ref, and the verb takes them from the target package's `payload/`.
> 3. **Phase B.** The target's binary runs `--run` in the clone. Its red gates, minus the baseline reds, are the **upgrade reds**.
>
> The verb previews the contract, not `update`. `update` also re-runs the installers, so a gate it would clear still prints, and its fix line says so where the notes do.
>
> **The silent half, by the notes.** The notes are the target's `release-notes/` files whose `release:` lies above the lock's version and at or below the target's. They are read through the declaration holder under the running tree's `GATE_SDK_RELEASE_SECTIONS` and its aliases, as the upgrade smoke reads an archived note. A note's declaration-bearing bullet **reaches** this consumer when one of these holds:
>
> - its lead token, or a code span in its text, names a gate the consumer's registry resolves, read in the clone after phase A;
> - it names a knob the consumer sets, by the knob resolver's set origin in the consumer's tree;
> - it holds a glob-shaped code span (one carrying `*`, `?` or `[`) whose anchor class, absolute (opening `/` or `~`) or relative, is shared by an element of any knob the consumer sets.
>
> A reaching bullet whose named gates hold no upgrade red is `silent`.
>
> **The output** is one entry per change, upgrade reds first, in registry order:
>
> - `red-until-fixed <gate>`, then one indented `fix: <bullet text>` line for every bullet that names the gate, as a lead token or as a code span, newest note first and a note's bullets in its own order. A gate named by two bullets prints two fix lines, since the bullet that carries the remedy is not always the first to name the gate. Where no bullet names it, the one fix line is the gate's own first finding line, marked `(undeclared in the notes)`.
> - `silent <lead token> — <bullet text>`, once per reaching bullet whose gates hold no upgrade red.
>
> The last line of stdout is `IMPACT: <n> red-until-fixed, <m> silent — v<lock> → v<target>`. A target carrying no `release-notes/` reads no notes, and a `note:` line says the silent half is empty for that reason.
>
> **The exit status** is 0 on no `red-until-fixed`, 1 on any, and 2 for a refused precondition, a clone that could not be made, a failed `git`, a phase A step that failed, or a binary that could not be spawned. A phase that fails names itself in an `IMPACT: FAIL(env) — <cause>` line on stderr.
>
> **What it spawns:** `git`, the consumer's gate binary and the target's, as §prove spawns. Each child is spawned with stdin closed and `GIT_TERMINAL_PROMPT=0`.
>
> **Honest limits.**
>
> - It previews `HEAD`, never uncommitted work.
> - A gate red at baseline and differently red after the upgrade reads as no change.
> - The reach filter reads names and one glob class. A change conditioned on a knob's value, such as a gate reading an image only with its pinning on, reaches every consumer that names the knob, and prints `silent` where the oracle reds nothing. A change whose reach is a value shape other than the anchor class reaches no consumer by the filter, and only the oracle speaks for it.
> - A shared clone borrows the consumer's object store. A `git gc` in the consumer while the verb runs can prune an object the clone reads, which fails the run at exit 2, never a wrong verdict.
> - A run killed by a signal leaves its clone under `GATE_SDK_IMPACT_DIR`, which defaults inside the consumer's scratch directory, so the consumer's own scratch sweep reclaims it.

§The verbs' table gains the row ``| `impact` | what does upgrading to this release change here, and what must I fix? | `HEAD`, through a clone of its own, and the target package's payload and notes |``. The classifier paragraph names `impact` beside `demo` and `prove`, as a verb that writes only into a scratch repository it makes and removes, so it takes no `--dry-run`. §The upgrade contract's "Two shipped tools carry this contract" becomes three, naming the verb as the consumer's preview of phase B before it upgrades.

### (2) The couplings {mechanical} {user-facing: the entry's deliverable, the verb advertised}

**Not yet applied** — four rosters carry the new verb and its flag:

- `VERBS` gains `("--impact", impact::run)`.
- `FLAGS` gains `("--target", &["impact"])`.
- `TOP_LEVEL_FLAGS` in `native/src/main.rs` gains `--impact`.
- `installer/README.md`'s verb table gains the `impact` row, and its flag table gains the `--target` row.

The README also documents `npx checkwright@<version> impact` as the short path. `check-front-door-verbs` holds the tables to the binary through invariant A. The pending admission holds invariant B through this iteration's release.

### (3) The scratch knob {mechanical}

**Not yet applied** — gate-sdk's knob table gains `GATE_SDK_IMPACT_DIR`, a scalar whose derived default is `GATE_SDK_TMP_DIR`'s value. A relative value resolves against the repository root. gate-sdk/SPEC.md §Layout and configuration gains its bullet. The landing session declares it on the release declaration surface's Knob changes as an addition.

### (4) The fixture pair {mechanical} {user-facing: the entry's deliverable, the acceptance case}

**Not yet applied** — §The consumer smoke gains an `impact` arm. It is hermetic and fetches nothing. The consumer it installs from this tree's package registers a doctrine-kit gate and sets one knob. Each **synthetic target package** is that package copied, with its version stamp bumped past the lock's and its `release-notes/` replaced with one synthetic note:

- **red:** the target's doctrine-kit is changed so `check-doctrine-registration` reds after phase A. The build picks the change; the expected one is a `DOCTRINE.md` edit that the agent file's installed block no longer matches. The note names the gate only in two Behavior changes bullets, and carries a gates bullet for a gate the consumer does not register. The verb exits 1 and prints exactly the entry `red-until-fixed check-doctrine-registration` with two fix lines, those two bullets' texts in the note's order.
- **silent:** the same target with an unchanged `DOCTRINE.md`, whose note's Knob changes bullet names the knob the consumer sets. The verb exits 0 and prints that bullet as `silent`, with nothing for the unregistered gate.

The arm also holds the refusals: `<version>` unequal to the target's stamp, a target at the lock's version, and a target directory with no payload.

### (5) The adopter's witness {mechanical} {user-facing: the entry's deliverable, the adopter's v0.65.0 case}

**Not yet applied** — a validate-stage witness, not a registered gate.

1. It fetches two published Release tarballs and verifies each against its digest as the bootstrap does (§Verification): v0.65.0, and the newest release tag below it.
2. It installs a consumer from the older one, with doctrine-kit vendored, no substrate-parity gate registered, image pinning off and no leading-slash glob.
3. It runs the verb, built from this tree, with `--target` the unpacked v0.65.0 tarball.

The witness holds that the `red-until-fixed` set is exactly `check-doctrine-registration`, and that its entry prints both v0.65.0 Behavior bullets that name it, the `init` seeding bullet before the Gap disposition bullet that carries the remedy. The bullets for `check-gate-substrate-parity`, `check-gate-sdk-clauses` and the leading-slash glob print nothing.

**The chosen form, and why.** The published tarball is chosen because it is the artifact the adopter runs, and because the bootstrap's digest verification already exists to read it. A per-ref tag build is the fallback, used only where the validate host cannot fetch the tarball. It costs a cold `cargo build --release` (gate-sdk/SPEC.md §upgrade-smoke), and it proves a binary that was never shipped. The witness's result is recorded in the validate session's evidence, and it does not join the battery, which fetches nothing.

### (6) The shared phase A {mechanical}

**Not yet applied** — gate-sdk/SPEC.md §upgrade-smoke's phase A paragraph gains: *The retire and regenerate steps are one routine shared with `checkwright impact` (installer/SPEC.md §impact), and only the source of the kit roots differs.* `native/src/emit/upgrade_smoke.rs`' `retire_shell_configs` and `regenerate` move to a module both callers use, and the arm's behavior and output do not change.

## Producers and consumers

- **The preview's lines and status.** Producer: the verb (delta 1). Consumers: the adopter, and a CI step that gates on the exit status.
- **The scratch clone.** Producer: the verb, under `GATE_SDK_IMPACT_DIR` (deltas 1 and 3). Consumer: the two batteries and phase A. The drop guard removes it, and the consumer's scratch sweep removes it after a killed run.
- **The target package.** Producer: the packer (§The packer), or the published Release. Consumers: the verb's phase A, its phase B binary and its note read.
- **Point 2, roster-holding readers.** `VERBS` and `FLAGS`, with their crate test. `TOP_LEVEL_FLAGS` and the front-door gate's arm extractor. `installer/README.md`'s two tables (`check-front-door-verbs` invariant A). §The verbs' table. gate-sdk's knob table and its documented roster. §The consumer smoke's arm list. Probe: `git grep -n '"--prove"' -- native/src` and `grep -n "prove" installer/README.md`.
- **Point 5, narrowing.** None. A new verb and a new knob; no existing call changes verdict.
- **Fields.** The lock's `version`. The target's version stamp, `payload/` kit roots, host binary and `release-notes/`. The consumer's resolved registry and set knobs. Each battery's red gate names and first finding lines.

## Existing sections updated

Roster probe: `grep -n -e "^## prove" -e "^## The verbs" -e "Two shipped tools" -e "^## The consumer smoke" installer/SPEC.md`.

- `installer/SPEC.md`:
  - the new §impact, §The verbs' table row and classifier, and §The upgrade contract's tool count (delta 1);
  - §The consumer smoke's arm (delta 4).
- `native/src/installer/mod.rs`, `native/src/main.rs` and `installer/README.md` (delta 2).
- `gate-sdk/SPEC.md` §Layout and configuration (delta 3) and §upgrade-smoke's phase A paragraph (delta 6); `native/src/emit/upgrade_smoke.rs` (delta 6); `docs/gate-sdk/SPEC.md`, the generated mirror.
- The validate witness and its evidence row (delta 5).

## Retired spellings

- None — a new verb, flag and knob; the upgrade contract's tool count is a sentence edit, not a name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the README rows and the `help:` lines instruct, and carry no grounds.
- [ ] **Merged with no information lost** — §impact takes §prove's preconditions and clone by reference, not by restatement.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `upgrade-impact-preview` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
