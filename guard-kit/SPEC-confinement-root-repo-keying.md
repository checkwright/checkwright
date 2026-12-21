# SPEC amendment: a declared confinement root keys its main checkout to its own repository

Amends `guard-kit/SPEC.md` §The declared confinement root, §Layout and configuration (`GUARD_KIT_SCRATCH_DIRS`) and §Testing, for queue entry `confinement-root-repo-keying`. `host::confinement_for` keys a declared root's main checkout to the repository holding the payload's working directory. A child working from a tooling repository and declared into a work repository is then unconfined in the work repository, while the tooling repository's main checkout is held. The evidence is the survey record's scope block for this iteration, whose witness held at this stage.

**The ruled shape, kept.** The main checkout is the declared root's own repository's main working tree, `main_working_tree_in(root)`, falling back to the payload's working directory's and then the hook's. Cases: a root in a separate repository; a work-repository worktree placed under the tooling repository's ignored directory, keyed to the work repository; a tooling-repository worktree, keyed to the tooling repository. The section's keying sentence is amended. Exempting paths inside a nested separate repository is declined: it would make one an unconfined escape for a child declared elsewhere.

**A folded gap, ruled by the lead.** Gap `confinement-slug-args`, filed in this spec stage, is folded into this unit by the lead's decision. Under a declared root rule `worktree_confinement` reads a slashed argument that names no file as a relative path: a hosting repository slug `OWNER/REPO` given to a tool verb is refused as reaching the main checkout. The lead's ruling sets the remedy's shape. Reading a slashed word as a path only where it exists is declined, because it would admit a write to a new path. Instead, the consumer binds, per program, which positions or flags carry a non-path value, in the keyed-knob shape `GUARD_KIT_RO_FORMS` takes, read by rule `worktree_confinement`. The default is empty, so today's verdicts are unchanged, and the corrective names the knob. Delta 5 carries it. The interim route stays lawful: `env -C <root> <tool> …` moves a relative word under the root.

**Stage decisions, inside the ruled envelope:**

- *The scratch homes stay with the payload's working directory's repository.* `Host::scratch_homes` reads `confinement().main`, so keying the main moves where the guard reads producer records and where a declared child's journal is exempt. A child declared from the tooling repository writes its records and journal where its dispatcher reads them, in the repository it works from, so the homes keep today's key rather than following the new one. Where `project-designation` lands its scratch-directory consumer, the designated project's scratch directory replaces this key, and that amendment says so.
- *A root that does not exist falls back.* `main_working_tree_in` asks git from the root, and git answers nothing for a missing directory, so the payload's working directory keys it, as today. A dispatcher declaring a root it has not yet created is confined as before the change: git refuses a missing `-C` directory at exit 128 (probed at authoring), and a unit case pins the fallback.

## What changes

### (1) The main checkout is keyed to the declared root's repository {design-bearing} {user-facing: keying to the root's own repository with the two fallbacks is the lead's decision on the queue entry}

`guard-kit/SPEC.md` §The declared confinement root, the **A declared root** bullet's keying sentences are replaced by (**Not yet applied**):

> - **A declared root** gives the own root. The main checkout is the main working tree of the repository holding the root, so a root in another repository than the session's confines the child to that repository's tree. Where git answers no repository for the root, it is the repository holding the payload's working directory, then the hook's own where the payload names none or no repository holds it. It applies whatever the child's working directory is, which covers a child working in the main checkout itself.

The bullet's sentences on how git answers the main working tree for each layout, and its honest limit, are kept.

In `native/src/guard/host.rs`, `confinement_for`'s `Declared` arm keys the main to `walk::main_working_tree_in(root)`, then `main_working_tree_in(here)`, then `walk::main_working_tree()`. The `Malformed` and `Unread` arms keep `here`'s key, having no root to read. Unit cases beside the existing ones in `host.rs`' tests, each over scratch repositories:

- a root in a separate repository keys to that repository's main working tree;
- a linked worktree of a work repository placed under the tooling repository's ignored directory keys to the work repository;
- a linked worktree of the tooling repository keys to the tooling repository;
- a root naming no directory keys to the payload's working directory's repository.

### (2) The scratch homes keep the working directory's key {design-bearing}

`guard-kit/SPEC.md` §Layout and configuration, `GUARD_KIT_SCRATCH_DIRS`' sentence "Under a declared confinement root it resolves there too" is replaced by (**Not yet applied**):

