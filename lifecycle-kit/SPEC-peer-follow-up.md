# SPEC amendment: peer-follow-up

Pairs `peer-ready-follow-up-pairing`. `--emit peer-ready` counts an asked request answered while the follow-ups naming it are at least as many as its `asked` lines (lifecycle-kit/SPEC.md §The peer request channel). The count assumes one follow-up per question, in order, and `peer-file --re` does not enforce it, so two follow-ups filed to a first question answer a second asked question neither addresses, and its notice is silenced. This amendment states the assumption as the protocol's and holds it where a follow-up is written.

**Direction (queue entry):** the assumption stated as the protocol's, or the count tightened so a follow-up answers only an `asked` line older than itself, with its case.

**What the tree does today**, each bullet with the probe that settled it:

- `answered_by` checks only that the named request is in the channel and that the same peer filed it. Probe: `grep -n 'fn answered_by' -A15 native/src/emit/peer_channel.rs`.
- `notices` prints the asked line while the follow-ups naming a request are fewer than its `asked` lines. Probe: `grep -n 'fn notices' -A25 native/src/emit/peer_channel.rs`.
- A reply line carries a day, `<YYYY-MM-DD> <state>`, where a request's `filed:` carries a second. Probe: `grep -n 'fn parse_reply' -A30 native/src/emit/peer_channel.rs`; the `filed_re` test helper's `at` argument.

**Why not the reader-side order.** "A follow-up answers only an `asked` line older than itself" compares a second-precision filing time with a day-precision reply line. Two follow-ups and a second question on one day, the pace two agent sessions keep, cannot be ordered, and a reply line gaining a time is a grammar revision for the one arm. The writer, which holds the channel's state when the follow-up is filed, can enforce the pairing with no grammar change.

## What changes

### (1) A follow-up needs an open question {design-bearing} {user-facing: lead decision, writer refusal — narrows `peer-file --re`, which today accepts any request the same peer filed}

**Lead decision (spec stage):** the writer refusal is taken over a protocol statement alone, which leaves the silent miss, over the reader-side order, unsound above, and over a `re:` line naming the asked line, a grammar revision for one arm. The arm it corrects is unreleased, so the narrowing ships with it and costs no adopter a received behavior. Both honest limits below are accepted as stated, and the declaration is a *Behavior changes* bullet for `peer-file --re`.

**Not yet applied.** In lifecycle-kit/SPEC.md §The peer request channel, the paragraph *An `asked` request is answered by a new request, never an edit* ends, in place of its last sentence:

> A request holds an **open question** while its state is `asked` and the follow-ups naming it are fewer than its `asked` lines; each follow-up answers one question, the oldest open one, and the request is **answered** once it holds none.

The `peer-file` bullet's last sentence becomes:

> A named request that is not in the channel, that another peer filed, or that holds no open question is an exit-2 refusal naming it, and for the last its state and its follow-up and `asked` counts.

The *Honest limits* paragraph gains: "Two `--re` filings racing on one open question can both pass the check, since nothing locks the channel between the read and the link. A receiver that moves an asked request on without a follow-up and then asks again leaves the earlier `asked` line counted, so the peer's next follow-up still reads as owed: a notice too many, never one too few."

`answered_by` in `native/src/emit/peer_channel.rs` gains the check, reading the entry's state and its `asked` count and counting the channel's requests whose `re` names it, the count `notices` takes. The refusal writes nothing to stdout, keeping the collision the one exit-2 path that prints.

### (2) The cases {mechanical}

**Not yet applied.**

- `native/src/emit/peer_channel.rs`' tests: `--re` on a received request and on a `filed` one refuse; on an asked request with one `asked` line and one follow-up already filed refuses; on a request asked twice with one follow-up is admitted; the refusal prints nothing to stdout. The existing `the_re_column_and_the_asked_notice` case keeps its reading, its follow-ups now filed through an open question each, and `a_follow_up_names_its_own_peers_request` files its follow-up to a request asked first, since a received request now refuses `--re`.
- `lifecycle-kit/gate-tests/peer-channel.test.sh` gains a leg on the binary: a second `--re` to a once-asked request is exit 2 with an empty stdout, and after a second `asked` move it files. The test's header comment, which lists the cases it pins, gains the open-question refusal.

## Producers and consumers

- **The open-question refusal.** Producer: `peer-file --re`. Consumer: the peer session filing, through the exit status and stderr; its caller's collision reading, which stays sound because the refusal prints nothing to stdout.
- **The open-question count.** Producer: the channel's reply lines and requests, read by `open`. Consumers: `answered_by` at filing, and `notices` in `peer-ready`, one count for both.
- **Point 2.** No name is minted: the refusal is a new exit-2 case of an existing arm.
- **Point 5.** The writer's admitted inputs narrow. Red condition: a peer whose session filed a follow-up to a request with no open question now meets exit 2, and its notice reading is unchanged.
- **Point 6.** No corpus member is newly obliged.

## Existing sections updated

Roster probe: `git grep -n -e 'answered' -e 'peer-file' -- lifecycle-kit/SPEC.md native/src/emit/peer_channel.rs lifecycle-kit/gate-tests/peer-channel.test.sh`, run over those paths.

- `lifecycle-kit/SPEC.md` §The peer request channel: the follow-up paragraph, the `peer-file` bullet and *Honest limits* (delta 1).
- `native/src/emit/peer_channel.rs` (deltas 1 and 2).
- `lifecycle-kit/gate-tests/peer-channel.test.sh` (delta 2).
- `.workflow/release-declarations.md`, a *Behavior changes* bullet led by `peer-file --re` (delta 1).
- `docs/lifecycle-kit/SPEC.md`, the generated mirror (all deltas).

## Retired spellings

- None — the arm, its flag and the states keep their spellings.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the refusal names the request and its counts and carries no grounds.
- [ ] **Merged with no information lost:** §The peer request channel reads as one document with the open question defined once.
- [ ] **Amendment deleted:** this file is removed on merge (`ls lifecycle-kit/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `peer-ready-follow-up-pairing` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
