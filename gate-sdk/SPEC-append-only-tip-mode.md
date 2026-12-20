# SPEC amendment — check-append-only-rows may hold the index to the base ref's own tip

Amends `gate-sdk/SPEC.md` §check-append-only-rows for queue entry `append-only-base-tip-mode`. The gate holds the index to `git merge-base <base> HEAD` and refuses at exit 2 where the two share no history. An adopter whose run tree shares no history with its base ref (a tree assembled from an export, a squashed mirror) cannot hold its append-only rows at all.

**A mode knob beside the base, not a second base knob (ruled accept-reshaped on the entry).** The mode chooses which commit of the base's history is held, and the ref stays the one knob that names the history. `merge-base` stays the default, so no tree that runs today moves.

Refused:

- *Falling back to the tip where no merge base exists.* A tree that shares history would then be held to a different commit by accident of its history, and a red set would move with an unrelated fetch. The consumer chooses the reading.
- *Fetching under `tip`.* The gate never fetches under either mode; the network stays the operator's act.

## What changes

### (1) `GATE_SDK_APPEND_ONLY_BASE_MODE` selects the held commit {design-bearing} {user-facing: an adopter's unrelated-history tree may run the gate, ruled accept-reshaped on the queue entry}

`gate-sdk/SPEC.md` §check-append-only-rows' **Base** bullet is replaced by (**Not yet applied**):

> - **Base.** `GATE_SDK_APPEND_ONLY_BASE`, default `origin/HEAD`, resolved to a commit with `git rev-parse --verify`. `GATE_SDK_APPEND_ONLY_BASE_MODE` chooses the commit held, `merge-base` (default) or `tip`; any other value is exit 2 naming the knob. Under `merge-base` the gate holds the index to `git merge-base <that commit> HEAD`, as §The since-base corpus does: a branch behind its base is held to the rows it branched from, never to the base's newer ones, and one sharing no merge base with `HEAD` is exit 2 naming the knob and the ref. Under `tip` it holds the index to that commit itself and takes no merge base, so a tree sharing no history with the ref runs. The gate never fetches: setting the ref reads the network, an outward act left to the operator.

The fallback bullet's two sentences on the merge bases are replaced by (**Not yet applied**):

> Each candidate is read in the knob's mode, its merge base or its tip. Where both give one, the upstream's is the base only where it descends from the remote HEAD's, else the remote HEAD's is.

The **Red** bullet's label sentence is replaced by (**Not yet applied**):

> Red names the path, the row's base line number and text for `line`, and the held commit's twelve-character abbreviated hash: `edited shipped row: <path>:<n> (in <base label>): <row>` or `edited shipped file: <path> (in <base label>)`. The base label is `merge base <hash>` or `tip <hash>` by mode, and `… of <ref>` where a fallback supplied the base, in the red and clean lines, so a reader can tell which commit it was held to.

The table's lead-in reads "against the held commit's", the ledger honest limits' first sentence reads "It is held to the base commit and to no commit between, so a row lowered and raised again on one branch passes up to the count the base holds", and the merge paragraph opens "**Under `merge-base`, a merge is held twice, to two bases.**" (**Not yet applied**).

### (2) The tip mode's honest limit {mechanical}

`gate-sdk/SPEC.md` §check-append-only-rows' **Honest limits** paragraph gains (**Not yet applied**):

> Under `tip` a tree behind its base is held to rows it has not yet merged: each `line` row and `file` file the base added since is red as missing, and a ledger count the base lowered since is red as raised, until the tree takes the base's commits.

### (3) The knob row {mechanical}

`gate-sdk/SPEC.md` §Layout and configuration's append-only knob line gains, after the base (**Not yet applied**):

> `GATE_SDK_APPEND_ONLY_BASE_MODE` (`merge-base` or `tip`, default `merge-base`): whether it holds the base's merge base with `HEAD` or the base itself.

The section's knob sentence reads "Its knobs are `GATE_SDK_APPEND_ONLY_FILES`, `GATE_SDK_APPEND_ONLY_BASE` and `GATE_SDK_APPEND_ONLY_BASE_MODE`." Fixture mode is unchanged: a base directory takes no commit under either mode.

## Producers and consumers

- **Producers:** the consumer, who sets the knob in its tracked knob layer; the knob table's default.
- **Consumers:** the gate's base resolution (`merge_base` in `native/src/gates/append_only_rows.rs`, which takes the mode, and `Base::label`); the knob validator, which refuses a third value; `--emit knob-roster`, `--emit hook-knobs` and the docs knob tables, which list it from the table; the registry row's declared knobs.
- **Red on narrowing:** none. The default is today's reading, so a tree that leaves the knob unset runs as before; a tree choosing `tip` meets the honest limit in delta 2 by choice.
- **Release surface:** `.workflow/release-declarations.md` gains a Knob changes bullet, ``- `GATE_SDK_APPEND_ONLY_BASE_MODE` — new``, naming both values and the default.

## Existing sections updated

The roster is from `git grep -n "GATE_SDK_APPEND_ONLY_BASE" -- ':!docs/posts' ':!TASK-QUEUE.md'`.

- `gate-sdk/SPEC.md` §check-append-only-rows — deltas 1 and 2.
- `gate-sdk/SPEC.md` §Layout and configuration, the append-only knob line — delta 3.
- `native/src/knobs/gate_sdk.rs` — delta 3, the row beside `GATE_SDK_APPEND_ONLY_BASE` and the value check in `validate()`, in the form `GATE_SDK_MIGRATION_UNRELATED_REFS`' check takes.
- `native/src/gates/mod.rs` — delta 3, the registry row's declared knobs gain the mode knob.
- `native/src/gates/append_only_rows.rs` — delta 1, the mode read in `merge_base` and the fallback, `Base::label`'s two spellings, and its unit tests over the mock `Refs`: the tip held, the fallback's descent rule over tips, and an unrelated history clean under `tip`.
- `gate-sdk/gate-tests/check-append-only-rows.test.sh` — delta 1, a sandbox case: an unrelated-history tree clean under `tip` with its rows kept and red with one edited, its red naming `tip <hash>`; the existing no-merge-base refusal stays the `merge-base` case. Delta 2, a case of a tree behind its base red under `tip`.
- `.workflow/release-declarations.md` — delta 3.
- `docs/gate-sdk/SPEC.md` and `docs/llms-full.txt` — deltas 1 to 3, regenerated.

## Retired spellings

- None — a knob is added and the default reading keeps its label.

## Definition of Done

- [ ] Deltas 1 to 3 merged with no information lost.
- [ ] Unit tests and the sandbox cases above green, the third value refused at exit 2.
- [ ] Battery and the gate-sdk suite green.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, the entry moved to Done before the drain stage.
