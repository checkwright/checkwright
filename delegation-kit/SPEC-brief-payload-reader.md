# SPEC amendment: brief-payload-reader

Pairs `brief-payload-reader`. `check-brief-authority` reads a brief only as a file operand, so a brief passed inline to the dispatch tool reaches the agent unread. The inline form is the common one, and every dispatch this repo's lead makes takes it. This amendment adds rule D7 to `agent-dispatch-guard`. D7 reads the dispatch's prompt through the gate's rule files, grammar and matcher. Its decision class is a consumer's choice of `off`, `advise` or `deny`, and its rule files resolve absolute where the hook runs with no repository.

**What the tree does today**, each bullet with the probe that settled it:

- `native/src/hook/dispatch.rs` reads the dispatch's type, isolation and model and the child id. It reads no prompt. `prompt` is in `UNREAD` in `native/src/hook/binding.rs`, and gate-sdk/SPEC.md §The hook contract's Claude Code table says no member reads an `Agent` call's `prompt`.
- `native/src/gates/brief_authority.rs` holds `parse_rules`, `load_rules` and `judge(brief, text, rules)`, each private to the gate. `load_rules` opens each `DELEGATION_KIT_BRIEF_RULES` word as given, relative to the gate's working directory, the repository root, and returns a fault for a missing or malformed file.
- delegation-kit/SPEC.md §check-brief-authority already sketches the payload reader as a hook rule owing its own decision class and its own rule-file resolution, reusing the grammar and matcher unchanged. Its honest limit *A dispatch payload is not read* is the gap.
- `hook::tree_free_path` refuses a relative path when the hook runs with no repository, and D5 already reads `DELEGATION_KIT_AGENT_DIR` through it (`tier_inputs`).
- The guard's degradation posture is fail-open but loud: a knob read fault costs its rule one advisory note and never the dispatch (§The delegation model, the degradation table).
- `DELEGATION_KIT_BRIEF_RULES` is empty in this repo (`scripts/delegation-config.knobs` binds no rule file).

## What changes

### (1) Rule D7 and its decision class {design-bearing} {user-facing: the entry's deliverable, a dispatch-guard rule reading the prompt through the gate's grammar and matcher, its decision class settled as a consumer selector `off|advise|deny` with `off` the default}

**Not yet applied** — §The delegation model's rule table gains a row after D6:

> | D7 | brief rules | `DELEGATION_KIT_BRIEF_PAYLOAD` is not `off`, and the dispatch's prompt breaks a rule in `DELEGATION_KIT_BRIEF_RULES` (§check-brief-authority) | `deny`: block; `advise`: advise |

The order paragraph gains a sentence: *D7 runs after D6, since a dispatch whose shape is wrong is refused for that before its text is judged. Under `advise` its notes join D3's in one advisory.* A paragraph follows D6's:

> **D7 reads the brief the dispatch carries.** The prompt is judged with §check-brief-authority's rule files, grammar and matcher, each line of the prompt a line of the brief, and its findings read as the gate's, the brief named `dispatch prompt`. `DELEGATION_KIT_BRIEF_PAYLOAD` picks what a finding does: `off`, the default, reads nothing; `advise` relays every finding and lets the dispatch through; `deny` blocks, the message carrying the findings and naming the lawful shape, the brief reworded with every `require` section in the prompt itself, since D7 reads the prompt alone and a stub pointing at a file fails any `require` rule. An empty `DELEGATION_KIT_BRIEF_RULES` leaves D7 inert under every value, as an empty roster leaves D2.
>
> - **Why the class is the consumer's.** A rule set written for briefs on file can catch an inline brief no author wrote against it, and a block there stops a live dispatch. A consumer adopting the reader advises first and denies once its rules read clean on its own dispatches. The kit ships no one choice.
> - **Why D7 may key on the prompt where D3 and D4 may not.** D3 and D4 judge a structural fact, which the prompt's wording would only approximate. D7 judges the wording itself, against patterns the consumer wrote for it. A dispatcher can reword around a pattern, which is the gate's lexical limit and the same here.
> - **Honest limit, the resume.** A message-tool resume carries new instructions to a child the guard does not see, as D2's resume limit states. D7 reads the dispatch's prompt alone.

The degradation table's payload-unparseable row and the validator-fault bullet each name D7 beside D2, D4, D5 and D6 among the rules left unenforced, and the table gains three rows:

> | `DELEGATION_KIT_BRIEF_PAYLOAD` or `DELEGATION_KIT_BRIEF_RULES` fails its own read, or a rule file is missing or malformed | advisory naming D7 unenforced and the fault; the other rules unaffected |
> | the run has no repository and a `DELEGATION_KIT_BRIEF_RULES` word is not absolute | advisory naming D7 unenforced, the fault `hook::tree_free_path` words |
> | the prompt absent from a parseable payload | D7 reads an empty brief, so only `require` rules can fire |

**Not yet applied** — §check-brief-authority's paragraph *A file, not the dispatch payload, is read first* is rewritten:

> **A file is read here, and the dispatch payload by the dispatch guard.** A file is the one form every dispatcher holds. The inline brief is read by rule D7 of `agent-dispatch-guard` (§The delegation model), with this section's rule files, grammar and matcher. Its decision class is `DELEGATION_KIT_BRIEF_PAYLOAD`. Where the hook runs with no repository, it takes the rule files' absolute paths only.

and its honest limit *A dispatch payload is not read* is rewritten:

> - **A dispatch payload is read only where D7 is armed.** With `DELEGATION_KIT_BRIEF_PAYLOAD` at `off`, the default, or the guard unwired, a brief passed inline reaches the agent without this gate unless the dispatcher writes it out and runs the gate first.

