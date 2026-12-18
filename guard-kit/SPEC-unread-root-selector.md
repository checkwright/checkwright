# SPEC amendment — a selector refuses where a child's confinement declaration could not be read

Amends `guard-kit/SPEC.md` for queue entry `unread-root-selector`. An adopter asked that a confinement-root declaration the hook could not read refuse rather than advise. Today a child whose dispatch prompt cannot be read is unconfined for that call: `write-confinement-guard` advises naming the path, and rule `worktree_confinement` reads the child as undeclared, silently. Only a linked worktree's roots then apply.

**A selector of its own, beside `GUARD_KIT_UNREAD_POSTURE` (scope decision, carried).** The unread posture governs a construct a guard cannot read on a marked site, where some form of the same call removes the decline. An unread declaration has no such form: the child cannot rewrite its own dispatch prompt, so folding it into the posture would refuse a call nothing the child does can repair. The selector names that remedy-less case apart, and its refusal names the remedies that do exist, all on the dispatcher's side or in the knob file.

**This repo binds `refuse` (stage decision).** Its knob file binds the unread posture to `refuse` already. Once the shared reader reaches every depth, an unread declaration is drift in the harness's transcript layout, which this tree wants loud. A refused child cannot repair the knob file from the main checkout, so the repair is its dispatcher's.

Refused:

- *Refusing under a linked worktree's roots.* A linked worktree gives the session roots of its own, which hold the child as an isolated one is held. An unread declaration there loses nothing the tree does not already confine.
- *A refusal on every shell call in `advise`.* The rule's silence under the default stands, for the grounds §The declared confinement root states: an advise on every shell call would bury the member's.

## What changes

### (1) The selector `GUARD_KIT_UNREAD_ROOT` {design-bearing} {user-facing: a consumer may have a child whose dispatch prompt could not be read refused at its first main-checkout write instead of advised}

`guard-kit/SPEC.md` §The declared confinement root, the third bullet under the read, "**No transcript at the path, or one whose prompt cannot be read** …", is replaced with (**Not yet applied**):

> - **No transcript at the path, or one whose prompt cannot be read** (no user record, or a record that does not parse ahead of it) is an **unread declaration**, since the harness's transcript layout is a binding the kit reads and does not own. In a linked worktree the worktree's roots apply to it, as to an undeclared child. Elsewhere `GUARD_KIT_UNREAD_ROOT` selects what it reads as:
>   - **`advise`**, the default: `write-confinement-guard` writes an advise naming the path, unenforced for that call, and rule `worktree_confinement` reads the child as undeclared, silently, since an advise on every shell call would bury the member's.
>   - **`off`**: both read the child as undeclared, silently.
>   - **`refuse`**: both read it as a malformed declaration does, with no own root against the main working tree, so every write into the main checkout outside its scratch dir is refused. The refusal names the unread path and three remedies: the dispatcher re-dispatches, so the harness writes a transcript the read reaches; the dispatcher isolates the child in a linked worktree; or the consumer sets the selector to `advise`.
>
>   It is a selector apart from `GUARD_KIT_UNREAD_POSTURE` (§The unread posture), because that posture's marked-sites principle refuses only a decline some form of the call removes, and no form of a child's call rewrites its dispatch prompt. **Honest limit:** under `refuse` a drift in the harness's transcript layout refuses every child's main-checkout writes outside a linked worktree until the kit reads the new layout or the selector is moved.

The paragraph opening "With neither source, the member prints nothing and exits 0" replaces "The member reads that one knob alone, so a fault in another knob never stops the repair." with (**Not yet applied**):

> The member reads two knobs alone, `GUARD_KIT_SCRATCH_DIRS` and, only on an unread declaration outside a linked worktree, `GUARD_KIT_UNREAD_ROOT`, so a fault in another knob never stops the repair. A refused read of the selector declines with an advise naming it, as a refused read of the scratch knob does.

### (2) One confinement for both readers {design-bearing}

`guard-kit/SPEC.md` §The declared confinement root, the bullet list naming the member's two sources, gains a third source after **A linked worktree** (**Not yet applied**):

> - **An unread declaration under `refuse`**, with no linked worktree, gives no own root, as a malformed declaration does, and the main checkout as a declared root's does.

The sentence introducing the list, "The member takes the two roots from one of two sources:", reads "one of three sources:", and the paragraph after it opens "With none of these sources, the member prints nothing and exits 0" in place of "With neither source, the member prints nothing and exits 0", so the list and its two framing sentences count the same sources.

The confinement is one function, `host::confinement_for`, which both readers call, so the member and the rule never disagree on whether a child is confined. It takes the selector's value and returns a fifth source, `Source::Unread(path)`, beside `None`, `Worktree`, `Declared` and `Malformed`. Rule `worktree_confinement` counts `Source::Unread` with the declared sources when it judges a shell word, and its refusal text for that source names the unread path and the three remedies of delta 1 in the place a malformed declaration's names the line.

