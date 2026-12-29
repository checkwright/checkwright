# SPEC amendment: a retiring file held to its merge base

Amends **gate-sdk/SPEC.md** §check-config-surface and §Layout and configuration, for queue entry `retiring-file-base-hold`, so that a change cannot add a key to a retiring config file by adding its baseline line in the same change.

**Stage decisions:**

- **The contract is the queue entry's, agreed with the adopter who asked** (lead decision, 2026-12-29). This amendment names the knob and settles what the entry leaves open. It changes none of it.
- **The knob is `GATE_SDK_CONFIG_BASELINE_HOLD`, `off` or `base`.** It stands beside the four knobs it serves and names what is held, the baseline. A word and not a flag leaves room for another point to hold to.
- **The hold is read ahead of the gate's disarmed exit**, so a change that empties `GATE_SDK_CONFIG_DECLARED` does not release a file that was retiring at the merge base.
- **The merge base's elements are split by the merge base's own retiring paths**, since the longest path heading an element decides its key.
- **One finding per key.** A key in neither baseline prints the hold's line alone.
- **This repo leaves it off.** It retires no file.

## What changes

### (1) The hold {design-bearing} {user-facing: lead decision, 2026-12-29}

gate-sdk/SPEC.md §check-config-surface gains, after **The assertions** and ahead of **Refused at exit 2** (**Not yet applied**):

> **The baseline can be held to the merge base.** `GATE_SDK_CONFIG_BASELINE_HOLD` is `off`, the default, or `base`. Under `base` the gate is a since-base reader (§The since-base corpus): it takes `--base <ref>`, else `GATE_SDK_BASE_REF`, and reads the committed gate-sdk knob file as the merge base holds it. For each path that was retiring there and is still tracked:
>
> - every key the file holds now is in the baseline the merge base gave that path. Else `<path>:<line>: key '<key>' is not in the baseline retiring <path> had at <commit> — put it in <declared> (owner <owner>)`, and a baseline line the change adds does not admit it;
> - the path is still listed. Else `<knob file>: <path> was retiring at <commit> and is still tracked — list it again, or remove the file`.
>
> The hold is on keys, not lines, so a value can change and a renamed key is red. A file first listed in the change passes with its whole baseline, and so does every file where the merge base has no knob file. The clean line adds the count of files held and the commit. It is read ahead of the disarmed state, so emptying the declaration in the change releases nothing. `--base` under `off` is a usage error, since nothing would read it.

### (2) The refusals and the limits {mechanical}

In the same section:

- **Refused at exit 2** adds: a hold value that is neither `off` nor `base`; and, under `base`, a ref §The since-base corpus refuses and a merge base whose knob file the grammar refuses.
- The invariant's sentence "coupling its four knobs" stays true, since the hold widens no corpus and the descriptor's `trigger=*` runs the gate on every commit.
- The first two sentences of **Honest limits** become (**Not yet applied**):

  > The baseline is hand-edited, so with the hold off a commit can grow it beside the key it admits, as a visible knob-line edit. The hold does not follow a renamed file, which is a new path. It checks nothing in a push already on the base branch, where the merge base is the pushed commit. The change it judges can turn it off, and a file moved from retiring to declared needs that or a removal. A clone too shallow to hold the merge base is refused. Arming reads the declaration alone, so under `base` with an empty declaration `doctor` names the gate disarmed while the hold still judges.

In §The since-base corpus, the paragraph on a head commit names `check-config-surface` among the readers that keep the working tree.

### (3) The knob {mechanical}

§Layout and configuration gains, after the line on the four knobs (**Not yet applied**):

> - `GATE_SDK_CONFIG_BASELINE_HOLD` (default `off`): `base` holds each retiring file to the key baseline its merge base gave it (§check-config-surface). An empty value takes the default.

`GATE_SDK_BASE_REF`'s line stands, since it names every since-base reader.

### (4) The crate {mechanical}

