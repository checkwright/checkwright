# SPEC amendment: release-record-gates

Pairs `release-record-gates`. Two release records state contracts no gate holds. The disposition evidence file says one line per iteration, and a second line for one iteration passes every reader while they disagree on what it means. And a shipped gate made stricter can ride a patch release: `check-release-bump` floors the bump off the note's declarations, and nothing requires the declaration. This amendment adds a cardinality arm to `check-release-bump` and a third class, **G**, to `check-release-change-declared`, which owes a gates-section declaration wherever a kit gate's red fixture gains a case.

**What the tree does today**, each bullet with the probe that settled it:

- The only statement of the cardinality rule is the disposition file's own header, `# One line per iteration at its release boundary, close-written:` (`git grep -n 'One line per iteration' -- .workflow lifecycle-kit RELEASING.md installer`, one hit). lifecycle-kit/SPEC.md §templates/stages/ states the line's grammar and not its cardinality (`grep -n 'The release-disposition step' lifecycle-kit/SPEC.md`).
- The file's readers disagree on two lines for one iteration. The boundary require-check passes on any line whose first token is the iteration (`grep -n 'lacks a disposition line for the closing iteration' lifecycle-kit/SPEC.md`). The front door's pending admission reads "that line's field", singular (`grep -n 'that line.s field' installer/SPEC.md`). The outstanding-deferral derivation reads every line, history and live (`grep -n 'fn collect_dispositions' native/src/gates/release_bump.rs`).
- One measured instance: across every committed version of the file, one holds two lines for one iteration, a `deferred:` line and the `release` line that discharged it, appended rather than rewritten (a loop over `git log --format=%h -- .workflow/release-disposition.txt` piping each `git show <rev>:.workflow/release-disposition.txt` through `grep -v '^#\|^$' | cut -d' ' -f1 | sort | uniq -d`, one hit).
- The file is truncated at the iteration boundary, so the live file holds the closing iteration's lines alone (`grep -n 'BOUNDARY_TRUNCATE' scripts/lifecycle-config.knobs`).
- `check-release-bump` already reads the file, positional 1 or `<GATE_SDK_WORKFLOW_DIR>/release-disposition.txt`, and its descriptor couples it (`grep -n 'fn disposition_file' native/src/gates/release_bump.rs`; `head -n 1 scripts/check-release-bump.gate`). Its fixture pair passes no disposition file (`cat scripts/gate-tests/check-release-bump/good/args`, `posts`).
- `check-release-change-declared` holds classes R and T and refuses anything wider as "a scope question, not a calibration" (`grep -n 'Why classes R and T' gate-sdk/SPEC.md`). Its changed set is the index against the nearest `v*` tag, and it resolves kit roots through `GATE_SDK_KIT_DIRS` (gate-sdk/SPEC.md §check-release-change-declared).
- The survey on record for this unit, *Does a shipped gate's bad/ fixture growth track its gates-section declaration?*, read every kit `gate-tests/*/bad/` change between consecutive tags from v0.40.0 to v0.51.0 against that release's note: of twelve, eleven are named under *New and tightened gates*, and the twelfth is a reworded case whose `expect.txt` line count did not move (`.workflow/survey-record.md`).

## What changes

### (1) One disposition line per iteration {design-bearing} {user-facing: a lifecycle-kit adopter's close that dispositions an iteration a second time rewrites that iteration's line in place, never appending a second line for it}

**Not yet applied** — lifecycle-kit/SPEC.md §templates/stages/, **The release-disposition step.** paragraph gains, after the grammar's parenthesis:

> The file carries **one line per iteration**: a close that dispositions again, a deferral released or a release withdrawn, rewrites that iteration's line in place rather than appending a second. The readers need it. The boundary require-check is satisfied by any line naming the iteration, a reader taking one line's field cannot tell which of two is current, and the outstanding-deferral derivation below reads every line. Committed history keeps a rewritten line, which that derivation reads as it reads any history line.

The paragraph **The kit wires no gate over the value** keeps its claim: the kit still wires none, and this repository's `check-release-bump` is a consumer gating it.

**Not yet applied** — installer/SPEC.md §Versioning, the `check-release-bump` paragraph gains, as its last sentence: "It also reds two lines for one iteration in the live disposition file, naming both line numbers, since the file carries one line per iteration (lifecycle-kit/SPEC.md §templates/stages/)."

**Not yet applied** — RELEASING.md, the paragraph opening "Every iteration close dispositions the release boundary": "records the outcome as one line in `.workflow/release-disposition.txt`" becomes "records the outcome as that iteration's one line in `.workflow/release-disposition.txt`, rewritten in place by a later disposition of the same iteration".

