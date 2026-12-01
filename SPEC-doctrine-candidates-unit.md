# SPEC amendment: doctrine-candidates-unit

Pairs `doctrine-candidates-unit`. This lands the twelve accepted doctrine candidates, counted with the merged pair as one, as one unit in `doctrine-kit/DOCTRINE.md`. Two candidates merge into one rule, giving six new craft rules. One clause folds into an existing craft rule, and one extension lands on another. There are three extensions to methodology rules and one new methodology rule, *Adopt, then feed back*. The new methodology rule absorbs this repo's resident Existing-tool-first line in `CLAUDE.md`, which retires in the same commit the digest bullet lands in, so the resident surface stays flat. Rules are placed and cited by title. The merged file's numbering is derived from the order, and no surface cites a number.

**What the tree does today**, each bullet with the probe that settled it:

- `DOCTRINE.md` is unchanged since v0.63.0, so the candidates' v0.63.0 rule numbers resolve against the file as it stands (`git diff --stat v0.63.0 -- doctrine-kit/DOCTRINE.md`, empty). They resolve to:
  - rule 2, *Enforcement-first*;
  - rule 12, *Probe-before-assertion*;
  - rule 13, *Policy-as-choice*;
  - rule 16, *Test from the real consumer's runtime*;
  - rule 26, *An assertion reports the size of the set it ranged over*;
  - rule 27, *A third-party tool's behavior is a configuration question first*.
