# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-11-29 scope — Which deferred entries lead the iteration-16 set, by board class and roadmap tier, and which pair by supersession?
- corpus: TASK-QUEUE.md
- oracle: ./native/target/release/checkwright-gates --emit queue-edges
- rev: b517f9e3e953c27b878df87c98c9992d703a79b9
- finding: Over the Deferred and Icebox sections: no session or iteration class row. Roadmap tier: companion-toolkit-profile gated on design-partner-preview's operator-hours install; scheduled-judged-audits next/adoption event/high, lifecycle-kit+delegation-kit, ungated. Fill: gate-sdk carries 7 rows. Inbound edges: none live on any candidate. Supersession: rust-orphan-module none; test-scope-plan reuses since-base corpus; manifest-name-deny-terms reshaped by test-scope-plan only under a native Cargo.toml read. Probe: native/src has 0 orphan .rs candidates.
- inferred: spec cost per candidate (rust-orphan-module, test-scope-plan, test-shard-merge) is the entries' own inferred estimate

## 2026-11-29 spec — Does any tracked Rust file in this repo's crates sit unreached by a target root's mod declarations?
- corpus: native reserve/crates
- oracle: a throwaway reachability walk from every auto-discovered root (src/lib.rs, src/main.rs, src/bin, tests, benches, examples, build.rs) following mod, inline mod and #[path] over a comment-and-literal-stripped view
- rev: ba3bd5af77a67b9f6255bf99076aabc829ca45e4
- finding: 433 of 433 tracked .rs reached (prune dirs and fixtures excluded), no orphan; check-rust-orphan-module bound over . lands green
- inferred: the walk approximates the code view; cfg_attr and include! were not exercised here
