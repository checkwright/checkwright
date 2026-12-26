# SPEC amendment: a remote copy's operand on another host is no path of this one

Amends **guard-kit/SPEC.md** §The generic ruleset, rule `worktree_confinement`, for queue entry `remote-copy-operand`, so that a confined session can copy from another host by the plain spelling of `rsync` or `scp`, and cannot write into the main checkout by the short spelling of the same copy.

**Stage decisions:**

- **Two programs, by name.** The reading covers `rsync` and `scp`, whose operand grammar the option table in `native/src/guard/untrusted.rs` already holds. `sftp` takes one remote operand and no local one, and `ssh` has its own paragraph. A program outside the two reads as today.
- **Remote is decided by the word alone.** The rule asks no name service and no configuration, so a colon ahead of the first slash settles it, as both programs settle it for a word opening with neither a colon nor a bracket. A local path that merely looks remote is spelled `./a:b` for the programs themselves, and that spelling is read as local here. A leading colon is a filename to `scp` and a host left unsaid to `rsync`, and is read as local, the stricter of the two.
- **A local operand beside a remote one is read whatever its shape.** Without that, `rsync host:/x .` would become a write nothing reads, since a bare name is unread and the remote word was the one that blocked.
- **An unknown option fails toward the refusal.** The word behind it may be its value or an operand. It is read as a local operand, whatever its shape, and still counts as remote for the question whether the call is a remote copy.
- **The untrusted-bundle rule is not touched.** An `rsync` from a remote source holding a listed prefix passes it under the shipped `GUARD_KIT_UNTRUSTED_HANDLERS`, since `rsync` is a handler. `scp` is none, so that source spelled for `scp` stays refused there until the project lists it. A handler roster is the project's judgement of a program, not this rule's.
- **No knob.** `GUARD_KIT_NONPATH_ARGS` keeps its meaning, a consumer's claim that a position holds no path.

## What changes

### (1) A remote operand is not a path word {design-bearing} {user-facing: lead decision, 2026-12-25, accepting the ask in this reading}

§The generic ruleset, rule `worktree_confinement`, gains a paragraph behind the `ssh` one (**Not yet applied**):

> **A remote copy's operand on another host is not.** Where `rsync` or `scp` leads its segment, behind the same wrappers and leading assignments as an `ssh`, an operand with a colon ahead of its first `/` is remote and no path word, as a source and as a destination: `host:/x`, `user@host:x`, `host::module` and `rsync://host/x`. A word opening with a colon or with `./` is local, and on a Windows host so is a word led by one letter and a colon. Operands are found by the option table's rows for the two programs (rule `untrusted_bundle_read`), before and after their options, and every word behind `--` is one. An option's value is none, and reads as any word does. The word behind an option the table does not list is read as a local operand, and one shaped as remote still makes the call a remote copy.
>
> In a call with a remote operand every local operand is a path word whatever its shape, a bare name and `.` included, since the copy reads or writes it.

The bullets' lead under *Resolution* reads (**Not yet applied**): "**A relative word is read only in two shapes**, a remote copy's local operand aside." Its sentence "A bare name is not read." stands for every other word.

The walk is `option_of` over `Row` in `native/src/guard/rules/bundle.rs` and `native/src/guard/untrusted.rs`, called where `path_candidates` drops the words of an `ssh`. No second option table is written.

**What moves from block to fall-through.** One shape does: under a declared root, a relative-looking word holding a `/` that is a remote operand of `rsync` or `scp`. `rsync -a host:/abs/b <root>/`, `scp host:/abs/b <root>/`, `timeout 5 rsync host:/x <root>/` and `rsync a:/b c:/d` are blocked today, and fall through where every local operand resolves outside the main checkout.

**What moves from fall-through to block.** One shape does, and it is ordinary: a bare local operand beside a remote one, resolving into the main checkout. `scp host:f .` and `rsync rsync://h/m/x .` write there, and `scp README.md host:` reads from there. The remedy is the root's own path, or a scratch dir of the main checkout. From a linked worktree the shape moves only after a `cd` or an `env -C` into the main checkout, since a bare name otherwise resolves in the worktree.

Nothing else moves. A slashed local operand reads as today, `scp docs/a.md host:/x` and an `-i docs/k` blocked. A copy with no remote operand reads as today, a bare name unread.

### (2) What the refusal and the declared arguments say {mechanical} {user-facing: lead decision, 2026-12-25, as delta 1}

In the paragraph on a program's non-path arguments, the sentence "A declared word is not read in the slashed shape." reads (**Not yet applied**): "A declared word is not read in the slashed shape, nor as a remote copy's bare local operand." A `..` form or a rooted word there is read as before.

The refusal keeps its text. The offending word it names is the local operand as spelled, `.` among them, and the path it reaches.

### (3) The honest limits {mechanical}

The bare-name limit opens (**Not yet applied**): "Under a declared root a bare relative name, such as `touch f`, is not read outside a remote copy, because …". One bullet joins (**Not yet applied**):

