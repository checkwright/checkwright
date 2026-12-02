# SPEC amendment: verdict-key-knobs

Pairs `verdict-key-knob-files`. `--run` reads each static kit's two knob layers, the gitignored `<stem>-config.local.knobs` overlay among them, but the verdict key names tracked content alone: `treeId` is the tree `HEAD` names, `worktree` reads `clean` past an untracked file, and `gateSet` digests the members' files. A stored or carried pass can therefore rest on host-local knob values the key does not name. This amendment folds every knob layer file the run can read into `gateSet`, so a key moves when a layer's content does. Of the entry's two arms it takes the key field, not the refusal: this repo and any adopter keeping an overlay would never store a verdict under the refusal.

**What the tree does today**, each bullet with the probe that settled it:

- `provenance::gate_set` digests `gate-set v1`, the scope word, the source stamp and one line per selected member, and no knob file (`native/src/provenance.rs`). The verdict store's file name digests `verdict-key v1`, `treeId`, `tool.version` and `gateSet` (`file_name` in `native/src/verdict_store.rs`).
- Each static kit reads two layers: the tracked one, `<KIT>_KNOB_FILE` or `<gates-dir>/<stem>-config.knobs`, and the overlay, `<KIT>_LOCAL_KNOB_FILE` or `<gates-dir>/<stem>-config.local.knobs` (`load` in `native/src/knobs/mod.rs`). The paths are resolved inside `load` and not exposed.
- gate-sdk/SPEC.md §run-gates states the gap as the key's honest limit: an untracked file a member reads and a knob set in the environment are in no key field. The provenance block's honest limits repeat it.
- This repo keeps four overlays (`ls scripts/*.local.knobs`), so a refusal to store while an overlay is read would end storing here.
- `gateSet` has two producers, the run arm (`set_members` in `native/src/runner.rs`) and `--verdict-key`, which takes the run's own code. A `--run-validate` Statement carries none, so evidence-kit's gate-run predicate does not move (evidence-kit/SPEC.md §The gate-run predicate embeds the block whole).
- `gateSet` folds in `tool.sourceStamp`, so every new binary already moves every key. No stored verdict outlives an upgrade that this change could strand.

## What changes

### (1) The knob layers in `gateSet` {design-bearing} {user-facing: the entry's deliverable, its first arm, a key field digesting every knob file the run read, with the verdict key moving}

**Not yet applied** — gate-sdk/SPEC.md §run-gates' provenance table row `gateSet` is rewritten:

> | `gateSet` | the digest of the gate set that judged and the configuration it read: SHA-256, 64 lowercase hex characters, over the newline-terminated lines `gate-set v2`, the run's `scope` word, `tool.sourceStamp` (`-` where absent), one line per selected member in registry order, `<name> <file> <argv>`, then one line per static kit's knob layer whose file exists, `knob-file <kit> <layer> <digest>`. `<file>` is the SHA-256 of the file the member resolved to (its `.gate` descriptor or its script, `-` for a member resolving nowhere), and `<argv>` is the SHA-256 of its forwarded arguments, each NUL-terminated. `<kit>` is the kit's root name, `<layer>` is `tracked` or `local`, and `<digest>` is the SHA-256 of the layer's file, the kits in table order and `tracked` first | the `--run` arm's selection and resolution, and the knob layers as the run resolves them; absent from every other producer, and where a resolved member's file or a present layer's file cannot be read |

The bullet *`gateSet` digests the source stamp* in *The two content keys* gains a sentence:

> **It digests each knob layer's content, not its path**, since an overlay is how a host sets values the tree does not hold, and two hosts holding the same values at different paths judge alike.

§run-gates' verdict store bullet *Why the key is the three fields* is rewritten:

> - **Why the key is the three fields.** `treeId` is the content judged, `gateSet` the gates, their resolved files and the knob layers they read, and `tool.version` the binary that ran the compiled ones. A rerun with all three equal judges the same thing, so its verdict is the stored one. The key's honest limits are the fields' own: a knob set in the invoking environment, and an untracked file a member reads other than a knob layer, are in none of them (the `treeId` and `gateSet` rows, below). A consumer kit's own config file is such a file. Nor is the build target: `gateSet` digests `tool.sourceStamp` and not `tool.target`, so two targets built from one source share a key.

