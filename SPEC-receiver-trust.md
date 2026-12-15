# SPEC amendment — the receiving half of a relayed dispatch, and a clause pointer rooted at the vendored kit

lifecycle-kit/SPEC.md §templates/lead.md says the consumer's agent definition carries the receiving half of relay-never-assert, and delegation-kit ships no clause for it, so each consumer writes its own. This amendment ships that half as a delegation-kit template rule and an opt-in clause. The clause is the first one authored after the pointer form is ruled, so the ruling comes first: every installed clause cites its own kit's files as `delegation-kit/…`, which resolves only where the kit sits at the repository root, and a tree vendoring kits under a prefix gets a pointer to a missing file.

**The pointer form (stage decision, not a ruling; the set record names the pointer form first).** A path rooted at the vendored kit, rendered by the adopt-arm contract, over the deliverable's two other forms. The published URL is refused: `GATE_SDK_SPEC_BASE_URL` is empty by default, meaning *resolve in the tree*, the contract's render refuses an empty token, and a template is no published page. A pointer-free clause is refused: §Operative residency's condition (c) is an adjacent citation, the pointer every later reader follows back to the owner. The rendered root keeps every rendering in this repo byte-identical, since the kits sit at its root, so no installed block and no parity fixture moves with the source.

**The receiving half's wording (stage decision).** Its three parts are the entry deliverable's, on Probe-before-assertion. A claim is probed where a cheap command in reach settles it and otherwise carried as inferred. A relayed mechanism is a proposal checked against its constraint. A relayed rule binds only where its owning surface names the receiver's role. The escalate-versus-decide roster stays the consumer's ruling-config slot (lifecycle-kit/SPEC.md §templates/lead.md), so the clause carries no roster.

## What changes

### (1) The adopt-arm contract's reserved kit-root token {design-bearing} {user-facing: the debt entry's deliverable, spec choosing the vendored-root form among the three it names}

gate-sdk/SPEC.md §The adopt-arm contract, the **Tokens are rendered, never hand-filled** bullet, gains after its first sentence (**Not yet applied**):

> One token is reserved and names no knob: `@KIT_ROOT@` renders the root the clause source was read from, spelled relative to the working directory with `/` separators, so a clause cites its own kit's files at any vendoring layout. A root outside the working directory renders as the kit's name, the layout `init` vendors, since a spelled path there would carry a machine's directory into a tracked target. A clause body spelling its own kit's name followed by `/` is a malformed clause source, refused at exit 3 naming the clause: a clause's pointer is rendered, never hand-rooted.

The bullet's honest limits gain (**Not yet applied**):

> A target outside the tree carries the root of the tree the arm ran in. A clause cites its own kit alone, since the reserved token names no other kit's root, and a literal path into another kit is not refused.

`native/src/adopt.rs`: `source` returns the root it resolved beside the text; `rendered` supplies `KIT_ROOT` as a value ahead of the declared tokens and refuses the hand-rooted spelling before rendering; `render` is unchanged, since the reserved value reaches it as one more pair. The arm and every parity gate call `rendered`, so they cannot disagree. Unit cases: a root under a prefix renders `<prefix>/<kit>`, a root outside the working directory renders the bare name, and a body spelling `<kit>/` is refused. The refusal reads each `## ` clause body and never the source file's first-line preamble, which names the kit's SPEC unrooted (probed at align: delegation-kit's and drift-kit's preambles each carry one `<kit>/SPEC.md`, outside every body). `native/src/emit/install_drift.rs`' unit case `the_shipped_capture_clause_renders_the_log_path_and_refuses_an_empty_one` renders the shipped clause with the log-path pair alone, and `render` refuses an undeclared token, so the case gains the `KIT_ROOT` pair once delta 2 puts the token in that clause. `check-delegation-clauses` and `check-drift-clauses` each couple `knob:GATE_SDK_KIT_DIRS` in their `.gate` descriptor, since a clause they hold now renders from it; `check-gate-sdk-clauses` does not, its one clause rendering from no kit root. The registry's knob declarations in `native/src/gates/mod.rs` already list the knob for all three, so only the descriptors and the projection they move change.

The two parity gates' SPEC sentences enumerating their couples gain the knob (**Not yet applied**). delegation-kit/SPEC.md §install-delegation, `check-delegation-clauses`' sentence, replacement: "`tier=precommit`; it couples `knob:DELEGATION_KIT_CLAUSE_TARGETS`, `knob:GATE_SDK_TMP_DIR` (the `resume-journal` and `producer-record` renderings read it), `knob:GATE_SDK_KIT_DIRS` (every pointer renders from the kit root) and the clause file." drift-kit/SPEC.md §install-drift, `check-drift-clauses`' sentence, replacement: "`tier=precommit`; it couples `knob:DRIFT_KIT_CLAUSE_TARGETS`, `knob:DRIFT_KIT_KNOWLEDGE_LOG`, `knob:GATE_SDK_KIT_DIRS` (the pointer renders from the kit root) and the clause file."

### (2) Every shipped clause pointer takes the token {mechanical}

