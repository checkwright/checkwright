# SPEC amendment: self-provisioning-doctrine

Pairs `self-provisioning-doctrine`. No doctrine rule says a tool obtains what it can before it reports, and none makes an output that measured nothing a failure. An adopter read every `--emit cache-ttl` type as `n/a` at exit 0, with no cause named, and asked for a transcript knob that was never missing; the cause was unpriced model ids in `DRIFT_KIT_PRICE_TABLE`. This amendment widens doctrine-kit's rule 39 to carry the order, makes drift-kit's cache-TTL arm its first conforming consumer, and gives the binary's unknown-`--emit` refusal the nearest form the arm's new spelling needs.

**Direction (operator, relayed as the lead's dispatch pre-ruling):** (i) a tool obtains a prerequisite it can obtain, then runs; (ii) it alerts only when the prerequisite is substantial (a consumer choice, an account, an outward or irreversible act, an unsanctioned write to a tracked file) or when its attempt fails, and the alert names the cause and the repair; (iii) an output in which every row degrades is a failure, not a report. Widen rule 39 rather than add a rule unless the bound on automatic attempts needs its own. The cache-TTL arm conforms: no model priced exits nonzero naming the ids and the repair; fetch knobs set fetch, then run, failing only if the fetch fails; partial pricing names each `n/a`'s model. Reconcile drift-kit's advisory exit 0.

**Settled here.**

- **Widened, not added.** The alert half is rule 39's own content, a refusal naming the nearest allowed form, generalized to a degrade and a failed attempt; a second rule would state it twice. The bound on automatic attempts is the complement of the substantial list: one list decides both what a tool may attempt and what it must alert on, so a separate rule would hold two copies that must agree. Its only other content, once per invocation and under a wall-clock bound, is a clause.
- **The fetch prices in memory and writes nothing.** The price table is the consumer's tracked file (`DRIFT_KIT_PRICE_TABLE` defaults into the gates directory), so a write would be the unsanctioned tracked write the rule names as substantial. The fetched rows price the run that fetched them, and `--price-refresh --write` stays the step that keeps them.
- **The arm becomes `--cache-ttl`.** A network spawn and an exit 1 each force a bare-flag `Arm::Run` spelling (gate-sdk/SPEC.md §The non-gate arm, the family rule and the fence-safe rule), so `--emit cache-ttl` retires.
- **The price-coverage arm already conforms** and takes no delta. Its unpriced ids are its measurement, not a degrade, and its `unpriced:` line names each id and its remedy, `— run --price-refresh` where the parse knob is set. Probe: drift-kit/SPEC.md §The price-coverage arm, *The remedy names the arm*.
- **The bare-`n/a` enforcement is deferred**, filed costed: `"n/a"` is a bare literal in five modules, among them the meter's pinned `cost=n/a` cell, so the gate is a format migration across arms rather than a cheap scan. Probe: `grep -rnoE '"[^"]*n/a[^"]*"' native/src | grep -v 'n/a ('`.

**What the tree does today**, each with the probe that settled it:

- Rule 39 covers refusals alone, and rule 23 unparseable input. Probe: doctrine-kit/DOCTRINE.md rules 23 and 39, read.
- `--emit cache-ttl` is an `Arm::Emit`, exits 0 on every report, prints a bare `n/a` cost and counts the `n/a` costs in a caveat that names no model. Probe: `native/src/emit/mod.rs` arm row and `cache_ttl.rs` `row()`; drift-kit/SPEC.md §The cache-TTL arm.
- An unknown `--emit <name>` naming a bare-flag member is refused without naming it. Probe: `bash gate-sdk/bin/run-gates.sh --emit price-coverage` lists the `--emit-` family and no `--price-coverage`.
- drift-kit's report exits 0 on every path, a member degrading to a visible `n/a (<reason>)` row. Probe: drift-kit/SPEC.md §The report skeleton.

## What changes

### (1) Rule 39 widened {design-bearing} {user-facing: the operator direction relayed as the lead's dispatch pre-ruling 1, the three-part order and the widening of rule 39}

**Not yet applied.** doctrine-kit/DOCTRINE.md rule 39's title and body become:

> 39. **A tool obtains what it can, and names the repair for what it cannot.** A tool missing a prerequisite it can obtain obtains it, then runs: it fetches through a command its consumer configured, builds a cache, seeds an untracked default. A prerequisite is substantial when obtaining it takes a consumer choice, an account, an outward or irreversible act no consumer configuration sanctions, or a write to a tracked file no consumer command asked for, and the tool never attempts one. The same list bounds every attempt, which runs once per invocation under a wall-clock bound, so what a tool may attempt and what it must alert on cannot disagree. A refusal, a failed attempt and a substantial prerequisite each alert: the alert says what failed and why, and names the nearest form that would pass or, where none does, who can lift it. An output in which every row degrades measured nothing and is a failure, never a report; a partial one reports, each degraded row naming its cause.
>
>     *Under agent work:* an agent meets a bare refusal by trying variants until one passes, so the repair it lands is the first that cleared the check, not the one its author meant. A degraded output at a clean exit is worse: the agent reads it as data, or hunts a cause no line names and asks for a setting that was never missing. Obtaining what it can removes the hunt, and an alert naming the repair makes the retry one step.
>
>     *Enforced by:* partly mechanism. A gate finding's `help:` remedy line is the contract. `check-gate-output` holds its presence in every member's source, and the fixture runner holds its emission by every `bad/` case ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §Output contract). Every other alert is judged at review: an exit-2 or exit-3 message, a tool guard's denial, a hook's refusal, a degraded row. So are whether an attempt stayed inside the bound and whether a named form would pass. drift-kit's cache-TTL arm is a worked instance of the order ([drift-kit/SPEC.md](../drift-kit/SPEC.md) §The cache-TTL arm).
>
>     *Stages:* spec, build

The sibling rule's citation of rule 39 by title (doctrine-kit/DOCTRINE.md, the guard-posture rule's *Enforced by:*) follows the new title.

