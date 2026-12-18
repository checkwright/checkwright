# SPEC amendment — parallel build batches work in worktrees and land in turn

Amends `lifecycle-kit/SPEC.md`, the build stage template, the lead template and this repo's build binding for queue entry `parallel-build-batches`. The lead template lets a lead run two batches that share no surface at once, and none does, because in one checkout each batch's battery reads the other's half-made edit, one batch's producer record stops the other's commits, and both write the stamp file, the Done moves, the release declarations and the generated pages. The entry names the smallest form: one linked worktree per batch, each with its own build directory, and the shared writes made once per batch on the main checkout.

**The batch lands its own work (stage decision, not a ruling).** The entry asks whether the lead may make the shared writes. It may not: the lead writes no lifecycle state (§templates/lead.md, the stamps-authoritative invariant), and a Done move is a queue write. So the batch that did the work lands it, from the main checkout, when the lead tells it to. The lead's part is the order, which it already owns for sibling batches.

**The batch commits nothing in its worktree (stage decision, not a ruling).** gate-sdk/SPEC.md §check-crate-arms refuses a crate-source commit in a linked worktree on a cache miss, and states that refusal as the contract: such a commit lands from the main checkout. This amendment adopts that contract as it stands and does not touch §check-crate-arms. A batch carries its work as an uncommitted diff and lands it from the main checkout, so no gate that wants the shared files meets a worktree commit.

Refused:

- *The lead merging branches and making the shared writes.* It breaks the stamps-authoritative invariant, and the lead would run the battery and own the reds of work it did not author.
- *A worktree commit per batch, merged later.* `check-crate-arms` refuses it on a crate change, which nearly every unit is, and its pre-commit battery would run against a tree with no shared writes.
- *A new lock for landings.* One landing at a time is the order the lead already sets by resuming one batch at a time; a lock file would be a second producer record every git write waits on.

## What changes

### (1) The parallel batch's ritual {design-bearing} {user-facing: a build batch the lead runs beside another works in its own linked worktree and lands from the main checkout when the lead resumes it}

`lifecycle-kit/templates/stages/build.md` gains a paragraph after the foreign-adapter paragraph (**Not yet applied**):

> **Where your dispatch runs you beside a sibling build batch**, your work lives in a linked worktree of your own and lands from the main checkout in the order the lead sets.
>
> - **Enter and stamp in the main checkout,** as every session does. File gaps and surveys there too, since those tracked capture arms refuse in a linked worktree (lifecycle-kit/SPEC.md §The committed gap inbox); a gitignored capture such as your journal reaches the main checkout from either (gate-sdk/SPEC.md §The workflow directory).
> - **Add the worktree yourself,** detached at the main checkout's `HEAD` and locked with a reason naming your batch: `git worktree add --detach <path> HEAD`, then `git worktree lock --reason "<batch>" <path>`. Put it at a gitignored path your scratch sweep never reaches, as your binding names. A lock reason your harness's liveness pattern does not match reads unclassified, so a sibling's stage entry does not list it as residue.
> - **Edit, build and verify in the worktree.** It has no gate binary, so build one there first; its build directory is its own. Run the battery and the suites the work reaches there, in the foreground where they fit, since a backgrounded producer's record in the main checkout stops a sibling's landing commit. A battery member that refuses in a linked worktree by its own contract is not yet run, never red; it runs at the landing.
> - **Commit nothing in the worktree.** When the work is green there, report it ready to land, with the files it touches, and end the turn.
> - **Land when the lead resumes you.** In the main checkout, apply the worktree's diff against its base three-way onto `HEAD`, untracked files included and derived files left out. Resolve any conflict by the intent of your own deltas. Then make the shared writes: the Done moves, the release declarations, and every derived file, its projections and ceilings, regenerated from the merged tree, since a per-batch copy of one conflicts with every sibling's (context-kit/SPEC.md §The surface ratchet, *Merging*). Rebuild the gate binary, run the battery and the suites again, and commit with the only-paths form. Then unlock and remove the worktree, run the drain-entry read below, and finish your journal.

### (2) The lead orders the landings and prices the split {design-bearing} {user-facing: a lead may run build batches side by side, each in its own worktree, and resumes one ready batch at a time to land}

`lifecycle-kit/templates/lead.md` §Economics, the bullet **An intra-stage batch split is the lead's to own**, replaces its last sentence (**Not yet applied**):

> The batching *criteria* are the shared-surface rule above, unchanged. In one checkout, the lead serializes sibling batches. It may run build batches that share no file side by side, each under the build template's worktree ritual (lifecycle-kit/templates/stages/build.md). It then resumes one ready batch at a time to land, and the next only after the previous landing's completion notification. Run them side by side only where the shorter batch outlasts what the split adds to it: one gate-binary build in its worktree, one wait for the landing before it, and its own landing.

