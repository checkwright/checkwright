# SPEC amendment: hook-registration-behind-cd

A hook registered as `cd <dir> && <binary> --hook <member>` runs, and every reader of a registration passes over it. The feature roster calls the member unarmed, and `check-settings-paths` lets a misspelled member there through to block every call at run time. After this change the registration reader skips one leading `cd <one word> &&` and reads what follows as it reads any registration.

**The seam.** The grammar is kit mechanism. No knob is added.

## What changes

### (1) The registration grammar takes one leading `cd <word> &&`

**Not yet applied.** `hook::registration` drops the first three tokens where they are `cd`, one directory word and `&&`, and then reads today's grammar: assignments, `env`, `bash` or `sh`, the command token, `--hook`, the member and its tail. It drops them once. {design-bearing} {user-facing: the queue entry's Deliverable, the reader skips one leading `cd <one word> &&`}

- **The word** is one token that does not open with `-`, carries no shell syntax, no `(` and no backquote, and holds each quote character an even number of times. So `"$CLAUDE_PROJECT_DIR"` is one, and the first half of a quoted path with a blank, or of a substitution, is not.
- **The word is not resolved.** The reader says that a member is registered. It does not say that the directory exists.
- **`command_index` is unchanged.** It also finds the binary's own path for `check-settings-paths` and the grant for `compare-settings-allow`, and a relative path after a `cd` would be resolved against the wrong directory. So the path of a program behind `cd` is neither resolved nor counted, as today, while its member is now checked.

**Unread, and stated as limits of the grammar.** Each answers *not a member*, as it does today:

- `cd` ended by `;`, by `||` or by a newline, and `&&` with no blank on either side of it;
- `cd` with an option, or with no word;
- a directory holding a blank, quoted or escaped;
- a second `cd`;
- any other command ahead of the registration.

An entry in exec form has no shell. One whose `command` is `cd` itself starts no member and is not told apart.

### (2) The gates and the reports that read it

**Not yet applied.** The five callers of `hook::registration` take the form with no change of their own: `check-settings-paths`, `check-plugin-parity`, the enforcement map, the feature roster and `--emit context-load`. {mechanical} {user-facing: the queue entry's Deliverable, two gates may tighten}

- `check-settings-paths` now reports a member behind `cd` that the binary does not carry, a tail outside the `--hook` grammar and a relative `--knobs` or `--project` value.
- `check-context-load` now reads `session-context`, `agent-context` and `shell-guard` registered that way. A brief with no working bound, a session start that skips a restart and a guard with no primer therefore red there. A restart that only such a registration covers no longer reads as skipped.
- The feature roster and the enforcement map call such a member armed.

gate-sdk/SPEC.md says that three readers call the parser. The replacement names the five by what each reads, and gives no count.

### (3) The cases

**Not yet applied.** {mechanical}

- Unit cases in `native/src/hook/mod.rs`: the accepted form with the directory bare, quoted and as a variable, with an assignment after it, and with a tail. Each unread form, one case each.
- `context-kit/gate-tests/check-settings-paths/`: the bad fixture gains a misspelled member behind `cd`, and the good one a right member there. The good fixture's clean line does not change: a member behind `cd` adds no hook path, and the line counts no member.
- `context-kit/gate-tests/check-context-load.test.sh`: `session-context` behind `cd` with its budget off reds, and the same tree within budget names the registration it read.

## Producers and consumers

- **Producer:** a settings file or a kit template that registers a hook in the shell form.
- **Consumers:** the five callers in delta 2.
- **Obliged members:** none new. The red conditions of the two gates widen by the form. One narrows: a restart covered only by such a registration is no longer red.

## Existing sections updated

The roster comes from `git grep -n "registration(" native/src` and `git grep -n "registration grammar" -- "*.md"`.

- `gate-sdk/SPEC.md` — §The harness-integration arm: the grammar's paragraph takes the form and its limits, and the sentence on its readers names them all (deltas 1 and 2).
- `context-kit/SPEC.md` — §check-settings-paths: the member is read behind one `cd`, and the path there is not (delta 1). The section's closing sentence, which names two other readers of a registration, cites gate-sdk/SPEC.md's roster of them instead (delta 2).
- `native/src/hook/mod.rs` — `registration` and its unit cases (deltas 1 and 3).
- `context-kit/gate-tests/check-settings-paths/` — both fixtures (delta 3).
- `context-kit/gate-tests/check-context-load.test.sh` — the case (delta 3).
- `.workflow/release-declarations.md` — a tightened entry naming `check-settings-paths` and `check-context-load` (delta 2).

## Retired spellings

- None — every registration read today is read the same way.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