`native/src/gates/release_bump.rs` gains the arm: over the live file's disposition lines (the lines `is_disposition` admits), any first token carried by two or more is one finding, naming the token, the line numbers and the remedy, rewrite the iteration's line in place. Committed history is not read by this arm, since a line rewritten in place stays in history by design. The disposition file absent is no finding, as today.

### (2) Class G, a red case added to a shipped gate {design-bearing} {user-facing: an adopter reading a patch release can trust that no kit gate in it gained a red case}

**Not yet applied** — gate-sdk/SPEC.md §check-release-change-declared. The lead sentence's "A removed kit tool and a changed claimed template must be named on the release declaration surface." becomes "A removed kit tool, a changed claimed template and a red case added to a shipped gate must be named on the release declaration surface." After the **Class T** bullet:

> - **Class G, a red case added to a shipped gate.** A path `<root>/gate-tests/<gate>/bad/expect.txt` for a resolved kit root, present in the index, where `<root>/checks/<gate>.gate` is present in the index too, whose non-blank lines in the index outnumber its non-blank lines at the base. A path absent at the base counts zero there, so a new kit gate is in the class. A `bad/` case is one directory whose every non-blank `expect.txt` line its run must print (gate-sdk/SPEC.md §run-gate-tests), so a line more is output the base did not pin, in the common case a red the gate did not raise there. A reworded line moves no count and is outside the class.

The **Declared** bullet gains: "A class G path is declared by a top-level bullet of the `gates` section whose lead token, read by that role's token rule, is `<gate>`." The **Red** bullet's remedy list gains "for class G a gates-section bullet naming the gate". The argument-mode paragraph's fixture roster gains "a class G case, a kit gate whose `bad/expect.txt` grew with no gates bullet" for the bad side and "a gate whose `bad/expect.txt` was reworded at an unchanged count, and one that grew under its gates bullet" for the good side.

The paragraph **Why classes R and T and nothing wider.** becomes:

> **Why these three classes and nothing wider.** Each is decidable from a path and the diff, and each has a measured instance. A wider class would sweep in every stage-template edit: installer/SPEC.md §The upgrade contract's folding makes each of those a Behavior change in principle, but no release has declared them, so a gate over them would red on a rule nobody applies. Class G reads a gate's red fixture rather than its code. A trigger on the gate's own module, or on any module in its cut, would owe a *tightened* declaration for every refactor, and a declaration that is false half the time is one an author learns to write unread, which is the defect the declaration exists to prevent. A new red case is the one change both decidable from the diff and true of a stricter gate.

The **Honest limits** paragraph gains:

> Class G sees a red case, not a stricter rule. A rule tightened with no case added to `bad/`, pinned in a crate test or a `*.test.sh` alone, passes. A case added for a red the gate already raised owes a bullet it did not need, which the author discharges by declaring what the case pins. A gate whose shared module tightens it through another gate's change is reached only where that gate's own `bad/` grows.

The section's two other count-bearing sentences follow the class set. The lead paragraph's "Two kit-shipped changes surface only in an adopter's tree." becomes "Three kit-shipped changes surface in an adopter's tree.", its last sentence's "names for both" becomes "names for all three", and a sentence after the class R and class T ones reads "A red case added to a shipped gate tightens it with no kit code read: the adopter's battery reds on a gate the note never named." The **Honest limits** paragraph's "It cannot check the gates-section half of the both-sections rule" becomes "For class T it cannot check the gates-section half of the both-sections rule", since class G's declaration is a gates-section bullet the gate does check.

**Not yet applied** — scripts/check-release-change-declared.gate: `couples=` gains `kit:gate-tests/*`, so a staged `expect.txt` triggers the gate at its own pre-commit, and the one-line invariant names the third class.

`native/src/gates/release_change_declared.rs` gains class G over the changed set it already reads, its counts through the `at_base` and `in_index` readers both modes already carry, and its declared test through `declaration::section_bullets` on the roster's `gates` section with the role's token rule. In dump mode the case directory stands in for the index and `<base-dir>` for the base, so the fixture needs no git.

### (3) The fixtures and the tests {mechanical}

