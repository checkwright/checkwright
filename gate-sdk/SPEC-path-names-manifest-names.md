# SPEC amendment: path-names-manifest-names

Pairs `path-names-manifest-names`. gate-sdk/SPEC.md §check-path-names judges path components alone, and its last sentence records a manifest's package or binary name as outside the corpus. An adopter's names lint also refuses a deny term in a `Cargo.toml`'s `package.name` and `[[bin]]` names, and it retires that lint onto the gate only if the gate reads them. This amendment adds an opt-in manifest read, off by default: under `cargo`, each tracked `Cargo.toml`'s package and binary names are judged by the component rule.

**Direction (the entry's deliverable, scope, not a ruling):** the deny-term check extended to manifest-declared names, `Cargo.toml`'s `package.name` and `[[bin]].name` first, behind the existing deny list, with a fixture pair. The sentence it retires, **Honest limit, wontfix**, records an earlier close's disposition of the same ask on the ground that no adopter wanted it; an adopter now does, and scope promoted the entry on that fact.

**What the tree does today**, each bullet with the probe that settles it:

- The gate splits each tracked path into components and judges each by the stem rule; it opens no file. Probe: `git grep -n "fn \|ls-files" -- native/src/gates/path_names.rs`.
- check-tree-terms already reds a manifest line holding a term as a bounded word, so `name = "foo-cli"` reds there as `[TEXT-DENIED]` for a consumer registering it. Run in a sandbox repository with one term and a `Cargo.toml` naming it as package and binary: check-tree-terms printed `Cargo.toml:2: [TEXT-DENIED]` and `Cargo.toml:6: [TEXT-DENIED]`, check-path-names `clean`. The delta serves the consumer running path-names without tree-terms, whose pattern-file requirement a names-only consumer need not meet, and holds a name to the stem rule rather than the content rule. Probe: §check-tree-terms' word-boundary sentence, `git grep -n "no ASCII letter or digit" -- gate-sdk/SPEC.md`.
- check-rust-orphan-module carries a line-level `Cargo.toml` reader that reads `[package]`'s `name` and each target table's `name` as one-line strings, and refuses a read key in another form at exit 3 naming the line. Probe: `git grep -n "fn manifest" -- native/src/gates/rust_orphan_module.rs`.

## What changes

### (1) The knob {mechanical} {user-facing: the entry's deliverable, a `GATE_SDK_PATH_NAMES_MANIFESTS` knob defaulting to `off`}

**Not yet applied.** gate-sdk/SPEC.md §Layout and configuration gains, beside the deny-term knobs:

> - `GATE_SDK_PATH_NAMES_MANIFESTS` (default `off`): the manifest names `check-path-names` judges beside its paths, `off` none, `cargo` each tracked `Cargo.toml`'s package and binary names (see there); empty takes the default. Any other value refuses at exit 2.

The row is a scalar at `off` with `empty_takes_default`, validated with `must be off|cargo (got '<v>')`, and the gate's declared knob list gains it.

### (2) The manifest read {design-bearing} {user-facing: the entry's deliverable, a deny term in a Cargo package or binary name reds under `cargo`}

**Not yet applied.** gate-sdk/SPEC.md §check-path-names: the closing sentence "**Honest limit, wontfix:** a manifest's package or binary name is outside the corpus." is removed, and after the record paragraph the section gains:

> **Manifest names** are read under `GATE_SDK_PATH_NAMES_MANIFESTS=cargo`. Each file in the corpus named `Cargo.toml` is read by check-rust-orphan-module's manifest reader, and its `[package]` table's `name` and each `[[bin]]` table's `name` are judged by the component rule above: a name hits a term when, ASCII case folded, it equals the term or opens with it followed by `-`, `_` or `.`. A hit prints `<path>:<line>: [<ID>] package.name` or `<path>:<line>: [<ID>] [[bin]].name`, `<line>` the name's own, and never the name: a record carries the rule id, never the term (§The deny-term list). The records join the path records in byte order by path, then line. A manifest key the reader refuses, a dotted `package.name` say, is exit 3 naming the line, as it is for check-rust-orphan-module. Under `off` no file is opened.
>
> - **Why the stem rule and not the content rule.** A package or binary name becomes a path, the crate's directory and the installed binary's file, so it is judged as the path it becomes.
> - **Why opt-in.** check-tree-terms already reds the line for a consumer registering it, under the word rule, so the read is a second verdict on one line there. A consumer running the names gate alone selects it.
> - **Why Cargo first.** It is the manifest the asking adopter holds. Another ecosystem's manifest is a further value of the knob, never a silent widening of `cargo`.

The armed-by line stays `content GATE_SDK_DENY_TERMS`: with no live term the gate is not applicable whatever the knob says. The manifest reader moves out of `native/src/gates/rust_orphan_module.rs` into a module both gates call, or is called from there; its refusal set is unchanged.

### (3) The cases {mechanical}

**Not yet applied.** The pair's knob files set `GATE_SDK_PATH_NAMES_MANIFESTS=cargo`. `bad/` gains a `Cargo.toml` whose package name opens with a term followed by `-` and whose one `[[bin]]` name equals another term in mixed case, each one record. `good/` gains a `Cargo.toml` whose package name the term only prefixes (`food`) and whose `[[bin]]` name holds a term inside (`xfoo`). `check-path-names.test.sh` gains: the bad manifest under `off`, printing no manifest record; a dotted `package.name` under `cargo` at 3; and an unknown value at 2 naming the knob. gate-sdk/SPEC.md §check-path-names' pair paragraph names the manifest in each case and the three residue cases.

Each fixture manifest sits in a directory of its own under the pair's `tree/`, `tree/crate/Cargo.toml`, holding no `.rs` file. check-rust-orphan-module reads this repo's whole tree (`GATE_SDK_RUST_ORPHAN_PATHS = .`), and a manifest beside the bad case's `foo.rs` would make that file an unreached member of a crate with no root.

## Producers and consumers

- **`GATE_SDK_PATH_NAMES_MANIFESTS`.** Producer: the consumer's knob file, or the row's default `off`. Consumers: the gate's manifest read; the knob table's validator; `--emit knob-roster`, through the declared knob list.
- **A manifest-name record.** Producer: the gate under `cargo`. Consumers: the battery's red line, and §run-gates' region placement, which reads `<path>:<line>:` as it does for any lined record.
- **Point 2, roster-holding readers.** The knob table, the gate's declared knob list and §Layout and configuration's knob bullets. Probe: `git grep -n "GATE_SDK_DENY_TERMS" -- native/src/gates/mod.rs native/src/knobs/gate_sdk.rs`.
- **Point 5, narrowing.** None at the default: under `off` the gate's verdicts are today's. `cargo` widens the corpus, the consumer's own selection.

## Existing sections updated

Roster probe: `git grep -l "outside the corpus\|check-path-names" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §check-path-names — the honest limit removed, the manifest read and the case paragraph (deltas 2 and 3).
- `native/src/knobs/gate_sdk.rs` — the row, its validation and its tests (delta 1).
- `native/src/gates/mod.rs` — the gate's declared knob list (delta 1).
- `native/src/gates/path_names.rs` — the manifest read and its unit tests (deltas 2 and 3).
- `native/src/gates/rust_orphan_module.rs` — the manifest reader shared (delta 2).
- `gate-sdk/gate-tests/check-path-names/` — both cases' manifests, knob files and expected output (delta 3).
- `gate-sdk/gate-tests/check-path-names.test.sh` — the residue cases (delta 3).
- `.workflow/release-declarations.md`, Knob changes: `GATE_SDK_PATH_NAMES_MANIFESTS` — new, default `off`. Problem: a deny term in a Cargo package or binary name passed the names gate. Probe: none decides it, since the default keeps the verdicts (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 1 and 2).

## Retired spellings

- `a manifest's package or binary name is outside the corpus` — §check-path-names' wontfix honest limit (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the record names the key, never the name, and the `help:` lines gain the rename of a manifest name beside a path's.
- [ ] **Merged with no information lost** — the stem rule is stated once and the manifest read cites it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `path-names-manifest-names` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
