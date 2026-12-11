# SPEC amendment: confinement-file-tool-root

Pairs `confinement-file-tool-root`. Rule `worktree_confinement` reads the shell tools only, and engages only where the session's working tree is a linked worktree. An adopter's repro, data-free: an unisolated dispatched agent ran with its cwd in the main checkout while its brief named a task worktree, and it wrote 21 files into the main checkout through the file tools' `file_path`. Nothing refused them. The harness's dispatch tool takes no cwd, and that adopter will not use harness worktrees, so no check keyed on the working tree can fire for that agent. This amendment adds a guard-kit member that holds the file-writing tools to the rule's predicate. It also adds a **declared confinement root**, which the dispatcher writes into the dispatch at launch and which both the member and the shell rule read, and a delegation-kit dispatch rule that holds an unisolated mutating dispatch to declaring one. It spans guard-kit and delegation-kit, so it sits at the root.

**What the tree does today**, each bullet with the probe that settles it:

- No kit rule confines an edit or write tool's path. The hook table's members on Edit and Write are `tool-guard`, which runs the consumer's command and no rule of the kit's own, and lifecycle-kit's `workflow-state-guard`, which guards its state file alone. Probe: `grep -n "TOOL_EDIT" native/src/hook/mod.rs`. `binding.rs` names no NotebookEdit or MultiEdit constant.
- The edit tools' path fields are `file_path`, and `notebook_path` for NotebookEdit, in one crate roster that drift-kit's manual-ops meter reads. Probe: `grep -n "EDIT_TOOLS" -A 5 native/src/emit/manual_ops.rs`.
- A hook payload carries `agent_id` only inside a dispatched session. The dispatch payload carries the prompt, and no hook payload after it carries that prompt. Probe: delegation-kit/SPEC.md §The delegation model, *The chokepoint*, and `grep -n "CHILD_ID\|DISPATCH_PROMPT" native/src/hook/binding.rs`.
- A dispatched child's transcript is `<session>/subagents/agent-<agent_id>.jsonl`, and its first line is a `user` record whose `parentUuid` is null and whose content is the dispatch prompt verbatim. Probe: `head -1` of the newest file under a session's `subagents/` dir, compared with the dispatch that started it (2026-12-11, one child). The census and the task-economics join already locate a child's transcript by its id (`grep -n "SUBAGENTS_DIR" native/src/sessions.rs`).
- A dispatch guard rewriting the prompt is declined. Probe: delegation-kit/SPEC.md §The delegation model, the paragraph on an isolated read-only child's return-value obligation.

## What changes

### (1) The declared confinement root {design-bearing} {user-facing: the entry's deliverable (b), a launch-written root the arm reads}

**Not yet applied.** guard-kit/SPEC.md gains a section, *The declared confinement root*, after §Untrusted downloads:

> A dispatcher that sends an agent to work in a directory the harness cannot start it in declares that directory in the dispatch prompt, on a line of its own: `confinement-root: <absolute path>`. The value is the consumer's, written by its dispatcher at each launch. The kit holds the key's spelling and no value.
>
> **Why the prompt.** The dispatch tool takes no working directory and no environment. The prompt is the one value the dispatcher writes that the child's session keeps, and the harness records it as the first line of the child's transcript before the child's first tool call. A record the dispatcher wrote to a file after the dispatch returned would race a child that is already writing, and it would need the child's id, which the dispatcher learns only from the dispatch's return. A record the child wrote itself is a request, and nothing refuses a child that skips it. The declaration is keyed to one child by construction. It survives a resume, which appends to the same `agent-<agent_id>.jsonl` with record 1 still the launch prompt verbatim (one resume probed, 2026-12-11), and it survives a compaction only if a compaction keeps the first record. The compaction half is unmeasured: the Definition of Done's measured-binding item checks it where a compacted child can be reached, and states it as an honest limit where none can.
>
> **The read.** A payload carrying `agent_id` is a child's. The child's transcript is the file `agent-<agent_id>.jsonl` under the session's `subagents/` directory, located the way the census locates it. The first record's content is the prompt. Its first line that opens with `confinement-root:`, after any leading blanks, gives the root, which is the rest of the line with surrounding blanks trimmed. The root is held to gate-sdk/SPEC.md §The path-dialect contract's rooted test and folded lexically, with `..` resolved. The read is one function, `native/src/guard/confinement.rs`, shared by the member of delta 2 and delegation-kit's rule of delta 3. Each reads the declaration's absence, a relative value and a duplicate line in the same way.
>
> - **No declaration** leaves the child undeclared.
> - **A relative value, or a second `confinement-root:` line** is a malformed declaration. A malformed declaration confines every write, so the member blocks and names the line. A typo in the dispatcher's brief then fails closed at the first write and not after twenty.
> - **No transcript at the path, or a first record that does not parse** declines. The member writes an advise naming the path, unenforced for that call, since the harness's transcript layout is a binding the member reads and does not own. <!-- harness-binding: the child transcript's location and first record -->
>
> **Declaring the main checkout** is the explicit unconfined choice. A stage session working the shared tree declares its own checkout, and the member then refuses nothing a working-tree test would.

