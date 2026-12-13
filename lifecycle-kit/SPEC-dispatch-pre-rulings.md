# SPEC amendment — a stage dispatch carries the lead's pre-rulings

Under a live lead, scope, spec and align have each paused once per iteration for a lead answer and then resumed, and each resume re-reads the session's whole context. Most of those questions fell into classes the lead could foresee at dispatch time: a push need inside the budget already granted, a name the amendment leaves open, an envelope call the lead had already ruled. lifecycle-kit/templates/lead.md has the lead answer a question only after a stage has asked it, so a question the lead already holds the answer to still costs a pause and a resume. This amendment has the dispatch prompt carry those answers ahead of time, as **pre-rulings**, and has the stage escalate only what no pre-ruling covers. The measure is resumes per stage per iteration, which the lead counts in its journal and states when it closes.

## What changes

### (1) The dispatch carries pre-rulings, each with its class and its condition {design-bearing}

lifecycle-kit/templates/lead.md §The escalation protocol gains a paragraph after the routing paragraph (**Not yet applied**):

> **A stage dispatch carries the answers you already hold.** Before you dispatch a stage, read what the stage's contract will ask: the set record's lines, the answers you relayed to an earlier stage this iteration, the grants you hold, and the classes your ruling-config leaves to you. Put each answer the stage would otherwise ask for into the dispatch prompt as a **pre-ruling**: the question class, the condition it answers under, the answer, and its class, a direction, a decision or a grant, as a relay names one. A pre-ruling is only an answer you could give alone at the moment it is asked, so it never carries what the operator must answer: an open, a unit set the operator rules, a recorded ruling's reversal, a question an operator-reserved roster keeps. A question outside every pre-ruling's condition escalates as before. Pre-rulings ride the dispatch prompt, which carries what varies per dispatch, not the agent definition.

The template's policy-is-config rule already sends per-dispatch content to the prompt, so no new slot is minted.

### (2) A stage applies a covering pre-ruling and lands it with its class {design-bearing}

lifecycle-kit/SPEC.md §templates/lead.md gains, after the paragraph on the split posture's routing (**Not yet applied**):

> **A pre-ruling is a relayed answer delivered before its question.** The stage session applies one whose condition holds, landing it in the governed surface the answer belongs to with the class it names, as it lands a relayed answer, and escalates a question no pre-ruling's condition covers. A pre-ruling whose condition the session finds false is no answer: the question escalates with the finding as its evidence. The ground is the cost asymmetry the lead exists for: a resume re-reads the session's context, and an answer that was derivable at dispatch time should not cost one.

The consumer's stage-session definition states the consuming half. In this tree, `.claude/agents/stage-session.md` §Ruling classes gains, after its decide-alone list (**Not yet applied**):

> **A pre-ruling your dispatch carries answers its question.** Apply one whose condition holds and land it with the class it names before you act on it. Escalate a question none covers, and one whose condition you find false, with the finding as evidence.

### (3) The lead counts resumes per stage and states them at close {mechanical}

lifecycle-kit/templates/lead.md §Economics, the journal bullet, adds the count of the stage's resumes to what each completion entry records. §Closing an iteration's report adds resumes per stage among what it states (**Not yet applied**). The count needs no meter: the lead sends every resume, so the journal entry it writes at the completion it already blocks on holds it.

## Producers and consumers

- **Pre-rulings.** Producer: the lead, at each stage dispatch, from the set record, its own relays, its grants and its ruling-config. Consumer: the stage session, which applies or escalates against each condition and lands what it applies.
- **The resume count.** Producer: the lead's journal entry at each stage completion. Consumer: the lead's closing report, and the operator reading it to judge whether the pre-rulings pay.

## Existing sections updated

- `lifecycle-kit/templates/lead.md` — §The escalation protocol's new paragraph, §Economics' journal bullet, §Closing an iteration's report (deltas 1, 3).
- `lifecycle-kit/SPEC.md` — §templates/lead.md's pre-ruling paragraph (delta 2).
- `docs/lifecycle-kit/SPEC.md` — the mirror, regenerated (delta 2).
- `.claude/agents/stage-session.md` — §Ruling classes' consuming line (delta 2).
- `.claude/agents/stage-session-long-wait.md` — regenerated from its base by `--emit agent-tiers --write`, under the name the ci-wait-agent-variant unit gives it (delta 2).

Probe for the roster: `git grep -n "pre-ruling"` over the tracked tree, excluding the queue, found none; the escalation protocol's sections are the lead template's and its SPEC roster's, and the consuming half sits in each stage-session definition the consumer binds.

## Retired spellings

- None — the amendment adds a dispatch content class and retires no spelling.

## Definition of Done

- The lead template states pre-rulings and the resume count, and lifecycle-kit/SPEC.md states the consuming contract, its mirror regenerated.
- This tree's stage-session definition and its generated variant carry the consuming line, and `--emit agent-tiers` prints every definition current.
- The battery and lifecycle-kit's and delegation-kit's fixture suites are green.
