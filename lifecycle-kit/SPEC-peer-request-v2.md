# SPEC amendment: peer-request-v2

Pairs `peer-request-wire-negotiation`. An adopter whose engine has its own request, reply and inbox verbs agreed to file to and from this kit's channel in `# peer-request v1` with the body grammar unchanged. It named three gaps, and this amendment closes them as a versioned revision, `v2`, that reads every `v1` file as written:

1. **Commit-shipped releases.** `shipped` and `peer-ready` read semver against this binary's release stamp only. So a receiver that ships by commit, or whose product is not this binary, can never be shown adopted, and peer-ready prints `unknown`.
2. **No receiver-to-peer question.** The adopter wants an `asked <one line>` state, legal from received and filed, answered by a follow-up request naming the first id, with a request never edited.
3. **No operand on `landed`.** The adopter wants `landed <sha> [<install-note path>]`.

**What the tree does today**, each bullet with the probe that settled it:

- lifecycle-kit/SPEC.md §The peer request channel owns the grammar, the states, the moves and the four arms. `native/src/emit/peer_channel.rs` is the one implementation, 712 lines with its unit tests, and its two header literals are the constants `REQUEST_HEAD` and `REPLY_HEAD` (`grep -n 'peer-request v1\|peer-reply v1' native/src/emit/peer_channel.rs`).
- A reader refuses any first line but the `v1` header, and one malformed file stops every reading arm (§The peer request channel, *A malformed record is refused naming its file*). So an older binary meeting a newer file refuses the whole channel, whatever the revision adds.
- `peer-reply <id> landed` takes no operand. `--landed <slug>` moves every `filed <slug>` request to bare `landed`, and `--shipped <tag>` moves every `landed` request to `shipped <tag>`, whatever it carries. `is_tag` admits any whitespace-free token, so a commit id is already a legal `shipped` operand on disk, and peer-ready reads it as a tag that does not parse and prints `unknown`.
- peer-ready compares each shipped tag with the running binary's release stamp (`fn unadopted` and `fn version`). A receiver whose product is not this binary has no stamp the comparison means anything against.
- The arms' readers outside the crate are `lifecycle-kit/gate-tests/peer-channel.test.sh`, `lifecycle-kit/smoke/install.sh`, which matches the `peer-list` row with a pattern anchored on its last field, lifecycle-kit/README.md's Use block, the scope template's third step and the close template's steps 5 and 10 (`git grep -n -l -e peer-list -e peer-reply -e peer-ready -- ':!docs' ':!TASK-QUEUE.md'`). Of these, only the smoke parses a row field by position.
- The receiver's arms run in the receiving tree through the front-end, which refuses outside a repository. So a commit the receiver names can be resolved there. The peer's arms run anywhere, and peer-ready reads no repository today.

## What changes

### (1) The v2 grammar {design-bearing} {user-facing: the adopter's answer on the queue entry, settled at this stage's recommendation pending the lead's relay: a superset revision every writer stamps, a `re:` header line, an `asked <question>` state, `landed [<commit> [<note>]]`, and a `shipped` operand that is a tag or a full commit id told apart by shape}

**Not yet applied** — in §The peer request channel, the request's bullet list is re-phrased:

> - line 1, `# peer-request v2`, or `# peer-request v1` on a request filed before the revision;
> - `id: <id>`, `from: <peer>` and `filed: <YYYY-MM-DDTHH:MM:SSZ>` on the next three lines, the time a real UTC instant, so an out-of-range clock is malformed;
> - optionally, on the next line, `re: <id>`, naming the earlier request from the same peer that this one answers (`asked`, below), on a `v2` request only;
> - four sections in this order, each a `## ` heading over a body that must not be blank: `## need`, `## repro`, `## wanted`, `## evidence`. Only blank lines stand between the header and `## need`.

The reply paragraph's first sentence is re-phrased to open `line 1 `# peer-reply v2`, or `v1` on a reply opened before the revision`, and its state list is re-phrased:

> - `filed <slug>`, where the ask became, or joined, the queue entry `<slug>`;
> - `refused <reason>`, where the ask is declined, the reason one line of prose with no tab, since `peer-list` prints it into a tab-separated row;
> - `asked <question>`, where the receiver needs the peer's answer before it can dispose of the ask or go on with it, the question one line of prose with no tab, as a reason is;
> - `landed`, or `landed <commit>` or `landed <commit> <note>`, where the entry `<slug>` reached Done. `<commit>` is the full id of a receiver commit carrying the change. `<note>` is the path, relative to the receiver's repository root, of an install note at that commit, one token with no whitespace;
> - `shipped <ref>`, where a release carrying it was cut. `<ref>` is a tag, one token with no whitespace, or a full commit id for a receiver that ships by commit. A token of 40 or 64 lowercase hex digits is a commit id, and any other token is a tag.

