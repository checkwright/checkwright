# SPEC amendment: installer-seed-opt-out

Pairs `installer-seed-opt-out`. A create-once seed has no opt-out, and deleting one does not stick: `init` writes each create-once surface whenever it is absent, so the next `update` writes back a seed the adopter removed. The CI workflow is the sharpest case, seeded whenever the package names a GitHub repository, though nothing runs it in a tree with no remote on GitHub. This amendment adds a recorded decline, `--without-seed <path>`, kept in the lock's selection so every later run honours it, and keys the CI seed on a remote of the tree on the package repository's host.

**What the tree does today**, each bullet with the probe that settled it:

- The create-once surfaces are the queue file, the agent file, the evidence manifests, the workflow-state file and the CI workflow, each written only when absent, and a deleted one is re-seeded (installer/SPEC.md §What init seeds, the create-once bullet; `grep -n 'fn seed_absent' -A12 native/src/installer/recipe.rs`).
- The queue file is seeded whenever a selected kit needs it, canon-kit among them (`grep -n 'fn needs_queue' -A6 native/src/installer/recipe.rs`).
- The CI workflow's only conditions are a non-personal install, an absent file and a package `repository` that is a GitHub URL with a stamped `commit`; no remote of the tree is read (`grep -n 'workflow::PATH' native/src/installer/init.rs`; `grep -rn 'get-regexp\|remote\.' native/src/installer`, empty).
- The recorded selection is the lock's `selection` object of four arrays, re-applied by a run passing no selection flag, replaced whole by one passing any, cleared by `--no-selection`, and a reader ignores an array it does not name (installer/SPEC.md §The manifest; `grep -n 'fn from_lists' -A12 native/src/installer/selection.rs`).
- doctrine-kit's agent-file block is written on every run, so the agent file is created by that write whether or not its create-once seed runs (`grep -n 'install_in' native/src/installer/recipe.rs`).
- Every smoke consumer is a fresh repository with no remote (`grep -n 'fn consumer' -A16 native/src/emit/installer_smoke/consumer.rs`).

## What changes

### (1) The declined seed {design-bearing} {user-facing: the entry's deliverable — a declined seed recorded where `update` reads it, which `init` and `update` skip}

**Not yet applied** — installer/SPEC.md §Selecting kits and gates' opening paragraph gains a fifth flag after `--without-gate`:

> `--without-seed <path>` declines a create-once seed (§What init seeds): `init` never writes it. It repeats and takes the `=` form like the others.

A paragraph follows **The composition**:

> **A declined seed.** The declinable paths are the create-once surfaces less the agent file, whose span doctrine-kit writes on every run: the queue file, the evidence manifests, the workflow-state file and the CI workflow. The roster is derived from the create-once paths of the seed plans over the whole payload, the paths a plan names without a source copy to place, so the every-run `msg-patterns.list` is no member, and it is never listed a second time, so `--without-seed` accepts a path the selected set does not seed and records it, as `--without-gate` records a member the derived registry does not carry. A declined path is not written on any run while the selection records it. A file already there is left alone, since `init` never deletes: the decline stops the next write, and removing the file is yours. The report and the `--dry-run` plan each print `init: <path> not seeded — declined by the selection.` A declined path gets no new `files` row, and a row it carries leaves when the file leaves the tree (§The manifest).

The grounds, as a bullet list under the paragraph:

- **Why a flag, not a deleted file.** Reading a deletion as a decline would make an accidental delete stick silently, and it would change what `diff` reports as missing. A recorded decline is a choice the adopter made and can read back.
- **Why the lock.** The lock is what `init` reads before it plans, and the selection already carries the re-apply, replace and clear contract a decline needs. A knob would be read by nothing in the battery and put an installer choice in a kit's seam.
- **Why not the agent file.** doctrine-kit's block writes the file whenever that kit is selected, so declining its seed would decline nothing.

**Honest limits**, a sentence after the grounds: a declined seed that a registered gate reads reds that gate, so the remedy for a queue a lifecycle-kit gate reads is to drop the gate or the kit, not the seed. A release built before this ignores the array and records a selection without it, so a run of that release re-seeds once.

§Selecting kits and gates' refusal list gains a bullet:

> - a `--without-seed` naming a path outside the declinable roster, the help naming the roster;

### (2) The manifest's fifth array {mechanical}

