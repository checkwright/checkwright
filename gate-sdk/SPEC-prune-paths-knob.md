# SPEC amendment — GATE_SDK_PRUNE_PATHS prunes directories by path for every walk the name set reaches

A consumer can prune a directory from every crate walk only by its basename, through `GATE_SDK_PRUNE_DIRS` or `GATE_SDK_PRUNE_EXTRA_DIRS`. A basename reaches every directory of that name, so a consumer vendoring a tree at `vendor/gate-sdk` cannot hold it out without also holding out every other `gate-sdk` directory. `GATE_SDK_TREE_TERMS_PRUNE_PATHS` prunes by path, but for `check-tree-terms` alone. This amendment adds a path knob read wherever the name set is read, through one typed prune, and makes the name knobs refuse the path spelling they never honoured.

A `/`-bearing value in a name knob is not a uniform no-op today. In a listing filter, `walk::path_pruned`'s interior test (`contains("/d/")`) reads it as an unanchored interior path. In a descent, a basename never equals it. In `check-exec-bit`'s segment test, it matches nothing. One value, three readings, so the refusal in delta 4 removes a divergence as well as a trap.

**Merge status.** Deltas 1, 3, 4 and 5 have landed: the knob row, the shared path validator, the `/` refusal, the constant in every declaration but `installer/prove.rs`' clone listing, the registry unit test, and their SPEC text, which already states delta 2's walk behaviour. Delta 4's per-bullet sentence merged as the one refusal paragraph under the name-set bullets, which names `GATE_SDK_EXEC_PRUNE`, since three copies broke the prose bounds. Delta 6's `knobs/gate_sdk.rs` unit tests landed with them. Delta 2, the rest of delta 6, and `prove.rs`' read of the path knob remain; every walk reads the path set only once delta 2 lands.

## What changes

### (1) `GATE_SDK_PRUNE_PATHS` names directories by path from the repository root {design-bearing} {user-facing: a new knob, default empty, under which every walk is today's}

gate-sdk/SPEC.md §Layout and configuration gains, after the `GATE_SDK_PRUNE_EXTRA_DIRS` bullet (**Applied**):

