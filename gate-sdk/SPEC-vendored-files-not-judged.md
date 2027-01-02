# SPEC amendment: vendored-files-not-judged

In a project that `init` set up, the checks that judge content also judge the kit's own files. The project cannot fix what they find there, and the reading takes seconds on each commit. After this change those checks leave the vendored files out.

**The seam.** The rule is kit mechanism. What is vendored is read off the project's own `checkwright.lock`. No knob is added, and no project's layout is named.

## What changes

### (1) The crate's prune carries the vendored set

**Not yet applied.** `walk::prune_dirs` builds one more private part of its value, the vendored set, and the crate's listing filters leave its members out. {design-bearing} {user-facing: the lead's ruling that recorded files under a kit root and the placed binary are left out and the files the user owns stay judged}

**What is vendored**, where the walk's root holds a `checkwright.lock` at the schema this binary reads:

- each path in `files` under a directory `kits` names;
- the path in `files` outside those directories whose file name is the gate binary's, with or without `.exe`. *The name needs no knob, and it covers the other OS's binary in a tree two systems share.*

Everything else is judged: a seed, a knob file, the registry, and a file under a kit directory that `files` does not record. With no lock, or one that is unreadable, not JSON or at another schema, nothing is vendored. So a fault in the lock makes a check judge more, never less. The verbs that read the lock still report the fault.

**Where the set is asked.** In `path_pruned` and `pruned_under`, which filter a listing. `Descent` never asks it, so a walk, a link target, a registry lookup, a hook and the coupling graph still see every file. `tracked_suites` tests the suite's own path for it, since today it tests only the directory above the tests directory.

**Four readers ask for the prune without the set**, through one method that returns the value less its vendored part:

- `check-marked-block-fresh` and `check-member-command` match a glob the project wrote and refuse one that matches nothing. Such a glob names an input, which may be a vendored file.
- `check-door-binding` sweeps the files and directories the project lists, and refuses a directory it finds empty.
- canon-kit's comment surface has an owner for this question, `CANON_KIT_SCAN_KIT_ROOTS`, which already leaves the kit directories out by default.

### (2) The two script lints leave the vendored set out and say so

