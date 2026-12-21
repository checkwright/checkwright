# SPEC amendment: context carriage

The shipping half of `context-load-checks`: rules reach the agent roles that need them, the main session is re-armed after a compaction, and an adopter can measure failures against context size and compaction. It spans gate-sdk, context-kit, delegation-kit and drift-kit, so it sits at the repo root.

**Settled at spec, and where each lands at merge.**

- **The harness probe** (delta 1 places it in gate-sdk/SPEC.md §The hook contract's measured record). The harness's published hook contract, fetched 2026-12-21, documents a child-start event, `SubagentStart`. Its matcher is the agent type, its payload carries `agent_id` and `agent_type`, and its `additionalContext` is added to the child's context before the child's first prompt. It cannot block and takes the harness's 10,000-character hook-output cap. A resumed child whose compaction dropped that context gets it again at its next run, never at the compaction itself. The compaction events' payloads name no child, and the contract is silent on whether any hook fires inside a child at its own compaction. The contract names plain stdout as context for session-start alone, so child-start takes the JSON envelope (inferred; the live firing settles it). So the child-start hook carries the agent rules here, and the re-inject inside a child's compaction stays with `agent-compaction-reinject`.
- **The packaging idea, ruled in part** (delta 3 places the grounds in context-kit/SPEC.md §The carried rules).
  - *In.* A rule is authored once, in one consumer file. The roles it must reach are settings, and the kit's carriers package it into each role's context. A rule that does not fit its carrier's budget fails the check and is never dropped. A carried rule is printed whole, so its reader follows no link.
  - *Out.* Generating the harness-loaded files (the project file, skills, agent definitions) from a linked source directory, placed by threshold. Those files are the adopter's own layout. The measured failures were rules that never reached their reader, which this unit answers, and a threshold has no data until the delta 8 census runs.
  - *For `layer-duplicate-review`.* A rule moved into the carry file has one source. The guided review is left for rules outside it (gap filed at spec).

## What changes

### (1) The hook contract gains child-start and the session-start source {design-bearing} {user-facing: lead decision 2026-12-21, context-load-checks' shipping half, (a) and (b)}

gate-sdk/SPEC.md §The hook contract, **Applied**:

- **The events.** *Child-start* fires when the harness starts a dispatched child, before its first prompt. *Session-start* fires at a session's start, resume, clear, fork and compaction, and never for a dispatched child. The events bullet's other sentences stand.
- **The payload.** Child-start carries the *child id* and *child type*. Session-start adds the *start source*, whose *compaction* value marks a start after a compaction.
- **The decisions.** *Advise* is allowed on before-tool-call and child-start. On child-start the context envelope names the child-start event. A child-start member that has nothing to add writes nothing.
- **The binding table, Claude Code** (each row keeps its `harness-binding` marker):
  - Events: child-start `SubagentStart`, its matcher the agent type.
  - Session start: `source`, one of `startup`, `resume`, `clear`, `compact` and `fork`, read by session-context, which acts on `compact` alone and treats any other value, known or not, as no compaction; `model` unchanged.
  - Envelopes: the context envelope's `hookEventName` is the event's name, `PreToolUse` or `SubagentStart`.
  - Wiring: a child-start group's `matcher` names agent types, `|`-separated; with no `matcher`, the group fires for every type.
- **The measured record** adds the child-start rows. They were read off the published contract, fetched, and no recorded firing has checked them. That is an inferred premise, and build's first live firing settles it.

`native/src/hook/binding.rs` gains `EVENT_CHILD_START` and `START_SOURCE`, plus the `compact` value. Its unit test holds the new rows, and the envelope builder takes the event name. The member registration test's event set (`native/src/hook/mod.rs`) gains the child-start event.

### (2) The session brief re-arms a compacted session {design-bearing} {user-facing: lead decision 2026-12-21, context-load-checks' shipping half, (b)}

context-kit/SPEC.md §The session-context hook, **Applied**. A new block sits after the steps list:

> **After a compaction.** When the payload's start source is the compaction value (gate-sdk/SPEC.md §The hook contract), the brief opens with a compaction block, directly under its opening rule and, where one prints, under the over-budget head line. In order:
>
> - the line `After compaction: re-read live state (git status, the files and records you act on) before acting on a summary claim.`, when `CONTEXT_KIT_COMPACT_LIVE_STATE` is `on`;
> - the file `CONTEXT_KIT_COMPACT_SPELLINGS_FILE` names, printed verbatim;
> - each `CONTEXT_KIT_COMPACT_COMMANDS` element, run on the configured-command rule with no stage appended, printed as a brief command is.
>
> Every piece is off by default. The block is never folded and never suppressed for a lead. An absent or unparseable payload, or any other source, prints no block. The spellings are the consumer's own, and the kit ships no list of them.

The fold paragraph adds: *the compaction block and the carried rules (delta 3) never fold; a brief over budget with them alone names the larger of them in its head line.* The session-role signal's one stdin read also yields the source.

### (3) Carried rules: one consumer source, packaged per role {design-bearing} {user-facing: lead decision 2026-12-21, context-load-checks' shipping half, (a)}

A new section, context-kit/SPEC.md §The carried rules, **Applied**:

> `CONTEXT_KIT_CARRY_FILE` names one tracked consumer file of rules, each a `## <rule>` section whose body is the instruction. `CONTEXT_KIT_CARRY_ROLES[<rule>]` names the roles that rule must reach, comma-separated, in the load report's role grammar: `main`, `agent`, `agent:<type>`, `skill:<name>`. Bare `agent` is every agent role. The declaration is the packaging:
>
> - the session brief prints, after the brief commands, the body of every rule declaring `main`, in file order;
> - the agent brief (§The agent brief) prints the body of every rule declaring `agent` or that child's `agent:<type>`;
> - a skill has no carrier, so a `skill:<name>` rule reaches it only through text the skill file or the main role already carries.
>
> A body is printed whole, with no token rendering and no link resolution. A rule over its carrier's budget fails `check-context-load` (§The load limits); a carrier never drops one. Both knobs are empty by default, and the kit ships no rule.

The grounds for this section are the packaging ruling above.

### (4) The agent brief: a child-start member {design-bearing} {user-facing: lead decision 2026-12-21, context-load-checks' shipping half, (a)}

A new section, context-kit/SPEC.md §The agent brief, **Applied**:

> `--hook agent-context` is context-kit's child-start member (gate-sdk/SPEC.md §The hook contract). `templates/settings-agentstart.json` registers it with no matcher, in the exec form and with the placeholder of `templates/settings-sessionstart.json`. A consumer narrows the types it serves with the wiring's matcher. The member reads the child type from the payload and prints, as one context envelope:
>
> 1. the carried rules for that type (§The carried rules);
> 2. each `CONTEXT_KIT_AGENT_COMMANDS` element, run on the configured-command rule, its stdout printed with a blank line after it. `--emit guard-primer` is one value it takes, so the guard digest reaches an agent type (guard-kit/SPEC.md §guard-primer).
>
> With nothing selected, it writes nothing. It never exits non-zero, and a knob fault takes `hook::decline`, as session-context does. It never folds. Output over `CONTEXT_KIT_AGENT_BUDGET` bytes (default `9000`, or `off`) prints the head line session-context prints, and the member still exits 0. It is tree-bound, so no hook page is owed (gate-sdk/SPEC.md §check-hook-knobs-fresh).
>
> **Honest limit:** the harness adds this context at the child's start and again at a resumed run, never inside a child's own compaction.

The member is a `HOOKS` row, and `PURPOSE` gains its line (gate-sdk/SPEC.md §The feature roster).

### (5) The load report counts the agent brief and names each rule's reach {design-bearing} {user-facing: lead decision 2026-12-21, context-load-checks' shipping half, (a)}

context-kit/SPEC.md §The load report and §The load limits, **Applied**:

- **An agent type** carries its body and the surfaces, as now. It also carries the agent brief, when `CONTEXT_KIT_SETTINGS_FILE` registers `--hook agent-context` on child-start with no matcher or with a matcher naming the type among its `|`-separated words. A matcher holding any other pattern character is named on the report's first line as unread, and carries no piece. A type that a matcher or a carry role names, but that has no definition, gets a row marked `no-definition` carrying the surfaces and the agent brief.
- **The rule block** follows the rows, one line per carried rule: `rule <name>: <role> (<piece>[, <piece>]) … missing: <role> …`. A rule reaches a role through:
  - the carrier its declaration selects, where that carrier reaches the role: the session brief for `main` when `CONTEXT_KIT_HOOK_CMD` is set, the agent brief by registration;
  - any authored piece of the role whose whitespace-folded text holds the whitespace-folded body.

  A role reached through two pieces shows both, which is where a duplicate layer becomes visible.
- **The load limits.** The agent brief counts at `CONTEXT_KIT_AGENT_BUDGET` in each agent row it reaches, as the session brief counts at `CONTEXT_KIT_BRIEF_BUDGET`. An `agent` or `agent:<type>` key bound while that budget is `off` and the member is registered is exit 2.
- **Red** also when:
  - a declared role is missing;
  - a role's carried rules alone exceed their carrier's budget;
  - a `CONTEXT_KIT_CARRY_ROLES` key names no section;
  - a section has no key.
- **Clean** is no longer *not applicable* while `CONTEXT_KIT_CARRY_FILE` is set, and the clean line counts the rules held.
- **The settings read.** The registration is read from `CONTEXT_KIT_SETTINGS_FILE`. An absent file registers nothing, so no type carries an agent brief. An unparseable one is a knob fault, exit 2, as the other settings readers take it. The gate's `# graph:` manifest and the arm's knob list (`native/src/emit/context_load.rs`) gain that knob, `CONTEXT_KIT_CARRY_FILE`, `CONTEXT_KIT_CARRY_ROLES` and `CONTEXT_KIT_AGENT_BUDGET`, and the manifest couples the carry file itself.
- **Honest limits:** a reworded copy reads as not carried, and a carrier's reach is read from the settings file, never from a run.

### (6) The `denied-step` rule and clause {design-bearing} {user-facing: lead decision 2026-12-21, context-load-checks' shipping half, (a)}

`delegation-kit/templates/agent-execution.md` gains, after **A dispatch is read at the tier it carries**, **Not yet applied**:

> - **A denied step is finished or handed back whole.** When a guard or a permission check refuses a step, run the allowed form its refusal names. Where none is open to you, finish everything else, then hand back the denied step verbatim with the refusal and who must run it — never a bare "blocked".

`delegation-kit/templates/clauses.md` gains `## denied-step`, **Not yet applied**:

> When a guard or a permission check refuses a step, run the allowed form its refusal names. Where none is open to you, finish everything else, then hand back the denied step verbatim with the refusal and who must run it — never a bare "blocked" (@KIT_ROOT@/templates/agent-execution.md, the **A denied step is finished or handed back whole** rule).

delegation-kit/SPEC.md §install-delegation counts thirteen clauses and twelve passages. §Operative residency's worked cases add a dispatched agent's denied step: it binds a dispatched agent, which loads the template only where it dispatches, so it qualifies as the receiver's half does. The clause is added rather than widened, so no installed copy reds. A target with no selection key takes the clause at its next `--install-delegation` run.

### (7) Clause coverage of every agent definition {design-bearing} {user-facing: lead decision 2026-12-21, context-load-checks' shipping half, (a)}

delegation-kit/SPEC.md §install-delegation's `check-delegation-clauses`, **Applied**:

> **Coverage**, while `DELEGATION_KIT_CLAUSE_COVERAGE` is `on`. Every `*.md` directly under `DELEGATION_KIT_AGENT_DIR` must meet one of these:
>
> - it is a `DELEGATION_KIT_CLAUSE_TARGETS` entry;
> - it carries `variant-of:` naming a base that is an entry;
> - it is a `DELEGATION_KIT_CLAUSE_EXEMPT[<path>]` key, its value the reason.
>
> The gate reds a definition meeting none, an exempt key naming no definition, and an empty reason. `off` is the default, and the gate's clean line names the state.

Its `# graph:` manifest couples the two knobs and the definitions it reads, `knob:DELEGATION_KIT_AGENT_DIR/*.md`. Its pair gains a `good/` definition that a variant covers and one that is exempt, and a `bad/` definition with neither.

### (8) The failure census {design-bearing} {user-facing: operator direction 2026-12-20, measure before deciding compaction versus handoff}

A new section, drift-kit/SPEC.md §The failure census, **Applied**:

> **`--emit failure-census [--all | transcript.jsonl | session8]`** reads transcripts as §The compaction census does, each transcript its own context. Each tool call is a `tool_use` block, and its outcome is the `tool_result` that names its id:
>
> - **refusal**: an error result that opens with the before-tool-call event's block prefix;
> - **correction**: an error result that opens with the harness's call-rejection text;
> - **error**: any other error result.
>
> A call with no result counts toward its row's calls alone. Each call is placed in two buckets:
>
> - **context**: the reading of the assistant message carrying the call, matched by message id, since a message's records repeat its id and a reading is kept at its last (delegation-kit/SPEC.md §The context-size check, the one reading function). A message with no reading takes the nearest earlier reading in its transcript, else the lowest bucket. The boundaries are `DRIFT_KIT_FAILURE_BUCKETS`, ascending token counts, default `50000`, `100000` and `150000`.
> - **phase**: `compacted` where a compaction precedes the call's line in its transcript (the one compaction reader), else `fresh`.
>
> stdout gets one line per phase and bucket, zero rows included, so the shape never moves: `<phase> ctx=<lo>-<hi|+> calls=<n> refusal=<r> error=<e> correction=<c>`. A summary line follows: `failure-census: <n> call(s) in <t> transcript(s), <k> after a compaction`.
>
> It writes no log, and no transcript text is printed, only counts. Exit is as the compaction census's.
>
> **Honest limits:** an interrupt and a correction written in prose are not read. A refusal that a harness renders without the block prefix counts as an error.

gate-sdk/SPEC.md's Claude Code transcript row adds the following, **Applied**: a tool result is a `tool_result` block on a `user` line carrying `tool_use_id`, with `is_error` `true` on a failed call and `content` a string or blocks carrying `text`. A block's result opens `PreToolUse:<tool> hook error:`, and a user's rejection opens `The user doesn't want to proceed with this tool use.`. Both shapes were read off real transcripts, each result with `is_error` `true`. The arm is an `ARMS` row with a `PURPOSE` line.

### (9) This repo binds its sets {mechanical}

This is consumer config. **Applied:** the first three bullets. **Not yet applied:** the `denied-step` selection, which lands with delta 6, and the settings registration, which the operator applies from build's diff.

- `CONTEXT_KIT_COMPACT_LIVE_STATE = on`.
- `CONTEXT_KIT_AGENT_COMMANDS[] = --emit guard-primer`.
- `DELEGATION_KIT_CLAUSE_COVERAGE = on`.
- `denied-step` is added to each `DELEGATION_KIT_TARGET_CLAUSES` key that names an agent definition, and `--install-delegation` is re-run.
- The child-start registration for `.claude/settings.json` is a diff only. A delegated session never writes that file (guard-kit/SPEC.md §compare-settings-allow): build prepares the diff, and the operator applies it.

No carry file and no spellings file is bound until a rule or spelling earns one.

## Producers and consumers

- **Child-start event** (delta 1). Producer: the harness, where a consumer registers `templates/settings-agentstart.json` (this repo: delta 9). Consumer: `--hook agent-context`, through the hook arm's dispatch.
- **Start source** (delta 1). Producer: the harness's session-start payload, on every registration with no matcher, which includes the shipped template. Consumer: session-context's payload read (delta 2).
- **Compaction block** (delta 2). Producers: the three `CONTEXT_KIT_COMPACT_*` knobs, which this repo sets in delta 9. Consumer: the compacted session's context. The roster readers are `--emit knob-roster` and `check-graph`'s couples for the session-context member.
- **Carry file and roles** (delta 3). Producer: consumer config. Every adopter leaves it unset until it opts in; this repo's binding sets neither (delta 9). Consumers: the session brief (delta 3), the agent brief (delta 4), and the load report and `check-context-load` (delta 5). Fields:
  - each section's body is read by both carriers and by the reach test;
  - each role is read by a carrier's selection and by the missing-role red.
- **Agent brief** (delta 4). Producer: the member. Consumer: the dispatched child. Roster readers:
  - `--emit feature-roster` (the `HOOKS` row);
  - `check-settings-paths`, which resolves `--hook` members;
  - the load report (delta 5).
- **Rule block, coverage red, budget red** (deltas 5, 7). Producers: `check-context-load` and `check-delegation-clauses`. Consumer: the commit hook and the battery. Red conditions:
  - delta 5: a missing role, an over-budget rule set, an unpaired rule name;
  - delta 7: an uncovered definition, a dangling exempt key, an empty reason.
- **`denied-step` clause** (delta 6). Producer: the clause file through `--install-delegation`. Consumers: each target's dispatched agent, and the parity gate. Satisfying value per member: a target selects it or not. An unselected target is unchanged.
- **Failure census** (delta 8). Producer: the adopter's own transcripts under `DRIFT_KIT_SESSIONS_DIR`. Consumers: the operator reading it, and `compaction-handoff-decision`'s spec, which rules on its readings. Fields:
  - `phase`, `ctx`, `calls`, `refusal`, `error` and `correction` are each read by that ruling;
  - the summary's `after a compaction` count is read the same way.

## Existing sections updated

- `gate-sdk/SPEC.md` §The hook contract — its events, payload and decisions bullets, the Claude Code binding table rows and its measured record (deltas 1 and 8).
- `context-kit/SPEC.md` §The session-context hook — the compaction block, the fold paragraph, the carried-rule print and the stdin read (deltas 2 and 3). The "does not fire for a dispatched child" sentences at the session-role signal stay true, since the new event is another event; the roster probe named under this list found them.
- `context-kit/SPEC.md` §The load report, §The load limits — the agent brief piece, the `no-definition` row, the rule block, and the new reds and exit 2 (delta 5).
- `context-kit/SPEC.md` §Layout and configuration — the knob rows, the validator's refusals (role grammar, a carry file set but missing) and the new template in the layout tree (deltas 2, 3 and 4).
- `context-kit/SPEC.md` §Testing — unit tests for the compaction block, the carried-rule selection and the agent brief, and `check-context-load` pair cases for each new red (deltas 2, 3, 4 and 5).
- `context-kit/README.md` — an install step for the child-start template, and the compaction knobs (deltas 2 and 4).
- `guard-kit/SPEC.md` §guard-primer — "A brief re-arms it" becomes the session brief and the agent brief (delta 4).
- `delegation-kit/templates/agent-execution.md` — the new rule (delta 6).
- `delegation-kit/templates/clauses.md` — the new clause (delta 6).
- `delegation-kit/SPEC.md` §install-delegation, §Operative residency — the clause count and the worked case (delta 6); coverage (delta 7).
- `delegation-kit/SPEC.md` §Layout and configuration, §Testing — the coverage knobs and pair cases (delta 7).
- `drift-kit/SPEC.md` §The compaction census — its "What it does not measure" list points to §The failure census (delta 8).
- `drift-kit/SPEC.md` §Layout and configuration, §Testing, and `drift-kit/README.md` — the bucket knob, the arm's unit tests over a synthetic transcript, and the README arm line (delta 8).
- `scripts/context-config.knobs`, `scripts/delegation-config.knobs`, `.claude/agents/*.md` — this repo's binding and the re-rendered blocks (delta 9). `.claude/settings.json` is not edited by the build: its registration is a prepared diff (delta 9).
- `native/src/emit/context_load.rs` and `context-kit/checks/check-context-load.gate` — the knob list and the couples (delta 5).
- `docs/footprint.md`, `docs/check-graph.html` and the on-site SPEC mirror — regenerated (all deltas).

Rosters above came from `git grep -n "never for a dispatched child\|does not fire for a dispatched child\|no hook piece"`, `git grep -ln guard-primer`, `git grep -ln compaction-census` and `git grep -l receiver-trust` over the tracked tree, with the generated mirrors set aside. The settings and knob rows came from `grep -n` over `scripts/context-config.knobs`, `scripts/delegation-config.knobs` and `.claude/settings.json`.

## Retired spellings

- None — every delta adds a name or rewrites a passage, and no knob, arm, member or clause is renamed or removed.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the new rule, clause, live-state line and template note carry no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **A live firing** — one dispatched agent in this tree receives the agent brief, and one compaction prints the compaction block. Each is recorded in the gate-sdk measured record, which settles delta 1's inferred premise. The agent-brief firing waits on the operator applying the delta 9 settings diff, and possibly a harness restart.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
- [ ] **Entry moved** — `context-load-checks` moves to Done in a stage before the drain stage, with the commit that merges this amendment.
