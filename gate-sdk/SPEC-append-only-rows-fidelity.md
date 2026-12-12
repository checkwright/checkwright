# SPEC amendment: append-only-rows-fidelity

Pairs `append-only-rows-fidelity`. `check-append-only-rows` departs from its section in three places, and each lets an edited shipped row pass: the glob precedence the section states never reaches the gate, the `#` skip reads trimmed text, and both versions are compared after lossy decoding. The gate is unreleased, so this lands before its first release reads it.

**Direction (queue entry, and the lead's spec dispatch):** rule the precedence by whichever reading leaves an adopter fewest surprises, honoring declared order only if the keyed-knob loader exposes it cheaply; test `#` on the raw line; compare bytes or refuse non-UTF-8; a fixture case for each.

**Settled here.**

- **Declared order is not cheap, so the precedence reads no order.** The knob file resolves a keyed knob's pairs sorted by key, the order the wire carries (gate-sdk/SPEC.md §The knob file), and the loader sorts each pair in as it reads it. Carrying declared order to a gate would change the wire every keyed reader parses.
- **The sort is no better a contract.** Keys sort by byte, and `*` sorts before every letter, so `*.sql = line` would outrank `migrations/* = file`, the reading the queue entry found and the opposite of what an adopter writing a specific glob expects.
- **The stricter grammar wins.** A byte-identical file keeps every row, so `file` holds all that `line` holds and more. A path any `file` glob matches is held as `file`, and overlap can only add protection. An adopter who wants one file in a `file` directory held as `line` narrows the `file` glob instead of outranking it.
- **Bytes, never a refusal.** Comparing bytes needs no encoding, while refusing non-UTF-8 would bar a `line` file kept in a legacy encoding, which needs the protection as much as a UTF-8 one. Decoding is for the printed finding alone.

**What the tree does today**, each with the probe that settled it:

- The loader sorts keyed pairs: `grep -n 'm.sort()' native/src/knobs/mod.rs` prints the insertion sort in the layer reader, and `grammar_of` in `native/src/gates/append_only_rows.rs` takes the first match of that sorted list.
- The `#` test trims: `unplaced` and the clean line's row count both test `trim().starts_with('#')` in the same module.
- Both versions decode lossily: the module's `rule` passes each through `String::from_utf8_lossy` before `unplaced`.
- The tree already tracks non-UTF-8 fixture files: `git ls-files -z | xargs -0 file -N --mime-encoding | grep ': binary$'` lists `.bin` files under `gate-sdk/gate-tests/`.

## What changes

### (1) A path a `file` glob matches is held as `file` {design-bearing} {user-facing: the lead's spec dispatch, pick the precedence that leaves an adopter fewest surprises}

**Not yet applied.** In gate-sdk/SPEC.md §check-append-only-rows, the **Paths** bullet becomes:

> - **Paths** are the base tree's paths matching a declared glob, so a file deleted since the base is still read. A path any `file` glob matches is held as `file`, since a byte-identical file keeps every row, so the precedence reads no order and a keyed knob keeps none (§The knob file). `migrations/* = file` beside `*.sql = line` holds `migrations/001.sql` byte-identical. A consumer keeping one file there as `line` narrows the `file` glob, say to `migrations/0*.sql`, instead of outranking it.

In `native/src/gates/append_only_rows.rs`, `grammar_of` answers `file` where any `file` glob matches the path, else `line` where a `line` glob does, else none.

### (2) `line` rows are read as bytes, `#` tested on the raw line {design-bearing} {user-facing: the queue entry's deliverable, the raw-line `#` test and a byte comparison}

**Not yet applied.** In gate-sdk/SPEC.md §check-append-only-rows, the **`line`** bullet becomes:

> - **`line`.** Both versions are split at `\n` with a trailing `\r` dropped, and compared as bytes, never decoded. A base row is a line that is not blank (spaces and tabs only) and whose first byte is not `#`, so an indented `  #` line is a row. The rows must appear among the index file's lines in base order, extra lines anywhere between them. Each base row the subsequence check cannot place is one red. Its text prints with each invalid UTF-8 sequence as U+FFFD, and the clean line counts rows by the same test.

In the module, `unplaced` and the clean line's count share one row predicate over the raw bytes, and the finding alone decodes, lossily.

### (3) Fixture cases and unit tests {mechanical}

**Not yet applied.** In `gate-sdk/gate-tests/check-append-only-rows/`:

- Both cases' knob files gain `*.sql = line` beside `migrations/* = file`, a `line` glob that sorts first. `bad/` adds a migration whose base copy gains a line in the index and reds `edited shipped file`. `good/` adds a new migration and stays clean.
- `bad/pins.txt` edits a base row opening `  #`, which reds `edited shipped row`. `good/` edits a line whose first byte is `#`, which stays clean.
- A `line` file named with a `.bin` extension, the shape the tree's existing non-UTF-8 fixtures take, declared by its own glob: in `bad/` a row differs from its base copy in one invalid byte (`\xff` against `\xfe`) and reds, in `good/` it is unchanged and stays clean.
- `bad/expect.txt` gains one line per new red, and `good/expect.txt`'s clean line carries the new shipped file and row counts.

In the module, the unit test `the_first_glob_names_the_grammar_and_a_stray_grammar_refuses` becomes a test that a `file` glob wins whatever its sort position, keeping the stray-grammar refusal. `a_base_row_must_survive_in_order_with_additions_anywhere` gains an indented-`#` row and a two-invalid-bytes row, and keeps its CRLF case.

## Producers and consumers

- **The grammar a path takes.** Producer: `grammar_of`, from the consumer's `GATE_SDK_APPEND_ONLY_FILES` pairs as the knob loader resolves them. Consumer: the gate's `rule`, which picks the `file` or `line` comparison. No other reader: `grep -rn 'grammar_of\|append_only_rows::' native/src` prints the module, the registry row in `native/src/gates/mod.rs`, and the validator in `native/src/knobs/gate_sdk.rs`, which reads `refusals` only.
- **The row predicate.** Producer and consumer are the module alone: the subsequence placement and the clean line's count.
- **The finding.** Unchanged in shape, `edited shipped row: <path>:<n> (in <label>): <row>`. Its readers are the pre-commit hook and the battery, and the fixture runner's `expect.txt`.
- **The release declaration.** The gate's bullet in `<workflow-dir>/release-declarations.md` states neither the precedence nor the row test (`grep -n 'check-append-only-rows' .workflow/release-declarations.md`), and the gate has not shipped, so no declaration moves.

## Existing sections updated

- `gate-sdk/SPEC.md` — §check-append-only-rows's **Paths** bullet (delta 1) and **`line`** bullet (delta 2).
- `native/src/gates/append_only_rows.rs` — `grammar_of` and its `spec:` line (delta 1), `unplaced`, the row count and the finding's decoding (delta 2), and both unit tests (delta 3).
- `gate-sdk/gate-tests/check-append-only-rows/` — the new cases (delta 3).
- `docs/gate-sdk/SPEC.md` — the on-site mirror, regenerated with `--emit docs-mirror --write` (deltas 1 and 2).

Probe for the roster: `grep -rn 'APPEND_ONLY\|grammar_of\|globs match takes the first' --include=*.rs --include=*.md --include=*.gate --include=*.knobs --include=*.list .` over the tracked tree, excluding `native/target`.

## Retired spellings

- `globs match takes the first` — the precedence wording delta 1 replaces, in gate-sdk/SPEC.md, its mirror and the module's `spec:` line (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Merged with no information lost** — the merged section reads as one document, its grounds placed in its prose.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `check-amendment-retired-spelling` green over the tracked tree.
- [ ] **Gaps filed** — cross-component gaps found during the work filed as debt.
- [ ] **Entry moved** — `append-only-rows-fidelity` moves to Done in a stage before the drain stage, once the battery, gate-sdk's fixtures and the crate tests are green.
