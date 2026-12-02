# SPEC amendment: image-ref-sources

Pairs `image-pinning-config-ref`. `check-action-pinning` reads image refs from workflow YAML and from the Dockerfiles `GATE_SDK_DOCKERFILES` names. An adopter keeps its image ref in a key of a CI config file and generates its Dockerfile at run time, so neither source reaches the ref. This amendment adds `GATE_SDK_IMAGE_REFS`. It names `<file>:<key>` sources, each a key in a YAML file whose value is an image ref held to a digest. It also states the limit for a file generated at run time.

**What the tree does today**, each bullet with the probe that settled it:

- The image sources are the workflow key paths in `workflow_images` and the `FROM` lines of `named_dockerfiles` (`native/src/gates/action_pinning.rs`). A named Dockerfile the tree lacks refuses at exit 2, and the Dockerfile roster is read whatever `GATE_SDK_IMAGE_PINNING` holds: naming the file is the opt-in (the `run` body of the same file).
- `workflow_images` already walks block YAML by key path, with list items as a `-` segment and block-scalar bodies skipped. Its walk is the reader a declared key needs.
- `git grep -n IMAGE_REFS` finds no knob.
- **Inferred:** the adopter's CI config is block YAML. Its report names "a CI config key", and no command reaches its file before build.

## What changes

### (1) The declared sources {design-bearing} {user-facing: the lead's ruling on the entry, 2026-12-02 — a declared `<file>:<key>` source, preferred over reading a generated file, with the generated-file limit stated, the key a dotted path of block-YAML mapping keys with a `*` segment matching any one key or list item, the three exit-2 refusals, and reading plain list scalars out of scope}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains a knob bullet after `GATE_SDK_DOCKERFILES`:

> - `GATE_SDK_IMAGE_REFS` (default empty): space-separated `<file>:<key>` sources whose values are image refs held to a digest (§check-action-pinning).

§check-action-pinning's list of image positions gains a fourth bullet:

> - **Each `<file>:<key>` source `GATE_SDK_IMAGE_REFS` names.** The file is a path relative to the scan root, and the key is everything after the entry's last `:`. A key is a dotted path of block-YAML mapping keys, `default.image` say, in which a `*` segment matches any one key or list item. Every scalar value the path reaches is an image ref, judged as a `FROM` ref is, so a value holding `$` is counted as unresolved. A source is read whatever `GATE_SDK_IMAGE_PINNING` holds, since naming it is the opt-in, as naming a Dockerfile is. A file the tree lacks refuses at exit 2, naming the entry, and so do an entry with no `:` and a key that reaches no scalar value. A stale declaration that read as clean would believe a ref governed that the gate never reads.
>
> **A file generated at run time is absent at commit time, so it cannot be named.** Name the source the generator reads, the config key its `FROM` is rendered from. Where a ref exists only in generated output, run the gate after the step that writes it, setting the knob in that step's environment for the one-gate form `bash gate-sdk/bin/run-gates.sh --only check-action-pinning`. **Honest limit:** a key in a flow mapping (`{ image: … }`), a list of plain scalars (`- node:20@sha256:…`) and a file in any format but block YAML are not read. A source key that reaches only plain list scalars refuses as reaching no scalar value.

The section's knob sentence names three image knobs, and its `# graph:` paragraph's honest limit widens. An edit to a named source does not trigger the member in the per-commit subset. The full battery reads it.

This repo binds `GATE_SDK_IMAGE_REFS =` empty in `scripts/gate-sdk-config.knobs`, beside its empty Dockerfile roster.

### (2) The reader {design-bearing}

**Not yet applied** — the key-path walk in `workflow_images` is factored into one walker that yields `(line, key path, raw value)` for every key outside a block scalar. `workflow_images` matches its paths over that walker, and a new `named_sources` reads each declared source and matches the declared path segment by segment. `named_sources` refuses as `named_dockerfiles` does. The knob row is a words row in `native/src/knobs/gate_sdk.rs`, default empty.

### (3) The cases {mechanical}

**Not yet applied** — the `bad/` case names a `ci.yml` source whose `default.image` is `node:20`. The `good/` case names the same key holding a digest, and a `*` path over two jobs each holding a digest. Unit tests hold the last-`:` split, the `*` segment and a list-item segment, the counted `$` value, and the three refusals.

## Producers and consumers

- **`GATE_SDK_IMAGE_REFS`.** Producer: the consumer's knob file, overlay or environment (delta 1). Consumer: `check-action-pinning`, once per run (delta 2). The adopter that asked binds its CI config key.
- **A source finding.** Producer: the gate, as `<file>:<line>: <ref>` (delta 2). Consumer: the battery's verdict.
- **The refusals at 2.** Producer: `named_sources` (delta 2). Consumer: the runner's exit contract, unchanged.
- **Point 2, roster-holding readers.** The knob table and the SPEC's roster, which `check-knob-citation` and `check-knob-default-coupling` read. Roster probe: `git grep -n -e GATE_SDK_DOCKERFILES -- gate-sdk/SPEC.md native/src scripts installer`.
- **Point 5, narrowing.** None: the default names no source.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §check-action-pinning — the fourth position, the generated-file limit, the knob sentence and the trigger limit (delta 1). The sentences the new position stales are rewritten with them: the image reading's two knobs and its two off-by-default knobs, `Three positions are read`, the list of refs counted as unresolved, and `binds both defaults explicitly` (delta 1).
- `native/src/gates/action_pinning.rs` — the shared walker and `named_sources` (delta 2), the unit tests (delta 3).
- `native/src/knobs/gate_sdk.rs` — the row (delta 2).
- `native/src/gates/mod.rs` — the member's declared-knob row gains the knob (delta 2).
- `gate-sdk/gate-tests/check-action-pinning/` — the pair's knob files and sources (delta 3).
- `.workflow/release-declarations.md` — a knobs bullet (delta 1), and a gates bullet for `check-action-pinning`, whose `bad/expect.txt` grows (delta 3).
- `scripts/gate-sdk-config.knobs` — the empty binding (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — the knob and the position are additions.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — each refusal names the entry and what is wrong with it.
- [ ] **Merged with no information lost** — the position joins the list it extends.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `image-pinning-config-ref` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
