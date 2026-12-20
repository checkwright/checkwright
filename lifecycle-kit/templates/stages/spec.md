The `spec` (amendment-authoring) stage of an iteration — the generative half of design, split out from `scope` on a roster that carries a dedicated authoring stage: **scope bounds the units; `spec` authors the amendments; the audit stage independently verifies them.** Author the design amendment(s) for the feature units this iteration promotes, pair each into the active queue, and recommend the next stage. Exit condition: *<exit-condition: your spec exit condition — every promoted feature carries a `[spec:]` ref resolving to an amendment on disk, and each amendment's causal-completeness check is green>*.

## Trigger (spec is trigger-gated)

Run `spec` only when this iteration promotes ≥1 **feature** unit — an amendment to author. A **debt-only** iteration skips `spec` entirely, and scope advances to the next stage (lifecycle-kit/SPEC.md §The spec.md template).

**First step — stamp evidence.** Run the lifecycle arm `--enter-stage spec` on the gate binary `GATE_SDK_NATIVE_BIN` names: it appends `<iteration> spec <session-id> <date> <head>` to `.workflow/WORKFLOW-STATE.txt` (required by `check-stage-evidence`), reading `<session-id>` from the `--emit-session-id` arm (the newest transcript — never hand-picked), using `date +%F`, and refusing (writing nothing) if `check-stage-entry` is red. On a refusal, **do not force the entry** — escalate to the lead (where one exists and this is not a standalone session) and stop; a refused entry is a gate verdict to resolve at its source, never to override. `spec` is **not** the iteration boundary, so it **appends** — only the first stage resets the evidence file. That stamp *is* the transition — the last stamp is the stage cursor, so nothing flips and no queue write is involved. Commit the stamp on its own — unless the pre-flight valve admitted this entry, which rewrites the valve ledger in the same motion, so the two commit together (lifecycle-kit/SPEC.md §bin/enter-stage.sh).

## Session ritual

*<ritual: your spec ritual: hold the provenance seam and config-via-env convention; author each promoted feature's amendment against the amendment lifecycle and causal-completeness contract your canon-kit owns; name the queue-entry grammar and `[spec:]` ref-resolution owners the promotion writes against.>*

**Verify causal completeness before declaring an amendment ready** — every point of the checklist your canon-kit owns, for each new state, event, interface and obligation. Survey each reader across the **whole component set**, never a hand-picked subset, and never silence a probe's stderr: a `2>/dev/null` on a path grep reads a bad path as "no reader". Where a roster token makes the amendment read as cross-component, keep the token: respelling it so it stops resolving is not a remedy (lifecycle-kit/SPEC.md §check-stage-entry, assertion C).

**Before committing an amendment, run each delta's own claims** (lifecycle-kit/SPEC.md §templates/stages/, the authoring-exit pass and the inferred marker).

- Run the command that tells whether the tree already does what the delta instructs; a delta the tree already satisfies is rewritten or deleted, never shipped.
- For each premise the delta's ruling or reach rests on — what a program does, what a file holds, a count, which readers a surface has — run the one command that settles it and correct the delta to what it returned. That includes every claim a survey block you rely on lists under `inferred`, and every inferred marker on the entry you pair: run it and delete it there, as on a passage.
- A premise no command settles before build takes the inferred marker on its passage. An illustration the delta does not rest on is exempt.

**Replacement text re-phrases; it never appends.** Rewrite the passage a delta refines, clearer and briefer, and add text only where no rewrite carries the change (canon-kit's amendment-merge rule).

**A delta whose act depends on a sibling unit's landing states both acts.** Where the right act changes with whether a named sibling entry lands in the same build batch, write the act for each case and name the sibling, never one case in the unconditional voice (lifecycle-kit/SPEC.md §templates/stages/).

**The roster you need may already have been bought.** Read the survey record first. Where a block's heading answers your question, run its witness: a clean corpus diff since the recorded rev plus an unchanged oracle verdict licenses citing the finding instead of re-buying it, and a moved one narrows the dispatch to the delta. File what you buy (lifecycle-kit/SPEC.md §The survey record).

**Label every delta with its work class.** In the amendment's §What changes, every delta carries a **work-class** tag — **mechanical** or **design-bearing** — written **inline, at the end of the delta's own lead sentence**, never collected into a roster at the section's head or foot (lifecycle-kit/SPEC.md §templates/stages/).

- **mechanical:** executing it demands only oracle-running — a fixed verification battery, a rename/merge sweep, a mechanical pin — with low generative judgment.
- **design-bearing:** executing it demands generative or verificational judgment — authoring a contract, a cross-spec audit, a non-obvious implementation.
- The label records what the delta *demands*, never a model name.

**Mark a delta that changes what a user meets, and settle it before you commit.** A delta is **user-facing** when it changes what an adopter or a reader of the consumer's published surfaces meets beyond the wording of its prose: a command's output, exit or default, a name they type or read, what an install or a hook does, or what a published page reaches or is labelled. A `{mechanical}` delta can be user-facing. Such a delta carries `{user-facing: <direction>}` beside its work-class tag, naming the recorded direction that settles the choice — on its queue entry, or one the operator gives now. Where none settles it, it is an envelope question: escalate it to the lead where one is live, else ask the operator, and write the answer into the mark before you commit the amendment.

**Writing the amendment *is* promoting the deferred entry.** Promote the feature entry with `--queue promote <slug> <section> --spec <ref>`, which lands its `[spec: <ref>]` ref, and commit it with the amendment file itself in **one commit**, satisfying canon-kit's bidirectional rule; never write a `[spec:]` ref before its amendment exists. This stage authors; it does not re-triage the unit set scope bounded.

**A Definition-of-Done item that moves the entry names a stage that can move it.** An entry's Done move or demotion lands before the drain stage (`LIFECYCLE_KIT_DRAIN_STAGE`), or at it only for a `[drain-exempt:]` entry — never at a stage after it (lifecycle-kit/SPEC.md §check-stage-entry, assertion B). Name that stage by its relation to the drain stage, never by a literal stage name. An entry whose oracle is a remote run moves when build's remote-oracle rule says (build.md, *Run the system*), never in its merge commit.

**Amendment text for a governed surface says whether it is landed, on the passage itself.** Replacement text is a proposal by default. Mark each pending passage **Not yet applied** at the passage, never only in the report.

Close by **recommending the next stage**: the trigger-gated audit stage when one of its triggers fired this session (an amendment changing ≥2 components' contracts is one — `check-stage-entry` will demand the audit stamp at the next stage's entry), otherwise the build stage. Say so when this session authored a cross-component amendment.

**Where your dispatch names a foreign adapter**, this stage's reading runs there and every write stays yours: follow lifecycle-kit/templates/host-protocol.md (lifecycle-kit/SPEC.md §The host protocol).

**Then read your successor's entry.** After your last commit, run `--enter-stage --simulate <stage>` for the stage you recommended. It writes nothing (lifecycle-kit/SPEC.md §bin/enter-stage.sh). An exit of 1 relays a refusal: fix one your own work caused and run the read again, and carry any other into your report verbatim.

**Last step — the resume journal.** This stage's exit artifact is the resume journal the `--enter-stage` arm named at the stamp (lifecycle-kit/SPEC.md §The state machine; delegation-kit/SPEC.md §Resume journal — agent writes, scratch reset sweeps). Append `DONE` as the file's last line with `--emit journal DONE` before you report, and again before the report of any later turn that appends to the file, as a resumed session answering a routed question does.