The block's honest-limits paragraph's last sentence is rewritten:

> The two content keys follow `worktree`'s tracked-only read, but for the knob layers: an untracked file a member reads is outside `treeId`, a static kit's knob layer is in `gateSet` wherever it lies, and a knob value set in the invoking environment is in neither key.

The run reads each layer's digest beside its member files, before the first member and again after the last, so an overlay edited while the members run moves the second reading and the run stores nothing, as for any moved key.

### (2) The verdict contract's version {design-bearing} {user-facing: the lead's ruling on the audit, 2026-12-02 — a widened key coverage is a minor, so the contract moves to `1.3.0` and a minor trigger names it}

**Not yet applied** — the verdict contract moves to `1.3.0`, since `gateSet` now answers for the knob layers and a reader trusting a carried verdict can ask which logs promise that. §run-gates' version bullet *The **minor** rises when …* gains a trigger, *or a key field's coverage widens*, since no existing trigger licenses the bump: widening what a key names adds a promise and removes none, as an added field does. The version paragraph's *`1.2.0` today* reads `1.3.0`, and its note list gains: *The note for `1.3.0`: `gateSet` digests every static kit's knob layer, so an overlay's content moves the key.* `sarif::CONTRACT`, the four `docs/contracts/verdict/v1/` goldens' `verdictContract` and their unit test move with it. The verdict-key and verdict-lookup documents keep `contract` `1.0.0` and their goldens, since their shape is unchanged and `gateSet` is an opaque operand to them.

### (3) The layer resolution and the digest {design-bearing}

**Not yet applied** — the two path resolutions inside `load` move to one function in `native/src/knobs/mod.rs`, returning each static kit's tracked and local path, which `load` and the new `layer_files` both call, so the digest reads the files the members' reads open. `provenance::gate_set` takes the layer lines beside the members. `set_members` in `native/src/runner.rs` reads each present layer's SHA-256 and folds an unreadable one into an absent `gateSet`, as it folds an unreadable member file.

### (4) The cases {mechanical}

**Not yet applied** — the `gate_set` unit test's expected body takes the `gate-set v2` header and a `knob-file` line, and asserts that a layer's content moves the digest while its path does not. `gate-tests/verdict-store.test.sh` gains a case: `--verdict-key` before and after writing an untracked `gate-sdk-config.local.knobs` in the scratch registry prints two `gateSet` values while `treeId` is unchanged, and `--verdict-lookup` of the second key answers `absent` after a run stored under the first.

## Producers and consumers

- **The `knob-file` lines.** Producer: the run arm and `--verdict-key`, through `layer_files` (delta 3). Consumers: the store's file name, `--verdict-lookup`'s operand and the SARIF log's provenance block, each through `gateSet` unchanged in shape.
- **`1.3.0`.** Producer: `sarif::CONTRACT` (delta 2). Consumers: the log's readers, which accept any `1.x`. `run_consumer_smoke` checks the major alone (`native/src/emit/run_consumer_smoke.rs`).
- **Point 2, roster-holding readers.** None: no roster lists the gate-set lines. Probe: `git grep -n -e 'gate-set v1' -e gateSet -- native/src '*.md'`.
- **Point 5, narrowing.** A key now moves where it did not, so a lookup answers `absent` where it answered a stored verdict. That is the fix. No red condition moves.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §run-gates — the `gateSet` row, *The two content keys*, *Why the key is the three fields*, the block's honest limits, the minor bump's trigger and the contract version note (deltas 1 and 2).
- `native/src/provenance.rs` — `gate_set` and its unit test (deltas 1 and 4).
- `native/src/knobs/mod.rs` — the shared resolution and `layer_files` (delta 3).
- `native/src/runner.rs` — `set_members` (delta 3).
- `native/src/sarif.rs` and `docs/contracts/verdict/v1/*.sarif` — the version (delta 2).
- `gate-sdk/gate-tests/verdict-store.test.sh` — the overlay case (delta 4).
- `.workflow/release-declarations.md` — a behaviour-change bullet: the verdict contract's `1.3.0` and the moved key (deltas 1 and 2).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- `gate-set v1`, the digest's header line, becomes `gate-set v2` (deltas 1 and 4).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — no new message.
- [ ] **Merged with no information lost** — the row and the limits are rewritten, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `verdict-key-knob-files` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
