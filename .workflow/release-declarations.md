# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-rust-orphan-module` — new, opt-in: it asserts nothing until `GATE_SDK_RUST_ORPHAN_PATHS` names a pathspec. Then it reds a tracked `.rs` file in a crate that no target of the crate reaches through its `mod` declarations, `#[path]` and `cfg_attr` paths and literal `include!`s, and refuses at exit 3 a target key in a `[package]` manifest written in a form its line reader cannot see (gate-sdk/SPEC.md §check-rust-orphan-module). Known misreads remain: a `#[path]` on an inline module, a comment or an escape inside a path literal, and a non-ASCII module name can red a compiled file, and a file that a same-named declared target replaces can pass. Register it with `--with-gate` and bind the knob; exclude a directory of Rust data, such as compile-fail fixtures, with a `:!` pathspec.
- `check-gate-substrate-parity` — reds after upgrading through assertion I, which holds every gate the binary carries for a kit you vendor to be registered in your `gates.list` or declared `# unregistered:` there. If you vendor gate-sdk, the new `check-rust-orphan-module` is such a gate: register it, since its battery run is a clean skip until you name a corpus, or declare `# unregistered: check-rust-orphan-module — <reason>`.

## Knob changes

- `GATE_SDK_RUST_ORPHAN_PATHS` — new: the pathspecs `check-rust-orphan-module` reads, default empty (the gate off).

## Behavior changes

- **`--emit test-scope-plan`** — new: orders a Rust workspace's tests for a branch. It reads a `cargo metadata --format-version 1 --no-deps` document you make at the head checkout, and prints a versioned JSON plan: the changed packages and their dependents as `-p` units, then the full suite, which alone decides the run. The contract, its schema and its malformed fixtures are `docs/contracts/test-scope-plan/v1/` (evidence-kit/SPEC.md §The test-scope plan). Nothing changes for a caller that does not run it.
