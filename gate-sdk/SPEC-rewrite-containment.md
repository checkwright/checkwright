# SPEC amendment: rewrite-containment

The gate binary's one rewrite refuses to write through a link that leads out of the repository its path sits in, or to no file. Today it follows both. A scratch run of `--emit md-unwrap --write` rewrote a file outside the repository through a file link, and another through a linked directory.

**The seam.** All mechanism. No knob is added: a project that keeps a file elsewhere already names that path in the knob for it, and a path so named is not refused.

## What changes

### (1) The rewrite takes the marker writers' resolution

`rewrite::write_over` resolves its path through `marker::target` (§lib/inject.sh) before it writes, and `rewrite::writable` asks the same. So `rewrite::writable_all` asks it of every path of an act over several files, and the validate run asks it of its manifest before the suite runs. The refusal comes before the first write, and an act over several files leaves them all as they were. No second rule is written: the marker writers have held this one since they were made. {design-bearing} {user-facing: the lead's steer on `rewrite-containment`, 2027-01-01, in the set record of the queue's iteration header}

It refuses a link at the path that resolves outside the repository, to no file or to no regular file, and a linked directory on the way that leads outside. It passes a link that stays inside. It passes every path spelled without a link, one in another repository or in none included, because whoever set the knob or typed the operand named that place.

**Not yet applied.** In §The bin/-tool contract, the sentences from "The mode is kept" to "leaves them all as they were" become:

> The mode is kept, a symlink stays one, and a file its mode denies is refused. So is a path whose link leads to no file or out of the repository the path sits in, by the resolution the marker writers use (§lib/inject.sh). A path spelled outside the repository without a link is written, since a knob or an operand named it. An act over several files asks each before its first write, so one refused file leaves them all as they were.

**Not yet applied.** The honest limit after it gains one sentence, placed first:

> **Honest limit:** an append, and an output a run makes anew, still follow a link.

### (2) The resolution answers for a designated project and for `..`

Three cases the marker writers seldom met are common to the rewrite's callers, so `marker::target` rules them for both. {design-bearing} {user-facing: the lead's steer on `rewrite-containment`, 2027-01-01, in the set record of the queue's iteration header}

- **A designated configuration root that is itself a link.** Its state files belong to another repository by designation (§Layout and configuration), and today's climb would judge them by the repository holding the link. A path under the designated root is read from where that root resolves. This is the one exemption. A link inside the state repository that leads out of it is still refused.
- **A path spelled with `..`.** The repository is sought above the path with its `..` folded, so `../notes/a.md` beside the working repository is not judged by it. The directory is still resolved as it is spelled, so `linked/../a.md` is refused where it lands outside.
- **A link where no repository holds the path.** It is refused, as the marker writers refuse it today, since nothing says where it may lead. Their message calls the target outside a repository. It says instead that no repository holds the path.

The function takes a path rather than text, so a path that is not UTF-8 is resolved by its own bytes.

**Not yet applied.** In §lib/inject.sh, the two sentences from "The repository is the nearest directory" to "is held inside it" become:

> The repository is the nearest directory above the target holding a `.git` entry, the target's `..` components folded first and a link skipped (installer/SPEC.md §The install boundary). Where there is none, a link at the target is refused and a plain path is not judged. The target's directory resolves too, from its nearest existing component and as it is spelled, so a linked directory on the way is held inside the repository. A target under a designated configuration root (§Layout and configuration) is read from where that root resolves, so a root that is a link is judged by its own repository.

**Not yet applied.** The paragraph on `marker::target` opens:

> `marker::target` is that resolution, and every rewriting arm asks it too (§The bin/-tool contract). It is public for a caller that must refuse before a write of its own.

### (3) A resumed foreign run asks before it spawns

The foreign run rewrites its `session.txt` after a resumed turn. A scratch directory linked out of the tree would meet the refusal there, with the turn already paid for. So the run asks the resolution for that file when it reads it, and fails then. {mechanical}

### (4) The tests

Beside `a_write_over_keeps_the_mode_and_a_link`, whose sandbox takes a `.git` entry, crate tests hold:

- refused, with the outside file's bytes unchanged: a file link out, and a linked directory out;
- refused, with nothing made: a dangling link;
- refused before the first write: an act over two files whose second is such a link;
- written: a `..` path outside any repository, an absolute path in another repository, and a state file under a designated root that is a link;
- refused: a link leading out of that state repository.

Each link case runs on unix, where the crate's other link tests run. {mechanical}

### (5) The release declaration

Two bullets under `## Behavior changes` in .workflow/release-declarations.md. The `tightened` one names §The bin/-tool contract. Its probe lists the links git tracks, `git ls-files -s` at mode 120000, and says that an untracked link, such as a measurement directory kept on another disk, is the reader's to look for. Its remedy is to name the real path in the knob, or to put the real file in the link's place. The `loosened` one names §lib/inject.sh: a marker writer or installer verb no longer refuses a path spelled with `..` that leads elsewhere without a link, nor a file under a designated root that is a link (delta 2). {mechanical} {user-facing: the lead's steer on `rewrite-containment`, 2027-01-01, in the set record of the queue's iteration header}

## Producers and consumers

- **The refusal.** Producer: any caller below whose path meets a link of delta 1. No configuration turns it on. Consumer: the arm's own error path, which already reports a write that failed and names the path.
- **The callers**, from `git grep -nE "write_over|write_all|writable_all|marker::target" -- native/src`:
  - tracked and state files: the queue verbs, `--emit queue-migrate`, `--enter-stage`, the always-loaded baseline and ceiling, `--emit lower-ceiling`, `--emit statistics`, `--emit price-refresh`, the validate manifest and `file_install`;
  - operands: `--rewrite`, which refuses a link already, `--emit md-wrap`, `--emit md-unwrap` and `--emit pipefail-fix`;
  - generated files: the docs mirror, the agent index, the support table, `docs-since`, the agent tiers, the product statement, the index goldens and the adopt plan;
  - gitignored logs: manual operations, overhead, task economics, compaction census, stage economics and handover notes;
  - run scratch: the foreign run's session file (delta 3);
  - through the resolution already: the marker writers, the doctrine and lifecycle installs, `--emit env-probe`, and the installer's `init`, `uninstall` and user-level install. Delta 2 alone reaches these.
- **Who writes outside by right.** A designated project's state files, which delta 2 exempts where a link stands in the way, and any knob or operand spelled as a path elsewhere, which needs no exemption. A `.metric/`, `.tmp/` or `.workflow/` linked out of the tree also worked by following the link. It is refused now, and delta 5 gives the way out.
- **Every member's satisfying value.** This tree tracks no link, by `git ls-files -s`, so no path here is newly refused.
- **The designated root.** Producer: `GATE_SDK_PROJECT`, `--project` or the marker file. Consumer: `marker::target`, at the climb.

## Existing sections updated

Roster from `git grep -n` for `a symlink stays one`, `marker::target` and `outside the repository` over the tracked tree.

- `gate-sdk/SPEC.md` — §The bin/-tool contract and §lib/inject.sh (deltas 1 and 2).
- `native/src/emit/rewrite.rs` — the three functions and their tests (deltas 1 and 4).
- `native/src/marker.rs` — the resolution, its messages and its tests (deltas 2 and 4).
- `native/src/emit/foreign_run.rs` — the question before the spawn (delta 3).
- `delegation-kit/SPEC.md` — §Resuming a session, one clause on that refusal (delta 3).
- `.workflow/release-declarations.md` — the declarations (delta 5).

## Retired spellings

- None — no name goes. A refusal widens to more callers, and one message is reworded.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
