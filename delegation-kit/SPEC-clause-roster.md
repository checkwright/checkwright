# SPEC amendment: clause-roster

Pairs `producer-record-clause` and `agent-execution-pointer-clause`. Two passages a consumer carries by hand today become clauses of `--install-delegation`, so a wording change ships through the clause file and a re-run instead of a grep for every copy. The first is the producer-record half of the template's **Background + notification, never poll** rule, which this repo's agent definitions restate in two hand-written copies that already differ. The second is the resident pointer to the protocol skill, which delegation-kit/README.md's install step 2 has the adopter write by hand. Both clauses extend one roster sentence of §install-delegation, so they ride one amendment.

**What the tree does today**, each bullet with the probe that settled it:

- `delegation-kit/templates/clauses.md` holds five clauses: `wait-in-turn`, `durable-findings`, `isolated-child`, `resume-journal` and `child-return` (`grep -n '^## ' delegation-kit/templates/clauses.md`). §install-delegation names the same five, and calls them "the passages §Operative residency sanctions".
- The producer-record paragraph is hand-written in `.claude/agents/stage-session.md` and `.claude/agents/audit-sweep.md` alone (`git grep -n 'pid=<n> run=<key>' -- .claude`). The two copies differ. The stage-session copy names the gates that read the record set ("a stage entry, a commit, any tracked-tree write") and has a moved call "write nothing tracked". The audit-sweep copy says a temporary worktree "takes the record with it when it goes". Both spell the scratch directory `.tmp/` as a literal.
- `consult-session.md`, `hotfix-session.md` and `edit-sweep.md` carry the installed `wait-in-turn` block but no producer-record paragraph (`grep -c 'delegation-kit:wait-in-turn:begin' .claude/agents/*.md` prints 1 for each of the five, and the first probe finds only two).
- Every element the producer-record clause states is already in the template's **Background + notification, never poll** rule (`head -n 8 delegation-kit/templates/agent-execution.md | tail -n 1`). That rule covers the record line and its file name, the scratch directory, the observer exemption, the inline spelling, the falsify check, liveness never by pattern, delete after exit, and the moved call. So condition (c) of §Operative residency holds with that rule as the clause's citation.
- This repo's always-loaded file hand-writes the pointer: `CLAUDE.md` §Agent execution is one sentence of pre-authorization, then `**Full protocol: `/agent-execution`.**` and a sentence saying the protocol loads behind that trigger. `DELEGATION_KIT_CLAUSE_TARGETS` names the five agent definitions and not `CLAUDE.md`. Its comment in `scripts/delegation-config.knobs` says CLAUDE.md "carries none".
- The adopt-arm contract appends a block missing from a target on every full run, and its parity gate does not read a missing block as a finding (gate-sdk/SPEC.md §The adopt-arm contract). So the only way to keep a clause out of a declared target is to trim it there.

## What changes

### (1) The `producer-record` clause {design-bearing} {user-facing: the entry's deliverable, a clause the arm renders, settled as one merged imperative a consumer's next full run appends to every target that does not trim it}

**Applied** (merged into `delegation-kit/templates/clauses.md`) — `delegation-kit/templates/clauses.md` gains a section after `## wait-in-turn`, since the roster order is the order a run appends in:

> ## producer-record
>
> A shell child that writes anything a later reader must not race is a producer: launch it and write its liveness record in one call, one line `pid=<n> run=<key>` in a file named `<key>.run` in `@GATE_SDK_TMP_DIR@/` in the main checkout, never in a temporary worktree or a system temp dir. A child that writes nothing, such as a wait loop or a read-only pipeline, is an observer and writes no record; spell a wait inline so it needs none. Before you start a wait that must take a record, check whether your own record can falsify its condition. A condition that reads the record set, directly or through a gate that does (a stage entry, a commit, any tracked-tree write), never goes true, so respell the wait inline or wait on the artifact itself. Wait on the recorded PID's liveness, never on a pattern match, whoever started the producer, and leave the record for the next reader. Delete it once its producer has exited, and not before. A call the harness moves to the background on its timeout is your own producer: give a foreground call a timeout above the command's run, record a moved call from any pid it names, and end no turn and write nothing tracked until its completion notification arrives (delegation-kit/templates/agent-execution.md, the **Background + notification, never poll** rule).