### (2) The cache-TTL arm obtains its prices and fails when none priced {design-bearing} {user-facing: the operator direction relayed as the lead's dispatch pre-ruling 1, the cache-TTL fail-fast; the respelling is determined by gate-sdk/SPEC.md §The non-gate arm once the arm spawns a fetch}

**Not yet applied.** drift-kit/SPEC.md §The cache-TTL arm:

- Its opening sentence's spelling becomes `--cache-ttl`, and it is advisory "for what it measures": it never joins `gates.list` and writes nothing.
- After *The re-pricing at a TTL*, a paragraph:

  > **Missing prices are obtained first.** A request is **unpriced** at a TTL where no row in force on its day prices a class its re-pricing carries. Where a request is unpriced, an absent table pricing none so that every request is, and `DRIFT_KIT_PRICE_PAGE_CMD` and `DRIFT_KIT_PRICE_PARSE_CMD` are both non-empty, the arm fetches and parses the page once before it prices, as §The price-refresh arm does and under `DRIFT_KIT_PRICE_PAGE_TIMEOUT`, and reads each candidate line with the meter's row reader. The candidate for an unpriced request's model prices that model's requests for this run on every day of the window, since no table row dates it. The arm writes nothing, because the table is the consumer's tracked file: it prints `fetched prices for <id>[, <id>…] — this run only; keep them with --price-refresh --write`. **The attempt fails** where the fetch or the parser fails or outlives its bound, or a candidate line is one §The price-refresh arm refuses as priced for nothing or as a second line for its id; the refusal for a date before the latest dated row cannot arise, the candidate dating no row. An empty population attempts no fetch. The arm then prints `cache-ttl: price fetch failed: <cause>` with a `help:` line naming the repair, fixing the knob that failed or pricing the ids in the table by hand, and exits 3 before any report.

- *The output*: an `n/a` cost reads `n/a(<id>[,<id>…])`, the model ids of the requests it could not price at that TTL in first-seen order, joined with commas and no blank, so a line keeps one blank-separated field per key.
- A paragraph after *The output*:

  > **Every row unpriced is a failure.** Where at least one type has requests and every type's `5m` and `1h` costs are both `n/a`, the arm prints its head line, then `cache-ttl: no type priced — unpriced: <id>[, <id>…] in <table>` in place of the type lines, and a `help:` line naming the repair: with no table, copying the kit's `templates/price-table.tsv` to `<table>` and filling those ids' rows; with a table and both fetch knobs set, pricing the ids the page does not list by hand or extending `DRIFT_KIT_PRICE_PARSE_CMD`; with a table and either fetch knob empty, pricing the ids in `<table>` or setting both knobs (§The price-refresh arm). It exits 1. An empty population is a report and exits 0.

