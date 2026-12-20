# SPEC amendment — a spec directive may cite a declared external tool

Amends `canon-kit/SPEC.md` §check-spec-pointer and §Layout and configuration for queue entry `spec-pointer-external`. The gate resolves every `spec:` directive against this tree's tracked files, so a comment binding a code site to another tool's specification (an RFC, a file format's own spec, a vendor API) reds, and its author deletes a true binding to pass (adopter ask, ruled accept-reshaped on the entry).

**The ruled shape, kept.** A consumer-declared roster of tool-name tokens, empty meaning off; a `spec:` directive led by one is external, never resolved and counted on the clean line. `contract:` is not reached, since its payloads are this tree's own manifest contracts and its one path-free form, the version marker, already exists.

**Stage decisions, inside the ruled envelope:**

- *`<token>@` with nothing after the `@` reds as the bare token does.* The ruling reds a token that names nothing; an empty version names nothing either, and the fail-closed reading keeps a half-written pointer red.
- *A malformed element refuses the knob.* An element that is empty or carries a blank, `@` or `§` could never lead a directive, so a consumer listing one believes a citation is declared that is not.

## What changes

### (1) The external directive {design-bearing} {user-facing: a declared tool's citation passes, ruled accept-reshaped on the queue entry}

`canon-kit/SPEC.md` §check-spec-pointer gains a paragraph after the version-marker sentences of its second paragraph (**Not yet applied**):

> **A `spec:` directive may cite a declared external tool.** `CANON_KIT_SPEC_POINTER_EXTERNAL` lists tool-name tokens, empty by default. A `spec:` directive whose first word (the whitespace-delimited word the target path is read from), after the prose tail strips, equals a listed token with more text after it, or is a listed token, `@` and a non-empty rest, is **external**: it is never resolved, and it is counted on the clean line beside the version-marker and withheld counts. Text after the token is opaque, so `spec: rfc 9110 §5.3` and `spec: openapi@3.1 §Paths` both pass under `rfc` and `openapi`. A listed token with nothing after it, or with an `@` and nothing after that, reds as carrying no target path. A first word no listed token leads resolves as a path, so an undeclared `x@1` reds as a missing target. A `contract:` directive is never external.

The clean line reads `…, {n} naming a withheld kit SPEC, {n} citing a declared external tool; …` (**Not yet applied**).

The paragraph's honest limit (**Not yet applied**):

> A listed token spelled as a root-level tracked file shadows it: a directive naming that file is read as external and not resolved. A consumer lists tool names, which no tracked path spells.

The configuration sentence near the section's foot reads "plus two knobs of its own, `CANON_KIT_SPEC_POINTER_TITLE_ONCE` and `CANON_KIT_SPEC_POINTER_EXTERNAL`" (**Not yet applied**).

### (2) The knob row {mechanical}

`canon-kit/SPEC.md` §Layout and configuration gains, after `CANON_KIT_SPEC_POINTER_TITLE_ONCE` (**Not yet applied**):

> - `CANON_KIT_SPEC_POINTER_EXTERNAL` — array of tool-name tokens, default empty (off): a `spec:` directive led by one is external to this tree and not resolved (§check-spec-pointer). An element that is empty or carries a blank, `@` or `§` is exit 2 naming the element.

## Producers and consumers

- **Producers:** the consumer, who lists its tools in its tracked knob layer; the knob table's empty default.
- **Consumers:** `check-spec-pointer`'s directive loop in `native/src/gates/spec_pointer.rs`, the one reader; the canon-kit knob validator, which refuses a malformed element; the registry row's declared knobs; `--emit knob-roster`, `--emit hook-knobs` and the docs knob tables, from the table.
- **Field readers:** `check-doc-reach` reads the same directives through `directive_body` and `target` and keeps only a target that is a tracked file, so an external directive contributes nothing there, as today; it reads no knob and needs no change.
- **Red on narrowing:** none. Empty is today's reading, and the knob only removes reds.
- **Release surface:** `.workflow/release-declarations.md` gains a Knob changes bullet, ``- `CANON_KIT_SPEC_POINTER_EXTERNAL` — new``, naming its default and what it passes.

## Existing sections updated

The roster is from `git grep -n "SPEC_POINTER_TITLE_ONCE" -- ':!docs/posts' ':!TASK-QUEUE.md'` and `grep -rln "directive_body" native/src`.

- `canon-kit/SPEC.md` §check-spec-pointer — delta 1.
- `canon-kit/SPEC.md` §Layout and configuration — delta 2.
- `native/src/knobs/canon_kit.rs` — delta 2, an indexed row beside the title-once row and the element check in `validate()`.
- `native/src/gates/mod.rs` — delta 2, the gate's declared knobs.
- `native/src/gates/spec_pointer.rs` — delta 1, the external test ahead of resolution, its count on the clean line, and unit tests for each arm.
- `canon-kit/gate-tests/check-spec-pointer/good/` — delta 1, a knob file listing a token and a source carrying `spec: <token>@<version> §<section>` and `spec: <token> <rest>`.
- `canon-kit/gate-tests/check-spec-pointer/bad/` — delta 1, the token alone and an undeclared `x@1` target, each red.
- `.workflow/release-declarations.md` — delta 2.
- `docs/canon-kit/SPEC.md` and `docs/llms-full.txt` — deltas 1 and 2, regenerated.

## Retired spellings

- None — a knob is added and nothing is renamed.

## Definition of Done

- [ ] Deltas 1 and 2 merged with no information lost.
- [ ] Unit tests and the fixture arms above green; a malformed element refused at exit 2.
- [ ] Battery and the canon-kit suite green.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, the entry moved to Done before the drain stage.