The clause merges the two hand-written copies and keeps the stage-session copy's two additions, since both are imperatives the template rule states. It renders the scratch directory from `GATE_SDK_TMP_DIR`, the token `resume-journal` already renders, so the clause has no literal for a consumer to correct. It drops the reasons both copies carry: why the guard blocks git writes under a live record, and why a temporary worktree is refused. That is condition (b) of §Operative residency, since the template owns both reasons.

### (2) The `protocol-pointer` clause {design-bearing} {user-facing: the entry's deliverable, the README's hand-written pointer block replaced by an installed clause, settled as the skill pointer alone with the pre-authorization sentence left as the consumer's own text outside the block}

**Applied** (merged into `delegation-kit/templates/clauses.md`) — `delegation-kit/templates/clauses.md` gains a last section:

> ## protocol-pointer
>
> Before you dispatch an agent, invoke `/agent-execution`: the delegation protocol, its safety rules and its resume-journal mechanics load behind that trigger and are resident nowhere else (delegation-kit/SPEC.md §One template, a resident pointer).

No token carries the pre-authorization sentence. That sentence is consumer judgment on what delegation needs no ask (§One template, a resident pointer), and a knob holding a sentence of prose has no shape a gate can check. The consumer writes it beside the block, outside the markers.

### (3) The roster and placement prose {design-bearing}