**Not yet applied.** `check-shellcheck` and `check-psscriptanalyzer` glob their targets, so no listing filter reaches them. Each drops the vendored targets from its set by a public test for that set alone. *The whole prune would not do, since it drops `gate-tests/` by name and these gates lint the suites.* {mechanical} {user-facing: the queue entry's bound that an emptied check prints its not-applicable line}

- A set that held targets and is empty after the drop prints `clean (not applicable: every script here is vendored)` and exits 0.
- A set empty before the drop stays exit 2.
- A missing ShellCheck, or a PowerShell host that does not resolve, is still refused first, at exit 3.
- Positional directories are not filtered: they name what to read.

### (3) The tests

**Not yet applied.** Each case is red, or green where it must be red, on the binary of today. {mechanical}

A `gate-tests` suite builds one repository with a lock, a kit directory and a placed binary:

1. A vendored file holding a banned term, a pipe defect in a vendored script and in a vendored suite, and a vendored script ShellCheck refuses: `check-tree-terms`, `check-pipe-membership` and `check-shellcheck` are clean.
2. The same term in the recorded agent file reds.
3. The same term in an unrecorded file under the kit directory reds.
4. With the lock removed, the cases of 1 red. So they do with the lock's schema changed.
5. `check-shellcheck` over vendored targets alone prints the not-applicable line and exits 0. Over no target at all it exits 2.
6. `--diff` names the edited vendored file.

Unit tests in `walk.rs` hold the value: the two kinds of member, the binary under both spellings, a lock with each fault, and that `Descent` enters a directory whose files are all vendored. One more holds that the four readers of delta 1 pass where their glob or page names only vendored files.

The build session times `--measure-commit` on a starter install with `check-tree-terms`, `check-commit-msg`, `check-exec-bit` and `check-shellcheck` registered. It must be under 2 seconds.

## Producers and consumers

- **Producer:** `init`, which writes `kits` and `files` on every install. This repo holds no lock, so its own kits stay judged and no second rule is needed here.
- **Consumers of the set,** from `git grep -n "path_pruned\|pruned_under\|tracked_shell_tree\|tracked_suites" -- native/src`: `check-tree-terms`, `check-leftover-files`, `check-pipe-membership`, `check-path-dialect`, `check-path-names`, `check-kit-ref-liveness`, `check-gate-exemption-tasks`, `check-gate-substrate-parity` (its read of the tracked shell scripts), `check-config-surface`, `check-consumer-value-literal`, `check-docs-cname-parity`, `check-docs-collapsible`, `check-docs-liquid-parse`, `check-docs-render-fidelity`, `check-exec-write`, `check-reads-couples`, `check-rust-orphan-module`, `check-script-preflight`, `check-site-count` and `--emit port-blockers --tree`. Delta 2 adds `check-shellcheck` and `check-psscriptanalyzer`.
- **Red conditions.** All of these red on a violating file, so a smaller set only removes findings, with these exceptions. The two lints of delta 2 refuse an empty set, and so do the three gates delta 1 exempts. `check-site-count` also compares a count, over the sites the project's rule names, so a rule that counts a vendored file reads fewer. `check-reads-couples` compares roots, not files.
- **No check whose subject is the vendored files goes blind.** They read by path, not through a listing filter. *Evidence: a full install was run with the set modelled through `GATE_SDK_PRUNE_PATHS`, over each of the 167 shipped gates. No exit code moved, and the output moved for four: `check-leftover-files`, `check-path-dialect`, `check-pipe-membership` and `check-tree-terms`. A vendored declaration without its `# install:` line, a removed fixture pair, a broken `# graph:` line, an edited library and a deleted template red `check-install-disposition`, `check-gate-fixture-coverage`, `check-gate-tamper` and `check-template-registry-parity` alike in both.* The gates that had no knob set were read, not run.
- **`check-exec-bit` keeps its set.** A lost executable bit breaks a vendored file where it stands, and `diff` compares content, so no other reader reports it.

## Existing sections updated

The roster is from `git grep -n "GATE_SDK_PRUNE_PATHS\|shared prune\|empty target\|vendored kit shell" -- '*.md'`, less the release posts. The replacement text below is the whole SPEC change. It leaves gate-sdk/SPEC.md shorter.

- `gate-sdk/SPEC.md` §lib/gate.sh, after the paragraph that opens "The crate's prune also carries `GATE_SDK_PRUNE_PATHS`" (delta 1). Add: "**It also carries the vendored set**, so a listing filter leaves out what `init` placed, and a check that judges the project through one does too: where the walk's root holds a `checkwright.lock` this binary reads, each path `files` records under a recorded kit, and the gate binary, known by its file name. A seed, a knob file and an unrecorded file stay judged. Only a listing filter asks for the set, never a descent, so a link, a registry lookup, the graph and a check that walks a kit for its own files see every file. A reader matching a path the project wrote takes the prune without it. A lock that is absent or cannot be read vendors nothing."
- `gate-sdk/SPEC.md` §check-tree-terms, the two paragraphs "The path prune." and "Superseded." (delta 1). Both become: "**The path prune.** `GATE_SDK_TREE_TERMS_PRUNE_PATHS` names directories this gate alone skips, in both modes, beside what the shared prune drops (§lib/gate.sh). Its grammar and match are `GATE_SDK_PRUNE_PATHS`', and any other value refuses at exit 2 before a file is read. It stays so an existing binding keeps its one-gate width, and retires once no consumer binds it."
- `gate-sdk/SPEC.md` §check-pipe-membership, **The corpus** (delta 1). "and whose path above it is unpruned" becomes "whose path above it is unpruned and which is not vendored".
- `gate-sdk/SPEC.md` §check-shellcheck (delta 2). In the invariant, after the empty-set clause: "A set the vendored files alone filled is clean, as not applicable (§lib/gate.sh)." In **The gate ships to adopters for their own shell**, the last two sentences, from "When a tree's last `.sh` leaves", are deleted. In **A narrowing of its corpus is safe**, "which is why an emptied target set is exit 2 rather than a clean line" becomes "which is why a derivation that selects nothing is exit 2".
- `gate-sdk/SPEC.md` §check-psscriptanalyzer (delta 2). "an empty target set while armed is exit 2, on §check-shellcheck's ground that a derivation selecting nothing has verified nothing" becomes "an empty target set while armed is read as §check-shellcheck reads one".
- `gate-sdk/SPEC.md` §port-blockers, **The corpus is derived** (delta 1). "and every directory `GATE_SDK_PRUNE_PATHS` names" becomes "and what the crate's prune drops by path (§lib/gate.sh)".
- `installer/SPEC.md` §The manifest, the reader cell of the `files` row (delta 1). Add: "The gates' prune reads it with `kits` for the files no content check judges (gate-sdk/SPEC.md §lib/gate.sh)."

## Retired spellings

- None — the change adds a rule to an existing value and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
