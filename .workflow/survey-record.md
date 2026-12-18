# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-18 scope — Which Deferred candidates named by the iteration's direction did an adopter ask for, what does each cost, and what cites it
- corpus: TASK-QUEUE.md
- oracle: the queue-edges arm and each entry's provenance sentence
- rev: 7db889dd1aac36e9ad0410a15110e04f6c0e6f01
- finding: Candidates: always-loaded-rules-census, docs-cochange-gate, adoption-health-survey, roster-reading-settings, adopter-support-gaps, speckit-default-catalog, exemption-class-knob-listing, windows-config-hook-double-run, parallel-build-batches, suite-reuse-reach, context-census-handoff-reading, crate-tests-touch-the-machine, member-command-workspace-build, task-id-source. Adopter-asked by provenance: always-loaded-rules-census, docs-cochange-gate (start condition unmet), roster-reading-settings, context-census-handoff-reading, member-command-workspace-build, task-id-source; an adopter's catalog input waits on adoption-health-survey's spec. Not adopter-asked: adopter-support-gaps, speckit-default-catalog, exemption-class-knob-listing, windows-config-hook-double-run. First rank tier (iteration class): parallel-build-batches (high); context-census-handoff-reading, suite-reuse-reach, crate-tests-touch-the-machine (low). Inbound edges: exemption-class-knob-listing cites roster-reading-settings; crate-tests-touch-the-machine cites parallel-build-batches. No candidate reaches recurrence threshold 2. crate-tests premise re-run: 143 native/src files call temp_dir().
- inferred: build-session costs are the entries' own inferred figures

## 2026-12-18 align — Which files do the adopter-efficiency batches B0 to B4 share, per their amendment rosters and the crate's temp_dir callers
- corpus: TASK-QUEUE.md
- oracle: git grep -l temp_dir() over native/src, and each amendment's Existing sections updated roster
- rev: 0e99a7da311ba8b5138f0fd98d4627a6b55d6c51
- finding: B0 touches 143 native/src files calling temp_dir() plus 14 under native/tests. Of the crate files B2 and B3 name, temp_dir() is called in knobs/mod.rs, knobs/gate_sdk.rs, emit/mod.rs, emit/feature_roster.rs (B2) and emit/context_census.rs (B3); gates/member_command.rs and gates/mod.rs (B2) do not. B1 and B4 share lifecycle-kit/SPEC.md (different sections) and with every batch the release declarations, the queue Done moves, llms-full.txt and the ceiling file; B1 and B4 also share docs/footprint.md and docs/value.md, both editing a template. B1 does not reach check-crate-arms, so B1 and B2 share no file.
- inferred: none
