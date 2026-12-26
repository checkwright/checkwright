# SPEC amendment: a confined session reads another repository's git objects

Amends **guard-kit/SPEC.md** §The generic ruleset, rule `worktree_confinement`, with its rows in §Layout and configuration and §Testing, for queue entry `confined-git-object-reads`, so that a session whose root lies in another repository can read the working directory's committed objects by their plain spelling.

**Stage decisions:**

- **The waiver sits in the path read itself**, in `main_words`, so the refusal and every grant that takes the rule as a predicate read a call alike.
- **It waives one reading and grants nothing.** The slashed reading under a declared root is the only one touched. A call it lets by still needs its own permission, as any `git show HEAD` does.
- **What cannot be read as the closed form is refused as before.** A word the form cannot place, a glob or a brace that could open into an option, and a call the word read declines all leave the reading standing.
- **A call that can set a variable keeps the path reading** (lead pre-ruling, 2026-12-26: an exported variable can change what git reads or runs, `GIT_DIR` for one). An assignment ahead of a command is one way to set it, and a builtin or a loop name is another, so the form looks for each.
- **`git -C <root>` stays in the refusal** for a command on the root's own tree, which is still its one route there. The forms are named for a read of the working directory's repository, where `git -C <root>` asks the wrong one.

## What changes

### (1) The object read {design-bearing} {user-facing: lead decision, 2026-12-26, three closed forms, the path reading alone waived}

rule `worktree_confinement` gains, after the paragraph **A consumer declares a program's non-path arguments** (**Not yet applied**):

> **A git object's name is no path** in three closed forms, where the root lies in another repository than the working directory or in none. `git -C <root>` asks the root's repository there, so without them the working directory's history has no plain spelling. In these forms a word is not read in the slashed shape:
> - `git show <rev>:<path>...`, with no option. Every word after `show` is `<rev>:<path>`: it opens with no `-` and no `^`, and its first `:` outside a `{…}` has a revision ahead of it that holds no `..`. So `HEAD^{/fix: a/b}`, `:docs/a.md`, `:/text` and a plain `origin/main` are not the form, the last because a commit prints as a patch.
> - `git grep [<option>...] <pattern> <rev>... -- [<pathspec>...]`, the revision and the `--` both required. Without a revision it reads the work tree. With `-e <pattern>` every word between the options and the `--` is a revision. The pattern standing by itself and each revision open with no `-`. The options are the letters `n i w v l L c h H E F G P o q a I`, alone or clustered; `-A`, `-B`, `-C` and `-m`, each with a number, glued or apart; and `-e` with its pattern. They end at the first word that is none, so an option after it is not the form.
> - `git for-each-ref [<option>...] [<pattern>...]`. The options are `--contains`, `--no-contains`, `--merged`, `--no-merged`, `--points-at` and `--count`, spelled whole, the value apart or behind a `=`. Neither a value standing apart nor a pattern opens with `-`.
>
> `git` is the segment's first word, spelled bare, and `--no-pager` is the one global option. The form holds only where `GUARD_KIT_WORKTREE_READS` is `read-only`, under a declared root that was read and is well formed, in bash, and where no command of the call can set a variable: none opens with an assignment, none is `export`, `declare`, `typeset`, `readonly`, `unset`, `set`, `read`, `mapfile`, `readarray`, `getopts`, `let`, `printf -v`, `eval`, `source` or `.`, bare or through `builtin` or `command`, the call holds no `for` or `select` loop, and no segment defines a function. A word ahead of the `--` that holds an unquoted glob or brace refuses the form, since the shell can open it into an option.
>
> **It waives the slashed reading and nothing else.** A rooted word, a `..` form and every redirect target are read as before, and so is each other segment. Every other subcommand and option keeps the path reading: `--output` writes a file, and `--textconv`, a plain `diff` and `log -p` each run a program the repository configures. A call the forms let by is granted nothing: it falls through to the harness's own permission.
>
> **Honest limits.** A variable the shell already held is read as git reads it. In a partial clone a read of a missing object runs the configured transport, and a path naming a gitlink whose commit this repository holds prints that commit, each as `git show HEAD` can.
>
> **Neither knob is a substitute.** `GUARD_KIT_NONPATH_ARGS[git]` waives a position under every subcommand, so `git add <dir>/<path>` stages past the root. `git` in `GUARD_KIT_RO_BINS` grants the command unasked, and no declaration of its write forms is whole.

### (2) The correctives {design-bearing} {user-facing: lead decision, 2026-12-26, the refusal names the forms there}

**The revision route.** is replaced, and the corrective's own sentence about git follows it (**Not yet applied**):

