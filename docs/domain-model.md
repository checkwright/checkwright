---
title: The domain model
nav_parent: methodology
nav_child_order: 3
---

# The domain model: the kits' bounded contexts

A repository says many things twice: a doc names a command, a spec names a rule. A gate compares the two sides and blocks the commit when they disagree.

Checkwright answers for the tree at one commit: whether its surfaces agree with each other and with their evidence. It does not answer for who does the work, in what order, or what is released. The SPEC sections own the rules, and this page only points to them.

## Subdomains

|Kind|Part|Kits|
|---|---|---|
|Core|Deciding whether a tree agrees with itself|gate-sdk, canon-kit|
|Core|Proving that a result belongs to this tree|evidence-kit|
|Supporting|Keeping an agent session inside safe and cheap bounds|guard-kit, context-kit, delegation-kit|
|Supporting|Showing slow drift that no single commit breaks|drift-kit|
|Supporting, optional|Running work as iterations|lifecycle-kit, queue-kit|
|Generic|Shipping and publishing the kits|site-kit, the installer, companion, plugin|

Doctrine-kit's rules bind all of them. Vocabulary is consumer config: see [domain-driven design](ddd.md) and [`gate-sdk/SPEC.md` §The provenance seam](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-provenance-seam).

## Contexts

|Context|What it answers|Kits|
|---|---|---|
|Gating|Check one invariant and say so in one form|gate-sdk|
|Canon|Give each fact one home|canon-kit, doctrine-kit|
|Evidence|Tie a test result to the tree it ran on|evidence-kit|
|Iteration|Take work from the scope stage to close|lifecycle-kit|
|Queue|Hold unlanded work in one governed file|queue-kit|
|Guarding|Decide a command when it is called|guard-kit|
|Delegation|Dispatch an agent and trust only what can be checked|delegation-kit|
|Context economy|Keep what a session always loads small|context-kit|
|Release|Say what an upgrade changes|gate-sdk, the installer|
|Drift|Report a trend and never fail on it|drift-kit|

Guarding and Delegation are two contexts, as their kits are. Each context's terms are the [glossary](#glossary)'s rows under its name.

## How the contexts meet

