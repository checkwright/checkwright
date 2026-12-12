# SPEC amendment: surviving-mutant-controls

Pairs `surviving-mutant-controls`. A test control (evidence-kit/SPEC.md §Test controls) proves a named test can fail; nothing finds the changed line no test can fail on. A mutation tool scoped to the changed lines finds it as a surviving mutant. This amendment has `--run-validate` spawn a consumer's mutation command and record each survivor as a missing control, in a line grammar that names no language or tool.

**Direction (queue entry, and the lead's dispatch pre-ruling 3):** a mutation command knob and a survivor-line grammar, no language baked in, off when empty; the shipped kit names no tool, consumes the command's output through a stated line grammar, and keeps to the smallest contract an adopter can bind today.

**What the tree does today**, each with the probe that settled it:

- The spine runs suites, then each suite's controls, and writes a suite line and control lines; no third spawn exists. Probe: evidence-kit/SPEC.md §Test controls, *The control run*; `grep -n 'control=' native/src/evidence.rs`.
- The manifest's third field names the kind, `sha256=` or `control=`, and any other is a grammar error. Probe: evidence-kit/SPEC.md §Evidence manifest.
- `check-test-control` judges new tests against the iteration start, else `EVIDENCE_KIT_CONTROL_SINCE`. Probe: evidence-kit/SPEC.md §check-test-control and its knob line.
- No knob names mutation. Probe: `grep -n 'MUTATION\|mutant' evidence-kit/SPEC.md evidence-kit/templates/evidence-config.knobs` prints nothing.

## What changes

### (1) The mutation run {design-bearing} {user-facing: the lead's dispatch pre-ruling 3, a consumer command and a stated line grammar, off when empty}

**Not yet applied.** evidence-kit/SPEC.md §Test controls gains a subsection after *Honest limits*:

> **Surviving mutants.** A control proves a test the consumer named can fail. A changed line no test can fail on is found by mutating it: a mutant that every suite still passes is a **survivor**, a missing control. `EVIDENCE_KIT_MUTATION_CMD` names the consumer's mutation command; empty, the default, runs none and arms no assertion below.
>
> - **The spawn.** After the last suite and its controls, `--run-validate` spawns the command once from the toplevel, its argv one element per indexed line, with the **since commit** appended as its last argument: the iteration start, else `EVIDENCE_KIT_CONTROL_SINCE`, the revision §check-test-control (B) reads. A command knob, it is an indexed argv spawned directly with no shell, as `EVIDENCE_KIT_STATEMENT_WRITE_CMD` is (§Layout and configuration), never a word-split scalar. The command scopes its mutants to the lines changed since it, which is how the kit stays out of any language's diff mapping. With the knob set and no since commit, the run refuses at the guards' exit 2 before the claim, naming `EVIDENCE_KIT_CONTROL_SINCE`; a non-empty `EVIDENCE_KIT_CONTROL_SINCE` that resolves to no commit refuses the same way naming the revision, as §check-test-control's fail-closed read does, and a command that cannot be spawned is exit 3. The spawn runs whether or not every suite was reused (§bin/run-validate.sh, *A suite may be reused instead of run*), and the mutation line folds even where no suite line does. Its stdout is captured under the tmp dir as `validate-mutation.log`.
> - **The line grammar.** A blank line is skipped. Every other line is one survivor, `<path>:<line>: <text>`: split at the first `:` followed by decimal digits and `: `, `<path>` a tree-relative path, `<line>` its line, `<text>` the mutant's description. No survivor line is **clean**.
> - **The outcome** is `clean`, `survivors` or `failed`. A command that exits non-zero, cannot spawn, or prints a line the grammar does not parse is `failed`, and its verdict output names the cause: the exit status, the spawn error, or the first unparsed line and its number. A `failed` run records no survivor count, since a tool that broke midway reported a partial set.
> - **The verdict.** Each survivor prints as `missing control: <path>:<line>: <text>`, and `survivors` or `failed` fails the run at exit 1, as a control that witnesses no red does. The mutation line is written either way. The suites' own `verdict=` is unchanged.
>
> **Honest limits.** An equivalent mutant, one no test can tell from the original, prints as a survivor; the consumer filters it in its own tool's configuration, which the kit never reads. Whether the command scoped itself to the since commit is the command's to honour.

### (2) The mutation line {design-bearing}

**Not yet applied.** evidence-kit/SPEC.md §Evidence manifest: the third-field rule gains `mutation=`, a **mutation line**, and a bullet after the control line's:

> - **A mutation line is seven fields:** `<run-key> - mutation=<clean|survivors|failed> survivors=<n|-> <date> commit=<hex|-> cmd=<command-digest>`, written once per run whose `EVIDENCE_KIT_MUTATION_CMD` is set, after the last suite's lines. The second field is `-`, since the run spans every suite. `survivors=` is `-` exactly when the outcome is `failed`, and `cmd=` is the SHA-256 of one newline-terminated line, `mutation <elements>`, the argv elements re-joined with single spaces, one function in `native/src/evidence.rs` serving the writer and (A), so an edited command reads as a new one. A run supersedes the key's prior mutation line.

Every v2 reader learns the kind in the build that writes it: the fold in `native/src/evidence.rs`, `check-evidence-manifest`'s grammar arm and `check-test-control`, which skips it. The header stays v2, since no field of an existing kind moves.

### (3) The close holds the mutation line {design-bearing}

**Not yet applied.** evidence-kit/SPEC.md §check-evidence-manifest: (A) close-entry gains, where `EVIDENCE_KIT_MUTATION_CMD` is set, a mutation line for the current run key reading `mutation=clean` whose `cmd=` is the configured command's digest, else one red naming the outcome found or its absence; (B) grammar admits the mutation line's seven fields, `survivors=` coupled to the outcome as delta 2 states.

### (4) The knob and the spawn roster {mechanical}

**Not yet applied.** evidence-kit/SPEC.md §Layout and configuration gains `EVIDENCE_KIT_MUTATION_CMD` — the mutation command §Test controls spawns once per `--run-validate`, an indexed command knob taking no environment override, default empty, which runs none. It is a plain knob, outside the five declared families, and §bin/run-validate.sh's declared knob roster and spawned-program sentence name it. `native/src/knobs/evidence_kit.rs` gains its `Row::indexed` row. `evidence-kit/templates/evidence-config.knobs` gains it commented, beside the control examples, with a placeholder command naming no tool. gate-sdk/SPEC.md §The non-gate arm's `--run-validate` spawn sentence gains the mutation command. The descriptors of `check-evidence-manifest` and `check-test-control` change nothing: the command knob is read as a value, never a corpus (gate-sdk/SPEC.md §The `# graph:` manifest).

### (5) Fixtures and smoke {mechanical}

**Not yet applied.** `check-evidence-manifest` gains a `good/` case carrying a clean mutation line and `bad/` cases for a malformed mutation line and for a close with the knob set and the line reading `survivors`. evidence-kit's smoke runs `--run-validate` with a scripted command printing one survivor (exit 1, the `missing control:` line, a `mutation=survivors survivors=1` line), printing nothing (exit 0, `mutation=clean`), and exiting 1 (`mutation=failed survivors=-`).

## Producers and consumers

- **The since commit.** Producer: the state file's iteration start or the knob, one reader serving `check-test-control` (B) and the spawn. Consumer: the mutation command, as its last argument.
- **The survivor lines.** Producer: the consumer's command. Consumer: the spine's parser, which writes the verdict output and the count.
- **The mutation line.** Producer: the spine's writer. Consumers: the fold (supersession), `check-evidence-manifest` (A) and (B), `check-test-control` (skips). Probe for the full reader set: `grep -rln 'control=' native/src` lists `evidence.rs`, `gates/evidence_manifest.rs` and `gates/test_control.rs`.
- **The exit 1.** Producer: the verdict. Consumer: the validate stage reading `--run-validate`'s status, unchanged in meaning.
- **The predicate.** Not a consumer: the Statement carries no control and no mutation field, as §Test controls states for controls.

## Existing sections updated

- `evidence-kit/SPEC.md` — §Test controls (delta 1), §Evidence manifest (delta 2), §check-evidence-manifest (delta 3), §Layout and configuration, §bin/run-validate.sh's declared knob roster and spawned-program sentence (delta 4), and its all-suites-reused sentence (delta 1).
- `evidence-kit/README.md` — a sentence under its test-controls item naming the mutation command (delta 4), and `docs/evidence-kit/README.md`, its mirror.
- `native/src/knobs/evidence_kit.rs` — the knob row (delta 4).
- `evidence-kit/templates/evidence-config.knobs` — the commented knob (delta 4).
- `gate-sdk/SPEC.md` — §The non-gate arm's `--run-validate` spawn sentence (delta 4).
- `native/src/evidence.rs`, `native/src/gates/evidence_manifest.rs`, `native/src/gates/test_control.rs` — the spawn, the writer, the fold and the readers (deltas 1–3).
- `evidence-kit/gate-tests/check-evidence-manifest/` and `evidence-kit/smoke/` — the cases (delta 5).
- `docs/evidence-kit/SPEC.md`, `docs/gate-sdk/SPEC.md` — the on-site mirror, regenerated by its freshness gate's printed command (deltas 1–4).
- `<workflow-dir>/release-declarations.md` — a `## Knob changes` bullet for `EVIDENCE_KIT_MUTATION_CMD` and a `## Behavior changes` bullet for the manifest's new line kind, at the build that lands delta 2 (deltas 2 and 4).

## Retired spellings

- None — this amendment adds a knob and a line kind and retires no spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the template's commented knob carries no grounds (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical text it refines; the merged spec reads as one document.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Gaps filed** — cross-component gaps found during the work filed as debt.
- [ ] **Entry moved** — `surviving-mutant-controls` moves to Done once the battery, evidence-kit's fixtures and smoke and the crate tests are green.
