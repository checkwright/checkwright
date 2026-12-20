# SPEC amendment — every scratch write a dispatched agent makes has an owner

Amends `delegation-kit/SPEC.md` §Resume journal, §Operative residency and §install-delegation, `delegation-kit/templates/agent-execution.md` and `delegation-kit/templates/clauses.md`, for queue entry `agent-scratch-owner`. The consumer's scratch reset sweeps the repo's scratch directory alone, so scratch a dispatched agent writes elsewhere has no owner. Delegated audit and review agents left about 1.4 GB under a host's system temp directory, RAM-backed on that machine, for three days after their runs (the filer's measurement, inferred: the residue is gone).

**The ruled shape, kept.** A dispatched agent keeps its scratch inside the clone's scratch directory, or in a per-run directory it removes before handback, and its handback names any scratch it leaves outside the clone. Whether the rule's owner is a delegation clause or the agent types is the spec stage's to decide.

**Stage decisions, inside the ruled envelope:**

- *The owner is a new delegation clause, `scratch-owner`, beside a template sub-bullet.* An agent type is a consumer's file. A rule written there reaches only the consumer that writes it, and each consumer would author its own copy, so every new consumer would rediscover the leak. The clause is kit-shipped, rendered into the agent types a consumer selects, and held to its rendering by `check-delegation-clauses`. So it reaches every adopter that vendors delegation-kit, and a re-vendor carries any later change. The agent types are where it lands, and the clause is what owns it.
- *Added, not folded into `resume-journal`.* A widened clause reds every installed copy until its owner re-runs the arm, and an added one reds nothing (§install-delegation). The rule also binds agents whose type selects no journal clause, such as `stage-session`, since a stage session journals through its entry.
- *The agent half is the clause, and the dispatcher half lives in the template alone.* The dispatcher removes what a handback names once nothing reads it. A dispatcher loads the template through its own trigger, so its half fails §Operative residency's condition (a) and stays a pointer. The agent half qualifies on the journal rule's own test.
- *A request, not a gate.* No oracle sees a write outside the clone after the fact, and a guard refusing a write under the system temp dir would also refuse writes made there legitimately by tools the agent runs. The clause states the request and its reporting duty, and the amendment carries the honest limit.
- *This repo selects it for all six agent targets.* Every one of them can run a shell, an isolated read-only judge included.

## What changes

### (1) The template's scratch rule {design-bearing} {user-facing: the rule and its two outs are the lead's ruling on the queue entry}

`delegation-kit/templates/agent-execution.md`, the **Resume journal — agent writes, scratch reset sweeps** bullet gains, after its **Nobody deletes a journal** sub-bullet (**Not yet applied**):

> - **Scratch has the reset as its owner.** A dispatched agent keeps every scratch file it writes in the scratch dir above, or in a per-run directory of its own that it removes before it hands back. It never leaves one in a system temp dir. Its handback names every scratch path it leaves outside the clone, with its size. Once nothing reads a path a handback names, the dispatcher removes it.

### (2) The `scratch-owner` clause {design-bearing} {user-facing: the clause is the owner the queue entry left to spec}

`delegation-kit/templates/clauses.md` gains, after §resume-journal (**Not yet applied**):

> ## scratch-owner
>
> Keep every scratch file you write in `@GATE_SDK_TMP_DIR@/` in the main checkout, or in a per-run directory of your own that you remove before you hand back; never leave one in a system temp dir. Your report names every scratch path you leave outside the clone, with its size (@KIT_ROOT@/templates/agent-execution.md, the **Resume journal — agent writes, scratch reset sweeps** rule).

`scripts/delegation-config.knobs` appends `scratch-owner` to the selection of each of the six agent targets: `stage-session`, `consult-session`, `hotfix-session`, `audit-sweep`, `edit-sweep` and `adopter-ask-judge`. The installed copies are re-rendered with `--install-delegation`, and the generated variant `.claude/agents/stage-session-long-wait.md` with `--emit agent-tiers --write`.

### (3) The grounds {design-bearing}

`delegation-kit/SPEC.md` §Resume journal gains, after the **Lifetime** paragraph (**Not yet applied**):

> **Every scratch write has the reset as its owner.** The consumer's scratch reset sweeps the repo-local scratch directory and nothing else. So a scratch file a dispatched agent writes anywhere else outlives the run with no owner, and in a system temp dir that is RAM-backed it holds host memory until someone notices. An attested set of delegated audit and review runs left over a gigabyte there for days. A per-run directory the agent removes before handback is the other lawful home. Its owner is the agent itself, and it dies with its run (doctrine-kit/DOCTRINE.md, Artifact lifetime). The handback names whatever the agent leaves outside the clone, since the dispatcher is the one party left who can remove it. The rule is a request with no oracle: no gate sees a write outside the clone after it is made, and a guard refusing writes under a system temp dir would refuse the writes tools make there legitimately. Its operative text is the template's **Scratch has the reset as its owner** sub-bullet and the `scratch-owner` clause.

