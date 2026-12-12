# SPEC amendment: crate-arms-per-package

Pairs `crate-arms-per-package`. A workspace build unifies features across its members, so a member that compiles only because a sibling enabled a feature passes the unified build and the battery, then fails its own release build. Catching it means building each member alone, a step whose spelling is the consumer's toolchain. This amendment adds a kit-shipped gate that runs a consumer command once per declared member.

**Direction (queue entry, and the lead's dispatch pre-ruling 3):** an opt-in per-package arm, consumer-selectable and off by default; each adopter feature takes a consumer command or glob knob, is language-neutral, is off when empty, and the shipped kit names no tool, at the smallest contract an adopter can bind today.

**Settled here.**

- **A new kit member, not an arm of `check-crate-arms`.** The entry names that gate's section as the home, but its descriptor is this tree's own `scripts/check-crate-arms.gate` and its arms name one toolchain's commands, so an arm there reaches no adopter and breaks pre-ruling 3. A language-neutral member gate-sdk ships carries the same deliverable. Probe: `ls gate-sdk/checks | grep crate` prints nothing; `head -1 scripts/check-crate-arms.gate` couples the crate's own paths.
- **One spawn per member, the member path its last argument.** The kit enumerates members by glob, so a workspace's membership is a consumer glob, not a manifest the kit parses.
- **The tier is `align-only`.** A per-member build is the slowest arm a consumer can bind, so no commit pays it; the full battery runs it.

**What the tree does today**, each with the probe that settled it:

- `check-crate-arms` runs the unified lint and test arms over `GATE_SDK_NATIVE_CRATE` and an opt-in fourth arm through `GATE_SDK_CRATE_TARGET_LINT_CMD`; nothing iterates members. Probe: gate-sdk/SPEC.md §check-crate-arms.
- The pruned-walk glob match the config sweep uses is reusable. Probe: `native/src/gates/config_surface.rs`'s `walk::pattern_match` call.

## What changes

### (1) check-member-command {design-bearing} {user-facing: the lead's dispatch pre-ruling 3, a consumer command and glob knob, off when empty}

**Not yet applied.** gate-sdk/SPEC.md gains a section after §check-crate-arms:

> ### check-member-command
>
> **Each declared member passes the consumer's command on its own.** A build that unifies its members' settings hides a member that works only beside a sibling, which its own release build then finds. `GATE_SDK_MEMBER_CMD` names the command, a command knob, and `GATE_SDK_MEMBER_GLOB[]` the members, indexed globs over tracked paths matched as the config sweep matches, a member being each matching path. The command empty is dormant; the command set and the glob empty is exit 2 naming the glob knob.
>
> - **The spawn.** For each member in path order, the command runs from the toplevel, its argv split as every command knob is (§The knob file), with the member's path appended as its last argument, under `GATE_SDK_MEMBER_TIMEOUT` seconds each (default `600`, killed with every process it started). A spawn failure is exit 3.
> - **Red** is one finding per member whose run exits non-zero or outlives its bound, `member failed: <path> (exit <n>|timed out after <n>s)`, followed by the run's last 20 stderr lines and a `help:` line naming the reproduction, the command with the path appended.
>
> Its knobs are `GATE_SDK_MEMBER_CMD`, `GATE_SDK_MEMBER_GLOB` and `GATE_SDK_MEMBER_TIMEOUT`. **Fixture mode** needs none: a case's own knob file names a script under the case dir.
>
> **Honest limits.** The gate holds what the command checks; which settings a member builds with is the command's to choose. Members run one after another, so the gate's cost is their sum.

The descriptor is `gate-sdk/checks/check-member-command.gate`: `# graph: couples=knob:GATE_SDK_MEMBER_GLOB dir=one valve=none tier=align-only`, `# install: on-surface`, `# armed-by: GATE_SDK_MEMBER_CMD` and `# spec: gate-sdk/SPEC.md §check-member-command`; the command knob is no couple, since the derivation stops at a command and derives its kit file (§The `# graph:` manifest). The module is `native/src/gates/member_command.rs`, born native. §check-crate-arms gains one sentence: a per-member build is §check-member-command's, which a consumer binds alongside.

### (2) Knobs and rosters {mechanical}

**Not yet applied.** gate-sdk/SPEC.md §Layout and configuration gains `GATE_SDK_MEMBER_CMD` (a command knob, default **empty**: dormant), `GATE_SDK_MEMBER_GLOB` (indexed, default empty) and `GATE_SDK_MEMBER_TIMEOUT` (positive integer seconds, default `600`). `native/src/knobs/gate_sdk.rs` gains the rows (`Row::indexed` for the command and the globs, a scalar for the bound), and the gate's registry declaration in `native/src/gates/mod.rs` names all three. §The non-gate arm's sentence beginning "One gate spawns a consumer's command too" gains `check-member-command` and `GATE_SDK_MEMBER_CMD`. The undeclared-break-detector amendment edits the same sentence, so the first of the two to land rewrites it count-free ("Gates spawn a consumer's command too, outside that test, whose roster is arms: …", one clause per gate), and the later appends its clause.

### (3) Registration, fixtures and smoke {mechanical}

**Not yet applied.** `scripts/gates.list` carries `# unregistered: check-member-command — this tree's crate is one package`, and `gate-sdk/smoke/install.sh`'s heredoc the matching `# smoke-unregistered:` line (§check-gate-substrate-parity assertions I and J). `gate-sdk/gate-tests/check-member-command/` holds a `good/` case (two members whose script exits 0) and `bad/` cases (one member's script exits 1; the command set and the glob empty, exit 2).

