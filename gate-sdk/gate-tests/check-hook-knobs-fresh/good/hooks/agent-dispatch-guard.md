# Agent dispatch guard

<!-- hook-knobs:begin -->

| Knob | Kit | Shape | Default |
| --- | --- | --- | --- |
| `DELEGATION_KIT_READONLY_TYPES` | delegation-kit | indexed | (empty) |
| `DELEGATION_KIT_MUTATING_TYPES` | delegation-kit | indexed | (empty) |
| `DELEGATION_KIT_REQUIRE_ROOT` | delegation-kit | scalar | `off` |
| `DELEGATION_KIT_REQUIRE_TIER` | delegation-kit | scalar | `off` |
| `DELEGATION_KIT_AGENT_DIR` | delegation-kit | scalar | `.claude/agents` |
| `DELEGATION_KIT_TIER_MODEL` | delegation-kit | indexed | (empty) |
| `DELEGATION_KIT_BRIEF_PAYLOAD` | delegation-kit | scalar | `off` |
| `DELEGATION_KIT_BRIEF_RULES` | delegation-kit | scalar | (empty) |
| `GATE_SDK_NATIVE_BIN` | gate-sdk | scalar | `native/target/release/checkwright-gates` |

<!-- hook-knobs:end -->
