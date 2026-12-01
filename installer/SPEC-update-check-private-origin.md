# SPEC amendment: update-check-private-origin

Pairs `update-check-private-origin`. The update notice probes the upstream with `git ls-remote` under `GATE_SDK_UPDATE_CHECK`'s `weekly` default, which shows the upstream's host the adopter's address from any installed tree, one whose own remotes are private, on another host, or absent included. Whether an origin is private cannot be read without asking its host. What can be read offline is whether the tree already talks to the upstream's host: a probe there tells that host nothing a fetch does not. This amendment adds a scope to the check, `GATE_SDK_UPDATE_SCOPE`, whose default probes only where a remote of the tree shares the upstream's host, and records the refusal of the private-origin reading.

**What the tree does today**, each bullet with the probe that settled it:

- The notice prints only when four conditions hold: the interval is on, the upstream is set, the lock carries a version, and the cache or a probe names a newer release; nothing reads the tree's remotes (installer/SPEC.md §The update notice; `grep -n 'pub fn reading' -A20 native/src/emit/update_notice.rs`).
- The check's knobs are three, `GATE_SDK_UPDATE_CHECK` (`off`, `daily` or `weekly`, default `weekly`), `GATE_SDK_UPDATE_UPSTREAM` and `GATE_SDK_UPDATE_TIMEOUT`, each a gate-sdk knob row, and the arm declares them (`grep -n 'UPDATE' native/src/knobs/gate_sdk.rs`; `grep -n 'pub const KNOBS' native/src/emit/update_notice.rs`; gate-sdk/SPEC.md §Layout and configuration).
- `init` writes the upstream from the package's `repository.url`, a GitHub URL for this package, and states the check on every run that leaves it on (`grep -n 'fn update_check_statement' -A14 native/src/installer/init.rs`).
- `doctor`'s `latest` line renders each reading (`grep -n 'Reading::' native/src/installer/doctor.rs`).
- The consumer smoke's every scrubbed spawn names a local bare repository as the upstream, a path with no host, and step 8 reads the notice from it (installer/SPEC.md §The consumer smoke, the per-profile sequence and the upstream scrub; `grep -n 'UPSTREAM_KNOB' native/src/emit/installer_smoke/mod.rs`).
- The `installer-seed-opt-out` amendment adds the crate's host reader over git's configured remote URLs (`native/src/remote_host.rs`), which this amendment shares.

## What changes

### (1) The scope condition {design-bearing} {user-facing: the entry's ask, "default it off there", and the lead's constraint — the default stays a consumer-selectable knob value, and an absent origin or one on another host selects no probe with no network read}

**Not yet applied** — installer/SPEC.md §The update notice: "prints nothing unless all four conditions hold" becomes "all five", and a condition follows the upstream's:

> 3. `GATE_SDK_UPDATE_SCOPE` admits the upstream. Its values are `shared-host`, the default, and `any-host`, and the knob validator refuses any other; an unresolvable value reads as `shared-host`, so a refused knob never widens the probe. Under `shared-host`, the upstream must name no host, as a local path or a `file://` URL does, or some remote of this repository, as git's configuration records it, must be on the upstream's host. Hosts are read by the crate's one host reader (§What init seeds, the CI workflow's condition) and compared case-insensitively. `any-host` admits every upstream.

The lock's version and the cache become conditions 4 and 5. A paragraph of grounds follows the probe paragraph:

> **Why the host, not the origin's privacy.** A private repository and a public one are told apart only by asking their host, which is the network read the check exists to avoid making unasked. A tree whose remote is already on the upstream's host shows that host its address on every fetch, so a probe there tells it nothing new. A tree with no remote, or with remotes elsewhere only, would disclose an address the host had not seen, so the default asks for `any-host` before doing so. A private repository on the upstream's host is probed under the default: its fetches already reach that host, and telling it apart from a public one is the read this rule refuses.

### (2) The readings and the statement {mechanical}

**Not yet applied** —

- `Reading` gains `NoSharedHost { host }`, returned after `NoUpstream` and before the lock is read. `doctor`'s `latest` line renders it `not checked — no remote of this repository is on <host> (GATE_SDK_UPDATE_SCOPE is shared-host)`, and installer/SPEC.md §The update notice's list of renderings gains it.
- `KNOBS` gains `GATE_SDK_UPDATE_SCOPE`, so the arm declares the four knobs it reads, and its `spec:` comment says four.
- `init`'s statement prints where the check would probe, the scope included, so a tree it would not probe is told nothing about a probe. installer/SPEC.md §init's "Where the update check is on" reads "Where the update check would probe".
- The honest-limit sentence "which is why `init` states the check on every run that leaves it on" becomes "on every run that leaves it probing"; a sentence follows it: "A remote added on the upstream's host after a run starts the probe at the next read, stated at the next `init` or `update`. A remote's URL is read as configured, so an `insteadOf` rewrite or an ssh host alias reads as another host, which errs toward no probe."
- docs/maintenance.md's update-check sentence names the scope: an installed tree whose remotes share the upstream's host checks once a week, and `GATE_SDK_UPDATE_SCOPE = any-host` widens it to every tree.

### (3) The knob row {mechanical}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains, after `GATE_SDK_UPDATE_UPSTREAM`:

> - `GATE_SDK_UPDATE_SCOPE` (default `shared-host`): which upstreams that probe may read, `shared-host` for one on the host of a remote of this repository or with no host, `any-host` for any; the validator refuses any other value (installer/SPEC.md §The update notice).

`native/src/knobs/gate_sdk.rs` gains the row, `Row::scalar("GATE_SDK_UPDATE_SCOPE", "shared-host").empty_takes_default()`, and its validator arm beside the interval's, with the validator test's values.

### (4) The cases {design-bearing}

**Not yet applied** — a crate test in `native/src/emit/update_notice.rs` holds the condition: a tree with no remote and an `https://` upstream reads `NoSharedHost` under the default and passes to the lock under `any-host`; a remote on the upstream's host, spelled in the scp form against an `https://` upstream, passes; a local-path upstream passes with no remote; an unknown scope reads as `shared-host`.

installer/SPEC.md §The consumer smoke, step 8, gains a sentence: `doctor` run with `GATE_SDK_UPDATE_UPSTREAM` naming an `https://` URL on a reserved `.invalid` host must read `not checked — no remote of this repository is on` that host, and leave the update-notice cache unchanged, so the condition is held ahead of any probe.

## Producers and consumers

- **`GATE_SDK_UPDATE_SCOPE`.** Producer: the adopter's gate-sdk seam or environment, else the default (delta 3). Consumers: `Settings::resolve`, the reading's third condition, `doctor`, `init`'s statement and the arm's knob declaration (deltas 1 and 2).
- **`Reading::NoSharedHost`.** Producer: `reading` (delta 2). Consumers: `doctor`'s `latest` line and the arm's silence, which prints nothing but `Newer` (delta 2); the smoke's step 8 (delta 4).
- **The remote's host.** Producer: the crate's host reader, added by the `installer-seed-opt-out` amendment. Consumers here: the third condition (delta 1). Where this amendment lands before that one, it adds the reader with the same contract.
- **Point 2, roster-holding readers.** The notice's condition count and list, the `latest` renderings, the honest limits, `init`'s statement sentence, the knob rows in gate-sdk/SPEC.md and the crate, `KNOBS`, the maintenance page (deltas 1, 2 and 3). Roster probe: `git grep -n -i -e 'four conditions' -e 'GATE_SDK_UPDATE_UPSTREAM' -e 'once a week' -e 'leaves it on' -- ':!docs/posts'`.
- **Point 5, narrowing.** The default narrows where the check probes: a tree with no remote on the upstream's host, which probed, does not. Its red is any reader expecting a probe from such a tree. Step 8's upstream has no host, so it still probes, and the native tests set the check `off` (`grep -n 'GATE_SDK_UPDATE' native/tests/*.rs gate-sdk/gate-tests/child-locale.test.sh`), so no existing case reds.
- **Point 6, every member.** The condition ranges over every reader of the notice, the arm, bare `doctor` and `init`'s statement, each through `reading` or `Settings`, so one function decides (deltas 1 and 2). The context-kit session hook runs the arm and inherits it (context-kit/SPEC.md §The session-context hook).

## Existing sections updated

Roster probe: `git grep -n -l -i -e 'four conditions' -e 'GATE_SDK_UPDATE_UPSTREAM' -e 'once a week' -e 'leaves it on'` over the tracked tree, less `docs/posts/`.

- `installer/SPEC.md` §The update notice — the condition, its grounds, the rendering and the honest limits (deltas 1 and 2).
- `installer/SPEC.md` §init — the statement sentence (delta 2).
- `installer/SPEC.md` §The consumer smoke — step 8 (delta 4).
- `gate-sdk/SPEC.md` §Layout and configuration — the knob row (delta 3).
- `docs/maintenance.md` — the update-check sentence (delta 2).
- `native/src/emit/update_notice.rs` — the setting, the reading, `KNOBS` and the crate test (deltas 1, 2 and 4).
- `native/src/installer/doctor.rs` — the rendering (delta 2).
- `native/src/installer/init.rs` — the statement's condition (delta 2).
- `native/src/knobs/gate_sdk.rs` — the row and its validator (delta 3).
- `native/src/emit/installer_smoke/` — step 8's sentence (delta 4).
- `native/src/install.rs` — unchanged: it writes the upstream, which the scope reads. <!-- update-target-exempt: writes the upstream only -->
- `native/src/emit/installer_smoke/mod.rs` — unchanged: the scrub's local upstream has no host. <!-- update-target-exempt: a hostless upstream passes the scope -->
- `docs/installer/SPEC.md` — the generated mirror (deltas 1, 2 and 4).
- `docs/gate-sdk/SPEC.md` — the generated mirror (delta 3).
- `docs/llms-full.txt` — the generated agent index, carrying the maintenance page (delta 2).

## Retired spellings

- `all four conditions hold` — the notice's condition count (delta 1).
- `every run that leaves it on` — the honest limit's statement clause (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — `doctor`'s line names the knob, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the consumer smoke's step 8 green on its legs, and a packed install in a scratch consumer with no remote reads `not checked — no remote of this repository is on github.com` on bare `doctor` and writes no update-notice cache.
- [ ] **Entry moved** — `update-check-private-origin` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
