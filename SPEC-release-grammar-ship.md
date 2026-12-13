# SPEC amendment — the release-grammar gates ship

Four gates are consumer-declared, with descriptors in this tree's `scripts/` and their contracts in installer/SPEC.md: `check-release-bump`, `check-tightened-gates-grammar`, `check-release-declaration-parity` and `check-release-table-fresh`. Yet their grammar knobs and the release declaration surface are already gate-sdk's. So an adopter that keeps release declarations and registers the gates reads them unresolved. This amendment ships the four from `gate-sdk/checks`, dormant until configured, and moves each gate's contract into gate-sdk/SPEC.md. installer/SPEC.md keeps what a note means to an upgrader.

## What changes

### (1) The four descriptors ship from gate-sdk, on-surface {mechanical} {user-facing: the queue entry's deliverable}

The four `scripts/check-*.gate` descriptors move to `gate-sdk/checks/`, and each member's owner in `gates::REGISTRY` becomes `gate-sdk`. Each declares `# install: on-surface`, since an adopter opts in to a release-note practice. The `# armed-by:` knob is `GATE_SDK_RELEASE_POSTS_DIR` for the first three and `GATE_SDK_RELEASES_PAGE` for `check-release-table-fresh`. Each `couples=` names its paths through `knob:` tokens and drops its literal `docs/…` globs, so a kit descriptor carries no publisher path. The fixture pairs and `.test.sh` files move from `scripts/gate-tests/` to `gate-sdk/gate-tests/`.

### (2) Three path knobs promoted, defaulting empty {design-bearing} {user-facing: the queue entry's deliverable, "defaulting dormant" read as empty}

| Retired | Promoted | Shape | Readers |
|---|---|---|---|
| `GATE_LOCAL_RELEASE_POSTS_DIR` | `GATE_SDK_RELEASE_POSTS_DIR` | scalar | the three declaration gates, `check-release-table-fresh`, the release-table arm, and this tree's `check-kit-ref-liveness` |
| `GATE_LOCAL_INSTALL_DOCS` | `GATE_SDK_INSTALL_DOCS` | indexed | the parity gate's Platforms section, and this tree's install-docs members `check-install-pin`, `check-install-toolchain`, `check-install-platforms` and `check-release-channel-parity` |
| `GATE_LOCAL_RELEASES_PAGE` | `GATE_SDK_RELEASES_PAGE` | scalar | `check-release-table-fresh`, the release-table arm |

All three join gate-sdk's static knob table and §Layout and configuration's roster, each defaulting empty. An empty knob is a not-applicable clean line naming it (§Output contract), for a gate. The release-table arm is no gate and keeps its exit 2 on a knob that names nothing (installer/SPEC.md §The releases table), as it did on an unset one. A gate reading the install pages with that knob empty reads its Platforms section as not applicable, and its other sections still judge. This tree binds all three in `scripts/gate-sdk-config.knobs`, and the knob declarations on `scripts/check-install-pin.gate` go.

### (3) The SPEC home moves to gate-sdk {design-bearing}

gate-sdk/SPEC.md gains four sections after §The declaration cohort: `### check-release-bump`, `### check-tightened-gates-grammar`, `### check-release-declaration-parity` and `### check-release-table-fresh`. Each carries the gate's contract out of installer/SPEC.md as it stands, rewritten into a kit SPEC's voice with no publisher path: invariant, inputs, red, clean, exits and honest limits. The moved passages are the gate paragraphs of these installer/SPEC.md sections:

- §Versioning — the derivable bump floor, from `check-release-bump` onward.
- §The upgrade contract — the grammar gate's binding and the sibling-gate paragraph.
- §The releases table — `check-release-table-fresh`'s comparison paragraph.

Each installer section keeps what a note means to an upgrader and the contract the gates enforce, and cites the gate-sdk section for the enforcement. Each descriptor's `# spec:` line points at its new gate-sdk section.

§The declaration cohort's opening paragraph calls the three members consumer-declared in its second sentence. The paragraph is replaced. **Not yet applied.**

> **Three members, `check-release-bump`, `check-tightened-gates-grammar` and `check-release-declaration-parity`, and what the cohort buys is the release-note declaration family off the shell substrate.** They were consumer-declared at the port and ship now, each under its own section below, with `check-release-table-fresh`'s beside them. The first-mover design every later tranche inherits is §check-gate-substrate-parity's assertion-B owner clause.

The cohort section's citation of `scripts/gate-tests/check-release-bump.test.sh` and §lib/declaration.sh's citation of `scripts/gate-tests/check-release-declaration-parity` respell to `gate-sdk/gate-tests/`.

