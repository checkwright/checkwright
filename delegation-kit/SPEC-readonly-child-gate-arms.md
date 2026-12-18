# SPEC amendment — an isolated child reaches the gate binary through its own front end, and the dispatcher carries what it cannot

Amends `delegation-kit/SPEC.md`, `delegation-kit/templates/agent-execution.md`, `delegation-kit/templates/clauses.md` and `guard-kit/SPEC.md` for queue entry `readonly-child-gate-arms`. A read-only child isolated in a linked worktree does not reach the gate binary, though a route exists. The front end, `bash gate-sdk/bin/run-gates.sh <arm>`, run from the child's own worktree links the main checkout's binary into the worktree where the two source stamps agree (gate-sdk/SPEC.md §lib/gate.sh, `gate_verdict_bin`). A child that calls the main checkout's binary by absolute path is refused by rule `worktree_confinement` for any arm outside the read-only set, and the refusal names that set, never the front end. Children then derived an arm's answer by grep, or compiled their own binary, several minutes of build apiece. Two causes are open: nothing the refused child reads names the front end, and where the stamps differ, as in the middle of a build batch, no route exists.

**The debt half names the route; the design half gives the skewed case to the dispatcher (stage decision, sized against the saving).** The saving is minutes of build per reviewer, at a recurrence of two events, so the design half adds no mechanism: it states a dispatcher's half where cost (4) of the protocol template said none exists. The dispatcher is the one party that knows before dispatch whether the stamps will agree, since its own tree holds the edits that make them differ.

Refused:

- *Widening the read-only arm set to the arms a reviewer reaches for.* An arm such as `--emit knob-roster` answers from the binary's own tables, so the main checkout's binary under skew answers for code the worktree does not hold, the ground the stamp gate holds against a verdict. Admitting only the arms whose answer is source-independent would be a per-arm classification, owed again at each new arm, and the saving does not pay for it.
- *A resolver that builds, or links a skewed binary for read-only arms.* A build inside isolation is what the protocol already forbids, and a skewed link is the refused widening under another name.
- *A dispatch-time guard that checks the stamps.* The dispatch payload carries the prompt and never the arms a child will run, the ground §D2 composes on already declines a guard assertion for.

## What changes

### (1) The refusal names the front end {mechanical} {user-facing: an isolated session refused for naming the main checkout is told to run a gate or arm through its own worktree's front end, and never to build the binary}

`guard-kit/SPEC.md` §The generic ruleset, rule `worktree_confinement`, the list under "**The corrective is the advertisement.**", gains after the read-only arms' bullet (**Not yet applied**):

> - from a linked worktree, a gate or an arm of the gate binary run from the session's own worktree: through the front end, `bash gate-sdk/bin/run-gates.sh <arm>`, where the worktree carries it, else through the door its tree spells. The front end reaches the main checkout's binary where the two source stamps agree and otherwise says so (gate-sdk/SPEC.md §lib/gate.sh), and the corrective says to name what could not run and return, never to build it;

`native/src/guard/rules/reach.rs`: `worktree_confinement`'s linked-worktree refusal carries that route under every `GUARD_KIT_WORKTREE_READS` value, since running from the own worktree names no main-checkout path and needs no admission. The front end's spelling is the literal the admitted read already matches. The declared-root and malformed refusals, which meet a child working the main checkout rather than a worktree, are unchanged.

### (2) The isolated-child clause and cost (4) name the route {mechanical} {user-facing: an isolated read-only agent definition tells the child to run gates and arms through its own worktree's front end}

`delegation-kit/templates/clauses.md` §isolated-child gains, before its closing pointer, and the pointer cites costs (3) and (4) (**Not yet applied**):

> Run a gate or an arm of the gate binary only from your own worktree, through the front end cost (4) names, never the main checkout's binary by absolute path; where it reports the binary unavailable, name what could not run and return, and never build it.

`delegation-kit/templates/agent-execution.md`, isolation cost (4), replaces its opening, from "**(4) A gate dispatched" through "`gate_verdict_bin`);" with the text below, and the clause that follows it, "a skewed or absent one leaves the gate unavailable, which inside isolation", reads "A skewed or absent binary leaves the gate or arm unavailable, which inside isolation" (**Not yet applied**):

> **(4) A gate or an arm dispatched to a compiled binary resolves inside an isolated worktree when the main checkout's binary matches the worktree's source, and never by a build.** The child reaches it through the front end run from its own worktree, `bash gate-sdk/bin/run-gates.sh <arm>`, which links that binary into the worktree after comparing source stamps (gate-sdk/SPEC.md §lib/gate.sh, `gate_verdict_bin`). The main checkout's binary by absolute path is refused beyond the read-only arms.