> **The revision route.** A read at a revision, `<rev>:<path>`, usually holds a `/`, so under a declared root its bare form can be refused here wherever the working directory is itself confined: in a held checkout, outside the root and the scratch dirs. Rule `git_c_root` refuses the same read spelled `git -C <that checkout>`. What the correctives name from such a directory turns on whether the three object forms hold there:
> - **One repository holds the root and the working directory.** The forms do not hold and are not needed. Both correctives name `git -C <root> show <rev>:<path>`.
> - **Another repository holds the root, or none does, and the forms hold.** The bare read passes, so rule `git_c_root` names no route: dropping its `-C` is the repair. This rule's corrective names the three forms for a read of the working directory's repository, each with its options, and says that anything added to one is refused. `git -C <root>` stays named for a command on the root's own tree.
> - **The same, with the forms closed**, under `off` or PowerShell. Both correctives name `git -C <dir> show <rev>:<path>`, `<dir>` being a linked worktree of the working directory's main checkout that stands outside every held checkout. Beside it they name a session the dispatcher starts in the root, from which `git -C <main checkout>` passes. That one is left out where no repository holds the root, and where the root's own checkout holds that main checkout, since a session there is refused the form too.
>
> From any other directory, the root among them, the bare form passes and neither corrective names a route.

In the message of a declared root, the git clause and the revision sentence become, where the forms hold:

> `or 'git -C <root>' for a git command on the root's own tree. A read of the objects of the repository at the working directory passes in three forms, with nothing added: 'git show <rev>:<path>...'; 'git grep [options] <pattern> <rev>... -- [<pathspec>...]', options -n -i -w -v -l -L -c -h -H -E -F -G -P -o -q -a -I, -A -B -C -m with a number, and -e; and 'git for-each-ref [<pattern>...]' with --contains --no-contains --merged --no-merged --points-at --count. Any other relative word holding a '/' is read here as a path, a slashed ref such as origin/main included.`

The option lists are interpolated from the declaration the form reader matches against, so the message carries no second copy.

### (3) The knob rows {mechanical}

- `GUARD_KIT_WORKTREE_READS` gains (**Not yet applied**): "It also selects the three object forms of rule `worktree_confinement`: `off` closes them."
- `GUARD_KIT_NONPATH_ARGS` gains (**Not yet applied**): "Never key it on `git`, whose object reads have their own forms (rule `worktree_confinement`)."
- `GUARD_KIT_RO_BINS` gains (**Not yet applied**): "`git` does not belong in it (rule `worktree_confinement`)."

### (4) The crate {mechanical}

- `native/src/guard/rules/reach.rs`: `object_forms_open(ctx)` answers the conditions that hold for a whole call, and `object_read(words)` answers whether one segment is a form, off the word read's values and live spellings. `main_words` drops the slashed reading for a word of such a segment that is no redirect target. `revision_route`, `git_route` and the declared message ask `object_forms_open`. The same-repository test stays the one `revision_route` makes today.
- The letters and long options are one declaration, read by the matcher and by the message.
- `native/src/guard/rules/spelling.rs` is not edited: rule `git_c_root` prints what `revision_route` answers.

### (5) Cases and declaration {mechanical}

`guard-kit/gate-tests/worktree-confinement.test.sh`, from the main checkout, root in a sibling repository unless said:

- **Falls through, and prints what git prints:** `git show` of one `<rev>:<path>`, of two, of `HEAD^{commit}:docs/a.md` and of a slashed ref's; `--no-pager` ahead of it; `git grep` with a slashed revision and pathspec, with a slashed pattern, with a cluster, with a number glued and apart, with `-e`, with two revisions, and with nothing behind the `--`; `for-each-ref` with a slashed pattern and with each option, its value apart and behind a `=`. One of each beside a `| head`, and one for a root in no repository.
- **Never granted:** each of those is a fall-through and not an allow.
- **Refused, `show`:** `--output=docs/x`, before and after the object; `--textconv`; `--stat`; `--`; `-- docs/a.md`; `origin/main`; `:docs/a.md`; `^HEAD:docs/a.md`; `HEAD~1..HEAD:docs/a.md`; `'HEAD^{/x: a/b}'`; `{HEAD,--output=docs/x}:docs/a.md`, with rule `brace_glyph` off; `docs/*:a/b`.
- **Refused, `grep`:** no `--`; no revision; an option behind the pattern; `-O`; `-O<pager>`; `-f docs/x`; `--no-index`; `--textconv`; `-3`; `-A` with no number; a cluster holding an unlisted letter.
- **Refused, `for-each-ref`:** `--format=a/b`; `--sort`; `--shell`; `--cou 1 refs/heads`; `--stdin`.
- **Refused, the rest:** `git add docs/x`, `git diff origin/main`, `git log -p origin/main`, `git checkout main -- docs/a.md`, `git restore docs/a.md`; a rooted word and a `..` form inside each form; a redirect to `docs/x` behind one; `git show <form>; touch docs/x`; `git -c a.b=c show`, `git --git-dir=x/y show`, `git -C . show`, `/usr/bin/git show`, `timeout 5 git show` and `command git show`; `GIT_DIR=x git show <form>`; `A=b; git show <form>`; `export GIT_DIR=x; git show <form>`; `declare -x GIT_DIR=x; git show <form>`; `builtin export GIT_DIR=x; git show <form>`; `for HOME in x; do :; done; git show <form>`; `read HOME <<<x; git show <form>`; `. x; git show <form>`; `git () { :; }; git show <form>`.
- **Refused by its condition:** each form where one repository holds the root and the working directory; under `off`; with a malformed and with an unread root; and under PowerShell.
- **The correctives.** The existing `routes` cases for a root in a sibling repository and for one in none run under `off` and stay as they are. Under the default the `-C` refusal names no route, and this rule's names three forms, each of which is then run and passes. The cases for one repository are unmoved.

