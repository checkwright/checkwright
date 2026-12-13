# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's surface-declared sections, in the note's grammar.

## New and tightened gates

- `check-gamma` — landed new, well-formed. Problem: a malformed thing passed. Probe: `grep -rn thing .` — a hit means you are affected. Add the thing.

## Knob changes

- `GATE_SDK_EXAMPLE` — a backticked lead, the knobs rule. Problem: no way to set the example. Probe: none, no consumer meets it until it opts in. Nothing to do.

## Gate-authoring changes

- **skeleton** — a bolded lead, the authoring rule. Problem: a shadowed gate drifted from the skeleton. Probe: `ls scripts/*.gate` — a shadowed gate means you are affected. Re-copy the skeleton.

## Behavior changes

- **guard-kit rule `git_c_root`** — an accumulating surface whose every section reads. Problem: a root-relative call slipped through. Probe: none, every consumer meets it. Nothing to do.
