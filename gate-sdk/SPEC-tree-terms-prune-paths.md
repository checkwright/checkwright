# SPEC amendment: tree-terms-prune-paths

Pairs `tree-terms-prune-by-path`. `check-tree-terms` prunes directories by basename only, through `GATE_SDK_PRUNE_DIRS` and `GATE_SDK_PRUNE_EXTRA_DIRS`. A consumer vendoring a kit cannot keep that kit's own lines out of its deny-term scan without pruning the vendored directory's basename everywhere in the tree, or dropping the term that names the product. A re-vendor commit therefore reds on lines the consumer never wrote. This amendment adds a knob naming directories by their path from the repository root, applied in the tip scan and the range mode.

**What the tree does today**, each bullet with the probe that settled it:

- The gate's per-path filter is `walk::path_pruned(path, &prune) || exempt`, which matches a prune name as a whole path component anywhere. Probe: `grep -n path_pruned native/src/gates/tree_terms.rs native/src/walk.rs`.
- Both modes call that one filter. The tip scan lists the tracked files through `listing::tracked`, and the range mode reads one `git diff-tree` per commit, unquoting C-quoted paths before the filter. Probe: gate-sdk/SPEC.md §check-tree-terms, *The reader is one spawn per commit*, and `grep -n "listing::tracked" native/src/gates/tree_terms.rs`.
- The gate walks no directory itself. The find walk and the glob walk that `walk-non-utf8-pruned-find` repairs (`walk_pruned`, `expand_entries`) are not its corpus. Probe: `grep -n "walk::" native/src/gates/tree_terms.rs` lists no walk call.
- A case dir is not its own repository: inside one, the tracked listing is the outer index's, relative to the case dir. Probe: §check-tree-terms, *A case dir is not its own repository*.

## What changes

### (1) The path prune {design-bearing} {user-facing: the entry's deliverable, a knob naming directories by repository path, applied in the tip scan and the range mode}

**Not yet applied** — §check-tree-terms' *Two skips keep it off its own scaffolding* paragraph gains, after its prune-dirs sentence:

> `GATE_SDK_TREE_TERMS_PRUNE_PATHS` names directories by path from the repository root, whitespace-separated, such as `vendor/gate-sdk`. A file under one is skipped in both modes. It serves a consumer that vendors a tree whose own text spells a term the consumer denies, where pruning the basename would also hide every other directory of that name. A value holds no leading `/`, no `.` or `..` component and no glob character (`*`, `?`, `[`), and one trailing `/` is ignored. Any other value refuses at exit 2, naming the knob, before any file is read. The match is a path prefix ending on a component boundary, against the path the gate's listing yields, which is the root-relative path in every run from the repository root.

§check-tree-terms' *Cheap filter, then match* paragraph's filter list is rephrased: *A fork-free per-path filter runs first, over prune dirs, the pruned paths, the self-exempt paths, an id's scope (§check-commit-msg) and the regular-file test.* The three narrowings, by basename, by path and by an id's scope, are applied in that order by that one function, so the tip scan and the range mode cannot disagree on a path.

- **Why a separate knob and not a path form of the prune set.** `GATE_SDK_PRUNE_DIRS` is read by every crate walk and by the shell walk adapters, which match basenames. Allowing a path in it would give one value two meanings, depending on the walk reading it.
- **Why this gate alone.** It is the gate whose corpus holds a vendored kit's prose against a consumer's private terms. A wider reader would be filed on its own evidence.

### (2) The knob row {mechanical}

**Not yet applied** — gate-sdk's table gains `GATE_SDK_TREE_TERMS_PRUNE_PATHS`, a whitespace list defaulting to empty. §Layout and configuration's knob list gains its bullet after `GATE_SDK_PRUNE_EXTRA_DIRS`: *`GATE_SDK_TREE_TERMS_PRUNE_PATHS` (default empty): space-separated directory paths from the repository root that §check-tree-terms skips in both its modes; unlike the two basename sets, no other walk reads it.* The gate declares the name in its row list. It takes no `couples=` token, since a knob that narrows a corpus is never one (§The `# graph:` manifest, the walk rule).

## Producers and consumers

- **The knob.** Producer: a consumer's knob file, set to the directories it vendors. Consumer: `check-tree-terms`' per-path filter, read once per run, in the tip scan and in each commit of the range mode (delta 1).
- **Point 2, roster-holding readers.** gate-sdk's knob table and the gate's row list (delta 2). Probe: `git grep -n -l GATE_SDK_PRUNE_EXTRA_DIRS` over the tracked tree, read for rosters.
- **Point 5, narrowing.** The corpus narrows for a consumer that sets the knob. The red condition is unchanged for every path outside the named directories: a line matching a pattern or term. A term inside a pruned path is no longer seen, which is the knob's purpose. A value that cannot name a directory refuses at exit 2, so a typo never silently prunes nothing. No existing consumer sets it.
- **Fields.** Each value, read by the filter.

## Existing sections updated

Roster probe: `git grep -n -e "PRUNE_EXTRA_DIRS" -e "Cheap filter" -- gate-sdk/SPEC.md`.

- `gate-sdk/SPEC.md` §check-tree-terms — the knob sentence and the rephrased filter list (delta 1).
- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 2).
- `gate-sdk/gate-tests/check-tree-terms/good/` — its knob file names a directory inside the case that holds a term, clean by pruning, beside a same-named directory elsewhere in the case that holds none (delta 1). `commit-msg-range.test.sh` — a commit adding a term under a pruned path stays clean, and the same term outside it reds (delta 1). `check-tree-terms.test.sh` — a value with a leading `/`, a `..` component and a glob character, each refused at exit 2 (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- `over prune dirs, the self-exempt paths and the regular-file test` — the filter list gains the pruned paths and the scope (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — no new instruction surface.
- [ ] **Merged with no information lost** — the filter list is rephrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `tree-terms-prune-by-path` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
