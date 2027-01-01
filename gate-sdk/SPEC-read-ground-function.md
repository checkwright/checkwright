# SPEC amendment: read-ground-function

A `?` read ground names the function that holds its walk, where it named the walk's line. A line number moves on every edit above it. A function's name moves only when someone renames it.

**The seam.** All mechanism: the grammar, the crate test that holds it and the grounds are gate-sdk's. Nothing here is a consumer's to set.

## What changes

### (1) A ground names a function

§check-reads-couples states the ground as `<class>@<path>:<line>`. The colon stays and only its right side changes, so the class, the path and the `via` clause read as before. `--reads <name>` prints the ground in its second column and `--emit reads-census` in its fourth, so a reader of either sees the new spelling. {design-bearing} {user-facing: the lead's steer on `read-ground-line-pin`, 2027-01-01, in the set record of the queue's iteration header}

**Not yet applied.** The opening of the ground paragraph becomes:

> **The ground is `<class>@<path>:<fn>`, and a locator off its site's home module carries one `via` clause.** `<path>` is crate-relative, and `<fn>` is the bare name of the function whose body holds the walk the `?` stands for. A name outlives an edit beside it, where a line number would move with every row added above.

In the rest of that paragraph, "Where the walk line lies in the home module" becomes "Where that function lies in the home module", "on the way to the walk line" becomes "on the way to it", and "The locator on the walk line ties it to a walk" becomes "The locator ties it to a walk".

### (2) The assertion finds one walk in that function

The locator assertion reads the named function's body instead of one line. A function holding two walks is refused, since its ground would stay green after the walk it stands for was gone. The body is read through the crate's own Rust reader (§The Rust code reader), so a call in a comment or a string counts for nothing. {design-bearing}

**Not yet applied.** The first two bullets of the assertion's red list become:

> - names a file that does not resolve, or a function that file's shipped code (§The test-code classifier) does not define exactly once;
> - names a function whose body does not hold exactly one call of a member of the root-entry roster the recursive-walk refusal below reads, wherever that function lives. With none, the walk is gone. With two, the ground does not say which it stands for, so the grounded walk moves to a function of its own;

**Not yet applied.** The sentence "A ground pins its walk's line number, so an edit shifting that line moves the ground in the same commit, and the assertion reds a ground resolving to a line calling no root-entry member until it does." becomes:

> An edit beside a walk leaves its ground alone. A ground is edited where its walk moves to another function, or that function is renamed.

In the paragraph on what the assertion decides, "never the path from symbol to walk line" becomes "never the path from symbol to that function", and "The locator names the walk rather than transcribing" becomes "The locator names the walk's function rather than transcribing".

### (3) Five functions part with a walk

Five functions hold more than one root-entry call today, so delta 2 refuses a ground on them: `rule` in gates/gate_substrate_parity.rs, `run` in gates/shim_restatement.rs, `rule` in gates/license_line.rs, `run` in gates/readme_roster.rs and `run` in gates/template_registry_parity.rs. The roster is a probe's, run over the locations the registry's grounds pin: 38 locations in 36 functions, each defined once in its file, and 31 of those functions hold one call. In each of the five, a walk a ground names moves to a helper of its own, and the gate's behavior does not change. The assertion of delta 2 re-runs the probe at every test. {mechanical}

### (4) The grounds and the seeded refusals

Every `?` ground in native/src/gates/mod.rs takes its function's name, and so do the two messages and the comments there that spell the old grammar. The seeded test keeps one seed for each kind of refusal. Its two line seeds become a function the file does not define, a function with no walk and a function with two. {mechanical}

### (5) The release declaration

One bullet under `## Behavior changes` in .workflow/release-declarations.md says that `--reads` and `--emit reads-census` print a function's name where they printed a line number. Its probe finds a script that reads either column, and its remedy is to read a name there. {mechanical} {user-facing: the lead's steer on `read-ground-line-pin`, 2027-01-01, in the set record of the queue's iteration header}

## Producers and consumers

- **The ground's function name.** Producer: whoever adds or moves a `?` declaration in the registry, which the compiler already refuses without a ground. Consumers: the locator assertion, which reads the class, the path, the name and the clause at each crate test run, and `--reads <name>` and `--emit reads-census`, which print the ground whole. §check-reads-couples reads the roots that arm prints and takes no part of a ground apart.
- **The assertion's corpus** stays every `?` site. Its red condition is delta 2's two bullets beside the unchanged three.
- **Every member's satisfying value.** 31 of the located functions satisfy delta 2 as they stand, and delta 3 gives the other five theirs.
- **Prior flow.** The same-commit repin after an unrelated edit goes, and no step replaces it.

## Existing sections updated

Roster from `git grep -n` for `<class>@<path>`, `walk line` and `dynamic@` over the tracked tree.

- `gate-sdk/SPEC.md` — §check-reads-couples: the ground paragraph, the red list, the sentence on a shifted line, and the sentences on what the assertion never decides and what the locator names (deltas 1 and 2).
- `native/src/gates/mod.rs` — the locator assertion and its seeded refusals, the compile-time message and the grounds (deltas 1, 2 and 4).
- `native/src/gates/gate_substrate_parity.rs`, with `shim_restatement.rs`, `license_line.rs`, `readme_roster.rs` and `template_registry_parity.rs` beside it — one helper each (delta 3).
- `.workflow/release-declarations.md` — the declaration (delta 5).

## Retired spellings

- `<class>@<path>:<line>` — the old grammar (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
