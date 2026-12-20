# SPEC amendment — a sibling landing starts from a clean main checkout

Amends `lifecycle-kit/templates/stages/build.md` and `lifecycle-kit/SPEC.md` for queue entry `sibling-landing-clean-tree`. A sibling build batch lands by applying its worktree's diff onto the main checkout and committing with the only-paths form. The lead serializes landings, but nothing holds a landing to that order. A landing that runs while another session's change sits uncommitted in the main checkout merges into that change. The battery then runs over both, and the commit can take the other session's work under the landing's paths.

**A one-command read in the template, no gate arm (stage decision).** The read is `git status --porcelain --untracked-files=no`, and any output is the verdict. git is the one floor every host has, and the command behaves the same on every OS, so an arm would absorb no divergence. No commit-time gate can make the read instead: at commit time a path's pending change does not say which session made it.

## What changes

### (1) The landing reads the tree before it applies {mechanical} {user-facing: the queue entry's deliverable — a landing that finds tracked changes it did not make stops and reports to the lead}

`lifecycle-kit/templates/stages/build.md`, the sibling worktree list's "**Land when the lead resumes you.**" item opens with (**Not yet applied**):

> In the main checkout, first commit any gap or survey bullet of your own still pending. Then run `git status --porcelain --untracked-files=no`. If it prints anything, stop: apply nothing, and report the paths to the lead. Otherwise apply the worktree's diff…

The item's existing text continues from "apply the worktree's diff", with its opening "In the main checkout," moved into the new sentence above.

### (2) The grounds {mechanical}

`lifecycle-kit/SPEC.md` §templates/stages/, §The build template, gains (**Not yet applied**):

> **A sibling landing starts from a clean main checkout**, because its three-way apply merges into whatever the checkout holds. A battery run over that merge judges another session's change as the landing's own, and the commit can carry it. The landing first commits its own pending capture, so any tracked change left is one it did not make, and one `git status` answers the question. The read is prose, not a gate arm: git behaves the same on every host, and a commit-time gate cannot tell whose change a path carries. **The honest limit:** the read sees tracked changes only. A concurrent landing that has so far created only new files reads clean, and the read does not hold the tree clean between itself and the commit.

### (3) The release declaration {mechanical}

`.workflow/release-declarations.md` gains one bullet: the build template's landing step reads the main checkout clean before it applies, a change to what a shipped template does.

## Producers and consumers

- **Producers:** the landing session's read (delta 1).
- **Consumers:** the lead, which receives the stop report and orders the landings again. Nothing else reads the verdict.
- **Red on narrowing:** none. A landing that read clean before still reads clean.
- **Release surface:** delta 3.

## Existing sections updated

The roster comes from `git grep -n -e "Land when the lead resumes" -e "three-way" -e "one ready batch at a time"` over the tracked tree outside `docs/posts`. Each hit was read for a statement of how a sibling landing begins.

- `lifecycle-kit/templates/stages/build.md` — delta 1.
- `lifecycle-kit/SPEC.md` §The build template — delta 2.
<!-- update-target-exempt: read and kept, since its serialized landing order stands and the landing read only stops a breach of it -->
- `lifecycle-kit/templates/lead.md` §Economics — no edit.
- `.workflow/release-declarations.md` — delta 3.
- `docs/lifecycle-kit/SPEC.md` — regenerated from delta 2.

## Retired spellings

- None — no name moves.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
