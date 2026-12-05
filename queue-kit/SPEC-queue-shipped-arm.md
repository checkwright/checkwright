# SPEC amendment: queue-shipped-arm

Pairs `slug-release-lookup-arm`. An adopter waiting on a requirement it handed to another project knows the requirement by that project's queue slug, and today learns whether it shipped by a two-step pipeline it writes itself: the commit that moved the slug into the done section, then the first tag containing that commit. This amendment gives queue-kit a non-gate arm that answers the question in one step, `--emit queue-shipped <slug>`, with the edges the pipeline leaves open settled: a slug that re-enters the done section, a reused slug, a repository with no tags and a shallow clone.

**What the tree does today**, each bullet with the probe that settled it:

- No arm reports a slug's release. `queue-history` prints an entry's section transitions and names no tag, and `entry-history` names the commits at which a departed entry's extent fell. Probe: `./native/target/release/checkwright-gates --emit md-section queue-kit/SPEC.md "The queue-history arm"`; `grep -rn 'tag --contains' native/src`.
- The history walk is shared. `walk_history` reads the queue file's revisions newest first through one `git cat-file --batch` child, and `transitions` reads each revision's place, stopping at the slug's latest filing, so it reads the current life only. A slug neither live, done nor retired is refused at exit 2 before any blob is read. Probe: `./native/target/release/checkwright-gates --emit md-section queue-kit/SPEC.md "The shared queue adapters"`; `grep -n 'pub fn transitions\|pub fn walk_history\|pub fn retired_set' native/src/queue.rs`. Outside a work tree or with no `git`, `transitions` yields no rows rather than refusing. It also reads the queue file as `read_to_string(..).unwrap_or_default()`, so an absent or unreadable file reads as empty text and a slug then refuses at 2 as unknown. Probe: `grep -n 'pub fn transitions' -A2 native/src/queue.rs`.
- The done section is cleared at close, so a shipped slug is usually absent at HEAD and retired. Its landing is the commit that moved it into the done section. Probe: `./native/target/release/checkwright-gates --emit md-section queue-kit/SPEC.md "The roadmap-lag arm"`, the reader placed "before the done section is cleared"; `grep -n 'clear-done' queue-kit/README.md`.
- The peer request channel answers `shipped <ref>` by request id, for an ask filed through the channel, never by slug. Probe: `./native/target/release/checkwright-gates --emit md-section lifecycle-kit/SPEC.md "The peer request channel" | grep -n shipped`.
- Every tag in this repository is a `v<semver>` release tag. Probe: `git tag | grep -vc '^v[0-9]'`, which prints `0`.

## What changes

### (1) The arm `--emit queue-shipped` {design-bearing} {user-facing: a new arm}

**Not yet applied.** queue-kit/SPEC.md gains a section after §The queue-history arm:

