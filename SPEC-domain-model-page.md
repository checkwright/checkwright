# SPEC amendment — the domain-model page and the kits' full lexicon

No page names this project's bounded contexts with their aggregates, states, events and terms. docs/ddd.md is the method, not the model, and the shipped lexicon carries twelve terms, so `--emit term-overlap` cannot compare a consumer's vocabulary with the kits'. This amendment adds a docs page holding the context map and grows `gate-sdk/templates/lexicon.list` to the kits' full term list. Where this project and a delivery tool share a word, the split is: this project holds verdict, gate, finding, evidence, handback and kit, and qualifies the words a delivery tool holds as "scope stage", "iteration stage", "roadmap track", "test lane", "operator grant" and "queue file". No identifier, skill name, stamp grammar or knob changes. The amendment spans docs/, which no kit owns, and gate-sdk, so it sits at the root, and align is owed.

**One owner per fact.** The page owns the context map: the contexts, what each answers for, the aggregates with their states and events, and the edges between contexts. It states no rule. Each row names the SPEC section that owns the rule and links its docs mirror. The lexicon owns each term's meaning. The page carries no glossary table of its own, since a copied meaning is a second source no gate reads. Its glossary is the lexicon, reached by one link, with the terms of each context grouped under that context's comment line. A rendered copy would need a generated marker block and a freshness gate. That is a new projection family, the cost the marker-block entry carries, and a link serves the reader with no copy.

## What changes

### (1) The page {design-bearing} {user-facing: a public docs page mapping the kits' bounded contexts}

A new file, `docs/domain-model.md`, titled "The domain model", with `nav_parent: methodology` and `nav_child_order: 3`, directly after docs/ddd.md, so docs/positioning.md moves from 3 to 4. Its sections, in order:

1. **Opening.** What a gate does, in two sentences: a repository says things twice, and a gate blocks the commit when the two sides disagree. The accountability sentence: Checkwright answers for the tree at one commit, whether its surfaces agree with each other and with their evidence. It does not answer for who does the work, in what order, or what is released. Then: SPEC sections own the rules, and this page only points.
2. **Subdomains.** One table, `Kind | Part | Kits`. Core: deciding whether a tree agrees with itself (gate-sdk, canon-kit), and proving that a result belongs to this tree (evidence-kit). Supporting: keeping an agent session inside safe and cheap bounds (guard-kit, context-kit, delegation-kit), and showing slow drift that no single commit breaks (drift-kit). Supporting, optional: running work as iterations (lifecycle-kit, queue-kit). Generic: shipping and publishing the kits (site-kit, the installer, companion, plugin). Doctrine-kit's rules bind all of them. Vocabulary is consumer config, linking docs/ddd.md and gate-sdk/SPEC.md §The provenance seam.
3. **Contexts.** One table, `Context | What it answers | Kits`, in this order. Gating: check one invariant and say so in one form (gate-sdk). Canon: give each fact one home (canon-kit, doctrine-kit). Evidence: tie a test result to the tree it ran on (evidence-kit). Iteration: take work from the scope stage to close (lifecycle-kit). Queue: hold unlanded work in one governed file (queue-kit). Guarding: decide a command when it is called (guard-kit). Delegation: dispatch an agent and trust only what can be checked (delegation-kit). Context economy: keep what a session always loads small (context-kit). Release: say what an upgrade changes (gate-sdk, the installer). Drift: report a trend and never fail on it (drift-kit). Guarding and Delegation are two contexts, as their kits are. The table carries no term column: each context's terms are the lexicon's rows under its comment line (delta 2).
4. **How the contexts meet.** One table, `From | To | What crosses | Owning section`:
   - Gating to every kit: the output contract, the registry, the knob files and the one binary (gate-sdk §Output contract, §Layout and configuration). Every kit is vendored beside gate-sdk, so Gating is the shared kernel.
   - Queue to Canon: the `[spec:]` tag pairing an entry with its amendment (canon-kit §The amendment lifecycle).
   - Queue to Canon, Evidence and Gating: whether a task slug is live, read off the queue file. The readers are canon-kit's task resolver (§The shared spec adapters), whose source a lookup command may replace, gate-sdk §check-gate-exemption-tasks, which reads the `# until:`, `# port-until:` and `task:` bindings, and evidence-kit §check-evidence-baseline. They are among the readers, and the row states no count.
   - Queue to Iteration: lifecycle-kit's stage gates read the queue file's live slugs (lifecycle-kit §check-stage-entry).
   - Iteration to Evidence: the iteration name as the run key, a run id where there is none (evidence-kit §The evidence adapters, §lifecycle-kit integration).
   - Evidence to Delegation: the one-line liveness record, one grammar with two writers (evidence-kit §The producer-liveness lock).
   - Context economy to Drift: the always-loaded measurement, read and not computed again (context-kit §The always-loaded meter).
   - Iteration to Drift: stamps joined with transcripts and a price table (drift-kit §The stage-economics meter).
   - Gating to Release: the release declarations a gate change owes (gate-sdk §The declaration cohort).

   Iteration and Queue are optional: a project running a delivery tool of its own leaves both off and keeps the rest.
