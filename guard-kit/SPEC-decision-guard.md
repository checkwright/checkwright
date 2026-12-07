# SPEC amendment: decision guard

Pairs `decision-id-act-gate`. An adopter runs its own guard refusing an act on a governed subject unless the act names an approved decision id, and a second adopter ranks the same guard first among its asks. guard-kit ships the consumer-command members that could host it (§Consumer rules, §The tool guard), so each adopter writes the subject match, the id read and the lookup spawn itself. The failure the guard exists for is an act that silently reverses a recorded decision. This amendment ships that mechanism: a consumer lookup that answers which decisions govern a path and whether an id is approved for it, a `decision-guard` member on the edit and write tools, and the `decision_act` rule in the shell guard for a shell write onto a governed path, both reading one predicate.

**What the tree does today**, each bullet with the probe that settled it:

- No member or rule reads a decision id or a governed path. Probe: `grep -rn "decision" native/src/guard native/src/hook`, no hit naming either.
- A consumer could host it today as a `tool-guard` command, which receives the payload as received and decides whole. Probe: §The tool guard.
- A predicate shared by a member and a shell rule has precedent in `native/src/guard/untrusted.rs`, read by rule `untrusted_bundle_read` and the `untrusted-read-guard` member. Probe: §Untrusted downloads.
- A lookup command of the task resolver's shape, its operands appended with no shell and its answer read off standard output, is canon-kit's. Probe: canon-kit/SPEC.md §The shared spec adapters, **A lookup command** and **The answer**.
- The queue entry cites §The guard framework, a heading this SPEC does not carry. Probe: `grep -n "^## The guard framework" guard-kit/SPEC.md`, no hit; the member families it would name are §Consumer rules and §Untrusted downloads.

**Why the kit and not each adopter's command.** Two adopters carry or want the same governance read, id read, lookup spawn and verdict, and a copy per adopter drifts from the guard's readers at each reader change. The governed paths, the ids and the approvals stay the consumer's: the kit ships the mechanism and spells none of them.

**Why the id is named in the act's text.** The approver of a call sees its input, so an id carried there is reviewable where the act is, on rule `script_interpreter`'s body-visibility ground. It needs no state between calls, and a claim stored for later acts would be a grant no call shows. Its cost: the governed file carries the id on the edited text, which a format with no comment syntax holds only in its data.

**Why two refusals and two lookup forms.** An act on a governed path is refused when it names no id, since the act may reverse a decision without saying so, and when the id it names is not approved for that path, since naming some approved decision is not naming the one that governs. The first needs the governance of a path with no id in hand, the **subject form**; the second needs the id judged against the path, the **check form**. A tracker that scopes ids to paths answers both from one record.

**Why the lookup's answer and not a declared subject list.** A list in the knob file beside the tracker would be a second record of what each decision governs, and a path the tracker governs but the list misses is exactly the silent reversal the guard exists to stop. With the subject form the tracker is the one source, and the off switch is the empty command. Its cost is one spawn per act on a path in the tree, which a consumer bounds inside its own command, a glob test or a cache ahead of its tracker, where its own layout is known. For the same reason the rule needs no new admission half: its subjects arrive through the consumer's lookup, and the `decision:` token and the lookup's answer grammar are this kit's artifacts, which §The generic ruleset's artifact half already admits.

**Not taken:** a push or a publish as a subject. A push's subject is a ref and its act a remote write, which the edit and write-target readers do not see; a consumer gating one keeps its own consumer rule (§Consumer rules), and a measured case earns a kit reader.

## What changes

### (1) The predicate, the member and the rule {design-bearing} {user-facing: the entry's deliverable as filed by the lead from an adopter offer, and the lead's carrier ruling at this spec stage, relaying that adopter's refinement — an act on a governed subject, an edit or write tool call or a shell write onto a governed path, refused when it carries no decision token and when its token is not approved for that subject; the id named in the act's text, stateless; a consumer lookup answering a bare subject's governing ids and an id-and-subject check}

**Not yet applied.** guard-kit/SPEC.md gains a top-level section after §Untrusted downloads:

> ## The decision guard
>
> An act on a path a recorded decision governs names the decision that approves it, so no act reverses one silently. The `decision-guard` member holds the edit and write tools to it, and the `decision_act` rule holds a shell write. Both read one predicate, `native/src/guard/decision.rs`. With `GUARD_KIT_DECISION_LOOKUP_CMD` empty both are off.
>
> - **The subject** is the act's target path, read as §Untrusted downloads reads one: against the payload's working directory where relative, compared lexically with `..` folded, and made relative to the toplevel. A path outside the toplevel is no subject and is not looked up. A shell command's subjects are its **write targets alone**, never every path word in it: the redirect targets rule `bounded_write` reads by value (`valued_targets`, `native/src/guard/rules/mod.rs`) and the targets of the write utilities its operand grammar reads (`write_targets`, `native/src/guard/rules/grants.rs`, a `GUARD_KIT_WRITE_BINS` member's operands, a removal included). A read operand, a path inside a quoted argument and a utility outside that roster are no subject.
> - **The path form.** Both lookup forms receive the subject as an **absolute, canonical** path: symlinks resolved, `..` and `.` folded. Where the file does not exist yet, its parent directory is canonicalized and the name appended, as `walk::physical_against` resolves a path (gate-sdk/SPEC.md §The crate's crosser), in the crate's one path dialect, through a parent that does not exist either. The lookup does its own prefix matching against its governed paths; the guard passes no relative form.
> - **The lookup** is `GUARD_KIT_DECISION_LOOKUP_CMD`, spawned under canon-kit/SPEC.md §The shared spec adapters' spawn terms for a lookup command: its operands appended after the argv's last element, no shell, standard input null, the toplevel as working directory, killed with every process it started at `GUARD_KIT_DECISION_LOOKUP_TIMEOUT` seconds. A carriage return before a newline is whitespace. It has two forms:
>   - **the subject form**, operands `subject <path>`, `<path>` in the path form above, answers the ids governing the path, one per line, or the one line `none`;
>   - **the check form**, operands `check <id> <path>`, `<path>` in the path form above, answers the one line `approved`, `pending` or `unknown`.
> - **The id** is the first `decision: <id>` token in the act's text, `<id>` a run of letters, digits, `.`, `_` and `-`. The act's text is an edit's replacement text, a write's content, a notebook edit's new source, or the shell command's raw view, a `#` comment included.
> - **The verdict.** The subject form runs first. `none` lets the act through. A governed path with no id in the act **blocks** at exit 2, naming the path and its governing ids and the token to add. With an id the check form runs: `approved` lets the act through, and `pending` or `unknown` **blocks**, naming the path, the id and its answer. An act let through reaches the harness's own permission path, the guard printing nothing.
> - **A fault.** A lookup that cannot run, exits non-zero, outlives its bound or prints off its form's grammar is a fault, named with the knob and the form. In the subject form it is an advise and the act proceeds, since no path is known governed and a block would stop every edit in the tree, the one repairing the lookup among them. In the check form it blocks, since the path is governed and an act the lookup cannot clear is not cleared. A lookup timeout that is not a positive integer is a knob fault: the member declines with an advise naming the knob file, as `tool-guard` does, and the rule blocks, as the shell guard does on a refused knob read (§The shell guard).
>
> **`decision-guard`** is a before-tool-call member on Edit, Write and NotebookEdit. It reads the payload's `file_path`, or `notebook_path`, and the act's text above. It runs inside a repository, the governed paths being the tree's. <!-- harness-binding: the payload fields the member reads -->
>
> **Honest limits.** The guard reads that an act names an id the lookup approves for its path, never that the act does what the decision approved. The record of which id each act named is the call's own text. Every act on a path in the tree spawns the subject form once, so the lookup's speed is each edit's. A write by any other route, a program writing a path it takes as an operand, a utility outside `GUARD_KIT_WRITE_BINS` and a `git checkout`, is unread. A subject-form fault fails open, loudly.

§The rule roster gains an item immediately after rule `exec_in_place_write`'s, ahead of the item the watch-interval amendment adds:

> - **A shell write onto a governed path** (`decision_act`) — Declares `raw`, `sq dq hd` and `dequoted`, the views its target reading takes. The command's write targets (§The decision guard, the subject) are judged in order by that section's verdict, the first that blocks deciding: **blocked** on a governed target with no id or an id not approved, and passing otherwise to the rules after it. The id is read off the raw view. A target spelled through an expansion is rule `expansion`'s, and a file a program opens itself, a utility outside `GUARD_KIT_WRITE_BINS` and an invocation the operand grammar does not read fall through.
>   - **Placed before the auto-allow band**, so rule `bounded_write` never grants a write the decision guard refuses.

§The generic ruleset's artifact half, "**An artifact whose grammar a kit owns** admits rule `git_mutation_under_producer`", re-phrases to admit the `decision_act` rule beside it: the `decision:` token and the lookup's two answer grammars are this kit's, and the governed paths arrive from the consumer's command, so the rule interprets no project vocabulary.

**Spelling until it lands.** Every text here spells the new rule as the `decision_act` rule, since `check-guard-registration` holds a rule citation to an existing roster item.

§Layout and configuration gains:

> - `GUARD_KIT_DECISION_LOOKUP_CMD` — a command knob, default empty, which turns the decision guard off: the lookup answering a path's governing decisions and an id's approval for it (§The decision guard).
> - `GUARD_KIT_DECISION_LOOKUP_TIMEOUT` — positive integer seconds bounding each lookup, default `10`.

In code:

- `native/src/guard/decision.rs`: the subject read, the token read, both lookup forms and the verdict, the spawn shared with canon-kit's resolver spawn rather than copied.
- `native/src/hook/decision.rs`: the member, registered in `native/src/hook/mod.rs`' member table, its knob roster and its source map, as `untrusted-read-guard` is.
- `native/src/guard/rules/` gains `decision_act`, registered in `native/src/guard/rules/mod.rs` immediately after `exec_in_place_write`, `BASH` only, so an advise ending the walk never passes a governed write; it calls `valued_targets` and `write_targets`, the second made `pub(super)`, and writes no third target reader.
- The subject's canonical form is made in `native/src/guard/decision.rs` once, for the member and the rule.
- `native/src/knobs/guard_kit.rs` gains the two rows and their validator lines.

### (2) Wiring, the README and the hook page {mechanical}

**Not yet applied.**

- `guard-kit/templates/settings-hooks.json` gains the `decision-guard` entry on `Edit|Write|NotebookEdit`, and its `//` line names it.
- `plugin/hooks/hooks.json` gains the same entry; `guard-kit/README.md`'s wiring step names the member as optional.
- `guard-kit/templates/guard-config.knobs` gains the two commented knob lines.
- `docs/hooks/` may gain the member's page, optional for a tree-bound member (gate-sdk/SPEC.md §check-hook-knobs-fresh), carrying no `init --user` line, since a tree-bound member is refused there.
- `.claude/settings.json` here registers nothing new: no lookup is set here, and the member on an empty command is inert.

### (3) The cases {mechanical}

**Not yet applied.**

- `guard-kit/gate-tests/decision-guard.test.sh`, on `untrusted-read-guard.test.sh`'s shape, under a case-local lookup governing one path by one id: an Edit and a Write on the governed path with no token block naming the id; with a `pending`, an `unknown` and an approved-elsewhere id they block; with the approved id they pass silently; on an ungoverned path they pass with no check spawned; a subject-form fault advises and passes; a check-form fault blocks; a refused timeout advises.
- `guard-kit/guard-tests/cases.tsv` gains a block under a `# rule \`decision_act\`` comment, under the same lookup: `printf x > <governed>` blocks; with `# decision: <approved>` it falls through; `printf x > <ungoverned>` falls through; `tee <governed>` blocks, a write utility's operand being a write target; `cat <governed> > <ungoverned>` falls through, the governed path being a read operand and no write target.
- The path-form case, in `decision-guard.test.sh`: a lookup recording its operands, an Edit naming the governed file through a `..` fold and a symlink, and a Write naming a file not yet created, each answered with the one absolute canonical path, the new file's being its canonical parent with the name appended.
- §Testing's case-table paragraph names the new block in its own voice.

### (4) The release declaration {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains, under Behavior changes: **guard-kit's `decision-guard` member and `decision_act` rule** — new, off until `GUARD_KIT_DECISION_LOOKUP_CMD` is set. Problem: an act on a path a recorded decision governs could reverse it silently, unless an adopter wrote its own guard. Probe: none, since an empty lookup changes no verdict. Under Knob changes, one bullet each: `GUARD_KIT_DECISION_LOOKUP_CMD` — new: the command knob, default empty, which turns the decision guard off, and `GUARD_KIT_DECISION_LOOKUP_TIMEOUT` — new: positive integer seconds bounding each lookup, default `10`. Problem: no knob named the lookup an adopter's decision guard needed. Probe: none, knobs no consumer meets until it opts in.

## Producers and consumers

- **The verdict.** Producer: the predicate, through the member and the rule (delta 1). Consumer: the session at the call, which names the governing id or gets one approved.
- **The `decision:` token.** Producer: the session, in the act's text. Consumers: the predicate (delta 1); a reviewer of the file or the transcript.
- **The subject form's ids.** Producer: the consumer's lookup. Consumers: the predicate, which arms on a governed path, and the block message, which names them to the session (delta 1).
- **The check form's answer.** Producer: the consumer's lookup. Consumer: the predicate, once per act carrying an id on a governed path (delta 1).
- **The two knobs.** Producer: the consumer's knob file. Consumers: the predicate and the knob validator (delta 1).
- **The member's registration.** Consumers: the harness, through the templates and the plugin manifest (delta 2); `check-door-binding` and the hook page projections their freshness gates name.
- **The rule's name.** Consumers: `check-guard-registration` (delta 1).
- **Point 5.** No corpus narrows; with no lookup set every verdict is as before.

## Existing sections updated

Roster probe: `grep -n "^## Untrusted downloads\|(\`exec_in_place_write\`)\|An artifact whose grammar a kit owns\|GUARD_KIT_UNTRUSTED_PREFIXES" guard-kit/SPEC.md`; `grep -rln "untrusted-read-guard" --exclude-dir=docs --exclude-dir=target .`.

- `guard-kit/SPEC.md` §The generic ruleset, §The rule roster, §Layout and configuration and the new §The decision guard (delta 1); §Testing (delta 3).
- `native/src/guard/decision.rs`, `native/src/hook/decision.rs`, `native/src/hook/mod.rs`, `native/src/guard/rules/mod.rs`, `native/src/guard/mod.rs` (its module list), `native/src/guard/host.rs` (the `Host` field and `KNOBS` rows the rule reads the lookup through), `native/src/knobs/guard_kit.rs` (delta 1).
- `native/src/hook/binding.rs` (the NotebookEdit tool and its payload fields), `gate-sdk/SPEC.md` §The hook contract's binding table and its count of the members that read the tree, and the `hook/mod.rs` test holding that count (delta 1).
- `guard-kit/templates/settings-hooks.json`, `plugin/hooks/hooks.json`, `guard-kit/README.md`, `guard-kit/templates/guard-config.knobs`, `docs/hooks/`, an optional page for a tree-bound member, carrying no `init --user` line (gate-sdk/SPEC.md §check-hook-knobs-fresh) (delta 2).
- `guard-kit/gate-tests/decision-guard.test.sh`, `guard-kit/guard-tests/cases.tsv` (delta 3).
- `.workflow/release-declarations.md` (delta 4).
- `docs/guard-kit/SPEC.md`, `docs/llms-full.txt`, `.workflow/surface-ceiling.txt` and the projections their freshness gates name (all deltas).

## Retired spellings

- None — no delta retires a spelling; every name here is new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the verdict, the token, both lookup forms and the knobs.
- [ ] **Instruction surfaces: instruction only** — none touched.
- [ ] **Merged with no information lost** — §The decision guard reads beside §Untrusted downloads as a second two-halved predicate, and its two refusals read as one rule against silent reversal.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
