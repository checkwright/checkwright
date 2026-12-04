# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-05 scope — How wide is the ubiquitous-language-audit divergence-row rename surface?
- corpus: gate-sdk/SPEC.md delegation-kit/SPEC.md guard-kit/SPEC.md queue-kit/SPEC.md lifecycle-kit/SPEC.md native/src
- oracle: grep -o -i -w -E 'lanes?|tracks?|standing lane' over the five SPECs; grep -rn -i -w -c lane native/src
- rev: 5e720317513ae3147969eeb48d1a6f36054b830c
- finding: lane/lanes 71 across the five SPECs (guard-kit 51, delegation-kit 11, gate-sdk 5, queue-kit 1, lifecycle-kit 1); track(s) 21 (queue-kit 12, lifecycle-kit 9); standing lane 1 (lifecycle-kit); native/src lane hits in run_guard_tests.rs (11), guard_variants.rs (2), guard_ps_variants.rs, roadmap.rs, gates/mod.rs; canon-kit already owns a glossary term table (CANON_KIT_GLOSSARY_FILE, check-surface-duplication), a home candidate for the term-list format
- inferred: which uses carry the test sense and which the queue sense, unread
