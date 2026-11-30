# SPEC amendment: init-source-tree-refusal

Pairs `init-source-tree-refusal`. `init` vendors the payload's kit directories over the work tree it runs in, and the payload is assembled from a Checkwright source tree's own kit roots. Run inside a source tree, a packaged `init` overwrites the kits it was built from with their withheld copies, and adds what the source never tracked. A published `init` run in this repo's checkout by a directory change that did not carry rewrote 22 tracked kit files and added 17 before failing. None of the four preconditions refuses that target. This amendment adds a fifth: a work tree that is a Checkwright source tree is refused before any write, and the remedy names a scratch repository.

**What the tree does today**, each bullet with the probe that settled it:

- `init` checks the work tree, then the clean worktree and the identity, then the package's stamps and `doctor`, and refuses nothing about the tree's own content (`grep -n 'fn vendor' -A40 native/src/installer/init.rs`).
- The payload's kit roster is its directories less the reserved artifact directory (`grep -n 'pub fn payload_kits' -A8 native/src/installer/profile.rs`).
- No vendored kit root carries a `SPEC.md`: the withholding arm asserts it on every profile (installer/SPEC.md §The consumer smoke, step 5).
- A source checkout running its own built binary meets the no-payload refusal first, so the case is a packaged binary run inside a source tree (installer/SPEC.md §The install boundary; §demo, "Run from a source checkout").
- `update` is `init` with one added precondition, so it reaches the same checks (`grep -n 'init::run' native/src/installer/update.rs`).

## What changes

### (1) The fifth precondition {design-bearing} {user-facing: the entry's deliverable — a fifth `init` precondition refusing a Checkwright source tree before any write, naming a scratch repository as the remedy}

**Not yet applied** — installer/SPEC.md §init's "**Four preconditions, each refusing rather than warning**" becomes "**Five preconditions**", and a bullet follows the work-tree bullet:

> - **The work tree is not a Checkwright source tree.** `init` vendors the payload over the kit directories it names, and a source tree is where a payload is assembled from, so an install there overwrites the kits the package was built from. A work tree is one when all three marks hold: some directory the payload's kit roster names holds a `SPEC.md` at the toplevel, the toplevel holds `native/Cargo.toml`, and that manifest's `[package]` `name` is the one the running binary was built under, the crate's own package name read at build time, never a literal. The refusal is `the work tree is a Checkwright source tree` at exit 2, before any write. Its help names the remedy, running `init` in a scratch repository, and the build path a checkout has. The roster is the payload's whole one, whatever the selection, so no flag reaches past the check: `--dry-run`, `--force`, `--no-commit`, `--personal` and a profile or kit selection are refused alike.

The grounds, as a bullet list under the bullet:

- **Why these three marks.** A vendored kit root never carries a `SPEC.md` under the default withheld shape, which the withholding arm asserts, so a kit-named directory holding one was not written by `init`. The crate at `native/` is the source tree's second mark, and its package name the third: the binary is built from that crate, so a tree whose `native/` crate bears that name is the tree the package came from. A consumer's own `native/` crate bears another name, so it never matches, whatever kit directories beside it hold.
- **The limit of the marks.** A publisher that sets `GATE_SDK_PAYLOAD_WITHHOLD` empty (gate-sdk/SPEC.md §Layout and configuration) ships a `SPEC.md` in each kit root, and a kit directory a consumer copied by hand carries its own (§Vendoring without the installer). Neither is refused unless the tree also holds a crate of the binary's own package name, so the refusal is confined to a source tree and a fork that keeps the crate's name, which installs from a scratch repository's clone or not at all.
- **Why the whole roster.** A selection naming no kit the source tree holds would install beside it, but the tree is still the package's source, and the next run with a wider selection would overwrite it. The refusal is about the tree, so the selection does not move it.
- **Why no valve.** No install into a source tree is correct: the kits there are the source, and the payload is a lossy copy of them. A contributor who wants to watch `init` work runs it in a scratch repository, which the help names. `--force` keeps its one meaning.
- **Why exit 2.** The request is refused as given, and the tree was not judged: it is the class of a run outside a work tree.
- **Why after the work-tree check.** The marks are read at the toplevel, which the work-tree check finds. Before the clean check, so a source tree with work in progress is told what it is, not that it is dirty.

### (2) The refusal list and the comment {mechanical}

**Not yet applied** —

