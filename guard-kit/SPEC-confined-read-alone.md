# SPEC amendment: a read refused for its neighbour is told to stand alone

Amends **guard-kit/SPEC.md** §The generic ruleset, rule `worktree_confinement`, for queue entry `confined-read-alone`, so that a confined session whose read of the main checkout is lawful by itself learns that in one sentence.

**Stage decisions:**

- **The verdict stands, and its ground is written down.** `grep foo <main>/a.md; make` stays refused. The admission judges programs by name, and an earlier statement can change what a name runs: a function definition, an assignment of `PATH`, a file it writes there. So a read beside a statement the rule cannot read is not known to be a read.
- **The test asks the rule's own predicate twice.** A statement naming the main checkout is put to `worktree_admitted` alone. No second definition of an admissible read is written, so the two cannot come apart.
- **A pipe is never a split.** The segments of a pipeline are one read, and splitting there would tell a session to issue half of one.
- **The message is short because the reader needs one act.** The general message lists every lawful route, since there the session has none yet. Here it holds the route already.
- **Two sibling entries land first.** `confined-function-definition` and `banner-assigning-printf` narrow what `worktree_admitted` takes. Behind them, `ls () ( … ); grep foo <main>` and `printf -v X y; grep foo <main>` are refusals this message then serves, with no text of its own for either. Landed ahead of them, the message would only fire on fewer calls.

## What changes

### (1) The admitted read is judged with its call {design-bearing}

§The generic ruleset, in the paragraph *The admitted read*, the sentence opening "So a dual-use utility is never admitted on its name." is preceded by (**Not yet applied**):

> The three hold for the whole call and not for the statement that names the main checkout, because an earlier statement can change what a later reader's name runs: a function definition, an assignment, a file written on the search path. A read beside a statement they refuse is refused with it.

No verdict moves.

### (2) A short message where the read would be admitted alone {design-bearing} {user-facing: lead decision, 2026-12-25, accepting the ask as a refusal text alone}

§The generic ruleset, the paragraph *The corrective is the advertisement* gains behind its list (**Not yet applied**):

> **A read refused for its neighbour alone** gets a shorter message with no roster. Under `read-only` in bash, the rule splits the call at an unquoted `;`, `&&`, `||` and newline, and never at a pipe. Where every statement naming a refused main-checkout path would be the admitted read as a call of its own, and some other statement would not, the message names the offending word, the path it reaches and the neighbour's command word. It says that a neighbour can change what the reader's name runs, and to issue the read as its own call. A call run in the background, and one whose reading statement is moved by a `cd`, get the general message, as every other refusal does.

The text is one line for every source of the root:

> `'<word>' reaches the main checkout (<path>). The read naming it is admitted as a call of its own, and '<neighbour>' beside it is not: a statement can change what a later reader's name runs, so the call is refused whole. Issue the read as its own call.`

- `<neighbour>` is the first statement that is not admitted, shown by its command word, and by its first word where it has none. A piped statement is shown by the command word of its first segment that is not admitted alone, so an admitted reader ahead of the pipe is never named.
- A banner is no neighbour: `echo x; grep foo <main>/a.md` is admitted whole today and stays so.
- A malformed or unread declaration changes nothing here, since the admitted read holds under both.
- The phrase "reaches the main checkout" is kept, so a reader keying on it reads both messages.

### (3) The honest limit on the roster's arrival {mechanical}

The bullet "The roster reaches the session at its first refusal, not before." reads (**Not yet applied**): "The roster reaches the session at its first refusal that owes one, not before: a read refused for its neighbour is told its route and not the roster."

### (4) Cases and the declaration {mechanical}

- `guard-kit/gate-tests/worktree-confinement.test.sh`, beside the refusal's text:
  - The short message, compared whole once: `grep foo <main>/a.md; make`. Then by its closing sentence and the absence of the roster: the same with `&&`, `||` and a newline; `make && grep foo <main>/a.md | head -3`; two admitted reads around a `make`; `grep foo <main>/a.md || true`; `ls () ( ls ); grep foo <main>/a.md`; `printf -v X y; grep foo <main>/a.md`; `grep foo <main>/a.md; grep bar x | make`, which names `make`.
  - The general message: `touch <main>/a.md; make`; `grep foo <main>/a.md | make`; one admitted read and one `touch`, both naming the main checkout; `( grep foo <main>/a.md ); make`; the same call under `GUARD_KIT_WORKTREE_READS` `off`; a `Get-Content` under PowerShell; with rule `cd_compound` off, `cd docs; grep foo ../<main path>`.
  - Under a declared root, a malformed declaration and an unread one, `grep foo docs/a.md; make` gets the short message.
  - Unmoved: `ls x; grep foo <main>/a.md` stays allowed.
- §Testing's bullet on the refusal's text names the short message.
- `.workflow/release-declarations.md` gains, in the building commit, a note that the text of the refusal changes in this one case. No verdict moves.

## Producers and consumers

- **The split.** Producer: the crate's existing statement split, `ctx.statements`, which never splits at a pipe. Consumer: the message's choice alone.
- **The judgement of one statement.** Producer: `worktree_admitted` over that statement as a command. Consumer: the message's choice. The rule's verdict, and every grant that takes the rule as a predicate, still read the whole call.
- **The message.** Producer: the shell guard's block. Consumer: the session.
- **Reader roster.** From `grep -rn "reaches the main checkout"` over the tree: `native/src/guard/rules/reach.rs`, the worktree-confinement suite and `guard-kit/gate-tests/unread-posture.test.sh`, whose pinned case names no neighbour and keeps the general message.
- **Red condition.** Observed through §guard-verdict from a linked worktree: `grep foo <main>/a.md; make` prints the general message, some 1,600 characters under the shipped roster.
- **No corpus narrows.** The rule fires on the calls it fires on today.

## Existing sections updated

- `guard-kit/SPEC.md` §The generic ruleset — the admitted read's ground (delta 1), the corrective's paragraph (delta 2) and the honest limit (delta 3).
- `guard-kit/SPEC.md` §Testing — the refusal's-text bullet (delta 4).
- `native/src/guard/rules/reach.rs` — the choice ahead of the message's four arms, with tests (delta 2).
- `guard-kit/gate-tests/worktree-confinement.test.sh` — the cases (delta 4).
- `.workflow/release-declarations.md` — the note (delta 4).
- `.workflow/surface-ceiling.txt` — a re-stamp where the SPEC outgrows its ceiling (deltas 1 and 2).
- `docs/` — the SPEC's mirror, regenerated by the command its freshness gate prints (deltas 1, 2 and 3).

## Retired spellings

- None — the general message keeps its text, and the short one is new.

## Definition of Done

- [ ] **Causal completeness** — the short message is reached on the path a refused call takes, and its reader acts on it.
- [ ] **Instruction only** — the merged text states what the message says and when.
- [ ] **Declared** — the text's change stands in the release declarations, with no verdict claimed to move.
- [ ] **Merged with no information lost** — each replaced sentence keeps what it held.
- [ ] **Behaviour pinned** — every case of delta 4 stands in the suite, and the kit's fixture suite and guard suite are green.
- [ ] **Removals propagated** — none owed.
- [ ] **Gaps filed** — a finding outside this contract goes to the gap inbox.
- [ ] **Amendment deleted** — `ls guard-kit/SPEC-*.md` no longer lists this file.
- [ ] **Entry moved** — `confined-read-alone` moved to Done in a stage before the drain stage.
