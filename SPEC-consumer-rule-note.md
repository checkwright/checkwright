# SPEC amendment: consumer-rule-note

Amends `guard-kit/SPEC.md`, `guard-kit/README.md` and `doctrine-kit/SPEC.md` for queue entry `consumer-rule-note`. A consumer rule gains a result that reminds without deciding, so the generic rules still judge the call it notes.

## What changes

### (1) A consumer rule may return a note {design-bearing} {user-facing: the queue entry's accepted reshape: a distinct `--guard-json` result the guard carries as it carries the prior-art note, the generic rules still running, and no new knob}

`guard-kit/SPEC.md` §Consumer rules, the protocol list gains after the "Exit 0 with stdout" item (**Not yet applied**):

> - **Exit 0 with a note** is a reminder that decides nothing: stdout parses as a JSON object whose one key is `guardKitNote`, holding a non-empty string. The generic ruleset runs, and the note rides its verdict as a fault does, ahead of every other note. An object carrying that key beside another, or holding anything but a non-empty string under it, is a fault.

The **Exit 0 with stdout** item opens "**Exit 0 with any other stdout** is the consumer's decision" (**Not yet applied**). The `--guard-json` list's envelope item becomes (**Not yet applied**):

> - **`advise <msg>`**, **`allow <reason>`** and **`rewrite <cmd> <reason>`** print the envelopes §The shell guard's verdicts are, and **`note <msg>`** prints the note object, every interpolated value serialized by the crate's hook-JSON serializer and never quoted by hand.

§The tool guard's JSON-object item opens "**Exit 0 with any other JSON object on stdout**", and the list gains after it (**Not yet applied**):

> - **Exit 0 with a note** prints an advise carrying it, since no ruleset runs behind this member and the harness reads no `guardKitNote` key.

§The prior-art advisory's **Where it rides** sentence "A fault and a note both present ride together, the note first" becomes "A consumer note, this note and a fault ride together in that order" (**Not yet applied**). §Writing a consumer rule's first paragraph ends (**Not yet applied**): "A rule that should remind without deciding prints `--guard-json note <msg>`, and the generic ruleset still judges the call."

`native/src/guard/mod.rs` gains the `note` mode, `native/src/hook/shell_guard.rs` the consumer stage's note reading, and `native/src/hook/tool_guard.rs` the same read.

### (2) The prior-art note says to write the missing step first {mechanical}

`guard-kit/SPEC.md` §The prior-art advisory, **What it says**, the first three notes each end (**Not yet applied**): "; if the section lacks the step, write it there first." The stale-entry note stands. `native/src/guard/prior_art.rs` carries the clause on the three notes.

### (3) The README introduces the prior-art knobs and the note {mechanical}

`guard-kit/README.md` §Install, the consumer-rules paragraph ends (**Not yet applied**): "A rule that should remind without deciding prints `--guard-json note <msg>`, and the generic rules still run." After it, a paragraph (**Not yet applied**):

> To meet a search of past runs' evidence with the documentation section owning the procedure, name the evidence directories in `GUARD_KIT_PRIOR_ART_ROOTS` and map each procedure verb to its `<file>§<heading>` in `GUARD_KIT_PRIOR_ART_MAP`; the shell guard then carries that section's declared command as a note ([guard-kit/SPEC.md §The prior-art advisory](SPEC.md#the-prior-art-advisory)).

### (4) doctrine-kit's out-of-scope bullet names the seam that now exists {mechanical}

`doctrine-kit/SPEC.md` §Out of scope, the point-of-use guard bullet becomes (**Not yet applied**):

> - A point-of-use guard of the kit's own, pushing a craft rule at the triggering action — guard-kit's consumer rules are that seam: a shell-guard rule may return a note that decides nothing, and the tool guard runs a consumer command on a write (guard-kit/SPEC.md §Consumer rules). Which rule meets which call is the consumer's rule content.

### (5) The classification ladder places a note {design-bearing} {user-facing: the lead's align ruling: a `note` rung keyed on the `guardKitNote` key, in the consumer and tool lanes' expected-decision vocabulary and in `--guard-verdict`'s first line}

`guard-kit/SPEC.md` §Testing, the **classification** ladder gains a rung after `allow` (**Not yet applied**): `"guardKitNote"` present → `note`. The consumer lane's and the tool lane's rows may expect `note`, which is what a consumer rule printing `--guard-json note <msg>` answers there, since each lane reads the consumer's command and not the member. §guard-verdict's **What it prints** lists `note` among the ladder's decisions; the member itself never prints the key, so a verdict of the shell guard does not read `note`. `native/src/emit/run_guard_tests.rs`' ladder function, `classify`, carries the rung, with its unit test, and `--guard-verdict` reads it through that function.

## Producers and consumers

- **Producer:** the consumer's rule command, named by `GUARD_KIT_CONSUMER_RULES_CMD` or `GUARD_KIT_TOOL_RULES_CMD`, printing `--guard-json note <msg>`. A consumer that never prints it meets no change: every existing advise keeps its meaning.
- **Consumers:** the shell guard's consumer stage, which keeps the note and runs the ruleset; the verdict renderer, which carries it as it carries a fault; the tool guard, which renders it as an advise. The harness reads the carried text as the verdict's context, or a block's stderr.
- **Every field has a reader:** `guardKitNote` is the one key, read by both members.
- **Release surface:** `.workflow/release-declarations.md` gains a bullet for the note result and the prior-art note's added clause.

## Existing sections updated

The roster is from `git grep -n -E "guard-json advise|Exit 0 with stdout|point-of-use guard|GUARD_KIT_PRIOR_ART_(ROOTS|MAP)"` over the tracked tree outside `docs/posts`, less the knob roster and the advisory's own section, which read unchanged.

- `guard-kit/SPEC.md` §Consumer rules, §The tool guard, §The prior-art advisory's **Where it rides** and §Writing a consumer rule — delta 1; §The prior-art advisory's **What it says** — delta 2.
- `native/src/guard/mod.rs`, `native/src/hook/shell_guard.rs` and `native/src/hook/tool_guard.rs`, with `guard-kit/gate-tests/consumer-rules.test.sh` gaining a note case per member and a note riding a generic block — delta 1.
- `native/src/guard/prior_art.rs` and its unit tests — delta 2.
- `guard-kit/SPEC.md` §Testing and §guard-verdict, and `native/src/emit/run_guard_tests.rs` — delta 5.
- `guard-kit/README.md` — delta 3.
- `doctrine-kit/SPEC.md` §Out of scope — delta 4.
- `.workflow/release-declarations.md` — deltas 1 and 2.
- `.workflow/surface-ceiling.txt`, re-stamped with `--emit always-loaded --ceiling` for the governed SPECs the deltas grow, `guard-kit/SPEC.md` and `doctrine-kit/SPEC.md` — deltas 1, 2 and 4.
- `docs/guard-kit/SPEC.md`, `docs/guard-kit/README.md` and `docs/doctrine-kit/SPEC.md`, the generated mirrors — all deltas.

## Retired spellings

- None — the note is a new result beside the existing ones, which keep their names and meanings.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
