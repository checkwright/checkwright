# SPEC amendment: action-image-digest-pinning

Pairs `action-image-digest-pinning`. `check-action-pinning` holds every `uses:` ref to a commit SHA and reads no image reference. A job's `container:`, a service's `image:` and a Dockerfile's `FROM` all name code a run executes, and a tag there is as repointable as an action's tag. This amendment widens the same gate to read image references and to hold them to a digest. Two knobs govern the reading, both off by default: `GATE_SDK_IMAGE_PINNING` for the workflow image keys, and `GATE_SDK_DOCKERFILES` for the Dockerfiles the consumer names. It also stops the gate redding a `uses: docker://` ref that is already pinned by digest.

**What the tree does today**, each bullet with the probe that settled it:

- The gate reads only a key-position `uses:`. A ref is immutable if it is a `./` path or ends in `@` plus 40 lowercase hex (gate-sdk/SPEC.md §check-action-pinning; `native/src/gates/action_pinning.rs`, `is_immutable`).
- So `uses: docker://<image>@sha256:<64 hex>` reds, since its last 41 characters are hex and not `@` plus a SHA (`is_immutable` read against that ref).
- The section states **No new knob**, and its scan set is the pruned `*.yml` / `*.yaml` walk from the scan root (gate-sdk/SPEC.md §check-action-pinning).
- The Actions-shape predicate, a top-level `jobs:` or `runs:` key, and the job partition are §check-action-run-shell's extractor rules (gate-sdk/SPEC.md §check-action-run-shell).
- A `couples=` field takes a `knob:<NAME>` token for a scalar or indexed knob, and `check-graph` reds one naming a space-separated list row (gate-sdk/SPEC.md §The `# graph:` manifest, line `knob:` admissibility).
- This repo's workflows carry no `container:` or `image:` key, and the tree tracks no Dockerfile (`git grep -n -e 'container:' -e 'image:' -- .github; git ls-files '*Dockerfile*'`, both empty).

## What changes

### (1) Image references, read and held to a digest {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — container:, a service's image: and a consumer-named Dockerfile's FROM pinned by digest, in check-action-pinning or a sibling}

**Not yet applied** — gate-sdk/SPEC.md §check-action-pinning's invariant widens from `uses:` refs to "every ref a scanned surface runs". A paragraph follows the scan-set paragraph:

> **Image references are held to a digest where the consumer opts in.** An image ref is immutable when it ends `@sha256:` plus 64 lowercase hex. A tag may stand before the digest, `<name>:<tag>@sha256:<hex>`, since the digest alone decides what is pulled. Three positions are read:
>
> - **`uses: docker://<image>`**, always, since `uses:` is already this gate's subject. A digest-pinned `docker://` ref is immutable. A tagged one reds as it does today, now with the digest help.
> - **A workflow's `container:` and each `services.<id>.image:`**, where `GATE_SDK_IMAGE_PINNING` is `on`. A file is read only if it passes §check-action-run-shell's Actions-shape predicate, because `image:` is a key in compose files and other non-Actions YAML schemas. Within a job, `container:` is read either as an inline string or as its mapping's `image:` child.
> - **`FROM` in each Dockerfile `GATE_SDK_DOCKERFILES` names**, as paths relative to the scan root. The ref is the first token after `FROM` and any `--platform=` option. Two forms are exempt: `scratch`, and a name an earlier `FROM … AS <name>` in the same file declares, matched case-insensitively.
>
> A `container:`, service-`image:` or `FROM` ref holding an expansion, a GitHub `${{ … }}` expression or a Dockerfile `$`, cannot be read statically. A `uses: docker://` ref holding an expansion stays red, as it does today, and is never counted as unresolved (a lead decision). It is **skipped and counted**: the clean line reports `<k> unresolved` beside the totals. **Honest limit:** an unresolved ref passes, so a ref built from an expression is pinned only if its source is, and the gate cannot see the source. A Dockerfile the knob names but the tree lacks refuses at exit 2, naming it. A finding prints `<file>:<line>: <ref>`, as a `uses:` finding does, and the help names the digest form, `<name>:<tag>@sha256:<digest>`, keeping the tag readable.

The knobs join §Layout and configuration's roster:

> - `GATE_SDK_IMAGE_PINNING` (default `off`): `on` holds a workflow's `container:` and service `image:` refs to a digest (§check-action-pinning). Any other value refuses at exit 2.
> - `GATE_SDK_DOCKERFILES` (default empty): space-separated Dockerfile paths, relative to the scan root, whose `FROM` refs are held to a digest (§check-action-pinning).

