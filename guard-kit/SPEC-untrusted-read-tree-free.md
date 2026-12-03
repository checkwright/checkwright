# SPEC amendment: untrusted-read-tree-free

Pairs `untrusted-read-tree-free`. `untrusted-read-guard` is tree-bound because its roots default `~/`-led, which the tree-free path rule refuses, so a session outside a repository gets no Read, Grep or Glob block on a download. This amendment resolves a `~/`-led root against the home under the tree-free mark, holds every other root to the absolute rule, and marks the row tree-free.

**What the tree does today**, each bullet with the probe that settled it:

- The member's `HOOKS` row carries `tree_free` false, its comment naming the `~/` default and the shared project knob file. Probe: `grep -n -A8 "untrusted-read-guard" native/src/hook/mod.rs`.
- Under the mark a path-valued knob's resolved value is held to `walk::path_root`, so `~/Downloads` is a fault. Probe: `grep -n "fn tree_free_path" native/src/hook/mod.rs` and gate-sdk/SPEC.md §The harness-integration arm, the mark's path bullet.
- The member already reads a `~/`-led root against the host's home variable and a relative one against the working directory the arm stands in. Probe: `grep -n "HOME_VAR\|walk::cwd" native/src/hook/untrusted_read.rs`; `HOME_VAR` is `USERPROFILE` on Windows and `HOME` elsewhere (`grep -n "HOME_VAR" native/src/sessions.rs`).
- A tree-free member is owed a generated knob page under `docs/hooks/`, and `init --user` prints a registration only for a tree-free row. Probe: `ls docs/hooks/` and installer/SPEC.md §The user install.
- The member's refused knob read already declines through `hook::decline`. Probe: `grep -n "fn refused" native/src/hook/untrusted_read.rs`.

## What changes

### (1) The roots under the mark {design-bearing} {user-facing: a Read, Grep or Glob of a download in a session outside a repository goes from no block to block, where the member is registered per user}

**Not yet applied** — guard-kit/SPEC.md §Untrusted downloads, the bullet **Why it reads a repository.**, is replaced by:

> - **Under the tree-free mark** (gate-sdk/SPEC.md §The harness-integration arm) the member runs with no repository. A `~/`-led root resolves against the home, as it does inside one, and the resolved value is held to the mark's absolute rule. A relative root, and a `~/`-led one where the home variable is unset, is a knob fault: the member declines through `hook::decline`, naming `GUARD_KIT_UNTRUSTED_ROOTS` and the value, and judges nothing, since a root resolved against the firing directory would name a different directory on each firing. A Grep or Glob with no `path` reads the payload's working directory, which the harness sends absolute.
> - **Honest limit: its shell half stays tree-bound.** Rule `untrusted_bundle_read` lives in the shell guard, which reads the main checkout. Outside a repository a Read of a download is refused and a shell read of it is not. Inside a repository with no `--knobs`, both halves read the same project knob file, as before.

### (2) The row and the arm's roster {mechanical}

**Not yet applied** — the member's `HOOKS` row carries `tree_free` true and its comment states what it reads under the mark. gate-sdk/SPEC.md §The harness-integration arm's fifth-column paragraph lists `untrusted-read-guard` among the tree-free members, "Each of the other five" becomes "Each of the other four", and its sentence "`untrusted-read-guard`'s roots default `~/`-led, which the tree-free path rule refuses, and it reads the project knob file its shell half reads (guard-kit/SPEC.md §Untrusted downloads)." is deleted. The mark's path bullet gains:

> A value a member's owning section reads `~/`-led against the home, `untrusted-read-guard`'s roots among them, is resolved before the test, and an unset home is the fault.

The roster test's tree-bound list drops the member.

### (3) The knob page and the user registration {mechanical} {user-facing: `init --user untrusted-read-guard` prints its registration}

**Not yet applied** — `docs/hooks/untrusted-read-guard.md` is a hand-written page, as every tree-free member's is, in the commit that sets the column, since `check-hook-knobs-fresh` reds a tree-free member with no page (gate-sdk/SPEC.md §check-hook-knobs-fresh). Only its knob block is generated, by `--emit hook-knobs --write`, and the gate holds that block. The page is named on the install page's session-hook list (`docs/install.md`, the bullet naming the five hooks), and the generated site projections it reaches regenerate (docs/generated-projections.md). `init --user` reaches the member through the column, so it places the binary and the knob file and prints a before-tool-call registration on the Read, Grep and Glob matcher the row already carries. installer/SPEC.md §The user install derives its operand set from the column and lists no member, so it takes no edit; the knob file it places carries no untrusted knob, and the kit's `~/Downloads` default applies.

### (4) The tests {mechanical}

**Not yet applied** — the member's unit tests gain: a tree-free payload reading `~/Downloads/a.json` with a home set, blocked; a relative root under the mark, declined naming the knob; an unset home with a `~/` root under the mark, declined. `guard-kit/gate-tests/untrusted-read-guard.test.sh` gains a case running the member with `--knobs <absolute file>` from a directory outside any repository.

## The seam

Kit mechanism: the resolution under the mark and the column. Consumer config: the user knob file `init --user` places, whose roots the adopter edits.

## Producers and consumers

- **The tree-free verdict.** Producer: the member, under a per-user registration or any no-repository firing. Consumer: the session.
- **The decline on a relative root or unset home.** Producer: the member under the mark. Consumer: the session and the user, through the advise `hook::decline` prints.
- **Point 2, roster-holding readers.** The `HOOKS` column and every reader §The harness-integration arm names for it: the arm's dispatch, the `--knobs` refusal, the registration parser, `init --user`, the table's own tests and `check-hook-knobs-fresh` (deltas 2 and 3). Probe: `git grep -n -e "tree_free" -e "tree-free" -- native/src gate-sdk/SPEC.md installer/SPEC.md guard-kit/SPEC.md`.
- **Point 5, narrowing.** `--knobs` on this member moves from a grammar refusal at exit 2 to accepted; no registration that worked before stops working. Probe: `grep -n "tree-free members" native/src/hook/mod.rs` for the refusal's printed roster.
- **Fields.** None added.

## Existing sections updated

Roster probe: `git grep -n "untrusted-read-guard" -- . ':!docs'` over the tracked tree.

- `guard-kit/SPEC.md` §Untrusted downloads (delta 1).
- `gate-sdk/SPEC.md` §The harness-integration arm — the fifth-column paragraph and the mark's path bullet (delta 2).
- `native/src/hook/mod.rs` and `native/src/hook/untrusted_read.rs` (deltas 1, 2 and 4).
- `docs/hooks/untrusted-read-guard.md`, new and hand-written, its knob block generated, and `docs/install.md`'s session-hook bullet (delta 3).
- `guard-kit/gate-tests/untrusted-read-guard.test.sh` (delta 4).
- `.workflow/release-declarations.md` — a Behavior changes bullet led by the member's name (delta 1).
- `docs/guard-kit/SPEC.md` and `docs/gate-sdk/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — the member keeps its name and the column its spelling; only the row's value moves.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the decline's advise names the knob, the value and the remedy.
- [ ] **Merged with no information lost** — the tree-free reading is stated in the member's section, and the arm's paragraph names the member.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `untrusted-read-tree-free` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