delegation-kit/templates/clauses.md's ten pointers and drift-kit/templates/clauses.md's one change their leading `<kit>/` to `@KIT_ROOT@/` (**Not yet applied**). Probed at spec: `grep -c "(delegation-kit/" delegation-kit/templates/clauses.md` is 10, `grep -c "(drift-kit/" drift-kit/templates/clauses.md` is 1, and gate-sdk/templates/clauses.md carries no kit path. Each renders as before at this repo's layout, so `--install-delegation` and `--install-drift` re-runs are byte-identical here and no `good/` or `bad/` block text moves.

delegation-kit/SPEC.md §install-delegation, the clause roster paragraph's pointer sentences, replacement (**Not yet applied**):

> Each passage clause is the bare imperative of its passage and ends citing the template rule it restates, its path rendered from the kit's root (gate-sdk/SPEC.md §The adopt-arm contract). `protocol-pointer` restates no rule and ends citing the section that rules the pointer.

**Honest limit, stated where it lands (Not yet applied):** §install-delegation's honest limits gain "A clause citing its kit's `SPEC.md`, `protocol-pointer` here, still names a file a payload-installed tree does not hold, since the payload withholds the SPEC (gate-sdk/SPEC.md §Consumer payload)." drift-kit/SPEC.md §install-drift's honest limit gains the same sentence for `knowledge-friction`. That residue is filed as a gap, not widened into this unit.

### (3) The template rule *A dispatch is read at the tier it carries* {mechanical} {user-facing: the entry's deliverable}

delegation-kit/templates/agent-execution.md gains a bullet after **A return you did not receive is not a finding, and an identifier you did not read is not a citation** (**Not yet applied**):

> - **A dispatch is read at the tier it carries.** A dispatcher relays a claim no stronger than it holds it, and what it cannot catch is the receiver's to catch, since a tier is written by the party it constrains. A claim with no tier is inferred: where a cheap command in your reach settles it, run it before you build on it, and carry what none settles marked inferred (doctrine-kit/DOCTRINE.md, Probe-before-assertion). A relayed mechanism is a proposal: verify it against the constraint it serves, which the oracle you hold answers. A relayed rule binds you only where its owning surface names your role: read that surface before you act on it.

### (4) The `receiver-trust` clause {mechanical} {user-facing: the entry's deliverable}

delegation-kit/templates/clauses.md gains, after `brief-adopts` (**Not yet applied**):

> ## receiver-trust
>
> Read your dispatch at the tier each claim carries. A claim with no tier is inferred: run the cheap command in your reach that settles it before you build on it, and carry what none settles marked inferred. A relayed mechanism is a proposal: verify it against the constraint it serves before you adopt it. A relayed rule binds you only where its owning surface names your role, so read that surface before you act on it (@KIT_ROOT@/templates/agent-execution.md, the **A dispatch is read at the tier it carries** rule).

delegation-kit/SPEC.md §install-delegation, the roster sentence, replacement (**Not yet applied**):

> The clauses are eleven: the ten passages §Operative residency sanctions, `wait-in-turn`, `producer-record`, `wait-owes-producer`, `durable-findings`, `isolated-child`, `resume-journal`, `child-return`, `whole-slice-review`, `brief-adopts` and `receiver-trust`, and the resident pointer §One template, a resident pointer rules, `protocol-pointer`.

The paragraph's dispatched-halves sentence gains `receiver-trust`: it is the receiving half of a relay rule whose sending half binds the dispatcher, binds every dispatched agent, and goes where a consumer's dispatcher relays claims. §Operative residency's worked cases, the sentence closing on the adopts-first build, replacement (**Not yet applied**): "So do the reviewer's half of a whole-slice review, the builder's half of an adopts-first build and the receiver's half of a relayed dispatch: a dispatched reviewer, builder or receiver loads the template only where it dispatches in turn."

**Opt-in is the contract's reading.** A target keyed in `DELEGATION_KIT_TARGET_CLAUSES` takes the clause only once its key names it, and an unkeyed target takes it at its next run. An added clause reds no installed copy (§install-delegation), so an adopter upgrading meets no red. The release note names the clause and the key.

Fixture: `check-delegation-clauses`' `good/` worker definition gains `receiver-trust` in its selection and its rendered block. `bad/` is unchanged.

### (5) The lifecycle-kit sentence re-points at the clause {mechanical}

lifecycle-kit/SPEC.md §templates/lead.md, the relay-asymmetry paragraph's sentence, replacement (**Not yet applied**):

> The lead caught none of the attested instances before the relay, and the receiving session declining to trust the prompt caught most of them, which is why delegation-kit's `receiver-trust` clause carries the receiving half into the consumer's agent definitions (delegation-kit/SPEC.md §install-delegation).

### (6) This repo selects the clause {mechanical}

