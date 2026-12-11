# SPEC amendment: doctrine-self-hosting

Pairs `doctrine-self-hosting`. A project shipping tooling for a practice, such as gating, delivery or work management, can run that practice on itself through side scripts and manual steps instead of the tool. Each such step is a capability the product lacks, met by its owner and never filed. Under agent work it is cheaper still: a quick script beats asking whether the tool has a verb, and the script hides the gap the verb would close. The doctrine already makes such a project its tool's first adopter, but only for how it reaches the tool, through published entry points. It says nothing of the steps it takes without the tool. This amendment extends that rule to those steps, bounds the tool's domain, and makes the rule the named owner-side case of *Adopt, then feed back*.

**Direction (the entry's deliverable, a lead verdict, not a ruling):** the owner-side limb of *Adopt, then feed back*, unless spec finds it needs its own rule. Spec judges a gate against judgment plus a census, and bounds "in the tool's domain". Spec finds the rule already exists as the engineering-craft rule *A project shipping a tool its adopters run is that tool's first adopter*. The limb lands there, linked from rule 14, and is not restated beside it.

**Rule 41's home (2026-12-11, spec, lead decision on spec's escalation, not a ruling):** the limb extends the first-adopter craft rule, and rule 14 points to it. The domain bound by the tool's own documentation, the entry-point reading of "released build", and the refused census gate stand as delta 1 states them.

**What the tree does today**, each bullet with the probe that settles it:

- An engineering-craft rule already makes a project shipping a tool its first adopter. It binds the project to the published entry points and to filing a gap it feels there before any local workaround. Probe: `git grep -n "that tool's first adopter" -- doctrine-kit/DOCTRINE.md`.
- That rule reaches only steps the project takes through the tool. A step taken by hand or by side script, beside the tool, is outside its text. Probe: the rule's paragraph at the probe above, read whole.
- Rule 14, *Adopt, then feed back*, holds four adopter-side limbs, and its closing distinction names no owner-side case. Probe: `git grep -n "This rule asks who owns the capability" -- doctrine-kit/DOCTRINE.md`.
- Both rules are enforced without a gate: rule 14 by judgment with the filed stopgap as residue, the first-adopter rule by convention. Probe: `git grep -n "The filed stopgap is the readable residue\|Which surfaces count as published" -- doctrine-kit/DOCTRINE.md`.

## What changes

### (1) The first-adopter rule reaches the steps beside the tool {design-bearing} {user-facing: the entry's deliverable, a doctrine rule adopters inherit on re-vendor}

**Not yet applied.** The first-adopter rule's body is re-phrased:

> **A project shipping a tool its adopters run is that tool's first adopter.** Such a project runs the tool on itself as an adopter would. It invokes the published entry points and configures the tool through the surfaces an adopter is given. It also performs the practice the tool serves through the tool, not beside it. A step its maintainers take by hand or by side script inside the tool's domain is a gap in the tool. The tool's domain is what its own documentation says it performs or governs: a step it has a verb for, or a step of a kind it claims that no verb yet serves. A gap felt either way is filed as an adopter's gap first, against the tool's own surface. Until the feature lands, a workaround stands only as a filed stopgap naming that feature as its retirement trigger (*Adopt, then feed back*). A project that ships no such tool takes nothing from this rule.

Its *Under agent work* paragraph is re-phrased:

> *Under agent work:* an agent in the tool's own tree reaches for the internals it can see, a source path or an unpublished flag, and for a script written for the task over asking whether the tool has a verb for it. So the project's own use passes where an adopter's fails, and the script or workaround in the project's tree hides the gap from the one party able to close it.

Its *Enforced by* paragraph is re-phrased:

> *Enforced by:* convention. Which surfaces count as published is the project's to name, and whether a step lay in the tool's domain is a property of the step, not of a path. A census of in-domain scripts would gate only the scripts it was told about, and an unrostered one, the case it exists for, lies outside any path set a project could bind. The filed stopgap is the readable residue, as for *Adopt, then feed back*. *Rehearse the published front door from a clean seat* is this rule at the release boundary, and this rule is the standing use between releases.

Rule 14's closing distinction is re-phrased to name its owner-side case:

> *A third-party tool's behavior is a configuration question first* asks what a tool can be configured to do. This rule asks who owns the capability, and *A project shipping a tool its adopters run is that tool's first adopter* is its case where the owner is the project itself.

- **Why the craft rule and not a limb of rule 14.** The first-adopter rule already holds the owner-side case for the tool's entry points. A fifth limb of rule 14 would restate it, and two homes for one practice drift apart. Rule 14 points to it instead.
- **Why rule 14's digest is unchanged.** The digest names the adopter-side core, which binds every consumer. The owner-side case binds only a project that ships a tool, and stays load-triggered behind the doctrine link with its rule's stages.
- **Why no gate.** Delta 1's *Enforced by* text holds the grounds: domain membership is not a property of a path, and a census sees only what it is told about.
- **Why entry points and not the released build.** The rule binds how the project reaches its tool, the published entry points, and not the build's age. A tree governed by a build of its own source exercises the shipped surface more closely than one governed by the last release, and binding the release alone would keep every unreleased fix off its owner's tree until a tag.

### (2) The mirror and declaration {mechanical}

**Not yet applied.** The docs mirror is regenerated, and the release declaration gains the extended rule.

## Producers and consumers

- **The extended rule** (re-phrased doctrine text). Producer: doctrine-kit/DOCTRINE.md. Consumers: a session at the rule's stages, through the stage-rules emitter (§stage-rules) or the doctrine link, and an adopter who re-vendors the kit.
- **The filed stopgap** (an existing residue, gaining a producer). Producer: an owner's session that takes an in-domain step by hand or by script. Consumer: the gap inbox and its drain, unchanged.
- **Point 4 (field readers).** check-doctrine-registration reads each methodology rule's name and digest. Rule 14's name and digest are unchanged, and the craft rule carries no digest, so the consumer's agent file stays in lockstep.
- **Point 6 (enforcement).** No gate reads either rule's new text. It is convention, with the filed stopgap as residue.

## Existing sections updated

The roster is `git grep -ln "that tool's first adopter\|Adopt, then feed back" -- ':!docs/posts' ':!TASK-QUEUE.md' ':!.workflow' ':!*/SPEC-*.md'`. `CLAUDE.md` and `.claude/commands/lead.md` cite rule 14 by name and read none of its text, so neither changes.

- `doctrine-kit/DOCTRINE.md`: the first-adopter rule's three paragraphs and rule 14's closing distinction (delta 1).
- `docs/doctrine-kit/DOCTRINE.md`: the generated mirror, regenerated by `--emit docs-mirror --write` (delta 2).
- `.workflow/release-declarations.md`: *Behavior changes* gains the extended rule (delta 2).

## Retired spellings

- None — both rules keep their names, and rule 14 keeps its digest.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the extended rule.
- [ ] **Instruction surfaces: instruction only**: the change is doctrine, and no template, agent definition or shim is touched.
- [ ] **Merged with no information lost**: the domain bound and the enforcement grounds are stated once, in the first-adopter rule.
- [ ] **Amendment deleted**: this file is removed on merge (`ls doctrine-kit/SPEC-*.md`).
- [ ] **Removals propagated**: none are declared, and `check-amendment-retired-spelling` stays clean.
- [ ] **Entry moved**: `doctrine-self-hosting` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the doctrine-kit fixture suite, check-doctrine-registration and the battery.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
