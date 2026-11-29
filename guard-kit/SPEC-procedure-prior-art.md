# SPEC amendment: procedure-prior-art

Pairs `procedure-prior-art-advisory`. canon-kit's procedure declaration says on the page which command runs a procedure (canon-kit/SPEC.md §check-procedure-declaration). The slip it answers happens in the session, though: a session searches a past run's evidence for the commands it ran, and nothing on the page reaches it there. This amendment adds an advisory to the shell guard. A bash call that reads a consumer-named past-evidence root for a consumer-mapped verb gets a note naming the section that owns that verb's procedure, quoting the section's declared command where it has one. The advisory never refuses, and with its knobs empty it is off.

**What the tree does today**, each bullet with the probe that settled it:

- No guard surface names prior art or past evidence: `git grep -n -e 'PRIOR_ART' -e 'prior-art' -e 'prior art' -- ':!TASK-QUEUE.md' ':!*/SPEC-*.md'` finds only the survey record's ranking line.
- The shell guard already carries one per-call message on whatever verdict decides, the consumer stage's fault. It is appended to a block's stderr, joined to an advise's context on a new line, set as the context field of an allow or rewrite envelope, and stands as its own advise when nothing decides (guard-kit/SPEC.md §Consumer rules; `native/src/hook/shell_guard.rs`, the `fault` carriage at every verdict arm).
- The rule table ends the walk at the first rule that decides, and the auto-allow band's rule `ro_pipeline` grants a literal grep pipeline (guard-kit/SPEC.md §The generic ruleset). A rule-table row placed before the band would pre-empt that grant with an advise, and one placed after it would never see a granted search.
- A keyed guard knob holding a consumer's vocabulary is precedented: `GUARD_KIT_BREADTH_DECLARED[<rule>] = <reason>`, defaulting empty and off (guard-kit/SPEC.md §Layout and configuration; `native/src/knobs/guard_kit.rs`). A private value lives in the gitignored `guard-config.local.knobs` overlay (same section).
- The guard module calls no gate module today, and the hook members already do: `grep -rln 'crate::gates::' native/src/guard native/src/hook` names three files under `native/src/hook/` and none under `native/src/guard/`.

## What changes

### (1) The advisory {design-bearing} {user-facing: the adopter's terms relayed by the lead — a `PreToolUse` Bash advisory that answers a search of past evidence for a mapped verb with the section owning that verb's procedure, and never refuses}

**Not yet applied**: a new guard-kit/SPEC.md section, §The prior-art advisory, after §Consumer rules:

> A session asked to run a procedure sometimes searches a past run's evidence for the commands that run used, and copies them, where a section of the project's documentation owns the procedure. The advisory meets the search with that section. It is a note and never a decision: it changes no verdict, and a call it notes runs exactly as it would without it.
>
> **When it fires.** A bash command fires the advisory when both of these hold over its word read (§The reader and its views), across every segment:
>
> - **A root word.** Some word's value resolves under a member of `GUARD_KIT_PRIOR_ART_ROOTS`. A value opening `~/` is read against `HOME`, a relative value against the payload's working directory, and both the value and the member are compared lexically with `..` folded, a member matching itself and the paths below it at a component boundary. A glob character in the value is compared as written, so a glob below a root still resolves under it.
> - **A verb word.** Some other word's value contains a key of `GUARD_KIT_PRIOR_ART_MAP`, compared ASCII case-insensitively.
>
> No program roster gates it: the roots are the signal, since the consumer names them as past evidence, and a read of one holding a mapped verb is the slip whichever program reads it, a `grep` alone or a `cat` piped into one. A PowerShell command does not fire it, on the steers' ground under §The generic ruleset: no measurement has ranked a PowerShell spelling of the slip.
>
> **What it says.** One note per mapped key the command holds, in key byte order, with keys whose values name the same section joined into one note. A map value is `<file>§<heading>`: a path relative to the toplevel, then the heading text. The advisory reads the file and finds the section through canon-kit's procedure-declaration reader (canon-kit/SPEC.md §check-procedure-declaration), so the note quotes the declaration the gate judges:
>
> - a command procedure: *`<file>` §`<heading>` runs this procedure with `<command>`; run that rather than a past run's commands*;
> - a steps procedure: *the procedure is the steps of `<file>` §`<heading>`*;
> - a section with no declaration: *`<file>` §`<heading>` owns this procedure*;
> - a file that cannot be read, or no section with that heading: a note naming the map entry and what failed, so a stale entry is seen at its first use rather than silently dropped.
>
> **Where it rides.** The note is computed after the consumer stage, the control-byte check and the knob read, before the rule walk, and is carried on whichever verdict the walk returns, as the consumer stage's fault is (§Consumer rules): appended to a block's stderr, joined to an advise's context, set as an allow or rewrite envelope's context, and standing as its own advise when no rule decides. A fault and a note both present ride together, the note first. A consumer decision ends the call before the note is computed, as it ends the generic ruleset, so a consumer rule that decides owns the call whole. A control-byte block and a refused knob read end it too, and carry no note: the one precedes the note and the other leaves no knobs to compute it from. A call the note alone turned into an advise still logs its fall-through line.
>
> - **Why a carried note and not a rule.** A rule decides and ends the walk. As an advise row it would pre-empt every grant after it, rule `ro_pipeline`'s grep grant among them, and the search would cost a permission decision it never cost before. A carried note leaves every verdict as the rules return it.
> - **Why the declaration is read, not restated.** The map names a section, never a command. The command lives once, on the page the gate judges, so a note cannot quote a command the page no longer declares.
>
> **The hit log.** Each key that fires appends one line to `GUARD_KIT_PRIOR_ART_LOG`: the UTC timestamp, a tab, the **root**, a tab, the **verb**, a tab, and the **section**. The root is the first `GUARD_KIT_PRIOR_ART_ROOTS` member, in knob order, that a root word resolved under, written as the knob holds it. The verb is the key of `GUARD_KIT_PRIOR_ART_MAP`, as the knob holds it. The section is that key's map value, `<file>§<heading>`. **No word of the command reaches the log.** The line is built from those three configuration values and the clock, and carries no word, operand, path below a root or host from the call, since a command carries a consumer's private paths and hosts. It is best-effort and never affects the call. A consumer counts the advisory's hits from it, per verb and per section.
>
> **Honest limits.** The advisory sees only the call's words. A search spelled through an expansion is blocked by rule `expansion` first, and its note rides that block. A root reached through a symlink, a `--flag=<path>` operand, or a path the program reads from a file list is not seen. A verb key is a substring, so a short key notes words that merely contain it. A session that copies past commands from its own context, with no shell read, is the gate's page to answer and no call's.

### (2) The knobs {design-bearing} {user-facing: the adopter's terms relayed by the lead — the verb map and the searched roots are consumer-bound, `GUARD_KIT_PRIOR_ART_MAP` and `GUARD_KIT_PRIOR_ART_ROOTS`; the hit log records only the root, the verb and the section, never the command line}

**Not yet applied**: guard-kit/SPEC.md §Layout and configuration's vocabulary paragraph names five knobs, adding `GUARD_KIT_PRIOR_ART_ROOTS` and `GUARD_KIT_PRIOR_ART_MAP`, and the knob roster gains, after `GUARD_KIT_BREADTH_DECLARED`:

> - `GUARD_KIT_PRIOR_ART_ROOTS` — array of paths naming the consumer's past evidence, its old run directories and session transcripts, which §The prior-art advisory reads; default empty, which turns the advisory off. A member is absolute, `~/`-led, or relative to the toplevel. Its members are typically private paths, so they live in the `.local` overlay.
> - `GUARD_KIT_PRIOR_ART_MAP` — keyed knob mapping a verb to the section owning its procedure, one `GUARD_KIT_PRIOR_ART_MAP[<verb>] = <file>§<heading>` line each; default empty, which turns the advisory off. **Keyed on `GUARD_KIT_BREADTH_DECLARED`'s ground**: a verb is held verbatim and unique by construction. The table validator refuses a value with no `§`, or with an empty file or heading, as a malformed knob (§The shell guard).
> - `GUARD_KIT_PRIOR_ART_LOG` — derived default `${GATE_SDK_WORKFLOW_DIR:-.workflow}/prior-art-hits.log`, the advisory's hit log.

