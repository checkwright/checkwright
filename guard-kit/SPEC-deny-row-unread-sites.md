# SPEC amendment: deny-row-unread-sites

Pairs `deny-row-unread-sites`. guard-kit/SPEC.md §The unread posture's `deny` rows `grant_path_slot`, `worktree_confinement`, `background_no_record` and `shell_wrapper` decline on what they cannot read and mark no unread site, so under `refuse` they stay fail-open with no refused or advised line. Marking them naively refuses calls whose simple form is the call itself or is refused again, the revert trigger's second clause. This amendment designs each row's site against one test, and closes each fail-open site by the cheaper of two routes: where the construct is one the rule can read, the rule reads it and decides; where it cannot, the site is marked only if a named form exists that the rule then decides, and otherwise it stays a stated decline.

**Direction (the entry's deliverable, scope, not a ruling):** design, per row, a marked site's trigger and its decided simple form so marking under `refuse` never refuses a call whose simple form is itself or is refused again; then the marks, listed under §The unread posture's marked sites, each with an `unread-posture.test.sh` row.

**The route (spec, lead decision, not a ruling):** the three reads and the one mark land together. The reads close fail-open sites on `deny` rows, so their verdict moves from pass to block under every posture, `off` included, and the release that ships them carries that move as a migration note ahead of its tag.

**What the tree does today**, each bullet with the probe that settles it. The filer's sites were inferred; each is probed here.

- `shell_wrapper` passes over a `command` lead followed by an option, unmarked, so `command -p bash -c x` is never read. Probe: `git grep -n -A 3 'take_while(|w| w.value == "command")' -- native/src/guard/rules/reach.rs`.
- `background_no_record` declines when its loop walk cannot balance the call, after the record check passes a call writing a `.run` record into scratch. Probe: `git grep -n "loop_tokens(&s) else\|ends_with(\".run\")" -- native/src/guard/rules/liveness.rs`.
- `wait_no_producer` marks the same unbalanced loop, the precedent, but its row is `advise`, so the walk goes on to `background_no_record`. Probe: `git grep -n "a do/done the loop walk cannot balance" -- native/src/guard/rules/liveness.rs`.
- `worktree_confinement` skips a word that is neither rooted nor `..`-bearing, so a `~` or `~/…` word reaching the main checkout is never resolved. Probe: `git grep -n -A 5 "walk::path_root(&w).is_none()" -- native/src/guard/rules/reach.rs`.
- `grant_path_slot` blocks on a hit alone; every undecided exit in its test precedes the committed pattern's match, so no exit has established the trigger. Probe: `git grep -n "Reach::Undecided" -- native/src/guard/rules/grants.rs`.
- One of those exits is a heredoc: the word read refuses a segment where one opens. Probe: `git grep -n "a heredoc opens" -- native/src/guard/rules/mod.rs`.

## What changes

### (1) The site test {design-bearing}

**Not yet applied.** guard-kit/SPEC.md §The unread posture's marked-sites paragraph gains, ahead of the list:

> A site is marked only where the form its refusal names is one the rule then decides on its merits, never the call again, and never a form the same rule refuses again on its read. Where a construct is one the rule can read, the rule reads it and decides, which costs no refusal; where neither holds, the decline stays and is named below as unmarked.

### (2) `shell_wrapper` reads `command`'s options {design-bearing} {user-facing: `command -p bash -c <payload>` is refused as `bash -c` is}

**Not yet applied.** guard-kit/SPEC.md §The generic ruleset's `shell_wrapper` paragraph gains: a `command` lead's options are read, not passed over. An option cluster of `p` alone, or `--`, still runs the command, so the word after it is read as the head; a cluster carrying `v` or `V` only looks the name up and runs nothing, so the rule declines; any other option makes `command` fail without running, so the rule declines. `native/src/guard/rules/reach.rs`' `shell_wrapper` reads the cluster where it now continues. No site is marked: the construct is read, and `command -p bash -c x` takes the rule's ordinary block.

### (3) `background_no_record` marks an unbalanced loop {design-bearing} {user-facing: under `refuse`, a backgrounded call whose loop the walk cannot balance is refused and names the record spelling}

**Not yet applied.** The marked-sites list gains:

> - rule `background_no_record` marks a backgrounded call carrying `until` or `while` whose `do`/`done` its loop walk cannot balance, a `case` arm's `done)` or a syntax error among them. Its refusal names, as the form it decides, the same call with the record written at the launch, the rule's own corrective, which the rule passes on its record check before its loop walk reads anything.

`native/src/guard/rules/liveness.rs`' `background_no_record` returns unread where `loop_tokens` is none and a loop keyword is present, on `wait_no_producer`'s test, and the refusal renders the rule's record spelling. That the corrective spelling passes the rule's expansion check ahead of the record check, its `$!` being the one expansion it carries, is inferred from the block's own claim that the spelling is granted outright, and the test row settles it.

### (4) `worktree_confinement` resolves `~` {design-bearing} {user-facing: from a linked worktree, a `~/…` word reaching the main checkout is refused as its absolute spelling is}

**Not yet applied.** guard-kit/SPEC.md §The generic ruleset's `worktree_confinement` paragraph gains: a word `~` or opening `~/` is resolved against the hook's `HOME` before the main-checkout test, as the shell resolves it, and is decided on its merits. A `~user` word stays unread, since the hook reads no account database, and no trigger is established on it; with `HOME` unset a `~` word stays unread too. `native/src/guard/rules/reach.rs`' `worktree_refuses` resolves the word ahead of its rooted-or-`..` test. No site is marked: the construct is read.

### (5) `grant_path_slot` reads past a heredoc, and its other exits stay declines {design-bearing} {user-facing: a heredoc-fed call matching a committed grant's slot is now read and decided}

**Not yet applied.** guard-kit/SPEC.md §The generic ruleset's `grant_path_slot` paragraph gains: a heredoc's operator and delimiter word are dropped as a redirect is, its body being no word of the segment, and the remaining words are matched and decided. `native/src/guard/rules/grants.rs`' `slot_segment` reads the segment so; the word read's heredoc refusal stays for its other callers. That the view the rule reads holds the body out of the segment is inferred, and the test row settles it.

The other undecided exits precede any pattern match, so none establishes the trigger, and none has a form the rule would decide: an expansion, a process substitution or a backtick stays in every spelling of the call and is rule `expansion`'s; a quoted statement separator, or a views mismatch, has no unquoted spelling with the same words; and a call that does not dequote does not parse. The marked-sites paragraph names them as declines, beside `expansion`'s: *Rule `grant_path_slot`'s exits ahead of its match, and rule `worktree_confinement`'s `~user` word, are declines, since no form of the call removes the construct.*

### (6) The test rows {mechanical}

**Not yet applied.** `guard-kit/gate-tests/unread-posture.test.sh` gains, under `refuse`: a backgrounded call with an unbalanced loop refused with one `refused` line naming `background_no_record`, and its named record form passing; `command -p bash -c x` blocked by `shell_wrapper` with no unread line, and `command -v bash` passing; from a linked worktree, a `~/…` word into the main checkout blocked and one into the scratch dir passing; and a heredoc-fed call under a committed slot grant decided, hit and clean. Each row asserts the unread log's line count, so a decided construct is shown to log nothing. guard-kit/SPEC.md's test paragraph for the posture names the new rows.

## Producers and consumers

- **The unread outcome of `background_no_record`.** Producer: the rule. Consumers: the engine under `GUARD_KIT_UNREAD_POSTURE`, the unread log `GUARD_KIT_UNREAD_LOG`, and the close-stage triage that counts it per rule.
- **The resolved `~` word.** Producer: the hook's `HOME`. Consumer: `worktree_refuses`, and through it every caller of `refused`.
- **The heredoc-dropped words.** Producer: `slot_segment`. Consumer: `slot_reach`, and through it rules `abs_script`, `brace_glyph` and `bounded_wait`, which read the same test as a predicate.
- **Point 2, roster-holding readers.** The marked-sites list and the test paragraph in §The unread posture, and the row table, unchanged since each row's posture stands. Probe: `git grep -n "marks a" -- guard-kit/SPEC.md`.
- **Point 5, narrowing.** Each change moves a verdict from pass to block on a construct the rule did not read: under `refuse` for the mark, and under every posture for the three reads, since a read construct is decided whatever the posture. The predicate readers of `slot_reach` see a heredoc-fed segment as decided where it was undecided; the build reads each of them for a verdict it moves. `scripts/guard-config.knobs`' revert trigger reads the `refused` lines the new mark appends.

## Existing sections updated

Roster probe: `git grep -ln "unread posture\|unread-posture" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `guard-kit/SPEC.md` §The unread posture — the site test, the marked-sites list, the named declines and the test paragraph (deltas 1, 3, 5 and 6).
- `guard-kit/SPEC.md` §The generic ruleset — the `shell_wrapper`, `worktree_confinement` and `grant_path_slot` paragraphs (deltas 2, 4 and 5).
- `native/src/guard/rules/reach.rs`, `native/src/guard/rules/liveness.rs` and `native/src/guard/rules/grants.rs` — the reads and the mark (deltas 2 to 5).
- `guard-kit/gate-tests/unread-posture.test.sh` — the rows (delta 6).
- `.workflow/release-declarations.md`, Behavior changes, as a migration note: under every posture, `off` included, `command -p bash -c <payload>`, a linked worktree's `~/…` word into the main checkout, and a heredoc-fed call past a committed grant's slot now block where they passed; under `refuse`, a backgrounded call whose loop the walk cannot balance now blocks, naming the record spelling (deltas 2 to 5).
- `docs/guard-kit/SPEC.md` — the generated mirror (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 1 to 5).

## Retired spellings

- None — each read and the mark are added to rules whose tests stand.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — each refusal names its form and nothing else.
- [ ] **Merged with no information lost** — the site test, each row's route and the named declines are stated once, in §The unread posture and the rule paragraphs.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `deny-row-unread-sites` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