§Layout and configuration gains a knob bullet after `DELEGATION_KIT_BRIEF_RULES`:

> - `DELEGATION_KIT_BRIEF_PAYLOAD` — D7's decision class (§The delegation model), `off`, `advise` or `deny`; default `off`, in which case D7 is inert. The table validator refuses any other value.

`templates/delegation-config.knobs` gains the commented examples of both knobs, since it carries none for `DELEGATION_KIT_BRIEF_RULES` today.

This repo leaves D7 `off`, since it binds no rule file.

### (2) The binding row {mechanical}

**Not yet applied** — `native/src/hook/binding.rs` gains `DISPATCH_PROMPT = "prompt"` and drops `prompt` from `UNREAD`. gate-sdk/SPEC.md §The hook contract's Claude Code tool-call bullet reads `prompt` among the `Agent` fields and no longer names it unread. The bullet's `description` clause keeps its text.

### (3) The code {mechanical}

**Not yet applied** — `parse_rules`, `judge` and a rule-file loader taking a resolver become `pub(crate)` in `native/src/gates/brief_authority.rs`. The gate passes the repository-root resolver, and D7 passes one that runs each word through `hook::tree_free_path` first. `dispatch.rs` reads the class knob, then the rules, after D6, routing a `deny` finding to the block and an `advise` finding to the notes. `native/src/knobs/delegation_kit.rs` gains `Row::scalar("DELEGATION_KIT_BRIEF_PAYLOAD", "off")` and its validator line, beside `DELEGATION_KIT_REQUIRE_TIER`'s.

### (4) The cases {mechanical}

**Not yet applied** — D7's cases are crate tests beside the member, each writing a scratch rule file, since the dispatch-guard table's columns carry no prompt. They are: a forbidden line blocks under `deny` and advises under `advise`; an `unless`-excused line passes; a missing `require` section fires; `off` passes a forbidden line; an empty rules knob is inert; a malformed rule file and a relative path with no repository each advise D7 unenforced and let the dispatch through. §Testing's sentence *Every rule still carries a firing and a non-firing case* covers D7 through those tests, and its rule list gains D7's pair. The table validator's crate test gains the refused value.

## Producers and consumers

- **`DELEGATION_KIT_BRIEF_PAYLOAD`.** Producer: the consumer's knob file (delta 1). Consumer: `agent-dispatch-guard` (delta 3).
- **`DELEGATION_KIT_BRIEF_RULES`.** Producer: unchanged. Consumers: `check-brief-authority` and now D7, through one loader (delta 3).
- **D7's verdicts.** Producer: the guard (delta 1). Consumer: the harness, beside the budget guard's.
- **The `prompt` field.** Producer: the harness's dispatch payload. Consumer: D7, through the binding row (delta 2).
- **Point 2, roster-holding readers.** The rule table and its order paragraph, the degradation table, the knob table and the SPEC's knob roster read by `check-knob-citation` and `check-knob-default-coupling`, and the binding table's held set, checked against gate-sdk/SPEC.md §The hook contract by the binding unit test. Roster probe: `git grep -n -e 'D6' -e DELEGATION_KIT_REQUIRE_TIER -- delegation-kit native/src/hook native/src/knobs` and `git grep -n 'prompt' -- native/src/hook/binding.rs gate-sdk/SPEC.md`.
- **Point 5, narrowing.** None at the default. Under `deny`, a dispatch the guard allowed blocks where its prompt breaks a consumer's rule, which is the feature.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `delegation-kit/SPEC.md` §The delegation model — the D7 row, the order sentence, the paragraph and its bullets, the degradation rows (delta 1).
- `delegation-kit/SPEC.md` §check-brief-authority — the rewritten paragraph and honest limit (delta 1).
- `delegation-kit/SPEC.md` §The delegation model's degradation table, its payload-unparseable row and its validator-fault bullet, and `native/src/hook/dispatch.rs`' `degraded()` list — D7 joins the rules named unenforced (deltas 1 and 3).
- `delegation-kit/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `delegation-kit/SPEC.md` §Testing — D7's firing and non-firing pair (delta 4).
- `delegation-kit/README.md` — the brief-authority paragraph names D7 (delta 1).
- `delegation-kit/templates/delegation-config.knobs` — the example (delta 1).
- `gate-sdk/SPEC.md` §The hook contract — the Claude Code tool-call bullet (delta 2).
- `native/src/hook/binding.rs` — the row (delta 2).
- `native/src/gates/brief_authority.rs`, `native/src/hook/dispatch.rs` and `native/src/knobs/delegation_kit.rs` — the shared loader, D7 and the row (delta 3).
- `native/src/hook/mod.rs` — the `agent-dispatch-guard` row's knob slice gains the two knobs (delta 3).
- `docs/hooks/agent-dispatch-guard.md` and `gate-sdk/gate-tests/check-hook-knobs-fresh/good/hooks/agent-dispatch-guard.md` — the generated knob table, the rule list and the `What it reads` line, which `check-hook-knobs-fresh` holds byte-equal to the arm's rendering (deltas 1 and 3).
- `.workflow/release-declarations.md` — a knobs bullet and a behaviour-change bullet for D7 (delta 1).
- `docs/delegation-kit/SPEC.md` and `docs/gate-sdk/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- `A dispatch payload is not read`, the honest limit's title, becomes `A dispatch payload is read only where D7 is armed` (delta 1).
- `A file, not the dispatch payload, is read first`, the paragraph's lead, becomes `A file is read here, and the dispatch payload by the dispatch guard` (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — D7's block and advisory carry the findings and the lawful shape, never the grounds, and the lawful shape is the prompt carrying every `require` section.
- [ ] **Merged with no information lost** — the brief-authority paragraph and honest limit are rewritten, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `brief-payload-reader` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
