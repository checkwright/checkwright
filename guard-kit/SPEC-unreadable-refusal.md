# SPEC amendment: unreadable-refusal

Pairs `guard-unreadable-refusal`. When a shell-guard rule is tripped by a call it cannot fully read, the rule declines and the call falls through to the harness prompt (guard-kit/SPEC.md §The generic ruleset, *A decline biases toward passing*). In an agent-driven run that prompt either stalls the run or is approved without being read. This amendment does five things. It adds a doctrine rule, *a guard refuses what it cannot read*. It gives the shell guard a consumer-selectable **unread posture** and a per-rule fault-posture table. It makes the guard's two silent malfunctions loud. It adds a log, so a consumer can measure the refusal rate and revert on it. It binds this repo's own posture.

**Direction (scope, set record and entry, not a ruling).** The rule ships as a consumer-selectable posture under doctrine-kit/DOCTRINE.md's Policy-as-choice, with today's behaviour among the set. The calibration is older than its knob, so the kit default is the shipped value and an upgrade moves no verdict. A consumer that selects the refusal takes the tightening. This repo binds its own choice here (delta 7).

**What the tree does today**, each bullet with the probe that settles it:

- A rule that meets an option, word or construct its walk does not model declines. That decline is indistinguishable from a decline on a call the rule has nothing to say about: both return `Ok(None)`, and the engine walks on. Probe: `grep -n "pub type Decided" native/src/guard/engine.rs` and the `Ok(None) => {}` arm of `decide_over`.
- The variant lane's limits table admits re-spellings for two rules only, `emitter_write` (8 rows) and `pgrep_self_match` (1 row). No enforcement rule declines on a re-spelling of a kit row. Probe: `grep -v '^#' guard-kit/guard-tests/variant-limits.tsv | cut -f2 | sort | uniq -c`.
- An absent, empty or unparseable payload exits 0 with nothing written. So does a tool no reader serves, and so does a payload with no command string. Probe: guard-kit/SPEC.md §The shell guard, call steps 1 and 3, and `native/src/hook/shell_guard.rs` `run`, `let Some(p) = payload.value() else { return 0 }`.
- The view fault and the consumer-command fault are already fail-open-but-loud. Probe: guard-kit/SPEC.md §The fail-open postures, the third-posture paragraph, and `fault_message` in `native/src/guard/engine.rs`.
- Two rules already carry a block/advise/off selector, `GUARD_KIT_EXEC_OVERWRITE` and `GUARD_KIT_INLINE_EVAL`. Probe: guard-kit/SPEC.md §Layout and configuration.
- Blocks are written to no log. The friction log holds fall-throughs alone. Probe: guard-kit/SPEC.md §The shell guard, call step 7.

## What changes

### (1) The doctrine rule {design-bearing}

**Not yet applied.** doctrine-kit/DOCTRINE.md's `## Engineering-craft rules` gains a craft entry numbered 47, after *A cadence sweeps for what units left behind*:

> 47. **A guard refuses what it cannot read.** A guard judges the simple forms of the calls it guards precisely. A call that trips one of its rules while carrying a shape the guard cannot fully read is refused. The refusal names the simple form the guard does read, and the call is neither analysed further nor handed to a prompt. Where the act has a gate of its own, that gate stays the authority, and the guard only warns. Where the act has no gate of its own, the guard is the gate and fails closed. A guard that cannot run at all is a different case and refuses nothing: for a payload it cannot parse, or a tool it has no reader for, it lets the call pass and says loudly what it did not enforce. Which rules refuse and which only warn, and whether a consumer takes the refusal at all, is the adopter's calibration.
>
>     *Under agent work:* an unread shape handed to a permission prompt either stalls an unattended run or is approved by a reader who has no time to read it, so the prompt guards nothing. Teaching the guard one more escaping form invites the next, and an agent trying variant spellings wins that race. Refusing the unread shape ends the race at the cost of one re-issue in the simple form.
>
>     *Enforced by:* partly mechanism. guard-kit's shell guard carries the posture as a consumer-selectable set with a per-rule table, and `check-guard-registration` holds that table in lockstep with the rules ([guard-kit/SPEC.md](../guard-kit/SPEC.md) §The unread posture). Whether a guard's simple forms are read precisely, and whether a refusal's named form passes, are judged at review. This rule is *A refusal names the nearest allowed form*'s sibling for a guard: that rule says what a refusal must carry, and this one says when a guard that cannot read must refuse.
>
>     *Stages:* spec, build