The **No new knob** sentence re-phrases. The `uses:` reading still takes no knob. The image reading takes two, because whether to digest-pin images is a consumer's house rule, as an action pin is under `install: on-surface`, and only the consumer knows where its Dockerfiles live. Both readings are off by default under Policy-as-choice. `install: on-surface` is unchanged. **This repo binds both defaults explicitly**, a lead decision: it runs no container job and tracks no Dockerfile, and `scripts/gate-sdk-config.knobs` carries `GATE_SDK_IMAGE_PINNING = off` and an empty `GATE_SDK_DOCKERFILES`, each under a `# spec:` line, so a move of a kit default moves no verdict here (Policy-as-choice).

### (2) The manifest {mechanical}

**Not yet applied** — `check-action-pinning.gate`'s `couples=` gains no `knob:` token. `GATE_SDK_DOCKERFILES` is a space-separated list, and `check-graph` reds a `knob:` token naming such a row (gate-sdk/SPEC.md §The `# graph:` manifest). Making the knob indexed would be a non-additive change to a format consumers already hold, so it is not done, a lead decision. **Honest limit:** an edit to a named Dockerfile does not trigger the member in the per-commit subset; the full battery reads it. The `# spec:` line's invariant follows delta 1's wording. §check-action-gh-repo's and §check-action-permissions' manifest sentences couple "the surfaces §check-action-pinning couples", and that surface is unchanged. §check-action-run-shell's own sentence couples "the walked YAML surface" and is unchanged.

### (3) The cases {design-bearing}

**Not yet applied** — the fixture pair gains `scripts/gate-sdk-config.knobs`, setting `GATE_SDK_IMAGE_PINNING=on` and naming one Dockerfile.

- **`good/`** holds:
  - a workflow with a digest-pinned `container:` string, a `container:` mapping, a service image and a `docker://` ref;
  - a non-Actions YAML file with a tagged `image:`, which the predicate leaves unread;
  - a multi-stage Dockerfile with `FROM scratch`, a stage alias and a `--platform=` option;
  - an expression-valued image, counted as unresolved.
- **`bad/`** holds a tagged `container:`, a tagged service image, a tagged `docker://` ref and a tagged `FROM`.

Unit tests hold:

- the 64-hex digest test, rejecting 63 characters, uppercase and `sha512`;
- the tag-before-digest form;
- the alias matching;
- the refusal of a missing Dockerfile and of an unknown knob value.

## Producers and consumers

- **`GATE_SDK_IMAGE_PINNING` and `GATE_SDK_DOCKERFILES`.** Producer: the consumer's knob file or the environment (delta 1). Consumer: the gate (delta 1).
- **The image finding and the unresolved count.** Producer: the gate (delta 1). Consumer: the author in a pre-commit run and the CI log.
- **Point 2, roster-holding readers.** The surfaces stating what the gate reads or that it takes no knob (all deltas). Roster probe: `git grep -n -e 'check-action-pinning' -- '*.md' ':!docs/'`.
- **Point 5, narrowing.** One narrowing, and it is a false positive's removal: a digest-pinned `docker://` ref passes. Every other ref that reds today still reds, a `uses: docker://` ref holding an expansion included.
- **Point 6, every member.** The reading covers the positions the entry names (`container:`, a service's `image:` and a Dockerfile's `FROM`), plus `uses: docker://` in the gate's existing subject. A Dockerfile's `COPY --from=<image>` and `RUN --mount=from=<image>` also pull an image. They are left out because the entry names `FROM`, which is this unit's envelope. A compose file's `image:` is left out by the Actions-shape predicate, because its schema is not this gate's.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §check-action-pinning — the invariant, the image paragraph and the re-phrased knob sentence (delta 1).
- `gate-sdk/SPEC.md` §Layout and configuration — the two knob bullets (delta 1).
- `gate-sdk/SPEC.md` §check-action-gh-repo and §check-action-permissions — the manifest sentences naming "the surfaces §check-action-pinning couples", re-checked and kept (delta 2).
- `gate-sdk/checks/check-action-pinning.gate` — the `# spec:` line alone; `couples=` is unchanged (delta 2).
- `native/src/gates/action_pinning.rs` — the readings, the digest test and the unit tests (deltas 1 and 3).
- `native/src/knobs/gate_sdk.rs` — the knobs' rows (delta 1); `native/src/gates/mod.rs`'s declared-knob list for `check-action-pinning` (admissibility, gate-sdk/SPEC.md §The `# graph:` manifest) and `native/src/actions_run.rs`, the module holding `actions_shaped`, which delta 1 reuses (delta 1).
- `gate-sdk/gate-tests/check-action-pinning/` — the pair's knob files, trees and expectations (delta 3).
- `scripts/gate-sdk-config.knobs` — the two knobs bound at their defaults, each under a `# spec:` line (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (delta 1).

## Retired spellings

- `**No new knob** (§Shared cross-gate values)` — the sentence re-phrases to name the image knobs (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help names the digest form, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's battery runs the pair green.
- [ ] **Entry moved** — `action-image-digest-pinning` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
