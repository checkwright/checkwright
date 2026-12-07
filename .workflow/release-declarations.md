# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-leftover-files` — new, `on-surface`: no tracked file, or none under a root `GATE_SDK_LEFTOVER_ROOTS` names, is a patch, merge or editor leftover (`*.orig`, `*.rej`, a merge tool's `_BASE_` copy, a swap file). Problem: a tree or an install stage could ship a patch, merge or editor leftover with no gate refusing it. Probe: `git ls-files | grep -E '\.(orig|rej)$'` — a hit is a leftover the gate now refuses, and none means nothing to do. To adopt it, register it in your `gates.list` (gate-sdk/SPEC.md §check-leftover-files).
- `check-gate-substrate-parity` — if you vendor gate-sdk, assertion I reds on the new `check-leftover-files` until you register it or declare `# unregistered: check-leftover-files — <reason>` in your `gates.list` (gate-sdk/SPEC.md §check-gate-substrate-parity). Problem: a kit member neither registered nor declared is one an adopter never decided on. Probe: none, the red names the member itself. Register it or declare it unregistered.

## Knob changes

- `GATE_SDK_LEFTOVER_ROOTS` — new: space-separated directories `check-leftover-files` walks on disk in place of the tracked tree, default empty. Problem: no gate read the leftover set a consumer meant to refuse. Probe: none, a knob no consumer meets until it registers the gate. Nothing to do.
- `GATE_SDK_LEFTOVER_CLASSES` — new: the leftover classes that gate refuses, any subset of `patch merge editor`, default all three; empty is the gate off, and a word outside the three refuses at exit 2. Problem: no gate read the leftover set a consumer meant to refuse. Probe: none, a knob no consumer meets until it registers the gate. Nothing to do.
- `GATE_SDK_LEFTOVER_GLOBS` — new: basename globs that gate refuses beside the classes, default empty. Problem: no gate read the leftover set a consumer meant to refuse. Probe: none, a knob no consumer meets until it registers the gate. Nothing to do.
- `GATE_SDK_LEFTOVER_ALLOW` — new: path globs that gate never reports, default empty. Problem: no gate read the leftover set a consumer meant to refuse. Probe: none, a knob no consumer meets until it registers the gate. Nothing to do.

## Behavior changes

- **`--guard-json calls`** — new: a consumer rule reads each call of a bash command with its separator, and each word's value with its quoting and expansion marks, as JSON. Problem: a consumer rule needing call bounds or a word's quoting re-implemented the shell reader. Probe: none, since a new mode changes no existing output. Nothing to do; a consumer rule reads it through `--guard-json field` (guard-kit/SPEC.md §Consumer rules).
- **`check-supersession`** — fixed: the record `CANON_KIT_SUPERSESSION_FILE` names is held out of its spelling corpus however the knob spells its path, absolute or relative to the toplevel (canon-kit/SPEC.md §check-supersession). Problem: a consumer naming the record absolutely got a finding on every subject line of the record itself. Probe: `git grep -nE 'CANON_KIT_SUPERSESSION_FILE[:=]"?/'` — a hit is a record named absolutely, whose own lines the gate stops reporting, and none means no change. Nothing to do.