It is a craft rule, so it carries a `*Stages:*` trailer (doctrine-kit/SPEC.md §check-doctrine-registration, assertion D) and no digest bullet. Spec writes a guard's posture and build lands its rules.

**Why the refusal names only the simple-command form.** The deliverable's wording offers a script-file form as an alternative. guard-kit's script-file form is the `--scratch-run` arm, whose body no shell rule reads (§scratch-run). Under a deny rule, naming that form would steer the call around the very rule that refused it, which is a bypass rather than a nearest allowed form (*A refusal names the nearest allowed form*). So the doctrine says "the simple form the guard does read". guard-kit's refusal names the script-file form only where the refusing rule's own corrective already names it (rules `shell_wrapper` and `script_interpreter`).

### (2) The unread outcome and the posture section {design-bearing} {user-facing: none under the default; under `refuse`, a call a deny rule cannot read goes from the harness prompt to a block}

**Not yet applied.** guard-kit/SPEC.md gains `### The unread posture`, after §The fail-open postures:

> **A rule is tripped but unread** on a call when two things hold. First, its **trigger** occurs in the call: the program word the table below names, compared by value with the dequoted view's words, past a wrapper. Second, its walk then declines on a construct it does not model, which is the decline in §The generic ruleset's first shared direction, short of a decision. The rule returns the **unread** outcome there instead of declining. Any other decline stays a decline. A grant or a rewrite never returns unread: a missed grant costs one permission decision, never a blessed call.
>
> **What the engine does with an unread outcome turns on `GUARD_KIT_UNREAD_POSTURE`:**
>
> - `off`, the default, keeps the shipped behaviour. Unread is a decline and the walk goes on, with nothing logged and nothing said.
> - `advise` changes no verdict. Unread is a decline and the walk goes on. An advisory naming each unread rule and its trigger rides whatever verdict the walk returns, as a note does (call step 5). Each unread rule appends an `advised` line to the unread log (below). This is the measurement setting, which gives a consumer the baseline its revert signal compares against.
> - `refuse` applies the table. Under a `deny` row, unread ends the walk with a block at that rule's position, as a deciding rule does, and appends a `refused` line. Under an `advise` row, unread is taken as under the `advise` value.
>
> **The refusal**, rendered as the rule's block is (§The shell guard), names three things: the rule, the construct its walk did not model, and the **simple-command form** the rule reads, which is the same call with each word unquoted and unescaped, no `command` lead, and one statement per call. That form is read and decided on its merits, so it may itself be refused by the rule's ordinary test. The script-file form is named only where the rule's own corrective names it. The other route is the act's own gate: where the act has one, the table gives that rule an `advise` row, so no refusal stands in front of that gate.
>
> **The table** carries every rule outside the auto-allow band and rule `abs_script`. Each row gives the rule's trigger, its posture and the posture's ground. The ground is one test: **does the act have a gate after this rule?**
>
> - `deny` — a miss lands a write or a read that no later gate reads. The guard is the gate.
> - `advise` — a miss costs a permission decision, a re-issue or wall-clock time. Or the act's own gate (a commit hook, a push gate, the harness prompt the steer exists to save) still holds it.
>
> A rule that carries its own block/advise/off selector takes its posture from the selector's value: `block` reads as `deny`, `advise` as `advise`, and `off` gives no unread outcome at all.
>
> | rule | trigger | posture | ground |
> |---|---|---|---|
> | `untrusted_bundle_read` | a bundle-path word | deny | the read is the act, and no later gate sees its bytes |
> | `cd_compound` | `cd` | advise | spelling steer: a miss costs a prompt |
> | `git_c_root` | `git` | advise | spelling steer |
> | `scratch_redirect` | a redirect | advise | spelling steer |
> | `abs_prefix` | the root path | advise | spelling steer |
> | `expansion` | `$`, a backtick | advise | spelling steer; its read is the reader's own |
> | `brace_glyph` | `{` | advise | spelling steer |
> | `sed_file` | `sed`, `awk`, `perl`, `python` | advise | tool steer |
> | `inline_eval` | an interpreter | `GUARD_KIT_INLINE_EVAL` | its own selector |
> | `find_glob` | `find` | advise | tool steer |
> | `find_exec` | `find` | advise | tool steer |
> | `cat_file` | `cat` | advise | tool steer |
> | `git_grep` | `git` | advise | tool steer |
> | `pgrep_self_match` | `pgrep`, `pkill` | advise | a miss costs a wait that never ends, not a write |
> | `bare_sleep` | `sleep` | advise | a miss costs wall-clock time |
> | `git_mutation_under_producer` | `git` | deny | a tracked-tree write under a live producer, which no later gate reads |
> | `background_no_record` | a backgrounded call | deny | no later reader learns of an unrecorded producer |
> | `wait_no_producer` | a loop keyword | advise | a miss costs wall-clock time |
> | `commit_only_paths` | `git` | deny | a swept foreign path commits under the wrong message, and no gate reads authorship |
> | `git_stash` | `git` | deny | a concurrent session's edits leave the tree, and no gate sees it |
> | `exec_in_place_write` | `cp`, `install` | `GUARD_KIT_EXEC_OVERWRITE` | its own selector |
> | `watch_interval` | `gh` | advise | a miss costs rate-limit budget |
> | `allowlist_chain` | an allowlisted lead | advise | a miss costs the prompt the steer exists to save |
> | `git_rewrite` | `git` | advise | advisory by design; the commit's own gates still run |
> | `rm_tracked` | `rm` | deny | an unstaged deletion that a later `add -A` sweeps, which no gate reads |
> | `script_interpreter` | an interpreter | deny | the approver cannot see the body, so the prompt is no gate |
> | `grant_path_slot` | a committed pattern's match | deny | the harness's own matcher grants what the guard declines |
> | `emitter_write` | an emitter | advise | a miss costs a prompt |
> | `shell_wrapper` | `bash`, `sh` | deny | the payload is invisible to every rule and to the matcher |
> | `worktree_confinement` | a main-checkout path | deny | a write past the isolation boundary, which no gate reads |
>
> The table is keyed by rule name, so a later per-rule selector extends it rather than replacing it. An inserted rule takes a row in the same commit (`check-guard-registration`, assertion E). The PowerShell reader runs the same outcome for the rules whose shells clause names it.
>
> **The unread log** is `GUARD_KIT_UNREAD_LOG`. Each line is `<refused|advised><TAB><rule><TAB><command>`, with the command in the friction log's entry encoding. It is per-iteration capture: the close-stage triage counts it per rule and drains it (§The close-stage triage step). It declares itself on the close-surface roster as the hit log does:
>
> > close-surface: .workflow/unread-calls.log advisory reclaim=bash gate-sdk/bin/run-gates.sh --emit capture-drain .workflow/unread-calls.log
>
> **What it does not hold, stated:** the trigger is a word match, so a call that carries a rule's program only as data trips it. Under `refuse` such a call is refused when that rule also declines on an unmodelled construct. The refusal costs one re-issue in the simple form, and the `refused` line records it, which is the input to the revert signal.