5. **Aggregates, states and events.** A sentence first: a state here is what a file on disk says, since the kits keep no database, and each aggregate is a tracked file, a gitignored capture or a computed answer. Then one table per context, `Aggregate | States | Events | Owning section`, with no invariant column:
   - **Gating** (gate-sdk). Gate, its module or script with its descriptor and fixture pair: registered, or declared unregistered with a reason; written, ported, registered, deregistered (§The gate model, §Porting a gate to the binary substrate, §Layout and configuration). Gate run: each exit §Output contract names; finding printed, verdict given (§Output contract). Knob file with its overlay: default, tracked, overlaid; knob bound (§The knob file). Workflow file: projection or capture; captured, drained (§The workflow directory). Lexicon: a term live, a name retired; name retired (§The lexicon, §check-tree-terms). Value objects, one line after the table: the `# graph:` line, the install disposition, the exit code and the finding line (§The `# graph:` manifest, §The install disposition). One sentence: a gate needs a reason to exist (§When a gate earns its place) and runs at an enforcement tier (§Enforcement tiers).
   - **Canon** (canon-kit). Spec: current; amendment merged (§The spec model). Amendment, its deltas and retired spellings: authored, promoted with its queue entry, merged and deleted (§The amendment lifecycle). Fact: owned on one surface, cited on the others; restated, which is the defect (§Content tiering — the star topology). Doctrine rule: vendored; re-vendored (doctrine-kit/DOCTRINE.md).
   - **Evidence** (evidence-kit). Baseline manifest: each scenario's held result; promoted by a human commit (§Baseline manifest). Evidence manifest: its line kinds and their values; run recorded, line superseded (§Evidence manifest). Gate-run statement: built, verified; emitted, imported (§The gate-run predicate, §verify-gate-run). Producer lock: held while its process lives, else free; claimed, released (§The producer-liveness lock).
   - **Iteration** (lifecycle-kit). Iteration: the configured stage roster in order; stage entered by a stamp, iteration started at its first commit (§The state machine, §The stamp protocol). Deviation: each transition the section names; taken (§Deviation transitions). Gap inbox: filed, then drained at close (§The committed gap inbox). Consult inbox: filed, then ruled in a consultation (§The consult inbox). Peer request: the states the channel names; one line per state change (§The peer request channel). Ruling record: standing, discharged (§The steering vocabulary). Survey record: fresh, stale by its witness (§The survey record). One sentence: the six steering words are classes, and the class says whose authority a word carries (§The steering vocabulary).
   - **Queue** (queue-kit). Queue entry, its slug, tags and body: the section it sits in, the sections being the consumer's; filed, promoted, demoted, evicted, landed (§The queue format, §The icebox tier; demotion is lifecycle-kit §Deviation transitions). Value objects: the tags (§The tag algebra).
   - **Guarding** (guard-kit). Guarded call: blocked, steered, rewritten, allowed or passed through; decided, logged as friction (§The shell guard, §The friction loop). Friction log: captured, then triaged at close (§The friction loop, §The triage criterion). Allowlist: recommended, adopted (§The recommended allowlist).
   - **Delegation** (delegation-kit). Dispatch, its brief, agent type and report: briefed, running, handed back; dispatched, handed back, commit verified (§The delegation model, §Verify after every agent commit). Launch record: live, or dead with its process (§The delegation model). Resume journal: open, then read by the next session; appended (§Resume journal — agent writes, scratch reset sweeps). Tier binding: bound, unbound; rebound (§The tier binding). Context binding: the same (§The context binding). Computed answers: the usage verdict and the model verdict (§usage-verdict, §model-verdict).
   - **Context economy** (context-kit). Always-loaded surface: within its ceiling or over it; grown, re-stamped (§The always-loaded meter, §The surface ratchet). Kit footprint: per kit, by when the cost lands; published (§bin/footprint, §The consumer footprint).
   - **Release** (gate-sdk, the installer). Release note: composed, tagged; a gate tightened, a knob renamed, a bump derived (installer §The upgrade contract, §Versioning; gate-sdk §The declaration cohort, §check-release-bump, §check-tightened-gates-grammar, §check-release-declaration-parity). Releases table: fresh or stale; regenerated (installer §The releases table, gate-sdk §check-release-table-fresh). Upgrade: its two phases; upgraded, with the features new and still unarmed named (installer §The upgrade contract, §update). Release channel: declared (installer §The release channel).
   - **Drift** (drift-kit). KPI: lead or lag, read or degraded, shown either way; reported (§The report skeleton, §The extensibility contract). Knowledge friction: captured, then triaged; fixed (§The knowledge-friction loop). Meter reading: one row per session or stage; recorded (§The overhead meter, §The stage-economics meter).