`guard-kit/SPEC.md` §The generic ruleset, rule `worktree_confinement`, replaces "A child with no transcript at its path reads as undeclared, silently (§The declared confinement root)." with (**Not yet applied**):

> A child whose declaration could not be read reads as `GUARD_KIT_UNREAD_ROOT` selects: undeclared, silently, under `advise` and `off`, and outside a linked worktree as a malformed declaration under `refuse` (§The declared confinement root).

### (3) The knob, its validation and its shipped binding {mechanical}

`guard-kit/SPEC.md` §Layout and configuration gains, after the `GUARD_KIT_UNREAD_POSTURE` bullet (**Not yet applied**):

> - `GUARD_KIT_UNREAD_ROOT` — the unread-declaration selector (§The declared confinement root), read as `GUARD_KIT_UNREAD_POSTURE` is, over `off`, `advise` and `refuse`, default `advise`. Whether a confinement fails closed on a declaration it could not read is a calibration, and `advise` keeps the shipped behaviour (doctrine-kit/DOCTRINE.md, Policy-as-choice).

guard-kit's knob table gains the scalar row, empty taking the default, and its validator refuses any other value at exit 2 naming `off|advise|refuse`, as it does the posture's. The host's knob roster and its `Host` read the knob for rule `worktree_confinement`, and `write-confinement-guard`'s member roster names it beside `GUARD_KIT_SCRATCH_DIRS`. `guard-kit/templates/guard-config.knobs` carries it commented at its default after the posture's line, and `scripts/guard-config.knobs` binds `refuse`.

### (4) Cases {mechanical}

- `guard-kit/gate-tests/write-confinement-guard.test.sh` keeps its two unread cases at the default and adds: each unread case under `refuse`, exit 2 naming the path and `GUARD_KIT_UNREAD_ROOT`; one under `off`, exit 0 with no output; one under `refuse` from a linked worktree, judged by the worktree's roots; and an invalid value, declined with the advise naming the knob.
- `guard-kit/gate-tests/worktree-confinement.test.sh` keeps its silent case at the default and adds the same child under `refuse`, refused naming the path, and under `refuse` from a linked worktree, judged by the worktree's roots.
- A unit test of `confinement_for` pins the four readings: an unread declaration under each selector value with no tree roots, and one under `refuse` with tree roots.

## Producers and consumers

- **Producers:** the consumer's knob file sets `GUARD_KIT_UNREAD_ROOT`; this repo's binds `refuse` (delta 3). The unread declaration itself is `native/src/guard/confinement.rs`' existing `Declaration::Unread`, made by a missing transcript, a transcript with no readable prompt, or a payload with a child id and no transcript key.
- **Consumers:** `host::confinement_for`, which maps the declaration and the selector to a source (delta 2); `write-confinement-guard`, which blocks on the source and reads the selector lazily; rule `worktree_confinement` through `Host::confinement`. delegation-kit's D8 reads `confinement.rs` directly and never the source, so it is unchanged.
- **Red on narrowing:** under `refuse` the member and the rule refuse a write they let through today. The default reads as today, so no consumer's verdict moves unless it binds the selector.
- **Prerequisite:** `confinement-shared-readers` lands first. Without it a nested child's transcript is not read through the shared reader, so every nested child reads as unread and `refuse` denies them all.
- **Release surface:** `.workflow/release-declarations.md` gains one `Knob changes` bullet for the new knob, its default and the probe (none, since the default reads as before).

## Existing sections updated

The roster is from `git grep -n -E "undeclared, silently|reads as undeclared|could not be read at|UNREAD_POSTURE|Unread\(|Source::"` over the tracked tree outside `docs/posts`, read for each statement of an unread declaration's reading and each consumer of the source.

- `guard-kit/SPEC.md` §The declared confinement root — deltas 1 and 2.
- `guard-kit/SPEC.md` §The generic ruleset, rule `worktree_confinement` — delta 2.
- `guard-kit/SPEC.md` §Layout and configuration — delta 3.
- `native/src/guard/host.rs` — `confinement_for`, `Source`, the knob roster and `Host`, deltas 2 and 3.
- `native/src/guard/rules/reach.rs` — `worktree_refuses`' declared-source test and `worktree_confinement`'s refusal text, delta 2.
- `native/src/hook/write_confinement.rs` — the lazy selector read, the unread advise and the refusal text, deltas 1 and 2.
- `native/src/hook/mod.rs` — the member's knob roster, delta 3.
- `native/src/knobs/guard_kit.rs` — the row and its validation, delta 3.
- `guard-kit/templates/guard-config.knobs` and `scripts/guard-config.knobs` — delta 3.
- `guard-kit/gate-tests/write-confinement-guard.test.sh` and `guard-kit/gate-tests/worktree-confinement.test.sh` — delta 4.
- `.workflow/release-declarations.md` — delta 3.
- `docs/guard-kit/SPEC.md` — all deltas, regenerated.

## Retired spellings

- None — the selector is added and the unread reading's default stands, so no name leaves.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
