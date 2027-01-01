# drift-kit

Drift reporting for coding-agent sessions. Gates block what a single diff makes mechanically decidable; **drift is what accumulates between commits** — a backlog ages, an always-loaded surface swells, friction recurs, and every stateless session looks fine because none of them ever sees the slope. drift-kit is that trend surface: an advisory `--emit drift-report` arm that collates pluggable KPIs from the other kits' governed surfaces, groups them under honest weight labels (**lead** — act before drift compounds; **lag** — undercounts by construction), and emits a one-line trend summary the session-start hook injects, so every session opens seeing the slope it cannot otherwise see.

Advisory by construction: the report exits 0, never fails a session, and reads **trend, not level** — a KPI's absolute value is noise; its direction across sessions is the signal. A measure you bind to a target is the exception: its level is read against that target at a review, and the review asks for a decision, never for a value. See [SPEC.md](SPEC.md) for the report frame, the plugin contract, the measure review, the bundled KPI set, and the knowledge-friction loop.

This file ships in the installer payload; what that payload withholds, and where this page's `SPEC.md` links then resolve, is [gate-sdk/SPEC.md §Consumer payload](../gate-sdk/SPEC.md#consumer-payload).

drift-kit registers one gate, `check-drift-clauses`, which holds the capture bullet its adopt arm installs. Every other surface is a set of advisory `--emit` arms and a KPI registry. It follows gate-sdk's resolution and smoke conventions.

## Install

Procedure: steps