## Producers and consumers

- **The member set.** Producer: the consumer's glob knob over the tracked tree. Consumer: this gate.
- **The command.** Producer: the consumer. Consumer: this gate, once per member.
- **The findings.** Consumer: the battery's output and exit; the adopter's CI step it replaces stays the adopter's to retire.

## Existing sections updated

- `gate-sdk/SPEC.md` — the new section and §check-crate-arms' pointer (delta 1), §Layout and configuration and §The non-gate arm (delta 2).
- `gate-sdk/checks/check-member-command.gate`, `native/src/gates/member_command.rs`, the gate registry in `native/src/gates/mod.rs` — the member (delta 1); `native/src/knobs/gate_sdk.rs` — the knob rows (delta 2).
- `gate-sdk/README.md`'s gate-roster block and `docs/gate-sdk/README.md`, its mirror — the new name, which §check-readme-roster holds (delta 1).
- The generated projections the new descriptor and section move: `docs/enforcement.md`, `docs/check-graph.html`, `docs/llms-full.txt`, `docs/requirements.md`, `docs/value.md` and `.workflow/surface-ceiling.txt`, each regenerated by its freshness gate's printed command (docs/generated-projections.md) (deltas 1–2).
- `scripts/gates.list`, `gate-sdk/smoke/install.sh`, `gate-sdk/gate-tests/check-member-command/` — registration and cases (delta 3).
- `docs/gate-sdk/SPEC.md` — the on-site mirror, regenerated (deltas 1–2).
- `<workflow-dir>/release-declarations.md` — a `## New and tightened gates` bullet for the new member, a `## Knob changes` bullet for its three knobs, and the bullet telling an adopter's own `gates.list` to register the member or declare `# unregistered:` against §check-gate-substrate-parity assertion I, at the build that lands delta 1 (deltas 1–3).

## Retired spellings

- None — this amendment adds a member and three knobs and retires no spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Merged with no information lost** — the merged spec reads as one document.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Gaps filed** — cross-component gaps found during the work filed as debt.
- [ ] **Entry moved** — `crate-arms-per-package` moves to Done once the battery, gate-sdk's fixtures and smoke and the crate tests are green.
