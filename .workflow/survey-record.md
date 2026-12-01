# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-01 scope — Which deferred entries rank into the bundled adopter-and-CI unit set, and what pairs or supersedes them?
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: 9b2392e71f02c441910893ad426ae43e91d76a05
- finding: Corpus is the Deferred section, 46 entries after the inbox drain. Tier 1 (session/iteration cost): macos-legs-non-blocking, validate-concurrent-with-ci, validate-reuses-ci-verdicts, all iteration/high, the only non-event rows. No entry at the recurrence threshold. Inbound edges: commit-msg-range-scan<->commit-msg-width-knob, runner-member-ordering<->require-applicable-knob, init-gates-dir-knob->init-agent-file-knob, delegation-install-arm<->kit-adopt-arms; installer-untracked-binary bundles install-hooks-linked-worktree and install-hooks-foreign-path (outside the lead's pool). Reshaped pairs: init-agent-file-knob before delegation-install-arm (same agent-file resolution); doctrine-candidates-unit and consumer-restates-gate both move DOCTRINE.md digests; installer-queue-seed-keying, init-doctrine-only-mode and init-gates-dir-knob share init.rs seed planning; macos-legs-non-blocking reshapes icebox install-smoke-sh-matrix; validate-reuses-ci-verdicts adjoins icebox gate-battery-result-cache and validate-suite-wall-clock-unowned.
- inferred: per-unit build sizes are the entries' own inferred estimates

## 2026-12-02 align — Which of the iteration's 19 amendments disagree with the tree, the canonical specs or each other?
- corpus: gate-sdk installer evidence-kit lifecycle-kit canon-kit doctrine-kit delegation-kit native
- oracle: four read-only audit sweeps, one per component group, plus bash gate-sdk/bin/run-gates.sh --run (175 green before and after)
- rev: 9e0847b2c38667eaf722477cd020e46f1283464e
- finding: Mechanical: rosters missing generated mirrors and reader sentences, a few author counts, and one false negative claim each in the range-scan, restates-gate and doctrine-candidates amendments, corrected in place. Design-shaped, left open: reuse-versus-concurrent validate ordering, the skipped-suffix on the FAILED line versus upgrade-smoke red_set, untracked-binary delta 2 unneeded since the runner already exports the binary, queue-seed census versus evidence manifests, delegation default target versus operative-residency (a), image-pinning couples token on a list knob.
- inferred: the roster-miss lists are by probe over the tree and not asserted complete
