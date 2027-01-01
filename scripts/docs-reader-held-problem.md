# The problem round: the held-back questions and key

Sealed until round `problem-second` has run. Whoever edits a page under docs/ or a kit README in this iteration stops reading here.

The rule, the prompt and the scoring are scripts/docs-reader-questions.md §The problem round.

#### q69

**Question:** Our bill for coding agents doubled last month. I cannot tell whether the money went on planning, building or testing, or which session burned it. Which kit or command shows me where it went?

**Right:** drift-kit, by `--emit stage-economics`, which prices the recorded sessions by stage of work and, with `--sessions`, one by one. Naming either one is right. So is its `/economics` skill, which runs that command. Wrong: delegation-kit, whose usage commands say how much of the allowance is used and whether to pause, not what used it.

**Shown by:** `--emit stage-economics` over two made-up sessions printed "demo scope" with "cost=1500000.0000" and "demo build" with "cost=13000000.0000", so the costly stage stands out. With `--sessions` and the costly session's record removed, only the cheap session was listed.

#### q70

**Question:** An agent got its files into a muddle and ran a hard reset in git to start clean. My own edits from that day, not yet committed, were in the same folder and are gone. Which kit or check would have stopped that command?

**Right:** guard-kit, by its shell guard, which judges each command before it runs (the rule is `discard_uncommitted`). Naming either one is right. Wrong: delegation-kit, which can give a helper agent a separate copy to work in but stops no command, and queue-kit, which notices lost tasks, not lost edits.

**Shown by:** `--guard-verdict "git reset --hard"` in a repository with one uncommitted edit printed "block" and "'git reset' would destroy uncommitted work it does not name: 'app.txt'". With nothing uncommitted, the same command printed "fallthrough", meaning it was let through.

#### q71

**Question:** I asked an agent to tidy the file where we keep our list of work. One unfinished job disappeared from it, neither done nor mentioned, and we remembered it only when a customer asked weeks later. Which kit or check catches that?

**Right:** queue-kit, by `check-task-conservation`, which refuses a change that makes an open task vanish without being marked done. Naming either one is right. Wrong: lifecycle-kit, which tracks the steps of the current work, not each job on the list, and guard-kit, which stops commands that destroy uncommitted work, not an ordinary edit.

**Shown by:** `--only check-task-conservation`, after one open task was deleted from the list, printed "live slug(s) present at HEAD but gone from the working tree — neither live nor done" and named "fix-login", exiting 1. With the task back, it printed "All 1 gates passed."

#### q72

**Question:** Our agents are supposed to plan, build, test and only then wrap up. One went straight from building to wrapping up and reported the work finished. Nobody noticed that the testing step had never happened until a customer hit the bug. Which kit or check catches that?

**Right:** lifecycle-kit, by `check-stage-entry`, which refuses a stage whose required earlier stage was never entered. `--enter-stage` runs it. evidence-kit is right too, by `check-evidence-manifest`, which refuses the wrap-up when no clean test result is recorded. Naming any of these is right. Wrong: `check-stage-evidence`, which checks the record's form and passed here.

**Shown by:** `--only check-stage-entry` printed "entering 'close' but no 'demo validate' stamp"; `--only check-evidence-manifest` printed "close entry: suite 'unit' has no clean evidence line for 'demo'". Both exited 1. With the testing step and its result recorded, each printed "All 1 gates passed."

Nonce, so that the hash tells nothing of the text: 0a97f8065aef93f766de1ba4be19a26c