- `native/src/knobs/gate_sdk.rs`: the scalar row, `.empty_takes_default()`, its value checked beside the other two-valued knobs.
- `native/src/gates/config_surface.rs`: `--base <ref>` as the one argument. The hold reads the merge base through `since_base::resolve` and `Base::blob` on the kit's committed layer path, and parses it with `knobfile::parse`. It reuses the member's own split of a retiring value, of a baseline element and of a file's keys.
- `native/src/gates/mod.rs`: the member's knob roster gains the hold and `GATE_SDK_BASE_REF`, and its usage the option.

### (5) Tests and declaration {mechanical}

A new `gate-sdk/gate-tests/check-config-surface.test.sh` over a scratch repository, since a fixture pair holds no history. The fixture pair keeps its two trees with the hold off.

- **Red:** a new key with its baseline line, committed and uncommitted; a renamed key; a path dropped from the retiring list with its file kept; the same with the whole declaration emptied; and a second retiring path whose name begins with the first's.
- **Clean:** the first case with the hold off; a key removed with its line; a changed value; a file first listed with its whole baseline; a retiring file removed with its lines; no knob file at the merge base; and a run on the base branch after the push. One clean run's line is read for the count of files held and the commit.
- **Exit 2:** another value; an unresolved ref under `base`, and the same ref unread under `off`; `--base` under `off`; and a merge base whose knob file does not parse.
- `--base` outranks the knob, and `GATE_SDK_APPEND_ONLY_BASE` moves nothing.

The unreleased declaration records the knob and its option, off by default.

## Producers and consumers

- **The knob** — producer: a consumer's gate-sdk knob file or environment. Consumer: `check-config-surface`.
- **The merge base's knob file** — producer: the commit the change branched from. Consumer: the hold. Its path is the committed layer's, so a tree whose locator points outside the work tree has none there and holds nothing.
- **`GATE_SDK_BASE_REF`** — gains one reader. Its default and the other readers do not change.
- **The narrowed assertion.** Under `base` a retiring file's allowed keys are the intersection of the two baselines, since the plain assertion still runs. Each such file has a satisfying state, its own keys at the merge base.

## Existing sections updated

The roster was drawn from `git grep -n "config-surface\|config_surface\|GATE_SDK_CONFIG_" -- ':!docs/posts'`.

- `gate-sdk/SPEC.md` §check-config-surface — the hold, the refusals, the limits (deltas 1 and 2).
- `gate-sdk/SPEC.md` §Layout and configuration — the knob's line (delta 3).
- `gate-sdk/SPEC.md` §The since-base corpus — the list of readers that keep the working tree (delta 2).
- `native/src/knobs/gate_sdk.rs`, `native/src/gates/config_surface.rs`, `native/src/gates/mod.rs` — the knob and the read (delta 4).
- `gate-sdk/gate-tests/check-config-surface.test.sh` — new (delta 5).

`doctrine-kit/DOCTRINE.md`, `gate-sdk/README.md`, `gate-sdk/smoke/install.sh` and `scripts/gate-sdk-config.knobs` name the gate and stay true. The generated knob roster and enforcement page are regenerated.

**Refused:** holding baseline lines in place of keys, which would let a file's key be renamed under an untouched line count; the shrink hold of `check-append-only-rows`, whose rows need a blank where a count baseline has a tab; and arming the hold by default, which would refuse a tree whose base branch is not `main`.

## Retired spellings

- `The gate makes that growth a visible knob-line edit` — the honest limit's sentence (delta 2).

## Definition of Done

- [ ] **Causal completeness.** The knob, the option and the merge base's knob file each have the producer and consumer named above.
- [ ] **Off is unchanged.** With the knob unset the gate resolves no ref, and its output is byte for byte what it was.
- [ ] **The contract holds.** Each sentence of the queue entry's four bullets has a case above.
- [ ] **Declared.** The unreleased declaration carries the knob, in the building commit.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Removals propagated.** No text still says that a commit can always grow the baseline.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit.
- [ ] **Entry moved.** `retiring-file-base-hold` is moved to Done in a stage before the drain stage.
