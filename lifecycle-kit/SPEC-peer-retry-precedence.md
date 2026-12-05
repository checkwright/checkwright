# SPEC amendment: peer-retry-precedence

Pairs `peer-retry-precedence`. A peer retrying a follow-up in the same second, with the same body, after the first filing answered the last open question, meets the open-question refusal before the collision path that returns the existing id, so it exits 2 with an empty stdout and reads a refusal where its ask is filed. lifecycle-kit/SPEC.md §The peer request channel states neither precedence. The follow-up rule is unreleased since v0.68.0, so the order ships with it.

**Direction (queue entry):** the precedence stated in that section, the collision first so a retry reads its id back, or the refusal first with its reason, and the code and a case to match.

**What the tree does today**, each bullet with the probe that settled it:

- `file_with` runs `answered_by` for `--re` before it reads standard input or computes the id, and `create_exclusive` judges the collision last. Probe: `grep -n 'fn file_with' -A30 native/src/emit/peer_channel.rs`.
- A filed follow-up counts toward its request's follow-ups at once, so its own filing leaves a once-asked request with no open question, and the identical retry is refused by `answered_by` with nothing on stdout. Probe: `grep -n 'fn answered_by' -A27 native/src/emit/peer_channel.rs`; `grep -n 'fn follow_ups' -A6 native/src/emit/peer_channel.rs`. Read, not run.
- The collision is the one exit-2 path that prints, the existing id alone, and the section tells a caller to read it as an ask already filed. Probe: `./native/target/release/checkwright-gates --emit md-section lifecycle-kit/SPEC.md "The peer request channel" | grep -n 'A collision is exit 2'`.
- `peer-file --re` is in the pending peer `v2` *Behavior changes* bullet, and v0.68.0's `file_with` takes no `--re`. Probe: `grep -n 'peer-file --re' .workflow/release-declarations.md`; `git show v0.68.0:native/src/emit/peer_channel.rs | grep -c '"--re"'` prints 0.

## What changes

### (1) The collision is judged before every `--re` refusal {design-bearing} {user-facing: a same-second retry of a filed follow-up reads its id back, where it was refused}

**Decision (spec stage):** the collision first. An id hashes the request's bytes with its filing second, so `<id>.md` existing means this exact ask is filed, and the caller's reading of a collision, an ask already filed, is the true answer. The refusal first would tell a retrying peer that its answer is unwanted when the answer is in the channel, and it files again or gives up, the cost the queue entry names.

**Not yet applied.** In lifecycle-kit/SPEC.md §The peer request channel, the `peer-file` bullet's last sentence gains a following sentence:

> The collision is judged before every refusal `--re` carries, a skipped request's included: where the filing's `<id>.md` exists, the ask is filed already and the arm takes the collision path whatever `--re` names, so a same-second retry of a follow-up reads its id back though its first filing answered the question it names. The body is read and checked before those refusals, so a malformed body is refused as it is without `--re`.

In `native/src/emit/peer_channel.rs`, `file_with` reads and checks the body and computes the id before the `--re` check. Where `<id>.md` exists in the channel it returns the collision `create_exclusive` returns, the existing id on stdout; otherwise it runs `answered_by`, then `create_exclusive`, which still refuses a collision that lands between the check and the link. The collision message comes from one function both paths call.

### (2) The cases {mechanical}

**Not yet applied.**

- `native/src/emit/peer_channel.rs`' tests: with a fixed clock, a follow-up filed to a once-asked request, then the identical follow-up refiled in the same second, is exit 2 with the first id on stdout; refiled a second later it is the open-question refusal with an empty stdout. A malformed body filed with a `--re` that names no request is the body's refusal, exit 3, not the `--re` refusal.
- `lifecycle-kit/gate-tests/peer-channel.test.sh`: beside the collision leg, a `--re` follow-up refiled until two filings land in one second reads exit 2 with the first id alone on stdout, the streams captured apart.
- §The peer request channel's sentence naming the case that holds the collision rule names the new test too.

### (3) The declaration {mechanical}

**Not yet applied.** In `.workflow/release-declarations.md`, the pending peer request channel bullet's `peer-file --re` sentence adds that a same-second retry of a filed follow-up reads as the collision, its id on stdout, and its words "refuses any other at exit 2 ... printing nothing to stdout" take that exception. It amends an unreleased bullet and is no break.

## Producers and consumers

- **The precedence.** Producer: `peer-file`'s `file_with`. Consumer: the filing peer's caller, reading exit 2 with one stdout line as an ask already filed, a reading this change makes true for the retry.
- **Point 2.** No name is minted.
- **Point 5.** The writer's refusals narrow: a filing whose id exists no longer meets an `--re` refusal. Red condition: a caller that read exit 2 with an empty stdout as "the follow-up was refused" for this retry now reads the id, which is the correct reading. A malformed body filed with an unfileable `--re` meets the body's exit 3 where it met the `--re` exit 2, both unreleased with the flag.
- **Point 6.** No corpus member is newly obliged.

## Existing sections updated

Roster probe: `git grep -n -e 'collision' -e 'peer-file --re' -- lifecycle-kit/SPEC.md lifecycle-kit/README.md lifecycle-kit/gate-tests/peer-channel.test.sh .workflow/release-declarations.md`, run over those paths.

- lifecycle-kit/SPEC.md §The peer request channel: the `peer-file` bullet and the case-naming sentence (deltas 1 and 2).
- `native/src/emit/peer_channel.rs` (deltas 1 and 2).
- `lifecycle-kit/gate-tests/peer-channel.test.sh` (delta 2).
- `.workflow/release-declarations.md`, the peer request channel bullet (delta 3).
- `docs/lifecycle-kit/SPEC.md`, the generated mirror (delta 1).

## Retired spellings

- None — the arm, its flags and its messages keep their spellings.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the collision message is unchanged and carries no grounds.
- [ ] **Merged with no information lost:** §The peer request channel reads as one document with the precedence stated once.
- [ ] **Amendment deleted:** this file is removed on merge (`ls lifecycle-kit/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `peer-retry-precedence` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