`.workflow/release-declarations.md` records: the verdict moves from block to fall-through for the three forms where the root lies in another repository; the text of that refusal changes; no knob is added, and `off` keeps the old verdict.

## Producers and consumers

- **The waiver** — producer: `object_read` over the word read. Consumers: rule `worktree_confinement`, and each rule that takes its test as a predicate: `abs_script`, `brace_glyph`, `truncate_scratch`, `append_scratch`, `ro_pipeline`, `bounded_wait`, `bounded_write` and `git_rewrite`. None grants a `git` command, `ro_pipeline` aside where a consumer lists it.
- **The refusal's text** — producer: the guard's block. Consumer: the confined session. Its other readers, drawn from `git grep -ln 'reaches the main checkout'`, are this rule, its suite and `guard-kit/gate-tests/unread-posture.test.sh`, whose cases have no declared root and do not move.
- **Red condition.** Observed through §guard-verdict: a call in one of the three forms, from a child whose root is in another repository, blocks today.
- **What narrows.** The confinement reads less in the three forms, and that is the whole change. What the lost reading could have caught there is a write or a program run, and no listed option does either.

## Existing sections updated

The roster was drawn from `git grep -ln 'revision route\|WORKTREE_READS\|NONPATH_ARGS'` and `git grep -ln 'revision_route\|main_words' native/src`, posts aside.

- `guard-kit/SPEC.md` §The generic ruleset — the object read, the revision route and the corrective under a declared root; arm (a) of rule `git_c_root` says the route is named only where the forms are closed (deltas 1 and 2).
- `guard-kit/SPEC.md` §Layout and configuration — the three knob rows (delta 3).
- `guard-kit/SPEC.md` §Testing — the declared root and revision route bullets (delta 5).
- `guard-kit/templates/guard-config.knobs` — the comments on the two selectors' lines (delta 3).
- `native/src/guard/rules/reach.rs` — the form reader, the waiver and the messages (delta 4).
- `guard-kit/gate-tests/worktree-confinement.test.sh` — the cases (delta 5).
- `.workflow/release-declarations.md` — the declaration (delta 5).
- `.workflow/surface-ceiling.txt` — a re-stamp where the SPEC outgrows its ceiling (deltas 1 and 2).
- `docs/guard-kit/SPEC.md` — regenerated from its source (all deltas).

**Refused:** `git cat-file`, `git log` and `git diff`, which no ask names and whose options run programs or need a reading of their own; the forms where one repository holds both, since `git -C <root>` reads the same objects; and a knob for the option list, since a wider one breaks the confinement.

## Retired spellings

- None — the present route's text stays for the postures that keep it.

## Definition of Done

- [ ] **Causal completeness.** The waiver is reached by the rule and by every predicate reader, and the message by the refused session.
- [ ] **Instruction surfaces: instruction only.** The merged text states the forms, the conditions and the grounds, with no account of the ask.
- [ ] **The refusals are proved first.** Every refused case of delta 5 is in the suite and red with the waiver widened to it, for one case of each group.
- [ ] **Declared.** The verdict move stands in the release declarations.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Behaviour pinned.** The kit's fixture suite and its guard suite are green.
- [ ] **Removals propagated.** None owed.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit: `ls guard-kit/SPEC-*.md` lists it no longer.
- [ ] **Entry moved.** `confined-git-object-reads` is moved to Done in a stage before the drain stage.