**Not yet applied** — installer/SPEC.md §The manifest: the `selection` row reads "the kits, gates and seeds added to or removed from the profile"; the additive-key bullet reads "`selection`, an object of up to five arrays, `with-kits`, `without-kits`, `with-gates`, `without-gates` and `without-seeds`". The selection's `summary`, which `doctor` reports, prints the declined seeds as `--without-seed` beside the kits and gates. `native/src/installer/selection.rs` gains the constant, the field, its entry in `lists()` and `from_lists()`, and the refusal; `native/src/installer/mod.rs`' `FLAGS` gains `("--without-seed", &["init", "update"])`, `init.rs`' operand table and `USAGE` and `update.rs`' `USAGE` gain the flag, and `installer/README.md`'s flag table its row, `decline this create-once seed; repeats`. §update's forwarded flags need no edit, since `update` forwards every `init` flag.

### (3) The CI seed's remote condition {design-bearing} {user-facing: the entry's deliverable — the workflow seed keyed on a GitHub remote, never written in a tree with none}

**Not yet applied** — installer/SPEC.md §What init seeds: "**The CI workflow is seeded when the package names a GitHub repository.**" becomes "**The CI workflow is seeded when the package names a GitHub repository and a remote of the tree is on GitHub.**" A paragraph follows the bullet list:

> A remote is on GitHub when the host of its URL, as git's configuration records it (`git config --get-regexp` over `remote.<name>.url`), is the host of the package's `repository`. A tree with no such remote seeds nothing and says so, `init: .github/workflows/gates.yml not seeded — no remote of this repository is on <host>.`, so a re-run after a GitHub remote is added seeds it. The host reader is the crate's one (`native/src/remote_host.rs`), shared with the update notice's scope (§The update notice): a URL's host is what follows `scheme://` and any `user@`, up to a port or path, or, in the scp form `[user@]host:path` with no `/` before the first `:`, what precedes the `:`, unless that is a single letter, which is a Windows drive as git reads it. A local path, a Windows drive and `file://` have none, and hosts compare case-insensitively.

The honest-limit sentence "A tree hosted elsewhere carries a file nothing runs, and deleting it does not stick, since a deleted create-once seed is re-seeded." becomes: "A remote's URL is read as configured, so an `insteadOf` rewrite or an ssh host alias reads as another host and seeds nothing; the line says why, and `--without-seed` declines the file where the condition seeds one you do not want."

### (4) The cases {design-bearing}

**Not yet applied** — installer/SPEC.md §The consumer smoke:

- Every scratch consumer gains a remote named `origin` at the packed `repository` URL, fetched from nowhere, so the seed arm's every-profile workflow keeps its premise. A remote with no fetch reaches no network, and every scrubbed spawn's update check names the scratch upstream (§The consumer smoke, the upstream scrub).
- A new paragraph after the seed arm:

> **The seed opt-out arm** holds §Selecting kits and gates' declined seed on a fresh consumer at the lattice minimum. Each step is a named failure. `init` seeds the workflow. The arm removes it with `git rm` and commits. `update --without-seed .github/workflows/gates.yml --dry-run` names it declined. `update --without-seed .github/workflows/gates.yml` leaves it absent, records it in the manifest's `selection` and records no `files` row for it. A bare `update` leaves it absent and the tree object unchanged. `--without-seed TASK-QUEUE.md.bak`, a path outside the roster, exits 2 and writes nothing. A second consumer with its remote removed runs `init`, which writes no workflow and prints the no-remote line; with the remote added back, `update` seeds it.

A crate test in `native/src/remote_host.rs` holds the host reader over each spelling above, a drive path included, and one in `native/src/installer/selection.rs` holds the declinable roster equal to the create-once surfaces less the agent file.

## Producers and consumers

