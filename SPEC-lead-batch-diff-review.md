# SPEC amendment — a clean-context review of every gate-touching build batch

The lead verifies a dispatched build batch's commits itself (delegation-kit/templates/agent-execution.md, the **Verify after every agent commit** rule), and `check-gate-tamper` floors that verification only for its two attested shapes. A gate change inside a batch is therefore judged by the context that dispatched the batch while holding a view of its outcome. The review passes the four tests by which Load-trigger residency moves a judgement into a clean-context agent type (doctrine-kit/DOCTRINE.md): it bears a verdict, its brief is fixed, the dispatcher is anchored, and it recurs on every gate-touching batch. This amendment binds that review as a ruling-config line of this repo's lead binding. It reuses `audit-sweep`, which already carries the `whole-slice-review` clause, so it adds no agent type.

**Placement (stage decision, not a ruling).** The owner is `.claude/commands/lead.md`, which belongs to no kit, so the amendment sits at the repository root. The queue entry's `[surface: delegation-kit]` names the clause the review rides, not the surface the change lands on. No kit text changes: a dispatched type under a ruling-config line is the consumer's binding, as the adopter-ask judge is.

**The trigger, the brief and the measure (stage decision).** The trigger is the entry's own: a batch's commit range touching `checks/`, `native/src/gates/` or a `.gate` descriptor. The review runs after the batch returns its handback and before the lead cuts the next batch or dispatches the next stage, so a finding returns to the build session while that session can still be resumed. The brief is fixed in the binding line, so no dispatch re-authors it. The measure is a tally of reviews run and findings acted on, kept in the same line, like the adopter-ask judge's overrule tally. The doctrine bounds a type by the measure and by the result that retires it, so the line names its retirement too: ten reviews in a row with no finding acted on retire the line, the batches having shown the lead's own verification holds. The tier is the type's own `tier: mechanical`, a whole-slice read against an authored contract being verification. The entry's per-use cost already prices the review at that tier.

## What changes

### (1) The ruling-config line {mechanical}

`.claude/commands/lead.md`, the **ruling-config** list gains after the **Adopter-ask judge** bullet (**Not yet applied**):

> - **Gate-batch review.** After a build batch returns its handback, if its commit range touches `checks/`, `native/src/gates/` or a `.gate` descriptor, the lead dispatches `subagent_type: audit-sweep`, `isolation: worktree`, before it cuts the next batch or dispatches the next stage. The brief is fixed: the commit range, the `[spec:]` amendments its entries point at, and the question whether every gate change in the range holds its amendment's asserted behavior and gate-sdk/SPEC.md's four gate contracts, each finding cited at its file and line with the rule it breaks. The lead rules each finding. A defect goes back to the batch's build session, and anything else is filed as a gap. Tally: 0 reviews, 0 findings acted on. Ten reviews in a row with no finding acted on retire this line.

## Producers and consumers

- **Producers:** the lead binding's ruling-config list.
- **Consumers:** the lead session reading its binding at each build batch's handback; `audit-sweep` under its `whole-slice-review` clause; `agent-dispatch-guard`, whose read-only-type rule already requires the worktree isolation `audit-sweep` is dispatched with.
- **Red on narrowing:** none; no gate reads the binding.
- **Release surface:** none; the binding is this repo's consumer config.

## Existing sections updated

The roster is from `git grep -n "Adopter-ask judge" .claude/commands/lead.md` at the spec stage's entry.

- `.claude/commands/lead.md` — delta 1.

## Retired spellings

- None — the line is added, and no text is replaced.

## Definition of Done

- [ ] `.claude/commands/lead.md` carries the line, and the **Not yet applied** marker here is gone.
- [ ] Battery — the full battery green; the edit reaches no kit, so no fixture suite is owed.
- [ ] The entry moves to Done at a stage before the drain stage, in the build commit that lands the last item.
