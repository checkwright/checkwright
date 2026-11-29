# SPEC amendment: rust-orphan-module

Pairs `rust-orphan-module`. Cargo compiles only the files a crate's targets reach through their `mod` declarations. A `.rs` file nothing reaches is skipped without a word, every test in it with it, while CI stays green. A consumer found two such test files on a branch. This amendment adds check-rust-orphan-module, which reds a tracked Rust file that no target root of its crate reaches.

**What the tree does today**, each bullet with the probe that settled it:

- No gate reads `mod` declarations: `git grep -n -e 'mod_decl' -e 'RUST-ORPHAN' -- native/src` finds nothing, and every hit of `git grep -ni orphan -- native/src` is a doctrine trim or a stage class.
- The Rust code reader gives a code view with every comment and literal blanked, positions kept (gate-sdk/SPEC.md §The Rust code reader). A `#[path = "…"]` value is a literal, so it is blank in the view and is read from the file's text at the same span.
- The crate's one `Cargo.toml` reader is line-level and reads one `[package]` key (`manifest_license` in `native/src/gates/license_line.rs`).
- This repo holds two crates, `native/` and `reserve/crates/` (`git ls-files 'Cargo.toml' '*/Cargo.toml'` outside `gate-tests/`). A reachability walk over them, written for this survey and run from each auto-discovered root (with `build.rs`'s `#[path]` and `tests/common/mod.rs` among the reached), reached every tracked `.rs` file, 433 of 433. The gate is preventive here.
- rustc's resolution, probed by `cargo check` on a scratch crate:
  - A `#[path]`-loaded file's own children resolve under that file's directory: `src/p/loaded.rs`'s `mod child;` finds `src/p/child.rs`.
  - A `#[path]` inside an inline `mod inl { … }` of a non-mod-rs file `src/a.rs` resolves under `src/a/inl/`. Inside an inline `mod blk { … }` of `src/lib.rs`, it resolves under `src/blk/`.
  - An `include!`d file's `mod` resolves in the including file's place.
  - A `#[cfg_attr(<false>, path = "…")]` falls back to the default path.

## What changes

### (1) check-rust-orphan-module {design-bearing} {user-facing: the adopter's ask relayed by the lead — refuse a Rust source file no `mod` declaration reaches}

**Not yet applied**: §Layout and configuration's rule rosters gain `GATE_SDK_RUST_ORPHAN_PATHS` (default empty): space-separated pathspecs over the tracked tree for `check-rust-orphan-module`, with the shared prune dirs applied. Empty disables the gate. A new section, §check-rust-orphan-module, after §check-exec-write:

> `checks/check-rust-orphan-module.gate` (`precommit`, binary-dispatched). Invariant: **every tracked Rust file in a crate is reached from one of the crate's targets.** Cargo compiles only what a target root reaches through `mod` declarations, so a file nothing reaches ships uncompiled, and its tests never run, while every check that runs code stays green.
>
> **The corpus** is the tracked `.rs` files under the pathspecs `GATE_SDK_RUST_ORPHAN_PATHS` names. A path with a component in the shared prune dirs, or one opening with `.`, is skipped. An exclude pathspec takes out a directory of Rust files that are data and never module source, such as a compile-fail fixture directory. Each file belongs to its **crate**: the deepest directory above it that holds a tracked `Cargo.toml` with a `[package]` table. A manifest with no `[package]` table, such as a virtual workspace root, makes no crate, and a file in no crate is not judged. With the knob empty it prints `not applicable: no Rust path configured`. It declares `# install: on-surface` and `# armed-by: GATE_SDK_RUST_ORPHAN_PATHS`, and its `# graph:` couples `*.rs,Cargo.toml` with `trigger=*`, since a manifest edit moves the roots as a `mod` edit moves the reach.
>
> **The roots** of a crate are its targets' files, each relative to the crate's directory:
>
> - The library: `[lib]`'s `path`, else `src/lib.rs`.
> - The binaries: `src/main.rs`, `src/bin/*.rs` and `src/bin/*/main.rs`.
> - Each of `tests/`, `benches/` and `examples/`: its `*.rs` and its `*/main.rs`.
> - The build script: `[package]`'s `build` path, else `build.rs`, and none where `build = false`.
> - Each `[[bin]]`, `[[test]]`, `[[bench]]` and `[[example]]` table: its `path`, else the files its `name` infers, the way the discovered roots of its kind are spelled.
>
> `autolib`, `autobins`, `autotests`, `autobenches` and `autoexamples` set `false` turn off discovery for their kind, which leaves the declared tables. A root that names no file reaches nothing.
>
> **The manifest reader** is line-level: a table header opens a table, and a `key = value` line inside it is read. It reads those tables' `path`, `name`, `build` and `auto*` keys as one-line strings or booleans. A key it reads, written in another form, refuses at exit 3 naming the line: a multi-line string, an inline-table target array, or a dotted key such as `lib.path`. That stops the reader from passing a target it could not see.
>
> **The reach** follows each reached file's declarations in its code view (§The Rust code reader):
>
> - `mod <name>;`, under any visibility and with a raw identifier's `r#` dropped, reaches `<dir>/<name>.rs` or `<dir>/<name>/mod.rs`. `<dir>` is the file's own directory for a root, a `mod.rs` or a file loaded by `#[path]`. For any other file it is that directory plus the file's stem.
> - An inline `mod <name> { … }` adds `<name>/` to `<dir>` for the declarations inside it.
> - `#[path = "<p>"]` on a declaration reaches `<p>`, read from the file's text, relative to the declaring file's directory. Inside inline modules it is relative to the directory those modules name, the non-mod-rs file's stem among them. `#[cfg_attr(<pred>, path = "<p>")]` reaches both `<p>` and the default path, since either compiles under some configuration.
> - A `#[cfg…]`-gated declaration reaches its file, since a file compiled under some configuration is no orphan.
> - `include!("<p>")` with a literal operand reaches `<p>`, relative to the including file's directory, and that file's own declarations are read in the includer's place.
>
> A reached file that does not parse is a `[LINT-PARSE]` record at exit 3 (§The Rust code reader). A reached or corpus file that is not UTF-8 is exit 3. A declaration whose file does not exist reaches nothing, since that is the compiler's own error to report.
>
> **The record** is `<path>: [RUST-ORPHAN] no target of <crate-dir> reaches it`, one per corpus file nothing reaches, in path order. It takes no waiver: the file is declared, moved or deleted, or a data directory is excluded through the pathspec.
>
> - **Why every target kind is a root.** An example, a bench or a build script is compiled by `cargo build --all-targets` and by `cargo test`, so a file it reaches is no orphan.
> - **Why a gated declaration counts as a reach.** The gate judges whether any configuration compiles a file, not whether the one CI builds does. The second question needs the configuration, which the tree does not hold.
> - **Why on-surface.** A tracked `.rs` file nothing compiles is ordinary content in a crate that keeps compile-fail fixtures or source templates, so the gate's rule is one the adopter opts into, with the pathspec scoping it.
> - **Honest limit.** A module a macro builds, and a `mod` written inside a macro body, are read as written: the first reaches nothing, and the second is read where it is spelled. An `include!` whose operand is not a literal reaches nothing.
> - **Honest limit.** Discovery is read as edition 2018 and later rule it. A 2015-edition crate that declares one target of a kind discovers no others of that kind, so its undeclared files pass the gate even though they are never compiled.
> - **Honest limit.** A target that a dependency's `[features]` or a `required-features` key leaves unbuilt still counts as a root.

This repo binds `GATE_SDK_RUST_ORPHAN_PATHS = .` in `scripts/gate-sdk-config.knobs`, so its two crates are held. The pair points the knob at case-local paths:

- `bad/` holds a crate with a file no declaration reaches; a test-directory helper (`tests/common/never.rs`) that no test declares; a file named only by a `mod` spelled inside a comment and inside a string; and a test file under `autotests = false`.
- `good/` holds a non-mod-rs child, an inline module's child, a `#[path]` file and that file's own child, a `cfg`-gated declaration, a `cfg_attr` path, an `include!`d file, and every target kind: `src/bin/<name>/main.rs`, `tests/`, `benches/`, `examples/` and `build.rs`. It also holds a compile-fail fixture directory taken out by an exclude pathspec.
- `check-rust-orphan-module.test.sh` holds an unparseable reached file at 3 and a manifest target written as an inline array at 3.

## Producers and consumers

- **check-rust-orphan-module.**
  - Producer: the battery, armed where `GATE_SDK_RUST_ORPHAN_PATHS` is set. Deployed here (this repo binds `.`) and by the consumer that asked for it *(inferred: its configuration is out of tree, relayed by the lead)*.
  - Consumers: the committing session, which reads the record and declares, moves or deletes the file; and the SARIF log.
- **`GATE_SDK_RUST_ORPHAN_PATHS`.** Producer: consumer config. Consumers: the gate's corpus read, `doctor` through the `# armed-by:` declaration, and `check-install-disposition` assertion D, which holds that line to a declared knob.
- **The manifest reader.** Producer: the gate's module. Its one consumer is the root derivation above. `manifest_license` in `native/src/gates/license_line.rs` stays its own, since the two read different keys.
- **Point 2, roster-holding readers of the new member:**
  - `gates::REGISTRY`;
  - `check-readme-roster`, through gate-sdk/README.md's roster block;
  - `check-install-disposition`;
  - `check-gate-substrate-parity`;
  - `scripts/gates.list`;
  - `gate-sdk/smoke/install.sh`;
  - the knob rows in `native/src/knobs/gate_sdk.rs`;
  - the generated `docs/enforcement.md`, `docs/check-graph.html`, `docs/llms-full.txt` and the `docs/gate-sdk/` mirrors.

  Roster probe: `git grep -ln check-exec-write -- ':!docs/posts'` over the tracked tree, which names every surface that rosters the last gate-sdk precommit member added.
- **Point 5, narrowing.** None. The gate is new, and its corpus narrows no other reader.
- **Point 6, every member.** The gate obliges every tracked `.rs` file under the bound pathspec to be reached. Here that is the two crates' 433 files, each reached by the survey walk above, so the battery lands green.

## Existing sections updated

Roster probe: `git grep -ln check-exec-write -- ':!docs/posts'` over the tracked tree.

- gate-sdk/SPEC.md §Layout and configuration, rule rosters — the knob (delta 1).
- gate-sdk/SPEC.md §check-rust-orphan-module, new (delta 1).
- `native/src/gates/rust_orphan_module.rs`, `checks/check-rust-orphan-module.gate`, its pair and test, `native/src/knobs/gate_sdk.rs`, `gates::REGISTRY`, gate-sdk/README.md's roster block, `gate-sdk/smoke/install.sh`, `scripts/gates.list` and `scripts/gate-sdk-config.knobs` (delta 1).
- `docs/gate-sdk/SPEC.md`, `docs/gate-sdk/README.md`, `docs/enforcement.md`, `docs/check-graph.html` and `docs/llms-full.txt`, the generated projections (all deltas).

## Retired spellings

- None — a new gate and a new knob; nothing existing is renamed or removed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the README roster line carries the gate's invariant, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the battery on this repo runs the member armed over `.` and prints its clean line counting both crates, and a scratch copy of `native/` with one `mod` line removed reds on the dropped file.
- [ ] **Entry moved** — `rust-orphan-module` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
