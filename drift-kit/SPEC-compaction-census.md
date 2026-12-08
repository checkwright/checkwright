# SPEC amendment: compaction-census

Pairs `compaction-census`. drift-kit's meters read harness transcripts for tokens and cost, and record nothing about compactions. An adopter keeps its own per-session record of three things: how many compactions ran, what triggered each, and the context size before each. Without that record, a lead's compaction rule is argued from impression. This amendment gives drift-kit one transcript reader for the compaction record. It adds an arm that writes those three figures per transcript into a log under the metric dir, and binds this repo's close to feed it.

**Direction (scope, a lead decision, not a ruling):** the compaction census is drift-kit's, and the turn-end context check is delegation-kit's (`turn-end-context-size-check`). That check's census counts compactions after a crossing through the reader this amendment lands.

**What the tree does today**, each bullet with the probe that settles it:

- No crate module reads a compaction record. Probe: `git grep -n "compact_boundary" -- native/src` prints nothing.
- The compaction record's fields were measured over this box's transcripts, not read off documentation:
  - the record is one line with `type` `"system"`, `subtype` `"compact_boundary"` and `content` `"Conversation compacted"`;
  - its `compactMetadata` object carries `trigger` (`"auto"` or `"manual"`), `preTokens`, `postTokens`, `cumulativeDroppedTokens` and `durationMs`, often beside `preservedSegment` and `preservedMessages`;
  - the record's `parentUuid` is null, and `logicalParentUuid` names the preserved tail;
  - the next user record carries `isCompactSummary` `true`.

  Probe: `jq -c 'select(.subtype=="compact_boundary") | .compactMetadata | keys'` over any transcript `grep -la '"subtype":"compact_boundary"'` lists under the sessions dir.
- Volume:
  - 20 top-level transcripts held 1029 compaction records across 9 files, 878 `auto` and 151 `manual`, at most 424 in one file;
  - 1098 of 6463 dispatched-agent transcripts held one or more, at most 71 in one.

  Probe: the same `grep` with `-c`, over `*.jsonl` and over `*/subagents/agent-*.jsonl`.
- `preTokens` tracks the newest assistant record's `input_tokens + cache_creation_input_tokens + cache_read_input_tokens` before it, and sits above that sum by the last turn's output and pending tool results. In one transcript the pairs were 113703 against 118569, 116684 against 117965, and 116542 against 117331. Probe: `jq -c 'if .type=="assistant" then (.message.usage|(.input_tokens+.cache_creation_input_tokens+.cache_read_input_tokens)) elif .subtype=="compact_boundary" then {pre:.compactMetadata.preTokens} else empty end'` over that transcript, reading the line before each `pre`.
- The two-tier scan, the `session8` key and the delegation-aware resolution are shared in-crate. Probe: drift-kit/SPEC.md §The overhead meter, its log paragraph.

## What changes

### (1) The compaction reader {design-bearing}

**Not yet applied.** drift-kit/SPEC.md gains `## The compaction census`, after §The manual-operation meter, opening:

> **The record.** A transcript line is a **compaction** when its `type` is `"system"` and its `subtype` is `"compact_boundary"`. The reader takes three fields from its `compactMetadata`:
>
> - `trigger`, kept verbatim when it is one lowercase word, and read as `?` otherwise;
> - `preTokens`, the context before the compaction;
> - `postTokens`, the context after it.
>
> A missing or non-integer count reads `-`. A record whose metadata is absent still counts as a compaction, with every field `-`, so a change in the harness's record shape shows up in the log rather than lowering the count. Its date is the ISO day of its `timestamp`. The field names are the harness's, so they were measured on real transcripts rather than taken from its documentation.
>
> **One reader.** The reader is a single crate function returning the compactions of one transcript in order. Every kit that counts compactions calls it, and none spells the record a second time.

### (2) The census arm and its log {design-bearing}

**Not yet applied.** The section continues:

> **`--emit compaction-census [--all | transcript.jsonl | session8]`** reads transcripts through the shared two-tier scan. It treats a top-level session and each of its dispatched agents as separate contexts, so each transcript is its own unit.
>
> **Which transcripts it reads:**
>
> - A `session8` reads that session's transcript and its children's, through the shared resolution.
> - A `.jsonl` operand is read alone.
> - `--all` reads every transcript under `DRIFT_KIT_SESSIONS_DIR`.
> - A bare invocation reads the session it can identify, as §The overhead meter's bare form identifies one, and that section's delegated-session notice applies unchanged.
>
> **The log.** `DRIFT_KIT_COMPACTION_LOG` gets one line per compaction:
>
> `<date> <session8> <agent8|-> <n> trigger=<word|?|-> pre=<tok|-> post=<tok|->`
>
> - `agent8` is the dispatched agent's id with its `agent-` prefix stripped and cut to eight characters. It is `-` for the session's own transcript.
> - `n` is the compaction's ordinal in its transcript, counting from 1.
> - The per-transcript count is the largest `n` its lines carry. No count field is logged, since it is derived.
> - A re-measure replaces every line keyed by `(session8, agent8)`, as the overhead meter replaces its own, so the log never doubles.
> - A transcript holding no compaction writes no line.
>
> **The printout.** stdout gets one line per transcript holding at least one compaction:
>
> `<session8> <agent8|-> compactions=<n> auto=<a> manual=<m> pre=<p1>,<p2>,…`
>
> Here `auto` and `manual` count those two trigger words. Any other trigger word is counted in `n` alone. A summary follows, `compaction-census: <c> compaction(s) in <t> of <r> transcript(s)`. With `--all` only the summary is printed, so an unbounded read never means unbounded output, and the log still takes every line.
>
> **Exit.** The census is advisory, as the meters are. It exits 0 on every report, an empty one and a missing transcript's notice included. It exits 2 on a malformed operand or an unresolvable knob, and 3 on a log write that fails.
>
> **What it does not measure, stated:**
>
> - The census reads what a compaction recorded. It does not judge whether the compaction came too late. That judgment is the consumer's rule.
> - Its delegation-kit sibling flags a dispatched agent that passed a configured size and ran on until the harness compacted it (delegation-kit/SPEC.md §The context-size check).
> - No transcript content is written out, only counts.

