# SPEC amendment: watch interval

Pairs `watch-interval-guard-rule`. guard-kit/SPEC.md §The rule roster, in rule `bounded_wait`'s item, spells the sanctioned CI wait as `gh run watch` with an explicit `--interval`, one watch per run, and no rule holds it, so a session reaching for the bare form spends the 3-second default tick against the hourly REST limit its account's sessions share, unseen. This amendment adds the `watch_interval` rule, an advise on a `gh run watch` carrying no interval, steering to the explicit form, and the ruleset admission half that rule forces.

**What the tree does today**, each bullet with the probe that settled it:

- No rule reads `gh`'s argv. Probe: `grep -rn '"gh"\|run watch\|interval' native/src/guard`, no hit in a rule.
- The bare form falls through the generic ruleset, and in this repo the settings file's allow answers it. Probe: `echo 'gh run watch 123' | bash gate-sdk/bin/run-gates.sh --guard-verdict --sandbox --stdin`, `fallthrough`; `grep -n "gh run watch" .claude/settings.json`.
- The interval rule is prose in rule `bounded_wait`'s item, beside its refusal of `gh` as a condition. Probe: `grep -n "explicit \`--interval\`" guard-kit/SPEC.md`.
- `gh run watch` takes `-i`/`--interval` in seconds, default 3. Probe: `gh run watch --help`.
- An advise lets the call proceed and changes no permission verdict, so the harness's own path still decides the call. Probe: guard-kit/SPEC.md §The shell guard's verdict list, and gate-sdk/SPEC.md §The harness-integration arm, "which reaches the session model and changes no verdict".

**Why an advise and not a block.** The bare form is a correct wait whose cost is the shared limit's, and one watch alone never reaches it, so a block would refuse a working call to protect a budget only concurrency spends. The advise reaches the session at the call, which the prose cannot when it is not loaded.

**Why no selector.** An advise refuses nothing, so `off` buys only silence, and a consumer wanting it answers the call first from its own rule command (§Consumer rules), which runs ahead of the generic ruleset. The interval value stays the consumer's calibration: the corrective names the option, never a number.

**Why placed before the auto-allow band.** Rule `bounded_wait`'s arm (B) grants the canonical recorded launch of an allowlisted command, so a backgrounded bare watch placed after the band is granted before this rule sees it. Before the band, the advise reaches that launch too, at the cost of the grant: the re-issued interval form takes it back. After the blocking rules on backgrounding and waits, so an unrecorded launch is refused rather than advised.

## What changes

### (1) The rule and its admission {design-bearing} {user-facing: the entry's deliverable as filed by a close from its build's inbox bullet — a generic advise rule on a gh run watch carrying no --interval, steering to the explicit form, moving that command's class from allow to advise}

**Not yet applied.** guard-kit/SPEC.md §The generic ruleset's admission clause, "harness behavior, shell-substrate behavior, or behavior over an artifact whose grammar a kit owns", gains a fourth half, "or the argv of a primitive this kit's own prose sanctions", and its admission bullets gain one for it. The sentence "Each half of the clause admits nothing a project owns, and a half is added only with the rule that forces it" counts no half and stands. The two-part test's first-part list, "its subject is a fact about something other than the shell: git's own argv, the tracked tree, …", gains `gh`'s own argv under the sanctioned CI wait. The bullet:

> - **A primitive this kit's own prose sanctions** admits the `watch_interval` rule. `gh run watch` is the CI wait rule `bounded_wait`'s item names as the sanctioned blocking primitive, and the interval it is spelled with is that item's rule. The rule reads the primitive's own argv and interprets no project vocabulary; a CI tool the kit does not sanction stays out.

§The rule roster gains an item before rule `truncate_scratch`'s:

> - **A CI watch with no interval** (`watch_interval`) — Declares `raw`, `sq dq hd` and `dequoted`. Shells `bash`. A segment whose program is `gh`, by value through the command read and past a wrapper, and whose next two words are `run` and `watch`, carrying no interval option among the words after them up to a `--`, is **advised**. An interval option is `-i` with its value as the next word or glued (`-i30`), or `--interval` with its value as the next word or after `=`. The advise names the 3-second default tick, its several REST reads per tick against the hourly limit an account's sessions share, and the re-issue with `--interval <seconds>`, one watch per run and never one per job, pointing at rule `bounded_wait`'s item for the calibration. The rule is Bash-only: a `gh run watch` under the PowerShell tool is unread, and that is its honest limit.
>   - **What passes:** a watch carrying an interval, whatever its value; `gh run view`, `gh run list` and every other subcommand; a `gh` behind another command word; and a `gh` option before `run`, which the walk does not model and declines.
>   - **Placed before the auto-allow band and after the blocking rules on backgrounding and waits.** Rule `bounded_wait`'s arm (B) grants a recorded launch of an allowlisted command, so a backgrounded bare watch would be granted before a later rule saw it. An unrecorded launch still meets rule `background_no_record`'s block first.