The rest of cost (4) stands, its child half included. This repo re-renders the clause into its two read-only agent definitions with `--install-delegation`, and `.claude/agents/audit-sweep.md`'s Read-the-governing-surface bullet names the front end in its worktree clause.

### (3) The dispatcher's half under a differing stamp {design-bearing} {user-facing: a dispatcher sending an oracle-running child into isolation while its own tree holds unbuilt or uncommitted binary source runs the arms first and carries their output in the prompt}

`delegation-kit/templates/agent-execution.md`, isolation cost (4), its "**The dispatcher's half:**" sentence is replaced with (**Not yet applied**):

> **The dispatcher's half:** an oracle-running sweep is delegable into isolation; classify whether its oracle reads a gitignored overlay, and whether the stamps will agree. They differ where the main checkout's binary was built from source the worktree's base does not hold: uncommitted edits to that source, or a base other than the one the binary was built from. Where they differ, no route exists for the child, so run the arms its question needs in the main checkout before dispatch and carry their output in the prompt, naming the rev it answers for. A child that still meets an arm it cannot run returns naming it, and you run it and resume or re-dispatch.

`delegation-kit/SPEC.md` §D2's composition, the paragraph opening "**The route is the absolute read.**", replaces its last two sentences, from "Cost (4) has no dispatcher half of that kind.", with (**Not yet applied**):

> Cost (4) has a dispatcher half of its own. An oracle-running sweep runs its arm inside the worktree on the stamp-matched main binary (gate-sdk/SPEC.md §lib/gate.sh, `gate_verdict_bin`), reached through the front end from the child's own worktree. The dispatcher classifies whether that oracle reads a gitignored overlay and whether the stamps will agree. Where they will not, it carries the arm's output in the prompt, since it alone knows before dispatch that its tree holds the source the skew comes from. The dispatcher carries it rather than the child running the main checkout's binary on a widened read-only set: an arm answering from the binary's own tables, such as the knob roster, would answer under skew for code the worktree does not hold.

## Producers and consumers

- **Producers:** rule `worktree_confinement`'s refusal (delta 1); the rendered `isolated-child` clause in each consumer's read-only agent definitions (delta 2); the protocol template a dispatcher loads before dispatch (deltas 2 and 3).
- **Consumers:** an isolated child refused for naming the main checkout, or reading its agent definition; a dispatcher reading cost (4) before an isolated dispatch. `check-delegation-clauses` holds each rendered clause to the template, so the two agent definitions here re-render in the same commit.
- **Red on narrowing:** none. No admission or refusal moves; the refusal's text and the instruction surfaces change.
- **Release surface:** `.workflow/release-declarations.md` gains one `Behavior changes` bullet: the refusal and the isolated-child clause name the front end, and cost (4) gives the dispatcher the skewed case, with the probe: re-render the clause with `--install-delegation`, which `check-delegation-clauses` reds until done.

## Existing sections updated

The roster is from `git grep -n -E "read-only arm of the gate binary|isolated-child|gate_verdict_bin|dispatcher's half|never built"` over the tracked tree outside `docs/posts`, read for each statement of how an isolated child reaches the binary.

- `guard-kit/SPEC.md` §The generic ruleset, rule `worktree_confinement`'s corrective — delta 1.
- `native/src/guard/rules/reach.rs` — `worktree_confinement`'s linked-worktree refusal, delta 1.
- `guard-kit/gate-tests/worktree-confinement.test.sh` — a refusal case asserting the front end in the message, delta 1.
- `delegation-kit/templates/clauses.md` §isolated-child — delta 2.
- `.claude/agents/audit-sweep.md` and `.claude/agents/adopter-ask-judge.md` — the re-rendered clause, delta 2; `audit-sweep.md`'s worktree clause, delta 2.
- `delegation-kit/gate-tests/check-delegation-clauses/bad/AGENTS.md` — its clause copy re-read so it stays red for its planted reason alone, delta 2.
- `delegation-kit/templates/agent-execution.md`, isolation cost (4) — deltas 2 and 3.
- `delegation-kit/SPEC.md` §D2's composition — delta 3.
- `.workflow/release-declarations.md` — deltas 1, 2 and 3.
- `docs/guard-kit/SPEC.md` and `docs/delegation-kit/SPEC.md` — deltas 1 and 3, regenerated.

## Retired spellings

- None — "Cost (4) has no dispatcher half of that kind" is a sentence and leaves with its rewrite; no name is retired.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
