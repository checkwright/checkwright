# SPEC amendment: identity-author-committer

Pairs `identity-author-committer`. `check-identity` compares `git config user.email` against the manifest, so a commit carrying `--author`, or `GIT_AUTHOR_*` or `GIT_COMMITTER_*` in its environment, lands a wrong ident on a green run. This amendment adds two manifest kinds, `author` and `committer`, each compared against the ident git would write. It also adds a `--range` mode judging those two kinds against each commit's stored ident, on check-commit-msg's range contract. The manifest stays per repository: each clone's own `identity.conf` is the expectation, and no global identity exists to consult.

**Direction (the entry's deliverable, scope, lead decision, not a ruling):** compare `git var GIT_AUTHOR_IDENT` and `git var GIT_COMMITTER_IDENT` against the identity manifest's expected email, add a `--range` mode as `check-commit-subject` has, and judge each repository against its own identity config, never one global identity.

**What the tree does today**, each bullet with the probe that settles it:

- The gate reads `git config user.email` and no ident. Probe: `git grep -n "user.email\|git var" -- native/src/gates/identity.rs`.
- Both the `pre-commit` and the `commit-msg` hook see `--author` and `GIT_AUTHOR_*`/`GIT_COMMITTER_*` through the environment, and `git var GIT_AUTHOR_IDENT` and `git var GIT_COMMITTER_IDENT` answer the effective idents in both hooks. The probe was a scratch repository on git 2.56.1, with `git commit --author=...` and an environment override under both hooks, each hook printing the two `git var` reads. Behavior on git below that version is inferred from git's documentation of `git var`.
- The range contract, its record shape and the rewrite remedy are check-commit-msg's, in one module the other range members call. Probe: `git grep -n "pub(super) fn read_range\|pub(super) fn print_rewrite_remedy\|pub(super) fn range_value" -- native/src/gates/commit_msg.rs`.
- The range reader reads the abbreviated name, the parents and the message, and no ident. Probe: `git grep -n "rev-list\", \"--reverse\"" -- native/src/gates/commit_msg.rs`.
- This repo's CI runs the three range members over a push's or a pull request's range. Probe: `git grep -n "for gate in check-commit-msg" -- .github/workflows/gates.yml`.

## What changes

### (1) The `author` and `committer` kinds {design-bearing} {user-facing: the entry's deliverable, two new manifest kinds; a manifest without them reads as today}

**Not yet applied.** gate-sdk/SPEC.md §check-identity's kind list is re-phrased from three kinds to five, the two new bullets after `email`:

> - `author <expected>` matches the email of the ident `git var GIT_AUTHOR_IDENT` answers, the author git would write into a commit made now. It reads what `--author`, `GIT_AUTHOR_EMAIL` and `-c user.email=` set, each of which `user.email` misses.
> - `committer <expected>` matches the email of the ident `git var GIT_COMMITTER_IDENT` answers, the committer that commit would carry.

A new paragraph follows the list:

> **Why kinds of their own, and `email` kept.** `email` asserts the clone's configuration, which outlives any one commit. `author` and `committer` assert the commit being made, which the hooks see through their environment. A consumer wanting the configuration and every commit held to one address writes all three lines. A manifest with no `author` or `committer` line reads no ident, so every manifest written before this reads as it did. The expectation is the repository's own manifest, so a machine committing under two identities in two repositories binds each in its own `identity.conf`, and no machine-wide identity is consulted.
>
> **An ident `git var` cannot answer is exit 3.** git refuses when it cannot form an ident, and a commit made then would fail too, so the check could not run and never passes.

§check-identity's redirect paragraph gains a third clone actual, and its sentence naming `GATE_SDK_GH_HOSTS_FILE` the third member names it the fourth. `GATE_SDK_GIT_IDENTS_FILE` (default empty) names a file of `author <email>` and `committer <email>` lines standing in for the two `git var` reads, an empty value falling through to the live read. The CI step-aside paragraph is re-phrased so the configured read is the general case: a run proceeds under CI where every clone actual the manifest's lines read is redirected by its knob. The step-aside's grounds are unchanged.

`native/src/gates/identity.rs` gains the two kinds, the `git var` read and its email extraction, and the redirect. `native/src/knobs/gate_sdk.rs` gains the scalar row `GATE_SDK_GIT_IDENTS_FILE`, and the knob lists that name the two existing redirect knobs gain it: `native/src/gates/mod.rs`' roster for the gate and `native/src/emit/install_hooks.rs`' `KNOBS`, which declares the callee's reads for `--install-hooks`. gate-sdk/SPEC.md §Layout and configuration's bullet for the two redirect knobs is re-phrased to name three.

### (2) The `--range` mode {design-bearing} {user-facing: the entry's deliverable, a `--range <range>` mode on check-identity}

**Not yet applied.** §check-identity gains a paragraph:

> **`--range <range>` judges each commit's stored ident.** Every commit `git rev-list --reverse` lists for the range has its author email (`%ae`) judged against the manifest's `author` line and its committer email (`%ce`) against its `committer` line. The mode takes §check-commit-msg's range contract whole: the value handed to git, a value opening `-` refused at 2, an unresolvable range refused at 2, and an empty range a clean skip. A record is `<short-sha>: author` or `<short-sha>: committer`, naming the commit and the kind, and never either email, since a range is judged where a CI log publishes it. Its help prints the shared rewrite remedy.
>
> - **Only the commit kinds are judged.** `email`, `remote-host` and `gh-account` describe the clone running the check, not a commit, so the mode skips them. A manifest with no `author` or `committer` line is a clean skip naming the absence.
> - **The CI step-aside does not apply.** The mode reads commit objects and no clone actual, so it runs as a configured read does.
> - **Honest limit: the manifest is today's.** Each commit is judged against the manifest as it resolves now, not as it stood at that commit, so a repository that changed its expected address judges older commits against the new one. The remedy is a range starting after the change.

§check-commit-msg's coverage bullet is re-phrased from three members to four, adding check-identity's range mode, which judges a commit's ident alone.

`native/src/gates/commit_msg.rs`' range reader gains the author and committer emails in its one `rev-list` format, and its `Commit` gains the two fields, which the records reader and the unit tests that build one leave empty. `native/src/gates/identity.rs` takes `--range` through `range_value` and `read_range`, and prints the rewrite remedy from the same exported function, which gains an ident variant. That variant names the ident rewrite in place of the reword, `git rebase <base> --exec 'git commit --amend --no-edit --reset-author'`, beside the same already-pushed clause. The message members keep the reword variant unchanged.

### (3) This repo's binding {mechanical}

**Not yet applied.** `scripts/identity.conf` gains an `author` line and a `committer` line, each naming the address its `email` line names. The hooks then refuse a commit carrying another ident. §check-commit-msg's binding paragraph, which says this repo's `gates` job runs every gate the mode covers, is re-phrased to except check-identity. A pull request's commits carry a contributor's author, and the forge writes the committer of a merge it makes, so a CI range under this repo's manifest would red every inbound contribution. The ident is held at commit time here, by the hooks every clone places.

### (4) The fixtures {mechanical}

**Not yet applied.** `gate-sdk/gate-tests/check-identity/good/` and `bad/` gain an idents file and the two manifest lines. The good file matches both, and the bad file mismatches the committer alone, so one record proves the kinds are judged apart. `check-identity.test.sh` gains:

- a live-read case, where `GIT_AUTHOR_EMAIL` exported over a matching config reds `author`;
- an exit-3 case, where `git var` cannot form an ident;
- the range cases in a scratch repository: a matching range clean, a range holding one foreign-committer commit red with that commit's record and no email in the output, a range value opening `-` at 2, an empty range clean, and a manifest with no commit kind clean-skipped.

## Producers and consumers

- **The `author` and `committer` lines** (new manifest kinds). Producer: the consumer's `identity.conf`. Consumers: the gate's manifest parse, whose unknown-key and field-count refusals now admit them, the hook-mode comparison and the range mode.
- **`GATE_SDK_GIT_IDENTS_FILE`** (new scalar knob, default empty). Producer: the knob file or the environment. Consumers: the gate's ident read and the CI step-aside's configured-read test.
- **The range ident fields** (new fields on the shared `Commit`). Producer: `read_range`'s format. Consumers: check-identity's range mode. check-commit-msg, check-commit-subject and check-tree-terms read the struct and ignore the two fields.
- **The range finding** (new event). Producer: the range mode. Its fields are the abbreviated commit name, which the pushing session reads to find the commit to rewrite, and the kind, which it reads to know which ident to reset. Consumers: the caller's exit status and log.
- **Point 2 (roster-holding readers).** These hold the range-member roster: §check-commit-msg's coverage bullet and its binding paragraph, and the CI loop in `.github/workflows/gates.yml`. Probe: `git grep -n "three members\|every gate the mode covers\|for gate in check-commit-msg" -- gate-sdk/SPEC.md .github/workflows/gates.yml`. The bullet and the paragraph are re-phrased by deltas 2 and 3, and the CI loop is unchanged by delta 3's grounds.
- **Point 5 (narrowing).** The kinds narrow nothing a manifest without them states. This repo's manifest narrows what its hooks pass: a commit under an ident other than the bound address now reds, the purpose of delta 3.

## Existing sections updated

The roster is `git grep -ln "check-identity\|GATE_SDK_GIT_EMAIL_FILE" -- ':!docs/posts' ':!CHANGELOG.md' ':!TASK-QUEUE.md' ':!.workflow'`, joined with the point-2 probe above.

- `gate-sdk/SPEC.md`: §check-identity's kind list, redirect paragraph and step-aside paragraph, and the new kinds and range paragraphs (deltas 1 and 2); §check-commit-msg's coverage bullet (delta 2) and binding paragraph (delta 3); §Layout and configuration's redirect-knob bullet (delta 1).
- `native/src/gates/identity.rs`: the kinds, the ident read, the redirect and the range mode (deltas 1 and 2).
- `native/src/gates/commit_msg.rs`: the range format, the two `Commit` fields and the rewrite remedy's ident line (delta 2).
- `native/src/knobs/gate_sdk.rs`, `native/src/gates/mod.rs` and `native/src/emit/install_hooks.rs`: the `GATE_SDK_GIT_IDENTS_FILE` row and the two knob lists naming it (delta 1).
- `scripts/identity.conf`: the two lines (delta 3).
- `gate-sdk/gate-tests/check-identity/good/`, `bad/` and `gate-sdk/gate-tests/check-identity.test.sh` (delta 4).
- `docs/gate-sdk/SPEC.md`: the generated mirror, regenerated by `--emit docs-mirror --write` (all deltas).
- `docs/llms-full.txt`: the generated projection, regenerated with `--emit llms --write` (deltas 1 and 2).
- `.workflow/surface-ceiling.txt`: the surface ratchet's row for `gate-sdk/SPEC.md`, moved in the commit that grows it (deltas 1 and 2).
- `.workflow/release-declarations.md`: *Knob changes* gains `GATE_SDK_GIT_IDENTS_FILE`, and *Behavior changes* gains the two kinds and the range mode (deltas 1 and 2).

## Retired spellings

- None — the kinds, the knob and the mode are additions, and the re-phrased roster counts retire no name.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the two kinds, the knob, the range fields and the finding.
- [ ] **Instruction surfaces: instruction only**: no template, agent definition or shim is touched.
- [ ] **Merged with no information lost**: the kinds, the range mode and this repo's binding are each stated once in gate-sdk/SPEC.md.
- [ ] **Behaviour preserved**: check-commit-msg's, check-commit-subject's and check-tree-terms' fixture pairs and range tests pass unedited after the shared reader gains its fields.
- [ ] **Amendment deleted**: this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated**: none are declared, and `check-amendment-retired-spelling` stays clean.
- [ ] **Entry moved**: `identity-author-committer` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the gate-sdk fixture suite, `check-identity.test.sh` and the battery.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
