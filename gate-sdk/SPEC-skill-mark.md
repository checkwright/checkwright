# SPEC amendment — a template declares itself a skill

Amends `gate-sdk/SPEC.md` §The feature roster and §templates/adopt.md for queue entry `feature-roster-skill-mark`. `--emit feature-roster` counts a kit template as a skill only where it carries a binding slot or a shim in `LIFECYCLE_KIT_SKILLS_DIR` names it. `gate-sdk/templates/adopt.md` ships as a skill and carries no slot, so a tree with no shim for it, every fresh install, lists no `adopt` row (adopter defect, ruled on the entry).

Run at spec: a scratch git tree holding only `gate-sdk/` (`GATE_SDK_KIT_DIRS=gate-sdk`, the starter profile's one kit) prints no skill row; the prose profile adds canon-kit, whose one template, `amendment.md`, carries no slot, so it prints none either. `git ls-files '*/templates/*.md' | xargs grep -L '\*<'` lists the slotless templates, and `adopt.md` is the one of them a skill ships.

**The template's own declaration, the slot staying sufficient (stage decision, inside the ruled envelope).** A slot already declares a template a skill, since only a skill is bound. A template with nothing to bind needs a declaration of its own, and the template is the one surface its kit ships wherever it is installed.

Refused:

- *A roster of skill names in the binary.* It would be a second list of what the kit roots already ship, drifting from them.
- *Reading the mark in `check-skill-binding`.* Its subject is a binding against the template's slot set, and a shim binding an unmarked template is legitimate; the mark moves no binding verdict.
- *A mark anywhere in the file.* A quoted example of the mark would declare its host; the last line is a position no prose reaches by accident.

## What changes

### (1) The skill mark joins the roster read {design-bearing} {user-facing: the roster lists every skill a tree installs, adopter defect ruled on the queue entry}

`gate-sdk/SPEC.md` §The feature roster's `skill` row, its Roster read cell, is replaced by (**Not yet applied**):

> each `.md` under a kit root's `templates/` carrying a binding slot (`*<name: …>*`) or ending in the skill mark, its last non-blank line `<!-- skill -->`, and each kit template a shim in `LIFECYCLE_KIT_SKILLS_DIR` names

The paragraph after the table gains (**Not yet applied**):

> **The skill mark** declares a template a skill where it has nothing to bind. It is an HTML comment, so a rendered template shows nothing, and a reader that stops at the first paragraph never meets it.

### (2) adopt.md carries the mark {mechanical} {user-facing: the roster lists every skill a tree installs, adopter defect ruled on the queue entry}

`gate-sdk/templates/adopt.md` ends in the line `<!-- skill -->` (**Not yet applied**). `gate-sdk/SPEC.md` §templates/adopt.md's clause "and it carries no slots, so a skill binding it binds nothing" is replaced by (**Not yet applied**):

> and it carries no slots, so a skill binding it binds nothing, and the skill mark lists it in the feature roster (§The feature roster).

## Producers and consumers

- **Producers:** a kit author, who ends a slotless skill template in the mark; `gate-sdk/templates/adopt.md`, the one such template today.
- **Consumers:** `skill_templates` in `native/src/emit/feature_roster.rs`, the one reader; through it every reader of the roster: `--emit feature-roster` and its `--json` document, `names_at` and so `check-audit-findings`' name resolution, `init`'s post-upgrade view (installer/SPEC.md §update), which lists `adopt` once as a new unarmed skill after an upgrade from a binary that lacked the mark, and lifecycle-kit's feature-adoption audit, which reads the roster.
- **Field readers:** the mark carries no value; its one field is its presence on the last non-blank line.
- **Red on narrowing:** none. The skill set only widens, and no gate reds on a roster row's presence. The goldens under `docs/contracts/feature-roster/v1/` are the document over a fixed row set the unit test builds, read from no tree, so they stay byte-equal.
- **Release surface:** `.workflow/release-declarations.md` gains a Behavior changes bullet led **`--emit feature-roster`**: a fresh install's roster lists `adopt` as an unarmed skill, and `init`'s upgrade view names it once as new. Probe: none.

## Existing sections updated

The roster is from `grep -rn "has_slot\|shimmed\|skill_templates" native/src` and `git grep -n "carries no slots\|binding slot" -- '*.md' ':!docs/posts'`.

- `gate-sdk/SPEC.md` §The feature roster — delta 1.
- `gate-sdk/SPEC.md` §templates/adopt.md — delta 2.
- `native/src/emit/feature_roster.rs` — delta 1: a `skill_marked` predicate beside `has_slot`, read in `skill_templates`; a unit test over a scratch tree whose sole kit root holds a marked slotless template, a slotless unmarked one and a mark quoted mid-file, listing the first alone, unarmed.
- `native/src/gates/mod.rs` — delta 1, the `dynamic@src/emit/feature_roster.rs:<line>` pin moved to the walk's new line, where the edit moves it.
- `gate-sdk/templates/adopt.md` — delta 2.
- `.workflow/surface-ceiling.txt` — delta 2, the `gate-sdk/templates/adopt.md` row re-stamped with `--emit always-loaded --ceiling` in the commit that grows it, since `CONTEXT_KIT_RATCHET_PATHS` ranges over kit templates.
- `.workflow/release-declarations.md` — delta 1.
- `docs/gate-sdk/SPEC.md` and `docs/llms-full.txt` — deltas 1 and 2, regenerated; any generated footprint projection its freshness gate names, regenerated by the command that gate prints.

## Retired spellings

- None — a mark is added and no name moves.

## Definition of Done

- [ ] Deltas 1 and 2 merged with no information lost.
- [ ] The unit test above green, and the existing roster tests unchanged.
- [ ] A starter-profile witness: `--emit feature-roster` over a scratch consumer installed from the payload with the starter profile lists `adopt  gate-sdk  unarmed`; its output is quoted in the build commit and no artifact is kept.
- [ ] Battery and the gate-sdk suite green.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, the entry moved to Done before the drain stage.