The sentence in rule `bounded_wait`'s item, "**The primitive is spelled with an explicit `--interval`, one watch per run and never one per job.**", gains at its paragraph's end a sentence saying the `watch_interval` rule advises the bare form.

**Spelling until it lands.** Every text here spells the new rule as the `watch_interval` rule, since `check-guard-registration` holds a rule citation to an existing roster item; the merged prose cites it in §The generic ruleset's citation grammar.

The rule's shells clause names `bash` alone, so the two-part test's second part is not reached; PowerShell stays a stated limit until a measured case earns it.

In code:

- `native/src/guard/rules/tools.rs` gains `watch_interval`, reading through the command read as rule `cat_file` does.
- `native/src/guard/rules/mod.rs` registers it immediately before `truncate_scratch`, `BASH` only.

### (2) The cases {mechanical}

**Not yet applied.**

- `guard-kit/guard-tests/cases.tsv` gains a block under a `# rule \`watch_interval\`` comment: `gh run watch 123` and `gh run watch 123 --exit-status` advise; `gh run watch 123 --interval 30`, `gh run watch 123 --interval=30`, `gh run watch -i 30 123`, `gh run watch -i30 123`, `gh run view 123` and `echo gh run watch` fall through; a canonical recorded background launch of the bare form advises.
- `guard-kit/guard-tests/powershell-cases.tsv` gains one row: `gh run watch 123` through the PowerShell tool falls through, the rule being Bash-only.
- §Testing's sandbox `.claude/settings.json` gains a tenth allowlist entry, `Bash(gh run watch *)`, as this repo's settings carry, so rule `bounded_wait`'s arm (B) grants the recorded launch of the bare watch and the case row below witnesses the placement; the nine-entry count in that paragraph becomes ten, and `native/src/emit/run_guard_tests.rs` writes the entry.
- §Testing's case-table paragraph names the new block in its own voice.

### (3) The release declaration {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains, under Behavior changes: **guard-kit's `watch_interval` rule** — new: a `gh run watch` with no `--interval` is advised, its call still proceeding through the harness's own permission path. Problem: the bare form's 3-second tick spent the shared hourly REST limit unseen. Probe: none, since an advise refuses no call.

## Producers and consumers

- **The advise.** Producer: the `watch_interval` rule (delta 1). Consumers: the session at the call; the friction log no longer records the bare form as a fall-through.
- **The admission half.** Consumers: the next rule argued under it, which must name a primitive this kit's prose sanctions; `check-guard-registration` reads none of it.
- **The rule's name.** Consumers: `check-guard-registration`, which holds the roster item to the rule table (delta 1).
- **Point 5.** No corpus narrows. The canonical recorded launch of the bare form loses rule `bounded_wait`'s arm (B) grant; the interval form keeps it (delta 1, the placement bullet).

## Existing sections updated

Roster probe: `grep -n "admits rule\|(\`truncate_scratch\`)\|explicit \`--interval\`" guard-kit/SPEC.md`; `grep -n "truncate_scratch" native/src/guard/rules/mod.rs`.

- `guard-kit/SPEC.md` §The generic ruleset, including its admission clause, its admission bullets and its two-part test's first-part list, and §The rule roster (delta 1), §Testing and its sandbox allowlist paragraph (delta 2).
- `native/src/guard/rules/tools.rs`, `native/src/guard/rules/mod.rs` (delta 1).
- `guard-kit/guard-tests/cases.tsv`, `guard-kit/guard-tests/powershell-cases.tsv`, `native/src/emit/run_guard_tests.rs` (delta 2).
- `.workflow/release-declarations.md` (delta 3).
- `.workflow/surface-ceiling.txt`, re-stamped with the growth it ratchets (all deltas).
- `docs/guard-kit/SPEC.md`, `docs/llms-full.txt` (all deltas).

## Retired spellings

- None — no delta retires a spelling; every name here is new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the advise and the admission half.
- [ ] **Instruction surfaces: instruction only** — none touched.
- [ ] **Merged with no information lost** — rule `bounded_wait`'s interval paragraph and the new item read as one rule and its enforcement.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