Vendor the kit beside [gate-sdk](../gate-sdk/) or elsewhere [with the kit set declared](../gate-sdk/README.md#quick-start), then:

1. Copy the registry and config into your gates dir (default `scripts/`):

   ```bash
   cp drift-kit/templates/kpis.list       scripts/kpis.list
   cp drift-kit/templates/drift-config.knobs scripts/drift-config.knobs   # optional
   ```

   Prune `scripts/kpis.list` to the KPIs whose surfaces your repo has; each bundled KPI degrades to a visible `n/a` row when its surface is absent, so an over-broad registry is safe but noisy.

2. Wire the trend line — point context-kit's session-context hook at the report by setting `CONTEXT_KIT_DRIFT_REPORT` to the arm name `drift-report` in your context-kit knob file. The hook runs the arm with `--trend` and prints one line; left unset, the line is silently skipped.

Configuration follows the established kit pattern — override any knob in `drift-config.knobs` (registry path, extra KPI dirs, the queue/log/timings surfaces, the metric dir holding the persistent trend logs, the Done/Deferred section headings); defaults are this repo's layout. Keep the metric dir (`DRIFT_KIT_METRIC_DIR`; [drift-kit/SPEC.md §Layout and configuration](SPEC.md#layout-and-configuration) owns the default) gitignored — its trend samples carry account and session identifiers.

### The knowledge-friction loop (optional)

`kpi-knowledge-friction` measures re-derivations a session had to make because no doc owned the fact ([drift-kit/SPEC.md §The knowledge-friction loop](SPEC.md#the-knowledge-friction-loop)). It shows `n/a` until you install the capture half:

1. Name your always-loaded instructions file in one `DRIFT_KIT_CLAUSE_TARGETS[] = <path>` element of your drift config, register `check-drift-clauses` in your `gates.list`, and run the gate binary `GATE_SDK_NATIVE_BIN` names with `--install-drift`. It writes the capture bullet as a marked block, the log path rendered from `DRIFT_KIT_KNOWLEDGE_LOG`, and a re-run refreshes it. That bullet is the loop's only hook, so earn its cost by the log actually filling. The bullet names the `--emit kfric [--] "<fact>" "<surface>"` arm, which stamps the grammar prompt-free: both fields are required non-empty in that order, `--` files one beginning with a dash, and a refusal, `--help` included, prints the usage at exit 2. Raw append stays legal. Run `--install-drift --remove` before removing the kit, since `uninstall` leaves the block ([drift-kit/SPEC.md §install-drift](SPEC.md#install-drift)).

   <!-- gate-roster:begin -->
   ```
   check-drift-clauses   # every capture-bullet block in a declared target holds its rendering or a trim with a reason
   ```
   <!-- gate-roster:end -->
2. Gitignore the log (per-iteration scratch) and its drain companions (`.workflow/*.drain`, `.workflow/*.drain.part`), and splice `templates/close-knowledge.md` into your close skill so each entry is re-verified, becomes the tiering edit or the correction that outcome selects, and the drained log is removed — its reclaim path.

## Use

Run these arms with the gate binary `GATE_SDK_NATIVE_BIN` names, where `init` places it. In PowerShell, spell each line `./scripts/checkwright-gates <arm>` at the repository root, with `.exe` on native Windows:

```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --emit drift-report          # full report: lead/lag rows under the honesty labels
"$gates" --emit drift-report --trend  # one compact line (fragments joined with ·)
"$gates" --emit trajectory   # governed-trajectory table (one row per closed iteration)
"$gates" --emit queue-flow [<n>]  # design-pending pool filed/drained per trailing iteration, plus mean-filed
"$gates" --emit iteration-cost [<n>]  # each trailing iteration's fixed and per-unit spend, plus the break-even unit count
"$gates" --emit kpi-review [--record]  # each measure bound to a target: its reading, whether a decision is due, and the last one; --record writes the iteration's line
"$gates" --emit kpi-decide [--] <name> <type> "<why>" [<ref>]  # record the decision a review ends in: changed, reverted, fault, none or retired
"$gates" --emit overhead-meter   # governance-vs-task byte proxy for this session's transcript (a delegated session passes its transcript or stamp id)
"$gates" --emit stage-economics  # real spend by stage × model × iteration (stamps ⋈ transcripts ⋈ price table)
"$gates" --emit stage-economics --sessions [--since <date>] [--until <date>]  # the top-level sessions priced by session and model with a total, no stamp needed
"$gates" --emit statistics [<n>]  # the per-iteration figures charted into one local HTML view
"$gates" --emit manual-ops [iteration]  # the shell shapes and hand-edited paths an iteration's sessions repeated, ranked as tooling candidates
"$gates" --emit manual-ops --session <id> [--since <date>]  # the same ranking over one session you name and its agents, or over one transcript by its path; logged nowhere
"$gates" --emit compaction-census [--all]  # each compaction a session and its agents recorded: trigger, context before and after, the summary's length, the wait and the turns after it (or pass a transcript path or a session8)
"$gates" --emit compaction-census --split <date>[,<date>...]  # the compaction log's medians before and from each date: summary length, context after, wait
"$gates" --emit failure-census [--all]     # per tool call: refusals, errors and corrections by context size and before or after a compaction
"$gates" --emit failure-census --boundary --all     # the first calls after each compaction and each clear: the context they start at, the calls before the first work, and what failed
"$gates" --emit typed-turns [--since <date>] [--all]  # where each turn a person typed stands in a transcript, and what was not counted, by the harness's own mark; never what a turn says
"$gates" --task-economics [--manual-ops <task>]  # spend per task key × model, keyed by your own command instead of stamps
"$gates" --task-economics --item-limits [--consult]  # which work items are past the spend or failed-round limit you set; --consult files each once, or hands it to your command
"$gates" --cache-ttl       # each dispatched agent type's spend re-priced at both prompt-cache TTLs, the cheaper suggested
"$gates" --price-coverage  # which running model ids the price table cannot price; with a page command set, whether the pricing page moved
"$gates" --price-refresh   # with a parse command set, the rows a moved page changes, appended under --write: dated for a model the table holds, open for its first row
"$gates" --emit file-install [--author] [--] <kind> <field>...  # record one observed install, held proof, red or check-in (four kinds, four arities); --author files the author seat's own
"$gates" --emit install-evidence  # the aggregate-only projection over that record, for a consumer to pin behind a freshness gate
"$gates" --selection-probe [<agent>...]  # ask the coding agents you bind, cold, each prompt you bind, and record whether an answer names your subject
"$gates" --emit reader-run <corpus-dir> <reader>...  # per docs reader, its calls outside the corpus and the words it read, by transcript path or session8 (a - for the corpus where the reader may open nothing)
```

To weigh a docs edit by whether fresh readers answer from the page, follow [`templates/docs-reader.md`](templates/docs-reader.md), the docs reader measure ([drift-kit/SPEC.md §The docs reader measure](SPEC.md#the-docs-reader-measure)). You bind the pages, the questions and the agent class, and run it by hand.

`--selection-probe` is the agent-selection probe ([drift-kit/SPEC.md §The agent-selection probe](SPEC.md#the-agent-selection-probe)): it runs each agent's argv from a fresh empty directory outside any repository with a prompt appended, and records one `named`, `unnamed`, `failed` or `timed-out` line per agent and prompt in a private record under your metric dir (`DRIFT_KIT_SELECTION_RECORD`), keeping each answer beside it (`DRIFT_KIT_SELECTION_ANSWERS_DIR`). It is off until you bind `DRIFT_KIT_SELECTION_AGENTS`, `DRIFT_KIT_SELECTION_PROMPTS` and `DRIFT_KIT_SELECTION_SUBJECT`; `DRIFT_KIT_SELECTION_TIMEOUT` bounds each call. Run it by hand only: each run spends on every bound agent's account.

`--emit overhead-meter` is the overhead meter ([drift-kit/SPEC.md §The overhead meter](SPEC.md#the-overhead-meter)): a byte-proxy over a session transcript that reports what fraction of the volume was governance versus task work, logging one line per session for `kpi-overhead` — the methodology's own cost, measured so efficiency claims cut both ways. Advisory and content-free: it emits counts only, never transcript text.

`--emit compaction-census` is the compaction census ([drift-kit/SPEC.md §The compaction census](SPEC.md#the-compaction-census)): it logs one line per compaction a transcript recorded, its trigger, the context before and after it, the length of its summary, how long it waited and how many turns followed, into `DRIFT_KIT_COMPACTION_LOG` under your metric dir, so a compaction rule, or a request for shorter summaries, is argued from counts. Run it at close beside the overhead meter. After a change to what your summaries keep, `--split <date>` prints the medians before and from that day. Advisory and content-free.

`--emit typed-turns` is the typed-turn census ([drift-kit/SPEC.md §The typed-turn census](SPEC.md#the-typed-turn-census)): it prints the session, the agent, the time and the line of each turn your harness marks as a person's, then counts the records it did not count and why. A transcript your harness left unmarked prints `-` and not 0. It prints no text under any flag, and logs nothing.

The `trajectory` emit arm is the published-evidence extractor ([drift-kit/SPEC.md §The published-evidence extractor](SPEC.md#the-published-evidence-extractor)): a pure function of committed git history that emits one row per closed iteration — stages run, commit shape, amendment latency, validate attestations, gate-roster growth — for a consumer to pin behind a freshness gate.

`--emit queue-flow` is the queue-flow arm ([drift-kit/SPEC.md §The queue-flow arm](SPEC.md#the-queue-flow-arm)): `kpi-queue-net-delta`'s filed and drained counts over each of the trailing closed iterations, and their mean inflow, the figure a scope session weighs a unit set against.

`--emit iteration-cost` is the iteration-cost arm ([drift-kit/SPEC.md §The iteration-cost arm](SPEC.md#the-iteration-cost-arm)): over the same windows, it splits each iteration's stage-economics rows into the spend that scales with its units (the stages `DRIFT_KIT_UNIT_STAGES` names) and the spend it pays whatever its size. It prints their means and the break-even unit count, the figures a scope session sizes a unit set against.

`--emit kpi-review` and `--emit kpi-decide` are the measure review ([drift-kit/SPEC.md §The measure review](SPEC.md#the-measure-review)), off until you bind a measure. A row of `DRIFT_KIT_KPI_TARGETS` gives one its objective, baseline, target, revert line and the number of new events that makes a review due. A due review ends in one recorded decision in `DRIFT_KIT_KPI_DECISIONS`, a tracked file, and "no change" is refused past the revert line. `DRIFT_KIT_KPI_IDLE_LIMIT` also closes it after that many in a row. To hold the iteration boundary until the review is recorded, list the decisions file in lifecycle-kit's `LIFECYCLE_KIT_BOUNDARY_REQUIRE`. Which bundled measures list events is stated in [drift-kit/SPEC.md §Bundled KPIs](SPEC.md#bundled-kpis); a series file does too, and so does a plugin of yours that answers `--review`.

`--emit stage-economics` is the stage-economics meter ([drift-kit/SPEC.md §The stage-economics meter](SPEC.md#the-stage-economics-meter)): it prices real spend by lifecycle stage × model × iteration by joining WORKFLOW-STATE stamps to their session transcripts to a consumer-supplied price table, keeping the cache-read burn lever visible close-over-close. Copy `templates/price-table.tsv` beside your gates dir and fill your model roster (the roster is consumer config, never a kit literal — the provenance seam); absent it, cost degrades to `n/a` and tokens still report. In a tree with no stamps, `--sessions` prices each top-level session by model instead, over the UTC days `--since` and `--until` bound, and writes nothing. The `/economics` skill (`templates/economics.md`, materialized in your agent-skill directory) chains overhead-meter → stage-economics → manual-ops into one post-iteration cost narrative and renders the statistics view — a reporting ritual the close skill may invoke, not a lifecycle stage and not a gate. If your decisions read the log, run the meter at your terminal stage — its rows are dated by their stamps, so a re-run at every close re-dates nothing — and `kpi-stage-economics-lag` shows how many closes have gone unpriced when that feed is skipped.

`--emit statistics` is the statistics view ([drift-kit/SPEC.md §The statistics view](SPEC.md#the-statistics-view)): the per-iteration figures the arms above report as tables — spend and cache-read by stage band and by model from the stage-economics log, the fixed cost's share of spend from that log over the queue-flow windows, governance share from the overhead log, and commit shape, amendments, validate, gate roster, queue flow, the always-loaded surface and the oldest deferred entry's age from committed history — charted over the closed iterations into one self-contained HTML file with no script. It is written under your metric dir (`DRIFT_KIT_STATISTICS_FILE`) and stays there: it carries your spend, so it is local and uncommitted, and it carries no freshness gate. A figure whose input is missing prints `n/a` with its reason and the rest still chart.

`--emit manual-ops` is the manual-operation meter ([drift-kit/SPEC.md §The manual-operation meter](SPEC.md#the-manual-operation-meter)): over the transcripts the stage-economics meter attributes to an iteration, it ranks the shell shapes and repository paths edited by hand, with how many iterations each has ranked in, so the close can see where a tool would remove work. If you key your work some other way, `--session` ranks one session you name, or one transcript file. Set `DRIFT_KIT_MANUAL_OPS_IGNORE` to the shapes you count as ordinary work. Advisory: it prints keys and counts, never a whole command, though a shell key can carry an argument word of one.

`--task-economics` is the task join ([drift-kit/SPEC.md §The task-economics arm](SPEC.md#the-task-economics-arm)): for a consumer that keeps no lifecycle stamps, it prices dispatched agents by the task keys your `DRIFT_KIT_TASK_KEY_CMD` prints, one `<agent-id> <key>` line each, folding each agent's children into its row, into a log of its own. A row says how much of its cache write was content the cache had held and lost (`cwre=`) and how much followed a compaction (`cwcp=`), so you can tell it from content written for the first time. `--manual-ops <task>` also ranks that task's hand operations. If your task store already records tokens per task, set `DRIFT_KIT_TASK_USAGE_CMD` instead and the arm logs your figures rather than measuring them again. It is off until you set one of the two. `--item-limits` ([§The item limits](SPEC.md#the-item-limits)) says which work items cost more or failed more rounds than you allowed, by one limit for all or by the class of work your tracker prints, and `--consult` also files each breach for you to decide on, or hands it to your own store through `DRIFT_KIT_ITEM_BREACH_CMD`. It blocks nothing, and it is off until you bind a limit in `DRIFT_KIT_ITEM_LIMITS`.

`--emit file-install` and `--emit install-evidence` are the two halves of the install-observation channel ([drift-kit/SPEC.md §The install-observation record](SPEC.md#the-install-observation-record) and [§The install-evidence projection](SPEC.md#the-install-evidence-projection)): the first appends one dated line per install, per held proof on that install, per red a non-author hit, and per retention check-in to a private, gitignored record under your metric dir (`--author` files an install you or someone acting for you ran into a separate record the projection never reads, so author evidence never reaches a published figure); the second emits an aggregate-only markdown table set over it — every figure with its denominator, no row keyed to a single install, and `<id>`, `<profile>` and `<floor>` never published. The field set is fixed before the first observation on purpose: a red nobody wrote down was never observed, so the evidence cannot be collected retrospectively. Closed-set fields are enforced at capture, so the arm's refusals are the whole observation protocol.

A KPI plugin is `kpi-<name>.sh`, or `kpi-<name>.ps1` started by the PowerShell host `GATE_SDK_POWERSHELL` names, resolved through `kpis.list` against your KPI dirs, then each vendored kit's `kpis/`, then the binary's built-in members — three tiers, consumer-first. Add your own by dropping a plugin in your gates dir and naming it in the registry; on native Windows, write it in PowerShell. A series an outside tool keeps joins as data instead: a `kpi-<name>.series` file in a KPI dir, named in the registry, its grammar in [drift-kit/SPEC.md §The external series form](SPEC.md#the-external-series-form). Shadow a bundled one with a same-named file. A `.sh` plugin is executed directly, and either kind reads the exported `DRIFT_KIT_*` environment, both unchanged by the bundled set moving in-crate. The bundled set ([drift-kit/SPEC.md §Bundled KPIs](SPEC.md#bundled-kpis)) carries, as lead KPIs, `kpi-task-split`, `kpi-queue-net-delta`, `kpi-gate-backlog`, `kpi-amendment-age`, `kpi-deferred-age`, `kpi-deprecated-surface`, `kpi-prompt-friction`, `kpi-always-loaded`, `kpi-settings-local`, `kpi-gate-runtime`, `kpi-overhead`, `kpi-price-table-age`, `kpi-stage-economics-lag` and `kpi-iteration-cost`; and as lag KPIs, `kpi-knowledge-friction` (fed by the loop below) and `kpi-incident-recurrence` (fed by the queue's `[recurrence:]` tags).

## Test

Run this arm the same way, from a source clone or a hand-vendored copy: it installs each kit from its `smoke/` (gate-sdk/SPEC.md §Consumer payload).

```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --run-consumer-smoke drift-kit   # report contract: sections, per-KPI rows, degradation, one-line --trend
"$gates" --run-gate-tests drift-kit/gate-tests drift-kit/checks  # the parity gate's fixture pair
```

## License

Licensed under Apache-2.0, with the text in `LICENSE` beside this file in an installed copy and at the repository root in the source tree.
