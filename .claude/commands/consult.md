Execute the template at lifecycle-kit/templates/consult.md, applying the bindings below.

## Bindings

**entry-reading** — four surfaces, in this order: `TRAJECTORY.md` (the objectives of the running pivot and any standing ruling), `.workflow/consult-items.md` (the items owed to this session, drained per the template's step 2), `TASK-QUEUE.md` (the live queue file and the Deferred rungs with their costed grounds), and `BRIEF.local.md` (the private companion brief — untracked, and the surface that carries what no public file may). Read `ROADMAP.md` only as a projection of the queue file, never as a second source. A request for advice naming a roadmap slug or a vacant horizon is answered by the reconciliation below.

**landing-surfaces** — by class (lifecycle-kit/SPEC.md §The steering vocabulary), and `TRAJECTORY.md` is the narrowest surface, not the default:

- A **ruling** — an override of a business-as-usual instruction until that instruction is updated, or a reversal of a standing ruling → `TRAJECTORY.md`, naming the instruction it overrides and its discharge. Nothing else lands there. Where the instruction can be updated in this session, update it: the ruling is then discharged on landing and never enters the ledger.
- A decision about mechanism → the owning kit's `SPEC.md`, undated, with its engineering grounds; this project's reading of a kit template → the `.claude/commands/` binding that names the template; a standing rule → one CLAUDE.md line pointing at its mechanism.
- Who decided, when, through what channel, and what was refused → the landing commit's message. Git history is the archive; no file restates it.
- Work — a gap, a task, a promotion signal → `TASK-QUEUE.md` via `--emit file-gap` mid-iteration, or a direct entry when the operator directs one (CLAUDE.md §Housekeeping).
- A direction change that moves what is next → the `[roadmap:]` and `[roadmap-summary:]` tags on every entry it concerns, re-tagged in this session and `ROADMAP.md` regenerated (`bash gate-sdk/bin/run-gates.sh --emit roadmap --write`), so the public page states the direction the session set. A vacant first horizon the session leaves vacant is recorded as such in the landing commit's message.

A decision fitting none of the five lands as a queue-file entry naming the surface it is owed on — the queue file is the fallback because it is drained every close.