**Applied** (merged into delegation-kit/SPEC.md §install-delegation and §One template, a resident pointer, the clause file's header, delegation-kit/README.md and context-kit/SPEC.md §The consumer footprint) — §install-delegation's second paragraph is re-phrased:

> The clauses are the passages §Operative residency sanctions, `wait-in-turn`, `producer-record`, `durable-findings`, `isolated-child`, `resume-journal` and `child-return`, and the resident pointer §One template, a resident pointer rules, `protocol-pointer`. Each passage clause is the bare imperative of its passage and ends citing the template rule it restates. `protocol-pointer` restates no rule and ends citing the section that rules the pointer. `resume-journal` takes a dispatcher-granted path as opaque. It and `producer-record` render `GATE_SDK_TMP_DIR` as the repo-local scratch directory: the default journal for a consumer with no dispatcher, and the directory that holds every liveness record.

§install-delegation's gate paragraph is re-phrased so its coupling sentence reads:

> `tier=precommit`; it couples `knob:DELEGATION_KIT_CLAUSE_TARGETS`, `knob:GATE_SDK_TMP_DIR` (the `resume-journal` and `producer-record` renderings read it) and the clause file.

§install-delegation's placement paragraph is re-phrased:

> **Where each clause goes is the consumer's call, made by trim.** Operative residency's (a) licenses one restatement and not one per reader (§Operative residency), so the kit names no target by default. The consumer binds each file that is the one restatement a dispatched agent loads. A passage clause belongs in the agent definitions such agents load, and the always-loaded agent file carries it only where the consumer's own dispatched sessions load nothing else. `protocol-pointer` goes the other way. It binds the role that dispatches, a session no agent definition need load, so the always-loaded agent file carries it. An agent definition carries it only where that file is not loaded with the definition. A consumer narrows a target by trimming the clauses it should not carry, with the reason. A file holding both kinds therefore carries a trim for each clause of the other kind, the contract's cost for a target that takes part of the roster.

§One template, a resident pointer's fourth paragraph is re-phrased so its first sentence reads:

> The consumer's CLAUDE.md carries no digest of the bullets, only a resident pointer: the pre-authorization sentence (consumer judgment on what delegation needs no ask), which the consumer writes, and the `protocol-pointer` clause, which `--install-delegation` renders (§install-delegation).

`templates/clauses.md`'s header is re-phrased:

> CLAUSES — the passages of [agent-execution.md](agent-execution.md) that bind a dispatched agent which never loads it, each as a bare imperative, and the resident pointer to that template's skill, which binds the role that dispatches. `--install-delegation` writes each into the files `DELEGATION_KIT_CLAUSE_TARGETS` names. Each `## ` heading names one clause and its body is the clause verbatim. Owned by delegation-kit/SPEC.md §install-delegation.

delegation-kit/README.md's Install step 2 is re-phrased so its second bullet reads:

> - Write your delegation pre-authorization sentence into your `CLAUDE.md` under a heading of your own, then name `CLAUDE.md` in `DELEGATION_KIT_CLAUSE_TARGETS` and trim the passage clauses there (Optional step 5), so `--install-delegation` writes the `/agent-execution` pointer beside your sentence. The protocol loads behind that trigger, so the block stays a pointer, never a digest.

context-kit/SPEC.md §The consumer footprint's delegation-kit roster row is re-phrased:

> - **delegation-kit** — the pre-authorization sentence plus the `protocol-pointer` clause `--install-delegation` renders: delegation-kit/SPEC.md §One template, a resident pointer.

### (4) This repo binds both clauses {mechanical}

**Not yet applied** — `scripts/delegation-config.knobs` adds `CLAUDE.md` as a sixth `DELEGATION_KIT_CLAUSE_TARGETS` element, and its comment is re-phrased:

> # spec: delegation-kit/SPEC.md §install-delegation — the five definitions this repo dispatches through, each trimming what its role owes otherwise and the protocol pointer, and CLAUDE.md, which carries the pointer and trims every passage clause, since every dispatched session here loads its definition

The placement of each block, before a run:

- **The producer-record block** is placed by hand as an empty marker pair where the hand-written paragraph stands in `stage-session.md` and `audit-sweep.md`. The run then fills it in place rather than appending it at the file's end, and the paragraph is deleted. In `consult-session.md`, `hotfix-session.md` and `edit-sweep.md` the pair goes directly after the `wait-in-turn` block. All five render the clause. The rule binds every dispatched session that launches a producer, and all five carry the `wait-in-turn` block it completes.
- **The protocol-pointer block** replaces the second and third sentences of `CLAUDE.md` §Agent execution, and the pre-authorization sentence stays above it. Each of the five agent definitions trims it: every session dispatched here loads `CLAUDE.md`, so the definitions need no second copy.
- **CLAUDE.md** trims the six passage clauses, `wait-in-turn`, `producer-record`, `durable-findings`, `isolated-child`, `resume-journal` and `child-return`, each with the reason its knob comment states. Each trim costs three always-loaded lines, eighteen in all. That is the measured cost of the contract having no per-target clause selection, filed as its own gap (Definition of Done).

### (5) The code and cases {mechanical}

**Not yet applied** — the member's code needs no change. `adopt::source` reads every `## ` section of the clause file, and the renderer already resolves `GATE_SDK_TMP_DIR`. The cases change:

- `delegation-kit/gate-tests/check-delegation-clauses/good/` gains the two blocks rendered in its `AGENTS.md`, `producer-record` with the fixture's scratch directory rendered and `protocol-pointer` verbatim. `agents/worker.md` gains a trimmed `protocol-pointer`, so the pair holds a target carrying the pointer and a target trimming it.
- `delegation-kit/gate-tests/check-delegation-clauses/bad/AGENTS.md` gains a `producer-record` block with its rendered directory edited, a line of `expect.txt`, so a stale rendering of the new token reds.
- `delegation-kit/smoke/install.sh` asserts after its first install that `<!-- delegation-kit:producer-record:begin -->` and `<!-- delegation-kit:protocol-pointer:begin -->` are both written, the second into the always-loaded target. That covers the two appended clauses on the round trip the smoke already runs.

## The seam

Kit mechanism is the two clauses and their roster prose. The pre-authorization sentence is consumer content and stays outside every block. Which target carries which clause is consumer config, the targets knob and the trims.

## Producers and consumers

- **The `producer-record` block.** Producer: `--install-delegation` from the clause file (delta 1). Consumers: the dispatched agent reading its definition, and `check-delegation-clauses`, which holds it to its rendering.
- **The `protocol-pointer` block.** Producer: the same arm (delta 2). Consumers: the dispatching session reading its always-loaded file, and the parity gate.
- **`GATE_SDK_TMP_DIR` in `producer-record`.** Producer: the consumer's gate-sdk knob file, default `.tmp`. Consumers: the render and the gate's freshness read. The gate already declares the knob (delta 3), so no roster gains a name.
- **Point 2, roster-holding readers.** §install-delegation's clause list (delta 3), the clause file itself, the knob comment (delta 4), and the fixtures and smoke that name clause markers (delta 5). Roster probe: `git grep -n -l -e child-return -e 'resume-journal' -- ':!docs/posts' ':!TASK-QUEUE.md' ':!docs/llms-full.txt'`, which also lists the generated `docs/delegation-kit/` mirrors.
- **Point 5, narrowing.** None. Adding clauses only adds blocks. A full run over an existing target appends them, and the parity gate reads a missing block as no finding, so a consumer's tree stays green before its re-run.
- **Point 6, members.** The six targets this repo declares and the clauses each carries or trims are named in delta 4 (`grep -n CLAUSE_TARGETS scripts/delegation-config.knobs`).

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `delegation-kit/SPEC.md` §install-delegation — the roster, gate and placement paragraphs (delta 3).
- `delegation-kit/SPEC.md` §One template, a resident pointer — the CLAUDE.md sentence (delta 3).
- `delegation-kit/templates/clauses.md` — the two sections and the header (deltas 1, 2 and 3).
- `delegation-kit/README.md` — Install step 2 (delta 3).
- `context-kit/SPEC.md` §The consumer footprint — the delegation-kit roster row (delta 3).
- `scripts/delegation-config.knobs` — the sixth target and the comment (delta 4).
- `CLAUDE.md` §Agent execution — the pointer block and the six trims (delta 4).
- `.claude/agents/stage-session.md`, `.claude/agents/consult-session.md`, `.claude/agents/hotfix-session.md`, `.claude/agents/audit-sweep.md` and `.claude/agents/edit-sweep.md` — the `producer-record` block and the `protocol-pointer` trim, with the two hand-written paragraphs deleted (delta 4).
- `delegation-kit/gate-tests/check-delegation-clauses/` — the fixture cases (delta 5).
- `delegation-kit/smoke/install.sh` — the two marker assertions (delta 5).
- `.workflow/surface-ceiling.txt` — the ceiling re-stamp for `CLAUDE.md` and the five agent definitions, whose resident text grows with the blocks and the trims (`--emit always-loaded --ceiling`, context-kit/SPEC.md §The surface ratchet; delta 4).
- `.workflow/release-declarations.md` — a clauses bullet naming the two additions and the README step a consumer re-runs for (delta 3).
- `docs/delegation-kit/SPEC.md` and `docs/delegation-kit/README.md`, `docs/llms-full.txt` — the generated mirrors and corpus (all deltas).

## Retired spellings

- None — no name changes. The hand-written paragraphs go, but they had no name of their own.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — each clause is imperative with its citation beside it, and no reason a template rule owns rides a block (§Operative residency (b)).
- [ ] **Merged with no information lost** — the stage-session copy's two additions survive in the clause, and the audit-sweep copy's worktree reason stays the template's.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `git grep -n 'pid=<n> run=<key>' -- .claude` finds only rendered blocks.
- [ ] **Entries moved** — `producer-record-clause` and `agent-execution-pointer-clause` move to Done before the drain stage.
- [ ] **Gaps filed** — the per-target clause selection the contract lacks is filed with delta 4's eighteen-line cost as its cost while deferred. Cross-component gaps discovered during the work are filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