The closing sentence on the logs reads *All three logs are per-iteration scratch*. `native/src/knobs/guard_kit.rs` gains the three rows: an indexed row and a keyed row defaulting empty, and a derived scalar. `templates/guard-config.knobs` gains a commented example of each of the first two. §The shell guard's knob slice gains the advisory as a reader.

- **Why the roots and the map have no default.** Which directories hold a project's past evidence, and which verbs name its procedures, are the consumer's facts (gate-sdk/SPEC.md §The provenance seam). A default root would also publish a path.
- **Why a hit log.** The adopter reviews the advisory by its hit count, and an additionalContext note leaves no record a count can read.
- **Why the log carries no command.** A count needs the verb and the section, and the call's words add only what a consumer must keep private. A log that carried them would make the scratch file a place to scrub. The existing fall-through log (`GUARD_KIT_LOG`, §The shell guard) still carries the command of a call the note turned into an advise, as it does for any fall-through; this contract covers the hit log alone.

§guard-verdict's child takes a `GUARD_KIT_PRIOR_ART_LOG` of the arm's own beside its `GUARD_KIT_LOG`, under `GATE_SDK_TMP_DIR` and removed once the child exits, so a verdict probe never counts a synthetic hit. This repo's `.gitignore` gains `.workflow/prior-art-hits.log` beside the friction log.

### (3) The shared reader's call {design-bearing}

**Not yet applied**: the advisory lives in `native/src/guard/prior_art.rs` and calls canon-kit's section reader, `native/src/gates/procedure_declaration.rs`'s one function, with the mapped file's text, and takes the first section whose heading text equals the map's heading (canon-kit/SPEC.md §check-procedure-declaration, *One reader*). `native/src/hook/shell_guard.rs` computes the note once per call and threads it beside the fault to every verdict arm.

- **Why the guard calls a gate module.** The grammar has one home, and a second reader here could quote a command the gate never judged (canon-kit/SPEC.md §check-procedure-declaration).

### (4) This repo's binding {design-bearing}

**Not yet applied**: `scripts/guard-config.knobs` sets `GUARD_KIT_PRIOR_ART_MAP[release] = RELEASING.md§The procedure`. The roots are bound in the gitignored `scripts/guard-config.local.knobs`, since this repo's past evidence lives at local paths.

- **Why `release`.** It is this repo's procedure a session most plausibly re-derives from a past close's evidence, and RELEASING.md §The procedure owns it. The section carries no declaration while canon-kit's globs bind READMEs alone here, so its note names the section, which still points the session at the page.

### (5) Tests and registration {mechanical}

**Not yet applied**:

- `guard-kit/gate-tests/guard-config-knobs.test.sh` gains the advisory's cases under a sandbox knob file, since a decision-table row runs under empty knobs: a grep under a root for a mapped verb notes on a granted call and on a fall-through; a verb with no root word, and a root word with no verb, do not; a `~/`-led and a relative root resolve; a command, a steps and an undeclared section each give their note; a missing heading gives the stale-entry note; a block carries the note on stderr; a PowerShell payload does not fire; a fired call appends one hit line per key, holding the root, the verb and the section, and a call carrying a sentinel operand, a path below the root and a host-shaped word writes lines in which none of the three appears; and a map value with no `§` blocks with the knob refusal.
- The crate's unit tests hold the lexical resolution, the case-insensitive key match, key ordering and the join of keys naming one section, and the hit line's builder, which takes the timestamp, the root, the verb and the section and no command, so that no word of a call can reach it by construction.
- `guard-tests/cases.tsv` gains one fall-through row for a grep over a `~/`-led path, which the empty default leaves un-noted.
- guard-kit/SPEC.md §Layout and configuration's tree comment for `guard-config-knobs.test.sh` names the advisory's cases.

