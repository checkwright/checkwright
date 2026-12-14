# SPEC amendment — a direction lands under a stable name, attributed by origin

lifecycle-kit/SPEC.md §The steering vocabulary already requires a direction to land on the work surface it concerns, stamped `operator direction, <date>`. Landing is not the failure: adopters report directions already written yet re-stated after a cold start, because nothing names one so a session can find it again, and directions an agent proposed reading as the operator's own. This amendment is the rule and grammar slice: a doctrine rule, an origin field in the stamp, a named-entry shape on the binding surfaces with a gate holding both, and revisability that follows origin. The capture machinery is a later unit that reads this grammar; nothing here depends on it.

**A new methodology rule, not a widening (stage decision, not a ruling).** No existing rule's subject is a direction's durability: *Gap disposition* governs what a session defers, *Spec-over-precedent* what it reads as truth. The rule lands after *Artifact lifetime*, so with that amendment in the same batch the engineering-craft rules renumber by two in one pass.

**The grammar and the gate's kit (2026-12-14, lead ruling, escalated at spec):** a direction's name is the bold label of a named entry. The origin follows the date in the stamp, an unmarked stamp reads as suggested, and the gate is `check-direction-entries` in doctrine-kit. It is inert by default and has two knobs, assertions A to C, and the letter D reserved. check-authority-claim's arm B is untouched. The grounds: it is the only spelling that keeps every existing stamp parsing. A name inside the stamp would red arm B, and a trailing name field collides with the free-text tails stamps already carry. The two bound stamps outside a named entry are build obligations under delta 5, so the gate lands green when the binding arms.

## What changes

### (1) Doctrine rule *Direction durability* {design-bearing} {user-facing: the entry's deliverable, part 1, kept by the lead's unit-set ruling of 2026-12-14 in the set record}

doctrine-kit/DOCTRINE.md gains a methodology-maintenance rule after *Artifact lifetime* (**Not yet applied**):

> **Direction durability.** A direction lands on the surface that owns its subject under a short stable name, so a session after a cold start finds it by that name, and its stamp says where it came from: decided by an agent (a decision, unstamped), proposed by an agent and approved by the operator, or originated by the operator, suggested or enforced. Prefer an action-time guard, a gate or a required field to a prose line wherever one can hold the direction; prose is the fallback, never the first home. A direction private to one operator may live in an untracked local binding, which no gate reads. A later stage that finds better facts against a direction returns its revision to the direction's giver rather than applying it ([lifecycle-kit/SPEC.md](../lifecycle-kit/SPEC.md) §The steering vocabulary), and an enforced one only the operator revises. The revert signal is per failure class: a direction never written, written but not loaded, loaded but ignored, or misattributed. *Under agent work:* a session that lost its context re-asks what it cannot find by name, and an agent's own proposal, once agreed, reads back as the operator's instruction unless its stamp says otherwise. *Enforced by:* `check-direction-entries` ([doctrine-kit/SPEC.md](SPEC.md) §check-direction-entries) holds the named-entry shape, the stamp grammar and name uniqueness on the surfaces a consumer binds; whether a direction landed at all, or on the right surface, is judgment.
>
> *Digest:* a direction lands on its owner surface under a stable name, stamped by origin; a later revision returns to its giver.

The always-loaded delta is **one bullet added** after *Artifact lifetime*'s, by `--install-doctrine`: `- **Direction durability** — a direction lands on its owner surface under a stable name, stamped by origin; a later revision returns to its giver.` The growth commits the ceiling `--emit always-loaded --ceiling` prints. Every engineering-craft rule renumbers by one; the by-number citation probe (`git grep -nE "(rule|Rule|rules) (1[6-9]|[2-4][0-9])\b"`, dated posts and the queue excluded) finds only canon-kit's renumber-non-target text and rule 4's example, so no live citation moves.

### (2) The stamp's origin field {design-bearing} {user-facing: the entry's deliverable, part 1, spelled by the lead ruling of 2026-12-14 recorded above}

lifecycle-kit/SPEC.md §The steering vocabulary, the **Direction** bullet's stamp sentence, replacement (**Not yet applied**):

> … stated as `operator direction, <date>`, followed by its origin where the operator did not originate it as a suggestion: `, enforced` for one the operator holds against revision, and `, on <role> proposal` for one an agent of that role proposed and the operator approved, `<role>` one word (`lead`, `spec`, `consult`). An unmarked stamp reads as suggested, so every stamp written before the field keeps its meaning. `, on consult advice` is the advice origin and stays as **Advice** states it. Any further comma-separated note after the origin is free text.

The closing paragraph's sentence "So no who-when-channel stamp is written beside content" takes no edit: the stamp already carried a date and `, on consult advice` before this field, and the origin names a class of giver, a role and never a person, a session or a channel, so the sentence's reading is unchanged.