### (3) The grounds {design-bearing}

`lifecycle-kit/SPEC.md` §templates/lead.md, the list **Batching and tiering carry grounds of their own**, gains a bullet after the intra-stage split bullet (**Not yet applied**):

> - **Parallel build batches land from the main checkout, one at a time.** A worktree commit is refused on a crate change by gate-sdk/SPEC.md §check-crate-arms, whose contract is that such a commit lands from the main checkout, and the lead may make no shared write, since a Done move is a queue write. So each batch carries its work as an uncommitted diff and lands it itself when resumed. The lead's resume is the landing order, so no lock is minted. **The saving is bounded:** two batches save at most the shorter one's duration, less one worktree build, one landing wait and the landing itself, and each batch costs the lead one more resume. A conflict costs only where the cut let two batches edit one file. Generated projections never conflict, since each landing regenerates them. **Honest limits:** a sibling's backgrounded producer record in the main checkout delays a landing commit until its producer exits (guard-kit/SPEC.md §The generic ruleset, rule `git_mutation_under_producer`). A sibling's stamp commit made during a landing takes only the state file, by the only-paths form, but its entry gates read the half-applied tree.

### (4) This repo's build binding {mechanical}

`.claude/commands/build.md`'s `ritual` binding gains one sentence (**Not yet applied**): a parallel batch's worktree goes under `.claude/worktrees/<batch>`, entered and left with the harness's worktree tools; there it builds with `bash gate-sdk/bin/build-native.sh` and runs crate tests by `cargo test --release --manifest-path native/Cargo.toml`.

**Inferred, cannot run before build:** that the shell guard admits a session that entered a worktree it added itself, rather than one isolated at dispatch, writing back into the main checkout after it leaves — the case needs a session that adds its own worktree, and the queue entry's evidence measured only the isolated one. The batch that builds this unit runs it first, and a refusal is a cross-component gap for that session to resolve.

**Measured at authoring:** a cargo build whose output path is a symlink into another tree replaces the link with a new file and leaves the target unchanged, and gate-sdk/SPEC.md §build-native leaves the clone's shared hooks as placed when run in a linked worktree. So a worktree's own build touches neither the main checkout's binary nor its hooks.

## Producers and consumers

- **Producers:** the build batch, which adds, uses and removes its worktree and makes every write on the main checkout; the lead, which sets the landing order by its resumes and writes nothing.
- **Consumers:** the landing's battery and suites, which read the merged tree; a sibling's stage entry, which reads the locked worktree as unclassified (§bin/enter-stage.sh, the liveness classes); the boundary entry, which refuses while any worktree stands, so a batch reaps its own before it reports done.
- **Red on narrowing:** none. No gate, knob or grammar changes.
- **Release surface:** `.workflow/release-declarations.md` gains one `behavior` bullet: the build and lead templates add the parallel-batch ritual, and a consumer whose lead runs batches side by side adopts it.

## Existing sections updated

The roster is from `git grep -n -E "intra-stage batch split|parallelize|shared-index discipline|linked worktree"` over the tracked tree outside `docs/posts`, read for the batching passages. Two hits stand as they are: `docs/orchestration.md`'s through-line already names git's isolation as the concurrency, and the shared-index clauses of this repo's stage-session agent types still hold for every write a batch makes on the main checkout.

- `lifecycle-kit/templates/stages/build.md` — delta 1.
- `lifecycle-kit/templates/lead.md` §Economics — delta 2.
- `lifecycle-kit/SPEC.md` §templates/lead.md — delta 3.
- `.claude/commands/build.md` — delta 4.
- `.workflow/release-declarations.md` — deltas 1 and 2.
- `docs/lifecycle-kit/SPEC.md` and `docs/llms-full.txt` — delta 3, regenerated.
- `docs/footprint.md` and `docs/value.md` — deltas 1 and 2, regenerated, since the two templates are in the footprint's measured set (docs/generated-projections.md).
## Retired spellings

- None — the serialize-only clause is reworded in place, and no name is retired.

## Definition of Done

- [ ] Deltas 1 to 4 merged with no information lost; the inferred guard reading run first, and the merge carries what it returned.
- [ ] The ritual is exercised once: a worktree added, locked and built, a diff applied three-way onto the main checkout's `HEAD`, the worktree reaped, and a sibling stage entry run while it stood reading it as unclassified.
- [ ] Battery and the lifecycle-kit suite green.
- [ ] No SPEC carries a date, a version history or this unit's slug, and no kit file spells a harness's path or tool name.
- [ ] Markers gone, amendment deleted, gaps filed.
