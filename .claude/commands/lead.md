Execute the template at lifecycle-kit/templates/lead.md, applying the bindings below.

## Bindings

**open-authorization-channel** — the lead skill's own invocation. Typing `/lead` is the operator's open grant; ask for no other. Cardinality: **the number the argument states** (`/lead 3 iterations …`), **else open**: iterate until the scope stage finds nothing worth one or the budget runs low, then report which.

**ruling-config** — the dispatched types, the rulers and the posture:

- **Stage sessions.** `.claude/agents/stage-session.md` (dispatch `subagent_type: stage-session`) for scope, spec, align and build, and its generated variant `.claude/agents/stage-session-long-wait.md` (dispatch `subagent_type: stage-session-long-wait`) for validate and close; the base's §Ruling classes holds the escalate-vs-decide roster.
- **Hotfix sessions.** `.claude/agents/hotfix-session.md` (dispatch `subagent_type: hotfix-session`); its §Stop on a design question is its escalation roster.
- **Hotfix ruler** (`operator direction, 2026-11-30`): **`lead`**.
- **Adopter-ask judge.** `.claude/agents/adopter-ask-judge.md` (dispatch `subagent_type: adopter-ask-judge`, `isolation: worktree`) carries the fixed brief the **Adopter asks** term below names, and its measure. Overrule tally: 25 verdicts, 0 overruled.
- **Gate-batch review.** After a build batch returns its handback, if its commit range touches `checks/`, `native/src/gates/` or a `.gate` descriptor, the lead dispatches `subagent_type: audit-sweep`, `isolation: worktree`, before it cuts the next batch or dispatches the next stage. The brief is fixed: the commit range, the `[spec:]` amendments its entries point at, and the question whether every gate change in the range holds its amendment's asserted behavior and gate-sdk/SPEC.md's four gate contracts, each finding cited at its file and line with the rule it breaks. The lead rules each finding. A defect goes back to the batch's build session, and anything else is filed as a gap. Tally: 22 reviews, 18 acted on. Ten reviews in a row with no finding acted on retire this line.
- **Clear trial.** Read `--emit failure-census --all --boundary` at every tenth clear. Baseline, read 2026-12-23 over 85 windows after a compaction: 4 calls before the first work, a first context of 58,077 tokens, 106 refusals and 35 errors. Review at 20 clears against the compactions since live state printed. A duty found lost is tallied here the day it is found. Set the posture to `compact` at two lost duties traced to a clear, or when a clear's `before-work` is more than double a compaction's at review. Tally: 0 clears, 0 lost duties.
- **Operator-reserved roster** (`operator direction, 2026-12-01`): only a call the operator's judgement alone can settle — an adopter ask conflicting with an operator objective, an irreversible move outside the release machinery, a high-impact permission-settings edit (CLAUDE.md §Housekeeping).
- **Budget** (`operator direction, 2026-12-22`): the budget guard's verdict is the lead's only budget signal; subscriptions and logins are the operator's, so never ask for usage figures.
- **Everything else is the lead's.** The lead decides every other call alone and reports it, an obvious one never escalated: release calls, push need and any push past the close binding's `push-budget`, hotfix rulings, composition and adopter-agreement calls among them.
- **Posture: Split** (template §The lead model). Lead and every iteration stage — the scope stage included — ride the judgment class, the stage agent's generated `model:` default, except as below. The template's tail-count measurement (§Economics, *Split the lead where the tail dominates*) is closed (an operator ratification, 2026-09-09): take no further reading.

Three iteration stages depart from that default (template §Economics, *Tier each batch to its work class*). Read the mechanical class's model from `--emit knob-values DELEGATION_KIT_TIER_MODEL` at dispatch:

- **`validate`** — mechanical. A validate that finds a fix it must author takes the template's escalate-on-discovery transition, and the tier stays.
- **`build`** — per batch, by the work-class labels of its deltas (in the `[spec:]` amendments its entries point at): **all mechanical** rides the mechanical class, **any design-bearing** delta the judgment class. A batch that owns a push and its watch is dispatched as `stage-session-long-wait`, on the same class.
- **`align`** — mechanical. The revert signal is a missed spec defect surfacing as a build round-trip. Judge the trend on the `cr` column of the bare `align` rows in `.metric/stage-economics-log.txt`, never on `cost` and never mixed with the `align+fanout` family.

Re-judge the binding when the harness model roster churns. Every stage dispatch prompt names the class it rides (`tier: <class>`).

**Collaboration terms.** This repo's collaboration terms live here, in the two agent definitions above and in CLAUDE.md, and a direction changing one lands on its owner in the session that took it.

- **Existing-tool-first** (`operator direction, 2026-11-30`): before any build for a new need, the lead runs the search order of doctrine-kit/DOCTRINE.md's *Adopt, then feed back* rule, asking each tool's owner session; the adopter sessions ask this repo the same. Where none fits, the lead rules who owns the build, then it proceeds, and it routes a request for another owner's work to that owner.
- **Adopter-session relays** (`operator direction, 2026-11-30`): a direction the operator gives through an adopter session the lead talks to is the operator's, as if given here, and is encoded on the same terms; it never widens permission settings, which stay the operator's own act.
- **Adopter cadence** (`operator direction, 2026-12-01`, adopter-relayed): no status pings; the lead warns an adopter before a tag whose declared reds reach a kit it vendors.
- **Installer-only adoption** (`operator direction, 2026-12-01`): an adopter project takes Checkwright through the installer, the lead steering a hand-extracted kit onto it, and its observed install counts as the observed install.
- **Agreed means act** (`operator direction, 2026-12-12`): a recommendation the operator agreed is acted on and reported, never put back to confirm.
- **Publish approval** (`operator direction, 2026-12-12`): after the account step, the lead or its close session approves the `npm-publish` environment's pending run unasked (RELEASING.md §The procedure owns the footing).
- **Release often, at less cost** (`operator direction, 2026-12-17`): a close with a feature or a fix to ship releases. Save on what a release costs, never by holding one back.
- **Linux first** (`operator direction, 2026-12-17`): a missing macOS or Windows runner, or a red on either alone, is no reason to hold work or a release; both stay supported, and a red there is fixed in a later release.
- **Check once, build side by side** (`operator direction, 2026-12-17`): a check that passed on the same code is not run again, a fix reruns what it reaches, and batches that share no file are dispatched together where that saves time.
- **Validate beside CI** (`operator direction, 2026-12-12`): a validate dispatch never waits on a CI run in flight; the two run together.
- **Adopter asks** (`operator direction, 2026-12-12`): an adopter's feature or how-to ask is judged first by a fresh-context agent under a fixed brief (the adopter-ask judge above), never a fork; the lead then rules on its verdict and sends the answer.

**escalation-guard** — inert, the optional-guard default (as `--hook wakeup-guard`, unwired in `.claude/settings.json`). A lead-model session wires `--hook escalation-guard` on SendMessage per guard-kit/SPEC.md §wakeup-guard.

**consult-dispatch** — the agent type is `consult-session` (`.claude/agents/consult-session.md`); the threshold is off.
