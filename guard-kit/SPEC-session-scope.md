# SPEC amendment — a shell-guard rule can judge dispatched sessions alone

A consumer can name steers the shell guard holds over dispatched sessions and not over the main one. An adopter asked for it: rules `expansion` and `cd_compound` save a child a permission prompt nobody is there to answer, while in the main session a person answers it, and there the steer costs a refused call instead. No knob scopes a rule by session today, and a consumer rule command can only decide in a rule's place, never make it abstain.

**The selector is one list of rule names (stage decision, not a ruling).** `GUARD_KIT_CHILD_ONLY_RULES` names the rules that judge a dispatched session alone, default empty, which is today's behaviour. Refused alternatives:

- **A consumer-rule verdict that skips named rules.** It adds an outcome to the consumer stage's protocol, and every adopter then writes and maintains a command that reads the payload to say what one knob line says.
- **A keyed map from a rule to a session class.** It ships a value for rules that judge the main session alone, which no requirement asks for. A later need adds a second list beside this one and moves no consumer's line.

**A scoped-out rule withholds later grants (stage decision, not a ruling).** Skipping the rule outright would let the auto-allow band bless a call the rule refuses. The rule's test still runs, so the call it would have decided goes to the harness's own permission path, which is the judge the consumer asked for.

**Only a steer can be named (stage decision, not a ruling).** The posture table already separates a rule whose act has a later gate from one whose act has none. A rule with a `deny` row is the only gate on its act, in the main session too, so the knob refuses its name.

## What changes

### (1) The shell guard reads a session class and a child-only list {design-bearing} {user-facing: the 2026-12-16 lead lean on this unit — the smaller mechanism, unchanged when unset, closed when the class cannot be read}

guard-kit/SPEC.md §The shell guard gains a subsection after §The unread posture (**Not yet applied**):

> ### The session scope
>
> **A steer can be held over dispatched sessions alone.** `GUARD_KIT_CHILD_ONLY_RULES` lists the rules that judge a dispatched session and abstain in the main one. Its default is empty, and every rule then judges every session. A steer toward a spelling the permission matcher grants is worth a refused call where nobody can answer a prompt. Where a person can, the prompt may cost less than the steer.
>
> **The session class is read off the payload's child id** (gate-sdk/SPEC.md §The hook contract), in three readings:
>
> - **child** — the key carries a non-empty string;
> - **main** — the key is absent;
> - **unreadable** — the key is present and carries anything else, `null` and the empty string included.
>
> Every rule judges a child's call and an unreadable one. Only a call read as main is out of a listed rule's scope, so a class the guard cannot read costs a refused call and never a missed steer. A binding whose harness sends no child id cannot tell the two apart, so its adapter writes the key as `null` (gate-sdk/SPEC.md §The harness-integration arm).
>
> **A listed rule on a main-session call abstains, and grants nothing by abstaining.** The walk still runs the rule's test. Where the test declines, nothing changes. Where it decides, or is tripped but unread, the walk goes on with no verdict, nothing logged and nothing said, and every later grant and rewrite on that call is a decline. Later blocks and advisories still decide. A call no later rule decides falls through to the harness's permission path and is logged there as any other is. Skipping the test would let the auto-allow band grant a call the steer refuses, since a steer is placed ahead of the band for exactly that reason (§The generic ruleset). A view fault in the test is reported as it is for any rule.
>
> **A rule can be listed only where its row in the posture table reads `advise`** (§The unread posture). A `deny` row says the guard is the only gate on that act, which holds in the main session too. A rule the table gives its own selector is calibrated there, and a rule with no row grants or rewrites. The kit's validator refuses any other name, an unknown one included, naming the knob and the member, and a refused knob read blocks every guarded call (above).
>
> **Honest limits.** Where rule `expansion` is listed, a later rule still declines on an expansion it does not model, so in the main session a `deny` rule can miss an act spelled through one. The unread posture refuses the marked ones and not the rest. The scope reaches the shell guard's rules alone: the consumer stage runs on every call and reads the child id itself. The guard primer prints the same rows whatever the list holds.

