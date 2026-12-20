The `align` (spec-alignment) stage of an iteration. Cross-spec audit, then *<consistency-gate: your aggregate consistency gate — e.g. the full gate battery>* as one gate. Exit condition: no unresolved conflicts or terminology drift.

**First step — stamp evidence.** Run the lifecycle arm `--enter-stage align` on the gate binary `GATE_SDK_NATIVE_BIN` names: it appends `<iteration> align <session-id> <date> <head>` to `.workflow/WORKFLOW-STATE.txt` (required by `check-stage-evidence`), reading `<session-id>` from the `--emit-session-id` arm (the newest transcript — never hand-picked), using `date +%F`, and refusing (writing nothing) if `check-stage-entry` is red. On a refusal, **do not force the entry** — escalate to the lead (where one exists and this is not a standalone session) and stop; a refused entry is a gate verdict to resolve at its source, never to override. That stamp *is* the transition — the last stamp is the stage cursor, so nothing flips and no queue write is involved. Commit the stamp on its own — unless the pre-flight valve admitted this entry, which rewrites the valve ledger in the same motion, so the two commit together (lifecycle-kit/SPEC.md §bin/enter-stage.sh).

## Trigger (align is trigger-gated)

Run `align` only when one fires: (1) phase start, before the first implementation task; (2) a multi-component spec ambiguity surfaces during build; (3) this iteration's **authoring stage** (scope by default, or the dedicated authoring stage where the roster splits one out) authored an amendment changing ≥2 components' contracts. None firing → the prior stage advances directly to `build` (align skipped; the advance still needs user approval per the stage-line rule). The arriving stage stamps its own entry as its first step (above).

Trigger 3 is mechanized at build entry: `check-stage-entry` assertion C blocks the build entry when the on-disk amendments carry a cross-component signal and no `<iter> align` stamp exists. To skip the audit anyway, the user must explicitly rule it unwarranted. The dispatcher then declares the waiver with `--enter-stage --dispatch <stage> --waive <the ruling>`, and the build session's own entry records it. The entering build session never issues it (lifecycle-kit/SPEC.md §check-stage-entry).

## Session ritual

*<audit-fanout: your audit fan-out: sweep the spec corpus for missing fields, naming inconsistencies, undocumented contracts, contradictions; name the entry grammar any backfill task filed from a finding is written against.>* Resolve every finding in the affected spec or amendment — never ad-hoc, never deferred. When both could hold it, **the surviving surface wins**: land it in the canonical spec the amendment merges into, and let the amendment cite it. Commit all spec changes in a single `chore:` commit.

**A sweep is a survey — check the record before you buy one, and file the one you buy.** Before dispatching the audit fan-out, read the survey record and run the witness on any block whose heading already answers your question; afterwards, file the finding a later stage will want (lifecycle-kit/SPEC.md §The survey record).

**Where your dispatch names a foreign adapter**, this stage's reading runs there and every write stays yours: follow lifecycle-kit/templates/host-protocol.md (lifecycle-kit/SPEC.md §The host protocol).

**Audit the amendment against itself before auditing it against the tree.** Check an author-stated count ("three things and no fourth") against what the deltas actually mandate, not against the sentence it heads. Every `## Existing sections updated` entry must name the delta that owns it (canon-kit/templates/amendment.md).

**Read every delta for what a user meets.** A delta changing it carries the authoring stage's `{user-facing: …}` mark naming the direction that settles it (lifecycle-kit/templates/stages/spec.md). An unmarked one, or one whose direction does not settle the choice it makes, is an envelope question for the lead or the operator, never one to reword away.

**A claim about an existing program is checked against that program** — a modelled grammar, a check a gate applies, a refusal an arm makes: one invocation, or the implementing line where none is cheap. If the named program lacks the behaviour, find the one that holds it. Run every `**Inferred, not run:**` marker's command, in an amendment or an active queue entry, correct the passage to what it returned and delete the marker, or rewrite it to the cannot-run form.

**The `## Existing sections updated` roster is checked from the tree, and the half that stays yours is the larger one.** A *surface with no entry* is found only in the tree.

- The **literal-substitution** half is mechanized: an amendment declares what it retires in its `## Retired spellings` block and the battery re-runs each declaration against the tracked tree, reconciling every survivor against the roster — so do not hand-grep a replaced literal, run the gate.
- Read for the residue no scanner reaches: a stale prose sentence, a semantic over-claim, a cross-reference dangled by a deletion rather than a substitution, and the **renumber** case, where the retired and the replacing spellings are byte-identical (canon-kit/SPEC.md §check-amendment-retired-spelling). The renumber case is routed rather than gated: a cross-corpus citation names its referent instead of its number.

**Every amendment's "wires cleanly against the current tree" is a hypothesis, and the align audit is its first test.**

- Verify every cross-component literal *at the read site*: grep the consumer's actual match arms, don't trust the amendment's prose.
- A **negative** claim — "no such harness/helper/gate exists yet", or an amendment's list of what it keeps or leaves untouched, which bounds nothing — is the weakest evidence. Before asserting absence, search the *concept* two ways — the symbol under its plausible spellings **and** the directory that would own it — or write the claim bounded ("no match for X") rather than absolute.
- When scope authored a new gate, the audit is that gate's first real run: the drift it surfaces is a backfill worklist to land before build, not a reason the gate is wrong.

**Then read your successor's entry.** After your last commit, run `--enter-stage --simulate <stage>` for the build stage. It writes nothing (lifecycle-kit/SPEC.md §bin/enter-stage.sh). An exit of 1 relays a refusal: fix one your own work caused and run the read again, and carry any other into your report verbatim.

**Last step — the resume journal.** This stage's exit artifact is the resume journal the `--enter-stage` arm named at the stamp (lifecycle-kit/SPEC.md §The state machine; delegation-kit/SPEC.md §Resume journal — agent writes, scratch reset sweeps). Append `DONE` as the file's last line with `--emit journal DONE` before you report, and again before the report of any later turn that appends to the file, as a resumed session answering a routed question does.