### (3) The engine and the rule table {design-bearing}

**Not yet applied.** `native/src/guard/engine.rs`: `Decided` gains the unread outcome. Its shape is the build's choice: an `Unread(&'static str)` carrying the construct, or an equivalent. `decide_over` applies the posture as delta 2 states, and the advisory rides the notes path. The crate's rule table gains a per-rule posture field: `deny`, `advise`, a selector reference, or none. Each rule marks the decline sites that its trigger match reaches. Under `GUARD_KIT_UNREAD_POSTURE=off` the walk does what it does today.

### (4) Loud malfunction {design-bearing} {user-facing: an unparseable payload, a tool no reader serves, and a payload with no command string each gain an advisory; no verdict moves}

**Not yet applied.** guard-kit/SPEC.md §The shell guard, call step 1. Its sentence "An absent, empty or unparseable payload exits 0 with nothing written." becomes:

> An absent or empty payload exits 0 with nothing written: no harness sends one, so it marks a hand run, and an advisory there is noise. A payload that is present but does not parse exits 0 with an advisory naming the parse failure: no rule ran, and the call takes the harness's own permission path.

Call step 3. Its sentence "Any other tool name, or a payload whose tool input carries no command string, exits 0 with nothing written and nothing logged." becomes:

> Any other tool name exits 0 with an advisory naming the tool. The advisory says the shell guard serves the bash and PowerShell tools, and that a matcher reaching another tool is wired to the tool guard (§The tool guard). A payload whose tool input carries no command string exits 0 with an advisory naming the missing field. Neither is logged. A consumer-stage fault rides either advisory.

§The fail-open postures, the first sentence, becomes:

> Fail-open is the default posture for a malfunction: an unparseable payload, a tool no reader serves and a view fault each leave the call to the harness's own permission path, and each says so (the fail-open-but-loud posture below). A call the guard can read but a rule cannot is no malfunction. §The unread posture decides it.

These advisories do not depend on the posture knob. The fail-open-but-loud posture is already the stated one for this class. An advise moves no decision, so the claim that an upgrade moves no verdict holds.

### (5) `check-guard-registration` assertion E {design-bearing}

**Not yet applied.** guard-kit/SPEC.md §check-guard-registration gains:

> - **E, the posture table.** §The unread posture's table names each rule at most once. Every name resolves to a roster name. Each row's posture equals the crate table's posture for that rule. A rule the crate gives a posture has a row, and a rule with no posture has none. A finding names the rule and both sides.

The table file's grammar gains an optional fourth field, `<posture>`, which is `deny`, `advise`, `selector:<KNOB>` or absent (none). The section's resolution list adds an unparseable posture cell, at exit 3. The fixture pair gains a row in lockstep on the `good/` side and a posture mismatch on the `bad/` side. The sibling test gains a malformed posture cell. The clean line adds the row count. The section's count of its assertions, "four" in its lead sentence and again in its fixture sentence, reads five.

### (6) The knobs and the triage step {mechanical}

**Not yet applied.** guard-kit/SPEC.md §Layout and configuration gains:

> - `GUARD_KIT_UNREAD_POSTURE` — the unread-outcome selector (§The unread posture): `off`, `advise` or `refuse`. The default is `off`, and an empty value takes the default. The kit's validator refuses any other value. It is a selector on `GUARD_KIT_WORKTREE_READS`' ground: whether a guard refuses what it cannot read is a calibration, and `off` keeps the shipped behaviour (doctrine-kit/DOCTRINE.md, Policy-as-choice).
> - `GUARD_KIT_UNREAD_LOG` — derived default `${GATE_SDK_WORKFLOW_DIR:-.workflow}/unread-calls.log`, the unread log (§The unread posture).

"All three logs are per-iteration scratch" becomes "All four logs …". `templates/guard-config.knobs` gains both knobs, commented at their defaults.

§The close-stage triage step gains a step after step 1:

> 2. Drain the unread log, if present. Count its lines per rule and per class (`refused`, `advised`), and judge each `refused` line: a refusal of a call whose act the rule's subject does not cover is a **false refusal**. File a rule whose read the counts show is short as a gap.

The steps after it renumber, and "One step, two reports, one reader" stays true.

The `--run-guard-tests` arm and the `--guard-verdict` arm each point `GUARD_KIT_UNREAD_LOG` at their own scratch, as they point `GUARD_KIT_LOG` there (§Testing, the ad-hoc probe rule). A probe writing to the live log would skew the revert signal.

### (7) This repo's binding {design-bearing} {user-facing: this repo's sessions take the refusal}

**Not yet applied.** `scripts/guard-config.knobs` gains:

```
# spec: guard-kit/SPEC.md §The unread posture — this repo takes the refusal as the kit's first adopter
GUARD_KIT_UNREAD_POSTURE = refuse
```

**The ruling, with grounds (spec, within the scope direction, not a ruling).** This repo binds `refuse`, on four grounds:

1. **First adopter.** The kit ships the posture to an adopter who asked for it. This repo runs it first, through the surface an adopter is given (doctrine-kit/DOCTRINE.md, *A project shipping a tool its adopters run is that tool's first adopter*), so a defect in the refusal surfaces here before the adopter's own instance.
2. **Agent-driven sessions.** This repo's stage sessions are dispatched agents. A prompt on an unread shape either stalls a lead's dispatch or is approved without being read, which is the failure the deliverable names.
3. **The expected volume is low.** The adopter's baseline, 26 refusals a day over 1004 sessions and most of them false, was measured on a text guard that re-parses command text with patterns. This guard reads through a tokenizer and views. Its limits table holds re-spellings that only two rules decline, and both are `advise` rows. So no deny rule is known to decline on a re-spelling of its own cases. This is inferred for live calls: the log measures it from the first session.
4. **The revert signal is named first.** Revert this binding to `advise`, by a recorded decision at a close, when the triage finds either of two things. One is two false refusals in one iteration. The other is a `refused` line whose named simple form the same rule then refused on its read rather than on its merits. The second is a refusal with no passing form, which breaches *A refusal names the nearest allowed form*. The adopter's KPI keeps its own shape for its own instance: a refusal rate at most half its baseline over 14 days, and revert if a push skips its act gate. The kit's `advise` setting is the instrument that takes the baseline.

### (8) The cases {mechanical}

**Not yet applied.** The kit's decision tables run with no consumer knob file, so they hold the `off` default: every existing row keeps its verdict, and that is the "upgrade moves no verdict" witness. A new `gate-tests/unread-posture.test.sh`, on `inline-eval.test.sh`'s ground that the table's one sandbox config cannot vary a knob, holds four things under a sandbox `GUARD_KIT_KNOB_FILE`:

- under `refuse`, one tripped-but-unread call per `deny` row family blocks, naming the simple form, and appends a `refused` line. The families are: a git rule with a quoted `git` subcommand word, `rm_tracked` with a `command rm` lead, `shell_wrapper` with a quoted `-c`, and `script_interpreter` with an unmodelled option. The simple form of each is fed back, and the rule decides it on its merits;
- under `refuse`, an `advise` row's unread call advises and appends an `advised` line, and its verdict is the walk's;
- under `advise`, the deny rows' calls advise rather than block;
- under `off`, every one of those calls falls through and nothing is logged.

It also holds the two selector-bound rules under each selector value, and the refused knob value, which blocks. The variant lane gains a check under `refuse`: every limits-table pair stays within its row's class, since both limited rules are `advise` rows.

`native/src/hook/shell_guard.rs`'s test that a call with no parseable payload exits 0 splits in two: an empty payload stays silent, and an unparseable one advises. A consumer-rules test row feeds a `Write` payload and expects the tool advisory.

## The seam

Kit mechanism: the doctrine rule, the unread outcome, the three-valued selector and its validator, the table's posture values and grounds, the refusal's text, the log and its grammar, assertion E, and the loud malfunction advisories. Consumer config: the selected posture (`GUARD_KIT_UNREAD_POSTURE`), the log's path, and, through the two existing selectors, the posture of `inline_eval` and `exec_in_place_write`. This repo's `refuse` is a consumer binding in its gates dir, never a kit default. No adopter vocabulary enters a kit literal: the adopter's escaping forms motivate the rule and appear nowhere in it.

## Producers and consumers

- **The unread outcome.** Producer: each rule with a table row, at its marked decline sites. Consumer: `decide_over`, which reads the posture.
- **The posture field.** Producer: the crate's rule table. Consumers: the engine, and `check-guard-registration` assertion E against the SPEC table.
- **`GUARD_KIT_UNREAD_POSTURE`.** Producer: the consumer's knob file, here `scripts/guard-config.knobs` (delta 7). Consumers: the shell guard member through `Host::load`, `--emit knob-roster`, and the knob validator.
- **The unread log.** Producer: the engine under `advise` and `refuse`. Consumers: the close-stage triage step (delta 6), which reads every field: the class for the counts, the rule for the per-rule count, and the command for the false-refusal judgment. The revert signal (delta 7) and the adopter's KPI are read off those counts. Its declaration feeds the close-surface roster.
- **The malfunction advisories.** Producer: the member, at call steps 1 and 3. Consumer: the session, which reads what was not enforced.
- **Point 2, roster-holding readers.** The knob roster in §Layout and configuration, the `templates/guard-config.knobs` template, `native/src/knobs/guard_kit.rs`'s defaults table, and `host.rs`'s knob list each gain the two knobs. The close-surface roster gains the log. Probe: `git grep -n "GUARD_KIT_PRIOR_ART_LOG"` lists the sites a sibling log knob occupies.
- **Point 5, the tightening.** Under `refuse`, the corpus that blocks widens by every tripped-but-unread call to a `deny` rule. The red condition is that call. The condition that stays green is the same call in its simple form, decided on its merits, and every call under `off`. The default is `off`, so a consumer meets the tightening only by selecting it.
- **Point 6, a corpus obligation.** The variant lane's corpus is unchanged under the default. Under `refuse` the lane's limit rows are all `advise`-posture rules, so the lane's one-sided relation still holds.

## Existing sections updated

Roster probe: `git grep -n -e "fail-open" -e "unparseable payload" -e "no reader serves" -- guard-kit doctrine-kit native/src/guard native/src/hook/shell_guard.rs` over the two kits and the guard module.

- `doctrine-kit/DOCTRINE.md` §Engineering-craft rules — *A guard refuses what it cannot read* (delta 1).
- `guard-kit/SPEC.md` §The shell guard — call steps 1 and 3 (delta 4).
- `guard-kit/SPEC.md` §The fail-open postures — the first sentence (delta 4), and the new §The unread posture after it (delta 2).
- `guard-kit/SPEC.md` §The generic ruleset — the first shared direction gains "a decline its trigger reached is the unread outcome (§The unread posture)" (delta 2).
- `guard-kit/SPEC.md` §check-guard-registration — assertion E, the table file's fourth field, and the resolution list (delta 5).
- `guard-kit/SPEC.md` §Layout and configuration — the two knobs, the log count, and the new gate test in the layout block (deltas 6 and 8).
- `guard-kit/SPEC.md` §The close-stage triage step — the drain step and the close-surface line (deltas 2 and 6).
- `guard-kit/SPEC.md` §Testing — the two arms' log override (delta 6).
- `guard-kit/templates/close-triage.md` and `guard-kit/templates/guard-config.knobs` (delta 6).
- `native/src/guard/engine.rs`, `native/src/guard/rules/*.rs`, `native/src/guard/host.rs`, `native/src/knobs/guard_kit.rs`, `native/src/hook/shell_guard.rs` and the registration gate's module (deltas 3 to 5), and `native/src/emit/run_guard_tests.rs` and `native/src/emit/guard_verdict.rs`, which point the log at scratch (delta 6).
- `.gitignore` and `guard-kit/README.md` step 3's list of scratch logs to gitignore, each gaining the unread log (delta 6). Probe: `git grep -n "prompt-friction.log" -- .gitignore guard-kit/README.md`.
- `scripts/guard-config.knobs` (delta 7).
- `.workflow/release-declarations.md`, in the note grammar (installer/SPEC.md) (deltas 4 and 6):
  - Knob changes: `GUARD_KIT_UNREAD_POSTURE` — new, and `GUARD_KIT_UNREAD_LOG` — new. Problem: a rule meeting a shape it cannot read hands the call to a prompt. Probe: none decides it, since the default changes nothing and a consumer opts in.
  - Behavior changes, led by **shell-guard**: an unparseable payload, a tool no reader serves and a payload with no command string now advise. Problem: those calls were unguarded and nothing said so. Probe: `grep -n -B3 'shell-guard' .claude/settings.json` shows whether the matcher reaches a tool other than the shell tools.
- `docs/guard-kit/SPEC.md` and `docs/doctrine-kit/DOCTRINE.md` — the generated mirrors (all deltas).

## Retired spellings

- None — the change adds an outcome, a knob pair, a log and an assertion, and no name is renamed or removed. The silent exit at call steps 1 and 3 is a behaviour, declared under Behavior changes, and no spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal and the advisories are directives naming the passing form.
- [ ] **Merged with no information lost** — the posture table is stated once, in §The unread posture, and the crate's field is held to it by assertion E.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Upgrade moves no verdict** — the kit's decision tables and variant lane pass unchanged under the default.
- [ ] **Entry moved** — `guard-unreadable-refusal` moves to Done before the drain stage, with its outcome check named: this repo's unread log is read at the close after landing, against delta 7's revert signal.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
