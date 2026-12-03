# SPEC amendment: subject-width-only

Pairs `commit-subject-width-only`. `check-commit-subject` judges the subject grammar before any width, so a consumer not on conventional commits cannot hold the width bounds without failing every subject that has a path or crate prefix. This amendment adds a knob that turns the grammar off while the width bounds hold. The bounds then stand alone, in the hook, range and records modes alike.

**What the tree does today**, each bullet with the probe that settled it:

- The grammar reds first. A scratch repository's commit with subject `ci.sh: x`, run under `GATE_SDK_COMMIT_BODY_WIDTH=72` through `check-commit-subject <message-file>`, exits 1 on the parse and judges no width. `native/src/gates/commit_subject.rs`' `run` parses the subject before it calls `width_findings`.
- The gate's knobs are its roster, its two widths and the spaceless setting. Probe: `grep -n COMMIT native/src/knobs/gate_sdk.rs`, and the row list in `native/src/gates/mod.rs`' `check-commit-subject` entry.
- The parse guarantee has one reader outside gate-sdk, drift-kit's commit-subject classification. Probe: `git grep -n "parse guarantee" -- '*.md'` over the tracked tree, which finds drift-kit/SPEC.md §Bundled KPIs, kpi-task-split.

**The width-only ruling.** check-text's per-id max length (gate-sdk/SPEC-check-text.md) does **not** carry this case. Its max length bounds one whole text a caller hands it. The width bounds judge each line, exempt the carve-outs, and skip the body's comment, spaceless and trailer-shaped lines and everything after the scissors. They also ride the `commit-msg` hook and the range and records modes. A consumer holding widths through check-text would have to rebuild all of that outside the gate that already does it. So the gate keeps the bounds and loses only the parse.

## What changes

### (1) The subject grammar knob {design-bearing} {user-facing: the entry's deliverable, a knob turning the subject grammar off while the width bounds hold}

**Not yet applied** — §check-commit-subject's opening invariant is rephrased so that the parse is the default and not the whole rule:

> Invariant: under `GATE_SDK_COMMIT_SUBJECT_GRAMMAR=conventional`, the default, the prospective commit message's subject line (the `commit-msg` hook's `$1`, first line) parses as `<type>(<scope>)?!?: <summary>`. `<type>` is drawn from the shared roster and `<scope>` is a `[a-z0-9./-]+` token. Under either setting, the subject and the body's lines hold within each width bound that is set.

A paragraph follows the width paragraph's refusal sentence:

> **`GATE_SDK_COMMIT_SUBJECT_GRAMMAR` selects whether the parse is judged**: `conventional`, the default, or `off`. Under `off`, no subject is refused for its shape, the roster is not read, and the width bounds hold exactly as they do under `conventional`, the carve-outs still exempt from the subject bound. Every mode applies the setting. A third value refuses at exit 2, naming the knob, before any line is judged. A consumer whose subjects carry a path or crate prefix holds its widths this way.
>
> - **Why a knob and not a second gate.** A width-only gate would duplicate the line reading, the body exemptions and the three modes of this one, and two members would each print a width finding for one line.
> - **Why the parse guarantee is the consumer's to give up.** Turning the parse off withdraws the guarantee drift-kit's commit-subject classification reads (drift-kit/SPEC.md §Bundled KPIs, kpi-task-split). A consumer choosing `off` reads unparsed subjects as unclassified.

The help names the knob beside the two width knobs. The clean line under `off` says no grammar is judged, so a reader never takes it for a parse.

### (2) The knob row {mechanical}

**Not yet applied** — gate-sdk's table gains `GATE_SDK_COMMIT_SUBJECT_GRAMMAR`, a scalar with default `conventional`, whose empty value takes the default. §Layout and configuration's knob list gains its bullet after `GATE_SDK_COMMIT_WIDTH_SPACELESS`: *`GATE_SDK_COMMIT_SUBJECT_GRAMMAR` (default `conventional`): whether the subject parse is judged (`conventional`) or not (`off`), the width bounds holding either way; a third value is refused (§check-commit-subject).* The gate's row list in `native/src/gates/mod.rs` gains the name, so the gate declares it.

### (3) The drift-kit reader {mechanical}

**Not yet applied** — drift-kit/SPEC.md §Bundled KPIs, kpi-task-split's sentence *gate-sdk's check-commit-subject is the parse guarantee: every subject carries a roster type.* becomes: *gate-sdk's check-commit-subject is the parse guarantee where the consumer keeps its grammar on (gate-sdk/SPEC.md §check-commit-subject): every subject carries a roster type. Under the grammar knob's `off`, an unparsed subject falls to `unclassified`.*

## Producers and consumers

- **The knob.** Producer: a consumer's `gate-sdk-config.knobs` line, the setting an adopter not on conventional commits makes. Consumer: `check-commit-subject`'s hook, range and records modes, which read it once before judging any line (delta 1).
- **The `off` clean line.** Producer: the gate under `off`. Consumer: the person reading the battery transcript.
- **Point 2, roster-holding readers.** gate-sdk's knob table and the gate's declared-knob row list (delta 2). The knob-file derivation and `check-docs-cmd`'s static names read the table and take the row with no edit. Probe: `git grep -n -l COMMIT_WIDTH_SPACELESS`, over the tracked tree, which lists the SPEC, its mirror, the module, the row list, the table, this repo's knob file and the pair's knob files.
- **Point 5, narrowing.** Under `off` the gate refuses less. Its red condition is a width over a set bound. drift-kit's classifier is the one reader that leaned on the parse, and it now reads unparsed subjects as unclassified (delta 3). The default is `conventional`, so no existing consumer's verdict moves.
- **Fields.** The knob's one value, read by the gate.

## Existing sections updated

Roster probe: `git grep -n -e "check-commit-subject" -e "parse guarantee" -- '*.md' ':!TASK-QUEUE.md' ':!docs'`, over the tracked tree.

- `gate-sdk/SPEC.md` §check-commit-subject — the invariant and the knob paragraph (delta 1).
- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 2).
- `drift-kit/SPEC.md` §kpi-task-split — the parse-guarantee sentence (delta 3).
- `gate-sdk/gate-tests/check-commit-subject/` — a case whose knob file sets `off` over a subject `ci.sh: x` with a body line over 72 characters, red on the width alone, and a clean case over the same subject within the bounds (delta 1).
- `docs/gate-sdk/SPEC.md` and `docs/drift-kit/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — the knob is additive and the rephrased invariant keeps every name it held.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help line names the knob and its values and carries no grounds.
- [ ] **Merged with no information lost** — the invariant is rephrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `commit-subject-width-only` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
