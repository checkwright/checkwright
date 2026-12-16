# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-16 scope — Which deferred entries does the scope ranking for the iteration after receiver-trust-pass weigh, and what cites them?
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: 567b9638e85aae6a2164282e84e10956d6bb481f
- finding: Read at 567b9638e over the Deferred section, 64 entries. First tier (iteration class): decision-durability-capture (high), crate-tests-intel-floor and intel-macos-target-retire (low); no session class. No deferred entry reaches the recurrence threshold 2. Inbound sums are thin: intel-macos-target-retire cites crate-tests-intel-floor and intel-smoke-timeout, both mooted by it; item-spend-limit is an instance of kpi-loop-doctrine. High event rows: release-pin-lag, front-door-registry-bound, member-command-workspace-build, user-scope-settings-audit, task-id-source, adoption-health-survey, packer-declaration-source, codex-plugin-hook-discovery.
- inferred: unit costs are the entries' own inferred sizes

## 2026-12-16 scope — Which tracked surfaces name the x86_64-apple-darwin target or its runner, and does its download count show use?
- corpus: native installer scripts .github docs gate-sdk
- oracle: git grep -l -i -e x86_64-apple-darwin -e macos-15-intel -e 'intel leg' -- native installer scripts .github docs gate-sdk
- rev: 567b9638e85aae6a2164282e84e10956d6bb481f
- finding: Read at 567b9638e: native/targets.list, native/runners.list, platform-legs.yml (install-smoke-sh-macos-intel and the roster-derived matrices), both bootstraps in installer/bin, docs/requirements.md's platforms table, docs/install-parity-contracts.md, installer/SPEC.md's Intel-leg sentences, native/src/gates/install_platforms.rs and the check-install-platforms fixtures; docs/llms-full.txt and docs/installer/SPEC.md are generated, and the v0.26.0 post is published history. Release archives read through the releases API 2026-12-16: 69 downloads over 64 releases, at most 2 in one, against 72 for arm64 macOS and 70 to 71 for Windows.
- inferred: the npm and package routes show no host architecture, so that no adopter runs the target is inferred