### (2) `write-confinement-guard` holds the file-writing tools to the rule's predicate {design-bearing} {user-facing: the entry's deliverable (a), file-tool writes into the main checkout refused}

**Not yet applied.** guard-kit/SPEC.md's new section continues:

> **`write-confinement-guard`** is a before-tool-call member on the edit and write tools: Edit, Write and NotebookEdit, and MultiEdit where the harness carries it. It reads each tool's path field from the crate's one roster of edit tools, which is hoisted from the manual-ops meter into `native/src/hook/binding.rs`, so the two readers share one copy. <!-- harness-binding: the edit tools and their path fields --> It applies rule `worktree_confinement`'s predicate (§The generic ruleset): the path is resolved lexically against the payload's working directory, with `..` folded. It is blocked at exit 2 where it resolves into the **main checkout**, meaning under the main checkout's root and outside the session's **own root**, unless it lies under a `GUARD_KIT_SCRATCH_DIRS` member of the main checkout. The member takes the two roots from one of two sources:
>
> - **A declared root** (§The declared confinement root) gives the own root. The main checkout is then the main working tree of the repository that holds the payload's working directory. It applies whatever that directory is, which is the adopter's case, a child whose working directory is the main checkout.
> - **A linked worktree** with no declared root takes the roots as rule `worktree_confinement` takes them. That covers a top-level session started in a linked worktree, whose file-tool writes no rule reads today. It also covers an isolated child, whose writes the harness already refuses (delegation-kit/SPEC.md §The delegation model); the member's block there is the same answer, read off the tree instead of the harness.
>
> With neither source, the member prints nothing and exits 0, and the harness's permission system decides. The block names the path, what it reaches, the own root and where that root came from, and the lawful alternatives: the same file under the own root, and the journal under the main checkout's scratch dir. A refused read of `GUARD_KIT_SCRATCH_DIRS` declines with an advise naming the knob file, as `tool-guard`'s does, since the member's matcher includes the edit that repairs the knob file and a block would stop it.
>
> **Why a member of its own.** `tool-guard` runs the consumer's command and no generic ruleset, and a kit rule on a tool is a member that owns one subject (§Untrusted downloads, *Why a member of its own*).
>
> **Honest limits.** The test is lexical, so a symlink reaches past it, as it does for the shell rule. The member reads the file tools; rule `worktree_confinement` holds the same child's shell to the same root (§The generic ruleset). A dispatcher that omits the line leaves its child undeclared, which delta 3's rule closes where the consumer switches it on.

The member registers in `native/src/hook/mod.rs`'s roster beside `untrusted-read-guard`. It is tree-bound, since its predicate reads a repository, so `init --user` refuses it. `guard-kit/templates/settings-hooks.json` gains an optional block wiring it on `Edit|Write|NotebookEdit|MultiEdit`, and `guard-kit/README.md`'s wiring step names it.

### (3) D8: an unisolated mutating dispatch declares its root {design-bearing} {user-facing: the entry's open question, settled: the dispatcher writes the root and delegation-kit's dispatch guard holds it}

**Not yet applied.** delegation-kit/SPEC.md §The delegation model's rule table gains a row:

| D8 | declared root | `DELEGATION_KIT_REQUIRE_ROOT` is `on`, the dispatch's isolation is not `worktree`, and its prompt carries no well-formed `confinement-root:` line (guard-kit/SPEC.md §The declared confinement root) | block |

and a paragraph:

> **D8 makes an unisolated dispatch name where it may write.** D4 lets a declared mutating type dispatch unisolated, and that child then writes with the dispatcher's own reach. D8 holds the dispatch to declaring a root, so guard-kit's `write-confinement-guard` can confine its file-tool writes. The dispatcher writes the declaration and the guard never does, because a guard that authors dispatch text is declined on the return-value paragraph's ground, and only the dispatcher knows the directory. A malformed line blocks with the line named. A dispatch that declares the main checkout passes, the explicit unconfined choice. `DELEGATION_KIT_REQUIRE_ROOT` is `on` or `off`, `off` by default, and its table validator refuses any other value. The reader is guard-kit's function, so the two kits cannot disagree on what a declaration is. D8 runs after D4: an undeclared type unisolated is refused for that first, and D8 judges a dispatch D4 let through.

