# SPEC amendment: append-only-shipped-rows

Pairs `append-only-shipped-rows`. Some files only grow once shipped: a migration once applied, a pin row once released. Editing or deleting a row the default branch already carries breaks every tree that applied it, and nothing reds on it before review. This amendment adds a kit-shipped gate over a consumer-declared file set, holding each row the base carries to survive unedited in the index.

**Direction (queue entry, and the lead's dispatch pre-ruling 3):** a gate over a declared file set where a branch may add rows but never edit or delete one the default branch carries, red naming the edited row and the default-branch commit; its kit settled at spec, the file set and the row grammar consumer knobs, off when empty; language-neutral, naming no tool.

**Settled here.**

- **The kit is gate-sdk.** The gate reads git and files and no kit's surface, which is gate-sdk's own member class, as `check-config-surface` is.
- **The row grammar is a two-value choice, not a pattern.** `line` covers a row-per-line file, a pin table or a changelog; `file` covers a file-per-row set, a migrations directory. A consumer regex for a row would be the smallest-contract violation pre-ruling 3 refuses, since neither shape needs one.
- **The base is a ref, default `origin/HEAD`**, the remote's default branch. Where it does not resolve the gate refuses and names `git remote set-head origin --auto`, which writes a ref from the network; the gate never runs it, the act being outward (doctrine-kit/DOCTRINE.md rule 39).

**What the tree does today**, each with the probe that settled it:

- No member compares rows against a base ref. Probe: `grep -rln 'append-only\|APPEND_ONLY' gate-sdk native/src` prints nothing.
- Keyed knobs and the pruned-walk glob match exist and are reused. Probe: gate-sdk/SPEC.md §check-config-surface's `GATE_SDK_CONFIG_DECLARED[<owner>]` and `native/src/gates/config_surface.rs`'s `walk::pattern_match` call.

## What changes

### (1) check-append-only-rows {design-bearing} {user-facing: the lead's dispatch pre-ruling 3, consumer file-set and row-grammar knobs, off when empty}

**Not yet applied.** gate-sdk/SPEC.md gains a section after §check-config-surface:

> ### check-append-only-rows
>
> **A row the base carries survives in the index unedited.** A branch may add rows to a declared file, or files to a declared set, and may not edit or delete one already shipped. `GATE_SDK_APPEND_ONLY_FILES[<glob>] = <line|file>` declares the set, keyed by a glob over tree-relative paths matched as the config sweep matches, its value the row grammar. Empty, the default, is dormant.
>
> - **Base.** `GATE_SDK_APPEND_ONLY_BASE`, default `origin/HEAD`, resolved to a commit with `git rev-parse --verify`. One that does not resolve is exit 2 naming the knob, with a `help:` line naming `git remote set-head origin --auto` or a ref to set the knob to. The gate never fetches.
> - **Paths** are the base tree's paths matching a declared glob, so a file deleted since the base is still read. A path two globs match takes the first in declared order.
> - **`line`.** The base file's rows are its lines that are neither blank nor start with `#`. They must appear in the index file's lines in base order, extra lines anywhere between them allowed. Each base row the subsequence check cannot place is one red.
> - **`file`.** The base file must exist in the index byte-identical. A missing or changed file is one red.
> - **Red** names the path, the row's base line number and text (for `line`) and the base commit's abbreviated hash, `edited shipped row: <path>:<n> (in <base>@<hash>): <row>` or `edited shipped file: <path> (in <base>@<hash>)`, with a `help:` line naming the remedy: restore the row and add the change as a new row.
>
> Its knobs are `GATE_SDK_APPEND_ONLY_FILES` and `GATE_SDK_APPEND_ONLY_BASE`. **Fixture mode.** Given `<base-dir>` as an operand, it reads the base tree from that directory in place of a ref, so the fixture pair needs no remote.
>
> **Honest limits.** A row moved, edited and moved back reads as unedited. A `line` row duplicated in the base needs as many copies in the index. The gate reads the base it can resolve, so a stale `origin/HEAD` lets a row the remote shipped since pass until the next fetch.

The descriptor is `gate-sdk/checks/check-append-only-rows.gate`: `# graph: couples=* dir=one valve=none tier=precommit trigger=*`, `# install: on-surface`, `# armed-by: GATE_SDK_APPEND_ONLY_FILES` and `# spec: gate-sdk/SPEC.md §check-append-only-rows`. The couple is `*` and no `knob:` token, since a bare token on a keyed knob expands to its `<glob>=<grammar>` wire elements, which cover no path, and the corpus is whichever paths the declared globs match in the working tree and the base. The module is `native/src/gates/append_only_rows.rs`, born native.

### (2) Knobs {mechanical}

**Not yet applied.** gate-sdk/SPEC.md §Layout and configuration gains `GATE_SDK_APPEND_ONLY_FILES` (keyed, glob to `line` or `file`, default empty: dormant; any other value is a knob-shape refusal at exit 2) and `GATE_SDK_APPEND_ONLY_BASE` (a ref, default `origin/HEAD`). A glob carrying `]`, `=` or a tab cannot be a key (§The knob file), so a consumer spells such a path with a glob that avoids the character. `native/src/knobs/gate_sdk.rs` gains the rows, the files knob a keyed row and the base a scalar, and the gate's registry declaration in `native/src/gates/mod.rs` names both.

### (3) Registration, fixtures and smoke {mechanical}

**Not yet applied.** `scripts/gates.list` carries `# unregistered: check-append-only-rows — this tree declares no append-only file set`, and `gate-sdk/smoke/install.sh`'s heredoc the matching `# smoke-unregistered:` line (§check-gate-substrate-parity assertions I and J). `gate-sdk/gate-tests/check-append-only-rows/` holds a `good/` case (rows appended between and after base rows; a new file in a `file` set) and `bad/` cases (an edited `line` row; a deleted file in a `file` set).

## Producers and consumers

- **The declared set and grammar.** Producer: the consumer's knob file. Consumer: this gate alone.
- **The base.** Producer: git, through the knob's ref. Consumer: this gate; its `help:` line names the outward repair it does not perform.
- **The findings.** Consumer: the pre-commit hook and the battery, as for every precommit gate.

## Existing sections updated

- `gate-sdk/SPEC.md` — the new section (delta 1) and §Layout and configuration (delta 2).
- `gate-sdk/checks/check-append-only-rows.gate`, `native/src/gates/append_only_rows.rs`, the gate registry in `native/src/gates/mod.rs` — the member (delta 1); `native/src/knobs/gate_sdk.rs` — the knob rows (delta 2).
- `gate-sdk/README.md`'s gate-roster block and `docs/gate-sdk/README.md`, its mirror — the new name, which §check-readme-roster holds (delta 1).
- The generated projections the new descriptor and section move: `docs/enforcement.md`, `docs/check-graph.html`, `docs/llms-full.txt`, `docs/requirements.md`, `docs/value.md` and `.workflow/surface-ceiling.txt`, each regenerated by its freshness gate's printed command (docs/generated-projections.md) (deltas 1–2).
- `scripts/gates.list`, `gate-sdk/smoke/install.sh`, `gate-sdk/gate-tests/check-append-only-rows/` — registration and cases (delta 3).
- `docs/gate-sdk/SPEC.md` — the on-site mirror, regenerated (deltas 1–2).
- `<workflow-dir>/release-declarations.md` — a `## New and tightened gates` bullet for the new member, a `## Knob changes` bullet for its two knobs, and the bullet telling an adopter's own `gates.list` to register the member or declare `# unregistered:` against §check-gate-substrate-parity assertion I, at the build that lands delta 1 (deltas 1–3).

## Retired spellings

- None — this amendment adds a member and two knobs and retires no spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Merged with no information lost** — the merged spec reads as one document.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Gaps filed** — cross-component gaps found during the work filed as debt.
- [ ] **Entry moved** — `append-only-shipped-rows` moves to Done once the battery, gate-sdk's fixtures and smoke and the crate tests are green.
