# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-01 scope — Which deferred entries lead and join scheduled-audits-pass, and does any candidate carry inbound citations or a superseding entry?
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: cb05f4f9deee3bdc3c7305b8485b9994e68824eb
- finding: Over the Deferred and Icebox sections at the boundary: no deferred row carries a session or iteration cost class and none reaches the recurrence threshold; scheduled-judged-audits is the only roadmap entry not gated outside the tree. No candidate has an inbound edge. Supersession: none for the set; command-liveness-flags-fences touches the same gate as command-liveness-quote-blocks but a different round, independent.
- inferred: the supersession pairings, read by grep over each candidate's edited names
