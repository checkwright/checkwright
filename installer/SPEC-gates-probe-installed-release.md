# SPEC amendment — a gates bullet's probe decides under the installed release

The queue entry `tightened-gate-probe-target` reports that a release note can name a tightened gate as its own probe. The upgrade contract has the probe run before upgrading, under the release the consumer has. That release's gate passes what the new one reds, so the probe answers "this does not reach you" to exactly the reader it reaches. `impact` exists for this question and already answers it.

**The defect is the usual case, not a slip (read off the published notes).** Nearly every gates bullet carrying a probe from v0.81.0 to v0.88.0 ran its own gate. The v0.89.0 note was corrected by hand, on the surface and the note together. A rule only prose carries would meet the same habit, so the second delta refuses the shape.

**The refusal joins the gate that already reads the field (stage decision, not a ruling).** `check-tightened-gates-grammar` reads every bullet's probe on the release declaration surface at each commit, and in the note under composition.

- A new gate was refused. It would read the same two files for the same field.
- Reviewing it at release was refused. The landing session writes the probe, and it is the one that knows what decides it.
- A valve was refused. The remedy for a false refusal is one re-spelling, and delta 2 leaves the one legitimate use a spelling of its own.
- Holding published notes was refused. No gate reads the field on one, and the notes are records.

## What changes

### (1) The contract says where a gates probe decides {mechanical} {user-facing: the 2026-12-16 lead decision that set this unit, on the upgrade contract's probe rule}

`installer/SPEC.md` §The upgrade contract, paragraph **Every declared bullet names its problem and its probe**, gains after its sentence on what `Probe:` gives (**Not yet applied**):

> The probe runs under the release the consumer has, so a `gates` bullet never names a run of its own gate: the installed gate passes what the new one reds, or is not there at all. Where no plain command finds the affected shape, the probe is `npx checkwright@<version> impact` (§impact), `<version>` being the release the note declares, and its meaning names the gate to look for in the list. One run answers every bullet that names it.

The version is unknown while a bullet waits on the release declaration surface. `RELEASING.md` §The procedure, step 1's bullet **The declaration-bearing sections**, gains after its sentence on what carries over (**Not yet applied**):

> A surface probe spelled `npx checkwright@<version> impact` keeps `<version>` literal until composition, and the composing commit writes the release's version into the surface and the note alike, since the gate compares the two.

### (2) The grammar gate refuses a probe that runs its own gate {design-bearing} {user-facing: the same decision}

`native/src/declaration.rs` gains one predicate over a probe command and a gate name, and `field_findings` in `native/src/gates/tightened_gates_grammar.rs` asks it of each `gates` bullet whose field reads, on the surface and in the note under composition. The predicate cuts the command with `bashscan::split_commands`. A command **runs the gate** where all of these hold:

- its first word, after an optional leading `bash`, has the file name `checkwright-gates`, `checkwright-gates.exe` or `run-gates.sh`;
- the bullet's lead token is one of its operands, or a member of its `--only` list.

So `checkwright-gates check-x`, `bash gate-sdk/bin/run-gates.sh --run --only check-x` and either one piped into `grep` are refused. A command that only mentions the name passes: `grep check-x scripts/gates.list` and `checkwright-gates --emit feature-roster | grep check-x` read whether the gate is registered, which the installed release does decide. `impact` and `none` pass. A command opening with an environment assignment passes too, because setting the knob whose default the release moves is how an installed gate can answer for the new default.

The finding reads `<file>: '<section>' bullet's probe runs the gate it declares, which the installed release answers: <bullet>`. The `help:` line gains: *a gates bullet's probe decides under the release the consumer has, so name a command that finds the affected shape, or the installer's `impact` at the new version, or `none` and why.*

`gate-sdk/SPEC.md` §check-tightened-gates-grammar, its paragraph on the surface's bullets, gains (**Not yet applied**):

> A `gates` bullet's probe that runs the bullet's own gate is a finding in both, since the probe decides under the installed release (installer/SPEC.md §The upgrade contract). A command runs the gate where its program is the gate binary or `run-gates.sh` and the gate is its operand or in its `--only` list; naming the gate to another program is no run, and neither is a command opening with an environment assignment. **Honest limit:** the read is lexical and takes the lead token alone. A second gate the bullet declares, the bare full battery and a wrapper script that runs the gate all pass.

The fixture pair moves with it. `bad/release-declarations.md` gains a `gates` bullet per refused shape (the bare run, the `--only` run and the piped run) and `expect.txt` a line for each. `good/release-declarations.md` gains a registration `grep`, an `impact` probe and an assignment-led run. Unit tests hold the predicate on the `.exe` name, a quoted separator and a longer gate name that contains the lead token.

### (3) The release declaration {mechanical} {user-facing: the same decision}

`.workflow/release-declarations.md` gains a `gates` entry for `check-tightened-gates-grammar`. Its problem: a probe that runs the tightened gate told an upgrading reader that nothing reached them. Its probe is `impact`, by the rule it declares. It reaches only a consumer that binds `GATE_SDK_RELEASE_POSTS_DIR` and writes release notes in this grammar.

## Producers and consumers

- **Producers:** the session that lands a tightened gate writes the bullet, and the composing session transcribes it and sets the version.
- **Consumers:** `check-tightened-gates-grammar` reads the command. `check-release-declaration-parity` compares it between surface and note, unchanged. An upgrading session runs it by lifecycle-kit/templates/upgrade.md step 1, whose text stays true. `impact` reads a bullet only before its `Problem:` label, so a probe naming `impact` widens nothing it prints.
- **Red on narrowing:** the set of accepted probes narrows. This tree's surface holds no bullet today, so nothing reds here at landing. Every refused bullet has a passing value: a plain command, `impact`, or `none` with its reason.
- **Release surface:** delta 3.

## Existing sections updated

The roster is from `git grep -n -E "Probe:|probe's command|field_findings|tightened-gates-grammar"` over the tracked tree outside `docs/posts`.

- `installer/SPEC.md` §The upgrade contract — delta 1.
- `RELEASING.md` §The procedure — delta 1.
- `gate-sdk/SPEC.md` §check-tightened-gates-grammar — delta 2.
- `native/src/declaration.rs` — delta 2, the probe's reader. The queue entry names another file for it.
- `native/src/gates/tightened_gates_grammar.rs` — delta 2.
- `gate-sdk/gate-tests/check-tightened-gates-grammar/` — delta 2.
- `.workflow/release-declarations.md` — delta 3.
- `.workflow/surface-ceiling.txt` — deltas 1 and 2, re-stamped by `--emit always-loaded --ceiling` in the commit that grows a governed SPEC, since `check-surface-ratchet` reds on growth until it is.
- `docs/installer/SPEC.md`, `docs/gate-sdk/SPEC.md` and `docs/llms-full.txt` — deltas 1 and 2, regenerated.

## Retired spellings

- None — no name is retired; a probe shape is refused.

## Definition of Done

- [ ] Deltas 1 to 3 merged with no information lost: the two contracts, the gate, its fixtures and unit tests, the declaration.
- [ ] The gate runs red on each refused shape and green on each passing one, by its fixture pair.
- [ ] `RELEASING.md` carries instruction only, and no SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, battery and the gate-sdk suite green, gaps filed.