The sixth step of §The shell guard's call order is re-phrased (**Not yet applied**):

> 6. The rules whose rows name the reader's shell run in table order (§The generic ruleset), and the first rule that decides ends the call, bar a rule the session scope holds to dispatched sessions (§The session scope). A rule tripped but unread is resolved by the unread posture (§The unread posture).

§Layout and configuration's roster gains, after the `GUARD_KIT_UNREAD_POSTURE` item (**Not yet applied**):

> - `GUARD_KIT_CHILD_ONLY_RULES` — array of generic rule names that judge a dispatched session alone (§The session scope); default empty, under which every rule judges every session. The kit's validator refuses a member that is not a rule with an `advise` row. A list on `GUARD_KIT_WORKTREE_READS`' ground: whether a steer is worth a refused call where a person could answer the prompt is a calibration.

`templates/guard-config.knobs` gains a commented example for the knob naming rules `expansion` and `cd_compound`, with its one-line `spec:` binding.

The code: the knob row and its validator in `native/src/knobs/guard_kit.rs`, which reads the rule table for the posture; the class and the list on the engine's `Host`, the class set in `native/src/hook/shell_guard.rs` beside the declaration; the abstention in `decide_over`. A predicate use of a listed rule's test (`Ctx::under`) is unchanged, since a predicate reads and never decides.

### (2) The Antigravity adapter marks the session class unreadable {mechanical}

gate-sdk/SPEC.md §The harness-integration arm's passage on `--binding` gains, after the sentence on what the adapter reads and runs (**Not yet applied**):

> **The translated payload carries the child id as `null`**, because the Antigravity payload names no child and an absent key would read as the main session. A reader that asks only whether the call is a child's reads `null` as no child. guard-kit's session scope reads it as unreadable, so a rule held to dispatched sessions judges every call there (guard-kit/SPEC.md §The session scope).

§The hook contract's payload bullet re-phrases its clause on the child id (**Not yet applied**):

> A call inside a dispatched child also carries the *child id*, whose presence as a non-empty string and never whose content marks the nesting, and the *child type*. An adapter whose harness names no child writes the child id as `null`.

delegation-kit/SPEC.md says the same of the child id in three places: §The delegation model's chokepoint paragraph, whose depth discriminator is the key's presence, its D3 row, and §The handback guard's *outside a child it makes no decision*. Each reads *present* and gains *non-null*, the one reading `native/src/hook/dispatch.rs` takes. guard-kit/SPEC.md §The payload reaches the command's *present only inside a dispatched session* gains *as a non-null value*.

The readers differ on an empty-string id, `dispatch` counting it nested and the others no child, and the session scope reads it as unreadable. The disagreement is filed as a gap. No delta rests on it: the session transcripts hold no hook payloads to probe, so that no harness sends an empty-string child id stays unobserved, and the session scope's reading of one as unreadable costs a refused call at worst.

The code: one insert in `translate_payload` in `native/src/hook/antigravity.rs`, and the unit assertions that compare its whole output.

### (3) A session-class decision table and a child-class query {mechanical} {user-facing: the queue entry's deliverable, guard-test rows in both classes}

guard-kit/SPEC.md §Testing gains a table (**Not yet applied**):

> A **seventh** table, `guard-tests/session-cases.tsv` (`<expected-decision> <TAB> <class> <TAB> <command>`), feeds each row as a bash payload under a `GUARD_KIT_CHILD_ONLY_RULES` naming rules `cd_compound`, `expansion` and `cat_file`, the arm's positional after the monitor table. The class is `child`, `main` or `unreadable`, and the arm writes the child id as a string, leaves it out, or writes it as `null`. Its rows: a `cd` compound and an expansion, each blocked under `child` and `unreadable` and falling through under `main`; a bare `cat` of a file, falling through under `main`, which holds the withheld grant; a call a `deny` rule refuses, blocked under all three; and a read-only pipeline no listed rule refuses, allowed under all three. The variant lane does not read it, on the sixth table's ground.