`delegation-kit/SPEC.md` §Operative residency, the **Worked cases** sentence *The journal rule's agent half (§Resume journal) and a child's upward route bind a dispatched agent the same way and qualify on the same test.* is replaced by (**Not yet applied**):

> The journal rule's agent half and its scratch rule's agent half (§Resume journal) and a child's upward route bind a dispatched agent the same way and qualify on the same test.

### (4) The clause roster {mechanical}

`delegation-kit/SPEC.md` §install-delegation, the paragraph opening *The clauses are eleven* is re-phrased (**Not yet applied**). Its first sentence becomes:

> The clauses are twelve: the eleven passages §Operative residency sanctions, `wait-in-turn`, `producer-record`, `wait-owes-producer`, `durable-findings`, `isolated-child`, `resume-journal`, `scratch-owner`, `child-return`, `whole-slice-review`, `brief-adopts` and `receiver-trust`, and the resident pointer §One template, a resident pointer rules, `protocol-pointer`.

Its last sentence becomes:

> `resume-journal`, `producer-record` and `scratch-owner` render `GATE_SDK_TMP_DIR` as the repo-local scratch directory: the default journal for a consumer with no dispatcher, the directory that holds every liveness record, and the home of a dispatched agent's scratch.

In the same section, the **`check-delegation-clauses`** paragraph's parenthetical *(the `resume-journal` and `producer-record` renderings read it)* becomes *(the `resume-journal`, `producer-record` and `scratch-owner` renderings read it)* (**Not yet applied**).

## Producers and consumers

- **Producers:** the clause and the template sub-bullet; `--install-delegation`, which renders the clause into each target that selects it; a dispatched agent's handback, which names scratch left outside the clone.
- **Consumers:** the dispatched agent bound by the rendered clause; the dispatcher, which reads the handback and removes what it names; `check-delegation-clauses`, which holds each installed block to its rendering.
- **Field readers:** the handback's scratch-path list is read by the dispatcher alone, as prose, and has no parser.
- **Red conditions:** an installed `scratch-owner` block differing from its rendering, at `check-delegation-clauses`. A target that does not select the clause reds nothing.
- **Sibling units:** the record-tree amendment edits clause `producer-record` and the template's producer sub-bullet, beside this unit's new clause and sub-bullet. The two touch no common passage. Both re-render the same targets, so whichever lands second re-runs the arm over the first's rendering.
- **Release surface:** `.workflow/release-declarations.md` gains a Behavior changes bullet led **delegation-kit ships the `scratch-owner` clause**. A dispatched agent keeps its scratch in the repo's scratch directory, or removes a per-run directory before handback, and names what it leaves outside the clone. An adopter selects it in `DELEGATION_KIT_TARGET_CLAUSES` and re-runs `--install-delegation`. An adopter that does not select it sees nothing red. Probe: none.

## Existing sections updated

The roster is from `git grep -n 'clauses are eleven\|renderings read it\|journal rule.s agent half\|^\*\*Lifetime' -- delegation-kit/SPEC.md`, `grep -n '^## ' delegation-kit/templates/clauses.md`, `grep -n 'DELEGATION_KIT_TARGET_CLAUSES' scripts/delegation-config.knobs`, and `git grep -n 'clause was not written' -- delegation-kit/smoke`.

- `delegation-kit/templates/agent-execution.md` — delta 1.
- `delegation-kit/templates/clauses.md` — delta 2.
- `scripts/delegation-config.knobs` — delta 2.
- `.claude/agents/stage-session.md`, `consult-session.md`, `hotfix-session.md`, `audit-sweep.md`, `edit-sweep.md`, `adopter-ask-judge.md` and `stage-session-long-wait.md` — delta 2, re-rendered.
- `delegation-kit/smoke/install.sh` — delta 2: the default install writes the `scratch-owner` block, beside the `producer-record` check.
- `delegation-kit/SPEC.md` §Resume journal and §Operative residency — delta 3.
- `delegation-kit/SPEC.md` §install-delegation — delta 4.
- `.workflow/release-declarations.md` — delta 2.
- `docs/delegation-kit/SPEC.md` and `docs/llms-full.txt` — deltas 3 and 4, regenerated.

## Retired spellings

- None — the clause is added, and no installed block or selection changes its spelling.

## Definition of Done

- [ ] Deltas 1 to 4 merged with no information lost.
- [ ] The installed blocks re-rendered, `check-delegation-clauses` green.
- [ ] Battery, the delegation-kit suite and its smoke green.
- [ ] No SPEC carries a date, a version history or a queue slug.
- [ ] Markers gone, amendment deleted, the entry moved to Done before the drain stage.
