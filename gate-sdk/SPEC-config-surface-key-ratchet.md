# SPEC amendment: config-surface-key-ratchet

Pairs `config-surface-key-ratchet`. Nothing holds a consumer to one declared config file per owner. A second file with the same owner grows key by key. The nearest gate, context-kit's `check-surface-ratchet`, ratchets a governed document's size and never a key set. This amendment adds a doctrine rule, one declared config file per owner, and a native member, `check-config-surface`. The member holds each retiring file to a key baseline that may only shrink and, where a consumer names a corpus, reds a config file no owner declares. It ships `on-surface`, so a consumer selects it, and its sweep ships off.

**Direction (queue entry):** a doctrine rule (one declared config file per owner; another with the same owner is retiring, never extended) and a native member. The consumer declares each config file with its owner, plus a retiring list. Each retiring file's key set is a baseline that may only shrink. A new key in a retiring file, or a new undeclared config file (shell-sourced `KEY=value`, TSV tables, host lists), reds, naming the owner's declared file. It is consumer-selectable, with off among the choices. Fixture: declare `main.toml`, and retire `legacy.conf` with keys A and B. Adding C reds, and removing B shrinks the baseline. Spec reconciles this repo's one-knob-file-per-kit pattern, with each kit its own owner, and settles the member's owning kit. Settled here: gate-sdk owns the member, and doctrine-kit owns the rule.

**What the tree does today**, each bullet with the probe that settled it:

- No doctrine rule speaks to config files per owner. Rule 21 governs how a config file is edited, not how many an owner keeps. Probe: `grep -n "^[0-9]*\. \*\*" doctrine-kit/DOCTRINE.md`, read for config, owner and surface.
- `check-surface-ratchet` reads a ceiling file of sizes over the governed surfaces and never parses keys. Probe: `cat context-kit/checks/check-surface-ratchet.gate`, read against context-kit/SPEC.md §The surface ratchet.
- The knob-file grammar refuses a keyed pair given twice in one file at exit 2, and a keyed knob takes no environment override. Probe: gate-sdk/SPEC.md §The knob file.
- gate-sdk is in every selection: `--without-kit gate-sdk` is refused. Probe: installer/SPEC.md §Selecting kits and gates, the refusal roster.
- This tree tracks one `<stem>-config.knobs` per kit under the gates directory, beside the fixture copies under `gate-tests/`, and `graph-vocab.knobs`, a document and no kit's knob file (gate-sdk/SPEC.md §check-graph). Probe: `git ls-files 'scripts/*-config.knobs'` lists 10 outside `gate-tests/` and 28 inside it. The `.local.knobs` overlays are gitignored.

## What changes

### (1) The doctrine rule {design-bearing} {user-facing: the queue entry's direction, a doctrine rule that one config file per owner is declared and another with the same owner is retiring, never extended}

**Not yet applied.** doctrine-kit/DOCTRINE.md §Engineering-craft rules gains a rule after *A guard refuses what it cannot read*:

> 48. **One declared config file per owner.** Each owner of configuration declares one file for its keys. An owner is whatever decides which keys a file may hold. That is the party that may write the file or, where one party writes for several components, the component whose keys it sets. A second file with the same owner is retiring: its keys move to the declared file and it gains none, so its key set only shrinks until the file is gone. A file that a different owner holds to bound the first, such as a guard's configuration the guarded party cannot edit, is that owner's declared file and stays apart. Which files a consumer declares and retires, and whether it sweeps for undeclared ones, is the adopter's calibration.
>
>     *Under agent work:* an agent adding a setting puts it in the file nearest its task, and a second file that already holds a few keys reads as the place for one more. Each addition is small and passes review, and the surface splits key by key until no reader knows which file holds a value. A baseline the file may not exceed turns each addition into a red at the commit that makes it.
>
>     *Enforced by:* `check-config-surface` ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §check-config-surface), which holds each retiring file to its key baseline and, where a consumer names a corpus, reds a config file no owner declares. Whether a key belongs to the owner the consumer declared is judged at review.
>
>     *Stages:* spec, build

The rule's number is its position in the register. It joins the craft register and not the methodology register, so it carries a `*Stages:*` trailer and no `*Digest:*` trailer, and the always-loaded digest is unchanged (doctrine-kit/SPEC.md, `check-doctrine-registration`).

### (2) The member and its knobs {design-bearing} {user-facing: the queue entry's direction, a native member holding a retiring file's key set to a baseline that may only shrink and reding an undeclared config file, consumer-selectable with off among the choices}

**Not yet applied.** gate-sdk/SPEC.md §Per-component contracts gains a section:

> ### check-config-surface
>
> Invariant: each owner declares one config file, and a retiring file gains no key (doctrine-kit/DOCTRINE.md, *One declared config file per owner*). The declaration is `check-config-surface.gate`, `# install: on-surface`, `# armed-by: GATE_SDK_CONFIG_DECLARED`, tier `precommit`, coupling its four knobs.
>
> **The declaration is four gate-sdk knobs**, so it lives in the consumer's gate-sdk knob file and needs no file of its own:
>
> - `GATE_SDK_CONFIG_DECLARED[<owner>] = <path>`: keyed, default empty. The owner is a label the consumer chooses. One key names one file, so a second declared file for an owner cannot be written: the knob file refuses a keyed pair given twice (§The knob file).
> - `GATE_SDK_CONFIG_RETIRING[<path>] = <owner> <format>`: keyed by the retiring file's tracked path, default empty. `<owner>` is a `GATE_SDK_CONFIG_DECLARED` key, and `<format>` names how the file's keys are read.
> - `GATE_SDK_CONFIG_BASELINE[] = <path> <key>`: indexed, default empty, one element per baseline key. The element opens with a `GATE_SDK_CONFIG_RETIRING` path and a blank, and the rest of it, verbatim, is the key.
> - `GATE_SDK_CONFIG_SWEEP[] = <glob>`: indexed, default empty. It is the sweep's corpus, and empty is the sweep's `off`.
>
> **The formats.** Each reads a file line by line, skips blank lines and lines whose first non-blank character is `#`, and takes one key from every other line:
>
> - `kv`: a shell-sourced `KEY=value`, with an optional leading `export `. The key is the text before the first `=`, trimmed.
> - `knobs`: §The knob file's grammar. The key is the head, `NAME[key]` for a keyed pair and `NAME` for every other form.
> - `tsv`: the first tab-separated field.
> - `lines`: the whole trimmed line, as in a host list.
>
> A line the format cannot key, such as a `kv` line with no `=`, is a red naming its line. A declared file is never parsed, so it may be in any format.
>
> **The assertions**, each naming the owner's declared file:
>
> - a retiring file's key that its baseline does not hold: `<path>:<line>: key '<key>' is new to retiring <path> — put it in <declared> (owner <owner>)`;
> - a baseline key its file no longer holds: `<knob file>: baseline key '<key>' of <path> is gone from it — drop the line`, so the baseline shrinks in the commit that drops the key;
> - a declared or retiring path that is not tracked, naming the knob line to drop;
> - with the sweep on, each tracked file a sweep glob matches, read through the pruned walk, that is neither declared nor retiring: `<path>: config file with no declared owner — move its keys into a declared file (<declared files>), or declare it retiring with its keys as a baseline`.
>
> **Refused at exit 2**, naming the knob and its line: a retiring owner that is no declared key; a path both declared and retiring; a retiring value that is not `<owner> <format>`, or names a format outside the four; a baseline element naming no retiring path. The clean line counts declared files, retiring files, baseline keys and swept files. A count of zero declared files is the disarmed state `doctor` names, and its clean line opens `not applicable: ` (§Output contract).
>
> **The selectable set** (doctrine-kit/DOCTRINE.md, *Policy-as-choice*). The member is `on-surface`, so a consumer that never registers it has it off. That is `off` for the whole predicate, which the registry already offers. Registered, it holds the retiring baselines alone, and the sweep is the calibration whose `off` the empty default spells, since the baseline assertions survive without it. A sweep glob reaching a file of another kind is answered by declaring that file under an owner of its own, the per-record valve. The kit default leaves the sweep off, because which files count as config is the consumer's layout, and no glob is true of every tree.
>
> - **Why gate-sdk.** It owns the knob grammar the declaration is written in and the consumer-config pattern the rule generalizes, one knob file per kit. And it is in every selection, so a consumer's choice to select the member never depends on carrying another kit.
> - **Why not `check-surface-ratchet`.** That gate's subject is a governed document's size against a ceiling it writes. A key set is a different subject with a different reader, and folding it in would give one gate two corpora and two red conditions.
> - **Honest limits.** The baseline is hand-edited, so a commit can grow it beside the key it admits. The gate makes that growth a visible knob-line edit, as `--ceiling` makes a ceiling's growth visible (context-kit/SPEC.md §The surface ratchet). The gate reads tracked files, so a gitignored overlay is outside it. Its formats key one line at a time, so a file whose keys span lines, such as a TOML table, can be declared but cannot be retired.

`native/src/gates/config_surface.rs` implements it, and `native/src/knobs/gate_sdk.rs` declares the four knobs, with a validator holding the exit-2 refusals. The §Layout and configuration knob roster gains the four knobs, each pointing to the section.

### (3) This repo's binding {mechanical}

**Not yet applied.** `scripts/gates.list` registers `check-config-surface`. `scripts/gate-sdk-config.knobs` declares each tracked knob file the probe above lists under its stem as its owner, one `GATE_SDK_CONFIG_DECLARED[<stem>]` line per file, and sets `GATE_SDK_CONFIG_SWEEP[]` to the gates directory's `*-config.knobs`. The pruned walk drops `gate-tests/`, so the fixture copies are outside the corpus (inferred: build confirms the glob form against the walk). This is how the rule reads the one-knob-file-per-kit pattern. One party writes every file here, and each kit is the component whose keys its file sets, so each kit is an owner, labelled by its file's stem. `graph-vocab.knobs` falls outside the sweep, since it is rule content and not a knob file. No file is retiring, so the member's red here is the sweep's: a kit knob file added without its declaration.

### (4) The fixture pair and the cases {mechanical}

**Not yet applied.** `gate-sdk/gate-tests/check-config-surface/` carries the pair, per §run-gate-tests:

- `good/` declares `main.toml` under an owner and retires `legacy.conf`, format `kv`, with baseline key A. `legacy.conf` holds A, so B has left the file and its baseline line together.
- `bad/` cases: `legacy.conf` holding A, B and C against baseline A and B, reding on C; a baseline key gone from the file; with the sweep on, an undeclared `extra.conf`; and an exit-2 case, a retiring owner with no declared file.

Unit tests in `config_surface.rs` cover each format's key reader, including `export ` under `kv` and a keyed pair under `knobs`, and the baseline element's split at a retiring path.

## The seam

The rule, the member, its knobs, its formats and its lines are kit mechanism. The owner labels, the declared and retiring paths, the baseline keys and the sweep globs are consumer config, held in the consumer's own gate-sdk knob file. This repo's binding is its config, never a kit literal. No adopter, file name or owner label from any consumer enters a SPEC.

## Producers and consumers

- **The rule.** Producer: doctrine-kit/DOCTRINE.md. Consumers: `--emit stage-rules` routes it to spec and build through its `*Stages:*` trailer, and `check-doctrine-registration` holds the trailer well formed.
- **The declaration knobs.** Producer: the consumer's gate-sdk knob file. Enabling configuration: this repo's binding (delta 3), and any adopter retiring a config file. Consumer: `check-config-surface`, through gate-sdk's knob resolution and validator.
- **The reds.** Producer: the member at the precommit tier. Consumer: the committer, who moves a key into the declared file or drops a baseline line.
- **Point 2, roster-holding readers.** A new gate and four new knobs land on surfaces that hold rosters:
  - `scripts/gates.list`, and `check-gate-substrate-parity` assertion I over it;
  - gate-sdk's `smoke/install.sh` registry heredoc (assertion J), which registers the member or declares it `# unregistered:`;
  - gate-sdk's README `<!-- gate-roster:begin -->` block;
  - the on-site mirror, `docs/enforcement.md`, `docs/value.md`'s rollup, `docs/check-graph.html`, `docs/llms-full.txt` and `.workflow/surface-ceiling.txt`, all from docs/projection-fan-outs.md §The new-gate fan-out;
  - `--emit knob-roster` and `doctor`'s armed reading, which derive from the table and the descriptor.

  Probe: docs/projection-fan-outs.md §The new-gate fan-out, read whole. A consumer's kept registry is reached by `update-measures-new-gate`'s measured declaration. That amendment merges first, so this member is the first new gate to ride it.
- **Point 5, narrowing.** None: a new member narrows no reader's corpus.
- **Point 6, every member of the corpus.** Each retiring file's key is in its baseline or reds, and each swept file is declared, retiring or reds. A file of another kind is declared under its own owner, the valve named above.
- **Fields.** The owner label is read by the retiring value's join and printed in the red. The format selects the key reader. The baseline key is read by the two baseline assertions.

## Existing sections updated

Roster probe: `git grep -n -e "Engineering-craft rules" -e "A guard refuses what it cannot read" -- doctrine-kit/DOCTRINE.md` and `grep -n "^- \`GATE_SDK_" gate-sdk/SPEC.md`, run over those files, with docs/projection-fan-outs.md §The new-gate fan-out for the generated wake.

- `doctrine-kit/DOCTRINE.md` §Engineering-craft rules, the new rule (delta 1).
- `gate-sdk/SPEC.md`, the new §check-config-surface and the §Layout and configuration knob roster (delta 2).
- `gate-sdk/checks/check-config-surface.gate` and its pair under `gate-sdk/gate-tests/` (deltas 2 and 4).
- `native/src/gates/config_surface.rs`, the crate's gate registry and `native/src/knobs/gate_sdk.rs` (deltas 2 and 4).
- `gate-sdk/README.md`, the gate-roster block (delta 2).
- `gate-sdk/smoke/install.sh`, the registry heredoc (delta 2).
- `scripts/gates.list` and `scripts/gate-sdk-config.knobs` (delta 3).
- `.workflow/release-declarations.md`: a New and tightened gates bullet for `check-config-surface`, saying that a consumer holding a hand check for one config file per owner retires it on this release, and a Knob changes bullet for the four knobs (delta 2).
- `docs/doctrine-kit/DOCTRINE.md`, `docs/gate-sdk/SPEC.md`, `docs/gate-sdk/README.md`, `docs/requirements.md`'s install-size block, `docs/enforcement.md`, `docs/value.md`, `docs/check-graph.html`, `docs/llms-full.txt` and `.workflow/surface-ceiling.txt`, the generated wake (all deltas).

## Retired spellings

- None — the change adds a rule, a member and four knobs, and renames nothing.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** each red names its remedy and carries no grounds.
- [ ] **Merged with no information lost:** §check-config-surface and the new rule read as one document with their neighbours.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Rides the measured path:** `update-measures-new-gate` has merged before this member registers, so a kept consumer registry meets it as a measured declaration.
- [ ] **Entry moved:** `config-surface-key-ratchet` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