The origin set is closed and the role is open, since a role is the consumer's stage and agent vocabulary. An agent's own call is a **Decision** and stays unstamped, as that bullet states.

### (3) Revisability follows origin, returned to the giver {design-bearing} {user-facing: the entry's deliverable, part 7, with `direction-revision-return` joined by the lead's ruling at scope}

The **Direction** bullet's last sentence, replacement (**Not yet applied**):

> A later scoping or authoring stage that holds better facts returns its revision to the direction's giver, who revises the direction or keeps it, and a direction stamped `enforced` only the operator revises; that the giver can revise it is what separates it from a ruling and why it never enters the ruling record.

The **Decision** bullet gains: "A later stage may revise a decision on better facts, landing the revision as its own decision." Delta 1's handback clause points at this section and restates none of it.

gate-sdk/templates/lexicon.list's `direction` row, replacement (**Not yet applied**): `An operator answer given in a session, whose revision a later stage returns to its giver (lifecycle-kit/SPEC.md §The steering vocabulary).`

### (4) `check-direction-entries` {design-bearing} {user-facing: the lead ruling of 2026-12-14 recorded above}

A doctrine-kit gate, born native: a module in the crate, `doctrine-kit/checks/check-direction-entries.gate`, a `good/`+`bad/` pair, and a new `## check-direction-entries` section in doctrine-kit/SPEC.md (**Not yet applied**):

> Invariant: on each surface `DOCTRINE_KIT_DIRECTION_GLOBS` names, every direction stamp sits in a named entry, parses, and names a direction no other entry names.
>
> **A named entry** is a list item whose text opens with a bold label and then the stamp in parentheses: `- **<name>** (<stamp>): <text>`, the stamp optionally in a code span. The label is the direction's name, compared ASCII-case-folded with surrounding whitespace trimmed. **A stamp** is a `DOCTRINE_KIT_DIRECTION_CLASS_RE` match followed by `, <YYYY-MM-DD>`, then zero or more `, <field>`.
>
> - **A — a stamp outside a named entry.** Red where a class match on a bound surface is not in a named entry's parenthesised stamp.
> - **B — a stamp that does not parse.** Red where the date is not a calendar date, where a field opening `on ` and closing ` proposal` is not `on <one word> proposal`, where a field is spelled `enforced` anywhere but first, or where two origin fields appear.
> - **C — a name two entries share.** Red on the second and later entries carrying a name, across every bound surface, each finding naming the first.
> - The letter **D** is reserved for the capture log's contradiction assertion, which reads the name as its join key.
>
> **Both knobs default empty, so the gate is clean and inert** (gate-sdk/SPEC.md §The provenance seam): the class spelling is the consumer's authority vocabulary, and which surfaces are bindings is a fact about its tree. doctrine-kit reads no lifecycle-kit knob, so a consumer running both binds the class spelling in each kit, the way `check-authority-claim` and this gate each own their pattern. A bound class pattern with an empty globs knob, or the reverse, exits 2 naming both. An unreadable bound file and a pattern that does not compile exit 3.
>
> **Honest limits.** A direction stated without a stamp is invisible, as is one on an unbound surface or in the untracked local binding the rule allows. The name's shortness and stability are judgment. The gate holds the shape, never that the stamp is true: a decision spelled as a direction passes, the residue `check-authority-claim`'s arm B also leaves. Fenced blocks and code spans outside an entry's stamp are held out, on check-authority-claim's reading.
>
> Tier `precommit`; the `# graph:` manifest couples both knobs and declares the globs knob's walk. The arms carry `assertion A:` through `assertion C:` markers for `check-gate-assertions`.

doctrine-kit/SPEC.md §Knob defaults, the prose list of the kit's knobs, gains the two entries: `DOCTRINE_KIT_DIRECTION_GLOBS`, indexed, default empty; `DOCTRINE_KIT_DIRECTION_CLASS_RE`, indexed, default empty. §Layout and configuration is prose with no knob rows and takes no edit. `native/src/knobs/doctrine_kit.rs` gains the two indexed rows, and the kit reads them from an optional `scripts/doctrine-config.knobs` (`<gates-dir>/<stem>-config.knobs`), which this tree does not yet carry, so delta 5 creates it.