D8 enters the order paragraph, the read-fails table's rows naming the rules a fault leaves unenforced, §Layout and configuration's knob roster and `templates/delegation-config.knobs`. `delegation-kit/templates/agent-execution.md` gains one instruction in its dispatch-shape rules: an unisolated dispatch briefed to a directory names that directory on a `confinement-root:` line.

### (4) Rule `worktree_confinement` takes the declared root {design-bearing} {user-facing: lead decision 2026-12-11, not a ruling: the arm and the root are one need for the adopter, and a stray shell write is the same defect as a stray file-tool write}

**Not yet applied.** guard-kit/SPEC.md §The generic ruleset, rule `worktree_confinement`, is re-phrased so that the rule applies from either of the member's two sources (delta 2):

> The rule applies from a session whose working tree is a linked worktree, and from a child whose dispatch declares a root (§The declared confinement root). Under a declared root, the session's own root is that root, and the main checkout is the main working tree of the repository holding the payload's working directory. The rest of the rule is unchanged and reads the same for both sources: the path words, the scratch exemption, the admitted read, the corrective and the predicate the grants take. A malformed declaration leaves no own root, so every main-checkout path word outside a scratch dir blocks, the admitted read excepted. With no transcript at the child's path, the rule reads as it does without a declaration, silently. The member's advise on the file tools reports the missing transcript, and an advise on every shell call would bury it.
>
> **Relative words under a declared root.** A path word resolves against the payload's working directory, as it does today. A child whose working directory is the main checkout therefore reads every relative word into the main checkout, and the rule blocks it. The corrective names the two spellings that reach the root: an absolute path under it, and `git -C <root>` for a git walk. The rule does not track a leading `cd`, because a word read against a directory the shell only reaches at run time is an inference, and the predicate is lexical.

The rule's honest limits gain one: a declared child's command that acts on its working directory without naming it, such as a bare `git commit` or a build tool, acts in the main checkout, and no path word shows it. That is the existing limit on a program that writes a path it computes, reached here by the working directory rather than by the program. The decision table gains no row, since its sandbox carries no transcript, and the worktree-confinement suite gains the declared cases (delta 5).

### (5) Tests and the release declaration {mechanical}

**Not yet applied.**

guard-kit/SPEC.md §Testing gains `gate-tests/write-confinement-guard.test.sh`. The suite builds a main checkout with a linked worktree, as the worktree-confinement suite does, and a sandbox sessions dir holding a child transcript whose first record declares a root. Its cases:

- **Blocked:**
  - a declared child's Write and Edit into the main checkout from the main checkout as its working directory;
  - a NotebookEdit's `notebook_path` there;
  - a `..` traversal from the root into the main checkout;
  - a write from a linked worktree into the main checkout with no declaration;
  - a malformed declaration's every write: a relative value, and a duplicate line.
- **Passing:**
  - a write under the declared root, a nested worktree included;
  - a journal write under the main checkout's scratch dir;
  - a write outside the main checkout altogether;
  - a payload with no `agent_id` in the main checkout;
  - a child whose prompt declares the main checkout.
- **Declining with an advise:** a child id with no transcript.

`gate-tests/worktree-confinement.test.sh` gains the declared cases, driven from the main checkout with a payload carrying a child id whose transcript declares a root:

- **Blocked:** a `touch` of a main-checkout path, a relative word, a redirect into the main checkout, and a `git -C <main>` mutation.
- **Passing:**
  - an absolute write under the declared root;
  - `git -C <root>`;
  - a journal append under the scratch dir;
  - the admitted read over the main checkout;
  - the same commands with no child id.
- **A malformed declaration** blocks a write under the would-be root's main-checkout siblings and admits the read.

delegation-kit's `usage-tests/dispatch-guard-cases.tsv` gains D8's firing and non-firing rows: switched on and unisolated with no line, a relative line and a duplicate line block; a well-formed line, an isolated dispatch and the switch off pass.

`.workflow/release-declarations.md` gains a behavior bullet. A new optional member, `write-confinement-guard`, refuses a file-tool write into the main checkout from a session in a linked worktree, or from a child whose dispatch declares `confinement-root:`. The shell guard's rule `worktree_confinement` refuses such a child's shell writes there too, and reads its relative words against its working directory. A new switch, `DELEGATION_KIT_REQUIRE_ROOT`, holds an unisolated dispatch to declaring a root. The declaration does nothing until a consumer's dispatcher writes it, and the switch is off by default.

## Producers and consumers

