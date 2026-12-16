# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's surface-declared sections, in the note's grammar.

## New and tightened gates

- `check-gamma` — landed new, well-formed. Problem: a malformed thing passed. Probe: none, every consumer meets it.
- `check-bare` — tightened. Problem: a miss. Probe: `checkwright-gates check-bare` — a finding means you are affected.
- `check-only` — tightened. Problem: a miss. Probe: `bash gate-sdk/bin/run-gates.sh --run --only check-only` — a finding means you are affected.
- `check-piped` — tightened. Problem: a miss. Probe: `./scripts/checkwright-gates check-piped | grep thing` — a hit means you are affected.
- `check-chosen` — tightened. Problem: a miss. Probe: `GATE_SDK_NATIVE_BIN=./scripts/checkwright-gates bash gate-sdk/bin/run-gates.sh check-chosen` — a finding means you are affected.
- `check-twin` — tightened. Problem: a miss. Probe: `pwsh -File gate-sdk/bin/run-gates.ps1 --only=check-twin` — a finding means you are affected.
- **guard-kit rule `git_c_root`** — a bolded lead, the pending-surface shape nothing read at commit.

## Knob changes

- GATE_SDK_EXAMPLE — an unbackticked lead, the knobs rule refuses it.

## Behavior changes

- **guard-kit rule `git_c_root`** — the shape this section takes. Problem: a miss. Probe: none, every consumer meets it.
- a behavior bullet with no bold lead token at all.
- **a missing problem** — what moved. Probe: `git log -1` — an error means you are affected.
- **a bare probe** — what moved. Problem: a miss. Probe: run git log and look.