- *Exit* is rewritten: an `Arm::Run` spelled `--cache-ttl`, since it spawns a consumer's fetch and its exit 1 carries meaning beyond the `--emit-` collapse (gate-sdk/SPEC.md §The non-gate arm). 0 on any report a priced row or an empty population makes, and on the missing-sessions-directory line, where no row exists to degrade, 1 when every row is unpriced, 2 on any operand or a knob outside its shape, 3 on a transcript or definition it cannot read and on a failed attempt. It spawns `git` for the stamps' history and, during an attempt, the two fetch knobs' commands. Its knob roster gains `DRIFT_KIT_PRICE_PAGE_CMD`, `DRIFT_KIT_PRICE_PARSE_CMD` and `DRIFT_KIT_PRICE_PAGE_TIMEOUT`.
- *Honest limits* gain: a fetched price prices every day of the window at today's price, so a price that moved inside the window misprices the days before the move.

`native/src/emit/cache_ttl.rs` implements it, reusing `price_coverage::spawn_knob` and the refresh arm's fetch-and-parse path; `native/src/emit/mod.rs` moves its row to `Arm::Run` as `--cache-ttl` and adds it to the `no_network_spawning_arm_is_fence_safe` roster.

### (3) The report's exit-0 reconciled {design-bearing} {user-facing: the operator direction relayed as the lead's dispatch pre-ruling 1, reconcile drift-kit's advisory exit 0}

**Not yet applied.** drift-kit/SPEC.md §The report skeleton's degrade-discipline sentence is rewritten:

> Degrade discipline: a member that fails or produces nothing yields a visible `<name>  n/a (plugin failed)` row in the lead section — fail-visible, not fail-closed, because a silently vanishing KPI is itself drift. A member whose *surface* is missing degrades to `n/a (<reason>)` in its own value, not by dying. Advisory means a measured value never fails: a level, a trend or a coverage gap is a report. A degrade is no measurement, so an output whose every row degrades is a failure (doctrine-kit/DOCTRINE.md, *A tool obtains what it can, and names the repair for what it cannot*). §The cache-TTL arm exits 1 on it. The report and the kit's other arms still exit 0 there.

The opening paragraph's "Advisory by construction: the report never fails a session" stays, the report being one of the arms that still exits 0.

### (4) The unknown-`--emit` refusal names a bare-flag member {mechanical} {user-facing: doctrine-kit/DOCTRINE.md rule 39, the alert names the repair}

**Not yet applied.** gate-sdk/SPEC.md §The non-gate arm's `no_such_arm` paragraph gains, after its printed-family sentence: where `--<name>` is an `Arm::Run` member, the refusal carries a `help:` line before the family line, naming it, `--<name> is an arm spelled without --emit`, so a spelling that moved off the family, or never joined it, is one step from the form that runs. A crate unit test in `native/src/emit/mod.rs` holds it for `--emit price-coverage`.

### (5) The spawn and network rosters {mechanical}

