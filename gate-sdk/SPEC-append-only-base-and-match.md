# SPEC amendment — check-append-only-rows finds its base and refuses an empty glob

`check-append-only-rows` has two refusals a consumer meets for no defect of its tree. Its default base, `origin/HEAD`, is absent from a clone whose only remote has another name, so the gate exits 2 until the knob is bound. And a declared glob matching no path checks nothing while the clean line reads as protection. This amendment gives the default base a fallback order and makes a glob matching no path refuse.

## What changes

### (1) An unresolved default base falls back to the upstream, then the sole remote's HEAD {design-bearing} {user-facing: the queue entry's deliverable names the order}

While `GATE_SDK_APPEND_ONLY_BASE` holds its default, `origin/HEAD`, and that ref does not resolve to a commit, the gate tries two refs in order before it refuses:

1. **The current branch's upstream**, `@{upstream}`, where the branch has one configured.
2. **The sole remote's HEAD**, `<remote>/HEAD`, where `git remote` lists exactly one remote.

The first that resolves is the base, and the merge base is taken from it as from the default. Where neither resolves, the gate exits 2 naming the knob, as today. The `help:` line then names the chain it tried, `git remote set-head <remote> --auto`, and a ref to set the knob to.

- **Only the default falls back.** A value the consumer set is the base the consumer chose, so a set ref that does not resolve still refuses at once. A typo must never pass by resolving to some other ref. A value equal to the default literal is read as the default, since the knob reader cannot tell the two apart and both mean the same base.
- **The red and clean lines name the ref a fallback took.** The label becomes `merge base <hash> of <ref>` when a fallback supplied the base, and stays `merge base <hash>` otherwise. A consumer reading a red can then tell which history it was held to.
- **Why the upstream first.** On the default branch the upstream is the remote's copy of that branch, which is the base the default names. **Honest limit:** on a branch tracking its own remote branch, the upstream holds the branch's pushed rows as well as the default branch's, so it refuses more, never less.
- **Why no fetch.** The gate still never fetches, on the Base bullet's grounds.

### (2) The fallback is this gate's alone; §The since-base corpus is unchanged {design-bearing}

The order lives in §check-append-only-rows, not in §The since-base corpus. A since-base reader's default is `GATE_SDK_BASE_REF`'s, `main`, a branch name a consumer binds by convention and a clone carries locally. Only this gate's default names a remote-tracking ref, which a clone with a differently named remote lacks. `native/src/since_base.rs` keeps its refusals, and this gate resolves its fallback in its own `resolve`.

### (3) A declared glob matching no path refuses at exit 2 {design-bearing} {user-facing: the queue entry hands the ruling to spec; ruled here to refuse, as §check-member-command does}

A `GATE_SDK_APPEND_ONLY_FILES` glob that matches no path in the base tree and no path in the index is exit 2, naming the knob and the glob, before any row is read. The index's paths are those `git ls-files` lists from where the gate reads its index blobs, so the fixture mode's base directory is excluded from them. Several unmatched globs print one line each.

- **Why a refusal and not a finding.** A typo is a configuration error, which the output contract refuses at 2, and §check-member-command refuses its unmatched glob the same way. A finding at 1 would tell a consumer to edit a row that does not exist.
- **Why the base or the index.** A glob matching a path deleted since the base still holds a shipped file, which reds as edited. A glob matching only a path the index adds holds nothing yet, but it is the consumer declaring a file before its first release, which is no typo.
- **It tightens an upgrading consumer.** A tree carrying a mistyped glob turns from clean to exit 2. The change is declared on the release declaration surface under §upgrade-smoke's grammar, with the `help:` line's remedy as its probe's answer.

### (4) Tests {mechanical}

A pair's `bad/` case exits 1, so neither refusal rides the fixture pair. `check-append-only-rows.test.sh`'s sandboxes gain:

- a clone whose one remote is named `backup`, with its branch tracking `backup/master` and the knob unset: the gate holds the index to that upstream, and the clean line names `of backup/master`;
- the same clone with no upstream and `backup/HEAD` set: the sole remote's HEAD is the base;
- two remotes, no upstream and no `origin/HEAD`: exit 2, the help naming the chain;
- the knob set to an unresolvable ref in a clone with an upstream: exit 2, no fallback taken;
- a glob matching nothing beside one that matches: exit 2 naming the unmatched glob, and a glob matching only a path deleted since the base still reds that path as edited.

The module's unit tests hold the fallback order over a stubbed resolver, so the order is pinned without a git spawn.

## Producers and consumers

- **The fallback base.** Producer: `resolve` in `native/src/gates/append_only_rows.rs`, on the default value only, reading `git rev-parse --verify` for each candidate and `git remote` for the remote count. Consumer: `rule`, which reads the base's paths and blobs as before, and the label, whose one reader is the person reading the verdict line.
- **The unmatched-glob refusal.** Producer: `rule`, after the grammar refusals and the base's resolution, since it reads the base listing, and before any row is read, from the knob map, that listing and a `git ls-files` listing. An unresolvable base is therefore refused first, as today. Consumer: the exit contract, read by `run-gates` and the hooks as every exit 2 is.
- **The release declaration.** Producer: the build session landing delta 3, appending to `<workflow-dir>/release-declarations.md`. Consumer: the close composing the release note.

## Existing sections updated

- `gate-sdk/SPEC.md` — §check-append-only-rows: the Base bullet gains the fallback order, its default-only rule and the label (delta 1); the **Red** bullet's two spellings gain the label's `of <ref>` form (delta 1); a bullet beside **Paths** gains the unmatched-glob refusal (delta 3); the Honest limits paragraph gains the upstream limit (delta 1). §Layout and configuration's `GATE_SDK_APPEND_ONLY_BASE` line says the default falls back (delta 1).
- `docs/gate-sdk/SPEC.md` — the mirror, regenerated (deltas 1 and 3).
- `native/src/gates/append_only_rows.rs` — `resolve` and `rule` (deltas 1 and 3), unit tests (delta 4).
- `gate-sdk/gate-tests/check-append-only-rows.test.sh` — the sandbox cases (delta 4).
- `.workflow/release-declarations.md` — the tightening and the fallback, under their roles (deltas 1 and 3).

Probe for the readers of the knob and the help text: `git grep -n 'APPEND_ONLY_BASE\|set-head origin'` over the tracked tree, the mirror and dated posts aside, which returned the SPEC's two lines, the test script, the module and its knob row in `native/src/knobs/gate_sdk.rs`, whose default is unchanged.

## Retired spellings

- None — the amendment adds a fallback and a refusal, renaming nothing.

## Definition of Done

- A clone whose only remote is not `origin`, with the knob unset, runs the gate against its upstream or its remote's HEAD; a set, unresolvable knob still refuses.
- A glob matching no path in the base or the index refuses at exit 2 naming it.
- §The since-base corpus is unchanged, and gate-sdk's fixture suite and `check-append-only-rows.test.sh` are green.
- The release declaration surface names both changes.
