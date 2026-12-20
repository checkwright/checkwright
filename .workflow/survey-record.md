# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-20 scope — Which deferred rows rank first tier at this boundary, and what cites each candidate unit
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: 383943feb61bb8aaded6c8a3fe0a963877e64018
- finding: First tier, the cost-class rows session or iteration in the Deferred section: suite-reuse-reach alone (iteration/low, evidence-kit). Inbound edges: record-tree-required-mode and producer-record-clause-tree cite each other, record-tree-required-mode cites powershell-record-tree-line; producer-hold-cross-repo cites the retired producer-record-misfiled-tree as the landed converse case. No Deferred entry reaches the recurrence threshold.
- inferred: none

## 2026-12-20 align — Which git verbs of the act set reach a nested work tree from a containing checkout, for producer-hold-cross-repo's held set
- corpus: native/src/guard/rules/liveness.rs
- oracle: git 2.56.1 sandbox: each verb run from the containing checkout against a nested other-repository clone and a nested linked worktree, nested path ignored and not, then a check that a file inside the nested tree was removed or written
- rev: 6a4cece3e441488ca96aefc47dd8e99c567bab39
- finding: Reach nested: clean with -ff and d (and x where the nested path is ignored), apply and am, with or without --index, writing a patched file inside the nested tree. Do not reach with an untracked nested tree: stash -u and -a, mv and rm naming nested or dot, checkout and restore of dot, reset --hard, switch, merge, rebase, single-force clean. Where a ref carries a tracked path under the nested location (the fixture in the producer rule's gate test, the new-path-under-the-nest block), checkout, switch -d, reset --hard, merge, rebase, cherry-pick and restore --source all write it into the nested tree.
- inferred: none: every row was run

## 2026-12-20 build — Whether mv and rm from a containing checkout reach a nested work tree, re-probing align's row for producer-hold-cross-repo
- corpus: native/src/guard/rules/liveness.rs
- oracle: git 2.56.1 sandbox: git mv and git rm -r run from the containing checkout on a directory at or above a nested linked worktree, the nest ignored by .gitignore or info/exclude and untracked, then tracked as a gitlink; stash -u and -a in each shape; then a check whether the nested tree's files moved or were removed
- rev: 21d149bfc602ef938940717af0629b5f268e13c7
- finding: Corrects align's mv row: git mv of a directory at or above the nest moves the nest's files with it, ignored and untracked included. git rm -r of the parent leaves an ignored, untracked nest. A nest tracked as a gitlink is deleted by git rm and moved by git mv. stash -u and -a reach it in no shape, gitlink included.
- inferred: none: every row was run