- No live tracked surface cites a doctrine rule by number. Only released posts do, and they are history (`git grep -n -i -E 'rule [0-9]+'`, read; the one live hit, `.workflow/audit-roster.txt`'s citation of rule 1, names a rule the insertions do not renumber).
- The methodology digest is derived from each rule's `*Digest:*` trailer, and every craft rule carries exactly one `*Stages:*` trailer. `check-doctrine-registration` holds the agent file's digest in lockstep by name and by text (doctrine-kit/SPEC.md §install-doctrine; §check-doctrine-registration, assertions B to F).
- `init` rewrites the doctrine block on every run, so an adopter's digest regenerates when it re-runs `init` at a new version (installer/SPEC.md, *A declined seed*).
- `CLAUDE.md` carries the resident Existing-tool-first line under Housekeeping, and `.claude/commands/lead.md`'s ruling-config paragraph cites it as "CLAUDE.md §Housekeeping's Existing-tool-first check" (`git grep -n 'Existing-tool-first' -- ':!docs/posts'`).

## What changes

### (1) Three methodology extensions {design-bearing} {user-facing: the entry's adopter ask as the lead relayed it, 2026-12-01 — extensions of Enforcement-first, Probe-before-assertion and Policy-as-choice that may move digests}

**Not yet applied** — three rule bodies gain a clause each:

- **Enforcement-first**, after its first sentence:

  > A false alarm and a tool failure are findings too, and each closes with its prevention and a sweep of its siblings.

- **Probe-before-assertion**, in its second paragraph, after the sentence binding a relayed claim:

  > A claim a peer session or a subagent makes about your own area is such a premise: probe it before you reply to it or file it, and never take it as evidence.

- **Policy-as-choice**, at the end of its first paragraph:

  > One consumer's need becomes a config key with a generic default, never a branch on a consumer's identity: the mechanism that keeps the identity out of a kit is [gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §The provenance seam.

**No digest moves.** Each extension widens a term its digest already names. Enforcement-first's digest names the fix, and a false alarm's fix is one. Probe-before-assertion's names a claim *relayed*. Policy-as-choice's names a calibration that is *never its author's one choice*. A digest edit would rewrite every consumer's resident bullet for a widening the bullet already covers.

### (2) The new methodology rule {design-bearing} {user-facing: the entry's adopter ask as the lead relayed it, 2026-12-01 — adopt-then-feed-back, a pointer from the third-party-tool craft rule, and the absorption of the resident Existing-tool-first line keeping its whole substance}

**Not yet applied** — a rule is inserted after *Policy-as-choice* and before *Absence statements*:

> **Adopt, then feed back.** A capability a product you rely on already owns is adopted from it, never rebuilt beside it.
>
> - **The search order.** A new need is checked first against the infrastructure already run: the version control and its hosting, CI, the test runners, and the OS service and container layers. It is then checked against the tools already adopted, each asked of its owner, naming what was checked.
> - **A fit is used**, and changed only by negotiation with its owner. A request to do another owner's job is routed to that owner. Building is decided, and its owner named, only where nothing fits.
> - **A gap goes back to the owner.** A gap or defect found in an adopted capability goes to its owner as a need, a data-free repro and the wanted outcome.
> - **A stopgap carries its retirement trigger.** Until the owner's fix lands, the gap is worked around only as a filed stopgap naming the event that retires it. When the owner's feature lands, the adopter retires its own rules and code that stood in for it.
>
> *A third-party tool's behavior is a configuration question first* asks what a tool can be configured to do. This rule asks who owns the capability.
>
> *Under agent work:* the owner's product is outside the context an agent works in, so the capability it needs looks unbuilt and the tree it can see looks like the place to build it. A gap met in an adopted tool is cheaper to patch around in-tree than to report. So the patch accretes, the owner never learns of the gap, and the stopgap outlives the fix that would have retired it.
>
> *Enforced by:* judgment. Whether a session searched before building, or reported before patching, leaves nothing in the tree to read. The filed stopgap is the readable residue: a gap-capture surface holding the workaround with its retirement trigger (lifecycle-kit/SPEC.md §The committed gap inbox).
>
> *Digest:* adopt what a relied-on product owns, searched infrastructure-first and asked of its owner; send its gaps to that owner with a data-free repro; a stopgap carries its retirement trigger.

*A third-party tool's behavior is a configuration question first* gains the pointer as its closing sentence: "Who owns the capability is *Adopt, then feed back*'s question, and this rule's is what the tool can be configured to do." The relation is stated once in each body, from that body's side.

**The absorption keeps the whole substance of the retiring line.** The line's elements map to the rule as follows:

- the order, infrastructure already run and then the tools already adopted → the search-order bullet;
- asking the owner while naming what was checked → the search-order bullet;
- using a fit, and changing it by negotiation → the fit bullet;
- building only where none fits → the fit bullet;
- routing another owner's job to that owner → the fit bullet.

The line's instances, this repo's kits and an adopter's engine, are this repo's tools already adopted, and the rule names that class. The digest bullet the installer derives replaces the retired line in `CLAUDE.md`'s marker block.

### (3) The new craft rules {design-bearing} {user-facing: the entry's adopter ask as the lead relayed it, 2026-12-01 — the accepted candidates as craft rules behind the link with *Stages:* trailers}

**Not yet applied** — six rules are inserted into `## Engineering-craft rules`, each beside its kin. Each carries the four parts a rule body owes (doctrine-kit/SPEC.md §The doctrine deliverable).

**After *Inspectable-run discipline*:**

> **Wait on progress, bounded by its subject.** A test or a waiter waits on observable progress, such as a fifo, a file, an event or a child's output, and never on a sleep or on elapsed time. Every waiter is bounded by a timeout and by its subject's liveness, such as a pid or the watched path's directory. It never waits only for a file to appear. *Under agent work:* a sleep is the shortest wait to write. The one that passes on the author's machine flakes on a loaded runner and wastes its margin on an idle one, and a wait on a file alone hangs once its producer dies without writing it. *Enforced by:* in an agent's own shell, guard-kit's rules `bare_sleep` and `wait_no_producer` refuse a bare foreground sleep and a backgrounded wait with no recorded producer ([guard-kit/SPEC.md](../guard-kit/SPEC.md) §The generic ruleset). A test's waits are convention, read at review.
>
> *Stages:* build, validate

**After *Config edits are merges, not rewrites*, in this order:**

> **Parse at the boundary.** A value crossing a boundary, such as config, a file format, argv or a stored record, is parsed against a declared grammar where it enters. Free text lives only in a field named for it. Which grammars a project declares is its own calibration. *Under agent work:* an agent passes a value on as a string because the next call accepts one. The malformed value then surfaces layers later as a wrong result, rather than as a refusal at the edge where its source was still known. *Enforced by:* convention. The kits' own instance is the knob file, every line parsed against its grammar where it is read and the rest refused ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §The knob file).
>
> *Stages:* spec, build

> **Unparseable input is a tool error.** Input a tool cannot parse is a tool error, never a silent skip or retry. Every parser carries malformed-input cases. *Under agent work:* a skip keeps the run green, so it is the easy path for an agent that wants the battery to pass. A silently skipped record also makes an assertion range over a smaller set than its count claims. *Enforced by:* for a gate, the fail-closed contract, which holds unreadable or unparseable input to its own non-finding exit ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §The gate model). A parser outside a gate is convention.
>
> *Stages:* build, validate

> **Non-additive change ships its migration.** A non-additive change to a format or interface a consumer holds is declared, and it ships its migration, tested on a copy and never on live state. Additive is the default. The migration note's step roster is the adopter's calibration. *Under agent work:* an agent changes a format in the tree it holds and every reader there moves with it, so the change reads as complete. The consumer's stored records and scripts are outside its view, and they break at their next read. *Enforced by:* convention. The kits' instances are the run document's versioned contract ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §run-gates) and the knob file's refusal of a retired configuration file, naming its migration ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §The knob file).
>
> *Stages:* spec, build, close

**After *An assertion reports the size of the set it ranged over*:**

