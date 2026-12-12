# SPEC amendment: undeclared-break-detector

Pairs `undeclared-break-detector`. `check-release-change-declared` reads what was declared, so a breaking API change nobody declared passes it. Detecting a break is language semantics, which a consumer's checker owns. This amendment adds a kit-shipped gate that spawns the consumer's break checker and holds each break it reports to a declaration on the release declaration surface, in a line grammar that names no language or tool.

**Direction (queue entry, and the lead's dispatch pre-ruling 3):** a consumer break-detector command knob whose every reported break must be covered by a release declaration, red naming the break; no language baked in, off when empty; the shipped kit names no tool, consumes the command's output through a stated line grammar, and keeps to the smallest contract an adopter can bind today.

**Settled here.**

- **A new kit member, not an arm of `check-release-change-declared`.** That gate is declared in this tree's own `scripts/` and no kit ships it, so an arm there would reach no adopter. Probe: `ls scripts/check-release-change-declared.gate gate-sdk/checks/ | grep release` lists the `scripts/` descriptor alone, and gate-sdk/SPEC.md §check-release-change-declared states no kit ships it.
- **The declared side is the release declaration surface**, with no knob of its own, for the ground gate-sdk/SPEC.md's release declaration surface paragraph gives: a knob would configure the gate away without satisfying it. The surface drains at each release, so it holds exactly the unreleased declarations, and a break id declared for an older release cannot cover a new one.
- **The base is the nearest `v*` tag**, as `check-release-change-declared` derives it, appended to the command. The surface holds the declarations since that tag, so checker and surface read the same span.
- **The tier is `align-only`.** A consumer's checker is of unbounded cost, often a full build of the base, which no commit should pay; the full battery runs it.

**What the tree does today**, each with the probe that settled it:

- No kit member spawns a break checker, and no knob names one. Probe: `grep -rn 'BREAK' gate-sdk/SPEC.md` prints nothing.
- The surface is `<workflow-dir>/release-declarations.md`, a `## ` section per declared role, each holding bullets. Probe: gate-sdk/SPEC.md, the release declaration surface paragraph.

## What changes

### (1) check-break-declared {design-bearing} {user-facing: the lead's dispatch pre-ruling 3, a consumer command and a stated line grammar, off when empty}

**Not yet applied.** gate-sdk/SPEC.md gains a section after §check-release-change-declared:

> ### check-break-declared
>
> **Every break the consumer's checker reports is declared on the release declaration surface.** Telling a breaking change from a compatible one is the semantics of the consumer's language, so the gate spawns the consumer's checker and holds only its report to the surface. `GATE_SDK_BREAK_CMD` names the checker, a command knob; empty, the default, makes the gate dormant.
>
> - **Base.** The nearest `v*` tag reachable from `HEAD`, derived as §check-release-change-declared derives it. No commit, or no such tag, is dormant: there is no release to break.
> - **The spawn.** The checker runs once from the toplevel, its argv split as every command knob is (§The knob file), with the base tag appended as its last argument. A non-zero exit, a spawn failure, or a run outliving `GATE_SDK_BREAK_TIMEOUT` seconds (default `600`, killed with every process it started) is exit 3 naming the cause, since a checker that broke reported a partial set.
> - **The line grammar.** A blank line is skipped. Every other stdout line is one break: its first whitespace-delimited token is the **break id**, the rest of the line its description. An id is any token the checker prints, a symbol path, say.
> - **Covered.** A break is covered when a top-level bullet in any section of `<workflow-dir>/release-declarations.md`, read from the index, contains its id with a blank, a backtick or the line's edge on each side. An absent surface covers nothing.
> - **Red** is one finding per uncovered break, `undeclared break: <id> — <description>`, with a `help:` line naming the remedy: declare it in the surface's behavior section, or revert the change.
>
> It reads the surface's path from `GATE_SDK_WORKFLOW_DIR` and its knobs are `GATE_SDK_BREAK_CMD` and `GATE_SDK_BREAK_TIMEOUT`. **Fixture mode.** Given `<surface> <breaks>` as operands, it reads the break lines from the file `<breaks>` in place of a spawn and the surface from `<surface>`, so the fixture pair needs no checker.
>
> **Honest limits.** The gate holds what the checker reports; a break the checker cannot see passes. Coverage is by token, so a bullet naming the id in another sense covers it.

The descriptor is `gate-sdk/checks/check-break-declared.gate`: `# graph: couples=knob:GATE_SDK_WORKFLOW_DIR/release-declarations.md dir=one valve=none tier=align-only`, `# install: on-surface`, `# armed-by: GATE_SDK_BREAK_CMD` and `# spec: gate-sdk/SPEC.md §check-break-declared`. The couple is the surface the gate reads, a rooted token; the command knob is no couple, since it holds argv elements and no corpus, and the derivation stops at a command, deriving its kit file (§The `# graph:` manifest). The module is `native/src/gates/break_declared.rs`, born native.

### (2) Knobs and rosters {mechanical}

**Not yet applied.** gate-sdk/SPEC.md §Layout and configuration gains `GATE_SDK_BREAK_CMD` (a command knob, default **empty**: the checker §check-break-declared spawns; empty is dormant) and `GATE_SDK_BREAK_TIMEOUT` (positive integer seconds, default `600`). `native/src/knobs/gate_sdk.rs` gains the rows, the command knob a `Row::indexed` and the bound a scalar, and the gate's registry declaration in `native/src/gates/mod.rs` names both. §The non-gate arm's sentence beginning "One gate spawns a consumer's command too" gains `check-break-declared` and `GATE_SDK_BREAK_CMD`. The crate-arms-per-package amendment edits the same sentence, so the first of the two to land rewrites it count-free ("Gates spawn a consumer's command too, outside that test, whose roster is arms: …", one clause per gate), and the later appends its clause.

### (3) Registration, fixtures and smoke {mechanical}

**Not yet applied.** `scripts/gates.list` carries `# unregistered: check-break-declared — this tree runs no API break checker`, and `gate-sdk/smoke/install.sh`'s heredoc carries the matching `# smoke-unregistered:` line, satisfying §check-gate-substrate-parity assertions I and J. `gate-sdk/gate-tests/check-break-declared/` holds a `good/` case (a break whose id a behavior bullet names) and `bad/` cases (an id no bullet names; an id appearing only inside a longer token).

## Producers and consumers

- **The break lines.** Producer: the consumer's checker. Consumer: the gate, by its line grammar.
- **The base tag.** Producer: the shared nearest-tag derivation. Consumer: the checker, as its last argument.
- **The surface.** Producer: the sessions that declare changes. Consumer: this gate, beside the readers §check-release-change-declared and the close's transcription already are; its format is unchanged.
- **The findings.** Consumer: the battery's output and its exit, as for every gate.

## Existing sections updated

- `gate-sdk/SPEC.md` — the new section (delta 1), §Layout and configuration and §The non-gate arm (delta 2).
- `gate-sdk/checks/check-break-declared.gate`, `native/src/gates/break_declared.rs`, the gate registry in `native/src/gates/mod.rs` — the member (delta 1); `native/src/knobs/gate_sdk.rs` — the knob rows (delta 2).
- `gate-sdk/README.md`'s gate-roster block and `docs/gate-sdk/README.md`, its mirror — the new name, which §check-readme-roster holds (delta 1).
- The generated projections the new descriptor and section move: `docs/enforcement.md`, `docs/check-graph.html`, `docs/llms-full.txt`, `docs/requirements.md`, `docs/value.md` and `.workflow/surface-ceiling.txt`, each regenerated by its freshness gate's printed command (docs/generated-projections.md) (deltas 1–2).
- `scripts/gates.list`, `gate-sdk/smoke/install.sh`, `gate-sdk/gate-tests/check-break-declared/` — registration and cases (delta 3).
- `docs/gate-sdk/SPEC.md` — the on-site mirror, regenerated (deltas 1–2).
- `<workflow-dir>/release-declarations.md` — a `## New and tightened gates` bullet for the new member, a `## Knob changes` bullet for its two knobs, and the bullet telling an adopter's own `gates.list` to register the member or declare `# unregistered:` against §check-gate-substrate-parity assertion I, at the build that lands delta 1 (deltas 1–3).

## Retired spellings

- None — this amendment adds a member and two knobs and retires no spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Merged with no information lost** — the merged spec reads as one document.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Gaps filed** — cross-component gaps found during the work filed as debt.
- [ ] **Entry moved** — `undeclared-break-detector` moves to Done once the battery, gate-sdk's fixtures and smoke and the crate tests are green.