> - A remote operand is remote by its spelling. One naming this host, `localhost:/x` or an alias of it, reaches the main checkout unread. On a Windows host a one-letter host reads as a drive. A bare name given as an option's value, as in `--log-file=f`, is not read. A filename opening with `[` and holding a colon and no `]:` reads here as remote, where both programs read it as local. A further `rsync` source that repeats its host by a leading colon, `h:a :b`, reads as local and may be refused; spelling the host passes it.

### (4) Cases and the declaration {mechanical}

- `guard-kit/gate-tests/worktree-confinement.test.sh`, in the declared-root block:
  - Passing: a slashed remote source into the root for `rsync` and for `scp`; the same behind `timeout 5` and behind a leading assignment; a remote destination with a root source; `host::module`; `env -C <root> rsync -a host:/x ./`; an option after the operands; `rsync a:/b c:/d`.
  - Blocking: `scp host:f .`; `scp README.md host:`; `rsync rsync://h/m/x .`; `rsync host:/x docs/`; a local `./a:b` into the main checkout; a word opening with a colon holding a `/`; the word behind an unknown option; `scp -i docs/k host:x <root>/f`.
  - Unmoved: `rsync a b` and `sftp host:/x`.
  - A linked worktree with no declaration: `scp host:x .` passes, and blocks behind a `cd <main> &&` with rule `cd_compound` off.
  - A prefix in `GUARD_KIT_UNTRUSTED_PREFIXES` and a remote source holding it, copied into the root: `rsync` falls through this rule and `untrusted_bundle_read` alike, and so does `scp` once `GUARD_KIT_UNTRUSTED_HANDLERS` lists it. Unlisted, `scp` is refused by `untrusted_bundle_read`.
  - Fixtures spell the root relative, or use the suite's file without the repo-root prefix, since an absolute root meets rule `abs_prefix` first.
- In-crate tests hold the operand walk: each remote and local shape, `--`, a lone `-`, a glued and a separate option value, an unknown option, and the one-letter host on each platform.
- `.workflow/release-declarations.md` gains, in the building commit, two bullets: the block-to-fall-through move, and the fall-through-to-block one with its remedy. The second is a tightening a session meets in ordinary work, so it is not folded into the first.

## Producers and consumers

- **The operand walk.** Producer: the crate, over the option table's `rsync` and `scp` rows. Consumer: `path_candidates`, and through it the rule's block and every grant that takes the rule as a predicate.
- **The red.** Producer: a Bash or PowerShell call the shell guard judges. Consumer: the session, which reads the word and the open route.
- **Reader roster.** From `grep -rn` over the tree for `worktree_confinement`, `local_words` and `option_of`: this SPEC, its mirror, `native/src/guard/rules/reach.rs`, `native/src/guard/rules/bundle.rs` and the suite. The option table's other reader, `untrusted_bundle_read`, is unchanged.
- **Red condition.** Observed through §guard-verdict: under a declared root `rsync -a host:/abs/b <root>/` and `scp host:/abs/b <root>/` block, and `scp host:f .` and `scp README.md host:` fall through.
- **The corpus narrows by one class**, a remote operand's own word. It loses no local path, since every local operand of the same call joins it.

## Existing sections updated

- `guard-kit/SPEC.md` §The generic ruleset — the new paragraph and the *Resolution* lead (delta 1), the declared-arguments sentence (delta 2) and the honest limits (delta 3).
- `guard-kit/SPEC.md` §Untrusted downloads and the option table's bullets — the table's second reader, named beside its first (delta 1).
- `guard-kit/SPEC.md` the `cd_compound` limit on a bare name — "a bare name not at all" gains the remote copy's exception (delta 1).
- `guard-kit/SPEC.md` §Testing — the suite's declared-root bullet (delta 4).
- `native/src/guard/rules/reach.rs` and `native/src/guard/rules/bundle.rs` — the walk's call and its visibility, with tests (deltas 1, 2 and 4).
- `guard-kit/gate-tests/worktree-confinement.test.sh` — the cases (delta 4).
- `.workflow/release-declarations.md` — the two bullets (delta 4).
- `.workflow/surface-ceiling.txt` — a re-stamp where the SPEC outgrows its ceiling (delta 1).
- `docs/` — the SPEC's mirror, regenerated by the command its freshness gate prints (deltas 1, 2 and 3).

## Retired spellings

- None — the amendment adds a reading and renames nothing.

## Definition of Done

- [ ] **Causal completeness** — the walk has its producer and its consumer on the path every judged call takes.
- [ ] **Instruction only** — the merged text states what the rule reads, not how the reading was chosen.
- [ ] **Declared** — both moves stand in the release declarations, each with its direction.
- [ ] **Merged with no information lost** — each replaced sentence keeps what it held.
- [ ] **Behaviour pinned** — every case of delta 4 stands in the suite or a crate test, and the kit's fixture suite and guard suite are green.
- [ ] **Removals propagated** — none owed.
- [ ] **Gaps filed** — a finding outside this contract goes to the gap inbox.
- [ ] **Amendment deleted** — `ls guard-kit/SPEC-*.md` no longer lists this file.
- [ ] **Entry moved** — `remote-copy-operand` moved to Done in a stage before the drain stage.