> Under a declared confinement root it resolves against the main checkout of the repository holding the payload's working directory, where the child's dispatcher reads its records, even where the root's repository is another.

In `native/src/guard/host.rs`, `scratch_homes` reads the main working tree of the payload's working directory's repository under a declared root, the value `confinement().main` held before delta 1, rather than the keyed main. `write-confinement-guard` builds its homes from `conf.main` directly (`homes_under` in `native/src/hook/write_confinement.rs`), so it takes the same key from the confinement rather than from the keyed main, and rule `worktree_confinement`'s scratch exemption reads `scratch_homes` already.

### (3) The working directory's main checkout stays held {design-bearing} {user-facing: holding both main checkouts where they differ is the lead's ruling on this stage's question, the safe direction}

`guard-kit/SPEC.md` §The declared confinement root, after the replaced keying sentences (**Not yet applied**):

> Where the root's repository is another than the one holding the payload's working directory, the latter's main checkout is held too, outside its scratch dir, so a child declared into a work repository cannot write the tooling repository it works from.

In `native/src/guard/host.rs`, `Confinement` carries the second main where it differs, and `Confinement::reaches` tests both. Its readers take it through `reaches` and the homes, found by `grep -rn "confinement()\|\.main\b" native/src/guard native/src/hook/write_confinement.rs`: `write-confinement-guard` (`native/src/hook/write_confinement.rs`) and rule `worktree_confinement`'s reads in `native/src/guard/rules/reach.rs`.

### (4) The confinement suites hold the cases {mechanical}

`guard-kit/gate-tests/write-confinement-guard.test.sh` gains the three layout cases as end-to-end rows, a declared child's write into the root's repository outside its own root blocked and into its own root allowed (**Not yet applied**). `guard-kit/SPEC.md` §Testing's paragraph on that suite names them.

### (5) A consumer declares a program's non-path arguments {design-bearing} {user-facing: a consumer-bound per-program declaration, empty by default and named by the corrective, is the lead's ruling on gap `confinement-slug-args`}

`guard-kit/SPEC.md` §Layout and configuration gains a knob row after `GUARD_KIT_RO_FORMS`' (**Not yet applied**):

> - `GUARD_KIT_NONPATH_ARGS` — keyed knob mapping a program to the arguments it takes that name no file, one `GUARD_KIT_NONPATH_ARGS[<program>] = <declaration>` line each; default empty, which reads every slashed word as a path, as before the knob. Its one reader is rule `worktree_confinement`'s test under a declared root. **Keyed on `GUARD_KIT_BREADTH_DECLARED`'s ground**: the key is a program name held verbatim and unique by construction.

`guard-kit/SPEC.md` §The rule roster, rule `worktree_confinement`, after the **A relative word is read only in two shapes** paragraph (**Not yet applied**):

> **A consumer declares a program's non-path arguments**, since a slashed word that names no file, a hosting repository slug given to a tool verb, is otherwise read as a path. `GUARD_KIT_NONPATH_ARGS[<program>]` is keyed on the segment's command word, its value off the word read compared whole, as rule `ro_pipeline` compares a roster member. Its declaration is space-separated tokens, each decidable from its own shape:
> - `--long` — the word after a standalone `--long`, and the value of `--long=…`. Matched exactly, never as an abbreviation, since a prefix would widen what the declaration waives.
> - `-x`, one letter — the word after a standalone `-x`.
> - `-word`, a dash and two or more letters — the word after that exact word.
> - `pos:N` — the `N`th word after the command word that is not `-`-led, counted only where no `-`-led word precedes it, since an option's value would shift the count.
>
> A declared word is not read in the slashed shape. A `..` form or a rooted word in a declared position is read as before, so a declaration can waive only the reading a slug meets. A token of no listed shape waives nothing, so a malformed declaration costs a refusal and never a hole, as an invalid `pos:N` withholds in rule `ro_pipeline`. **Honest limit:** the declaration is the consumer's claim. A program whose declared position takes a relative path in some invocation writes there unrefused, the same trust rule `ro_pipeline` places in a roster declaration.

The declared refusal's corrective, after its sentence on slashed refs, names the knob (**Not yet applied**): a tool argument that is no path, such as a repository slug, the project declares with a `GUARD_KIT_NONPATH_ARGS[<program>]` line naming its position or flag. The **Honest limits** bullet on a slashed word that names no file gains the same route.