### (4) Tests {mechanical}

The moved pairs and `.test.sh` files stay green under gate-sdk's fixture runner. Each also gains an empty-knob case reading not applicable. `check-install-disposition` holds the four `# install:` and `# armed-by:` lines.

## Producers and consumers

- **The descriptors and knobs.** gate-sdk produces them. `init` reads each descriptor's `# install: on-surface` line and does not register the gates. `doctor` names them disarmed where they are registered with an empty knob.
- **The gate code.** The gate modules and `native/src/emit/release_table.rs` read the promoted knobs.
- **This tree.** It binds the knobs in `scripts/gate-sdk-config.knobs`, and its `scripts/gates.list` members resolve to the kit.

## Existing sections updated

- `gate-sdk/SPEC.md` — gains the four gate sections, and §The declaration cohort's opening paragraph is replaced and its test-path citation respelled (delta 3). §lib/declaration.sh's fixture-pair path is respelled (delta 3). §Layout and configuration gains the three knobs (delta 2).
- `gate-sdk/README.md` and `docs/gate-sdk/README.md` — the gate roster gains the four members (delta 1).
- `gate-sdk/smoke/install.sh` — each of the four is declared `# unregistered:` and `# smoke-unregistered:`, the scratch consumer binding no release declaration surface (§check-gate-substrate-parity assertion I; delta 1).
- `native/src/knobs/gate_sdk.rs` — the three knob rows (delta 2).
- `installer/SPEC.md` — §Versioning, §The upgrade contract and §The releases table cite the gate-sdk sections in place of the moved gate paragraphs, and §The hosted install pin spells the promoted install-docs knob (deltas 2, 3).
- `docs/gate-sdk/SPEC.md` — the mirror, regenerated (deltas 2, 3).
- `docs/installer/SPEC.md` — the mirror, regenerated (deltas 2, 3).
- `docs/posts/2026-10-23-checkwright-v0-32-0.md` — a published release note naming the old knobs as history, left unchanged (delta 2).
- `native/src/gates/mod.rs` — the four owners become `gate-sdk`, and the knob slices are respelled (deltas 1, 2).
- `native/src/gates/release_bump.rs` — the respelled posts knob (delta 2).
- `native/src/gates/tightened_gates_grammar.rs` — the respelled posts knob (delta 2).
- `native/src/gates/release_declaration_parity.rs` — the respelled posts and install-docs knobs (delta 2).
- `native/src/emit/release_table.rs` — the respelled posts and releases-page knobs (delta 2).
- `native/src/gates/install_docs.rs` — the respelled install-docs knob (delta 2).
- `native/src/gates/kit_ref_liveness.rs` — the respelled knobs (delta 2).
- `scripts/check-release-bump.gate` — moves to `gate-sdk/checks/` (delta 1).
- `scripts/check-tightened-gates-grammar.gate` — moves to `gate-sdk/checks/` (delta 1).
- `scripts/check-release-declaration-parity.gate` — moves to `gate-sdk/checks/` (delta 1).
- `scripts/check-release-table-fresh.gate` — moves to `gate-sdk/checks/` (delta 1).
- `scripts/check-install-pin.gate` — drops its install-docs knob declaration (delta 2).
- `scripts/gate-sdk-config.knobs` — binds the three knobs (delta 2).
- `scripts/gate-tests/check-kit-ref-liveness/good/scripts/check-kit-ref-liveness.gate` — the respelled knob (delta 2).
- `scripts/gate-tests/check-kit-ref-liveness/bad/scripts/check-kit-ref-liveness.gate` — the respelled knob (delta 2).

## Retired spellings

- `GATE_LOCAL_RELEASE_POSTS_DIR` — the posts directory, respelled `GATE_SDK_RELEASE_POSTS_DIR` (delta 2).
- `GATE_LOCAL_INSTALL_DOCS` — the install pages, respelled `GATE_SDK_INSTALL_DOCS` (delta 2).
- `GATE_LOCAL_RELEASES_PAGE` — the releases page, respelled `GATE_SDK_RELEASES_PAGE` (delta 2).

## Definition of Done

- The four members resolve from `gate-sdk/checks` on this tree, with unchanged verdicts.
- Each one reads not applicable with its knob empty.
- `--emit knob-roster` lists the three knobs with empty defaults.
- installer/SPEC.md carries no gate contract the gate-sdk sections own.
- gate-sdk's and installer's suites are green, and so is the consumer smoke.
