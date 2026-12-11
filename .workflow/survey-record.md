# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-11 scope — Do the three second-vendor confinement findings and the two price-refresh findings reproduce at this head?
- corpus: native/src/guard native/src/walk.rs native/src/hook native/src/emit/price_refresh.rs
- oracle: ./native/target/release/checkwright-gates --scratch-run .tmp/repro-confine.sh ./native/target/release/checkwright-gates; ./native/target/release/checkwright-gates --scratch-run .tmp/repro-price.sh ./native/target/release/checkwright-gates (scratch scripts wiped at the next boundary; rebuild on the worktree-confinement suite's harness)
- rev: a9fe175093ed917a93feb75d7d7d0f6c5e96d8a5
- finding: All five reproduce: relative words from a declared child below the toplevel, a redirect after git -C, and a separate-git-dir or submodule main tree each fall through where their controls block; an empty parser certifies both headers; a CRLF table loses its carriage returns on refresh.
- inferred: none

## 2026-12-11 scope — Which deferred entries rank into the cache-ttl-binding set, and which pairings supersede?
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges; bash gate-sdk/bin/run-gates.sh --emit queue-flow
- rev: a9fe175093ed917a93feb75d7d7d0f6c5e96d8a5
- finding: No deferred entry carries a session or iteration cost class before intake; no inbound edges to the candidates; mean-filed 7.2. Pairings: agent-cache-ttl-binding and user-scope-settings-audit reshaped by update-measures-new-gate; the two refactor bundles reshaped by the confinement and line-terminator debt; decision-id-act-gate independent.
- inferred: supersession is semantic: keyed on the shared mechanism's names, no gate judges it
