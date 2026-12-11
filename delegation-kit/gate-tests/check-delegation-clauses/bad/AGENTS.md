# Agent file

<!-- delegation-kit:wait-in-turn:begin -->
Never end a turn on work still running, unless it is late.
<!-- delegation-kit:wait-in-turn:end -->

<!-- delegation-kit:durable-findings:begin -->
<!-- delegation-kit-clause-trim: -->
<!-- delegation-kit:durable-findings:end -->

<!-- delegation-kit:poll-often:begin -->
Poll the output file every minute.
<!-- delegation-kit:poll-often:end -->

<!-- delegation-kit:resume-journal:begin -->
Journal as you go to the path your dispatch grants, exactly as granted: the path is your dispatcher's, so never derive, shorten or rename it. With no grant, journal to the path your stage entry reported where you are a stage session, else to `scratch/` in the main checkout. Land each finding inline as you confirm it, and append `DONE` as the last line on success (delegation-kit/templates/agent-execution.md, the **Resume journal — agent writes, scratch reset sweeps** rule).
<!-- delegation-kit:resume-journal:end -->

<!-- delegation-kit:producer-record:begin -->
A shell child that writes anything a later reader must not race is a producer: launch it and write its liveness record in one call, one line `pid=<n> run=<key>` in a file named `<key>.run` in `scratch/` in the main checkout, never in a temporary worktree or a system temp dir. A child that writes nothing, such as a wait loop or a read-only pipeline, is an observer and writes no record; spell a wait inline so it needs none. Before you start a wait that must take a record, check whether your own record can falsify its condition. A condition that reads the record set, directly or through a gate that does (a stage entry, a commit, any tracked-tree write), never goes true, so respell the wait inline or wait on the artifact itself. Wait on the recorded PID's liveness, never on a pattern match, whoever started the producer, and leave the record for the next reader. Delete it once its producer has exited, and not before. A call the harness moves to the background on its timeout is your own producer: give a foreground call a timeout above the command's run, record a moved call from any pid it names, and end no turn and write nothing tracked until its completion notification arrives (delegation-kit/templates/agent-execution.md, the **Background + notification, never poll** rule).
<!-- delegation-kit:producer-record:end -->

<!-- delegation-kit:isolated-child:begin -->
Dispatched under isolation, confirm at the start and at every resume that your top level is a linked worktree (`git rev-parse --git-dir` differs from `git rev-parse --git-common-dir`); if it is not, stop, say so, and return without running the work. Read a surface your prompt names absolute into the main checkout with your read tool, and search under it only with a read-only pipeline or a read-only arm of the gate binary. A target absent inside isolation because it is untracked or gitignored is a blindness, never a finding of absence: name the path, say it was unreadable at this rev, and return (delegation-kit/templates/agent-execution.md, the **Isolation charges five harness costs** rule, cost (3)).
<!-- delegation-kit:isolated-child:end -->

<!-- delegation-kit:brief-adopts:begin -->
Building, author first and search for what the tree vendors only if time allows.
<!-- delegation-kit:brief-adopts:end -->
