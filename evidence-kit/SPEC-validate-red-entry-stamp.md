# SPEC amendment: validate-red-entry-stamp

Pairs `validate-red-entry-stamp`. A validate session that ends without an evidence line leaves the next stage's entry stamp uncommittable. `--enter-stage build` after a validate stamp writes the stamp with `check-stage-entry` green, and `check-evidence-manifest`'s assertion (C) then refuses the commit, since (C) arms on any cursor past validate. The entry and its pre-commit gate disagree. This amendment moves the refusal to the entry, where lifecycle-kit already places a downstream kit's precondition, by wiring the manifest gate at every stage key that can follow validate, not at `close=` alone.

**Why the entry, and not validate's exit or a narrowed (C).** lifecycle-kit/SPEC.md §bin/enter-stage.sh states the placement: a downstream kit whose gate is the real precondition for a stage wires itself on `LIFECYCLE_KIT_ENTRY_PREFLIGHT`, turning a would-be pre-commit deadlock into a loud refusal at the entry. Validate has no exit hook; a stage ends at its successor's entry. Narrowing (C) to the close cursor would make it a subset of (A), which already demands the full green block there, and would leave a red validate's missing line unread until close.

**What the tree does today**, each bullet with the probe that settled it:

- (C) arms where a validate stamp exists, the stage is not validate and the iteration has no line. Probe: `grep -n "have_validate && stage" native/src/gates/evidence_manifest.rs`.
- The manifest gate is wired at `close=` alone, in this repo's knobs and in the integration paragraph; no other tracked surface wires it. Probe: `git grep -n "check-evidence-manifest" -- scripts/lifecycle-config.knobs evidence-kit/SPEC.md evidence-kit/README.md lifecycle-kit/SPEC.md`.
- A suite line is written by `--run-validate` on a red run too, `verdict=new-failures`, so (C) asks that validate ran its suites, not that they passed. Probe: evidence-kit/SPEC.md §Evidence manifest, the suite line's `verdict=` field.
- A pre-flight runs against the candidate temp state file, the prospective stamp appended, so the gate sees the cursor the stamp would make. Probe: `grep -n "candidate temp state" evidence-kit/SPEC.md lifecycle-kit/SPEC.md`.
- `check-stage-entry` (A) requires only the predecessor stamp, so build, close and, on a loop-back, spec or align may follow validate; scope follows close, whose entry (A) already holds to the green block. Probe: lifecycle-kit/SPEC.md §check-stage-entry.
- evidence-kit's README names the `close=` wiring nowhere. Probe: `grep -n "close=" evidence-kit/README.md` finds none.

## What changes

### (1) The manifest gate is wired at every entry that can follow validate {design-bearing} {user-facing: `--enter-stage` past a validate stamp with no evidence line refuses at the entry, naming `--run-validate`, where the commit used to red}

**Not yet applied** — evidence-kit/SPEC.md §lifecycle-kit integration, the paragraph opening "**`check-evidence-manifest` is wired at `close=`**", becomes:

> **`check-evidence-manifest` is wired at every stage key that can follow validate, `spec=`, `align=`, `build=` and `close=`**, its command naming the *gate* rather than a path, and the manifest after it: `<stage>=<name-resolving front end> check-evidence-manifest <manifest>`. §check-evidence-manifest owns the front end and the trap an entry naming a declaration path falls into. The entry's candidate cursor arms the gate's assertions *before* the stamp is written. At `close=`, assertion (A) refuses missing green evidence, pointing at `--run-validate`. At every key, assertion (C) refuses a validate stamp with no evidence line, so a validate that recorded nothing is a refusal at its successor's entry rather than an uncommittable stamp. Unwired, each is a deadlock at pre-commit: the stamp is written, and the commit that carries it reds on the same gate. Before an iteration's validate stamp the gate holds only its grammar, so the early keys cost one invocation and refuse nothing. The wiring is belt-and-braces behind the validate skill's `--run-validate` step, not a replacement for it. `scope=` is not wired: close's entry already held the iteration, and the boundary truncation empties the manifest the next scope reads.

