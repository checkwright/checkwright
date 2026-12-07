# SPEC amendment: decision guard

Pairs `decision-id-act-gate`. An adopter runs its own guard refusing an act on a declared subject unless the act names an approved decision id, and a second adopter names the same guard its top pending ask. guard-kit ships the consumer-command members that could host it (§Consumer rules, §The tool guard), so each adopter writes the subject match, the id read and the lookup spawn itself. This amendment ships that mechanism: a subject set and a lookup command as consumer knobs, a `decision-guard` member on the edit and write tools, and the `decision_act` rule in the shell guard for a redirect onto a subject, both reading one predicate.

**Pending the lead's ruling: the carrier.** Delta 1 drafts carrier A, the id named in the act's own text. Options B and C and the grounds for A are in this unit's spec hand-back. Build does not start on delta 1 before the ruling lands here.

**What the tree does today**, each bullet with the probe that settled it:

- No member or rule reads a decision id or a declared subject set. Probe: `grep -rn "decision" native/src/guard native/src/hook`, no hit naming either.
- A consumer could host it today as a `tool-guard` command, which receives the payload as received and decides whole. Probe: §The tool guard.
- A predicate shared by a member and a shell rule has precedent in `native/src/guard/untrusted.rs`, read by rule `untrusted_bundle_read` and the `untrusted-read-guard` member. Probe: §Untrusted downloads.
- A lookup command of the task resolver's shape, its operand appended with no shell and its answer one line, is canon-kit's. Probe: canon-kit/SPEC.md §The shared spec adapters, **A lookup command** and **The answer**.
- The queue entry cites §The guard framework, a heading this SPEC does not carry. Probe: `grep -n "^## The guard framework" guard-kit/SPEC.md`, no hit; the member families it would name are §Consumer rules and §Untrusted downloads.

**Why the kit and not each adopter's command.** Two adopters carry or want the same subject match, id read, lookup spawn and verdict, and a copy per adopter drifts from the guard's readers at each reader change. The subjects, the ids and the approval stay the consumer's: the kit ships the mechanism and spells none of them.

**Why the id is named in the act's text (carrier A).** The approver of a call sees its input, so an id carried there is reviewable where the act is, on rule `script_interpreter`'s body-visibility ground. It needs no state between calls, and a claim stored for later acts would be a grant no call shows. Its cost: the governed file carries the id on the edited text, which a format with no comment syntax holds only in its data.

**Why the lookup gets the subject.** An approval is of an act on something. Appending the subject's path lets the consumer's tracker scope an id to the subjects it covers; a tracker that does not scope ignores the operand.

**Not taken:** a push or a publish as a subject. A push's subject is a ref and its act a remote write, which the edit and redirect readers do not see; a consumer gating one keeps its own consumer rule (§Consumer rules), and a measured case earns a kit reader.

## What changes

### (1) The predicate, the member and the rule {design-bearing} {user-facing: the entry's deliverable as filed by the lead from an adopter offer — an act on a declared subject, an edit or write tool call or a shell redirect onto a declared path, refused unless it names a decision id a consumer lookup of the task resolver's shape answers approved; the carrier, how an act names its id, pending the lead's ruling}

**Not yet applied.** guard-kit/SPEC.md gains a top-level section after §Untrusted downloads:

> ## The decision guard
>
> An act on a subject the consumer declares names the decision that approved it, and the guard refuses one that names none or one its lookup does not answer approved. The `decision-guard` member holds the edit and write tools to it, and the `decision_act` rule holds a shell redirect. Both read one predicate, `native/src/guard/decision.rs`. With `GUARD_KIT_DECISION_SUBJECTS` empty both are off.
>
> - **A subject** is a path matching a member of `GUARD_KIT_DECISION_SUBJECTS`, globs relative to the toplevel, matched as the tracked-path globs gate-sdk/SPEC.md §Layout and configuration reads. A path is read as §Untrusted downloads reads one: against the payload's working directory where relative, compared lexically with `..` folded, and made relative to the toplevel. A path outside the toplevel is no subject.
> - **The id** is the first `decision: <id>` token in the act's text, `<id>` a run of letters, digits, `.`, `_` and `-`. The act's text is an edit's replacement text, a write's content, a notebook edit's new source, or the shell command's raw view, a `#` comment included.
> - **The lookup** is `GUARD_KIT_DECISION_LOOKUP_CMD`, spawned with the id and the subject's toplevel-relative path appended after the argv's last element, under canon-kit/SPEC.md §The shared spec adapters' spawn terms for a lookup command: no shell, standard input null, the toplevel as working directory, killed with every process it started at `GUARD_KIT_DECISION_LOOKUP_TIMEOUT` seconds. Its standard output is one line, `approved`, `pending` or `unknown`, a carriage return before the newline being whitespace. It is spawned once per call, for the first subject the act reaches.
> - **The verdict.** `approved` lets the act through to the harness's own permission path, the guard printing nothing. No id, `pending` and `unknown` block at exit 2, naming the subject, the id where there is one, and the token to add or the decision to get approved. A lookup that cannot run, exits non-zero, outlives its bound or prints anything else blocks too, naming the knob and the fault: the subject is declared, and an act the lookup cannot clear is not cleared.
> - **A knob fault.** Subjects set with no lookup command, or a lookup timeout that is not a positive integer, is a fault. The member declines with an advise naming the knob file and the fault, as `tool-guard` does, since a block would stop the edit that repairs the config. The rule blocks, as the shell guard does on a refused knob read (§The shell guard).
>
> **`decision-guard`** is a before-tool-call member on Edit, Write and NotebookEdit. It reads the payload's `file_path`, or `notebook_path`, and the act's text above. A call on no subject prints nothing and exits 0. It runs inside a repository, its subjects being the tree's. <!-- harness-binding: the payload fields the member reads -->
>
> **Honest limits.** The guard reads that an act names an approved id, never that the act is the one approved: a session may name any id the lookup answers approved, so a tracker scoping ids to subjects narrows that, and the record of which id each act named is the call's own text. A write by any other route, a program writing a path it takes as an operand, a `cp` or a `git checkout`, is unread. An Edit naming its id in a replacement that removes the token leaves no id in the file, which the guard does not judge.

§The rule roster gains an item after rule `exec_in_place_write`'s:

> - **A redirect onto a declared subject** (`decision_act`) — Declares `raw` and `sq dq hd`. A segment whose redirect target, `>`, `>>` or `>|`, read on the skeleton, is a subject (§The decision guard) is judged by that section's verdict: **blocked** with no id or with a lookup that does not answer `approved`, and passing otherwise to the rules after it. The id is read off the raw view. A target spelled through an expansion is rule `expansion`'s, and a `tee` operand, a here-string target and a file a program opens itself fall through.
>   - **Placed before the auto-allow band**, so rule `bounded_write` never grants a write the decision guard refuses.

§The generic ruleset's admission bullets gain:

> - **A subject set the consumer declares, under a kit-owned token** admits the `decision_act` rule. The subjects and the lookup are consumer knobs and the `decision:` token is this kit's grammar, so the rule interprets no project vocabulary.

**Spelling until it lands.** Every text here spells the new rule as the `decision_act` rule, since `check-guard-registration` holds a rule citation to an existing roster item.

§Layout and configuration gains:

> - `GUARD_KIT_DECISION_SUBJECTS` — array of toplevel-relative path globs, default empty, which turns the decision guard off (§The decision guard).
> - `GUARD_KIT_DECISION_LOOKUP_CMD` — a command knob, default empty: the decision lookup, required where subjects are set.
> - `GUARD_KIT_DECISION_LOOKUP_TIMEOUT` — positive integer seconds bounding each lookup, default `10`.

In code:

- `native/src/guard/decision.rs`: the subject match, the token read and the lookup spawn, the spawn shared with canon-kit's resolver spawn rather than copied.
- `native/src/hook/decision.rs`: the member, registered in `native/src/hook/mod.rs`' member table, its knob roster and its source map, as `untrusted-read-guard` is.
- `native/src/guard/rules/` gains `decision_act`, registered in `native/src/guard/rules/mod.rs` after `exec_in_place_write`, `BASH` only.
- `native/src/knobs/guard_kit.rs` gains the three rows and their validator lines.

