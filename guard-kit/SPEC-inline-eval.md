# SPEC amendment: inline eval

Pairs `guard-inline-eval-exec`. Rule `script_interpreter` refuses a scratch body an interpreter takes from outside the command string, on the ground that a body the call does not carry is not the body its approver saw. An inline code argument that reads a file or a stream at run time and evaluates what it read is that same invisible body by another spelling: `python3 -c 'exec(open(f).read())'` shows its approver a loader, and the code that runs is the file's. This amendment adds the `inline_eval` rule, refusing that shape per interpreter and steering to running the file as a named script, under a selector with `off` among its values.

**What the tree does today**, each bullet with the probe that settled it:

- Every inline form falls through. Probe: `bash gate-sdk/bin/run-gates.sh --guard-verdict --sandbox --stdin` fed `python3 -c 'exec(open("x.py").read())'`, `node -e 'eval(require("fs").readFileSync("x.js","utf8"))'`, `perl -e 'eval do { local $/; open my $f, "<", "x.pl"; <$f> }'` and `ruby -e 'eval(File.read("x.rb"))'`, each `fallthrough`.
- Rule `script_interpreter` judges a body source that is a scratch path, and its item names a body carried in the command string as reviewable, so it never reads an inline body's code. Probe: guard-kit/SPEC.md §The rule roster, its item's **The predicate is body visibility** paragraph.
- Rule `sed_file`'s `python` arm already reads an inline `-c` body off the dequoted view, or off the command read where a heredoc leaves that view unaligned, and judges its spelling. Probe: `grep -n "fn python_rewrite\|fn program_operands\|fn program_walk" native/src/guard/rules/tools.rs`.
- A rule selector with `block`, `advise` and `off` has precedent in `GUARD_KIT_EXEC_OVERWRITE`. Probe: `grep -n "EXEC_OVERWRITE" native/src/knobs/guard_kit.rs native/src/guard/host.rs guard-kit/gate-tests/exec-overwrite.test.sh`.

**Why the predicate is an evaluation joined with a run-time read, and not either alone.** An `eval(` over a literal is code the approver sees, and a read with no evaluation is data. The pair is what makes the running code the file's. A loader primitive that takes a path and runs it, python's `runpy.run_path(` or ruby's `load`, is both at once.

**Why the code argument and not the heredoc body.** The entry names the `-c`/`-e` argument. A heredoc body is shown to the approver in full, and its loader shape is the same; it falls through, an honest limit the rule states, until a measured case earns it.

**Why a crate table and not `GUARD_KIT_SCRIPT_INTERPRETERS`.** That knob's members each read one fact, a program whose body the call carries as data. This rule needs each language's own evaluation and read spellings, which a program name does not carry, so its roster is a language table in the crate, as rule `sed_file`'s python spellings are, and it mints no knob a consumer could fill with a language the table cannot read.

## What changes

### (1) The rule and its selector {design-bearing} {user-facing: the entry's deliverable as filed from an adopter ask — a rule over the -c/-e code argument denying eval or exec and each language's equivalents applied to data read at run time, steering to running the file as a named script, consumer-selectable with off among the set, a per-language spelling roster}

**Not yet applied.** guard-kit/SPEC.md §The rule roster gains an item after rule `sed_file`'s:

> - **Inline code evaluating what it reads at run time** (`inline_eval`) — Declares `raw`, `sq dq hd` and `dequoted`. An interpreter's inline code argument that evaluates code it reads at run time is **blocked**, steered to running the file as a named script, `<interpreter> <file>`, which shows the approver the file it runs and meets rule `script_interpreter` where that file is scratch. The rule reads a segment whose program, by value through the command read and past a wrapper, is a table interpreter, and judges its code argument, taken as rule `sed_file`'s `python` arm takes the `-c` argument: off the dequoted view, or off the command read where a heredoc leaves that view unaligned. It fires when the argument holds one of the interpreter's **loaders**, or one of its **evaluations** together with one of its **reads**:
>
>   | Interpreter, by program name | Code argument | Evaluations | Reads | Loaders |
>   |---|---|---|---|---|
>   | `python`, `python3`, `python3.<n>` | `-c` | `exec(`, `eval(`, `compile(` | `open(`, `.read_text(`, `.read_bytes(`, `sys.stdin`, `urlopen(` | `runpy.run_path(` |
>   | `node`, `nodejs` | `-e`, `--eval`, `-p`, `--print` | `eval(`, `Function(`, `vm.runIn`, `vm.Script(` | `readFileSync(`, `readFile(`, `process.stdin`, `fetch(` | |
>   | `perl` | `-e`, `-E` | `eval` | `open`, a readline `<…>`, `STDIN` | `do` before a quote or `$` |
>   | `ruby` | `-e` | `eval`, `instance_eval`, `class_eval`, `binding.eval` | `File.read`, `IO.read`, `File.open`, `STDIN`, `$stdin`, `gets`, `ARGF` | `load` |
>
>   A program name is the command word's final path component; a `python3.<n>` is any `python3.` followed by digits. An interpreter option the walk cannot size declines, as rule `script_interpreter`'s walk does. A spelling is matched as a call form at a word start, never as a bare substring: the byte before it is the argument's edge or neither a word byte (a letter, a digit or `_`) nor `.`, and after a spelling that ends in a word byte comes a non-word byte or the edge. So `ast.literal_eval(`, `re.compile(` and a ruby `evaluate` hold none of the evaluations, while a spelling that itself opens with `.`, a method form, needs no word start. The rule covers these four languages; deno, php and any other interpreter fall through.
>
>   **The calibration is `GUARD_KIT_INLINE_EVAL`** (§Layout and configuration): under `advise` the corrective is an advise rather than a block, and under `off` the rule declines.
>   - **Why a block, on rule `script_interpreter`'s ground.** That rule's predicate is body visibility: the approver approves the body the call carries. A loader in a code argument carries a body that is not the one that runs, so the rule refuses it, and the named-script steer restores what the approver sees to what runs.
>   - **It reads spelling, not semantics, and leans toward passing.** Each spelling is a language literal that mints no knob, on rule `sed_file`'s `python` arm's ground. A body building its evaluation's name at run time, an alias for a read, an `import` of a module that loads a path, or a language revision adding a spelling passes. An evaluation of a literal passes, having no read, and a read with no evaluation passes, being data. A `require` or an `import` passes: each loads a library by name, which every one-liner does.
>   - **Honest limits.** The rule sees the code argument only. A heredoc or here-string body feeding the interpreter's stdin, a body in a variable, and an interpreter behind another command word fall through. A code argument spelled through an expansion is rule `expansion`'s.
>
>   **Placed before the auto-allow band**, after rule `sed_file`, so a consumer adding an interpreter to `GUARD_KIT_RO_BINS` never has rule `ro_pipeline` grant what this rule refuses (§The generic ruleset, the auto-allow band).

§The generic ruleset's class list re-phrases its third bullet's lead to "**The tool and discipline steers that read a bash utility's or an interpreter's vocabulary**", and its rule list gains the `inline_eval` rule after rule `sed_file`. The sentences after it stand.

**Spelling until it lands.** Every text here spells the new rule as the `inline_eval` rule, since `check-guard-registration` holds a rule citation to an existing roster item; the merged prose cites it in §The generic ruleset's citation grammar.

§Layout and configuration gains, after `GUARD_KIT_EXEC_OVERWRITE`:

> - `GUARD_KIT_INLINE_EVAL` — the `inline_eval` rule's selector, `block`, `advise` or `off`; default `block`, and an empty value takes the default. The kit's validator refuses any other value. A selector on `GUARD_KIT_WORKTREE_READS`' ground: whether inline code evaluating what it reads is refused, noted or let through is a calibration.

In code:

- `native/src/guard/rules/tools.rs` gains `inline_eval`, the language table as one `const`, and the code-argument read shared with `python_rewrite` rather than copied: the `program_operands` and `program_walk` pair gains the node and ruby option walks and extends the perl arm to record its `-e`/`-E` text, each sizing its interpreter's valued options and declining on any other, with `sed_file`'s own reads and tests unchanged.
- `native/src/guard/rules/mod.rs` registers the rule after `sed_file`, `BASH` only.
- `native/src/guard/host.rs` reads the selector; `native/src/knobs/guard_kit.rs` gains its row, `empty_takes_default`, and its validator line.
- `guard-kit/templates/guard-config.knobs` gains the commented knob line beside `GUARD_KIT_EXEC_OVERWRITE`'s.

### (2) The cases {mechanical}

**Not yet applied.**

- `guard-kit/guard-tests/cases.tsv` gains a block under a `# rule \`inline_eval\`` comment holding, per interpreter, a firing row for an evaluation with a read and one for a loader where the table has one, and passing rows for an evaluation of a literal and a read with no evaluation. Python adds `python3.12 -c` firing, `-I -c` sized, and passing rows for `ast.literal_eval(open(f).read())` and a body holding `re.compile(` beside `open(`; ruby adds a passing row for a body holding `evaluate` beside `gets`; node adds `--eval` and `-p`. A `require("json")` one-liner, a heredoc loader and a `bash -c` body pass.
- `guard-kit/guard-tests/powershell-cases.tsv` gains one row: the python firing row through the PowerShell tool falls through, the rule being Bash-only.
- `guard-kit/gate-tests/inline-eval.test.sh`, on `exec-overwrite.test.sh`'s shape: the python firing row under the default, `advise`, `off` and a refused value.
- §Testing's case-table paragraph names the new block in its own voice.

