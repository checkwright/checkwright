# SPEC amendment — the tree-terms tip scan reads its pattern files from where it runs

gate-sdk/SPEC.md §Layout and configuration calls each file `GATE_SDK_TREE_TERMS_PATTERN_FILES` names "from the repository root", and §check-tree-terms repeats it ("each a path from the repository root"). §check-tree-terms' range mode makes that true wherever it runs, because it enters the toplevel before it reads a knob. The tip scan does not, so a direct run below the root reads a pattern-file path against the working directory and refuses a root-relative file as missing, at exit 2, where a run from the root finds it. The battery front-end enters the root first, so a battery run is unaffected.

The pattern file is the only knob-named file with this shape. `GATE_SDK_LEXICONS` and `GATE_SDK_LEXICON_ACCEPTED_OVERLAPS` are read through the lexicon module, which resolves each named path against the repository toplevel on every entry, so their roster bullets are true as written and stay.

The tip scan cannot enter the root the way the range mode does. Every fixture case runs it in a case dir below the root, and the case's own knob layer, `scripts/gate-sdk-config.knobs` read relative to the working directory, names pattern files relative to that case dir (§check-tree-terms, "A case dir is not its own repository"). Entering the root would resolve a case's files against the outer tree and break every case. This amendment keeps the tip scan's resolution and corrects the contract to say so: a pattern file resolves from the directory the knob layer is read from, which is the working directory. It also names the remedy on the one refusal that misleads.

## What changes

### (1) The knob roster says the tip scan resolves pattern files from the working directory {design-bearing}

gate-sdk/SPEC.md §check-tree-terms, after the `GATE_SDK_TREE_TERMS_PATTERN_FILES` paragraph, gains (**Not yet applied**):

> **The tip scan resolves a pattern file from the working directory.** Its knob layer is read from there (§The knob file), so a path the layer names resolves from the same directory, and a case dir's layer names its files from the case dir. A run from the repository root, which is how the battery front-end and the hooks run it, therefore reads each path from the root. A direct run below the root reads it from where it stands. The range mode enters the root instead, since a patch's paths are root-relative.

The two sites that say "from the repository root" of the pattern-file knob change (**Not yet applied**): §Layout and configuration's `GATE_SDK_TREE_TERMS_PATTERN_FILES` bullet reads "ERE pattern files, each resolved from the directory §check-tree-terms runs in (the repository root on a battery run)", and §check-tree-terms' paragraph for the knob reads "each a path from the directory it runs in, the repository root on a battery run", each keeping the rest of its sentence. The lexicon and accepted-list bullets stay as written.

### (2) A below-root miss names the root run {design-bearing} {user-facing: the queue entry's deliverable names the below-root refusal}

The tip scan's pattern-file missing refusal, `check-tree-terms: <knob> names a pattern file that is missing: <path>`, keeps its line and exit 2. Where the working directory is below the toplevel and the path exists from the toplevel, the refusal adds one line (**Not yet applied**):

> `  help: <path> exists from the repository root; a pattern file resolves from the working directory, so run from the root`

The help fires only on that shape, so a fixture case's own missing-file refusal, run below the root against a path the outer tree lacks, prints as now. The lexicon and accepted-list refusals read from the toplevel and carry no help line. §check-tree-terms' fail-closed paragraph states the line.

### (3) The test drives the below-root tip scan {mechanical}

`gate-sdk/gate-tests/commit-msg-range.test.sh` already proves that a range-mode run below the root finds a root-relative knob pattern file. The tip-scan counterpart rides `gate-sdk/gate-tests/check-tree-terms.test.sh`'s sandbox, which already runs `--emit term-retired` from the root and below it: below the root, the tip scan with the knob naming a root-relative file exits 2 and carries the help line, and from the root it finds the file. §check-tree-terms' paragraph naming that sandbox's cases adds the sentence.

## Producers and consumers

- **The resolution rule.** Producer: the tip scan's pattern-file read. Consumers: an adopter running the binary directly, the battery front-end and the hooks, which enter the root, and the fixture cases, which rely on the case-dir resolution.
- **The help line.** Producer: the tip scan's missing-file refusal. Consumer: the adopter reading it; the test in delta 3 holds it.

## Existing sections updated

- `gate-sdk/SPEC.md` — §check-tree-terms' resolution paragraph, fail-closed paragraph and test paragraph, §Layout and configuration's `GATE_SDK_TREE_TERMS_PATTERN_FILES` bullet (deltas 1, 2, 3).
- `docs/gate-sdk/SPEC.md` — the mirror, regenerated (deltas 1, 2, 3).
- `native/src/gates/tree_terms.rs` — the missing-file refusal's help line (delta 2).
- `gate-sdk/gate-tests/check-tree-terms.test.sh` — the below-root tip-scan case (delta 3).

Probe for the roster: `git grep -n "from the repository root"` over `gate-sdk/SPEC.md` for the pattern-file knob's two sites, and the `names a pattern file that is missing` refusal's sites in `tree_terms.rs`.

## Retired spellings

- None — the two sentences are reworded in place, and the phrase "from the repository root" stays correct in the knob roster's other bullets.

## Definition of Done

- gate-sdk/SPEC.md states the tip scan's pattern-file resolution and the help line, and its mirror is regenerated.
- The refusal carries the help line on the below-root shape alone, and the test proves the exit, the line and the root run.
- The native crate builds, and the battery, gate-sdk's fixture suite and the crate's tests are green.