- **The `confinement-root:` line** (new). Producer: the consumer's dispatcher, at each unisolated launch. Consumers: the shared reader, then `write-confinement-guard` (delta 2), D8 (delta 3) and rule `worktree_confinement` (delta 4).
- **The child's transcript first record** (existing artifact, new reader). Producer: the harness. Consumer: the shared reader. The census and the task-economics join already locate the file. The first record is a harness binding, marked.
- **The edit-tool roster** (existing, relocated). Producer: `native/src/hook/binding.rs`. Consumers: the manual-ops meter and the new member.
- **`DELEGATION_KIT_REQUIRE_ROOT`** (new knob). Producer: the consumer's knob file. Consumer: D8.
- **Point 4 (field readers).** The roots the predicate takes are read today by rule `worktree_confinement` alone, and every grant taking its test as a predicate reads them through it: rules `abs_script`, `brace_glyph`, `truncate_scratch`, `append_scratch`, `ro_pipeline`, `bounded_wait`, `bounded_write` and `git_rewrite`. The declared root reaches all of them through the rule's one test, and the new member and D8 read it through the shared reader.
- **Point 5 (narrowing).** The member and D8 are off until wired and switched on. Rule `worktree_confinement` narrows only for a child whose dispatch carries a `confinement-root:` line, which no dispatch carries before this lands: such a child's shell calls naming a main-checkout path now block. A consumer that wires the member gains a refusal on file-tool writes from a linked worktree into the main checkout, which an isolated child already met at the harness.

## Existing sections updated

- `guard-kit/SPEC.md`: the new section *The declared confinement root* (deltas 1 and 2), §Layout and configuration's gate-tests roster (delta 5), §Testing (delta 5), and rule `worktree_confinement`'s applicability, roots, corrective and honest limits (deltas 2 and 4).
- `native/src/guard/rules/reach.rs`, `native/src/guard/rules/grants.rs` and `native/src/hook/shell_guard.rs`: the declared root as the own root, and the payload's child id passed to the rule (delta 4).
- `guard-kit/README.md`: the wiring step (delta 2).
- `guard-kit/templates/settings-hooks.json`: the optional block (delta 2).
- `native/src/guard/confinement.rs`: the shared reader, a new module (delta 1).
- `native/src/hook/write_confinement.rs`, `native/src/hook/mod.rs` and `native/src/hook/binding.rs`: the member, its registration and the hoisted roster (delta 2).
- `native/src/emit/manual_ops.rs`: reads the hoisted roster (delta 2).
- `native/src/hook/dispatch.rs`: D8 (delta 3).
- `delegation-kit/SPEC.md`: §The delegation model's table, the order paragraph, the read-fails rows, D8's paragraph and the knob roster (delta 3), and the honest-limits paragraph that says the file-tool refusal is harness behavior and the shell rule confines only a path the command names, which gains the member and the declared root for an unisolated child (deltas 2 and 4).
- `delegation-kit/templates/delegation-config.knobs` and `delegation-kit/templates/agent-execution.md`: the knob and the instruction (delta 3).
- `delegation-kit/usage-tests/dispatch-guard-cases.tsv`, `guard-kit/gate-tests/write-confinement-guard.test.sh` and `guard-kit/gate-tests/worktree-confinement.test.sh`: the cases (delta 5).
- `.workflow/release-declarations.md`: the behavior bullet (delta 5).
- `docs/guard-kit/SPEC.md`, `docs/delegation-kit/SPEC.md` and `docs/guard-kit/README.md`: the generated mirrors, regenerated by `--emit docs-mirror --write` (all deltas).

## Retired spellings

- None — every delta adds a member, a rule, a knob or a declaration and renames nothing, and the hoisted roster keeps its name.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the declaration, the member, D8 and the shell rule's declared root.
- [ ] **Measured binding**: build dispatches one unisolated child whose prompt declares a root and whose first act is a Write into the main checkout, with the member wired in a scratch settings file. The block is read off the child's return. The measurement also covers a **resumed** child: the same child is resumed after its first return and its first act is again a Write into the main checkout, the block read off the resumed return, and the child's `agent-<id>.jsonl` is read to show it grew by appending with record 1 still the launch prompt verbatim. A **compacted** child is measured where one can be reached; where none can, delta 1's claim that the declaration survives a compaction stands as inferred, not run, and build records that as the honest limit rather than as a verified property. Where the transcript first record or the payload's session fields read otherwise than delta 1 states, build stops and escalates rather than adapting the carrier.
- [ ] **Instruction surfaces: instruction only**: the agent-execution template gains one instruction and no grounds.
- [ ] **Merged with no information lost**: the declaration grammar is stated once, in guard-kit, and D8 cites it.
- [ ] **Amendment deleted**: this file is removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated**: `check-amendment-retired-spelling` runs clean.
- [ ] **Entry moved**: `confinement-file-tool-root` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the guard-kit gate tests, the dispatch-guard cases, the crate tests and the battery. Its Windows-path handling rides the closing push's binding legs.
- [ ] **This repo's wiring**: wiring the member into this repo's `.claude/settings.json` is a settings edit made on the operator's behalf, so build prepares the diff and the operator confirms it.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
