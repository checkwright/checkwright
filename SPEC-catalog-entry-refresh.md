# SPEC amendment: catalog-entry-refresh

Pairs `catalog-entry-version-refresh`. The Spec Kit community catalog lists the extension at the release it was submitted with. The packed extension pins `CHECKWRIGHT_VERSION` to its own version, so a catalog install runs that release whatever has shipped since. No release step refreshes the entry. This amendment adds one to RELEASING.md §The procedure.

**Direction (queue entry):** which releases refresh the catalog entry, and the step in RELEASING.md that does it. The refresh is an outward filing under the operator's account, the operator's act, as the submission was. **Timing (lead decision, not a ruling):** the step lands this iteration, and the lead files the refresh at the next cut under the operator's standing catalog go-ahead. **The seam (set record):** the catalog refresh is this repository's release practice in RELEASING.md, and no kit literal names the catalog. This amendment therefore edits RELEASING.md alone, and it is authored apart from the gate-sdk amendments.

**What the tree does today**, each bullet with the probe that settled it:

- The catalog entry reads `"version": "0.67.0"`, and its `download_url`, `sha256` and `changelog` name the v0.67.0 companion asset and Release. Probe: `gh api repos/github/spec-kit/contents/extensions/catalog.community.json --jq .content | base64 -d | grep -A12 '"checkwright"'`.
- The catalog takes a version update through the same Extension Submission issue form as a first listing. Other listed extensions file `[Extension]: Update <name> to <version>` under the `extension-submission` label, and a bot opens the catalog pull request off a validated issue, as it did for this listing. Probe: `gh api 'search/issues?q=repo:github/spec-kit+%22update%22+in:title+label:extension-submission'`; `gh api repos/github/spec-kit/pulls/5704 --jq .user.login` reads `github-actions[bot]`.
- The packed extension stamps the tag's version, and its install command runs the one-line install at that version (companion/SPEC.md §The Spec Kit extension, *The version is stamped at pack time*). Every tag's `release` job attaches `checkwright-companion-<version>.zip` and its `.sha256` sidecar (RELEASING.md step 5). Probe: `grep -n 'companion archive' RELEASING.md`.
- RELEASING.md §The procedure ends at step 7, and no step names the catalog. The walked rehearsal names "a catalog submission" as an event it precedes. Probe: `grep -n '^[0-9]\. \*\*\|catalog' RELEASING.md`.

## What changes

### (1) Step 8, refresh the catalog entry {design-bearing} {user-facing: a catalog install meets each new release once the catalog merges its refresh}

**Decision (spec stage; the lead ruled option (a) at align, 2026-12-05, lead decision, not a ruling):** every published release refreshes the entry. A release that earns `none` or `deferred:` cuts no tag and so files none. The companion arm proves each release's extension, and the `front-door` job proves the one-line install the extension runs. So every tag is a release the listing can name, and a listing left behind costs catalog adopters every fix since.

**Not yet applied.** RELEASING.md §The procedure gains, after step 7:

> 8. **Refresh the community-catalog entry.** Every published release refreshes the Spec Kit community catalog's `checkwright` entry, because a catalog install runs the release its listing names (companion/SPEC.md §The Spec Kit extension). Once step 5's `release` job is green, file the catalog's Extension Submission form as a version update, titled `[Extension]: Update Checkwright to <version>`, with these four fields moved and the rest as listed:
>    - the version;
>    - the download URL of the Release's `checkwright-companion-<version>.zip`;
>    - its digest, from the `.sha256` sidecar beside it;
>    - the changelog URL of the Release.
>
>    The filing goes out under the operator's account and is the operator's act, so run the local ops runbook's account step before it, and file it only where the operator's go-ahead covers it. Where none does, hand the filing to the operator with the four fields. A refresh from an earlier release that is still open is closed in favour of the new one. The refresh lists a release both channels already published and the `front-door` job already installed, so it is no new submission and takes no walked rehearsal ([§The front-door rehearsal](#the-front-door-rehearsal)). The step is done once the issue is filed. The catalog's own validation and merge are the maintainers', and the entry's `version` reads the tag once they merge.

### (2) The declarations {mechanical}

**Not yet applied.** No `.workflow/release-declarations.md` bullet is owed. RELEASING.md is this repository's procedure, ships in no kit and in no payload, and changes nothing an adopter receives. The catalog adopter meets the effect through the catalog itself, not through a note.

## Producers and consumers

- **The refresh filing.** Producer: the session cutting a release, at step 8. Consumers: the catalog's validation bot and maintainers, then a catalog adopter's `specify extension add checkwright`.
- **Point 2.** No name is minted. The step cites the asset name that gate-sdk/SPEC.md §Consumer payload declares, and the form its owner publishes.
- **Point 5.** No narrowing.
- **Point 6.** No corpus member is newly obliged. No gate reads RELEASING.md's step list by count, and `.claude/commands/close.md` binds the procedure as RELEASING.md's steps without enumerating them. Probe: `git grep -n -i 'seven steps\|step 7' -- ':!docs/posts'` hits no release surface.

## Existing sections updated

Roster probe: `git grep -n -e 'catalog' -- RELEASING.md .claude/commands/close.md`, run over those paths. The only hit is the walked rehearsal's *When.* bullet, which keeps its sentence: a first listing is still a submission.

- RELEASING.md §The procedure: step 8 (delta 1).

## Retired spellings

- None — no name is retired.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for the step.
- [ ] **Instruction surfaces: instruction only:** the step says what to file, when, and under which account step.
- [ ] **Merged with no information lost:** RELEASING.md §The procedure carries step 8, and companion/SPEC.md keeps the pin it points to.
- [ ] **Amendment deleted:** this file is removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `catalog-entry-version-refresh` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