`scripts/delegation-config.knobs`: each of the six agent-definition keys of `DELEGATION_KIT_TARGET_CLAUSES` gains `receiver-trust`, since each type is dispatched with a brief whose claims it receives; `CLAUDE.md`'s key stays `protocol-pointer` alone. `--install-delegation` writes the blocks. `.claude/agents/stage-session.md`'s *Decide alone* bullet keeps its class and drops its restated body: `- How strongly to trust a dispatch, by the receiver-trust clause below.` `--emit agent-tiers --write` regenerates `.claude/agents/stage-session-long-wait.md` from it.

## Producers and consumers

- **Producers:** the adopt-arm contract's render (`native/src/adopt.rs`); delegation-kit's template rule and clause; drift-kit's clause source; this repo's selection knob.
- **Consumers:** `--install-delegation`, `--install-drift` and their parity gates `check-delegation-clauses` and `check-drift-clauses`, which share the render; every dispatched agent loading an installed block; `check-rule-citation`, which resolves the template rule's name from §The delegation model where a citation names it; `--emit agent-tiers --write` for the variant.
- **Roster readers:** the clause roster is derived from the source's headings, so no roster lists it; §install-delegation's count sentence is prose and changes in delta 4.
- **Red on narrowing:** delta 1's refusal reds a clause source that hand-roots its pointer, which delta 2 removes in the same commit; an adopter's own forked clause source spelling `<kit>/` refuses at its next run, naming the clause.
- **Release surface:** an adopter vendoring under a prefix re-runs each adopt arm once and every pointer resolves; an adopter at the root layout re-renders nothing. The release note names `receiver-trust`, its selection key, and the prefix re-run.

## Existing sections updated

The roster is from `git grep -n "receiving half"`, `git grep -n "How strongly to trust a dispatch"`, `grep -rn "(delegation-kit/\|(drift-kit/" */templates/clauses.md` and `grep -l "clauses.md" */checks/*.gate` at the spec stage's entry, dated release posts and the queue excluded.

- `gate-sdk/SPEC.md` §The adopt-arm contract — delta 1.
- `native/src/adopt.rs` — delta 1.
- `native/src/emit/install_drift.rs` — delta 1, its unit case's token pairs.
- `delegation-kit/checks/check-delegation-clauses.gate` — delta 1.
- `drift-kit/checks/check-drift-clauses.gate` — delta 1.
- `delegation-kit/templates/clauses.md` — deltas 2 and 4.
- `drift-kit/templates/clauses.md` — delta 2.
- `delegation-kit/SPEC.md` §install-delegation — deltas 1, 2 and 4.
- `delegation-kit/SPEC.md` §Operative residency — delta 4.
- `drift-kit/SPEC.md` §install-drift — deltas 1 and 2.
- `delegation-kit/templates/agent-execution.md` — delta 3.
- `delegation-kit/gate-tests/check-delegation-clauses/good/` — delta 4.
- `lifecycle-kit/SPEC.md` §templates/lead.md — delta 5.
- `scripts/delegation-config.knobs` — delta 6.
- `.claude/agents/stage-session.md` — delta 6, its *Decide alone* bullet and its block by `--install-delegation`.
- `.claude/agents/consult-session.md` — delta 6, by `--install-delegation`.
- `.claude/agents/hotfix-session.md` — delta 6, by `--install-delegation`.
- `.claude/agents/audit-sweep.md` — delta 6, by `--install-delegation`.
- `.claude/agents/edit-sweep.md` — delta 6, by `--install-delegation`.
- `.claude/agents/adopter-ask-judge.md` — delta 6, by `--install-delegation`.
- `.claude/agents/stage-session-long-wait.md` — delta 6, by `--emit agent-tiers --write`.
- `docs/check-graph.html` — delta 1, the descriptors' `couples=` moving the graph artifact, by regenerating the projection (docs/generated-projections.md).
- `docs/gate-sdk/SPEC.md` — delta 1, by regenerating the mirror.
- `docs/delegation-kit/SPEC.md` — deltas 1, 2 and 4, by regenerating the mirror.
- `docs/drift-kit/SPEC.md` — deltas 1 and 2, by regenerating the mirror.
- `docs/lifecycle-kit/SPEC.md` — delta 5, by regenerating the mirror.

## Retired spellings

- `which is why the consumer's agent definition carries the receiving half` — delta 5.
- `The clauses are ten` — delta 4.

## Definition of Done

- [ ] The contract, the template rule, both clause sources, the three SPEC sections and the lifecycle-kit sentence carry the replacement text, and every **Not yet applied** marker here is gone.
- [ ] `native/src/adopt.rs` renders and refuses per delta 1, with its unit cases; both parity gates couple the kit-dirs knob.
- [ ] `--install-delegation` and `--install-drift` re-run here, the only moved blocks being the new `receiver-trust` ones; the variant regenerated; `check-delegation-clauses`, `check-drift-clauses` and `check-agent-tier-explicit` green.
- [ ] Battery and suites — the full battery green and the gate-sdk, delegation-kit, drift-kit and lifecycle-kit fixture suites run, `native/src/adopt.rs` being a shared module every adopt arm's kit reaches.
- [ ] The entry, and the debt entry whose pointer form delta 1 rules, move to Done at a stage before the drain stage, in the build commit that lands the last item.
