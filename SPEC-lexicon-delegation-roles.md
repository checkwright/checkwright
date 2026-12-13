# SPEC amendment — the lexicon names the three session roles and the open grant

`gate-sdk/templates/lexicon.list` defines `supervisor`, `agent` and `operator grant`, but it has no row for the three roles lifecycle-kit's prose names on every page: the lead, the stage session and the hotfix session. An adopter's term table and this tree's prose therefore name the roles with no shared definition. One sense also has no row. lifecycle-kit/templates/lead.md §Opening an iteration uses "grant" for the operator's authorization to open iterations, which spans as many iterations as it states. The `operator grant` row is an iteration-scoped allowance, such as an extra push. The two senses share one bare word, and that word is one a delivery tool holds, which this tree writes qualified (docs/domain-model.md, the shared-language paragraph).

The ruling on the sense: **a second row and a qualified spelling**. The open sense is a different allowance with a different lifetime, so folding it into the `operator grant` row would misdefine one of the two. It is spelled `open grant` where it is meant. The bare word stays the iteration-scoped sense §The steering vocabulary names.

## What changes

### (1) Three role rows and the open-grant row {design-bearing}

`gate-sdk/templates/lexicon.list` gains four rows under the `# Iteration` comment, each meaning checked against the cited section's own usage (**Not yet applied**):

- `lead` — The optional session that dispatches an iteration's stage sessions, rules or relays their escalations, and writes no lifecycle state itself (lifecycle-kit/SPEC.md §templates/lead.md).
- `stage session` — A session that runs one stage skill to completion and writes that stage's lifecycle state, its stamp first; under a live lead it escalates to the lead instead of the user (lifecycle-kit/SPEC.md §The state machine).
- `hotfix session` — A session a lead dispatches for one ruled fix of an impacting failure, minimal and test-and-doc-complete in one commit, which is no stage session (lifecycle-kit/SPEC.md §templates/lead.md).
- `open grant` — The operator's authorization for a lead to open iterations, arriving on the consumer's bound channel and authorizing the number it states, else one (lifecycle-kit/SPEC.md §templates/lead.md).

The `supervisor` row is delegation-kit's: the one session dispatching agents, in any setting. `lead` is the lifecycle role a supervisor takes when it runs iterations, and the row's wording keeps the two apart without retiring either.

### (2) The open sense is spelled `open grant` where it is meant {mechanical}

- **The template.** lifecycle-kit/templates/lead.md §Opening an iteration, the cardinality paragraph, reads "An open grant authorizes a stated number of opens, and absent a stated number it authorizes one." and "The bound is a property of the open grant" (**Not yet applied**). The `open-authorization-channel` slot's placeholder reads "the cardinality one open grant on that channel carries". §Closing an iteration reads "the open grant that authorized this iteration is spent, and a further open takes a fresh open grant the lead does not hold."
- **The SPEC roster.** lifecycle-kit/SPEC.md §templates/lead.md, the `open-authorization-channel` slot bullet, reads "the one channel an open grant arrives on".
- **The binding.** `.claude/commands/lead.md`, the **open-authorization-channel** binding, reads "Typing `/lead` here *is* the operator's open grant".

The template's other bare uses, a grant naming a stop and a claim's spent grant, are the iteration-scoped sense and stay as written; qualifying every bare use is `domain-term-qualify`'s sweep, not this unit's.

## Producers and consumers

- **The rows.** Producer: the lexicon file, kit data. Consumers: an adopter reading it as a tool lexicon or as the glossary docs/domain-model.md links, and `check-tree-terms`, which holds the file's grammar and agreement.
- **The spelling.** Producer: the lead template and its slot roster. Consumers: a consumer's lead binding filling the slot, and the lead reading what it holds.

## Existing sections updated

- `gate-sdk/templates/lexicon.list` — the four rows (delta 1).
- `lifecycle-kit/templates/lead.md` — §Opening an iteration's cardinality paragraph and slot placeholder, §Closing an iteration's spent-grant sentence (delta 2).
- `lifecycle-kit/SPEC.md` — §templates/lead.md's `open-authorization-channel` slot bullet (delta 2).
- `docs/lifecycle-kit/SPEC.md` — the mirror, regenerated (delta 2).
- `.claude/commands/lead.md` — the open-authorization-channel binding (delta 2).

Probe for the roster: `git grep -n "grant"` over `lifecycle-kit/templates/lead.md`, `lifecycle-kit/SPEC.md` §templates/lead.md and `.claude/commands/lead.md`, each hit read for its sense; and `git grep -n "^lead\|^stage session\|^hotfix session"` over the lexicon, which found none.

## Retired spellings

- None — the bare word keeps its iteration-scoped sense, so no spelling leaves the tree.

## Definition of Done

- The lexicon carries the four rows, and `check-tree-terms` reads it clean.
- The open sense reads `open grant` at the four sites delta 2 names, and every remaining bare use is the iteration-scoped sense.
- The battery and gate-sdk's and lifecycle-kit's fixture suites are green.