6. **Shared words.** Where this project and a delivery tool share a word, this project holds verdict, gate, finding, evidence, handback and kit, and writes the delivery tool's words qualified: "scope stage", "iteration stage", "roadmap track", "test lane", "operator grant", "queue file". Handback is a dispatched session's report to its dispatcher; a delivery tool's task state of the same name is its own. Comparing a consumer's lexicon with the kits' is `--emit term-overlap` (gate-sdk §The lexicon).
7. **Glossary.** One paragraph linking `gate-sdk/templates/lexicon.list` on the repository host, saying that its rows give each term's meaning and owning section, grouped under the contexts above.

Every section link is a docs-mirror link, `<component>/SPEC.md#<anchor>`, the form docs/ddd.md takes; the lexicon link is the repository-host URL other pages use for a file with no mirror. The page names the other side of a boundary only as "a delivery tool", and states no reading its owning section does not: a state or edge the section does not name is dropped rather than marked as inferred. An adopter's draft supplied the first cut of these tables; its dated provenance line, its "functions that fit a delivery tool better" section and its own glossary table are not carried.

### (2) The kits' lexicon grows to the full term list {mechanical}

`gate-sdk/templates/lexicon.list` becomes the rows below, in this order (**Not yet applied**). Each row is written `<term> TAB checkwright TAB <meaning>`, the meaning running to the line's end with its owning section in parentheses. The block shows the two fields separated by ` | `, a sequence no meaning holds. A row marked *shipped* keeps its shipped meaning and retired names byte for byte. A row marked *renamed* keeps its shipped meaning under the new term, unless the row states a meaning, which then replaces it. The file's three header lines stay, and a fourth is added: `# Rows are grouped under comment lines by bounded context, the contexts of the site's domain-model page.`