`native/src/knobs/guard_kit.rs` gains the keyed row, `native/src/guard/host.rs` loads it beside `ro_forms`, and `native/src/guard/rules/reach.rs`' `path_candidates` carries each word's program and its preceding word, so `worktree_refuses` skips the slashed reading of a declared word. `guard-kit/templates/guard-config.knobs` gains a commented example line, a generic program and flag. `guard-kit/gate-tests/worktree-confinement.test.sh`, the declared-root cases, gains rows under a sandbox knob file:

- passing: a slug after a declared `--repo`, in both spellings, and a slug at a declared `pos:N`;
- blocked: the same slug with the knob empty, a slug at the declared position behind an option word, a `../` word at a declared position, and a slug under a declaration whose one token has no listed shape.

`guard-kit/SPEC.md` §Testing's declared-root cases name them.

## Producers and consumers

- **The keyed main** (changed value). Producer: a dispatch prompt's `confinement-root:` line, which a consumer's dispatcher writes; no knob enables it. Consumers: `Confinement::reaches` and `write-confinement-guard`'s block, rule `worktree_confinement` (delta 1).
- **The scratch homes' key** (delta 2). Consumers: `live_runs`, rule `bounded_wait`'s arm (B), rule `background_no_record`'s corrective, and the scratch exemption of both confinement readers, found by `grep -rn "scratch_homes()" native/src`, and `write-confinement-guard`'s own `homes_under` call.
- **The second held main** (delta 3). Consumers: `Confinement::reaches`, through which both confinement readers decide.
- **`GUARD_KIT_NONPATH_ARGS`** (new knob, delta 5). Producer: the consumer's guard-kit knob file; default empty, so nothing is waived until a consumer binds a program. Consumer: rule `worktree_confinement`'s test, and through it every grant taking that test as a predicate. Roster-holding readers of the knob family: `native/src/knobs/guard_kit.rs`' table and `native/src/guard/host.rs`' knob list, found by `git grep -n "GUARD_KIT_RO_FORMS" native/src`, and the README's knob pointer, `--emit knob-roster`, which reads the table.
- **Point 5, narrowing.** A declared child's writable corpus narrows in the root's repository and, under delta 3, keeps the working directory's repository held. A child whose root and working directory share a repository meets no change, which the existing cases hold. Delta 5 widens only under a consumer's binding: a declared program's declared arguments leave the slashed reading, and with the knob empty every verdict is today's.

## Existing sections updated

- `guard-kit/SPEC.md` §The declared confinement root — the keying sentences (delta 1) and the second held main (delta 3).
- `guard-kit/SPEC.md` §Layout and configuration — `GUARD_KIT_SCRATCH_DIRS`' declared-root sentence (delta 2) and the `GUARD_KIT_NONPATH_ARGS` row (delta 5).
- `guard-kit/SPEC.md` §The rule roster — rule `worktree_confinement`'s declaration paragraph, its corrective and its slashed-word limit (delta 5).
- `guard-kit/SPEC.md` §Testing — the confinement suites' cases (deltas 4 and 5).
- `native/src/guard/host.rs` — `confinement_for`, `scratch_homes`, `Confinement`, the knob load (deltas 1, 2, 3 and 5).
- `native/src/guard/rules/reach.rs` — `path_candidates`, `worktree_refuses` and the declared corrective (delta 5).
- `native/src/knobs/guard_kit.rs` — the keyed row (delta 5).
- `guard-kit/templates/guard-config.knobs` — the commented example (delta 5).
- `guard-kit/gate-tests/worktree-confinement.test.sh` — the declaration rows (delta 5).
- `native/src/hook/write_confinement.rs` — the homes' key and the second held main (deltas 2 and 3).
- `guard-kit/gate-tests/write-confinement-guard.test.sh` — the layout rows (delta 4).
- `docs/guard-kit/SPEC.md` — the generated SPEC mirror, regenerated by the command its freshness gate prints (all deltas).

## Retired spellings

- None — the deltas re-key a value and add a knob, and rename nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the keyed main, the homes' key, the second held main and the non-path knob.
- [ ] **Merged with no information lost** — the keying sentences re-phrased in place.
- [ ] **Behaviour pinned** — the four unit cases and both suites' rows pass, on the Windows crate legs at the mid-iteration push the set record names.
- [ ] **Gap disposed** — gap `confinement-slug-args` cited as landed in this unit, for the drain stage to dispose.
- [ ] **Entry moved** — `confinement-root-repo-keying` moved to Done in a stage before the drain stage, once that push's runs are green.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