> ### The queue-shipped arm
>
> Whether one entry has shipped: a **non-gate arm of the binary** (gate-sdk/SPEC.md §The non-gate arm), `run-gates.sh --emit queue-shipped <slug> [--json] [<queue-file>]`, registered under `--emit-queue-shipped` and taking §The queue-index arm's dispositions. It reads the queue file's history and the repository's tags, writes stdout only, and mutates nothing.
>
> - **The landing** is the newest transition of the slug's current life into the done section, read through `transitions` (§The shared queue adapters), provided no later transition moves the slug into a task section. Its commit is the landing commit.
> - **The release** is the first tag, in `git tag --sort=v:refname` order, that matches `QUEUE_KIT_RELEASE_TAGS` and contains the landing commit.
> - **The report** is one line: `<slug> unlanded` where there is no landing, `<slug> unshipped <short-sha>` where there is a landing and no release, and `<slug> shipped-in <tag> <short-sha>` where there is both. The short sha is the landing commit.
>
> **The edges.**
>
> - **A slug that re-enters the done section** is judged by its newest entry. A move out of the done section into a task section withdraws the earlier landing, so a slug back in a task section is `unlanded` and a slug done again lands at the newer move. A move out of the done section to `(absent)`, the close's clearing, withdraws nothing.
> - **A reused slug** is judged by its current life alone, since the walk stops at the slug's latest filing. A slug filed again after an earlier life shipped is `unlanded` until it lands again. The earlier life's release is `queue-history`'s rows and this arm does not report it.
> - **No tag** matching the knob anywhere in the repository leaves a landed slug `unshipped`, with one stderr line in the person form, `note: no tag matches <globs>; fetch tags to judge shipment`. The `--json` form prints no note.
> - **A shallow repository**, by `git rev-parse --is-shallow-repository`, answers whatever its reachable history settles. A slug the reachable history never shows, or one that is not in a task section and whose walk ends at a revision the repository's shallow file lists with the slug already placed there, so that its landing lies past the boundary, exits 3 with help naming `git fetch --unshallow`, never the refusal at 2 or `unlanded`, since either would be a false answer.
>
> **Exit** 0 for each of the three states. Exit 2 on a usage error, a queue file absent, a slug neither live, done nor retired, a malformed knob, or a run outside a git work tree. Exit 3 on an absent `git`, a repository git refuses, a queue file present and unreadable or the shallow cut above. The queue file is a required configured file, so the arm reads it through gate-sdk/SPEC.md §Output contract's configured-file split ahead of the walk, which defaults an unreadable file to empty. There is no 1: the arm reports a state and judges nothing.
>
> - **Why this arm does not degrade where `queue-history` does.** `queue-history` outside a work tree or with no `git` prints the slug with no rows, which a reader sees is empty. Here the same empty walk would print `unlanded`, a state, so the arm refuses instead.
>
> The declared reads are the queue file, the four section knobs a place reads, `QUEUE_KIT_DONE_SECTION` among them, and `QUEUE_KIT_RELEASE_TAGS`.
>
> **Honest limits.**
>
> - **The landing is the queue move, never the code.** A unit whose code landed in one commit and whose done move landed later reads the later commit, so a release cut between the two reads the next one.
> - **Tags are the local ones.** A clone that has not fetched a newer tag reads `unshipped`, and the stderr note catches only the case where no tag matches at all.
> - **The order is version order.** A consumer whose tag names do not sort by version narrows the knob to the names that do. Under git's default version sort a pre-release tag such as `v1.0.0-rc1` sorts after its release, so a consumer cutting pre-releases sets git's `versionsort.suffix`, which the arm's `git tag` reads.
>
> **Why a separate arm.** `queue-history` reports a life as rows, with no verdict and no tag. One state per slug is a different question over the same walk, and folding it in would give that arm two output grammars (§The queue-counts arm's refusal). Its readers are a session asking whether a unit shipped, and an adopter's mechanical wait on a requirement it handed over, which reads the `--json` form.

### (2) The `--json` form {design-bearing} {user-facing: a new machine contract}

**Not yet applied.** §The queue-shipped arm gains:

> **`--json` prints the state as one document**, under gate-sdk/SPEC.md §The non-gate arm's machine-form rule: `{"contract":"1.0.0","landed":<sha>|null,"slug":"<slug>","state":"unlanded|unshipped|shipped","tag":<tag>|null}`. `landed` is the full landing commit and `tag` the release, each `null` where the state has none. On exit 2 or 3 it prints the error document with its kind. Goldens in the arm's module byte-compare one document per state and the error document.
>
> - **Why a JSON form.** The arm has a person reader and a machine one, the adopter's wait, which branches on the state. A person line would make that wait parse a grammar meant for reading.

### (3) The knob `QUEUE_KIT_RELEASE_TAGS` {design-bearing} {user-facing: a new knob with a default}

**Not yet applied.** §Layout and configuration's knob roster gains:

- `QUEUE_KIT_RELEASE_TAGS` — array of `git tag --list` globs naming the release tags, default `("*")`, every tag a release; read by the queue-shipped arm. An empty array refuses at exit 2 naming the knob, since no release could be named.

The row is an array in queue-kit's static knob table, and the arm's table row declares it.

- **Why every tag by default.** A consumer that tags only releases needs no setting, and one that tags anything else narrows the globs. The default makes no claim about any consumer's naming scheme.

### (4) The arm table, the shared walk's readers and the usage {mechanical} {user-facing: the arm's usage}

**Not yet applied.**

- `native/src/emit/mod.rs`'s arm table gains the `--emit-queue-shipped` row, an `Arm::Emit` with `Grammar::Parsed(queue_shipped::USAGE)` and its declared knobs. The arm lives in `native/src/emit/queue_shipped.rs`. Its `USAGE` is its shape refusal, which `--help` reaches, as `queue-history`'s does.
- §The shared queue adapters' history-walk paragraph names the queue-shipped arm among `transitions`' readers.
- §Layout and configuration's roster of non-gate arms and their bespoke tests gains the arm and `gate-tests/queue-shipped.test.sh`.
- queue-kit/README.md's usage block gains `"$gates" --emit queue-shipped <slug> [--json]` with a one-line gloss.

## Producers and consumers

- **The arm.** Producer: `native/src/emit/queue_shipped.rs`, through `transitions` and `git tag`. Consumers: a session asking whether a unit shipped, and an adopter's wait, which reads the `--json` form.
- **The JSON document.** Producer: the arm under `--json`. Consumer: an adopter's wait, which branches on `state`. Its contract version starts at `1.0.0` under gate-sdk/SPEC.md §run-gates' verdict-contract rule.
- **The knob.** Producer: queue-kit's knob table and §Layout and configuration's roster. Consumers: the arm, which declares it, and `--emit knob-roster`.
- **The shared walk.** It is read and never changed, so `queue-history`, `entry-history`, the roadmap-lag arm and the verbs are untouched.
- **Point 5.** No existing arm, gate, verb or fixture output changes, and no consumer config is required.
- **Cases.**
  - The module's unit tests cover the usage refusal, the person line and the JSON goldens.
  - `gate-tests/queue-shipped.test.sh` builds a scratch repository and checks:
    - a live slug is `unlanded`;
    - a done slug with no tag is `unshipped` and prints the stderr note;
    - a tag cut after the landing gives `shipped-in` that tag, the first of two in version order;
    - a tag not matching the knob is ignored;
    - a slug cleared from the done section stays shipped;
    - a slug moved back from the done section to a task section is `unlanded`, and done again lands at the newer move;
    - a slug done, shipped, cleared and filed again is `unlanded`;
    - a slug in no set refuses at 2, and so does an absent queue file;
    - an empty knob refuses at 2;
    - a run outside a work tree refuses at 2, and a run with no `git` on the path exits 3;
    - a shallow clone cut above the landing exits 3;
    - `--json` prints each state's document.

## Existing sections updated

Roster probe: `git grep -n 'queue-history' -- queue-kit/SPEC.md queue-kit/README.md native/src/emit/mod.rs`, which lists every surface naming a sibling arm.

- `queue-kit/SPEC.md`, the new §The queue-shipped arm (deltas 1, 2).
- `queue-kit/SPEC.md` §Layout and configuration, the knob roster (delta 3) and the roster of non-gate arms with their tests (delta 4).
- `queue-kit/SPEC.md` §The shared queue adapters, the readers of `transitions` (delta 4).
- `queue-kit/README.md`, the usage block (delta 4).
- `native/src/emit/mod.rs` and the new `native/src/emit/queue_shipped.rs` (deltas 1, 2, 4).
- `native/src/knobs/queue_kit.rs`, the knob row and its empty-array refusal (delta 3).
- `queue-kit/gate-tests/queue-shipped.test.sh`, the cases under *Producers and consumers* (deltas 1 to 3).
- `docs/queue-kit/SPEC.md` and `docs/queue-kit/README.md`, the generated mirrors (all deltas).
- `.workflow/release-declarations.md`: a *Knob changes* bullet for `QUEUE_KIT_RELEASE_TAGS`, defaulting to every tag, with nothing to do unless the consumer tags anything other than releases (delta 3), and a *Behavior changes* bullet naming the new `--emit queue-shipped` arm, its three states and its `--json` form, with nothing to do (deltas 1, 2).

## Retired spellings

- None — an arm and a knob are added and nothing is renamed.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the section states the arm, and its grounds sit in its *Why* bullets.
- [ ] **Merged with no information lost:** §The queue-shipped arm reads as one section beside §The queue-history arm.
- [ ] **Amendment deleted:** this file is removed on merge (`ls queue-kit/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `slug-release-lookup-arm` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
