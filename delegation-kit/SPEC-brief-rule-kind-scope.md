# SPEC amendment — a rule file scoped to the kind of brief it governs

§check-brief-authority's rule files bind every brief the knob reaches. A line only one kind of brief carries, a review's scope line or a build's adopts line, is held in file mode by naming a kind's rule file through the knob's environment override for that run. Rule D7 of `agent-dispatch-guard` reads every inline prompt against every file the knob names, so a kind-scoped `require` cannot be held over an inline brief. This amendment adds a `when` directive that limits a rule file to the briefs carrying a matching line, read the same way by the gate and by D7.

**The grammar (stage decision, not a ruling; the entry leaves it to spec).** The scope is per file, not per rule, because a kind's rules travel together: a review kind's `require` lines and the `forbid` lines a review must not carry are one file the consumer names once. Several `when` lines in one file are alternatives. A file with none binds every brief, as today, so no consumer's rule set changes meaning. The directive sits anywhere in the file, since a rule file is read whole before any brief is judged, and its pattern takes the same ERE grammar and engine as the other three.

## What changes

### (1) The `when` directive and the scoped matcher pass {design-bearing} {user-facing: the entry's deliverable}

delegation-kit/SPEC.md §check-brief-authority, the directive list gains a fourth bullet after `require` (**Not yet applied**):

> - `when <ERE>` — the file's rules bind a brief only where some line of the brief matches it. Several `when` lines in one file are alternatives, and a file with none binds every brief. A file no `when` matches is skipped whole for that brief: its `unless` lines excuse nothing and its `require` lines demand nothing.

The **Three directives** paragraph's lead-in becomes **Three rule directives**, so the fourth bullet leaves its count true (**Not yet applied**). A paragraph after it (**Not yet applied**):

> **`when` scopes a file, not a rule.** A kind of brief carries its own required sections and its own forbidden grants, so a consumer writes one rule file per kind and scopes it once. A brief carrying the lines of two kinds is judged by both files. The scope is lexical like every rule: a kind is recognized by a line the consumer's brief format puts in every brief of that kind, a heading or a marker line.

`native/src/gates/brief_authority.rs`: `parse_rules` accepts the directive; `load_rules` keeps each file's rules together with its `when` patterns; `judge` first selects the files whose scope a brief line matches, then runs today's pass over their pooled rules. The directive's refusal message names it, so `unknown directive '{}' (forbid, unless or require)` becomes one listing `when` as well. D7 calls the same `judge`, so the gate and the guard cannot disagree: `native/src/hook/dispatch.rs` loads the rules through `load_rules` (`brief_inputs`), calls `judge`, and holds two crate cases calling `parse_rules`, so it moves with the changed types, and the D7 crate case below lands there. Unit cases: a scoped file binds a brief carrying its line, the same file is inert over a brief without it, two `when` lines are alternatives, an inert file's `unless` excuses no line another file forbids, and a `when` with no pattern or a malformed one refuses as the other directives do.

### (2) D7 and the honest limit follow the scope {mechanical} {user-facing: the entry's deliverable, a kind-scoped rule held over an inline brief}

delegation-kit/SPEC.md §The delegation model, the **D7 reads the brief the dispatch carries** paragraph's first sentence gains after "rule files, grammar and matcher" (**Not yet applied**): ", a scoped file binding the prompt only where one of its `when` patterns matches a line of it".

§check-brief-authority's last honest-limit bullet, replacement (**Not yet applied**):

> - **A kind is told by a line.** A `when` scope recognizes a kind only by a line every brief of that kind carries, so a brief of the kind written without that line is judged by the unscoped files alone. Scope a kind's file by the marker line its `require` would otherwise demand last, the heading its brief format opens with.

### (3) The starter list and the fixture rows {mechanical}

The clean line keeps its spelling, its counts being the rules loaded across every named file, a scoped file's included (stage decision: a `when` count would change an output a consumer's fixture may pin, for no reader). §check-brief-authority's clean-line sentence gains that reading (**Not yet applied**).

`delegation-kit/templates/brief-rules.list` gains, at its end, a commented example (**Not yet applied**):

> ```
> # A kind's own rules go in a file of their own, scoped by a line every brief
> # of that kind carries. Name that file beside this one in the knob.
> # when ^## Review scope
> # require ^Scope:
> ```

`check-brief-authority` fixtures: `good/` gains a second rule file scoped `when` to a review heading that `brief.md` does not carry, holding a `require` the brief would fail, so the scoped file is inert and the clean line counts its `require`; `bad/` gains a brief carrying that heading and lacking the required line, and the same scoped file, so the finding fires. Each case's knob names both files. §Testing's D7 sentence gains "a scoped file inert over a prompt without its line and binding one with it" (**Not yet applied**), and its `check-brief-authority` bullet, whose fixture description names one fixture rule file, gains the scoped file: "with a case knob file naming a fixture rule file and a second one scoped to a kind, inert over the `good/` brief and binding the `bad/` one" (**Not yet applied**).

## Producers and consumers

- **Producers:** the rule files a consumer names in `DELEGATION_KIT_BRIEF_RULES`; the starter list.
- **Consumers:** `check-brief-authority` and rule D7 of `agent-dispatch-guard`, which share `parse_rules`, `load_rules` and `judge`.
- **Red on narrowing:** none. A file with no `when` keeps today's meaning, and `when` was an unknown directive refused at exit 2, so no existing rule file carries it.
- **Release surface:** the release note names the directive and D7's scoped reading.

## Existing sections updated

The roster is from `git grep -n "A rule binds every brief"` and `git grep -ln "BRIEF_RULES"` at the spec stage's entry, dated release posts and the queue excluded.

- `delegation-kit/SPEC.md` §check-brief-authority — deltas 1, 2 and 3.
- `delegation-kit/SPEC.md` §The delegation model — delta 2.
- `delegation-kit/SPEC.md` §Testing — delta 3.
- `native/src/gates/brief_authority.rs` — delta 1.
- `native/src/hook/dispatch.rs` — delta 1, its `load_rules` and `judge` calls and the D7 crate case.
- `delegation-kit/templates/brief-rules.list` — delta 3.
- `delegation-kit/gate-tests/check-brief-authority/good/expect.txt` — delta 3.
- `delegation-kit/gate-tests/check-brief-authority/good/` — delta 3.
- `delegation-kit/gate-tests/check-brief-authority/bad/` — delta 3.
- `docs/delegation-kit/SPEC.md` — deltas 1, 2 and 3, by regenerating the mirror.

## Retired spellings

- `A rule binds every brief its files reach` — delta 2.
- `Three directives, because` — delta 1.

## Definition of Done

- [ ] §check-brief-authority, §The delegation model and §Testing carry the replacement text, and every **Not yet applied** marker here is gone.
- [ ] `parse_rules`, `load_rules` and `judge` carry the scope per delta 1, with its unit cases and the D7 crate case.
- [ ] The starter list carries the example and both fixture cases carry the scoped file.
- [ ] Battery and suites — the full battery green and the delegation-kit fixture suite and crate tests run.
- [ ] The entry moves to Done at a stage before the drain stage, in the build commit that lands the last item.
