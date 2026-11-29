# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-procedure-declaration` — new in canon-kit: on the files `CANON_KIT_PROCEDURE_GLOBS` names, a procedure section opens with `Procedure: <command>` or `Procedure: steps`. It reds a steps procedure past `CANON_KIT_PROCEDURE_STEPS_MAX` steps or with none, an undeclared step list under a heading `CANON_KIT_PROCEDURE_HEADINGS` selects, a declaration off the section's first line or with no command, and a declared command whose repo-relative path the index does not track or whose verb the command-liveness verb source lacks. An empty glob set reads `0 file(s)`. Nothing to do; to hold a README's procedures, name it in the glob knob and register the gate (canon-kit/SPEC.md §check-procedure-declaration).

## Knob changes

- `CANON_KIT_PROCEDURE_GLOBS` — new: the files `check-procedure-declaration` reads, an array of globs, default empty. `CANON_KIT_PROCEDURE_HEADINGS` — new: an array of EREs selecting the headings whose step lists must be declared, default empty, which turns that arm off. `CANON_KIT_PROCEDURE_STEPS_MAX` — new: the steps a steps procedure may hold, a non-negative integer or `off`, default `2`; any other value stops every canon-kit gate at exit 2. Nothing to do unless you arm the gate.

## Behavior changes

- **`--emit test-shard-plan` and `--merge-test-shards`** — new: spread a Rust workspace's tests over N shards and prove the run whole. `--emit test-shard-plan --shards <n>` splits a test list you build (JSON Lines, one canonical key per unit, in byte order) into a versioned plan by a hash of each unit's key; `--merge-test-shards <plan> <result>...` judges your shards' result documents against it into one verdict, exit 1 naming each missing, duplicated or failed shard and 2 for results cut from another plan. The three contracts, their schemas, malformed fixtures and a key-escaping golden are `docs/contracts/test-shard-plan/v1/`, `test-shard-result/v1/` and `test-shard-verdict/v1/` (evidence-kit/SPEC.md §The test shards). Nothing changes for a caller that does not run them.
