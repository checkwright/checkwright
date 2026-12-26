The `build` (implementation) stage of an iteration. Implement the queued work in queue order. Exit condition: task queue empty for this iteration.

Build is **mandatory every iteration** and processes **both feature and debt units**: it merges a promoted feature's amendment into the canonical spec and makes a debt unit's direct edits (a debt unit skips the authoring stage entirely), and it **owns the task-completion Done move** for either kind: `--queue done`, or `--queue demote` for an entry that outlives its amendment. The authoring stage authors amendments only — it makes no direct spec/code edit and moves nothing to Done.

**Step 0 — audit-readiness recheck (before the stamp).** **Iff** an `align` stamp for the current iteration exists in `.workflow/WORKFLOW-STATE.txt`, run *<consistency-gate: your aggregate consistency gate>* and refuse to stamp if it is red — fix the drift first (or return to `align`). Absent an align stamp, build's prior stage is scope, whose exit the entry already re-fires — **except** when `check-stage-entry` assertion C fires: a cross-component amendment signal with no align stamp blocks the entry until the iteration carries either an align stamp or an explicit `<iter> align-waived <session> <date> <head>` waiver line, declared by the dispatcher **only on the user's explicit ruling** with `--enter-stage --dispatch <stage> --waive <the ruling>` and recorded by the entry that consumes it — never self-issued by this entering session.

**First step — stamp evidence.** Run the lifecycle arm `--enter-stage build` on the gate binary `GATE_SDK_NATIVE_BIN` names: it appends `<iteration> build <session-id> <date> <head>` to `.workflow/WORKFLOW-STATE.txt` (required by `check-stage-evidence`), reading `<session-id>` from the `--emit-session-id` arm (the newest transcript — never hand-picked), using `date +%F`, and refusing (writing nothing) if `check-stage-entry` is red. On a refusal, **do not force the entry** — escalate to the lead (where one exists and this is not a standalone session) and stop; a refused entry is a gate verdict to resolve at its source, never to override. That stamp *is* the transition — the last stamp is the stage cursor, so nothing flips and no queue write is involved. Commit the stamp on its own — unless the pre-flight valve admitted this entry, which rewrites the valve ledger in the same motion, so the two commit together (lifecycle-kit/SPEC.md §bin/enter-stage.sh).

Build runs one fresh session per task. Prefer a session reset at a task boundary; reach for mid-task summarization only as a fallback before a commit, never as the routine per-task reset.

**Every session still stamps** — re-run `--enter-stage build` each session; it appends a fresh `<iter> build <session-id> <date> <head>` line with this session's id. The entry is the only source of this session's journal path. A sibling's `build` stamp leaves the cursor where it is; a re-run within a session that already stamped is an idempotent no-op. Prefer committing the new stamp standalone when the task will land as several commits.

## Session ritual

*<ritual: your build ritual: pick the first unblocked task; read the spec for every component the task touches and merge its amendments into the canonical spec on completion; implement exactly what the spec describes — no features beyond it; write tests as you go; present a plan for approval before code where your process requires it; name your amendment-merge procedure owner and the queue-entry grammar the task-completion move writes against.>*

Build-time question triage — who rules, and where the ruling lives:

- A question *within the amendment's envelope* (calibration, mechanics) is ruled in-session and written into the spec text being merged.
- A *change to the envelope* (narrowing or widening asserted behavior, or user-facing semantics no delta's `{user-facing:}` mark settles) stops and surfaces to the user — never pick a "conservative alternative" silently.
- A *cross-component causal gap* is not a TODO: stop, resolve it this session, update the spec.

**A defect or redundancy you find mid-build owes its catcher** — read the rule body before the fix lands (doctrine-kit/DOCTRINE.md, Enforcement-first).

**Instruction-surface edits carry the instruction only.** Grounds → the mechanism's owning section, same commit; history → the commit message (doctrine-kit/DOCTRINE.md, Content-tiering / SSOT).

**Don't re-buy the roster the stage before you already bought.** Where a task sends you across a corpus — every call site of a helper, every spec citing a name — read the survey record first. Cite a block whose heading answers your question, whose corpus is unmoved since its recorded rev and whose oracle still returns the same verdict; where its witness fails, survey only what moved. File the surveys you buy (lifecycle-kit/SPEC.md §The survey record).

**An amendment's roster is a floor, never the reach.** Before the merge counts as complete:

- Re-derive every roster it carries (update targets, callers, readers) against the tree. Grep each name the change moves or retires over the tracked tree without silencing stderr. Ask what consumes the changed behaviour without spelling any of those names. Then run the battery and the touched kit's fixture suite.
- Land every site the roster missed in the same unit as in-envelope work, and name the missed sites in the commit message. A surface lacking what the delta needs, a missing passage included, is a missed site.
- Decline a rostered target only when the surface already says what its citing delta needs from it, naming in the commit message the target, that need and the passage that already meets it. Never write an edit a met need does not call for, nor drop a target silently.

**Declare what a vendoring consumer will meet, in the unit that lands it.** A unit that lands or tightens a gate, renames, removes or adds a knob, changes the gate-authoring contract (the gate library, the descriptor grammar, the skeleton or the runner's member contract), or removes a kit tool or changes what a kit script, template or default does appends one bullet to the matching section of `<workflow-dir>/release-declarations.md` (gate-sdk/SPEC.md §upgrade-smoke), in the same commit, written as the release note's bullet: the lead token that section takes, then what moved and what the consumer must do. Only what ships inside a kit is declared.

**Run the system; don't reason about it** — when a running system is reachable, reproduce first, read second.

- A static trace in a task body is a dated hypothesis to re-verify, not a premise.
- An amendment passage or active queue entry marked `**Inferred, cannot run before build:**` is run as soon as its subject exists, before the delta resting on it lands, and the merge carries what it returned.
- A change whose real output is a deployed or generated artifact names that artifact surface and exercises the artifact deployment-faithfully before the stage exits (doctrine-kit/DOCTRINE.md, Oracle-first).
- An entry carrying `[observed-by:]`, or whose oracle is a remote run, is complete only when its run is read (lifecycle-kit/SPEC.md §The state machine). Its amendment merge-deletes in the landing commit. Then run close's push precondition, push under the entry's `**Push need**` line, and either wait in-turn for the run, by a watch that ends with it or by `until <done> || [[ SECONDS -ge <n> ]]; do sleep N; done` (delegation-kit/templates/agent-execution.md, *Every wait loop carries its own time limit*), and read it before the Done move, or, where the stage would otherwise only wait, hand the read to the drain stage by tagging each entry the run completes `[drain-exempt: awaits the read of the <short-sha> push's runs]` in a commit before the push.
- A push no `**Push need**` line names, on the entry or in the set record under the iteration header, changes the set's push need: escalate it before spending it.

**Where your dispatch names a foreign adapter**, this stage's file changes are made there in `sweep` mode and every lifecycle write stays yours: follow lifecycle-kit/templates/host-protocol.md (lifecycle-kit/SPEC.md §The host protocol).

**Where your dispatch runs you beside a sibling build batch**, your work lives in a linked worktree of your own and lands from the main checkout in the order the lead sets.

- **Enter and stamp in the main checkout,** as every session does. File gaps and surveys there too (lifecycle-kit/SPEC.md §The committed gap inbox); your journal, being gitignored, reaches the main checkout from either (gate-sdk/SPEC.md §The workflow directory).
- **Add the worktree yourself,** detached at the main checkout's `HEAD` and locked with a reason naming your batch: `git worktree add --detach <path> HEAD`, then `git worktree lock --reason "<batch>" <path>`. Put it at a gitignored path your scratch sweep never reaches, as your binding names.
- **Your working directory stays the main checkout.** Reach the worktree by its path: the file tools by absolute path, the shell by a command that changes directory for that one call, as your binding spells it.
- **Edit, build and verify in the worktree.** Build a gate binary there first, in its own build directory. Run the battery and the suites the work reaches there, in the foreground where they fit. A battery member that refuses in a linked worktree by its own contract is not yet run, never red; it runs at the landing.
- **Commit nothing in the worktree.** When the work is green there, report it ready to land, with the files it touches, and end the turn.
- **Land when the lead resumes you.** In the main checkout, first commit any gap or survey bullet of your own still pending. Then run `git status --porcelain --untracked-files=no`. If it prints anything, stop: apply nothing, and report the paths to the lead. Otherwise bring the worktree's diff against its base three-way onto `HEAD`: run `git add -A` and `git stash create` in the worktree, then `git cherry-pick -n -m 1 <printed id>` in the main checkout. That takes untracked files too, and it passes where a guard holds `git apply` back beside a sibling's run. Leave derived files out. Resolve any conflict by the intent of your own deltas. Then make the shared writes: the Done moves, the release declarations, and every derived file, its projections and ceilings, regenerated from the merged tree (context-kit/SPEC.md §The surface ratchet, *Merging*). Rebuild the gate binary, run the battery and the suites again, and commit with the only-paths form. Then unlock the worktree, remove it with `--force`, run the drain-entry read below, and finish your journal.

**Then read your successor's entry.** When your batch's Done moves emptied the active sections, run `--enter-stage --simulate <stage>` for the drain stage after your last commit; a batch that leaves work active skips the read, since the next batch re-enters this stage. It writes nothing (lifecycle-kit/SPEC.md §bin/enter-stage.sh). An exit of 1 relays a refusal: fix one your own work caused and run the read again, and carry any other into your report verbatim.

**Last step — the resume journal.** This stage's exit artifact is the resume journal the `--enter-stage` arm named at the stamp (lifecycle-kit/SPEC.md §The state machine; delegation-kit/SPEC.md §Resume journal — agent writes, scratch reset sweeps). Append `DONE` as the file's last line with `--emit journal DONE` before you report, and again before the report of any later turn that appends to the file, as a resumed session answering a routed question does.
