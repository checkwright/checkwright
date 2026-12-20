The `validate` stage of an iteration. Run the full test/verification suites. Exit condition: *<exit-condition: your validate exit condition — prefer "zero NEW failures against a committed baseline" over bare "all pass", which is unsatisfiable while any suite is tracked-red on a deferred blocker; each held-constant red line carries the live task slug that blocks it>*.

**First step — stamp evidence.** Run the lifecycle arm `--enter-stage validate` on the gate binary `GATE_SDK_NATIVE_BIN` names: it appends `<iteration> validate <session-id> <date> <head>` to `.workflow/WORKFLOW-STATE.txt` (required by `check-stage-evidence`), reading `<session-id>` from the `--emit-session-id` arm (the newest transcript — never hand-picked), using `date +%F`. That stamp *is* the transition — the last stamp is the stage cursor, so nothing flips and no queue write is involved. Commit the stamp on its own — unless the pre-flight valve admitted this entry, which rewrites the valve ledger in the same motion, so the two commit together (lifecycle-kit/SPEC.md §bin/enter-stage.sh). The tool refuses (writing nothing) if `check-stage-entry` is red — which for `validate` additionally requires the active queue drained before this entry (build is not done until the queue is empty). On a refusal, **do not force the entry** — escalate to the lead (where one exists and this is not a standalone session) and stop; a refused entry is a gate verdict to resolve at its source, never to override.

## Session ritual

*<suites: execute your suites. Compilation is not done — a green build is not a green test run; gate on the positive success token of your runner, not the absence of a failure token. Capture runs to files so the evidence outlives the session. Name the baseline-grammar owner any red-triage baseline edit writes against.>*

**Triage a red against the queue before excavating it.** On any failure, first grep the queue's deferred section, and its lessons section where it keeps one. A filed entry that matches a red is a possible cause, not a cause.

- A red on an item your baseline held passing when the iteration opened is a suspected regression. Reproduce it at the iteration-start commit before you hold it.
- If it reproduces, hold it against the filed task and record the reproducing commit where your baseline grammar keeps it.
- If it does not reproduce, this iteration caused it: fix it.
- Only a red on an item already held red at the iteration start is noted and passed over on the match alone.

When filing a finding, place it by kind:

- nameable deliverable + done-state ⇒ queue task (the deferred section, design-pending, after the owner lookup of lifecycle-kit/SPEC.md §The committed gap inbox, each claim you did not run carrying its inferred marker);
- an observation about how the work should be done ⇒ the lessons section where the queue keeps one, else the gap inbox (`--emit file-gap`), dispositioned at close either way.

**Excavation that spans a corpus is a survey, not a triage.** When a red sends you across a whole corpus rather than into one failure, check the survey record before dispatching that sweep and file its finding afterwards (lifecycle-kit/SPEC.md §The survey record). Keep it distinct from the evidence manifest below: that one records what your suites did, this one what a sweep found.

**Record the evidence.** Append one line per suite to your per-iteration evidence manifest, in its contract's fields, and commit it at validate completion, in a later commit than the entry stamp. If your kit provides a codified validate spine — a `run-validate` tool that runs each suite, diffs the held-constant baseline, and appends the evidence line — invoke it here rather than hand-running the suites and hand-writing the manifest.

**Read a handed-forward run before your successor's entry.** For each active entry whose `[drain-exempt:]` reason names a push's runs, read those runs as the consumer's binding names the push read, while or after your suites run, and land the entry's Done move once they are green. A red run is a validate red: triage it as one.

Do not declare validate complete until the baseline diff is clean: no item that passed at the iteration start is held red without a recorded reproduction outside the iteration, every held-constant red still carries a live blocking slug, and any recovered item has been promoted to pass.

**Commit a repair the moment you decide it, before you start or resume the suite roster.** Check `git status` against the session's own edits before excavating any suite failure that mentions a dirty tree.

**Arm the pre-flight valve when you end on a deliberately accepted red.** A red you understand and that reproduces at the iteration-start commit, and that the closing stage rather than this one must file against, is a hand-off: neither stop for an operator round-trip nor edit the queue. Append one `<iteration> <stage> armed <reason>` line to the configured valve ledger and commit it with your evidence, writing in the reason what close needs: which suite, what the red is, why it is accepted rather than fixed, and the commit it reproduces at. Reaching for it twice in one iteration is the failure; the contract and its narrowings are lifecycle-kit/SPEC.md §bin/enter-stage.sh. With no ledger configured there is no valve, and an accepted red stops here.

**Where your dispatch names a foreign adapter**, this stage's reading runs there and every write stays yours: follow lifecycle-kit/templates/host-protocol.md (lifecycle-kit/SPEC.md §The host protocol).

**Then read your successor's entry.** After your last commit, run `--enter-stage --simulate <stage>` for the close stage. It writes nothing (lifecycle-kit/SPEC.md §bin/enter-stage.sh). An exit of 1 relays a refusal: fix one your own work caused and run the read again, and carry any other into your report verbatim.

**Last step — the resume journal.** This stage's exit artifact is the resume journal the `--enter-stage` arm named at the stamp (lifecycle-kit/SPEC.md §The state machine; delegation-kit/SPEC.md §Resume journal — agent writes, scratch reset sweeps). Append `DONE` as the file's last line with `--emit journal DONE` before you report, and again before the report of any later turn that appends to the file, as a resumed session answering a routed question does.
