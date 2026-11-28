# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-11-28 scope — do duplicate-text-reader-defects' reader defects reproduce on HEAD
- corpus: native/src/gates/duplicate_text.rs native/src/spec.rs
- oracle: ./native/target/release/checkwright-gates --scratch-run .tmp/dtprobe-scripts/probe.sh
- rev: acf9544d9b3ff79c700ef481bfcefc7809a79f8c
- finding: probe over five scratch trees at MIN_WORDS=6: all four reproduce. a.md beside ./a.md and a symlink alias each red against themselves; a repeated prefix reports runs of 6 and 9 where one run of 10 is owed; a tilde fence is compared as prose; front matter holding a backtick fence line hides the body, clean where red is owed
- inferred: the alias fix can reuse walk.rs's crate-wide canonicalize helper; walk_prose_multi's callers are canon-kit gates only (duplicate_text, manifest_count, provenance_seam), so the shared-walker fixes reach canon-kit and the crate

## 2026-11-28 scope — which deferred entries rank for an adopter-led canon-kit set
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: acf9544d9b3ff79c700ef481bfcefc7809a79f8c
- finding: no deferred entry is cost-class session or iteration; no recurrence reaches threshold 2; the three candidates carry no inbound edge and pair with nothing; gate-sdk carries the most board rows (5), lifecycle-kit 4; mean-filed 3.4
- inferred: supersession by name grep over the Deferred and Icebox sections for duplicate-text, fence, front matter, inject.sh, marker, drain-exempt, assertion B
