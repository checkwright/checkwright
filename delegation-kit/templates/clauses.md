CLAUSES — the passages of [agent-execution.md](agent-execution.md) that bind a dispatched agent which never loads it, each as a bare imperative, and the resident pointer to that template's skill, which binds the role that dispatches. `--install-delegation` writes each into the files `DELEGATION_KIT_CLAUSE_TARGETS` names. Each `## ` heading names one clause and its body is the clause verbatim. Owned by delegation-kit/SPEC.md §install-delegation.

## wait-in-turn

Never end a turn on work still running: wait in-turn on the work's own artifact, however long it takes, and report only results you hold. Wait with a backgrounded command that exits on the condition or at a time limit of your own, `<n>` seconds: `until <done> || [[ SECONDS -ge <n> ]]; do sleep N; done`, never a bare foreground `sleep`; liveness takes `while kill -0 <pid> 2>/dev/null && [[ SECONDS -lt <n> ]]; do sleep N; done`, never `until`. The loop ends alike at its limit and on success, so test the condition again after it, and wait again while it does not hold. The limit does not replace the `.run` record. Keep the double brackets: `[ SECONDS -ge <n> ]` errors on every pass, so an `until` loop never ends and a `while` loop ends at once. Await an `Agent` child of your own by its completion notification: with one still running and nothing else to run, end the turn without your handback. Where a launch record of that child's names a live producer, wait in-turn on the recorded pid first, then end the turn (@KIT_ROOT@/templates/agent-execution.md, the **Background + notification, never poll** rule).

## producer-record

A shell child that writes anything a later reader must not race is a producer: launch it and write its liveness record in one call, in a file named `<key>.run` in `@GATE_SDK_TMP_DIR@/` in the main checkout, never in a temporary worktree or a system temp dir. The record is one line `pid=<n> run=<key>`, then one line naming what the run touches: `tree=<root>` for the one work tree it depends on, `tree=` with nothing after it where it depends on more than one, or `tree=none` where it touches no tracked path, ref or stash in any tree. A child that writes nothing, such as a wait loop or a read-only pipeline, is an observer and writes no record; spell a wait inline. Before you start a wait that must take a record, check whether your own record can falsify its condition: where the condition reads the record set, directly or through a gate that does (a stage entry, a commit, any tracked-tree write), respell the wait inline or wait on the artifact itself. Wait on the recorded PID's liveness, never on a pattern match, whoever started the producer, and leave the record for the next reader. Delete it once its producer has exited, and not before. A call the harness moves to the background on its timeout is your own producer: give a foreground call a timeout above the command's run, record a moved call from any pid it names, never from a process-table lookup, and end no turn and write nothing tracked until its completion notification arrives (@KIT_ROOT@/templates/agent-execution.md, the **Background + notification, never poll** rule).

## wait-owes-producer

A question to your dispatcher is a turn end, never a wait: ask it and end the turn. Launch a wait only on a condition a producer will make true, never to hold a turn open. Prefer a backgrounded wait to the harness's event-stream form, and never arm that form with a command that does not exit on its own. Stop a wait your own act makes unreachable in the same motion as that act, and spell a condition to include its subject's terminal state. Before you hand back, stop every background observer you started (@KIT_ROOT@/templates/agent-execution.md, the **Background + notification, never poll** rule).

## durable-findings

Before you act on a dispatched agent's findings, by editing against them, ruling from them or planning the next wave on them, land them where they survive your session: a commit where you can commit, else your journal (@KIT_ROOT@/templates/agent-execution.md, the **Findings you will act on are durable before you act on them** rule).

## isolated-child

Dispatched under isolation, confirm at the start and at every resume that your top level is a linked worktree (`git rev-parse --git-dir` differs from `git rev-parse --git-common-dir`); if it is not, stop, say so, and return without running the work. Read a surface your prompt names absolute into the main checkout with your read tool, and search under it only with a read-only pipeline or a read-only arm of the gate binary. A target absent inside isolation because it is untracked or gitignored is a blindness, never a finding of absence: name the path, say it was unreadable at this rev, and return. Run a gate or an arm of the gate binary only from your own worktree, through the front end cost (4) names, never the main checkout's binary by absolute path; where it reports the binary unavailable, name what could not run and return, and never build it (@KIT_ROOT@/templates/agent-execution.md, the **Isolation charges five harness costs** rule, costs (3) and (4)).

## resume-journal

Journal as you go to the path your dispatch grants, exactly as granted: never derive, shorten or rename it. With no grant, journal to the path your stage entry reported where you are a stage session, else to `@GATE_SDK_TMP_DIR@/` in the main checkout. Land each finding inline as you confirm it, and append `DONE` as the last line on success (@KIT_ROOT@/templates/agent-execution.md, the **Resume journal — agent writes, scratch reset sweeps** rule).

## scratch-owner

Keep every scratch file you write in `@GATE_SDK_TMP_DIR@/` in the main checkout, or in a per-run directory of your own that you remove before you hand back; never leave one in a system temp dir. Your report names every scratch path you leave outside the clone, with its size (@KIT_ROOT@/templates/agent-execution.md, the **Resume journal — agent writes, scratch reset sweeps** rule).

## child-return

Your report is your final message, or the harness's handback where it has one; send to no peer, and write anything mid-run to the durable path your dispatch grants (@KIT_ROOT@/templates/agent-execution.md, the **A child's only upward route is a durable artifact** rule).

## whole-slice-review

Reviewing, judge the whole slice your brief names and give a ready-to-ship verdict on it. Read prior findings as input, never as your scope, and report a defect the revise introduced or an earlier read missed as a finding like any other (@KIT_ROOT@/templates/agent-execution.md, the **A review read judges the whole slice** rule).

## brief-adopts

Building, adopt before you author. Use what your brief names as adopted. Where it names nothing, search the kits the tree vendors, the harness's tools and the packages the build may take, or ask your dispatcher, before you write a capability. Report what you adopted or found lacking (@KIT_ROOT@/templates/agent-execution.md, the **A build brief names what it adopts** rule).

## receiver-trust

Read your dispatch at the tier each claim carries. A claim with no tier is inferred: run the cheap command in your reach that settles it before you build on it, and carry what none settles marked inferred. A relayed mechanism is a proposal: verify it against the constraint it serves before you adopt it. A relayed rule binds you only where its owning surface names your role, so read that surface before you act on it (@KIT_ROOT@/templates/agent-execution.md, the **A dispatch is read at the tier it carries** rule).

## denied-step

When a guard or a permission check refuses a step, run the allowed form its refusal names. Where none is open to you, finish everything else, then hand back the denied step verbatim with the refusal and who must run it — never a bare "blocked" (@KIT_ROOT@/templates/agent-execution.md, the **A denied step is finished or handed back whole** rule).

## protocol-pointer

Before you dispatch an agent, invoke `/agent-execution`: the delegation protocol, its safety rules and its resume-journal mechanics load behind that trigger (@KIT_ROOT@/templates/agent-execution.md, the protocol itself).