Probed at spec over this repo's bound surfaces (`git grep -n -iE "operator('s)? directions?, [0-9]{4}-" -- CLAUDE.md .claude/commands .claude/agents`): 14 stamps, every named label distinct, and three stamps the grammar refuses: two outside a named entry — `.claude/commands/close.md`'s dormancy clause on the elapsed-time limb and `.claude/commands/lead.md`'s hotfix-ruler binding — and one inside a named entry whose parenthesis carries more than the stamp, `.claude/commands/close.md`'s **An adopter's need, by lead decision** entry, whose stamp runs `<date>: "<quote>"` and whose entry closes `) —` where the shape is `):`, which assertion B's date parse and the entry shape both refuse. Delta 5 gives each its fix.

### (5) This repo binds the gate {mechanical}

`scripts/gates.list` registers `check-direction-entries`; a doctrine-kit knob file binds `DOCTRINE_KIT_DIRECTION_CLASS_RE[] = operator('s)? directions?`, the spelling `LIFECYCLE_KIT_STAMPED_CLASS_RE` binds, and `DOCTRINE_KIT_DIRECTION_GLOBS[]` to `CLAUDE.md`, `.claude/commands/*.md` and `.claude/agents/*.md`. `TASK-QUEUE.md`, the knob files and the capture records stay out: a stamp there records a filing's provenance, not a standing direction. The three stamps the probe under delta 4 refuses are fixed in the landing commit: the two outside a named entry each move into one, and the quote in `.claude/commands/close.md`'s **An adopter's need, by lead decision** entry leaves the parenthesis, so the entry reads `(`operator direction, 2026-11-29`): "<quote>" — <text>` with the stamp alone in the parentheses and the `):` shape. The quote stays verbatim.

## Producers and consumers

- **Producers:** the doctrine rule and its digest; the steering vocabulary's stamp and revisability text; `check-direction-entries`; the consumer's bound surfaces.
- **Consumers:** every session reading a binding; the lead and stage sessions that land and revise directions; `check-doctrine-registration` and `--install-doctrine`; the later capture unit, which reads the origin set and the name as its join key.
- **Release surface:** an adopter re-vendoring meets one new rule and digest line, a widened stamp whose old spelling keeps its meaning, and a gate inert until bound; the release note names the binding probe.

## Existing sections updated

The roster is from `git grep -n -iE "may revise|on better facts"` and `git grep -n "operator direction, <date>"` at the spec stage's entry, dated release posts, amendments and the queue excluded.

- `doctrine-kit/DOCTRINE.md` — delta 1.
- `CLAUDE.md` — delta 1, by `--install-doctrine`.
- `.workflow/surface-ceiling.txt` — delta 1.
- `lifecycle-kit/SPEC.md` §The steering vocabulary — deltas 2 and 3.
- `gate-sdk/templates/lexicon.list` — delta 3.
- `doctrine-kit/SPEC.md` — delta 4, the new section and §Knob defaults.
- `doctrine-kit/checks/check-direction-entries.gate` — delta 4, new.
- `native/src/gates/` — delta 4, the new module and its registration in `mod.rs`.
- `native/src/knobs/doctrine_kit.rs` — delta 4, the two indexed rows.
- `doctrine-kit/gate-tests/check-direction-entries/` — delta 4, the `good/`+`bad/` pair, new.
- `scripts/gates.list` — delta 5.
- `scripts/doctrine-config.knobs` — delta 5, new.
- `.claude/commands/close.md` — delta 5, the elapsed-time limb's dormancy stamp and the quote in the **An adopter's need, by lead decision** entry.
- `.claude/commands/lead.md` — delta 5, the hotfix-ruler stamp.
- The projections a new gate fans out to (docs/projection-fan-outs.md), by their regen commands: `docs/check-graph.html`, `docs/enforcement.md`, `docs/value.md`, `docs/llms-full.txt`, the doctrine-kit README roster and its smoke, and the ceiling file for every governed surface delta 5 grows. The landing of `check-authority-claim` is the model for the set.
- `docs/lifecycle-kit/SPEC.md` — deltas 2 and 3, by regenerating the mirror.
- `docs/doctrine-kit/DOCTRINE.md` — delta 1, by regenerating the mirror.
- `docs/doctrine-kit/SPEC.md` — delta 4, by regenerating the mirror.

## Retired spellings

- `A later scoping or authoring stage may revise it on better facts` — delta 3.
- `which a later stage may revise on better facts` — delta 3.

## Definition of Done

- [ ] The rule, the stamp and revisability text, the lexicon row and the gate section carry the replacement text, and every **Not yet applied** marker here is gone.
- [ ] `--install-doctrine` re-run, `CLAUDE.md`'s one bullet added with its ceiling, and `check-doctrine-registration` green.
- [ ] `check-direction-entries` lands with its fixture pair, registered and bound here, green on this tree.
- [ ] Battery and suites — the full battery green and the doctrine-kit and lifecycle-kit fixture suites run.
- [ ] The entry moves to Done at a stage before the drain stage, in the build commit that lands the last item.
