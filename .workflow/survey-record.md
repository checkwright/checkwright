# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-03 scope — Which deferred entries pair with the adopter-asked unit set (supersession), and does any deferred row carry a session/iteration cost class or a threshold recurrence?
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges; grep -n -E 'check-commit-(msg|subject)|msg-patterns|check-tree-terms|PRUNE|walk_pruned|generic ruleset|STAGE_MAP' TASK-QUEUE.md
- rev: 709fba2b740d807f4c2aa111ee62781f2f76ce77
- finding: Over the Deferred and Icebox sections: no session or iteration cost class and no entry at the recurrence threshold of 2. Reshaped pairings: check-text-shape-arm with msg-patterns-exceptions-scopes (both add per-rule-id attributes to the # rule: grammar); commit-msg-historyless-records with commit-subject-width-only and commit-trailer-block-ban (records mode reaches both); tree-terms-prune-by-path with msg-patterns-exceptions-scopes (both narrow check-tree-terms' corpus) and with walk-non-utf8-pruned-find (same pruned walk). The three guard rules share guard-kit's generic ruleset, independent. stage-map-unknown-refusal is adopter-asked and outside the directive's list.
- inferred: the cost of each pairing's overlap; pairings are judged from entry bodies, not run
