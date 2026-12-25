# Agent file

The consumer's own prose stays outside the markers.

<!-- delegation-kit:wait-in-turn:begin -->
Never end a turn on work still running: wait in-turn on the work's own artifact, however long it takes, and report only results you hold. Wait with a backgrounded command that exits on the condition or at a time limit of your own, `<n>` seconds: `until <done> || [[ SECONDS -ge <n> ]]; do sleep N; done`, never a bare foreground `sleep`; liveness takes `while kill -0 <pid> 2>/dev/null && [[ SECONDS -lt <n> ]]; do sleep N; done`, never `until`. The loop ends alike at its limit and on success, so test the condition again after it, and wait again while it does not hold. The limit does not replace the `.run` record. Keep the double brackets: `[ SECONDS -ge <n> ]` errors on every pass, so an `until` loop never ends and a `while` loop ends at once. Await an `Agent` child of your own by its completion notification: with one still running and nothing else to run, end the turn without your handback. Where a launch record of that child's names a live producer, wait in-turn on the recorded pid first, then end the turn (delegation-kit/templates/agent-execution.md, the **Background + notification, never poll** rule).
<!-- delegation-kit:wait-in-turn:end -->

<!-- delegation-kit:durable-findings:begin -->
Before you act on a dispatched agent's findings, by editing against them, ruling from them or planning the next wave on them, land them where they survive your session: a commit where you can commit, else your journal (delegation-kit/templates/agent-execution.md, the **Findings you will act on are durable before you act on them** rule).
<!-- delegation-kit:durable-findings:end -->

<!-- delegation-kit:resume-journal:begin -->
<!-- delegation-kit-clause-trim: this file's sessions take their journal path from their stage entry -->
<!-- delegation-kit:resume-journal:end -->

<!-- delegation-kit:protocol-pointer:begin -->
Before you dispatch an agent, invoke `/agent-execution`: the delegation protocol, its safety rules and its resume-journal mechanics load behind that trigger (delegation-kit/templates/agent-execution.md, the protocol itself).
<!-- delegation-kit:protocol-pointer:end -->