> **A test that cannot fail is no test.** Every rule's test carries a planted case, a mutant or a bad fixture, that turns it red at the rule's own named assertion. A control counts only once it has been witnessed red. *Under agent work:* an agent writes a test and watches it pass in one motion. A test that passes for any input reads exactly like one that holds, and a red at some other point, such as a setup failure or a missing file, witnesses the harness and not the rule. *Enforced by:* the `good/`+`bad/` fixture pair every gate owes, whose `bad/` case is that gate's planted case ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §The gate model). Also the declared test controls, which witness a recorded test failing under the defect it names ([evidence-kit/SPEC.md](../evidence-kit/SPEC.md) §Test controls). Whether a red landed at the rule's own assertion is judgment.
>
> *Stages:* build, validate

**After *Rehearse the published front door from a clean seat*:**

> **Name the revert signal first.** A process change names its baseline and its revert signal before it lands. The fuller measurement form, a target, a guard metric, a review date and a threshold, is the adopter's calibration. *Under agent work:* the session that lands a process change judges it afterwards from the same context that chose it, so with no baseline named beforehand every outcome reads as the change working. *Enforced by:* convention. Whether the signal was named before the change landed is a session act, and scope, where a process change is chosen, is where it is written.
>
> *Stages:* scope

### (4) The fold and the extension {design-bearing}

**Not yet applied** — two existing craft rules gain one clause each.

- *Test from the real consumer's runtime* takes the folded clause as its second sentence: "A new check runs on every existing format of its input before it lands."
- *An assertion reports the size of the set it ranged over* takes the extension after its corollary sentence: "A failed, killed or empty run is reported as such and never read as a result. A zero-work run, such as a build served from cache in under a second, is the empty case."

The extended rule's `*Stages:*` trailer already names validate, so it is unchanged.

### (5) The lockstep and the retired line {mechanical} {user-facing: as delta 2 — the resident line's absorption; an adopter's digest moves at its next init run}

**Not yet applied** — in the commit that lands deltas 1 to 4, three things happen.

- `bash gate-sdk/bin/run-gates.sh --install-doctrine` regenerates `CLAUDE.md`'s marker block, so the new bullet is derived and assertions B, C, E and F hold.
- The `CLAUDE.md` Housekeeping line `**Existing-tool-first (any session):**` is deleted, and `.claude/commands/lead.md`'s citation of it ("runs CLAUDE.md §Housekeeping's Existing-tool-first check") retargets to doctrine-kit/DOCTRINE.md §Adopt, then feed back, which absorbs it.
- The generated doctrine mirror is regenerated.

An adopter's digest moves at its next `init` run, which rewrites the block. A vendoring adopter that has not re-run it reds assertion B with the install remedy. That is the upgrade path the kit already advertises. The change is additive, so it owes no migration beyond that run.

## Producers and consumers

- **The new rule bodies and trailers.** Producer: `DOCTRINE.md` (deltas 1 to 4). Consumers:
  - the installer's digest derivation (§install-doctrine);
  - `check-doctrine-registration`, whose assertions D and E hold each new rule to exactly one trailer;
  - `--emit stage-rules`, which routes each new craft rule to its stages;
  - the generated site mirror.
- **The resident bullet.** Producer: `--install-doctrine` (delta 5). Consumer: every session reading `CLAUDE.md`.
- **Point 2, roster-holding readers.** The surfaces naming doctrine rules or the retired line (all deltas). Roster probe: `git grep -n -e 'Existing-tool-first' -e 'configuration question first' -- ':!docs/posts'`.
- **Point 5, narrowing.** None: every change adds a rule or widens a statement.
- **Point 6, every member.** All twelve candidates land:
  - the six new craft rules, one of them the merged pair of candidates;
  - the fold;
  - the extension of rule 26 at v0.63.0;
  - the three methodology extensions;
  - the new methodology rule.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `doctrine-kit/DOCTRINE.md` — the extensions, the new rules, the fold and the pointer (deltas 1 to 4).
- `CLAUDE.md` — the regenerated digest block and the retired Housekeeping line (delta 5).
- `.claude/commands/lead.md` — the ruling-config paragraph's citation of the retired line, retargeted to *Adopt, then feed back* (delta 5).
- `docs/doctrine-kit/DOCTRINE.md` — the generated mirror (delta 5).
- `doctrine-kit/SPEC.md` — unchanged: it owns the mechanism, and no rule statement lives there. <!-- update-target-exempt: the deliverable's mechanism is unchanged -->

## Retired spellings

- `**Existing-tool-first (any session):**` — the resident line, absorbed by *Adopt, then feed back* (deltas 2 and 5).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — each new rule's statement carries no attestation narrative.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — `--emit stage-rules` for each of scope, spec, build, validate and close lists every new craft rule its trailer names, and the battery is green over the regenerated digest.
- [ ] **Entry moved** — `doctrine-candidates-unit` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