### (2) Wiring, the README and the hook page {mechanical}

**Not yet applied.**

- `guard-kit/templates/settings-hooks.json` gains the `decision-guard` entry on `Edit|Write|NotebookEdit`, and its `//` line names it.
- `plugin/hooks/hooks.json` gains the same entry; `guard-kit/README.md`'s wiring step names the member as optional.
- `guard-kit/templates/guard-config.knobs` gains the three commented knob lines.
- `.claude/settings.json` here registers nothing new: no subject is declared here, and the member on an empty set is inert.

### (3) The cases {mechanical}

**Not yet applied.**

- `guard-kit/gate-tests/decision-guard.test.sh`, on `untrusted-read-guard.test.sh`'s shape, under a case-local lookup answering by id: an Edit and a Write on a subject with no id, with a `pending` and with an `unknown` id block; with an `approved` id and off the subject set they pass silently; a lookup exiting non-zero blocks; subjects set with no lookup advises.
- `guard-kit/guard-tests/cases.tsv` gains a block under a `# rule \`decision_act\`` comment, under the same lookup: `printf x > <subject>` blocks; with `# decision: <approved>` it falls through; `printf x > <other>` falls through.
- §Testing's case-table paragraph names the new block in its own voice.

### (4) The release declaration {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains, under Behavior changes: **guard-kit's `decision-guard` member and `decision_act` rule** — new, off until `GUARD_KIT_DECISION_SUBJECTS` is set. Problem: an act on a governed subject could land with no approved decision, unless an adopter wrote its own guard. Probe: none, since an empty subject set changes no verdict. Under Knob changes, the three `GUARD_KIT_DECISION_*` knobs — new.

## Producers and consumers

- **The verdict.** Producer: the predicate, through the member and the rule (delta 1). Consumer: the session at the call, which names an id or gets one approved.
- **The `decision:` token.** Producer: the session, in the act's text. Consumers: the predicate (delta 1); a reviewer of the file or the transcript.
- **The lookup's answer.** Producer: the consumer's lookup command. Consumer: the predicate, once per call on a subject (delta 1).
- **The three knobs.** Producer: the consumer's knob file. Consumers: the predicate and the knob validator (delta 1).
- **The member's registration.** Consumers: the harness, through the templates and the plugin manifest (delta 2); `check-door-binding` and the hook page projections their freshness gates name.
- **The rule's name.** Consumers: `check-guard-registration` (delta 1).
- **Point 5.** No corpus narrows; with no subject set every verdict is as before.

## Existing sections updated

Roster probe: `grep -n "^## Untrusted downloads\|(\`exec_in_place_write\`)\|admits rule\|GUARD_KIT_UNTRUSTED_PREFIXES" guard-kit/SPEC.md`; `grep -rln "untrusted-read-guard" --exclude-dir=docs --exclude-dir=target .`.

- `guard-kit/SPEC.md` §The generic ruleset, §The rule roster, §Layout and configuration and the new §The decision guard (delta 1); §Testing (delta 3).
- `native/src/guard/decision.rs`, `native/src/hook/decision.rs`, `native/src/hook/mod.rs`, `native/src/guard/rules/mod.rs`, `native/src/knobs/guard_kit.rs` (delta 1).
- `guard-kit/templates/settings-hooks.json`, `plugin/hooks/hooks.json`, `guard-kit/README.md`, `guard-kit/templates/guard-config.knobs` (delta 2).
- `guard-kit/gate-tests/decision-guard.test.sh`, `guard-kit/guard-tests/cases.tsv` (delta 3).
- `.workflow/release-declarations.md` (delta 4).
- `docs/guard-kit/SPEC.md`, `docs/hooks/`, `docs/llms-full.txt`, `.workflow/surface-ceiling.txt` and the projections their freshness gates name (all deltas).

## Retired spellings

- None — no delta retires a spelling; every name here is new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the verdict, the token, the lookup and the knobs.
- [ ] **Instruction surfaces: instruction only** — none touched.
- [ ] **Merged with no information lost** — §The decision guard reads beside §Untrusted downloads as a second two-halved predicate, and the carrier ruling is stated in it without its options.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