- `scripts/gate-tests/check-release-bump/bad/` — `args` becomes `posts disposition.txt`, and `disposition.txt` carries the file's header and two lines for one iteration; `expect.txt` gains the finding's line. `good/` — `args` becomes `posts disposition.txt`, its `disposition.txt` one line each for two iterations.
- `scripts/gate-tests/check-release-bump.test.sh` — a line rewritten in place across two commits passes, and two lines for two iterations pass.
- `scripts/gate-tests/check-release-change-declared/bad/` — `changes.txt` gains an `M` record for `alpha-kit/gate-tests/check-beta/bad/expect.txt`, the case dir and `base/` each carry it with the case dir's holding one non-blank line more, and the case dir carries `alpha-kit/checks/check-beta.gate`; `expect.txt` gains the class G finding and its count moves. `good/` gains the reworded gate and the declared one delta 2 names, each with its `checks/` descriptor.
- `scripts/gate-tests/check-release-change-declared.test.sh` — a new kit gate, its `expect.txt` absent at a real tag, reds at its own pre-commit and clears with a gates bullet; a `bad/expect.txt` under a root with no matching descriptor is outside the class.
- A fixture tree nested under a fixture case: a case carrying `alpha-kit/gate-tests/<gate>/bad/expect.txt` is not itself a fixture. The runner globs one level under a tests dir (gate-sdk/SPEC.md §run-gate-tests, "Every subdirectory of a tests dir is read as a case pair"), so it never reaches the nested tree; that no other gate walking `gate-tests/` reads it is inferred, and the battery is the oracle.

## Producers and consumers

- **The cardinality rule.** Producer: the close's release-disposition step, writing or rewriting the line. Consumers: `check-release-bump` at precommit and in the battery, red on two lines sharing a first token; the boundary require-check, the pending admission and the outstanding derivation, each of which reads one line per iteration from then on.
- **Class G's trigger.** Producer: the session adding a `bad/` case to a kit gate, in its commit. Consumer: `check-release-change-declared` at that commit's pre-commit and in the battery. Red: a grown `expect.txt` under a kit root with no gates bullet naming its gate. **Its satisfying value:** the gates bullet the build stage already owes for a stricter gate (gate-sdk/SPEC.md §upgrade-smoke), which `check-release-bump` then floors to a minor.
- **Point 5, the narrowing.** Neither delta narrows a corpus: class G widens the gate's changed set, and the cardinality arm adds a finding over a file the gate already reads.
- **Point 6, every member.** The kit roots carrying `checks/` are canon-kit, context-kit, delegation-kit, doctrine-kit, evidence-kit, gate-sdk, guard-kit, lifecycle-kit, queue-kit and site-kit (`ls -d */checks`). Against the base `v0.51.0` no `bad/expect.txt` has changed (`git diff --name-only v0.51.0 -- '*/gate-tests/*/bad/expect.txt'`, no hit), so each member's satisfying value today is no path in the class, and class G lands green. A `bad/` case this iteration's own builds add to a kit gate owes its gates bullet in that build's commit.

## Existing sections updated

Roster probe: `git grep -n 'release-disposition\|One line per iteration\|check-release-change-declared\|Why classes R and T' -- ':!docs/llms-full.txt' ':!docs/*/SPEC.md' ':!docs/posts' ':!TASK-QUEUE.md' ':!.workflow/survey-record.md' ':!docs/check-graph.html'`, read hit by hit. gate-sdk/SPEC.md §The declaration cohort's knob paragraph names the readers of the file and not its cardinality, and the enforcement map's rows name the gates, so neither moves.

- `lifecycle-kit/SPEC.md` — §templates/stages/, the release-disposition step (delta 1).
- `installer/SPEC.md` — §Versioning, the `check-release-bump` paragraph (delta 1).
- `RELEASING.md` — the disposition paragraph (delta 1).
- `native/src/gates/release_bump.rs` — the cardinality arm (delta 1).
- `gate-sdk/SPEC.md` — §check-release-change-declared, its lead paragraph, class G, its reasons and its limits (delta 2).
- `native/src/gates/release_change_declared.rs` — class G (delta 2).
- `scripts/check-release-change-declared.gate` — the coupling and the invariant (delta 2).
- `scripts/gate-tests/check-release-bump/`, `scripts/gate-tests/check-release-bump.test.sh`, `scripts/gate-tests/check-release-change-declared/` and `scripts/gate-tests/check-release-change-declared.test.sh` — the cases (delta 3).
- `docs/gate-sdk/SPEC.md` — generated mirror (all deltas).
- `docs/lifecycle-kit/SPEC.md` — generated mirror (all deltas).
- `docs/installer/SPEC.md` — generated mirror (all deltas).
- `docs/llms-full.txt` and `docs/check-graph.html` — generated, each regenerated by the command its freshness gate prints on red (all deltas).

## Retired spellings

- `Why classes R and T and nothing wider` — delta 2 re-phrases the reason paragraph's lead as the class set widens.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the cardinality arm and class G.
- [ ] **Instruction surfaces: instruction only** — each `// spec:` line in the two modules names the rule it implements, the grounds staying in the SPEC sections.
- [ ] **Merged with no information lost** — each passage is re-phrased in place, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Done move** — `release-record-gates` moves to Done at the build that merges this, a stage before the drain stage.