The moves paragraph is re-phrased:

> A request with no reply file, or none past its header, is **received**: it is received as soon as it exists in the channel, so a written `received` line would cost a write and say nothing more. The legal moves are these. Received goes to `filed`, `refused` or `asked`. `filed` goes to `filed` (a new slug, when the entry is renamed or split), to `asked` or to `landed`. `asked` goes to `filed`, `refused` or `asked`, and `landed` goes to `shipped`. `refused` and `shipped` are final. The writing arm refuses every other move at exit 2, naming the request, its state and the move asked. A request's state is its last reply line. `landed` and `shipped` are separate because a landed change is on the receiver's default branch and a shipped one is in a release the peer can install. A consumer releasing every few iterations holds landed requests across several closes, and the bulk `--shipped` move takes every one the release carries.

A paragraph follows it:

> **An `asked` request is answered by a new request, never an edit.** The peer files a follow-up whose `re:` line names the asked request, with the answer in its four sections. The receiver reads the two together and moves the first to `filed`, `refused` or a further `asked`. The follow-up is a request like any other and takes its own moves, usually `filed` to the same slug, so that it lands and ships with the first. An asked request is **answered** while the follow-ups naming it are at least as many as its `asked` lines.
>
> **Versions.** `v2` is a superset of `v1`: it adds the `re:` line, the `asked` state and the operands of `landed`, and every `v1` file reads under it as written. A writer opens every new file at `v2`. A reader admits both headers on both kinds of file, and reads `v2` moves appended to a reply opened at `v1`, since a reply is appended and never rewritten. A `re:` line under a `v1` header is malformed. A reader that knows only `v1` refuses a `v2` file as malformed, naming it, so a peer on an older binary reads a channel a newer writer has touched only after it upgrades.

### (2) The arms {design-bearing} {user-facing: the same answer, settled as operands on the existing arms: `peer-file --re`, `peer-reply ... asked` and the landed operands, `--shipped` selecting by ancestry, a sixth `peer-list` column, and `peer-ready --repo <dir>` with an asked notice}

**Not yet applied** — the four arm bullets are re-phrased:

> - **`--emit peer-file <peer> [--re <id>]`**, the peer's arm. It reads the four sections from standard input, in the request's section grammar, and refuses a malformed body, naming the section. It stamps the header lines, computes the id, creates `<id>.md` exclusively and prints the id on one line. With `--re <id>` it writes the `re:` line. A named request that is not in the channel, or that another peer filed, is refused at exit 2, naming it. *(The paragraph on exclusive creation and the collision's stdout stands unchanged.)*
> - **`--emit peer-list`**, the receiver's arm. It prints one tab-separated row per request, sorted by id: `<id>`, `<peer>`, the date of its last state change (the filing date for a received request), its state with its operands, the first non-blank line of its `## need`, and the id its `re:` line names, or `-` where it has none. It takes no argument.
> - **`--emit peer-reply`**, the receiver's arm, in five single forms and two bulk ones. `peer-reply <id> filed <slug>`, `peer-reply <id> refused <reason>`, `peer-reply <id> asked <question>` and `peer-reply <id> landed [<commit> [<note>]]` append one move to one request. A reason or a question is one argument on one line, and one holding a tab is refused. `<commit>` is any revision the receiving tree resolves to a commit, written as its full id. Omitted, it is the receiving tree's `HEAD`, and a tree with no commit refuses at exit 2. A `<note>` that names no file at that commit is refused at exit 2. `peer-reply --landed <slug> [<commit> [<note>]]` moves every request whose state is `filed <slug>` to `landed` with the same operands. `peer-reply --shipped <ref>` moves a `landed` request to `shipped <ref>` when it carries no commit, or when its commit is an ancestor of `<ref>`; a landed commit the release does not contain stays landed. `<ref>` is written as given when it names a tag in the receiving tree, and as the full id of the commit it resolves to otherwise. A `<ref>` that resolves to no commit is refused at exit 2 while any landed request carries a commit. It prints one line per move, `<id> <state>`. A bulk form that matches no request, or runs with the channel unset, prints nothing and exits 0. The first move on a request writes the reply's header with it.
> - **`--emit peer-ready <peer> [--repo <dir>]`**, the peer's notice. It prints one line per request filed by `<peer>` that is shipped in a release not shown adopted, and one per request in an `asked` state that no follow-up has answered:
>   - `peer request <id> shipped in <ref>, not in <where>: <need line>`, with `, install note <note>` before the colon where the request's `landed` line carried one;
>   - `peer request <id> asked: <question>`.
>
>   Without `--repo`, `<where>` is `this binary (<stamp>)`, and a tag is compared with the running binary's release stamp. Versions compare as `MAJOR.MINOR.PATCH`, a leading `v` dropped. A stamp with a describe distance suffix compares by its base release, and once the peer runs a binary carrying the release, the line stops. With no stamp, a tag that does not parse, or a commit id, `<stamp>` reads `unknown`, because the release cannot be shown adopted. With `--repo <dir>`, `<dir>` is the peer's own checkout of the receiver's product, and `<where>` is `<dir> (<head>)`, `<head>` that checkout's `HEAD` commit id. A `<ref>`, tag or commit, is adopted when it resolves in `<dir>` to a commit that is an ancestor of `<head>`. One that does not resolve there prints with `<head>` as `unknown`. A `<dir>` that is no repository is refused at exit 2, and one git refuses fails at exit 3 with git's reason.

The paragraph *The notice compares against the running binary* is re-phrased:

> **The notice compares against the running binary unless the peer names a checkout.** The release stamp is baked into the binary the peer actually runs (gate-sdk/SPEC.md §run-gates), so where the receiver's product is this binary the stamp is right under every install shape: a repository install, a user install, or a copied binary. A lock records what an install wrote, which is a second fact and can be stale. A receiver whose product is not this binary, or that ships by commit, has no stamp the comparison means anything against. For it the peer names its own checkout of that product with `--repo`, and ancestry there is the one comparison a commit admits.

The *Honest limits* paragraph gains a sentence:

> A peer that vendors the receiver's product without its history has no checkout for `--repo` to read, so its commit-shipped requests read `unknown` until it adopts by a clone.

### (3) The scope intake {design-bearing}

**Not yet applied** — `lifecycle-kit/templates/stages/scope.md`'s third step gains two sentences after the **refused** disposition:

> One the receiver cannot dispose of without the peer's answer is **asked** with `--emit peer-reply <id> asked <question>`, the question in the receiver's own words, and is owed nothing more until a follow-up arrives. A received row whose last column names a request is the peer's follow-up: dispose of the two together, the named request by its next move and the follow-up as a request of its own.

lifecycle-kit/README.md's Use block is re-phrased:

> ```
> "$gates" --emit peer-file <peer> [--re <id>] <request.md   # a peer files a request, or the answer to an asked one; prints its id
> "$gates" --emit peer-list                       # one row per peer request: id, peer, date, state, need, the request it answers
> "$gates" --emit peer-reply <id> filed <slug>    # record a request's state; also refused, asked, landed [<commit> [<note>]], --landed <slug>, --shipped <ref>
> "$gates" --emit peer-ready <peer> [--repo <dir>]   # a peer's shipped requests not yet adopted, and its unanswered questions
> ```

The close template's steps 5 and 10 are unchanged. Step 5's `--landed <slug>` records the closing tree's `HEAD`, a commit carrying every Done entry, and step 10's `--shipped <tag>` then selects by ancestry.

### (4) The code {mechanical}

**Not yet applied** — `native/src/emit/peer_channel.rs`:

- `REQUEST_HEAD` and `REPLY_HEAD` become the `v2` headers for writing. The parsers admit both versions, and refuse a `re:` line under `v1`.
- `parse_request` reads the optional `re:` line inside the hashed bytes.
- `State` gains `Asked(String)` and operands on `Landed`. `parse` and `wire` cover both, and `legal` admits the moves of delta 1.
- `file_with` takes `--re` and checks the named request.
- `reply` takes the new forms. It resolves a commit and checks a note through `crate::proc::run` on the floor git, in the receiving tree, defaults the commit to `HEAD`, and selects `--shipped` moves by `git merge-base --is-ancestor`.
- `row` appends the `re` column.
- `notices` and `ready` take `--repo`, classify a ref as a tag or a commit, resolve and compare by ancestry in the named checkout, print the asked notice, and count follow-ups per asked request.
- `FILE_USAGE`, `REPLY_USAGE` and `READY_USAGE` name the new operands.

### (5) The cases {mechanical}

**Not yet applied** — the unit tests in `peer_channel.rs` gain:

- a `v1` request and reply read unchanged under the `v2` reader, and a `re:` line under `v1` refused;
- the legal moves extended to `asked`, with an illegal `landed`-to-`asked` refused;
- `landed` with and without operands, a bad note refused, and a bare `landed` reading as before;
- the answered count over two `asked` lines and one follow-up, still unanswered;
- `peer-list`'s sixth column, with and without a `re:` line;
- the tag-versus-commit classification at 40 and 64 hex digits and at one digit short.

`lifecycle-kit/gate-tests/peer-channel.test.sh` gains binary legs over a scratch receiver repository and a scratch peer checkout:

- `--re` naming another peer's request refused at exit 2;
- `landed` defaulting to the receiver's `HEAD`;
- `--shipped` moving a landed commit the ref contains and leaving one it does not;
- peer-ready with `--repo` silent once the peer checkout contains the shipped commit, printing `unknown` before it is fetched, and printing the install note;
- the asked notice printed until a follow-up is filed.

Its header assertions read `v2`. `lifecycle-kit/smoke/install.sh`'s `peer-list` pattern matches the row's new last field, `-`.

## The seam

Kit mechanism is the grammar, the moves and the arms. The channel path and the peer checkout's path are consumer config, the knob and an operand. The request bodies, a receiver's questions and its install notes are private content, and stay in the channel and the receiver's own tree as today.

## Producers and consumers

- **The `re:` line.** Producer: `peer-file --re`, or a hand-written request. Consumers: `peer-list`'s sixth column, read by the receiver's scope step (delta 3), and `peer-ready`'s answered count.
- **`asked <question>`.** Producer: `peer-reply <id> asked`, run by the receiver's scope step. Consumers: `peer-ready`'s asked notice, read by the peer at session start, and `peer-list`'s state field.
- **`landed <commit> [<note>]`.** Producer: the single and bulk `landed` forms, the bulk one run by close step 5. Consumers: `--shipped`, which selects by the commit, and `peer-ready`, which prints the note. The note's own reader is the peer's operator or agent following it.
- **`shipped <commit>`.** Producer: `--shipped` given a ref that is no tag. Consumer: `peer-ready --repo`.
- **`--repo <dir>`.** Producer: the peer's brief command or session-start hook. Consumer: `peer-ready` alone.
- **Point 2, roster-holding readers.** The usage strings, the README's Use block, and the scope template's disposition list (deltas 2 and 3). No gate holds a roster of states or arms. Roster probe: `git grep -n -l -e peer-list -e peer-reply -e peer-ready -- ':!docs/posts' ':!TASK-QUEUE.md'`.
- **Point 5, narrowing.** These narrow behaviour:
  - `--shipped` no longer moves a landed request whose commit the release lacks. Before this revision no landed line carried a commit, so every existing landed request still moves.
  - A `<ref>` that resolves to no commit is refused only while a landed request carries a commit.
  - A `v1`-only reader refuses `v2` files, the honest limit stated in delta 1.
  - The smoke's row pattern anchors on the last field, and that field moves to the new column (delta 5).

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `lifecycle-kit/SPEC.md` §The peer request channel — the request list, the reply states, the moves, the follow-up and versions paragraphs (delta 1), the arm bullets, the notice paragraph and the honest limits (delta 2).
- `lifecycle-kit/templates/stages/scope.md` — the third step (delta 3).
- `lifecycle-kit/README.md` — the Use block (delta 3).
- `native/src/emit/peer_channel.rs` — the grammar, the arms and their tests (deltas 4 and 5).
- `lifecycle-kit/gate-tests/peer-channel.test.sh` — the binary legs (delta 5).
- `lifecycle-kit/smoke/install.sh` — the row pattern (delta 5).
- `.workflow/release-declarations.md` — a channel bullet naming `v2`, the older-binary limit and the new operands (delta 1).
- `docs/lifecycle-kit/SPEC.md`, `docs/lifecycle-kit/README.md` and `docs/llms-full.txt` — the generated mirrors and corpus (all deltas).

## Retired spellings

- None — no name changes: `shipped <tag>` stays a legal form of `shipped <ref>`, so on-disk replies and the close template's `--shipped <tag>` need nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the usage strings name the operands and each refusal names the request, the move or the operand.
- [ ] **Merged with no information lost** — the collision paragraph and the tree-free paragraphs of §The peer request channel stand unchanged.
- [ ] **Amendment deleted** — this file removed on merge (`ls lifecycle-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `peer-request-wire-negotiation` moves to Done before the drain stage.
- [ ] **Revision offered** — the `v2` grammar is relayed to the adopter before the build lands it, as the entry's deliverable requires.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
