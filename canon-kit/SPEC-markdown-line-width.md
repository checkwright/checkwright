# SPEC amendment: markdown-line-width

Pairs `markdown-line-width`. No kit check bounds the columns of a governed markdown line: `check-prose-bounds` counts words, and `check-queue-wrap` bounds the queue file alone. This amendment adds `check-md-line-width`, a canon-kit gate holding each consumer-declared markdown surface to a width that surface declares, off until a consumer declares one. It places the 72-column commit-body limit on the gate that already ships it.

**Direction (the entry's deliverable, scope, lead decision, not a ruling):** a consumer knob, off by default, configurable per surface, so one adopter can bind docs at 120; fenced code and tables exempt; spec settles link-only lines, front matter, the governed globs and the relation to `check-queue-wrap`; and a 72-column commit-body limit is placed on `check-commit-msg` or spec says why not.

**What the tree does today**, each bullet with the probe that settles it:

- A commit-body width already ships, on `check-commit-subject` rather than on `check-commit-msg`, empty by default and bounding nothing. Probe: `git grep -n "GATE_SDK_COMMIT_BODY_WIDTH" -- gate-sdk/SPEC.md native/src/knobs/gate_sdk.rs scripts/gate-sdk-config.knobs`.
- gate-sdk/SPEC.md §check-commit-subject states why the width lives there: it is the message-shape gate, and `check-commit-msg` is the leak guard. Probe: `git grep -n "Why on this gate" -- gate-sdk/SPEC.md`.
- `check-queue-wrap` bounds the queue at `QUEUE_KIT_WRAP_BUDGET`, discounts the deferred board tags, and binds any later width gate over queue lines to that discount. Probe: `git grep -n "Inheritance:" -- queue-kit/SPEC.md`.
- This tree keeps its markdown unwrapped under `check-md-unwrapped` and declares `check-queue-wrap` unregistered for that reason. Probe: `git grep -n "CANON_KIT_UNWRAP_GLOBS\[\]\|unregistered: check-queue-wrap" -- scripts/canon-config.knobs scripts/gates.list`.
- No line-width gate or knob exists in canon-kit or the crate. Probe: `git grep -ln "LINE_WIDTH\|line-width" -- canon-kit native/src scripts ':!*/SPEC-*.md'` returns nothing.

## What changes

### (1) The gate and its per-surface width {design-bearing} {user-facing: the entry's deliverable, a new opt-in gate, off until a consumer binds a width}

**Not yet applied.** canon-kit/SPEC.md gains §check-md-line-width, after §check-md-unwrapped:

> **`check-md-line-width` holds each declared markdown surface to its own width.** Each element of `CANON_KIT_LINE_WIDTH[]` is a width, a positive integer, then one glob, `120 docs/*.md`. A tracked file a glob matches is held to that element's width, and `CANON_KIT_LINE_WIDTH_EXCLUDE[]` holds globs out. With no element the gate clean-skips, naming the unset knob, so the default bounds nothing: the width is a house style, and a kit default would be its author's (doctrine-kit/DOCTRINE.md, Policy-as-choice). A consumer binding one width for its docs and another for its READMEs writes two elements.
>
> **A line over its width is a finding**, recorded as the file, the line and the measured width, never the line's text. Width is counted in Unicode code points, as `check-queue-wrap` counts it, so a reader and the gate agree on a non-ASCII line.
>
> **Some lines cannot be wrapped, so they are exempt:**
>
> - a line inside a fenced code block, since the fence's content is verbatim;
> - a table row, since markdown has no continuation for one;
> - a line inside the front-matter span, the shared `front_matter_span` reading (§The shared spec adapters);
> - an ATX heading, which ends at its line;
> - a link-reference definition, and a line whose content is a single link or image, since a URL has no break point;
> - a line whose longest whitespace-separated token alone exceeds the width, as `check-queue-wrap` exempts it, since no wrap can fit it;
> - a line inside a `<!-- line-width-exempt: <reason> -->` window, the reasonless form a finding of its own, as each canon-kit valve's is.
>
> **A file two elements match at different widths refuses at exit 2**, naming the file and both globs. Picking either width would make the knob's order a second, unstated precedence rule. Two elements matching at one width are not a conflict.
>
> **A file both `CANON_KIT_LINE_WIDTH` and `check-md-unwrapped` govern refuses at exit 2**, naming the file. The unwrap set is `CANON_KIT_UNWRAP_GLOBS` less `CANON_KIT_UNWRAP_EXCLUDE`, as §Layout and configuration states it. The two conventions contradict: one requires every paragraph on one line, the other caps that line's width. A consumer governs a surface with one or the other.
>
> **The queue file is `check-queue-wrap`'s surface and is held out here.** This gate reads `CANON_KIT_QUEUE_FILE` for that path alone and takes no queue line into its corpus, so the board-tag discount queue-kit/SPEC.md §check-queue-wrap binds any width gate over queue lines to stays with the gate that owns it. A consumer wrapping its queue registers `check-queue-wrap`.
>
> **The commit body is not this gate's surface.** A commit message is no tracked markdown file, and its width already ships as `GATE_SDK_COMMIT_BODY_WIDTH` on `check-commit-subject`, the message-shape gate (gate-sdk/SPEC.md §check-commit-subject). A consumer wanting 72 columns binds that knob to `72`.

`native/src/gates/md_line_width.rs` is new. `native/src/gates/mod.rs` gains its `pub mod` and registry row, which reads `glob:knob:CANON_KIT_LINE_WIDTH` with every knob the member reads listed. `native/src/knobs/canon_kit.rs` gains `CANON_KIT_LINE_WIDTH` as an indexed row and `CANON_KIT_LINE_WIDTH_EXCLUDE` as an indexed row marked `.exempts_by("`line-width-exempt: <reason>`")`, as the `check-duplicate-text` and `check-command-liveness` exclude rows name their valves, so the exemption-width refusal offers the per-line valve (gate-sdk/SPEC.md §The exemption-width policy). `validate` gains the element refusal: a first word that is not a positive integer, or an element with no glob, refuses at exit 2 with the knob named. `canon-kit/checks/check-md-line-width.gate` is new, with `# graph: couples=*.md,knob:CANON_KIT_LINE_WIDTH,knob:CANON_KIT_LINE_WIDTH_EXCLUDE,knob:CANON_KIT_UNWRAP_GLOBS,knob:CANON_KIT_UNWRAP_EXCLUDE,knob:CANON_KIT_QUEUE_FILE dir=one valve=none tier=precommit`, the shape `check-md-unwrapped`'s descriptor carries with the three knobs this gate also reads, and the registry row lists the same five names.

### (2) The fixtures and the registration {mechanical}

**Not yet applied.** `canon-kit/gate-tests/check-md-line-width/good/` binds two widths on two globs. It carries a line at its width exactly, plus one row for every exempt class of delta 1. `bad/` carries one over-width line per bound surface and a reasonless valve. `check-md-line-width.test.sh` adds the exit-2 cases: two widths on one file, an overlap with `CANON_KIT_UNWRAP_GLOBS`, and an element whose width is not an integer. It also covers the clean skip with no element, and a queue-file line over the width reading clean. `canon-kit/smoke/install.sh` registers the gate. `scripts/gates.list` declares it `# unregistered: check-md-line-width` with its grounds: this tree keeps its markdown unwrapped under `check-md-unwrapped`, which the overlap refusal makes exclusive. The battery still runs the fixture pair through the canon-kit fixture suite.

## Producers and consumers

- **`CANON_KIT_LINE_WIDTH[]` and `CANON_KIT_LINE_WIDTH_EXCLUDE[]`** (new indexed knobs). Producer: the consumer's knob file, empty by default. Consumers:
  - the gate's corpus walk and width lookup;
  - the table validator's element refusal;
  - `check-graph` and the trigger index, through the `knob:` couples token;
  - `doctor`, through `# armed-by:`.
- **The finding** (new event). Producer: the gate. Its fields are the file and line, which the committing session reads to find the line, and the measured and bound widths, which it reads to judge the wrap. Consumers: the battery and the pre-commit hook through exit 1, and the SARIF log through the runner.
- **The `line-width-exempt:` valve** (new marker). Producer: a declared file's author. Consumer: the gate, through the shared exempt window. It sits in a markdown HTML comment, which `check-comment-tier`'s surfaces do not read, so that gate's site-valve roster does not gain it.
- **The registry row** (new member). Producer: `native/src/gates/mod.rs`. Consumers: the direct form, `--run`, `--needs`, the descriptor's dispatch and `check-graph`.
- **Point 4 (field readers).** `CANON_KIT_UNWRAP_GLOBS`, `CANON_KIT_UNWRAP_EXCLUDE` and `CANON_KIT_QUEUE_FILE` gain this gate as a reader, the first two for the overlap refusal and the third for the hold-out. Each is read, not redefined.
- **Point 5 (narrowing).** Nothing narrows. The gate is additive and off by default, and the overlap refusal reds only a consumer binding both knobs, a configuration no tree has today.
- **Point 6 (every member).** The members are every surface naming where a line or commit width is bounded. Probe: `git grep -n -i "commit body\|line width\|max-line" -- '*.md' ':!docs/posts' ':!TASK-QUEUE.md' ':!CHANGELOG.md'`. The commit-body width's statement in gate-sdk/SPEC.md is unchanged, and delta 1's paragraph cites it.

## Existing sections updated

The roster is `git grep -l "check-duplicate-text" -- ':!docs/posts' ':!CHANGELOG.md'`, the sites of the newest analog canon-kit gate, joined with the point-6 probe above.

- `canon-kit/SPEC.md`: §Layout and configuration's knob bullet and the new §check-md-line-width (delta 1); §Per-component contracts' bespoke unit-test roster gains `check-md-line-width.test.sh` (delta 2).
- `native/src/gates/md_line_width.rs`, `native/src/gates/mod.rs`, `native/src/knobs/canon_kit.rs` and `canon-kit/checks/check-md-line-width.gate`: the module, the registry row, the two rows and the validator refusal, and the descriptor (delta 1).
- `canon-kit/gate-tests/check-md-line-width/good/` and `bad/`, plus `canon-kit/gate-tests/check-md-line-width.test.sh` (delta 2).
- `canon-kit/README.md` and its mirror `docs/canon-kit/README.md`: a gate-roster line beside `check-md-unwrapped`'s (delta 1).
- `canon-kit/smoke/install.sh` and `scripts/gates.list`: the registration and the unregistered declaration (delta 2).
- `docs/canon-kit/SPEC.md`: the generated mirror, regenerated by `--emit docs-mirror --write` (all deltas).
- The generated projections the new member moves: `docs/enforcement.md`, `docs/check-graph.html` and `docs/llms-full.txt`. Each is regenerated by the command its freshness gate prints on red (docs/generated-projections.md) (delta 1).
- `.workflow/surface-ceiling.txt`: the surface ratchet's row for `canon-kit/SPEC.md`, moved in the commit that grows it (delta 1).
- `.workflow/release-declarations.md`: *Knob changes* gains the two knobs, and *Behavior changes* gains the gate (delta 1).

## Retired spellings

- None — the gate, its knobs and its valve are additions, and the commit-body width keeps its knob and its gate.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the two knobs, the finding, the valve and the registry row.
- [ ] **Instruction surfaces: instruction only**: the README roster line names the gate and its need alone.
- [ ] **Merged with no information lost**: the new section lands whole, and the commit-body placement is stated once, citing gate-sdk/SPEC.md §check-commit-subject.
- [ ] **Amendment deleted**: this file is removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated**: none are declared, and `check-amendment-retired-spelling` stays clean.
- [ ] **Entry moved**: `markdown-line-width` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the canon-kit fixture suite, the smoke and the battery.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
