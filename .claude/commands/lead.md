Execute the template at lifecycle-kit/templates/lead.md, applying the bindings below.

## Bindings

**open-authorization-channel** — the lead skill's own invocation. Typing `/lead` here *is* the operator's open grant; no separate act is looked for and none is asked for. Cardinality: **the number the argument states** (`/lead 3 iterations …`), **else open**: iterate until the scope stage finds nothing worth one or the budget runs low, then report which.

**ruling-config** — the dispatched types, the rulers and the posture:

- **Stage sessions.** `.claude/agents/stage-session.md` (dispatch `subagent_type: stage-session`) for scope, spec, align and build, and its generated variant `.claude/agents/stage-session-long-wait.md` (dispatch `subagent_type: stage-session-long-wait`) for validate and close; the base's §Ruling classes holds the escalate-vs-decide roster.
- **Hotfix sessions.** `.claude/agents/hotfix-session.md` (dispatch `subagent_type: hotfix-session`); its §Stop on a design question is its escalation roster.
- **Hotfix ruler** (`operator direction, 2026-11-30`): **`lead`**.
- **Adopter-ask judge.** `.claude/agents/adopter-ask-judge.md` (dispatch `subagent_type: adopter-ask-judge`, `isolation: worktree`) carries the fixed brief the **Adopter asks** term below names, and its measure. Overrule tally: 2 verdicts, 0 overruled — the first two dispatched as `audit-sweep` under a hand-written fixed brief.
- **Operator-reserved roster** (`operator direction, 2026-12-01`): only a call the operator's judgement alone can settle — an adopter ask conflicting with an operator objective, an irreversible move outside the release machinery, a high-impact permission-settings edit (CLAUDE.md §Housekeeping).
- **Everything else is the lead's.** The lead decides every other call alone and reports it, an obvious one never escalated: release calls, push need and any push past the close binding's `push-budget`, hotfix rulings, composition and adopter-agreement calls among them.
- **Posture: Split** (template §The lead model). Lead and every iteration stage — the scope stage included — ride the judgment class, the stage agent's generated `model:` default, so no iteration stage inherits the dispatcher's tier. The template's tail-count measurement (§Economics, *Split the lead where the tail dominates*) is closed with the judgment tier confirmed (an operator ratification, 2026-09-09), so the split here is by session, not by tier, and the `supervision` row is its receipt.

Three iteration stages depart from the judgment-class default by the template §Economics "Tier each batch to its work class" rule, each reading the mechanical class's model from `--emit knob-values DELEGATION_KIT_TIER_MODEL` at dispatch:

- **`validate`** — the lead dispatches it on the mechanical class's model. validate is priced as *mechanical oracle-running* (run the battery, report), so the iteration stage collapses to a single stage-uniform-mechanical default. That is the degenerate case of per-batch tiering, not a bound per-stage roster. A validate that finds a fix it must author takes the escalate-on-discovery transition (template §Economics, *Tier each batch*), and the tier stays.
- **`build`** — tiered **per batch**, not stage-uniform. The lead reads the work-class labels of a batch's deltas (via the `[spec:]` amendments its entries point at) and dispatches a batch whose deltas are **all mechanical** on the mechanical class's model, leaving a batch carrying **any design-bearing** delta on the judgment-class default. build is the divergent case the per-stage rule could not express — the template §Economics "Tier each batch" rule owns the worked example. A batch that owns a push and its watch is dispatched as `stage-session-long-wait`, on the class its deltas tier it to, since its CI wait outlasts the five-minute cache.
- **`align`** — the lead dispatches it on the mechanical class's model, on the same stage-uniform reading `validate` takes. align's work class is *verification against an already-authored contract*: it audits the tree and the spec against each other and reports divergence, rather than generating the contract, which is `spec`'s work. That reading is what tiers it — the measured spend only says the tier is worth re-judging, never which way. The revert signal is a missed spec defect surfacing as a build round-trip. The trend is judged on the `cr` column of the bare `align` rows in `.metric/stage-economics-log.txt`, never on `cost` and never mixed with the `align+fanout` family.

The scope, `spec` and close stages stay on the judgment class, their generative and verificational judgment being what justifies the tier. Re-judge the binding when the harness model roster churns. Every stage dispatch prompt names the class it rides (`tier: <class>`), since the class varies by batch.

**Collaboration terms.** This repo's collaboration terms live here, in the two agent definitions above and in CLAUDE.md, and a direction changing one lands on its owner in the session that took it.

- **Existing-tool-first** (`operator direction, 2026-11-30`): before any build for a new need, the lead runs the search order of doctrine-kit/DOCTRINE.md's *Adopt, then feed back* rule, asking each tool's owner session; the adopter sessions ask this repo the same. Where none fits, the lead rules who owns the build, then it proceeds, and it routes a request for another owner's work to that owner.
- **Adopter-session relays** (`operator direction, 2026-11-30`): a direction the operator gives through an adopter session the lead talks to is the operator's, as if given here, and is encoded on the same terms; it never widens permission settings, which stay the operator's own act.
- **Adopter cadence** (`operator direction, 2026-12-01`, adopter-relayed): no status pings; the lead warns an adopter before a tag whose declared reds reach a kit it vendors.
- **Installer-only adoption** (`operator direction, 2026-12-01`): an adopter project takes Checkwright through the installer, the lead steering a hand-extracted kit onto it, and its observed install counts as the observed install.
- **Agreed means act** (`operator direction, 2026-12-12`): a recommendation the operator agreed is acted on and reported, never put back to confirm.
- **Publish approval** (`operator direction, 2026-12-12`): after the account step, the lead or its close session approves the `npm-publish` environment's pending run unasked (RELEASING.md §The procedure owns the footing).
- **Batch more, release less** (`operator direction, 2026-12-12`): where a call is the lead's, a larger batch beats an extra iteration and a deferred release an early one.
- **Validate beside CI** (`operator direction, 2026-12-12`): a validate dispatch never waits on a CI run in flight; the two run together.
- **Adopter asks** (`operator direction, 2026-12-12`): an adopter's feature or how-to ask is judged first by a fresh-context agent under a fixed brief (the adopter-ask judge above), never a fork; the lead then rules on its verdict and sends the answer.

**escalation-guard** — inert, the optional-guard default (as `--hook wakeup-guard`, unwired in `.claude/settings.json`). A lead-model session wires `--hook escalation-guard` on SendMessage per guard-kit/SPEC.md §wakeup-guard.

**consult-dispatch** — the agent type is `consult-session` (`.claude/agents/consult-session.md`); the threshold is off.
