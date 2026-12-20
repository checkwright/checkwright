# SPEC amendment — a host reads its configured dependencies before close needs them

Amends `delegation-kit/SPEC.md`, `lifecycle-kit/SPEC.md` and `lifecycle-kit/templates/stages/close.md` for queue entry `host-dependency-preflight`. A host learns that a configured adapter's program is missing only when a close step spawns it, and that its peer channel names no directory only when the peer step runs. Either way the step fails partway through the close.

**The read is a native form of `--foreign-run`, and the peer half is the existing `--emit peer-list` (stage decision).** Whether a program resolves is the spawn's own question. On Windows the answer depends on `PATHEXT` and on the refused system-directory homonym (gate-sdk/SPEC.md §Fail-closed contract and §check-graph), so a session that emulates it with `command -v` disagrees with the spawn. `--emit peer-list` already refuses, at exit 2, a bound channel naming no usable directory (lifecycle-kit/SPEC.md §The peer request channel), so the peer half needs no new mechanism.

Refused:

- *Prose telling the session to run `command -v` on each program.* It emulates the spawn and misses the Windows resolution.
- *`env-probe`.* Its spawn set is the kit's own roster and takes no consumer argv (context-kit/SPEC.md §bin/env-probe).
- *A refusing `LIFECYCLE_KIT_ENTRY_PREFLIGHT` command.* A missing optional adapter would block the whole close, where today it costs one audit class a skip with notice.

## What changes

### (1) The preflight form {design-bearing} {user-facing: the queue entry's deliverable — one read naming each configured adapter whose program does not resolve; spec picks the home}

`delegation-kit/SPEC.md` gains, after §The keyed verdict and before §Layout and configuration (**Not yet applied**):

> ### The host preflight
>
> `bash gate-sdk/bin/run-gates.sh --foreign-run --preflight` resolves the program word of every argv the adapter knobs configure, and spawns nothing. The knobs are `DELEGATION_KIT_FOREIGN_ADAPTERS`, `_RESUME`, `_USAGE_CMD`, `_SPEND_CMD`, `_POST_TURN_CMD` and `_OUTBOUND_CMD`. It resolves each word as the spawn would: through the resolution the spawn funnel shares with the crate's probe (gate-sdk/SPEC.md §Fail-closed contract), and on Windows with the refusal of a system-directory homonym that the spawn applies to a name on its roster (gate-sdk/SPEC.md §check-graph). The probe alone answers true for such a name where the spawn refuses it. For each word that does not resolve, it prints one line on standard output, `foreign-preflight: <knob> <adapter>: <word> does not resolve`. A closing line follows: `foreign-preflight: <n> of <m> program(s) unresolved`, or `foreign-preflight: clean (<m> program(s) resolve)`.
>
> - **Exit 0** when every word resolves, none being configured included. **Exit 1** when any does not. **Exit 2** on a shape refusal, an operand or another option beside `--preflight`, or on a knob the table validator refuses.
> - **A word holding a substitution token** is not resolved, and the closing line counts it as skipped.
>
> - **Why a form of `--foreign-run`.** That arm already validates the adapter tables, and the form adds no arm row, as `--budget` adds none.
> - **Why spawn nothing.** A producer or a check may reach the network or write. Resolution is the question, and running the program is not needed to answer it.
> - **Honest limit:** a word holding a path separator is resolved from the toplevel, where the command knobs spawn. An adapter spawns from its clone or workspace, so the verdict for its relative word is the toplevel's. A program that resolves can still fail when it runs.

`native/src/runner.rs`'s `--foreign-run` usage gains the form, and §The foreign-vendor run's malformed-argv paragraph says that the `--preflight` form's shape is §The host preflight's.

### (2) Close reads the host first {mechanical} {user-facing: the queue entry's deliverable — the read runs before a close needs the dependencies}

`lifecycle-kit/templates/stages/close.md` §Session ritual gains, after the survey-record paragraph and before step 1 (**Not yet applied**):

> **Read the host's dependencies before step 1.** Run `--foreign-run --preflight` and `--emit peer-list` on the gate binary `GATE_SDK_NATIVE_BIN` names. Repair, on this host, every program the first names unresolved and any channel the second refuses, before the step that needs it. A step whose dependency you cannot repair takes its skip with notice, and the notice names the finding.

`lifecycle-kit/SPEC.md` §templates/stages/, §The close template, gains (**Not yet applied**):

> **Close reads its host before it needs it.** An audit's foreign executor and the peer channel are host configuration a rebuilt host can lose, and the step that needs one runs late in the close. Reading both at the start turns a mid-close failure into a repair made before the step. The read uses the oracles the steps themselves use: `--foreign-run --preflight` resolves as the spawn does, and `--emit peer-list` refuses as `--emit peer-reply` does.

### (3) Tests {mechanical}

`delegation-kit/SPEC.md` §Testing, the keyed-verdict rows, gains after the `--budget` form's row (**Not yet applied**):

> - **The `--preflight` form.** Configured words that all resolve exit 0, and an unresolvable adapter word and an unresolvable extractor word each print their line and exit 1. A word carrying `@RUN_DIR@` is skipped and counted, no table configured exits 0, and an operand beside the form is a shape refusal. No stub program runs. On a Windows host, a word resolving only through `PATHEXT` resolves, and a roster name found only in the system directory does not.

## Producers and consumers

- **Producers:** the `--preflight` form (delta 1). `--emit peer-list` is unchanged.
- **Consumers:** the close session's opening read (delta 2). A consumer may call the form from its own preflight hook.
- **Red on narrowing:** none. A new form adds nothing to an existing argv, and the close step only reads.
- **Release surface:** `.workflow/release-declarations.md` gains one bullet: the `--preflight` form, and the close template's new opening read.

## Existing sections updated

The roster comes from `git grep -n -e "--budget" -e "skip it with notice" -e "peer-list"` over the tracked tree outside `docs/posts`. Each hit was read for a statement of the arm's forms or of what close does before an audit.

- `delegation-kit/SPEC.md` — new §The host preflight, delta 1. §The foreign-vendor run's malformed-argv paragraph, delta 1. §Testing, delta 3.
- `native/src/emit/foreign_run.rs` and `native/src/runner.rs` — delta 1. `delegation-kit/README.md`'s `--foreign-run` forms list — delta 1.
- `lifecycle-kit/templates/stages/close.md` §Session ritual — delta 2. `lifecycle-kit/SPEC.md` §The close template — delta 2.
- `.workflow/release-declarations.md` — deltas 1 and 2.
- `docs/delegation-kit/SPEC.md` and `docs/lifecycle-kit/SPEC.md` — regenerated from deltas 1 to 3.

## Retired spellings

- None — no name moves.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