### (3) The release declaration {mechanical}

**Not yet applied.** The rule is a tightening on `GUARD_KIT_EXEC_OVERWRITE`'s precedent, a `block` default on a call that was granted, steered or left to the harness before, so a clean upgrade can turn red: a call a session's working flow makes now blocks, and a row of the consumer's own guard case table asserting the old verdict fails `--run-guard-tests`. The declaration says so where that precedent's did. A guard rule is no gate, and New and tightened gates' lead tokens are the allowed-red set of gate names (installer/SPEC.md §The upgrade contract), so the rule takes Behavior changes as rule `exec_in_place_write` did. `.workflow/release-declarations.md` gains, under Behavior changes: **The shell guard** — an interpreter's inline code argument that evaluates code it reads at run time is now blocked by default by the `inline_eval` rule, steered to `<interpreter> <file>`; it was granted, steered or left to the harness, so a call your sessions make today can block on upgrade, and a case-table row asserting its old verdict fails. Problem: a file's content ran as code past the guard whenever a session spelled the loader inline. Probe: `grep -rnE "(python3?|node|perl|ruby) -[ceEp] .*(exec|eval)" <your transcript, friction log or guard case table>`; a hit is a call or a row that now blocks. Re-issue as `<interpreter> <file>`, or set `GUARD_KIT_INLINE_EVAL`. Under Knob changes, `GUARD_KIT_INLINE_EVAL` — new: the `inline_eval` rule's selector, `block`, `advise` or `off`, its default `block`; `advise` lets the call run with the corrective, and `off` keeps the previous verdicts. Problem: a file's content ran as code past the guard whenever a session spelled the loader inline. Probe: none, a knob no consumer needs to set to take the default; set `advise` or `off` to keep a flow the default blocks.

## Producers and consumers

- **The verdict.** Producer: the `inline_eval` rule (delta 1). Consumers: the session at the call, and the friction log, which no longer records the blocked call as a fall-through.
- **The selector.** Producer: the consumer's knob file. Consumers: the rule, through `host.rs`, and the knob validator (delta 1).
- **The language table.** Producer: the crate constant (delta 1). Consumers: the rule, and the roster item, which states the same spellings; a spelling change edits both in one commit.
- **The rule's name.** Consumers: `check-guard-registration`, which holds the roster item to the rule table, and every citation the class-list bullet carries (delta 1).
- **Point 5.** No corpus narrows. A call now blocked was a fall-through no grant reached, which the probe above shows for each interpreter.

## Existing sections updated

Roster probe: `grep -n "(\`sed_file\`)\|tool and discipline steers\|GUARD_KIT_EXEC_OVERWRITE" guard-kit/SPEC.md`; `grep -n "sed_file" native/src/guard/rules/mod.rs`; `grep -rn "GUARD_KIT_EXEC_OVERWRITE" guard-kit/templates native/src`.

- `guard-kit/SPEC.md` §The generic ruleset, §The rule roster and §Layout and configuration (delta 1), §Testing (delta 2).
- `native/src/guard/rules/tools.rs`, `native/src/guard/rules/mod.rs`, `native/src/guard/host.rs`, `native/src/knobs/guard_kit.rs`, `guard-kit/templates/guard-config.knobs` (delta 1).
- `guard-kit/guard-tests/cases.tsv`, `guard-kit/guard-tests/powershell-cases.tsv`, `guard-kit/gate-tests/inline-eval.test.sh` (delta 2).
- `guard-kit/SPEC.md` §Layout's tree block, which lists each `gate-tests/*.test.sh` and gains `inline-eval.test.sh` (delta 2).
- `.workflow/release-declarations.md` (delta 3).
- `.workflow/surface-ceiling.txt`, re-stamped with the growth it ratchets (all deltas).
- `docs/guard-kit/SPEC.md`, `docs/llms-full.txt` and the knob projections their freshness gates name (all deltas).

## Retired spellings

- None — no delta retires a spelling; every name here is new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the verdict, the selector and the table.
- [ ] **Instruction surfaces: instruction only** — none touched.
- [ ] **Merged with no information lost** — the roster item reads beside rules `sed_file` and `script_interpreter` with one body-visibility ground.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
