# SPEC amendment: action-runs-image

Pairs `action-runs-image-pinning`. A Docker container action names its image under `runs.image` (`runs: { using: docker, image: docker://<ref> }`), which pulls the image as `uses: docker://` does. `check-action-pinning` reads no `runs` key path, so a tagged action image passes under `GATE_SDK_IMAGE_PINNING=on`. This amendment adds that key path to the opted-in image reading.

**What the tree does today**, each bullet with the probe that settled it:

- `workflow_images` in `native/src/gates/action_pinning.rs` matches four key paths, all under `jobs`. It matches none under `runs` (`grep -n '"runs"' native/src/gates/action_pinning.rs` prints nothing).
- The image reading runs only on a file that passes `actions_shaped`, and that predicate admits a top-level `runs:` key as well as `jobs:` (gate-sdk/SPEC.md §check-action-run-shell, the Actions-shape predicate). A Docker action's `action.yml` already enters the reading. It is simply never matched.
- `uses: docker://<ref>` is held by `is_immutable`, which strips `docker://` and calls `digest_pinned`, with an expansion staying red (same file).

## What changes

### (1) The action's image {mechanical} {user-facing: the entry's text, a tagged `runs.image` reds under `GATE_SDK_IMAGE_PINNING=on`}

**Not yet applied** — §check-action-pinning's second image position is rewritten:

> - **A workflow's `container:` and each `services.<id>.image:`, and a Docker action's `runs.image`**, where `GATE_SDK_IMAGE_PINNING` is `on`. A file is read only if it passes §check-action-run-shell's Actions-shape predicate, because `image:` is a key in compose files and other non-Actions YAML schemas. Within a job, `container:` is read either as an inline string or as its mapping's `image:` child. A `runs.image` value opening `docker://` is judged as `uses: docker://` is, an expansion included. Any other value names a Dockerfile the action builds, whose `FROM` is read where `GATE_SDK_DOCKERFILES` names it.

The `GATE_SDK_IMAGE_PINNING` bullet in §Layout and configuration widens: `on` also holds a Docker action's `runs.image`.

### (2) The key path {mechanical}

**Not yet applied** — `workflow_images` gains the arm `["runs", "image"]`, which yields the value where it opens `docker://`. The caller judges such a ref through `is_immutable` rather than `is_finding`, so an expansion stays red as it does for `uses:`. The finding prints `<file>:<line>: docker://<ref>`.

### (3) The cases and the declaration {mechanical}

**Not yet applied** — `check-action-pinning`'s `bad/` tree gains an `action.yml` whose `runs.image` is `docker://alpine:3`, and its `good/` tree gains one with a digest-pinned `docker://` ref and a second whose `runs.image` is `Dockerfile`. The unit test of the key paths gains the `runs` rows. The release declaration surface names `check-action-pinning` under its gates section, since an opted-in consumer's tagged action image now reds.

## Producers and consumers

- **The `runs.image` finding.** Producer: `check-action-pinning` under `GATE_SDK_IMAGE_PINNING=on` (deltas 1 and 2). Consumer: the battery's verdict, and an upgrading adopter through the declared gates section (delta 3).
- **Point 2, roster-holding readers.** The release declaration surface's gates section is the allowed-red roster `check-release-change-declared` reads (delta 3). Roster probe: `git grep -n -e 'GATE_SDK_IMAGE_PINNING' -- gate-sdk/SPEC.md installer/SPEC.md docs`.
- **Point 5, narrowing.** None: the reading widens.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §check-action-pinning — the rewritten image position (delta 1).
- `gate-sdk/SPEC.md` §Layout and configuration — the widened `GATE_SDK_IMAGE_PINNING` bullet (delta 1).
- `native/src/gates/action_pinning.rs` — the key path and its judgment (delta 2), the unit rows (delta 3).
- `gate-sdk/gate-tests/check-action-pinning/` — the pair's action files (delta 3).
- `.workflow/release-declarations.md` — the gates bullet (delta 3).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — the position is widened in place.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the finding's help is the existing digest help.
- [ ] **Merged with no information lost** — the image position is rewritten, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `action-runs-image-pinning` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