|From|To|What crosses|Owning section|
|---|---|---|---|
|Gating|every kit|the output contract, the registry, the knob files and the one binary; every kit is vendored beside gate-sdk, so Gating is the shared kernel|gate-sdk [§Output contract](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#output-contract), gate-sdk [§Layout and configuration](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#layout-and-configuration)|
|Queue|Canon|the `[spec:]` tag pairing an entry with its amendment|canon-kit [§The amendment lifecycle](https://github.com/checkwright/checkwright/blob/master/canon-kit/SPEC.md#the-amendment-lifecycle)|
|Queue|Canon, Evidence, Gating, Iteration|whether a task slug is live, read off the queue file, which a lookup command may replace for each reader here: canon-kit's task resolver, the exemption gate reading the `# until:`, `# port-until:` and `task:` bindings, the evidence baseline gate and the finding-class gate|gate-sdk [§The task lookup command](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-task-lookup-command), canon-kit [§The shared spec adapters](https://github.com/checkwright/checkwright/blob/master/canon-kit/SPEC.md#the-shared-spec-adapters), gate-sdk [§check-gate-exemption-tasks](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#check-gate-exemption-tasks), evidence-kit [§check-evidence-baseline](https://github.com/checkwright/checkwright/blob/master/evidence-kit/SPEC.md#check-evidence-baseline), lifecycle-kit [§check-finding-classes](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#check-finding-classes)|
|Queue|Iteration|the queue file's live slugs, read by the stage gates|lifecycle-kit [§check-stage-entry](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#check-stage-entry)|
|Iteration|Evidence|the iteration name as the run key, a run id where there is none|evidence-kit [§The evidence adapters](https://github.com/checkwright/checkwright/blob/master/evidence-kit/SPEC.md#the-evidence-adapters), evidence-kit [§lifecycle-kit integration](https://github.com/checkwright/checkwright/blob/master/evidence-kit/SPEC.md#lifecycle-kit-integration)|
|Evidence|Delegation|the liveness record, one grammar with two writers|evidence-kit [§The producer-liveness lock](https://github.com/checkwright/checkwright/blob/master/evidence-kit/SPEC.md#the-producer-liveness-lock)|
|Context economy|Drift|the always-loaded measurement, read and not computed again|context-kit [§The always-loaded meter](https://github.com/checkwright/checkwright/blob/master/context-kit/SPEC.md#the-always-loaded-meter)|
|Iteration|Drift|stamps joined with transcripts and a price table|drift-kit [§The stage-economics meter](https://github.com/checkwright/checkwright/blob/master/drift-kit/SPEC.md#the-stage-economics-meter)|
|Gating|Release|the release declarations a gate change owes|gate-sdk [§The declaration cohort](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-declaration-cohort)|

Iteration and Queue are optional: a project running a delivery tool of its own leaves both off and keeps the rest.

## Aggregates, states and events

A state here is what a file on disk says, since the kits keep no database: each aggregate is a tracked file, a gitignored capture or a computed answer.

### Gating

|Aggregate|States|Events|gate-sdk|
|---|---|---|---|
|Gate: its module or script, descriptor and fixture pair|registered, or declared unregistered with a reason|written, ported, registered, deregistered|[§The gate model](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-gate-model), [§Porting a gate to the binary substrate](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#porting-a-gate-to-the-binary-substrate), gate-sdk §Layout and configuration|
|Gate run|each exit the output contract names|finding printed, verdict given|gate-sdk §Output contract|
|Knob file, with its overlay|default, tracked, overlaid|knob bound|[§The knob file](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-knob-file)|
|Workflow file|projection or capture|captured, drained|[§The workflow directory](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-workflow-directory)|
|Lexicon|a term live, a name retired|name retired|[§The lexicon](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-lexicon), [§check-tree-terms](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#check-tree-terms)|

Value objects: the `# graph:` line, the install disposition, the exit code and the finding line ([§The `# graph:` manifest](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the--graph-manifest), [§The install disposition](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-install-disposition)). A gate needs a reason to exist ([§When a gate earns its place](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#when-a-gate-earns-its-place)) and runs at an enforcement tier ([§Enforcement tiers](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#enforcement-tiers)).

### Canon

|Aggregate|States|Events|canon-kit|
|---|---|---|---|
|Spec|current|amendment merged|[§The spec model](https://github.com/checkwright/checkwright/blob/master/canon-kit/SPEC.md#the-spec-model)|
|Amendment, its deltas and retired spellings||authored, promoted with its queue entry, merged and deleted|canon-kit §The amendment lifecycle|
|Fact|owned on one surface, cited on the others|restated, which is the defect|[§Content tiering — the star topology](https://github.com/checkwright/checkwright/blob/master/canon-kit/SPEC.md#content-tiering--the-star-topology)|
|Doctrine rule|vendored|re-vendored|[the doctrine](doctrine-kit/DOCTRINE.md)|

### Evidence

|Aggregate|States|Events|evidence-kit|
|---|---|---|---|
|Baseline manifest|each scenario's held result|promoted by a human commit|[§Baseline manifest](https://github.com/checkwright/checkwright/blob/master/evidence-kit/SPEC.md#baseline-manifest)|
|Evidence manifest|its line kinds and their values|run recorded, line superseded|[§Evidence manifest](https://github.com/checkwright/checkwright/blob/master/evidence-kit/SPEC.md#evidence-manifest)|
|Gate-run statement|built, verified|emitted, imported|[§The gate-run predicate](https://github.com/checkwright/checkwright/blob/master/evidence-kit/SPEC.md#the-gate-run-predicate), [§verify-gate-run](https://github.com/checkwright/checkwright/blob/master/evidence-kit/SPEC.md#verify-gate-run)|
|Producer lock|held while its process lives, else free|claimed, released|evidence-kit §The producer-liveness lock|

### Iteration

|Aggregate|States|Events|lifecycle-kit|
|---|---|---|---|
|Iteration|the configured stage roster, in order|iteration stage entered by a stamp, iteration started at its first commit|[§The state machine](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#the-state-machine), [§The stamp protocol](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#the-stamp-protocol)|
|Deviation|each transition the section names|taken|[§Deviation transitions](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#deviation-transitions)|
|Gap inbox|filed, then drained at close||[§The committed gap inbox](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#the-committed-gap-inbox)|
|Consult inbox|filed, then ruled in a consultation||[§The consult inbox](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#the-consult-inbox)|
|Peer request|the states the channel names|one line per state change|[§The peer request channel](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#the-peer-request-channel)|
|Ruling record|standing, discharged||[§The steering vocabulary](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#the-steering-vocabulary)|
|Survey record|fresh, stale by its witness||[§The survey record](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#the-survey-record)|

The six steering words are classes, and the class says whose authority a word carries (§The steering vocabulary).

### Queue

|Aggregate|States|Events|queue-kit|
|---|---|---|---|
|Queue entry: its slug, tags and body|the section it sits in, the sections being the consumer's|filed, promoted, demoted, evicted, landed|[§The queue format](https://github.com/checkwright/checkwright/blob/master/queue-kit/SPEC.md#the-queue-format), [§The icebox tier](https://github.com/checkwright/checkwright/blob/master/queue-kit/SPEC.md#the-icebox-tier); demotion is lifecycle-kit §Deviation transitions|

Value objects: the tags ([§The tag algebra](https://github.com/checkwright/checkwright/blob/master/queue-kit/SPEC.md#the-tag-algebra)).

### Guarding

|Aggregate|States|Events|guard-kit|
|---|---|---|---|
|Guarded call|blocked, steered, rewritten, allowed or passed through|decided, logged as friction|[§The shell guard](https://github.com/checkwright/checkwright/blob/master/guard-kit/SPEC.md#the-shell-guard), [§The friction loop](https://github.com/checkwright/checkwright/blob/master/guard-kit/SPEC.md#the-friction-loop)|
|Friction log|captured, then triaged at close||guard-kit §The friction loop, [§The triage criterion](https://github.com/checkwright/checkwright/blob/master/guard-kit/SPEC.md#the-triage-criterion)|
|Allowlist|recommended, adopted||[§The recommended allowlist](https://github.com/checkwright/checkwright/blob/master/guard-kit/SPEC.md#the-recommended-allowlist)|

### Delegation

|Aggregate|States|Events|delegation-kit|
|---|---|---|---|
|Dispatch: its brief, agent type and report|briefed, running, handed back|dispatched, handed back, commit verified|[§The delegation model](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#the-delegation-model), [§Verify after every agent commit](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#verify-after-every-agent-commit)|
|Launch record|live, or dead with its process||delegation-kit §The delegation model|
|Resume journal|open, then read by the next session|appended|[§Resume journal — agent writes, scratch reset sweeps](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#resume-journal--agent-writes-scratch-reset-sweeps)|
|Tier binding|bound, unbound|rebound|[§The tier binding](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#the-tier-binding)|
|Context binding|bound, unbound|rebound|[§The context binding](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#the-context-binding)|

Computed answers: the usage verdict and the model verdict ([§usage-verdict](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#usage-verdict), [§model-verdict](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#model-verdict)).

### Context economy

|Aggregate|States|Events|context-kit|
|---|---|---|---|
|Always-loaded surface|within its ceiling or over it|grown, re-stamped|context-kit §The always-loaded meter, [§The surface ratchet](https://github.com/checkwright/checkwright/blob/master/context-kit/SPEC.md#the-surface-ratchet)|
|Kit footprint|per kit, by when the cost lands|published|[§bin/footprint](https://github.com/checkwright/checkwright/blob/master/context-kit/SPEC.md#binfootprint), [§The consumer footprint](https://github.com/checkwright/checkwright/blob/master/context-kit/SPEC.md#the-consumer-footprint)|
|Handover note|this session's, or an earlier one's and owed|recorded, dropped|[§The handover notes](https://github.com/checkwright/checkwright/blob/master/context-kit/SPEC.md#the-handover-notes)|

Computed answers: the clear verdict ([§The clear verdict](https://github.com/checkwright/checkwright/blob/master/context-kit/SPEC.md#the-clear-verdict)).

### Release

|Aggregate|States|Events|Owning section|
|---|---|---|---|
|Release note|composed, tagged|gate tightened, knob renamed, bump derived|installer [§The upgrade contract](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#the-upgrade-contract), installer [§Versioning](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#versioning), gate-sdk §The declaration cohort, gate-sdk [§check-release-bump](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#check-release-bump), gate-sdk [§check-tightened-gates-grammar](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#check-tightened-gates-grammar), gate-sdk [§check-release-declaration-parity](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#check-release-declaration-parity)|
|Releases table|fresh or stale|regenerated|installer [§The releases table](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#the-releases-table), gate-sdk [§check-release-table-fresh](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#check-release-table-fresh)|
|Upgrade|its two phases|upgraded, with the features new and still unarmed named|installer §The upgrade contract, installer [§update](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#update)|
|Release channel|declared||installer [§The release channel](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#the-release-channel)|

### Drift

|Aggregate|States|Events|drift-kit|
|---|---|---|---|
|KPI|lead or lag, read or degraded, shown either way|reported|[§The report skeleton](https://github.com/checkwright/checkwright/blob/master/drift-kit/SPEC.md#the-report-skeleton), [§The extensibility contract](https://github.com/checkwright/checkwright/blob/master/drift-kit/SPEC.md#the-extensibility-contract)|
|Knowledge friction|captured, then triaged|fixed|[§The knowledge-friction loop](https://github.com/checkwright/checkwright/blob/master/drift-kit/SPEC.md#the-knowledge-friction-loop)|
|Meter reading|one row per session or stage|recorded|[§The overhead meter](https://github.com/checkwright/checkwright/blob/master/drift-kit/SPEC.md#the-overhead-meter), drift-kit §The stage-economics meter|

## Shared words

Where this project and a delivery tool share a word, this project holds verdict, gate, finding, evidence, handback and kit. It writes the delivery tool's words qualified: "scope stage", "iteration stage", "roadmap track", "test lane", "operator grant", "queue file". Handback is a dispatched session's report to its dispatcher; a delivery tool's task state of the same name is its own. Comparing a consumer's lexicon with the kits' is `--emit term-overlap` (§The lexicon).

## Glossary

The kits' lexicon, [`gate-sdk/templates/lexicon.list`](https://github.com/checkwright/checkwright/blob/master/gate-sdk/templates/lexicon.list), is the glossary: each row gives a term's meaning and its owning section, grouped under the contexts above.