```
# Gating
kit | shipped
gate | shipped
verdict | shipped
finding | One output line naming one violation, with an optional class (gate-sdk/SPEC.md §Output contract).
invariant | The one agreement between surfaces that a gate holds (gate-sdk/SPEC.md, its opening).
registry | The consumer's gates.list, which names the gates a tree runs (gate-sdk/SPEC.md §Layout and configuration).
descriptor | A ported gate's .gate file, from which its header directives are read as a gate script's are from its header (gate-sdk/SPEC.md §The install disposition).
fixture pair | A gate's good/ and bad/ trees, the one it must pass and the one it must fail (gate-sdk/SPEC.md §Fixture-pair discipline).
knob | shipped
overlay | shipped
cycle valve | A coupling whose leading design surface may run ahead of its lagging code surface through a queue-tracked marker, declared valve=PROPOSED on the gate's # graph: line (gate-sdk/SPEC.md §The `# graph:` manifest).
enforcement tier | One of three nested points a gate runs at, each a backstop for the one inside it: pre-commit, the pre-push full battery, and CI (gate-sdk/SPEC.md §Enforcement tiers).
install disposition | A gate's declared registration: zero-config registers it in a fresh consumer, on-surface once the adopter opts in, never on no tree (gate-sdk/SPEC.md §The install disposition).
port | shipped
provenance seam | The line between the mechanism a kit ships and the content its consumer supplies (gate-sdk/SPEC.md §The provenance seam).
workflow projection | A tracked workflow file whose first line names its contract (gate-sdk/SPEC.md §The workflow directory).
workflow capture | A gitignored workflow file that sessions append to and a later step drains (gate-sdk/SPEC.md §The workflow directory).
payload | What a gate on the binary substrate discloses to the consumer it judges (gate-sdk/SPEC.md §Consumer payload).
consumer | A repository that installs the kits and supplies their configuration (gate-sdk/SPEC.md §The provenance seam).
lexicon | A tool's or a project's vocabulary as data: each term, its meaning in a context, and the names it retired (gate-sdk/SPEC.md §The lexicon).
retired name | A spelling that a term replaced (gate-sdk/SPEC.md §The lexicon).
# Canon
surface | A governed prose file, or the code surface, that owns one content tier and points to the facts others own (canon-kit/SPEC.md §Content tiering — the star topology).
content tier | The one kind of fact a governed surface owns, as the consumer's tier contract assigns it (canon-kit/SPEC.md §Content tiering — the star topology).
glossary | The one surface holding a term's canonical definition (canon-kit/SPEC.md §Content tiering — the star topology).
spec | The one complete and current description of a component (canon-kit/SPEC.md §The spec model).
amendment | A short-lived file describing a change designed and not yet built, deleted when it merges into its spec (canon-kit/SPEC.md §The spec model).
delta | One numbered change of an amendment (canon-kit/SPEC.md §The amendment lifecycle).
component | A top-level directory owning a body of work (canon-kit/SPEC.md §The spec model).
doctrine rule | One rule of the vendored delivery doctrine, in its methodology-maintenance or its engineering-craft register (doctrine-kit/DOCTRINE.md).
# Evidence
suite | A named test command whose verdict and scenarios validate records, one of EVIDENCE_KIT_SUITES (evidence-kit/SPEC.md §Layout and configuration).
scenario | One result that a suite's parser emits (evidence-kit/SPEC.md §Baseline manifest).
baseline | The held result of each known scenario, changed only by a human commit (evidence-kit/SPEC.md §Baseline manifest).
evidence | A committed record of a suite's run: its counts, its commit and its command (evidence-kit/SPEC.md §Evidence manifest).
test control | A run meant to turn a scenario red, which shows that the scenario can fail (evidence-kit/SPEC.md §Test controls).
gate-run statement | An unsigned in-toto statement tying a run's counts to a commit and a command (evidence-kit/SPEC.md §The gate-run predicate).
run key | The name a run's evidence is filed under: the iteration, else a given run id (evidence-kit/SPEC.md §The evidence adapters).
producer | A process still writing what a later reader must not race, which owes a one-line launch record (evidence-kit/SPEC.md §The producer-liveness lock; delegation-kit/SPEC.md §The delegation model).
# Iteration
iteration | One pass of the state machine through its stage roster, from the scope stage to close (lifecycle-kit/SPEC.md §The state machine).
iteration stage | renamed from stage, meaning: One step of an iteration's state machine, run by a session invoking its skill; the roster is a consumer knob, scope, align, build, validate and close by default (lifecycle-kit/SPEC.md §The state machine).
scope stage | renamed from scope
stamp | The line that records a stage's entry; the last one is the cursor (lifecycle-kit/SPEC.md §The stamp protocol).
iteration-start commit | The commit an iteration's growth is measured from (lifecycle-kit/SPEC.md §The state machine).
deviation | A named departure from the stage order, such as a split or an abandon (lifecycle-kit/SPEC.md §Deviation transitions).
objective | Where the project is going (lifecycle-kit/SPEC.md §The steering vocabulary).
ruling | An operator decision, taken in the consult skill, that overrides an instruction until the instruction is updated (lifecycle-kit/SPEC.md §The steering vocabulary).
direction | An operator answer given in a session, which a later stage may revise on better facts (lifecycle-kit/SPEC.md §The steering vocabulary).
decision | A lead's or a stage session's call inside its own authority (lifecycle-kit/SPEC.md §The steering vocabulary).
advice | A judgment-tier consultation's recommendation (lifecycle-kit/SPEC.md §The steering vocabulary).
operator grant | An iteration-scoped operator allowance, such as an extra push or a widened budget (lifecycle-kit/SPEC.md §The steering vocabulary).
gap inbox | The committed file a session files a gap to in place of a queue-file edit, drained at close (lifecycle-kit/SPEC.md §The committed gap inbox).
consult inbox | The file of items that wait for an operator's consultation (lifecycle-kit/SPEC.md §The consult inbox).
peer request | Another project's ask for a change, one file with one reply file beside it (lifecycle-kit/SPEC.md §The peer request channel).
survey record | The record of a survey's judged finding with its corpus and oracle, whose oracle a later stage re-runs to tell whether the finding still holds (lifecycle-kit/SPEC.md §The survey record).
# Queue
queue file | The one governed file of work and its drain mechanics (queue-kit/SPEC.md §Queue and backlog).
backlog | The mass of unlanded work read as a quantity over time, its growth and its aging (queue-kit/SPEC.md §Queue and backlog).
entry | One piece of work in the queue file: a slug, its tags and a body (queue-kit/SPEC.md §The queue format).
icebox | The optional section of dormant entries (queue-kit/SPEC.md §The icebox tier).
outcome check | A queue tag for an effect to be checked after the work is done (queue-kit/SPEC.md §The tag algebra).
horizon | shipped
roadmap track | renamed from track
# Guarding
guard rule | A rule that decides a tool call before it runs (guard-kit/SPEC.md §The shell guard).
steer | Pointing a call to a better form: an advise lets the call run with the note, a block refuses it naming the form (guard-kit/SPEC.md §The shell guard).
friction log | The capture of calls no rule decided, triaged at close (guard-kit/SPEC.md §The friction loop).
allowlist | The recommended list of commands a harness runs without a prompt, merged by hand into the committed settings (guard-kit/SPEC.md §The recommended allowlist).
test lane | renamed from lane
# Delegation
supervisor | The one session that dispatches agents and owns every ruling (delegation-kit/SPEC.md §The delegation model).
agent | A dispatched session that carries out one bounded brief (delegation-kit/SPEC.md §The delegation model).
brief | The bounded instruction an agent is dispatched with (delegation-kit/SPEC.md §The delegation model).
handback | shipped retired name, meaning: A dispatched session's report to its dispatcher: its final message, or the harness's report call where it has one, which ends its run (delegation-kit/SPEC.md §The delegation model).
launch record | The one-line liveness record a launcher writes for a process that outlives its call, in the producer-liveness lock's grammar (delegation-kit/SPEC.md §The delegation model; evidence-kit/SPEC.md §The producer-liveness lock).
resume journal | The notes a session leaves so that another can take up its unit (delegation-kit/SPEC.md §Resume journal — agent writes, scratch reset sweeps).
tier class | A named level of work, judgment, routing or mechanical by default, bound once to a model (delegation-kit/SPEC.md §The tier binding).
# Context economy
always-loaded surface | The text every session carries: the configured surface files and the session-start hook's body (context-kit/SPEC.md §The always-loaded meter).
always-loaded meter | The code-point count of the always-loaded surface (context-kit/SPEC.md §The always-loaded meter).
ceiling | The committed size a governed surface may not pass without a re-stamp (context-kit/SPEC.md §The surface ratchet).
footprint | The kits' measured context cost, attributed per kit and split by when the cost lands (context-kit/SPEC.md §bin/footprint).
# Release
release note | A release's notes page, whose declaration-bearing sections declare what an upgrade must reconcile (installer/SPEC.md §The upgrade contract).
tightened gate | A gate a release landed new or made stricter, a lead token of its note's gates section (installer/SPEC.md §The upgrade contract).
allowed-red set | The gates a clean upgrade may turn red, read off a release note's tightened-gate tokens (installer/SPEC.md §The upgrade contract).
bump rule | The rule deriving a release's version floor from its note's declaration-bearing sections (installer/SPEC.md §Versioning).
release channel | The one declared line saying how releases reach an adopter (installer/SPEC.md §The release channel).
releases table | The releases page's generated table, one row per release note (installer/SPEC.md §The releases table).
upgrade view | What an upgrade prints of the features new since the placed binary and still unarmed (installer/SPEC.md §update).
# Drift
KPI | One plugin's advisory measurement, reported as rows of the drift report and never failing a commit (drift-kit/SPEC.md §The report skeleton).
lead indicator | A KPI weighted high, read to act before drift compounds (drift-kit/SPEC.md §The report skeleton).
lag indicator | A KPI weighted low, which undercounts by construction and reads as a lower bound (drift-kit/SPEC.md §The report skeleton).
knowledge friction | A fact no doc owns that a session re-derived off a surface that does not own it (drift-kit/SPEC.md §The knowledge-friction loop).
overhead meter | The governance share of one session's volume (drift-kit/SPEC.md §The overhead meter).
stage-economics meter | Real spend by lifecycle stage, model and iteration (drift-kit/SPEC.md §The stage-economics meter).
```

The `handback` row keeps its shipped retired name and takes the meaning shown, which follows delegation-kit's report clause (delegation-kit/templates/clauses.md). The "text form" of the report is its final message. No row adds a retired name. Bare stage, scope, track, lane, grant and queue stay legal in prose. Retiring one would red the tree, since this tree's own `GATE_SDK_LEXICONS` names this file. Qualifying the existing prose is a judged sweep of its own.

- **Why the delivery-tool words are renamed rows and not overlaps.** `--emit term-overlap` pairs rows by term. A consumer whose delivery tool defines `stage` sees no row for the kits' `iteration stage`, so the report prints only the words both products hold. Those are the ones an accepted-pairs list is for.
- **Why one context.** A consumer reads this file as a tool lexicon, and a tool's own lexicon uses one context (gate-sdk/SPEC.md §The lexicon). The bounded contexts are comment lines, so the grouping costs no grammar.
- **A row whose term held two senses is split.** These are tier, meter, valve and projection. The draft's single `tier`, `meter` and `valve` rows each named one sense of several, so each sense the SPECs define becomes its own qualified term.

### (3) gate-sdk states the lexicon's scope {mechanical}

The seam-ruling paragraph of gate-sdk/SPEC.md §The lexicon gains, after its sentence naming `gate-sdk/templates/lexicon.list`, this text (**Not yet applied**):

> It holds the kits' whole term list, grouped under comment lines by bounded context. A word a delivery tool also holds is written qualified, so `--emit term-overlap` against a delivery tool's lexicon pairs only the words both products hold.

### (4) The page joins the site {mechanical}

The new page takes a menu slot, so `check-docs-nav-reachable` holds it and the agent index projects it. `docs/llms.txt` and `docs/llms-full.txt` are regenerated by the arm their freshness gate prints. The page links one sibling, docs/ddd.md, and no other, so it is no overview among the methodology children, which the nav gate would red. docs/ddd.md's **One meaning per term per context** bullet gains a clause linking the page as the kits' own contexts and terms. The gate-sdk SPEC mirror is regenerated.

## Producers and consumers

- **The page.** Producer: the build session, by hand, from delta 1. Consumers: a reader arriving from a delivery tool's vocabulary, and the agent index, which projects it.
- **The lexicon rows.** Producer: the build session, from delta 2's block. Consumers: `check-tree-terms` here, through this tree's `GATE_SDK_LEXICONS`. A consumer's `--emit term-overlap`, through its `GATE_SDK_TOOL_LEXICONS`. And the term-overlap gate's accepted-pairs list, which pairs against these terms.
- **The release declaration.** The kits' lexicon changes the rows a consumer's `--emit term-overlap` prints. It is declared under the behavior-changes role on `.workflow/release-declarations.md`. Producer: the build session. Consumer: the close composing the release note.

## Existing sections updated

- `gate-sdk/templates/lexicon.list` — the full term list (delta 2).
- `gate-sdk/SPEC.md` — §The lexicon, its seam-ruling paragraph (delta 3).
- `docs/gate-sdk/SPEC.md` — the mirror, regenerated (delta 3).
- `docs/ddd.md` — the link to the page (delta 4).
- `docs/positioning.md` — its `nav_child_order` moves from 3 to 4 (delta 1).
- `docs/llms.txt`, `docs/llms-full.txt` — the agent index, regenerated (delta 4).
- `.workflow/release-declarations.md` — the behavior change (delta 2).

The shipped lexicon's one in-tree reader besides the gate is gate-sdk's install smoke. `grep -n 'templates/lexicon.list' gate-sdk/smoke/install.sh` shows it pairs a consumer's `gate` row against this file and asserts exactly one overlap row. `gate` stays a row and no other own row is defined there, so the smoke holds unchanged.

## Retired spellings

- None — four lexicon rows take qualified terms, but no spelling leaves the tree: the bare words stay legal prose and no row adds a retired name.

## Definition of Done

- `docs/domain-model.md` exists with the seven sections of delta 1. Every link resolves, the page restates no rule, and it names no product other than this project's.
- `gate-sdk/templates/lexicon.list` holds delta 2's rows. `check-tree-terms` is green over this tree, and `--emit term-retired` prints no row.
- gate-sdk/SPEC.md §The lexicon carries delta 3's text, and the docs nav and agent-index gates are green.
- gate-sdk's fixture suite and install smoke are green, and the release declaration surface names the lexicon change.