**Not yet applied.** gate-sdk/SPEC.md §The non-gate arm: the network-spawner sentence gains `--cache-ttl` (a consumer's `DRIFT_KIT_PRICE_PAGE_CMD` and `DRIFT_KIT_PRICE_PARSE_CMD`, during an attempt), the roster of members forced out of the `--emit-` family, each by the distinction it carries, gains `--cache-ttl` (1 on an all-unpriced report beside 3 on a failed attempt), and the *Changeable by a consumer's drift or delegation knob* bullet gains `--cache-ttl` spawning `git` for the stamps' history and, during an attempt, whatever those two knobs name.

### (6) The fixtures and the smoke {mechanical}

**Not yet applied.** drift-kit/smoke/install.sh's cache-TTL block calls `--cache-ttl` and adds three cases over its fixture sessions: a table pricing none of the fixture's models exits 1 printing `no type priced` with the ids; a table pricing one of two models prints that model's costs and `n/a(<id>)` for the other; and with both fetch knobs naming a scripted page and parser, an absent model is priced for the run, the `fetched prices for` line prints and the table is byte-identical after. A fetch knob naming a command that exits non-zero exits 3. `cache_ttl.rs` unit tests pin the cell and the all-unpriced verdict.

## Producers and consumers

- **Rule 39's widened text.** Producer: the doctrine file. Consumers: `--emit stage-rules`, which prints the rule's pointer by its `*Stages:*` trailer (unchanged, `spec, build`), the docs mirror, and the sibling rule citing it by title. `check-doctrine-registration` reads the craft register's trailers, which keep their shape.
- **The attempt.** Producer: `--cache-ttl` where a request is unpriced or the table absent and both fetch knobs are set; this repo's drift knob file sets both, so the producer is reachable here. Consumer: the run's own pricing, by call; nothing persists. Its one line names `--price-refresh --write`, the persisting step's reader-facing name.
- **The failure exit 1 and the `help:` line.** Producer: the all-unpriced branch. Consumer: the session choosing a type's TTL (delegation-kit/SPEC.md §The context binding), which reads stdout and status. No script reads the arm's status: probe `git grep -n 'cache-ttl'` lists the README, the smoke and the knob comment as its only callers.
- **The `n/a(<id>)` cell.** Producer: `row()` in `cache_ttl.rs`. Consumers: a reader of stdout, and the smoke's pinned output. No module parses the line: probe `grep -rln cache_ttl native/src` lists `emit/mod.rs` and `emit/agent_tiers.rs`, the latter a test name alone.
- **The `no_such_arm` help line.** Producer: `normalize`'s unknown-`--emit` branch. Consumer: the adopter at the terminal.

## Existing sections updated

- `doctrine-kit/DOCTRINE.md` — rule 39's title and body, and the guard-posture rule's citation of it by title (delta 1).
- `docs/doctrine-kit/DOCTRINE.md` — the on-site mirror, regenerated by its freshness gate's printed command (delta 1).
- `docs/drift-kit/SPEC.md` — the mirror, regenerated (deltas 2 and 3).
- `docs/drift-kit/README.md` — the mirror, regenerated (delta 2).
- `docs/delegation-kit/README.md` — the mirror, regenerated (delta 2).
- `docs/gate-sdk/SPEC.md` — the mirror, regenerated (deltas 4 and 5).
- `drift-kit/SPEC.md` — §The cache-TTL arm (delta 2), §The report skeleton (delta 3), and §Layout and configuration's `DRIFT_KIT_CACHE_TTL_DAYS` and `DRIFT_KIT_AGENT_DIR` lines' arm spelling (delta 2).
- `drift-kit/SPEC.md` — §Layout and configuration's `DRIFT_KIT_PRICE_TABLE`, `DRIFT_KIT_PRICE_PAGE_CMD`, `DRIFT_KIT_PRICE_PAGE_TIMEOUT` and `DRIFT_KIT_PRICE_PARSE_CMD` lines, each of which names its readers and gains the cache-TTL arm's attempt (delta 2), and §Testing's cache-TTL bullet and the layout listing of `smoke/cache-ttl-fixture/` for the new cases (delta 6).
- `drift-kit/README.md` — the `--emit cache-ttl` usage line becomes `--cache-ttl` (delta 2).
- `drift-kit/smoke/install.sh` — the cache-TTL block (deltas 2 and 6).
- `delegation-kit/README.md` — the bind-your-tiers step's `--emit cache-ttl` citation (delta 2).
- `scripts/delegation-config.knobs` — the `spec:` comment's `--emit cache-ttl` (delta 2).
- `native/src/emit/cache_ttl.rs` — the arm's attempt, cell and verdict (delta 2).
- `native/src/emit/mod.rs` — the arm's row, the `no_such_arm` help line and the network roster test (deltas 2, 4 and 5).
- `gate-sdk/SPEC.md` — §The non-gate arm's `no_such_arm` paragraph and its spawn and network rosters (deltas 4 and 5).
- `docs/posts/2026-12-05-checkwright-v0-70-0.md` — left standing: a dated release post records the rule title that shipped then (delta 1). <!-- update-target-exempt: a dated release post records the title that shipped then -->
- `docs/posts/2026-12-12-checkwright-v0-81-0.md` — left standing: a dated release post records the spelling that shipped then (delta 2). <!-- update-target-exempt: a dated release post records the spelling that shipped then -->
- `<workflow-dir>/release-declarations.md` — a `## Behavior changes` bullet for the respelled arm, the retired `--emit cache-ttl` spelling refusing and naming `--cache-ttl`, and its exit 1, at the build that lands delta 2 (delta 2).

## Retired spellings

- `--emit cache-ttl` — the arm respelled as `--cache-ttl` (delta 2).
- `--emit-cache-ttl` — the arm table's row for the same arm (delta 2).
- `A refusal names the nearest allowed form` — rule 39's title, widened (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical text it refines; the merged spec reads as one document.
- [ ] **Amendment deleted** — this file removed on merge; none remain at the repo root (`ls SPEC-*.md`).
- [ ] **Removals propagated** — every retired spelling above declared, and `check-amendment-retired-spelling` green over the tracked tree.
- [ ] **Gaps filed** — cross-component gaps found during the work filed as debt (a build-time causal gap is resolved that session).
- [ ] **Entry moved** — `self-provisioning-doctrine` moves to Done before the drain stage, once the battery, drift-kit's smoke and the crate tests are green.
