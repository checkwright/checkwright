# SPEC amendment: leftover files

Pairs `leftover-file-gate`. No gate refuses the files a patch, a merge tool or an editor leaves beside the file it worked on, so the tracked tree, or a stage directory an install assembles, can ship `README.md.orig` or a `.main.rs.swp`. This amendment adds a born-native gate, `check-leftover-files`, over the tracked tree by default and over consumer-named roots where configured, its pattern set a selection of shipped classes plus the consumer's own globs, with a per-path exception valve.

**What the tree does today**, each bullet with the probe that settled it:

- No shipped gate reads these patterns. Probe: `grep -rn '\.orig\|\.rej\|\.porig' native/src/gates`, no hit.
- This repo tracks no file any default class matches, so registering the gate here is green at landing. Probe: `git ls-files | grep -E '\.(orig|rej|porig)$|_(BACKUP|BASE|LOCAL|REMOTE)_[0-9]|_(LOCAL_LCONFL|REMOTE_RCONFL)_[0-9]|~$|\.sw[a-p]$|(^|/)\.#|(^|/)#.*#$'`, exit 1 over the tracked paths.
- None of the patterns is gitignored here, so the fixture files commit without `-f`. Probe: `git check-ignore -v x.orig x.rej a~ .a.swp x_BASE_1.c x_LOCAL_LCONFL_1.c '#a#' .#a`, exit 1.
- git's merge tool writes exactly these side files, each `<stem>_<NAME>_<pid><ext>`: `_BACKUP_`, `_BASE_`, `_LOCAL_` and `_REMOTE_`, and, under `mergetool.hideResolved`, `_LOCAL_LCONFL_` and `_REMOTE_RCONFL_`; it keeps its backup as `<file>.orig`. A dotted `.BASE.` spelling is none of git's, so no class carries it. Probe: `grep -n '_BACKUP_\|_LCONFL_\|_RCONFL_\|\.orig' /usr/libexec/git-core/git-mergetool` on git 2.56.1, the assignments of `BACKUP`, `LOCAL`, `LCONFL`, `REMOTE`, `RCONFL` and `BASE`.
- The crate's whole-string glob matcher takes `*`, `?` and bracket classes. Probe: `grep -n "b'\['" native/src/walk.rs`, in `glob_here`.
- A path-set knob read as operands-else-knob has precedent in `GATE_SDK_PIPEFAIL_PATHS` (gate-sdk/SPEC.md §check-pipefail-readers), and an all-path trigger in `couples=* … trigger=*` (`grep -h "^# graph:" */checks/*.gate | grep -E 'couples=\*[ ,]' | grep -c 'trigger=\*'`, four members).

**Why a tracked-tree default and an on-disk walk for a named root.** A leftover beside a developer's edit is untracked scratch until someone stages it, and a pre-commit red on a file nobody is committing teaches bypassing; the tracked listing is what a clone receives. A stage directory is build output, untracked or ignored by construction, so a root the consumer names is walked on disk, untracked and ignored files read. That settles the entry's open question.

**Why the classes are a selection and `off` is an empty one.** Which leftovers a consumer refuses is a class set another adopter could reasonably set differently (doctrine-kit/DOCTRINE.md, Policy-as-choice): a tree may track a `*.orig` fixture for patch tooling, or a `*~` file a generator emits. Each class is therefore deselectable, and a consumer's own globs extend the set. With no class selected the gate's whole predicate is gone, and that is `off`, one of the selectable values: the gate prints its clean line asserting nothing, and its descriptor declares `# armed-by: GATE_SDK_LEFTOVER_CLASSES`, so `doctor` reports it disarmed rather than as coverage (§The install disposition).

**Why `on-surface`.** Holding the tracked tree to a leftover-free set is a house rule: a tracked `*.orig` is not wrong on its own terms the way a dangling link is (§The install disposition). So `init` does not register it; an adopter opts in by its `gates.list` line.

## What changes

### (1) The gate {design-bearing} {user-facing: the lead's dispatch of 2026-12-07 relaying the adopter's ask — a native gate over a configured path set, default the tracked tree, the pattern set a consumer selection with off available, a pair refusing README.md.orig, the root configurable for an install stage; the disposition on-surface by §The install disposition}

**Not yet applied.** gate-sdk/SPEC.md gains a section after §check-exec-bit:

> ### check-leftover-files
>
> `checks/check-leftover-files.gate` (`precommit`, binary-dispatched, `# install: on-surface`). Invariant: no file in the corpus is a patch, merge or editor leftover, a file a tool wrote beside the one it worked on and nobody meant to ship.
>
> **The corpus** is each directory given as an operand, else each `GATE_SDK_LEFTOVER_ROOTS` member, walked on disk with untracked and ignored files read, since a stage an install assembles is untracked by construction. With neither, it is the tracked tree, `git ls-files` from the toplevel, since a leftover nobody staged is no commit's content. The shared prune set applies to both (§lib/gate.sh). A file is judged by its final path component, case-sensitively, through the crate's whole-string glob matcher; a directory is never a finding. An operand or a root naming no directory refuses at exit 2, as does a non-repo cwd with no root; a walk or listing that cannot be read is exit 3.
>
> **The pattern set** is the union of the selected classes and the consumer's globs:
>
> - `patch` — `*.orig`, `*.rej`, `*.porig`;
> - `merge` — what `git mergetool` writes beside the merged file: `*_BACKUP_[0-9]*`, `*_BASE_[0-9]*`, `*_LOCAL_[0-9]*`, `*_REMOTE_[0-9]*`, `*_LOCAL_LCONFL_[0-9]*` and `*_REMOTE_RCONFL_[0-9]*`, its `.orig` backup being the `patch` class';
> - `editor` — `*~`, `.*.sw[a-p]`, `.#*`, `#*#`.
>
> `GATE_SDK_LEFTOVER_CLASSES` selects the classes and `GATE_SDK_LEFTOVER_GLOBS` adds basename globs. A class word outside the three refuses at exit 2. An empty `GATE_SDK_LEFTOVER_CLASSES` is the gate off, its globs and valve unread (doctrine-kit/DOCTRINE.md, Policy-as-choice): the gate asserts nothing and says so. `GATE_SDK_LEFTOVER_ALLOW` is the per-path valve: a path matching one of its globs, `*` spanning `/`, against the path as reported, is no finding.
>
> A finding is `<path>: [<CLASS>] leftover file matching '<pattern>'`, `<CLASS>` the class upper-cased or `GLOB` for a consumer glob, the path toplevel-relative in the tracked mode and root-prefixed in a walk. The `help:` line says to delete the file, or to name it in `GATE_SDK_LEFTOVER_ALLOW` where it is meant to ship. The clean line counts the files judged and names the corpus, `tracked tree` or the roots. The `# graph:` is `couples=* dir=one valve=none tier=precommit trigger=*`, so any staged path, a knob file among them, re-fires it.
>
> **Honest limit:** a pattern names a file by its spelling, so a leftover renamed by hand passes, and a legitimate file spelled like one needs the valve.

gate-sdk/SPEC.md §Layout and configuration gains, beside `GATE_SDK_EXEC_GLOBS`:

> - `GATE_SDK_LEFTOVER_ROOTS` (default empty): space-separated directories §check-leftover-files walks on disk in place of the tracked tree.
> - `GATE_SDK_LEFTOVER_CLASSES` (default `patch merge editor`): the leftover classes that gate refuses, any subset of the three.
> - `GATE_SDK_LEFTOVER_GLOBS` (default empty): basename globs that gate refuses beside the classes.
> - `GATE_SDK_LEFTOVER_ALLOW` (default empty): path globs that gate never reports.

In code:

- `native/src/gates/leftover_files.rs`: the class table as one `const`, the corpus read, the matcher loop and the output. Unit cases hold each class pattern against a firing and a near-miss name (`notes.original`, `DATABASE.md`, `my_LOCAL_notes.md`, `swap.md`), the unknown-class refusal and the empty-class-selection skip.
- `native/src/gates/mod.rs` registers the member; `native/src/knobs/gate_sdk.rs` gains the four rows as whitespace-list scalars (`.words()`), the classes row validated against the three words.
- `gate-sdk/checks/check-leftover-files.gate` carries the `# graph:`, `# install: on-surface`, `# armed-by: GATE_SDK_LEFTOVER_CLASSES` and `# spec:` lines.

### (2) The fixture pair and the scenario test {design-bearing}

**Not yet applied.** `gate-sdk/gate-tests/check-leftover-files/`:

- `bad/` — `args` is `stage`; `stage/README.md.orig`, `stage/lib/app_BASE_4242.c` and `stage/.notes.md.swp` each fire, under the class each names in `expect.txt`, with the `help:` line. This is the adopter's repro: a stage directory holding `README.md.orig`.
- `good/` — `args` is `stage`; `stage/README.md`, `stage/notes.original`, `stage/DATABASE.md` and `stage/my_LOCAL_notes.md`, each a near-miss. A case runs in its own directory with no repository of its own, so the pair holds the walk mode; the tracked mode is the scenario test's below.

`gate-sdk/gate-tests/check-leftover-files.test.sh`, through `gate_run`, covers what the pair cannot: a tracked-mode red on a committed leftover in a temp repository and the same file untracked passing; `GATE_SDK_LEFTOVER_ROOTS` naming an untracked stage; an absent root at exit 2; `GATE_SDK_LEFTOVER_CLASSES=patch` passing a swap file; a consumer glob firing as `GLOB`; the allow valve; an unknown class at exit 2 and an empty class selection the clean skip; a non-repo cwd with no root at exit 2.

### (3) Registration here, the roster and the declaration {mechanical}

**Not yet applied.**

- `scripts/gates.list` registers `check-leftover-files`, default knobs, over the tracked tree; the probe above makes it green at landing.
- `gate-sdk/README.md`'s `gate-roster` block gains the gate (§check-readme-roster).
- `gate-sdk/smoke/install.sh` registers `check-leftover-files` in its registry heredoc, or declares it `# unregistered:`, since `check-gate-substrate-parity` assertions I and J red a kit member neither registers nor declares, and `check-install-disposition` assertion B reads the smoke scripts (gate-sdk/SPEC.md §Consumer smoke).
- `.workflow/release-declarations.md` gains, under New and tightened gates, `check-leftover-files` — new, `on-surface`. Problem: a tree or an install stage could ship a patch, merge or editor leftover with no gate refusing it. Probe: `git ls-files | grep -E '\.(orig|rej)$'`; a hit is a leftover the gate now refuses, and none means nothing to do. Under the same section, `check-gate-substrate-parity` — if you vendor gate-sdk, assertion I reds on the new `check-leftover-files` until you register it or declare `# unregistered: check-leftover-files — <reason>` in your `gates.list`. Problem: a kit member neither registered nor declared is one an adopter never decided on. Probe: none, the red names the member itself. Under Knob changes, one bullet per knob, each led by its backticked name, `GATE_SDK_LEFTOVER_ROOTS`, `GATE_SDK_LEFTOVER_CLASSES`, `GATE_SDK_LEFTOVER_GLOBS` and `GATE_SDK_LEFTOVER_ALLOW`, each `— new` with its default. Problem: no gate read the leftover set a consumer meant to refuse. Probe: none, a knob no consumer meets until it registers the gate.
- The generated projections the new member moves regenerate by their own commands (docs/generated-projections.md): `docs/check-graph.html`, `docs/enforcement.md`, the docs mirrors, `docs/llms-full.txt` and whichever footprint and value pages their freshness gates name.

## Producers and consumers

- **The findings.** Producer: the gate (delta 1). Consumers: the committing session at pre-commit and the battery; an adopter's install script running the direct form over its stage.
- **The four knobs.** Producer: the consumer's knob file. Consumers: the gate, and the knob validator for the class word set (delta 1).
- **The class table.** Producer: the crate constant (delta 1). Consumers: the matcher, and the SPEC section, which states the same patterns; a pattern change edits both in one commit.
- **The fixture pair.** Consumers: `--run-gate-tests`, and `check-gate-fixture-coverage`, which reds a registered member without one (delta 2).
- **The registry line.** Consumers: the battery, the hook's `# graph:` dispatch, and `check-readme-roster`, which holds the kit README's roster to the kit's `checks/` (delta 3).
- **Point 5.** No delta narrows a corpus; the gate is new.
- **Point 6.** Each class's patterns are named in delta 1, each with a firing name in delta 1's unit cases.

## Existing sections updated

Roster probe: `grep -n "GATE_SDK_EXEC_GLOBS\|^### check-exec-bit" gate-sdk/SPEC.md`; `grep -n "gate-roster" gate-sdk/README.md`; the generated projections from docs/generated-projections.md.

- `gate-sdk/SPEC.md` §Layout and configuration and the new §check-leftover-files (delta 1).
- `native/src/gates/leftover_files.rs`, `native/src/gates/mod.rs`, `native/src/knobs/gate_sdk.rs`, `gate-sdk/checks/check-leftover-files.gate` (delta 1).
- `gate-sdk/gate-tests/check-leftover-files/`, `gate-sdk/gate-tests/check-leftover-files.test.sh` (delta 2).
- `scripts/gates.list`, `gate-sdk/README.md`, `gate-sdk/smoke/install.sh`, `.workflow/release-declarations.md` (delta 3).
- `.workflow/surface-ceiling.txt`, re-stamped with the growth it ratchets (all deltas).
- `docs/gate-sdk/SPEC.md`, `docs/gate-sdk/README.md`, `docs/check-graph.html`, `docs/enforcement.md`, `docs/llms-full.txt` (all deltas).

## Retired spellings

- None — no delta retires a spelling; every name here is new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the merged section states the gate; the grounds above relocate into its prose or stay in history.
- [ ] **Merged with no information lost** — the section reads as one document with §check-exec-bit and §check-root-tiering beside it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