> - `GATE_SDK_PRUNE_PATHS` (default empty): whitespace-separated directory paths from the repository root, such as `vendor/gate-sdk`, that every walk the name set reaches skips (§lib/gate.sh, the prune set). One trailing `/` is dropped. A value holding a root (a leading `/` or `\`, or a drive), an empty, `.` or `..` component, or a glob character (`*`, `?`, `[`) is refused at config load, exit 2, naming the knob, so a typo never silently prunes nothing. A directory is pruned when a walked path equals a value or lies under one on a component boundary (`walk::under`), so `vendor/gate` prunes neither `vendor/gate-sdk` nor `src/vendor/gate`. The match compares spellings byte for byte, case-sensitive on every OS, as the name set's does. It is exemption-class (§The exemption-width policy): every value names a directory, so under `GATE_SDK_EXEMPTION_WIDTH=file` each value is bound, `<path> permanent:<reason>` for a vendored tree.

- **Why a path knob beside the names and not a path form inside them.** A name and a path match differently, and the shell adapters read the name set (delta 2). A `/` inside the name set would give one value two meanings depending on its reader, which is why delta 4 refuses it there. A second knob keeps each grammar single (§lib/gate.sh, one name means one grammar).
- **Why the tree-terms grammar.** `check-tree-terms`' path prune already holds this grammar, refused values and match alike. The validator moves to the kit's table validator as one shared function, and the tree-terms reader keeps calling it unchanged (delta 5).
- **Why exemption-class.** A value blinds every gate to a directory, the class's definition. The basename sets stay outside the class, as §The exemption-width policy states.

### (2) Every walk reads the prune as one typed `{names, paths}` value {design-bearing}

`walk::prune_dirs()` returns a typed prune holding the name set, in today's composition order, and the path set. Its fields are private, so a reader reaches the paths through the prune's own predicates and no reader can take the names and drop the paths. Every reader of `prune_dirs()` takes it. The readers are the 5 calls inside `walk.rs` and 34 outside it (33 in production code, 1 in a unit test), in four shapes:

- **The listing filter** (17 production sites in 16 gate and emit files, among them `path_names`, `exec_write`, `site_count`, `guard_registration`, `rust_orphan_module`, `config_surface`, `kit_ref_liveness`, `docs_cname_parity`, `docs_collapsible`, `docs_liquid_parse`, `docs_render_fidelity`, `consumer_value_literal`, `script_preflight`, `member_command`, `reads_couples` and `tree_terms`). `walk::path_pruned` takes the prune. Its name half is today's. Its path half strips a leading `./` and asks `walk::under` against each path. Its caller contract becomes: hand a path relative to the directory the walk runs in, the repository root on a battery run. A caller holding a path relative to another scan root joins the root first, through a prune predicate taking the root and the path. The canon-kit comment surface (`spec.rs`, hits read under the scan root) is such a caller. `member_command` and `site_count` take the name list as `&[String]` and take the prune instead. About 21 external call sites in 19 files read `path_pruned`, beside its 2 inside `walk.rs`.
- **The listing plus a descent** (`leftover_files`, `door_binding`, and `spec.rs`' corpus): the filter above, and a descent below.
- **The descents.** `find_files`, `find_named_pruning` and `glob_corpus` read the prune inside `walk.rs`, so their roughly 60 external callers change no signature. `find_matching` (3 callers) and `glob_files_pruned` (3 callers, one through `task_path_claim::task_lists_pruned`, which the installer's clone listing also calls) take it as an argument. `walk::Descent` generalises its tmp hold. Each path is resolved against the prune's root, and held only when it lies under the walk's root, as the resolved tmp dir is now. Its scratch test becomes a same-path test against tmp or any held path. So, as for tmp, a walk rooted at or inside a pruned path reads it, and a glob's literal component naming one outright reaches it.
- **The `find_with_prune` readers** (`stage_entry`, `enforcement_map`, `path_dialect`, `authority_claim`, `pipefail_readers`, `gate_substrate_parity` at two sites, `door_binding` and `toolfloor`: 9 files, 10 sites). Each builds the predicate it hands `find_with_prune` from `prune_dirs()`, so each takes the prune and builds its predicate from the prune's descent test. `spec_embedded_source` and `rule_id_coverage` do likewise through `find_matching` and `glob_files_pruned`. `emit/port_blockers.rs` reads `prune_dirs()` for its refusal alone, before `tracked_shell_tree`, and takes the typed value to validate it.
- **Readers adding names.** A reader appending its own names (`gate-tests`, `smoke`) appends them to the prune's name set through a method, keeping the paths.
- **The prune carries its root.** The typed prune holds the directory its paths are read from: the working directory on a battery run, the clone's top in `installer/prove.rs`, whose listing composes the two name knobs and now the path knob from the clone's own knob files and walks rooted at the clone. A path never resolves against a directory the walk is not in, so a prune composed for a clone holds the clone's paths.
- **Names-only constructor.** `emit/mod.rs`' corpus walk and `find_link_entries_with_prune` hand `path_pruned` and `find_with_prune` a context-kit name set (`CONTEXT_KIT_PRUNE_DIRS`) and read no gate-sdk prune knob, as `emit/md_index.rs` and `emit/pub_index.rs` do not. They build the typed prune from names alone, which carries no paths, so the one `path_pruned` serves them.
- **Caller-supplied predicates stay name-only where the caller owns them.** `find_with_prune`'s callers holding their own predicate (`nav`'s underscore rule, `installer/mod.rs`, `stale_literals`' `.git`, `feature_roster`, `docs_link_convention`, `docs_mirror_fresh`, `memory_off`, `foreign_run`'s test) read no gate-sdk prune knob, and neither does context-kit's index walk (`Descent::named`).
- **`check-exec-bit` is not reached.** It reads `GATE_SDK_EXEC_PRUNE` and never the name set, so the path knob reaches it no more than `GATE_SDK_PRUNE_DIRS` does.
- **check-reads-couples.** A reported root is filtered by the prune its substrate's walk reads: a `.sh` member's root by the name set alone, as `gate_find` does, and a `.gate` member's root by names and paths. Its context holds one prune for both roots today, so the context holds the two filters, a names-only one and the full one, and each demand reads the one its substrate names.

gate-sdk/SPEC.md §lib/gate.sh's **The prune set is one list** bullet gains, after its last sentence (**Not yet applied**):

> The crate's prune also carries `GATE_SDK_PRUNE_PATHS`, and every crate reader of `walk::prune_dirs` reads both halves through the one typed value. **The shell adapters read names only**: `gate_find`, `GATE_GREP_EXCLUDES` and `gate_path_pruned` match basenames, and a consumer's shell gate walking through them still descends a path-pruned directory. No shipped gate walks through them.

Its caller-contract sentence ("`gate_path_pruned` and the crate's prune matcher match a leaf anywhere in the string they are handed…") gains: "The crate matcher's path half reads the string as a path from the walk's working directory, so a caller holding a path under another root joins that root first."

### (3) The path knob is declared wherever the name set is, through one shared constant {mechanical}

A member's declared knobs are registry data that `check-reads-couples` and `check-gate-substrate-parity` hold against what it reads (§lib/gate.sh), so a member reading the prune without declaring the path knob reds there. Every declaration naming `GATE_SDK_PRUNE_DIRS` names the path knob through one crate constant. These are the registry's member rows (85 in `gates/mod.rs`, whose `check-member-command` row declares the name knob alone and gains the path knob with it), the `--emit` arms' (5 rows in `emit/mod.rs` and 7 arm `KNOBS` consts) and `tree_terms.rs`' const, about 98 edits in all; the installer's clone composition (`prove.rs`'s task listing) is a read of the knob in the clone beside the two name knobs, not a declaration, and gains the path knob by the same constant. The knob table's row in `knobs/gate_sdk.rs` is the one default. A crate unit test holds the invariant over the registry: a member declaring `GATE_SDK_PRUNE_DIRS` declares the path knob. This member is the obliged corpus's satisfying value (canon-kit/SPEC.md §The causal-completeness check, point 6).

### (4) The name knobs refuse a value containing `/` {design-bearing} {user-facing: a `/`-bearing value in `GATE_SDK_PRUNE_DIRS`, `GATE_SDK_PRUNE_EXTRA_DIRS` or `GATE_SDK_EXEC_PRUNE` now refuses at exit 2 where it read as an interior-path match or as nothing}

The kit's table validator refuses each such value at config load, exit 2, under the kit's malformed-config lead. A trailing-slash basename (`vendor/`) is refused with the rest. The help names both remedies: the basename without the slash, or the path in `GATE_SDK_PRUNE_PATHS`. The shell's `gate_prune_load` reads through `gate_knob_values`, so it meets the same refusal. §Layout and configuration's two name-set bullets and the `GATE_SDK_EXEC_PRUNE` bullet each gain "a value containing `/` is refused, naming `GATE_SDK_PRUNE_PATHS`" (**Applied**).

### (5) `GATE_SDK_TREE_TERMS_PRUNE_PATHS` stays unchanged and is marked superseded {mechanical}

The knob keeps its name, grammar, readers and exemption class. It is not an alias of the new knob: an alias would widen every existing binding from one gate to every walk. §Layout and configuration's bullet loses "unlike the two basename sets, no other walk reads it" and gains "superseded by `GATE_SDK_PRUNE_PATHS`, which every walk reads; it retires once no consumer binds it" (**Applied**). §check-tree-terms' **The path prune** paragraph keeps its grammar sentences and notes that a file under a `GATE_SDK_PRUNE_PATHS` value is skipped too, since the gate's listing reads the shared prune. Its two bullets, **Why a separate knob and not a path form of the prune set** and **Why this gate alone**, are replaced by one: "**Superseded.** `GATE_SDK_PRUNE_PATHS` holds the same grammar for every walk. This knob stays so an existing binding keeps its one-gate width, and retires once no consumer binds it."

### (6) Tests hold the grammar, the match and the refusal {mechanical}

- **Unit tests** in `native/src/walk.rs`: the path half matches on component boundaries, strips a `./` lead and is case-sensitive; a descent skips a held path and still reads a walk rooted inside it; a name added by a reader keeps the paths.
- **Unit tests** in `native/src/knobs/gate_sdk.rs`: the path validator's refusals (root, empty, `.`, `..`, glob character, one trailing `/` dropped) and the name knobs' `/` refusal.
- **Scenario tests** in `gate-sdk/gate-tests/lib-gate.test.sh`: a `/`-bearing name value refuses through the shell adapter. `gate-sdk/gate-tests/exemption-width.test.sh` gains an unbound and a bound path value under `file`.
- **check-tree-terms' fixture pair** is unchanged, since the default prunes nothing, which is the evidence the knob is inert unbound.

## Producers and consumers

- **The path set.** Producer: the consumer's gate-sdk knob file. Consumers: the table validator, `walk::prune_dirs`' typed prune, and through it every listing filter and descent its callers run; the installer's clone task listing; check-reads-couples' root filter for a `.gate` member; the knob roster and the exemption-width policy.
- **The `/` refusal.** Producer: the validator. Consumers: every reader of the three name knobs, the crate's and `gate_prune_load`'s alike, which now never see a `/`-bearing value.
- **Red conditions on the narrowing** (canon-kit/SPEC.md §The causal-completeness check, point 5). The default is empty, so no verdict moves in any tree that binds nothing, this one included. A consumer binding a path narrows every reached corpus exactly as adding a basename to `GATE_SDK_PRUNE_EXTRA_DIRS` does today, and meets the same red conditions: `check-member-command` refuses a glob whose matches are all pruned, a `check-site-count` baseline row for a newly pruned file goes stale, and any reader that refuses an empty corpus refuses one that pruning emptied. Binding a value is the consumer's statement that the directory is out of scope.

## Existing sections updated

- `gate-sdk/SPEC.md` — §Layout and configuration: the tmp-dir path-prune paragraph (the shell walk adapters match the name set alone, now also the path set's honest limit), the two name-set bullets, the new bullet, the tree-terms bullet and the `GATE_SDK_EXEC_PRUNE` bullet (deltas 1, 4, 5). §The exemption-width policy's class paragraph names the path knob as in the class (delta 1). §lib/gate.sh's prune-set bullets and the one-name-one-grammar bullet (deltas 2, 4). §check-reads-couples' root filter (delta 2). §port-blockers' tracked-shell-tree corpus paragraph and §check-member-command's knob list, each naming the prune knobs (delta 3). §check-tree-terms' path prune (delta 5).
- `canon-kit/SPEC.md` — §The shared spec adapters: the configured-branch bullet naming the walker's prune set, and the scan-root caller contract (delta 2).
- `lifecycle-kit/SPEC.md` — §bin/enter-stage.sh's declared roster, which names the two prune knobs as `check-stage-entry`'s (delta 3).
- `docs/gate-sdk/SPEC.md`, `docs/canon-kit/SPEC.md`, `docs/lifecycle-kit/SPEC.md` — the mirrors, regenerated (all deltas).
- `native/src/walk.rs` — the typed prune, `prune_dirs`, `path_pruned`, `Descent`, the descents and glob walks (delta 2); the shared constant (delta 3); unit tests (delta 6).
- `native/src/knobs/gate_sdk.rs` — the new row, `.exempts()`; the validator's path grammar and `/` refusal; unit tests (deltas 1, 4, 6).
- `native/src/gates/tree_terms.rs` — the path validator moves out, called back unchanged (deltas 1, 5).
- `native/src/spec.rs` — the comment-surface and amendment walks take the prune; the scan-root join (delta 2).
- `native/src/gates/*.rs`, `native/src/emit/*.rs`, `native/src/toolfloor.rs` — each `prune_dirs()` reader takes the typed prune (delta 2); each declaration naming `GATE_SDK_PRUNE_DIRS` gains the constant (delta 3). `gates/member_command.rs` and `gates/site_count.rs` change signature from `&[String]` to the prune; `gates/reads_couples.rs` holds two filters in its context.
- `native/src/gates/mod.rs`, `native/src/emit/mod.rs` — the declarations and the registry unit test (delta 3); `emit/mod.rs`' corpus walk and link-entry walk build a names-only prune (delta 2).
- `native/src/knobenv.rs` — its known-reader closure test lists `walk::prune_dirs`, and the new reader reachable from it joins the closure (delta 2).
- `native/src/installer/prove.rs` — the clone task listing reads the path knob and builds its prune rooted at the clone (deltas 2, 3).
- `gate-sdk/gate-tests/lib-gate.test.sh`, `gate-sdk/gate-tests/exemption-width.test.sh` — scenario cases (delta 6).
- `docs/check-graph.html` and the knob-roster projection — regenerated by their owning commands, as `docs/generated-projections.md` rosters them (all deltas).

The roster is from `grep -rn "prune_dirs()" --include=*.rs native/src` (40 lines: the definition, 5 calls in `walk.rs`, 34 outside it) and `grep -rn "PRUNE_DIRS\|PRUNE_EXTRA_DIRS\|TREE_TERMS_PRUNE_PATHS\|EXEC_PRUNE" --include=*.md --include=*.rs --include=*.sh .` over the tree at the spec stage's entry.

## Retired spellings

- None — every knob keeps its name. `GATE_SDK_TREE_TERMS_PRUNE_PATHS` is superseded, not retired, and its retirement is a separate unit gated on no consumer binding it.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds: every `prune_dirs()` reader takes the typed prune, and every declaration naming `GATE_SDK_PRUNE_DIRS` names the path knob.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — none declared, and none made.
- [ ] **Battery and suites** — `bash gate-sdk/bin/build-native.sh`, the full battery green, and the fixture suite of every kit whose gates the edited `native/src` modules implement.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed, the superseded knob's retirement among them.
