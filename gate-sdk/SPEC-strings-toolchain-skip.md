# SPEC amendment: strings-toolchain-skip

Pairs `strings-toolchain-skip`. A Rust binary embeds its toolchain's std source paths, `/rustc/<40-hex>/library/…`, in read-only data for panic locations, so a deny term equal to a std module name such as `fmt` hits every Rust binary gate-sdk/SPEC.md §check-binary-strings reads, with no source the consumer can fix. Neither `--remap-path-prefix`, which does not reach the prebuilt std, nor `GATE_SDK_STRINGS_FLOOR`, the term being a whole token in a longer run, quiets it. This amendment adds a consumer-selected `GATE_SDK_STRINGS_TOOLCHAIN`, `read` or `skip`, under which the kit-recognised toolchain path's own span goes unjudged and is counted, while a string packed beside it is still read.

**Direction (the entry's deliverable, scope, not a ruling):** a consumer-selectable `GATE_SDK_STRINGS_TOOLCHAIN`, `read` the default or `skip`, under which the kit-owned recognition of a `/rustc/<40-hex>/library/` path is not judged, each skip counted in the clean line; never a free-form prefix list; skipping the recognised path's span rather than its whole run, so a packed neighbour stays judged.

**What the tree does today**, each bullet with the probe that settles it:

- The gate's knobs are the output list, the shape lists and the floor, and no toolchain knob exists. Probe: `git grep -n "GATE_SDK_STRINGS_" -- native/src/knobs/gate_sdk.rs`.
- A string is a printable-ASCII run at least the floor long, and a term hits as a whole token over `[A-Za-z0-9._-]`, so `fmt` hits inside `/rustc/<hash>/library/core/src/fmt/mod.rs`. Probe: `git grep -n "fn tokens\|fn strings" -- native/src/gates/binary_strings.rs`.
- The floor knob is the model for a two-valued knob: read before any output, a third value refused at exit 2. Probe: `git grep -n "must be derived or strings" -- native/src/gates/binary_strings.rs`.
- The clean line names the outputs scanned and the term and shape counts. Probe: `git grep -n "BINARY-STRINGS: clean" -- native/src/gates/binary_strings.rs`.
- Nothing in the tree recognises a toolchain path. Probe: `git grep -n "rustc/" -- native/src/gates/binary_strings.rs gate-sdk/SPEC.md` exits 1.

## What changes

### (1) The knob {mechanical} {user-facing: the entry's deliverable, a `GATE_SDK_STRINGS_TOOLCHAIN` knob, `read` by default}

**Not yet applied.** gate-sdk/SPEC.md §Layout and configuration gains, after the floor bullet:

> - `GATE_SDK_STRINGS_TOOLCHAIN` (default `read`): whether that gate judges a toolchain path it recognises. `read` judges every string, and `skip` leaves each recognised path's span unjudged and counts it; a third value is refused (§check-binary-strings).

The row is a scalar, empty taking the default, on the floor row's model.

### (2) The recognition and the skip {design-bearing} {user-facing: the entry's deliverable, under `skip` a term inside a Rust std source path no longer hits}

**Not yet applied.** gate-sdk/SPEC.md §check-binary-strings gains a paragraph after the string paragraph's two grounds:

> **A recognised toolchain path is skipped under `GATE_SDK_STRINGS_TOOLCHAIN = skip`.** The kit recognises one shape, a Rust toolchain source path: `/rustc/`, 40 lowercase hex digits, `/library/`, then bytes of `[A-Za-z0-9._/-]` through the first `.rs`. Rust embeds these for panic locations from a prebuilt std the consumer cannot rebuild or remap, so a term naming a std module hits every Rust output. Under `skip` each recognised span is cut out of its string and counted, and each piece either side is judged as a string of its own at its own offset, whatever its length, so a literal Rust packed against the path with no separator is still read for terms and shapes. Under `read`, the default, nothing is recognised and every string is judged whole. The knob is read before any output, and a value outside the two refuses at exit 2.
>
> - **Why a recognised shape and not a prefix list.** A consumer-written prefix cannot hold the hash, which changes with every toolchain, and a prefix wide enough to survive it, `/rustc/`, exempts a home path or a registry path a leak puts beside it. The kit owns the shape, so it stays exact.
> - **Why the span and not the run.** A run can carry the path beside an unrelated string; skipping the whole run would hide the neighbour.
> - **Honest limit.** The span ends at the first `.rs`, so a path whose directory carries `.rs` is cut short and its tail judged: the recognition over-reports and never under-reports. A path without `.rs` is not recognised.

The clean line gains, under `skip`, the skipped count after the shape count: `…; none carry the <n> deny term(s) or <m> shape(s); <k> toolchain path(s) skipped)`. Under `read` it is unchanged. A finding record is unchanged, a piece's hit carrying the piece's own offset.

`native/src/gates/binary_strings.rs` reads the knob in `inner` beside the floor, refusing as `floor_policy` refuses, and `scan` cuts each run at its recognised spans before the token and shape reads.

### (3) The cases {mechanical}

**Not yet applied.** The pair binds `GATE_SDK_STRINGS_TOOLCHAIN = skip` and gains a non-ELF output carrying a toolchain path, with `fmt` in `terms.list`:

- `good/`'s output carries the path alone, and the clean line reads `1 toolchain path(s) skipped`;
- `bad/`'s output carries the path with a term packed directly after its `.rs`, and the record names the term at the neighbour's offset.

`check-binary-strings.test.sh` gains the residue: the same `good/` output under `read` hits `fmt`, a third value refuses at 2, a hash of 39 digits is not recognised and hits, and a span with no `.rs` is not recognised. The crate's unit tests hold the cut: a shape matching across the cut matches neither piece. gate-sdk/SPEC.md §check-binary-strings' pair paragraph is re-phrased to name the cases.

## Producers and consumers

- **`GATE_SDK_STRINGS_TOOLCHAIN`.** Producer: the consumer's knob file, else `read`. Consumers: `check-binary-strings`; `--emit knob-roster`.
- **The skipped count.** Producer: the scan. Consumer: the clean line alone.
- **Point 2, roster-holding readers.** gate-sdk/SPEC.md §Layout and configuration's knob bullets and the knob table in `native/src/knobs/gate_sdk.rs`. Probe: `git grep -n "GATE_SDK_STRINGS_FLOOR" -- gate-sdk/SPEC.md native/src/knobs/gate_sdk.rs`.
- **Point 5, narrowing.** Under `skip` a term or shape inside a recognised span no longer hits. The narrowing is the consumer's selection, the default `read` keeps every verdict, and the exempt bytes are the kit's exact shape, never a consumer pattern.

## Existing sections updated

Roster probe: `git grep -ln "GATE_SDK_STRINGS_FLOOR" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §check-binary-strings — the recognition paragraph, the clean line and the pair paragraph (deltas 2 and 3).
- `native/src/knobs/gate_sdk.rs` — the row (delta 1).
- `native/src/gates/binary_strings.rs` — the knob read, the cut and the count, and the unit tests (deltas 2 and 3).
- `native/src/gates/mod.rs` — the `check-binary-strings` registry row's declared knob slice (delta 1).
- `gate-sdk/gate-tests/check-binary-strings` and `gate-sdk/gate-tests/check-binary-strings.test.sh` — the cases (delta 3).
- `.workflow/release-declarations.md`, Knob changes: `GATE_SDK_STRINGS_TOOLCHAIN` — new, default `read`. Problem: a deny term naming a Rust std module hits every Rust binary. Probe: none decides it, since the default keeps the verdicts (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 1 and 2).

## Retired spellings

- None — the knob and the recognition are added beside the string and hit rules, which stand.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the knob bullet states its values and default alone.
- [ ] **Merged with no information lost** — the shape, the cut and their grounds are stated once, in §check-binary-strings.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `strings-toolchain-skip` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