- §update's refusal list "(not a git work tree, a repository git refuses, …)" gains "a Checkwright source tree" after "not a git work tree".
- `native/src/installer/init.rs`' `vendor` checks the marks immediately after `required_root` and before the personal-mode read, and its `spec:` comment on the four preconditions says five.

### (3) The cases {design-bearing}

**Not yet applied** — installer/SPEC.md §The consumer smoke gains an arm, a new paragraph before **The upgrade arm**:

> **The source-tree arm** holds §init's source-tree precondition on a fresh consumer at the lattice minimum. It plants a `SPEC.md` in the directory of one kit the payload names, not one the minimum selects, and a `native/Cargo.toml` naming the binary's own package, and commits them. Each step is a named failure. `init` and `init --dry-run` each exit 2 naming the source tree, with the tree object, the porcelain and `HEAD` unchanged. With the crate's name changed and committed, `init --dry-run` exits 0, as it does with the crate removed, so the refusal takes all three marks.

A crate test in `native/src/installer/init.rs` holds the predicate: all three marks refuse, any two alone do not, and a `SPEC.md` in a directory the roster does not name does not. A Rust consumer holding a `native/Cargo.toml` of another package name beside a kit directory holding a `SPEC.md` passes.

## Producers and consumers

- **The source-tree check.** Producer: `vendor`, after the work-tree check, reading the payload's kit roster and the toplevel (delta 1). The enabling configuration is none: the marks are the tree's own, and a source tree has all three. Consumers: the refusal and its exit.
- **`the work tree is a Checkwright source tree`.** Producer: the check (delta 1). Consumers: the operator reading the refusal, under `init` or `update`, each through `init`'s refusal shape and prefix (§update). The new bullet states its exit and update's refusal list names it (deltas 1 and 2). §doctor's exit paragraph is not a reader: `doctor` never reaches `vendor`, so its exit-2 list is unchanged.
- **Point 2, roster-holding readers.** The precondition count and its bullets, update's refusal list and `vendor`'s comment (deltas 1 and 2). Roster probe: `git grep -n -i -e 'four preconditions' -e 'outside a git work tree' -e 'not a git work tree, a repository'` over the tracked tree less `docs/posts/`.
- **Point 5, narrowing.** The check narrows `init`'s accepted targets: a tree with all three marks, which installed, is refused. Its red condition is a tree carrying all three without being the source, a fork keeping the crate's name, which delta 1's grounds weigh. No smoke arm installs into a tree with all three, since every consumer is fresh (`git grep -n 'Cargo.toml' -- native/src/emit/installer_smoke`, empty before build), so no existing arm reds.
- **Point 6, every member.** The obligation ranges over every run reaching `vendor`, `init` and `update` under every flag, which is why the check sits ahead of every flag's branch (delta 1). `--user` reaches no `vendor` and installs into no repository (§The user install), so it is outside the range.

## Existing sections updated

Roster probe: `git grep -n -l -i -e 'four preconditions' -e 'outside a git work tree' -e 'not a git work tree, a repository'` over the tracked tree, less `docs/posts/`.

- installer/SPEC.md §init — the count and the new bullet (delta 1).
- installer/SPEC.md §doctor — the "Two further exit statuses" paragraph, unchanged: the check sits in `init`'s `vendor`, which `doctor` never calls. <!-- update-target-exempt: a different verb's exit list -->
- installer/SPEC.md §update — the refusal list (delta 2).
- installer/SPEC.md §The consumer smoke — the source-tree arm (delta 3).
- native/src/installer/init.rs — the check, its comment and the crate test (deltas 1, 2 and 3).
- native/src/emit/installer_smoke/ — the arm's driver code (delta 3).
- queue-kit/SPEC.md — unchanged: its phrase is its own verb's work-tree refusal. <!-- update-target-exempt: a different verb's refusal -->
- docs/installer/SPEC.md — the generated mirror (all deltas).
- docs/queue-kit/SPEC.md — unchanged, as its source is. <!-- update-target-exempt: mirrors an unchanged source -->

## Retired spellings

- None — the change adds a precondition and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal's help carries the remedy, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the consumer smoke's source-tree arm green on its legs, and a packed `init --dry-run` run inside a scratch clone of this repo exits 2 with the source-tree refusal and leaves the clone's status unchanged.
- [ ] **Entry moved** — `init-source-tree-refusal` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
