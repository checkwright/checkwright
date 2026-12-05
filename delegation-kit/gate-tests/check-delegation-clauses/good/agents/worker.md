---
name: worker
model: inherit
---

A dispatched worker.

<!-- delegation-kit:wait-owes-producer:begin -->
A question to your dispatcher is a turn end, never a wait: ask it and end the turn. A wait owes a producer that will make its condition true, so never launch a wait to hold a turn open. Prefer a backgrounded wait to the harness's event-stream form, and never arm that form with a command that does not exit on its own (delegation-kit/templates/agent-execution.md, the **Background + notification, never poll** rule).
<!-- delegation-kit:wait-owes-producer:end -->

<!-- delegation-kit:child-return:begin -->
Your report is your final message, or the harness's hand-back where it has one; send to no peer, since no address reaches the agent that dispatched you, and write anything mid-run to the durable path your dispatch grants (delegation-kit/templates/agent-execution.md, the **A child's only upward route is a durable artifact** rule).
<!-- delegation-kit:child-return:end -->
