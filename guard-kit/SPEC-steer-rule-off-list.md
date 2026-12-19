# SPEC amendment: steer-rule-off-list

Amends `guard-kit/SPEC.md` for queue entry `steer-rule-off-list`. `GUARD_KIT_CHILD_ONLY_RULES` turns a steer off in the main session alone, so a consumer whose harness already decides that steer cannot drop it for a dispatched child.

## What changes

### (1) `GUARD_KIT_OFF_RULES` turns a steer off in every session class {design-bearing} {user-facing: the queue entry's direction, an indexed `GUARD_KIT_OFF_RULES`, default empty, whose listed rule abstains in every session class on the child-only list's abstain path}

`guard-kit/SPEC.md` §The session scope, its first paragraph becomes (**Not yet applied**):

> **A steer can be held over dispatched sessions alone, or turned off.** `GUARD_KIT_CHILD_ONLY_RULES` lists the rules that judge a dispatched session and abstain in the main one. `GUARD_KIT_OFF_RULES` lists the rules that abstain in every session. Both default to empty, and every rule then judges every session. A steer toward a spelling the permission matcher grants is worth a refused call where nobody can answer a prompt. Where a person can, the prompt may cost less than the steer, and where the consumer's harness already decides the call, the steer buys nothing in either.

The paragraph after the three readings opens "Every rule judges a child's call and an unreadable one, unless it is turned off. Only a call read as main is out of a child-only rule's scope," and continues as it stands (**Not yet applied**). The paragraph opening "**A listed rule on a main-session call abstains, and grants nothing by abstaining.**" opens instead "**A rule out of scope on a call abstains, and grants nothing by abstaining.** A child-only rule is out of scope on a main-session call, and a rule turned off is out of scope on every call." The rest of it stands.

The paragraph opening "**A rule can be listed only where its row in the posture table reads `advise`**" reads for both lists, and its last sentence becomes (**Not yet applied**):

> The kit's validator refuses any other name on either list, an unknown one included, naming the knob and the member. It refuses a rule named on both, since the two entries disagree about a child's call. A refused knob read blocks every guarded call (above).

The first honest limit becomes (**Not yet applied**):

> - Where rule `expansion` is listed, a later rule still declines on an expansion it does not model, so a `deny` rule can miss an act spelled through one: in the main session under the child-only list, and in every session, dispatched children included, under the off list. The unread posture refuses the marked ones and not the rest.

The guard-primer limit's "whatever the list holds" becomes "whatever the lists hold". In §The shell guard's step 6, "bar a rule the session scope holds to dispatched sessions" becomes "bar a rule the session scope holds to dispatched sessions or turns off".

`guard-kit/SPEC.md` §Layout and configuration gains, after `GUARD_KIT_CHILD_ONLY_RULES` (**Not yet applied**):

> - `GUARD_KIT_OFF_RULES` — array of generic rule names that judge no session (§The session scope); default empty. The kit's validator refuses a member that is not a rule with an `advise` row, and one that `GUARD_KIT_CHILD_ONLY_RULES` also names. Its ground is that list's: whether a steer is worth a refused call is a calibration.

`native/src/knobs/guard_kit.rs`: a second indexed row, the member check shared by both lists with the knob's name a parameter, and the overlap refusal. `native/src/guard/host.rs`: the knob joins the guard's slice, and the scope predicate answers true for a member of the off list in every class. `native/src/guard/engine.rs` is unchanged, so an off rule's test still runs and still withholds every later grant and rewrite.

### (2) The template, the case table and the tests carry the knob {mechanical}

- `guard-kit/templates/guard-config.knobs` gains the knob commented out after the child-only lines, with a one-line `spec:` binding to §The session scope.
- `guard-kit/guard-tests/session-cases.tsv` gains rows for rule `find_glob` turned off: `find . -name '*.md'` falls through under all three classes, which holds the withheld grant, and a `deny` rule's call behind it, `find . -name '*.md'; git stash`, blocks under all three. The arm's sandbox knob file in `native/src/emit/run_guard_tests.rs` names the rule on the off list, and the rows of the child-only members are unedited.
- `guard-kit/gate-tests/guard-config-knobs.test.sh` gains the off list beside the child-only block: a listed rule leaves a child's call to the permission path, and a `deny` rule, a rule with its own selector, a grant, an unknown name and a name on both lists each refuse, naming the knob and the member.
- `guard-kit/SPEC.md` §Testing, the **seventh** table's paragraph: the knob file names the three child-only rules and, on `GUARD_KIT_OFF_RULES`, rule `find_glob`, and the row list gains the two rows above (**Not yet applied**). The layout listing's comment on `session-cases.tsv` reads "under a child-only list and an off list".

## Producers and consumers

- **Producer:** the consumer's `guard-config.knobs`. The knob row gives a default, so it resolves in every configuration, and the empty default changes no verdict.
- **Consumer:** the shell guard's scope predicate, read once per rule whose test would decide or is unread. The validator reads it at every knob load.
- **The template roster and the knob roster** read the kit table, so the new row reaches them by derivation.
- **Obligation over a corpus:** every member must be a rule whose row reads `advise`, and an empty list satisfies it.
- **Release surface:** `.workflow/release-declarations.md` gains one `Knob changes` bullet naming the knob, its empty default and the limit on rule `expansion`.

## Existing sections updated

The roster is from `git grep -n -iE "CHILD_ONLY_RULES|child-only"` over the tracked tree outside `docs/posts`.

- `guard-kit/SPEC.md` §The session scope, the step-6 sentence of the hook's walk and §Layout and configuration — delta 1; §Testing and the layout listing — delta 2.
- `native/src/knobs/guard_kit.rs` and `native/src/guard/host.rs` — delta 1.
- `guard-kit/templates/guard-config.knobs` — delta 2.
- `guard-kit/guard-tests/session-cases.tsv` and `native/src/emit/run_guard_tests.rs` — delta 2.
- `guard-kit/gate-tests/guard-config-knobs.test.sh` — delta 2.
- `.workflow/release-declarations.md` — delta 1.
- `docs/guard-kit/SPEC.md` and `docs/llms-full.txt`, the generated mirrors — all deltas.

## Retired spellings

- None — the change adds a knob beside `GUARD_KIT_CHILD_ONLY_RULES`, which keeps its name and meaning.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
