# SPEC amendment — a verdict-bearing judgement runs in a clean context

A loaded skill re-attaches after every compaction and never unloads, so a long session judges with every skill it has loaded still resident, and a judgement made in a crowded context, beside the session's own view of the answer, is weaker than one made in a context holding only its brief. *Load-trigger residency* governs what stays resident in the always-loaded file and says nothing of what a loaded skill keeps resident in the session. This amendment widens that rule to name the judgement classes that move into a clean-context agent type, gives delegation-kit's agent-execution template the instruction that writes one, lands this repo's first instance, and audits this repo's lead-loaded skills against the rule.

**Widening, not a new rule (stage decision, not a ruling).** The entry's own bound is *extend before adding*, and the widened subject is residency, the rule's own: a skill a trigger loaded is resident from then on, and the judgement class is what pays for it. A new rule would state residency twice.

## What changes

### (1) *Load-trigger residency* names the judgement classes a clean-context agent type takes {design-bearing} {user-facing: the entry's deliverable, kept by the lead's unit-set ruling of 2026-12-14 in the set record}

Replacement for doctrine-kit/DOCTRINE.md rule 6 (*Load-trigger residency*), its statement paragraph (**Not yet applied**):

> **Load-trigger residency.** The always-loaded file earns a rule only when no stage, skill, or tool-call trigger exists to load it; anything a trigger can pull lives in its owned doc behind that trigger. A loaded skill is resident too: it re-attaches after every compaction and never unloads. So a judgement class moves into a clean-context agent type when it is **verdict-bearing** (others act on its result), **briefable** (its inputs are nameable without the conversation's state), **anchor-prone** (the session holds a view of the answer, or a crowded context) and **heavy or recurring** (its procedure would otherwise stay resident). It stays inline when it needs live state no brief carries, is a short lookup, or is a one-shot procedure smaller than its brief. A type is bounded like any mechanism: a gate that decides the class outranks it (*Enforcement-first*), extending a type outranks adding one, a named trigger fires each dispatch, and each type names its measure and the result that retires it (*Name the revert signal first*). Repeated correction of one class is one trigger to write a type, never the only one. *Under agent work:* always-loaded context is the scarcest budget; a rule that a stage or a tool call would load anyway costs nothing to defer and everything to keep resident. And a session judges with all it loaded on the way to the question and with the answer it already leans to, where a clean context holds only the brief. *Enforced by:* the stage/skill load-triggers in [lifecycle-kit/SPEC.md](../lifecycle-kit/SPEC.md) and the tool-call hook seam in [guard-kit/SPEC.md](../guard-kit/SPEC.md), which give every triggered rule a home that loads on demand. Whether a judgement class meets the four tests is judgment; [delegation-kit/templates/agent-execution.md](../delegation-kit/templates/agent-execution.md) carries the instruction that writes a type.

**Inferred, cannot run before build:** that a crowded context judges worse — the measure the rule names is a correction count over about twenty judged items, and it exists only once a type ships and its verdicts are ruled on.

Replacement for rule 6's trailer (**Not yet applied**):

> *Digest:* resident only when no stage, skill, or tool loads it; a verdict-bearing judgement runs in a clean-context agent type.

### (2) The always-loaded line follows {mechanical} {user-facing: as delta 1}

`--install-doctrine` re-run rewrites the bullet; the always-loaded file's delta is **one line changed, none added or removed**: `CLAUDE.md`'s *Load-trigger residency* bullet gains `; a verdict-bearing judgement runs in a clean-context agent type`. The line grows, so the landing commit carries the ceiling `--emit always-loaded --ceiling` prints (`check-surface-ratchet`).

### (3) agent-execution writes the type {design-bearing}

delegation-kit/templates/agent-execution.md gains one bullet after **Match the dispatched model and effort to the unit's shape.** (**Not yet applied**):

> - **A verdict-bearing judgement class gets an agent type, not a skill.** Where a judgement class you run meets the four tests doctrine-kit/DOCTRINE.md's *Load-trigger residency* names, write it a tracked agent-type definition rather than loading its procedure into your session: the fixed brief — the inputs it is handed, the verdict's shape, what it reads beyond them — the trigger that dispatches it, and the measure with the result that retires it. Dispatch it fresh, never as a fork (the fork rule above). Hand it the inputs its brief names and never your own reading of the answer, which is the anchor the type exists to remove.

delegation-kit/SPEC.md names no rule list this bullet joins: §The delegation model's list is the dispatch-shape rules (a fork, a read-only claim, a child's upward route), which a bullet choosing an agent type is not, and the template's rules are cited by the `the template's **<name>** rule` grammar only where a SPEC passage depends on one (§One template, a resident pointer). So the SPEC takes no edit, and the bullet restates none of the four tests (Content-tiering: the doctrine owns them).

### (4) The first instance: the lead binding's adopter-ask judge {design-bearing}

This repo's lead binding judges an adopter's feature or how-to ask first by a fresh-context agent under a fixed brief (`.claude/commands/lead.md`, the **Adopter asks** direction), and the brief lives nowhere tracked. A tracked agent type `.claude/agents/adopter-ask-judge.md` carries it, with the frontmatter the repo's other types carry (`check-agent-tier-explicit` holds its `tier:`, judgment). Its brief names the inputs (the ask verbatim, the owning kit's SPEC section, the queue's and the disposed-findings record's owner lookup), the verdict shape (accept, accept-reshaped with the reshaped contract, decline with grounds, or already-served with the how-to answer), and the measure: the lead's overrule count over the first twenty verdicts, the type retiring to the lead's inline judgement if the lead overrules more than five. The **Adopter asks** direction's mechanism clause names the type; the direction itself is unchanged.

### (5) The lead-loaded skills audited as move candidates {design-bearing}

Each skill binding a lead session loads (`.claude/commands/`, the ones `lifecycle-kit/templates/lead.md` and this repo's lead binding invoke or point a lead at) is judged against delta 1's four tests. The audit reads and files and edits nothing (*A cadence sweeps for what units left behind*): each move candidate is filed with `--emit file-gap` as a costed gap naming the class and the four tests' readings, and each keep is named with its failed test in the build commit's body.

## Producers and consumers

- **Producers:** doctrine-kit/DOCTRINE.md rule 6 and its trailer; the agent-execution bullet; the adopter-ask-judge type.
- **Consumers:** `--install-doctrine` and `check-doctrine-registration` (the digest); every session reading the doctrine; a dispatching session loading `/agent-execution`; this repo's lead, which dispatches the adopter-ask judge; the close drain, which reads the gaps delta 5 files.
- **Release surface:** an adopter re-vendoring meets one changed digest line and one added template bullet; the release note names both with the `--install-doctrine` probe.

## Existing sections updated

The roster is from `git grep -n "Load-trigger residency"` and `git grep -n "fixed brief"` over the tree at the spec stage's entry, dated release posts and the queue excluded.

- `doctrine-kit/DOCTRINE.md` rule 6 — delta 1.
- `CLAUDE.md` doctrine block — delta 2, by `--install-doctrine`.
- `.workflow/surface-ceiling.txt` — delta 2, the growth's ceiling.
- `delegation-kit/templates/agent-execution.md` — delta 3.
- `.claude/agents/adopter-ask-judge.md` — delta 4, new: `tier: judgment`, its `model:` and `effort:` generated by `--emit agent-tiers --write` (check-agent-tier-explicit assertions A and B), and no ruling claim or unstamped direction in its text (the prose-surface and authority-claim globs both read `.claude/agents/*.md`).
- `scripts/delegation-config.knobs` — delta 4, a `DELEGATION_KIT_AGENT_CONTEXT[adopter-ask-judge]` row, which check-agent-tier-explicit's assertion C reds without; the type mutates nothing, so `DELEGATION_KIT_READONLY_TYPES` may name it, the build's call.
- The ceiling line and the projections the new agent file fans out to — delta 4: `.workflow/surface-ceiling.txt` gains its own line, and `docs/check-graph.html` regenerates.
- `.claude/commands/lead.md` — delta 4, the **Adopter asks** direction's mechanism clause.
- `docs/doctrine-kit/DOCTRINE.md` — deltas 1 and 2, by regenerating the mirror (docs/generated-projections.md).

## Retired spellings

- None — rule 6 is widened in place under its name, and every other name is new.

## Definition of Done

- [ ] Rule 6 and its trailer carry the replacement text, and every **Not yet applied** marker here is gone.
- [ ] `--install-doctrine` re-run, `CLAUDE.md`'s one line changed with its ceiling, and `check-doctrine-registration` green.
- [ ] The agent-execution bullet lands; `--install-delegation` re-run if delegation-kit/SPEC.md §Operative residency makes the bullet a clause.
- [ ] The adopter-ask-judge type lands and the lead binding names it.
- [ ] The lead-loaded skills audited: move candidates filed as gaps, keeps named in the commit body.
- [ ] Battery and suites — the full battery green and the doctrine-kit and delegation-kit fixture suites run.
- [ ] The entry moves to Done at a stage before the drain stage, in the build commit that lands the last item.