### (3) The knob and this repo's producer {mechanical}

**Not yet applied.** drift-kit/SPEC.md §Layout and configuration gains:

> - `DRIFT_KIT_COMPACTION_LOG` — the compaction census's log; default `.metric/compaction-log.txt`, derived under `DRIFT_KIT_METRIC_DIR`.

`DRIFT_KIT_METRIC_DIR`'s entry names no member roster, so none gains it. `templates/drift-config.knobs` gains the knob commented at its default.

This repo's close binding (`.claude/commands/close.md`, the housekeeping step) adds `--emit compaction-census <session-id>`, passing the same closing-stamp id, beside its overhead-meter run. The log then has a producer at every close, as the overhead log does. No kit KPI reads it yet. A consumer reading it is the reader, and the paragraph says so.

### (4) The cases {mechanical}

**Not yet applied.** The reader's crate tests run over literal lines:

- an `auto` and a `manual` record;
- a record with no `compactMetadata`, every field `-`;
- an unexpected trigger word;
- a non-word trigger, read as `?`;
- a non-integer `preTokens`;
- a `system` line of another subtype, not counted;
- an unparseable line, skipped.

drift-kit's smoke gains `smoke/compaction-fixture/`, a sandbox sessions dir with one top-level transcript holding two compactions, and a child under `subagents/` holding one, with a second child holding none. Driven through the arm, the smoke asserts:

- the log grammar;
- the `-` agent column for the lead;
- the per-transcript ordinals;
- the stdout counts and the summary;
- that a re-measure leaves the log byte-identical;
- that `--all` prints the summary alone;
- the missing-transcript notice;
- the exit-2 refusal of a malformed operand.

## The seam

Kit mechanism: the record's recognition, the three fields, the log grammar and the arm. Consumer config: the log's path and whether its close feeds the log. The adopter's compaction rule and its threshold enter no kit literal. The measured counts above are this box's figures and stay in this amendment, never in the SPEC.

## Producers and consumers

- **The reader.** Producer: the crate function, over one transcript. Consumers: the census arm, and delegation-kit's context census (`turn-end-context-size-check`'s amendment, delta 3), whichever build lands first.
- **`DRIFT_KIT_COMPACTION_LOG`.** Producer: the arm, fed by this repo's close binding and by any ad-hoc run. Consumers: a lead or consumer reading compaction timing. No kit reader is minted, and the section states that.
- **The knob.** Producer: the consumer's knob file. Consumers: the arm and `--emit knob-roster`.
- **Point 2, roster-holding readers.** The arm table in `native/src/emit/mod.rs`, the knob table and the template. Probe: `git grep -n "DRIFT_KIT_TASK_ECONOMICS_LOG" -- drift-kit native/src` lists every roster a metric-dir member sits in.
- **Point 5, narrowing.** None. The arm is a new reader, and the log is a new file under a gitignored dir.

## Existing sections updated

Roster probe: `git grep -n "DRIFT_KIT_MANUAL_OPS_LOG" -- drift-kit native/src` lists every roster a sibling metric-dir log sits in.

- `drift-kit/SPEC.md`: the new §The compaction census (deltas 1 and 2).
- `drift-kit/SPEC.md` §Layout and configuration: the knob, and the layout block's line for the new smoke fixture (deltas 3 and 4).
- `drift-kit/SPEC.md` §Testing: the fixture smoke (delta 4).
- `drift-kit/smoke/install.sh` and the new `drift-kit/smoke/compaction-fixture/`, the arm's driver and its fixture (delta 4).
- `drift-kit/templates/drift-config.knobs` (delta 3).
- `.claude/commands/close.md`: the housekeeping meter step (delta 3).
- `native/src/emit/mod.rs`, a new `native/src/emit/compaction_census.rs` and the shared reader beside the two-tier scan in `native/src/sessions.rs` (deltas 1 and 2).
- `.workflow/release-declarations.md`, Knob changes: `DRIFT_KIT_COMPACTION_LOG` is new. Problem: compaction timing is unmeasured. Probe: none decides it, since the default lives under the gitignored metric dir and the arm only runs when invoked (delta 3).
- `docs/drift-kit/SPEC.md`: the generated mirror (all deltas).

## Retired spellings

- None — the change adds an arm, a reader and a knob, and renames nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the close-binding clause is a directive.
- [ ] **Merged with no information lost** — the record is recognized in one crate function.
- [ ] **Amendment deleted** — this file is removed on merge (`ls drift-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `compaction-census` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