The same section's payload bullet, whose *each of its three fields* is re-counted, names the child id as a field the seventh table alone carries, read by §The session scope.

The code: the seventh table's lane in `native/src/emit/run_guard_tests.rs`, with the child-id reading added to the payload builder `payload` (`native/src/emit/run_guard_tests.rs`) that the guard-verdict arm also calls; `--child` and its usage line in `native/src/emit/guard_verdict.rs`, with its parse test.

§guard-verdict's grammar gains `--child`, beside `--background` (**Not yet applied**):

> `--child` sends the payload with a child id, so the answer is the one a dispatched session meets (§The session scope). Without it the payload names none and the answer is the main session's. It combines with every other flag.

`guard-kit/README.md`'s usage line gains the flag. `gate-tests/guard-verdict.test.sh` gains one case asking a listed rule's call with and without it, and `gate-tests/guard-config-knobs.test.sh` gains the validator's refusals: an unknown name, a `deny` rule, a grant.

## Producers and consumers

- **Producers.** The consumer writes the list in its knob file. The harness writes the child id, and the Antigravity adapter writes `null`.
- **Consumers.** `decide_over` reads the class and the list. The validator reads the list and the rule table's postures. The payload's other child-id readers are `native/src/guard/confinement.rs` and the hook members `workflow_state`, `context_size`, `handback`, `stop_liveness` and `dispatch`; each treats a `null` id as no child, so delta 2 moves none of their verdicts.
- **Red on narrowing.** A rule leaving the crate's table, or its row leaving `advise`, refuses a consumer's line naming it, and the refusal names the member. That breaks that consumer's guarded calls, so the release carrying such a change declares it.
- **Release surface.** A new optional knob and a new flag. With the knob unset no verdict moves, so this release declares no behaviour break.

## Existing sections updated

Read off `git grep -n 'guard-verdict\|monitor-cases\|GUARD_KIT_UNREAD_POSTURE\|child id' -- '*.md' '*.knobs'`, posts and generated text aside:

- `guard-kit/SPEC.md` §The shell guard — delta 1.
- `guard-kit/SPEC.md` §Layout and configuration — deltas 1 and 3 (the file tree gains the table).
- `guard-kit/SPEC.md` §Testing — delta 3.
- `guard-kit/SPEC.md` §guard-verdict — delta 3.
- `guard-kit/README.md` — delta 3.
- `guard-kit/templates/guard-config.knobs` — delta 1.
- `gate-sdk/SPEC.md` §The harness-integration arm — delta 2.
- `gate-sdk/SPEC.md` §The hook contract — delta 2.
- `delegation-kit/SPEC.md` §The delegation model and §The handback guard — delta 2.
- `guard-kit/SPEC.md` §The payload reaches the command — delta 2.
- `docs/guard-kit/SPEC.md`, `docs/guard-kit/README.md`, `docs/gate-sdk/SPEC.md` and `docs/delegation-kit/SPEC.md` — all deltas, by regenerating the mirrors.

## Retired spellings

- None — every delta adds a name or re-phrases a sentence in place.

## Definition of Done

- [ ] The spec text above is merged into its sections and every **Not yet applied** marker is gone.
- [ ] The knob, its validator, the class read and the abstention land with unit tests: the three readings, a withheld grant, a later block that still decides.
- [ ] The adapter writes the `null` child id, and a listed rule blocks a call fed through it.
- [ ] The session-class table runs in `--run-guard-tests`, with rows in all three classes.
- [ ] With the knob unset, every existing decision table passes unchanged.
- [ ] The battery is green, and so are the fixture suites of guard-kit and gate-sdk.
- [ ] The Done move lands at a stage before the drain stage.
