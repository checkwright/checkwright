# SPEC amendment: exemption-width-policy

Pairs `exemption-width-policy`. A path-exclusion knob holds every file its globs match out of a gate's judgment, and nothing judges how wide a glob is. One adopter's lexicon exempt glob held 318 install notes out of the lexicon gate, and retired names survived there unseen. This amendment adds a consumer-selected exemption-width policy, `GATE_SDK_EXEMPTION_WIDTH`, `off` or `file`, an exemption class on the kits' knob tables, a refusal at config load for a value wider than one file under `file`, and two bound forms: `task:<slug>`, which admits a wide value while its task is live and reds once the task closes, and `permanent:<reason>`, which admits it with no task.

**Direction (the entry's deliverable, scope, not a ruling):** the knob, an exemption class on the knob rosters, the config-load refusal and the bound form, with fixtures; it spans kits, so align audits it. One adopter binds `file` the day it ships.

**The width test, the judged values and the liveness route (spec, lead decision, not a ruling):** the test is syntactic: under `file`, a consumer-set value carrying `*`, `?` or `[`, or naming a directory on disk, is refused, so the verdict never moves as the tree grows. This is stricter than the entry's wording, "a glob matching more than one path": **a wildcard that matches a single file is refused too**, and a literal file path passes. Only values a consumer set are judged, a kit default being exempt. The bound form's liveness reds in a new arm of `check-gate-exemption-tasks`, and the config-load check stays shape-only.

**The permanent binding (lead decision, not a ruling):** a second bound form, `permanent:<reason>`, admits a wide value with no task and no liveness check, the reason one word of `[A-Za-z0-9._-]`, never a quoted phrase. It mirrors gate-sdk's existing `# until:` / `# permanent: <reason>` disposition pair, and an immutable or directory-shaped surface has no honest route otherwise: a per-line valve cannot be written into an immutable file, and a directory prune is not a line. The refusal names both bindings.

**What the tree does today**, each bullet with the probe that settles it:

- No width policy, class or binding exists. Probe: `git grep -n "EXEMPTION_WIDTH" -- native/src gate-sdk/SPEC.md` exits 1.
- A kit's knob table rows carry their name, shape, default and three flags, and a flag is added by a `const` builder. Probe: `git grep -n "pub const fn words\|pub const fn empty_takes_default" -- native/src/knobs/mod.rs`.
- Each kit's knobs are validated once per process at the kit's first resolution, refusing at exit 2 under the kit's malformed-config lead line. Probe: `git grep -n "fn validated" -- native/src/knobs/mod.rs`.
- A value's origin tells a consumer-set value from a default. Probe: `git grep -n "pub fn is_set" -- native/src/knobs/mod.rs`.
- The exemption-class candidates are fourteen path or glob knobs across three kits: ten indexed canon-kit rows, three word-list gate-sdk scalars and site-kit's indexed exempt paths. Probe: `git grep -n -E 'Row::[a-z]+\("(CANON_KIT_[A-Z_]*(EXCLUDE|EXEMPT_PATHS|WHITELIST)|GATE_SDK_(LEXICON_EXEMPT|LEFTOVER_ALLOW|TREE_TERMS_PRUNE_PATHS))"' -- native/src/knobs/` and `git grep -n 'name: "SITE_KIT_EXEMPT_PATHS"' -- native/src/knobs/site_kit.rs`.
- `check-gate-exemption-tasks` already holds the live-slug predicate for `# until:` and `# port-until:`, and its clean line carries five counts. Probe: `git grep -n "Clean-line contract" -- gate-sdk/SPEC.md`.
- A knob file's value runs verbatim to the end of its line, an indexed element one line. Probe: `git grep -n "### The knob file" -- gate-sdk/SPEC.md`.

## What changes

### (1) The policy knob and the exemption class {design-bearing} {user-facing: the entry's deliverable, a `GATE_SDK_EXEMPTION_WIDTH` knob, `off` by default}

**Not yet applied.** gate-sdk/SPEC.md §Layout and configuration gains:

> - `GATE_SDK_EXEMPTION_WIDTH` (default `off`): the width an exemption-class knob's value may take (§The exemption-width policy). `off` admits any value, and `file` refuses a value wider than one file. A third value is refused at exit 2.

gate-sdk/SPEC.md gains a section **The exemption-width policy**, after §The knob file:

> **An exemption-class knob** is one whose values name paths or globs a gate holds out of its judgment. A wide value blinds a gate to a whole directory, and which paths are history is the consumer's fact, so the kit judges the width and the consumer chooses whether to (doctrine-kit/DOCTRINE.md, Policy-as-choice). The class is a flag on the row in the owning kit's knob table, the one place it is declared. A basename prune set, a section-name list or a phrase list names no path and is outside the class: a basename prune reaches every directory of that name, the honest limit of a policy judging paths alone.
>
> **Under `file`, a value is one file.** Each element of an indexed class knob, and each word of a word-list one, set by the consumer, is refused when it carries `*`, `?` or `[`, or names a directory on disk relative to the repository root. A literal file path passes whether or not it exists. The test is the value's own spelling, never its matches, so a wildcard matching one file today is refused, and the verdict never moves as the tree grows. A kit default is not judged: it is the kit's reviewed mechanism, and judging it would refuse an adopter for a value it never wrote.
>
> **The refusal** is at config load, at exit 2 under the owning kit's malformed-config lead line, naming the knob, the value and the fix: name each file, bind the value to a live task with `task:<slug>` after it, mark it structural with `permanent:<reason>` after it, or, where the row names a per-line valve, mark each held line with it. The refusal for `CANON_KIT_RETIRED_SPELLING_EXCLUDE` names the valve of `check-supersession`'s spelling kind alone, since `check-amendment-retired-spelling` reads the same corpus and holds a surviving mention through its roster, not a per-line valve.
>
> **The bound forms** are one word each, written after the value they bind: `task:<slug>`, a temporary hold on a live task, and `permanent:<reason>`, a structural one, as gate-sdk's exemption arrays carry `# until:` and `# permanent:`. A form sits within an indexed element, separated from the value by whitespace, and in a word-list scalar, as the next word. The reason is one word of `[A-Za-z0-9._-]`, never a quoted phrase, since an element runs verbatim to its line's end. A bound value is admitted under `file` whatever its width. The binding is read and stripped from the value under every policy, so a gate reading the knob, in process or over the wire, never sees it, and a binding can be written before the policy is chosen. A binding word with no value before it, a slug that is not slug-shaped, a reason that is empty or malformed, or two bindings on one value refuse at config load under every policy. Whether a `task:` slug is live is not read here: `check-gate-exemption-tasks` reds a bound value whose task has closed (§check-gate-exemption-tasks), so a closed task costs one named red, never an exit 2 on every gate of a kit. A `permanent:` value is never read for liveness.

`native/src/knobs/mod.rs`' `Row` gains an exemption field, `None` outside the class and otherwise the per-line valve its refusal names, if any, set by a `const` builder on the rows' model; `validated` runs the width and binding checks for every kit with a class row, beside its validator, reading `GATE_SDK_EXEMPTION_WIDTH` through the table; and value resolution strips either binding on class rows. The `Row` field is added to every struct-literal site as well as the builder rows: the table's literals in `native/src/knobs/mod.rs`, `site_kit.rs` and `doctrine_kit.rs`.

### (2) The class rows {mechanical}

**Not yet applied.** The exemption field is set on:

- canon-kit: `CANON_KIT_MDREF_EXCLUDE`, `CANON_KIT_UNWRAP_EXCLUDE`, `CANON_KIT_PAGE_LENGTH_EXCLUDE`, `CANON_KIT_DUPLICATE_TEXT_EXCLUDE` naming the `duplicate-text-exempt:` valve, `CANON_KIT_COMMAND_LIVENESS_EXCLUDE` naming the `command-liveness-exempt:` valve, `CANON_KIT_RETIRED_SPELLING_EXCLUDE` naming the `supersession-exempt:` valve for `check-supersession`'s spelling kind, `CANON_KIT_TEMPORAL_EXEMPT_PATHS` naming the `manifest-temporal-exempt:` valve, `CANON_KIT_INSTALL_CLAIM_EXCLUDE`, `CANON_KIT_PAYLOAD_CLAIM_EXCLUDE` and `CANON_KIT_COMMENT_WHITELIST`;
- gate-sdk: `GATE_SDK_LEXICON_EXEMPT`, `GATE_SDK_LEFTOVER_ALLOW` and `GATE_SDK_TREE_TERMS_PRUNE_PATHS`;
- site-kit: `SITE_KIT_EXEMPT_PATHS`.

The list is this amendment's audit of the tables and is not restated in any SPEC: the row flag is its one holder. The `CANON_KIT_RETIRED_SPELLING_EXCLUDE` valve depends on `supersession-exempt-valve` landing first, in the same build; absent it, that row names no valve. That row also feeds `check-amendment-retired-spelling`'s reconciliation corpus, which has no per-line corpus valve, so the refusal text names the valve for `check-supersession`'s spelling kind alone, and §The exemption-width policy states in one sentence that the second reader holds a surviving mention through its roster and not a valve.

### (3) The kit SPEC pointers {mechanical}

**Not yet applied.** canon-kit/SPEC.md and site-kit/SPEC.md §Layout and configuration each gain one sentence, ahead of their path-exclusion knobs: a knob holding paths out of a gate is exemption-class, judged under `GATE_SDK_EXEMPTION_WIDTH` and bindable with `task:<slug>` or `permanent:<reason>` (gate-sdk/SPEC.md §The exemption-width policy). gate-sdk/SPEC.md's own three knob bullets point at the section the same way.

canon-kit/SPEC.md's two statements of `CANON_KIT_COMMENT_WHITELIST`'s disposition are dead prose, since the knob-file grammar reads a `#` inside a value as data and no reader reads an `# exception-list:` tag on a knob value. Each is re-phrased to the binding the class carries:

- §Layout and configuration, the bullet: *`CANON_KIT_COMMENT_WHITELIST` — array of globs, default empty: the consumer's not-yet-swept sources, each element bound with `task:<slug>` (gate-sdk/SPEC.md §The exemption-width policy).*
- §check-comment-tier: *Not-yet-swept sources ride `CANON_KIT_COMMENT_WHITELIST`, each element bound to a live drain task with `task:<slug>`.*

### (4) The liveness arm {design-bearing} {user-facing: a bound value whose task has closed reds `check-gate-exemption-tasks`}

**Not yet applied.** gate-sdk/SPEC.md §check-gate-exemption-tasks' invariant gains a third annotation in scope:

> - Every `task:<slug>` binding on an exemption-class knob value (§The exemption-width policy), read from the consumer-set values of every class row in the kits the tree resolves, resolves through the same live-slug map; a slug that is Done-only or missing is a violation, reported with the knob, the value and the slug. A knob value is consumer config, so the arm is in scope in every tree, and a kit default carries no binding.

A `permanent:<reason>` binding is not read by this arm: it names no task, so it has no liveness to hold, and only its shape is judged, at config load.

The arm adds no holder of the live-slug predicate. The clean line gains a sixth count, the `task:` bound knob values read, a zero meaning the arm ranged over nothing, and the clean line's "not applicable" branch carries the count in its all-zero condition. The descriptor's `couples=` gains the rooted token `knob:GATE_SDK_GATES_DIR/*.knobs`, so editing a tracked knob file's binding re-fires the gate; `knob:<NAME>` alone expands to a knob's members and never to a file. The gate's registry row in `native/src/gates/mod.rs` declares every class knob the arm reads, which `check-graph`'s admissibility rule requires beside any `knob:` token and which the declared-reads slice holds in any case.

### (5) The cases {mechanical}

**Not yet applied.** `check-gate-exemption-tasks`' pair gains a knob file binding a wide `CANON_KIT_MDREF_EXCLUDE` glob: `good/` binds it to a live entry heading in its queue, and `bad/` binds one to a Done-only slug and one to a missing slug, each reported. The crate's unit tests hold the width test (a wildcard matching one file refused, a literal path passed, a directory refused, a default unjudged), the binding grammar and its refusals, the strip, and `permanent:` with an empty reason, a reason carrying a character outside `[A-Za-z0-9._-]`, and a value carrying both bindings, each refused. A bespoke `exemption-width.test.sh` under `gate-sdk/gate-tests` runs a gate under `file` over a wide consumer value at 2 naming the knob, value and fix, the same value bound with `task:<slug>` and with `permanent:<reason>` at 0, a `permanent:` with an empty or malformed reason at 2 under `file` and under `off` alike, a third policy value at 2, and the same tree under `off` at 0. The malformed-reason case lives there and in the unit tests and not in the pair's `bad/`: a config-load refusal exits 2 for every gate of the kit, and a pair's `bad/` holds findings at exit 1.

## Producers and consumers

- **`GATE_SDK_EXEMPTION_WIDTH`.** Producer: the consumer's knob file, else `off`. Consumers: the width check in `validated`; `--emit knob-roster`.
- **The exemption field.** Producer: each kit's knob table. Consumers: the width check, the strip and the liveness arm.
- **The `task:<slug>` and `permanent:<reason>` bindings.** Producer: the consumer's knob file or environment. Consumers: the width check, which admits either; the strip, which hides either from every reader; `check-gate-exemption-tasks`, which reds a `task:` binding once closed and reads no `permanent:` one.
- **Point 2, roster-holding readers.** Each reader of a class knob's value reads through the table, so the strip covers it; shell readers take the value over the wire, which strips alike. Probe: `git grep -n "knob_array\|knob_words" -- native/src/gates | wc -l`. `--emit knob-roster` prints defaults, which carry no binding, and its format is unchanged.
- **Point 5, narrowing.** Under `file` a consumer value that passed is refused, at exit 2 for every gate of its kit, until it is bound or narrowed. The narrowing is the consumer's selection, the default `off` keeps every verdict, and a single-match wildcard is refused by design, the test reading spelling rather than matches.

## Existing sections updated

Roster probe: `git grep -ln "_EXCLUDE\b\|EXEMPT_PATHS\|LEXICON_EXEMPT\|LEFTOVER_ALLOW\|TREE_TERMS_PRUNE_PATHS" -- '*/SPEC.md'`.

- `gate-sdk/SPEC.md` §Layout and configuration — the policy knob bullet and the three class knobs' pointers (deltas 1 and 3).
- `gate-sdk/SPEC.md` §The exemption-width policy — the new section (delta 1).
- `gate-sdk/SPEC.md` §check-gate-exemption-tasks — the binding annotation, the clean line's count and the cases (deltas 4 and 5).
- `canon-kit/SPEC.md` and `site-kit/SPEC.md` §Layout and configuration — the pointer sentence (delta 3).
- `canon-kit/SPEC.md` §Layout and configuration's `CANON_KIT_COMMENT_WHITELIST` bullet and §check-comment-tier's not-yet-swept-sources sentence — the binding they state (delta 3).
- `native/src/knobs/mod.rs` — the field, its builder, the width and binding checks, and the strip (delta 1).
- `native/src/knobs/canon_kit.rs`, `native/src/knobs/gate_sdk.rs`, `native/src/knobs/site_kit.rs` and `native/src/knobs/doctrine_kit.rs` — the class rows and the policy row, and the field on every struct-literal row (deltas 1 and 2).
- The `check-gate-exemption-tasks` module in `native/src/gates`, its registry row in `native/src/gates/mod.rs` and its descriptor in `gate-sdk/checks` — the arm, the count, the not-applicable branch, the declared class knobs and the coupling (delta 4).
- `gate-sdk/gate-tests/check-gate-exemption-tasks` and `gate-sdk/gate-tests/exemption-width.test.sh` — the cases (delta 5).
- `.workflow/release-declarations.md`, Knob changes: `GATE_SDK_EXEMPTION_WIDTH` — new, default `off`; under `file`, any consumer exemption value carrying a wildcard, even one matching a single file, or naming a directory, is refused at config load until it is narrowed to files or bound with `task:<slug>` or `permanent:<reason>`. Problem: a wide exemption glob silently blinds a gate to a directory. Probe: none decides it, since the default keeps the verdicts (deltas 1 and 4).
- `docs/gate-sdk/SPEC.md`, `docs/canon-kit/SPEC.md` and `docs/site-kit/SPEC.md` — the generated mirrors (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 1, 3 and 4).

## Retired spellings

- None — the policy, the class and the binding are added beside the knobs, whose values and readers stand.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the knob bullet states its values and default, and the kit pointers point.
- [ ] **Merged with no information lost** — the class, the test, the refusal and the binding are stated once, in §The exemption-width policy.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `exemption-width-policy` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
