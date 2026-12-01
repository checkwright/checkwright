# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-01 scope — Which deferred entries rank into the bundled adopter-and-CI unit set, and what pairs or supersedes them?
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: 9b2392e71f02c441910893ad426ae43e91d76a05
- finding: Corpus is the Deferred section, 46 entries after the inbox drain. Tier 1 (session/iteration cost): macos-legs-non-blocking, validate-concurrent-with-ci, validate-reuses-ci-verdicts, all iteration/high, the only non-event rows. No entry at the recurrence threshold. Inbound edges: commit-msg-range-scan<->commit-msg-width-knob, runner-member-ordering<->require-applicable-knob, init-gates-dir-knob->init-agent-file-knob, delegation-install-arm<->kit-adopt-arms; installer-untracked-binary bundles install-hooks-linked-worktree and install-hooks-foreign-path (outside the lead's pool). Reshaped pairs: init-agent-file-knob before delegation-install-arm (same agent-file resolution); doctrine-candidates-unit and consumer-restates-gate both move DOCTRINE.md digests; installer-queue-seed-keying, init-doctrine-only-mode and init-gates-dir-knob share init.rs seed planning; macos-legs-non-blocking reshapes icebox install-smoke-sh-matrix; validate-reuses-ci-verdicts adjoins icebox gate-battery-result-cache and validate-suite-wall-clock-unowned.
- inferred: per-unit build sizes are the entries' own inferred estimates