## Producers and consumers

- **The note.**
  - Producer: the shell guard, once per bash call that fires the advisory.
  - Deployed: this repo under delta 4's binding; the in-house adopter whose ask this is, under its own roots and map *(inferred: its configuration is out of tree and was relayed by the lead)*.
  - Consumer: the session, which reads it as additionalContext on a grant or fall-through, or on a block's stderr.
- **`GUARD_KIT_PRIOR_ART_ROOTS` and `GUARD_KIT_PRIOR_ART_MAP`.** Producer: consumer config, the roots in the `.local` overlay. Consumers: the advisory's firing test and its note; the table validator; `--emit knob-roster`.
- **The map's targets.** Producer: canon-kit's declarations on the mapped pages. Consumer: the advisory, through the shared reader.
- **The hit log.** Producer: the advisory, one line per fired key of root, verb and section; under §guard-verdict, a scratch log of the arm's own. Consumers: the adopter's hit count by verb and section; a consumer's own review. No kit tool reads it.
- **Point 2, roster-holding readers.** The knobs land in guard-kit/SPEC.md §Layout and configuration, `native/src/knobs/guard_kit.rs`, `templates/guard-config.knobs`, the knob roster that table derives, and the docs mirror; the shell guard's knob slice in §The shell guard. Roster probe: `git grep -l -e GUARD_KIT_BREADTH_DECLARED -- ':!docs/posts'`, which also names `templates/close-triage.md`, `native/src/emit/compare_settings_allow.rs` and its test, readers of that one knob that no advisory knob joins. No hook-knob page moves: `docs/hooks/` holds no shell-guard page.
- **Point 5, narrowing.** None. No verdict changes, and a call the note turns from a fall-through into an advise is still logged as a fall-through.
- **Point 6, every member.** None. The advisory obliges no corpus; a map entry is checked at its first use.

## Existing sections updated

Roster probe: `git grep -l -e GUARD_KIT_BREADTH_DECLARED -- ':!docs/posts'` and `git grep -n -e 'fault' -- guard-kit/SPEC.md` over the tracked tree.

- guard-kit/SPEC.md §The prior-art advisory, new (delta 1).
- guard-kit/SPEC.md §The shell guard, the call's order and the knob slice (deltas 1 and 2).
- guard-kit/SPEC.md §guard-verdict, the child's log knobs, and the arm's child environment in its crate module (delta 2).
- `.gitignore`, the hit log (delta 2).
- guard-kit/SPEC.md §Layout and configuration, the vocabulary paragraph, the knob roster, the logs sentence and the test tree's comment (deltas 2 and 5).
- `native/src/knobs/guard_kit.rs`, the three rows (delta 2).
- `guard-kit/templates/guard-config.knobs`, the commented examples (delta 2).
- `native/src/guard/prior_art.rs`, new, and `native/src/hook/shell_guard.rs`, the note's carriage (deltas 1 and 3).
- `scripts/guard-config.knobs`, the map entry (delta 4).
- `guard-kit/gate-tests/guard-config-knobs.test.sh` and `guard-kit/guard-tests/cases.tsv` (delta 5).
- `docs/guard-kit/SPEC.md`, the generated projection (all deltas).

## Retired spellings

- None — the change adds an advisory and three knobs, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the knob template's comments carry each knob's shape, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — under delta 4's binding, `bash gate-sdk/bin/run-gates.sh --guard-verdict` over a grep for `release` under a bound root prints the note naming RELEASING.md §The procedure and leaves the tree's hit log untouched; a grep under no root prints none.
- [ ] **Entry moved** — `procedure-prior-art-advisory` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