lifecycle-kit/SPEC.md §bin/enter-stage.sh's sentence "A downstream kit whose gate is the real precondition for a stage wires itself here, as evidence-kit's manifest gate does for close entry." becomes "…, as evidence-kit's manifest gate does for every entry past validate."

### (2) The README names the wiring {mechanical}

**Not yet applied** — evidence-kit/README.md's Optional step 1 gains, after its first sentence:

> Then wire `check-evidence-manifest` on `LIFECYCLE_KIT_ENTRY_PREFLIGHT` at `spec=`, `align=`, `build=` and `close=`, spelled as step 5 spells its entries, so an entry past a validate that recorded nothing refuses instead of writing a stamp its commit cannot carry.

### (3) This repo's wiring and the test {mechanical}

**Not yet applied** — `scripts/lifecycle-config.knobs` gains the `spec=`, `align=` and `build=` entries beside the existing `close=` one, each `gate-sdk/bin/run-gates.sh --only check-evidence-manifest -- .workflow/validate-evidence.txt`. `lifecycle-kit/gate-tests/preflight-valve.test.sh`, the suite that already drives `--enter-stage` against a pre-flight knob, gains a case: an iteration holding a validate stamp and no manifest line, a `build=` entry naming the manifest gate, and `--enter-stage build` refused at exit 1 with the state file unchanged; the same case with one `verdict=new-failures` line admits the entry.

## The seam

Kit mechanism: (C) itself and the integration paragraph's recommended keys. Consumer config: which keys a consumer wires, on `LIFECYCLE_KIT_ENTRY_PREFLIGHT`, which lifecycle-kit keeps generic and empty by default.

## Producers and consumers

- **The entry refusal.** Producer: `--enter-stage`, running the wired entry against the candidate state. Consumer: the session, which reads the finding's remedy, `--run-validate`, and the valve where a consumer arms one (lifecycle-kit/SPEC.md §bin/enter-stage.sh).
- **The enabling config.** This repo's `scripts/lifecycle-config.knobs` sets the new entries (delta 3), so a deployed configuration exercises the refusal.
- **Point 2, roster-holding readers.** The integration paragraph's key list and lifecycle-kit's sentence naming the wiring (delta 1). Probe: `git grep -n "close entry\|close=" -- evidence-kit lifecycle-kit/SPEC.md`.
- **Point 5, narrowing.** No assertion narrows; the red condition (C) already holds moves from the commit to the entry. A new red at `spec=`, `align=` and `build=` entries: a validate stamp with no line for the iteration.
- **Fields.** None added.

## Existing sections updated

Roster probe: `git grep -n -e "ENTRY_PREFLIGHT" -e "close entry" -- evidence-kit lifecycle-kit scripts` over both kits and this repo's config.

- `evidence-kit/SPEC.md` §lifecycle-kit integration (delta 1), and its producers-and-consumers bullet for the evidence line, whose "by close-stage entry via that gate" becomes "by every entry past validate via that gate" (delta 1).
- `lifecycle-kit/SPEC.md` §bin/enter-stage.sh (delta 1).
- `evidence-kit/README.md` Optional step 1 (delta 2).
- `scripts/lifecycle-config.knobs` and `lifecycle-kit/gate-tests/preflight-valve.test.sh` (delta 3).
- `.workflow/release-declarations.md` — a Behavior changes bullet led by `LIFECYCLE_KIT_ENTRY_PREFLIGHT`, naming the recommended keys a consumer adds (delta 1).
- `docs/evidence-kit/SPEC.md` and `docs/lifecycle-kit/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — no gate, knob or assertion is renamed; the wiring gains keys.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the README step names the keys and the spelling and carries no grounds.
- [ ] **Merged with no information lost** — the keys are named once, in the integration paragraph, and lifecycle-kit points at it.
- [ ] **Amendment deleted** — this file removed on merge (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `validate-red-entry-stamp` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
