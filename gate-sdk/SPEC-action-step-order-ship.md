# SPEC amendment — check-action-step-order ships

`check-action-step-order`'s rule is generic, and only its two values are one tree's practice. Today the member is consumer-declared: its descriptor sits in this tree's `scripts/`, and its values are `GATE_LOCAL_*` descriptor knobs. So an adopter wanting the rule must declare it by hand, which substrate parity's assertion B will refuse. This amendment ships the descriptor from `gate-sdk/checks`, promotes the two values to kit knobs that default empty, and leaves this tree binding its own.

## What changes

### (1) The descriptor ships from gate-sdk {mechanical} {user-facing: the queue entry's deliverable}

`scripts/check-action-step-order.gate` moves to `gate-sdk/checks/check-action-step-order.gate`, and the member's owner in `gates::REGISTRY` becomes `gate-sdk`. The descriptor declares `# install: on-surface`, as its `check-action-*` siblings do, and `# armed-by: GATE_SDK_STEP_ORDER_ACTION`. Its `# knob:` lines go. The fixture pair and `check-action-step-order.test.sh` move from `scripts/gate-tests/` to `gate-sdk/gate-tests/`, and each case binds the two knobs the way a kit gate's cases do.

### (2) The two values become gate-sdk knobs that default empty {design-bearing} {user-facing: the queue entry's deliverable}

`GATE_LOCAL_STEP_ORDER_ACTION` becomes `GATE_SDK_STEP_ORDER_ACTION` (scalar, default empty). `GATE_LOCAL_STEP_ORDER_PROGRAMS` becomes `GATE_SDK_STEP_ORDER_PROGRAMS` (indexed, default empty). Both join gate-sdk's static knob table and §Layout and configuration's roster. The existing clean skip is unchanged: either knob empty is a not-applicable clean line naming the empty knob.

The armed-by knob is the action, since the action names what the rule orders. A tree that binds the action and leaves the programs empty reads not applicable at run time, and the inert line counts it there.

### (3) The section's ship paragraph is replaced {mechanical}

§check-action-step-order's paragraph opening "It is the declaring tree's own gate and does not ship" is replaced. **Not yet applied.**

> **It ships, dormant until a tree binds both values.** No kit template calls a toolchain, so the kit ships the rule and neither value. `# install: on-surface` leaves its registration to the adopter, who opts in on a tree carrying Actions workflows, and `doctor` names it disarmed once registered until `GATE_SDK_STEP_ORDER_ACTION` is set.

The closing tier paragraph names `gate-sdk/checks/check-action-step-order.gate`. This tree's binding moves to `scripts/gate-sdk-config.knobs`, which keeps the action `./.github/actions/toolchain` and the programs `cargo`, `rustc`, `rustup`, `rustdoc`, `rustfmt` and `clippy-driver`.

### (4) Tests {mechanical}

The moved pair stays green under gate-sdk's fixture runner, and the moved `.test.sh` still holds the two empty-knob cleans. `check-install-disposition` holds the new `# install:` and `# armed-by:` lines.

## Producers and consumers

- **The descriptor.** gate-sdk produces it. `init` reads its `# install: on-surface` line and does not register it, and `doctor`'s disarmed reading reads it where the adopter has registered it.
- **The knobs.** The knob resolver produces them, and `native/src/gates/action_step_order.rs` reads them.
- **This tree.** It binds both knobs in `scripts/gate-sdk-config.knobs`, and its `scripts/gates.list` member now resolves to the kit.

## Existing sections updated

- `gate-sdk/SPEC.md` — §check-action-step-order spells the knobs (delta 2) and replaces the ship paragraph and the tier paragraph's descriptor path (delta 3). §Layout and configuration's knob roster gains the two knobs (delta 2).
- `gate-sdk/README.md` and `docs/gate-sdk/README.md` — the gate roster gains the member (delta 1).
- `gate-sdk/smoke/install.sh` — the member is declared `# unregistered:` and `# smoke-unregistered:`, the scratch consumer binding no step-order action (§check-gate-substrate-parity assertion I; delta 1).
- `native/src/knobs/gate_sdk.rs` — the two knob rows (delta 2).
- `docs/gate-sdk/SPEC.md` — the mirror, regenerated (deltas 2, 3).
- `native/src/gates/mod.rs` — the owner becomes `gate-sdk`, and the knob slice is respelled (deltas 1, 2).
- `native/src/gates/action_step_order.rs` — reads the respelled knobs (delta 2).
- `scripts/check-action-step-order.gate` — moves to `gate-sdk/checks/` (delta 1).
- `scripts/gate-tests/check-action-step-order.test.sh` — moves to `gate-sdk/gate-tests/` with the pair (delta 1).
- `scripts/gate-sdk-config.knobs` — binds the two knobs (delta 3).
- `TASK-QUEUE.md` — the entry's body spells the retired knobs (delta 2).

## Retired spellings

- `GATE_LOCAL_STEP_ORDER_ACTION` — the action knob, respelled `GATE_SDK_STEP_ORDER_ACTION` (delta 2).
- `GATE_LOCAL_STEP_ORDER_PROGRAMS` — the program set, respelled `GATE_SDK_STEP_ORDER_PROGRAMS` (delta 2).
- `the declaring tree's own gate and does not ship` — the ship paragraph's old claim (delta 3).

## Definition of Done

- The member resolves from `gate-sdk/checks` on this tree, with the same verdict as before.
- `--emit knob-roster` lists both knobs with empty defaults.
- gate-sdk's fixture suite is green with the moved pair, and so is the consumer smoke.
- No tracked file spells a retired knob outside the queue's history.
