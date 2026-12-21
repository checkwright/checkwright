# SPEC amendment: a wrapped foreground liveness wait is steered to the granted form

Amends `guard-kit/SPEC.md` §The rule roster, rule `shell_wrapper`, and §Testing, for queue entry `foreground-liveness-wait-steer`. `timeout <n> bash -c 'while kill -0 <pid> …; do sleep <n>; done'; date +%T` is the most frequent prompting call measured in one iteration's drain, 65 of 366, and the guard decides nothing on it: rule `shell_wrapper` reads a `bash` or `sh` command word past a `command` lead alone, and states a wrapper behind another word out of scope. Each such call costs an out-of-band permission decision, though the same loop, run as the command itself and backgrounded, is granted.

**The ruled shape, kept.** The guard blocks the foreground wrapped liveness wait with a steer to the backgrounded loop rule `bounded_wait` grants, moving its verdict from fall-through to block with steer, with guard-test rows. The spec places it under `shell_wrapper` or `bounded_wait`.

**Stage decisions, inside the ruled envelope:**

- *It sits under rule `shell_wrapper`.* The call's defect is the wrapper, which hides the loop from every rule and from the matcher, and the remedy is the wrapper's steer narrowed to a payload whose unwrapped form is granted. Rule `bounded_wait` grants and never blocks, so a block there would give the rule a second decision class.
- *The grant is arm (A), not arm (B).* The queue entry names arm (B). A probe at authoring, `--guard-verdict --sandbox --background -- "while kill -0 4242 2>/dev/null; do sleep 10; done"`, answered allow with arm (A)'s reason, the bounded in-turn wait. Arm (B) grants a recorded launch, which a wait loop is not.
- *The steer drops a trailing statement that is not read-only.* The same backgrounded loop followed by `; date +%T` is blocked by rule `background_no_record`, since the read-only roster lacks `date`, while `; echo done-waiting` is granted (both probed at authoring). The completion notification marks the wait's end, so the steer spells the loop alone.
- *Only a wait-loop payload is read past the harness view's wrappers.* A wrapper behind `timeout` or `nice` running anything else stays out of scope, as the section states it now: the measured class is the wait, and widening the rule to every wrapped payload would block calls nothing measured.

## What changes

### (1) Rule `shell_wrapper` blocks a wrapped wait loop with the wait steer {design-bearing} {user-facing: blocking the wrapped liveness wait with a steer to the backgrounded loop is the lead's decision on the queue entry}

`guard-kit/SPEC.md` §The rule roster, rule `shell_wrapper`, the **What it does not reach** sentences are replaced by (**Not yet applied**):

> **A wait loop behind a stripped wrapper is reached.** Where the segment's harness view (§The reader and its views) leads with `bash -c` or `sh -c` and the `-c` operand, read by value, is a loop rule `bounded_wait`'s arm (A) holds to its clauses (a) to (c), the call is blocked with the wait steer: run the loop itself as the command, backgrounded, which arm (A) grants, and drop any statement after it, since the completion notification marks the wait's end. The steer spells the operand's loop as written. The same payload with no wrapper, `bash -c '<loop>'`, takes the same steer in place of the generic one. **What it does not reach.** Any other payload behind another command word, `xargs bash -c` or `timeout 5 bash -c 'make'`, is out of scope: the leading word decides which rule reads the call, and each of those leads is its own rule's subject. A `bash <script>` naming a scratch path is rule `script_interpreter`'s.

In `native/src/guard/rules/liveness.rs`, arm (A)'s loop test, clauses (a) to (c) of `bounded_wait` (`lone_loop` with its body and condition walks), is extracted into one predicate over a command text, which `bounded_wait` and rule `shell_wrapper` both call, so the steer is offered exactly where the unwrapped loop is granted. Rule `shell_wrapper` reads its head off `bash::harness_view` where that predicate holds of the operand, and off the `command`-lead read otherwise, as now. The rule lives in `native/src/guard/rules/reach.rs`, the predicate in `liveness.rs`. The harness view strips `xargs` as it strips `timeout` and `nice`, so a wait loop behind `xargs bash -c` takes the steer too, and the loop predicate reads the `-c` operand by value, since the view masks quoted text. A unit test holds the steer's text, the operand's loop spelled in it.

### (2) The decision table pins the boundary {mechanical}

`guard-kit/guard-tests/cases.tsv`, rule `shell_wrapper`'s block gains rows (**Not yet applied**):

- block: `timeout 600 bash -c 'while kill -0 2147483646 2>/dev/null; do sleep 10; done'; date +%T`, the measured spelling;
- block: `timeout 600 sh -c 'until [ -f .tmp/x ]; do sleep 10; done'`, the done polarity under `sh`;
- block: `nice -n 5 bash -c 'while kill -0 2147483646 2>/dev/null; do sleep 5; done'`, a second stripped wrapper;
- fall-through: `timeout 600 bash -c 'while kill -0 2147483646 2>/dev/null; do make; done'`, a body that is not `sleep`, so no wait loop.

The rows `xargs bash -c 'x'` and `timeout 5 bash -c 'x'` stay fall-through. `guard-kit/SPEC.md` §Testing, the `shell_wrapper` sentence of the **Rules `emitter_write` and `shell_wrapper` have rows of their own** paragraph, is replaced by (**Not yet applied**):

> For rule `shell_wrapper`, `bash -c` and `sh -c` block, alone and behind another statement, and a wait loop behind `timeout` or `nice` blocks with the wait steer. `xargs bash -c`, `timeout 5 bash -c` over a payload that is no wait loop, a wrapped loop whose body is not `sleep`, and the scratch runner taking a script path do not fire, the first three pinning the stated boundary.

## Producers and consumers

- **The wait steer** (new block). Producer: rule `shell_wrapper` on a before-tool-call payload, in every consumer registering `shell-guard`; no knob enables it. Consumer: the session the block steers, and `--guard-verdict`, which prints the decision.
- **The extracted loop predicate.** Readers: `bounded_wait`'s arm (A) and rule `shell_wrapper`, both at a before-tool-call decision.
- **Point 5, narrowing.** The rule's fall-through corpus narrows by the wrapped wait loops. Every other wrapped payload's verdict is unchanged, which the fall-through rows hold.

## Existing sections updated

- `guard-kit/SPEC.md` §The rule roster, rule `shell_wrapper` — the reach sentences (delta 1).
- `guard-kit/SPEC.md` §Testing — the `shell_wrapper` rows sentence (delta 2).
- `guard-kit/guard-tests/cases.tsv` — the new rows (delta 2).
- `native/src/guard/rules/liveness.rs` — the extracted predicate (delta 1).
- `native/src/guard/rules/reach.rs` — rule `shell_wrapper`, which reads its head off the harness view where the predicate holds (delta 1).
- `docs/guard-kit/SPEC.md` — the generated SPEC mirror, regenerated by the command its freshness gate prints (all deltas).

## Retired spellings

- None — the deltas add a reach and a steer, and rename nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the wait steer and the shared predicate.
- [ ] **Merged with no information lost** — the reach sentences re-phrased in place.
- [ ] **Behaviour pinned** — the four rows pass under `--run-guard-tests`, and the unit test holds the steer's text.
- [ ] **Entry moved** — `foreground-liveness-wait-steer` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
