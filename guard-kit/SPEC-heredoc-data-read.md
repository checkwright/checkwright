# SPEC amendment: heredoc-data-read

Pairs `heredoc-data-bundle-read`. Rule `untrusted_bundle_read` judges every reader's heredoc body as code text, so a data heredoc that only writes a file, such as `cat <<EOF > notes.md` whose text names `~/Downloads`, is refused like a script that opens the download. This amendment narrows the heredoc arm to the two shapes where a body can reach a download: the body is a program's code, or it is a reader's input whose output the session reads back.

**Direction (lead decision, not a ruling):** judge a heredoc body only where the program is an interpreter, or where the body is the program's stdin with no output redirect. A pipe into an interpreter stays judged. The amendment carries the narrowing as asserted behavior; it does not widen the rule anywhere else.

**Decision (lead, 2026-12-03, not a ruling):** two readings the direction left open, as delta 1 states them: a here-string takes the same narrowing, since the rule follows the stdin channel rather than the operator, and an `xargs`-led segment's body stays judged whatever its redirects.

**What the tree does today**, each bullet with the probe that settled it:

- The heredoc arm reads every body a reader's segment opens, with no regard to the program or the segment's redirects. Probe: `grep -n "first_body" native/src/guard/rules/bundle.rs`, the loop over `ctx.body(c, k)` under any reader.
- A here-string is read by the same arm, as code text, through the input-target read. Probe: `grep -n "fn input_targets" native/src/guard/rules/bundle.rs` and guard-kit/SPEC.md §The rule roster, the heredoc bullet's "and so does a here-string".
- The only heredoc row in the bash cases is an interpreter's: `python3 - <<EOF` opening a download. Probe: `grep -n "Downloads" guard-kit/guard-tests/cases.tsv`, row 14.
- "Interpreter" already has two readers that share one fact: rule `script_interpreter`'s arm (b) and rule `worktree_confinement`'s program-bearing exclusion, both reading `GUARD_KIT_SCRIPT_INTERPRETERS`. Probe: `grep -n "exactly two" guard-kit/SPEC.md`, the knob bullet, and `grep -n "fn program_bearing" native/src/guard/rules/mod.rs`.

## What changes

### (1) The heredoc arm reads a body only where it can reach a program {design-bearing} {user-facing: a data heredoc written to a file that names a download root goes from block to allow}

**Not yet applied** — in guard-kit/SPEC.md §The rule roster, rule `untrusted_bundle_read`'s second firing bullet,

> - the segment's heredoc body holds such a run, and so does a here-string, which is code text;

becomes:

> - the segment's heredoc body holds such a run, where the body can reach a program: the segment's program is an **interpreter**, or the segment carries no **output redirect**, so the body is the program's input and what it prints returns to the session. A here-string is read the same way, as code text.
>
>   An **interpreter** is a program whose input is code: `bash` and `sh`, a PowerShell host as rule `script_interpreter`'s arm (c) names one, `source` and `.`, rule `sed_file`'s walker rows, and every `GUARD_KIT_SCRIPT_INTERPRETERS` member. An **output redirect** is any redirect of descriptor 1: `>`, `>|`, `>>`, `&>`, `&>>`, the same with an explicit `1`, and a duplication such as `>&2`. Its target is not read, so `/dev/null` counts. A pipe is no redirect, so a body piped on to an interpreter stays judged. A segment led by `xargs` has its body judged whatever its redirects, since `xargs` turns its input into its program's words rather than data.

The rule's honest limits gain:

> A program that writes its input to a file operand, `tee` among them, is still judged when its segment carries no output redirect, since its output also returns to the session; `tee <file> <<EOF >/dev/null` is the spelling that passes.

### (2) The interpreter knob gains a third reader {mechanical}

**Not yet applied** — guard-kit/SPEC.md §Layout and configuration, the `GUARD_KIT_SCRIPT_INTERPRETERS` bullet's sentence "It has **exactly two** readers by design: arm (b)'s trigger, and rule `worktree_confinement`'s program-bearing exclusion, which reads the same fact — a member's program lives in text no declaration can describe." becomes:

> Its readers are arm (b)'s trigger, rule `worktree_confinement`'s program-bearing exclusion and rule `untrusted_bundle_read`'s heredoc arm, and each reads the same fact: a member's program lives in text, here a body, that the call carries as data.

The shared read is `program_bearing` in `native/src/guard/rules/mod.rs`, which holds the walker rows and the knob's members and is called from both rules, never a second roster. It holds neither the shell hosts (`bash`, `sh`, a PowerShell host), `source` nor `.`, which are no walker row and no knob member, so the heredoc arm layers those over the shared call in `bundle.rs` and the shared read gains none of them: rule `worktree_confinement` reads it as a program whose write form lives in its text, a different fact from a program whose input is code.

### (3) The cases {mechanical}

**Not yet applied** — `guard-kit/guard-tests/cases.tsv` gains rows under the rule's block, each body naming `~/Downloads/a.json`:

- a `cat` heredoc redirected to a file, and a `tee <file>` heredoc redirected to `/dev/null`, each no longer blocked by this rule, their verdict whatever the later roster gives;
- a `cat` heredoc with no redirect, blocked;
- a `cat` heredoc piped to `python3`, blocked;
- a `bash` heredoc redirected to a file, blocked, since the program is an interpreter;
- a here-string to `cat` redirected to a file, no longer blocked by this rule;
- an `xargs jq .` heredoc redirected to a file, blocked.

## The seam

Kit mechanism: the narrowed arm and its definitions. Consumer config: the interpreter roster, already `GUARD_KIT_SCRIPT_INTERPRETERS`; no knob is minted.

## Producers and consumers

- **The narrowed arm.** Producer: the rule, at every bash call. Consumer: the session, which meets no block on a data heredoc to a file.
- **The interpreter predicate.** Producer: rule `script_interpreter`'s host match and `GUARD_KIT_SCRIPT_INTERPRETERS`, which this repo's `scripts/guard-config.knobs` leaves at its default. Consumers: the three rules delta 2 names, the walker rows and the knob's members through `program_bearing` and the shell hosts, `source` and `.` through the arm's own layer over it.
- **Point 2, roster-holding readers.** The knob bullet's reader roster (delta 2). Probe: `git grep -n "SCRIPT_INTERPRETERS" -- guard-kit native/src/guard` over the kit and the guard module.
- **Point 5, narrowing.** The corpus of judged heredoc and here-string bodies narrows. The red condition that leaves: a reader's body naming a bundle path on a segment carrying an output redirect, the program no interpreter. The red conditions that stay: an interpreter's body, and a body on a segment with no output redirect, pipes included. Row 14 of `cases.tsv`, the one existing heredoc row, is an interpreter's and keeps its block.
- **Fields.** None added.

## Existing sections updated

Roster probe: `git grep -n -e "heredoc body" -e "here-string" -- guard-kit/SPEC.md guard-kit/README.md` over the kit.

- `guard-kit/SPEC.md` §The rule roster, rule `untrusted_bundle_read` — the firing bullet and the honest limits (delta 1).
- `guard-kit/SPEC.md` §Layout and configuration — the `GUARD_KIT_SCRIPT_INTERPRETERS` bullet (delta 2).
- `native/src/guard/rules/bundle.rs` and `native/src/guard/rules/mod.rs` — the arm and the shared predicate (deltas 1 and 2).
- `guard-kit/guard-tests/cases.tsv` (delta 3).
- `.workflow/release-declarations.md` — a Behavior changes bullet led by the rule's name, since the verdict moves (delta 1).
- `docs/guard-kit/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — the rule, its arms and the knob keep their names; only the arm's reach moves.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the block's corrective is unchanged.
- [ ] **Merged with no information lost** — the interpreter and output-redirect definitions are stated once, in the rule's item.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `heredoc-data-bundle-read` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