- **`--without-seed <path>`.** Producer: the adopter's command line, under `init` or `update` (delta 1). Consumers: the selection parser and its refusal, the seed writers in `init` and `recipe::seed`, which skip a declined path, the plan and report lines, and the lock writer (deltas 1 and 2).
- **`selection.without-seeds`.** Producer: the lock writer (delta 2). Consumers: `init`'s selection read on a run passing no selection flag, `doctor`'s selection report, and the seed opt-out arm (deltas 2 and 4). An older release's reader ignores it (§The manifest, the additive-key rule).
- **The declinable roster.** Producer: the seed plans over the whole payload, plus the queue file and the CI workflow's path (delta 1). Consumers: the refusal and its help, and the crate test (deltas 1 and 4).
- **The remote's host.** Producer: the crate's host reader over git's configured remote URLs (delta 3). Consumers: the CI seed's condition and its line, and the update notice's scope (the `update-check-private-origin` amendment, which names this reader).
- **Point 2, roster-holding readers.** The selection flag list and refusal list, the manifest's `selection` row and its array count, `FLAGS` and the README's flag table, the create-once bullet, the CI workflow paragraph and its honest limit, the docs pages that state the seed (deltas 1, 2 and 3). Roster probe: `git grep -n -i -e 'four arrays' -e 'create-once' -e 're-seeded' -e 'gates.yml' -e 'without-gate' -- installer docs/install.md docs/maintenance.md gate-sdk/templates/adopt.md native/src/installer`.
- **Point 5, narrowing.** The remote condition narrows where the workflow is written: a tree with no remote on the package's host, which got the file, gets none. Its red is every smoke arm reading the workflow from a consumer with no remote, the seed arm and the tamper-range step of the `install-commit-tamper-range` amendment among them, which the consumer's `origin` remote keeps green (delta 4). `init`'s commit, `diff`, `uninstall` and `prove` read the workflow by its existence, so none reds on its absence (`grep -n 'workflow::PATH' native/src/installer/prove.rs`).
- **Point 6, every member.** The decline ranges over every declinable path on every run reaching the seed writers, `init` and `update` under every flag, `--personal` and `--dry-run` included; the plan prints the decline through the same code. `--user` seeds nothing and is outside the range.

## Existing sections updated

Roster probe: `git grep -n -l -i -e 'four arrays' -e 'create-once' -e 're-seeded' -e 'without-gate' -e 'commits .github/workflows/gates.yml'` over the tracked tree, less `docs/posts/`.

- `installer/SPEC.md` §Selecting kits and gates — the flag, the declined-seed paragraph and the refusal (delta 1).
- `installer/SPEC.md` §What init seeds — the create-once bullet names the decline beside the re-seed, and the CI workflow paragraph (deltas 1 and 3).
- `installer/SPEC.md` §The manifest — the `selection` row and the additive-key bullet (delta 2).
- `installer/SPEC.md` §The consumer smoke — the consumer's remote and the seed opt-out arm (delta 4).
- `installer/README.md` — the flag table row, and the init paragraph's "and a CI workflow" qualified by the remote (deltas 2 and 3).
- `docs/install.md` — the "Choosing kits and gates" paragraph names `--without-seed` (delta 1).
- `docs/maintenance.md` — "`init` also commits `.github/workflows/gates.yml`" names the GitHub-remote condition (delta 3).
- `gate-sdk/templates/adopt.md` — unchanged: its selection line is about gates. <!-- update-target-exempt: names gate removal only -->
- `native/src/installer/selection.rs` — the array, its summary, the roster and the refusal (deltas 1 and 2).
- `native/src/installer/mod.rs` — the `FLAGS` row (delta 2).
- `native/src/installer/recipe.rs` — the seed writers skip a declined path (delta 1).
- `native/src/installer/init.rs` — the operand table and `USAGE`, the queue and CI seeds' skip, the remote condition and the lines (deltas 1, 2 and 3).
- `native/src/installer/update.rs` — the `USAGE` line (delta 2).
- `native/src/remote_host.rs` — the host reader and its test (delta 3).
- `native/src/emit/installer_smoke/` — the consumer's remote and the arm's driver (delta 4).
- `docs/installer/SPEC.md` — the generated mirror (all deltas).
- `docs/installer/README.md` — the generated mirror (deltas 2 and 3).

## Retired spellings

- `**The CI workflow is seeded when the package names a GitHub repository.**` — the CI condition's old lead sentence (delta 3).
- `deleting it does not stick` — the honest limit the decline retires (delta 3).
- `an object of up to four arrays` — the selection's count (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal's help and the not-seeded lines carry the remedy, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the consumer smoke's seed opt-out arm green on its legs, and a packed `update --without-seed .github/workflows/gates.yml` in a scratch consumer leaves a deleted workflow absent across a second bare `update`.
- [ ] **Entry moved** — `installer-seed-opt-out` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
