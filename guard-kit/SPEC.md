# guard-kit — permission-friction reduction for agent sessions

A command no allowlist entry matches is not refused: it is decided **out of band**, by whatever a harness does when nothing matches, interrupting a human or running a model to judge the call. Nothing about that decision lands in the transcript, so the agent cannot notice, count or fix the friction it causes. It is paid per call, in the operator's attention or in latency and tokens, and compounds as the command surface grows. The kit closes the loop:

- a before-tool-call guard (gate-sdk/SPEC.md §The hook contract) decides at call time: it refuses a short list of acts that cannot be undone, allows a read-only pipeline and logs every call it leaves to the harness;
- a scanner ranks the logged prompt sources;
- a curation pass keeps the committed allowlist durable and the per-user overlay small;
- a recurring close-stage triage step makes the loop a habit rather than a one-off cleanup.

The kit carries the shell guard with its harness-generic ruleset and its consumer-rule seam, and the triage tooling; every project-specific rule is consumer content (§Out of scope). Its runtime surfaces are mostly hook members and advisory arms of the gate binary rather than `gates.list` members. It registers one gate, `check-door-binding` (§check-door-binding), which holds the provenance seam on the ruleset's own placeholder spellings, and otherwise follows gate-sdk's layout and smoke conventions without depending on its registry. [`README.md`](README.md) is the usage tier in front of this file.

## The friction loop

1. **Call time** — the shell guard (`--hook shell-guard`, wired as the before-tool-call hook on the shell tools, gate-sdk/SPEC.md §The hook contract) inspects each command: refuse, advise, allow, or fall through. Every fall-through, exactly the set of commands decided out of band, is appended to the friction log, the only record of those decisions.
2. **Close time** — `run-gates.sh --emit scan-prompts` filters the log against the committed allowlist and ranks what survives by command pattern (§scan-prompts states the local-overlay upper bound). Each recurring pattern is resolved by the **triage criterion** (below). `--emit-compare-settings-allow` (§compare-settings-allow) lists the local-overlay entries a committed glob already grants or that name a script that does not exist (the prune sets), those a declared probe proves too broad (the narrowing set), and five classes of defect in the user-level settings file. Then the log is drained, its named reclaim path.
3. **Steady state** — friction low and justified: the committed `settings.json` carries every durable pattern (reviewable, shared), and the local `settings.local.json` stays near-empty.

### The triage criterion

Allowlist and guard are two tools with distinct jobs — resolve each recurring pattern by the criterion, never by defaulting to the allowlist:

- **Allowlist** (a shell rule in the committed settings, gate-sdk/SPEC.md §The hook contract) when the command is safe *and already in the form to reinforce* — static, glob-matched, declarative.
- **Guard rule**, written in the project's own rules (§Consumer rules), for a harmful act the kit does not list, or where the allow or deny needs logic a static glob cannot express.
- **Habit change** (a noted convention) for true one-offs.

Note: the harness matches the allowlist **per segment** of a compound command, so a glob on the core command does not cover the `echo` banners, `wc`, redirects or `;`-chained diagnostics around it: one unmatched segment takes the whole line off the match path. So the read-only banner and diagnostic tools an agent habitually chains are themselves legitimate allowlist entries (§The recommended allowlist names them); allowlist them, or run the core command bare.

A harness may match no entry against a command for its shape, one holding an expansion or a write redirect among them. An allowlist entry is then unavailable, so the pattern is resolved by a habit change or left standing as measured friction. A standing row is an honest outcome, not an unfinished triage.

### The recommended allowlist

`templates/settings-allow.json` is a recommendation to merge by hand, entry by entry, into the committed settings file's allow list, as a **union**: an object merge that replaces the array drops every grant the consumer already had. Its entries are spelled in the shipped binding's rule grammar (gate-sdk/SPEC.md §The hook contract), so an adopter on another harness writes each pattern as its own binding's shell rule. Nothing in the kit writes it, since a grant is the consumer's security decision (§compare-settings-allow's impact criterion rates a committed widening high-impact). Each entry is there for a stated reason and reaches a stated set:

- **The gate binary, bare and with arguments, spelled as the placeholder `@GATE_SDK_NATIVE_BIN@`.** This is what a session runs: every gate and every arm are reached through it. **It ships as a placeholder rather than a path, for two reasons.** `GATE_SDK_NATIVE_BIN` is per-consumer, so a kit file carrying its resolved value would publish an adopter's install location as if it were kit mechanism: the provenance seam, held by `check-door-binding`'s seam assertion (§check-door-binding). And an entry the adopter has not resolved must match **nothing**. A permission pattern is compared against a literal command and `@GATE_SDK_NATIVE_BIN@` is no command, so forgetting the step costs a permission prompt rather than a silent grant. Resolve it to the value your `gate-sdk-config.knobs` gives the knob, spelled as a command: the binary prints it with `--emit knob-values GATE_SDK_NATIVE_BIN`, and gate-sdk's `gate_native_bin_spelled` is the one owner of that spelling (gate-sdk/SPEC.md §lib/gate.sh).
- **The front-end, bare and with arguments, beside the binary.** The binary and the front end are two different programs, and granting one is not granting the other. A clone reaches the front end before its first build, when there is no binary to name, and a session running the front end spawns it (gate-sdk/SPEC.md §run-gates). The kit's hook wiring is no ground for the pair: a hook the harness starts is not a command a session runs, and the shipped registrations start the binary. Its reach is the whole front-end, including:
  - `--scratch-run`, which runs a scratch script under that arm's echo control;
  - `--rewrite`, which rewrites files inside the repository under its own bounds (§rewrite);
  - `--install-hooks`, which places the git hooks in the clone;
  - every `--emit … --write` mode that regenerates a tracked projection.
- **`git rm -q`**, the exit rule `rm_tracked` prints, spelled as it prints it. Its reach is deleting and staging tracked paths, which is recoverable from the last commit. Rule `discard_uncommitted` refuses its force flag over a file with local changes whether or not a grant matches.
- **The banner and diagnostic tools** an agent chains around a core command: `echo`, `wc`, `grep`, `ls` and `command -v`. They keep a chained core command on the match path (§The triage criterion), and they read or print. A redirect on them is a file write the harness checks against the target, not against these entries. **The criterion for this set is that a utility has no write or execute form of its own**, meaning nothing it can do beyond what the harness separately checks. So `find` (`-exec`, `-delete`), `awk` (`system()`, `print >`), `xargs`, `sed` and every interpreter stay out however habitually they are chained, and a rewrite has `--rewrite`, not a grant. The front-end and `git rm -q` above are each granted for its stated reach, not members of this set. **The honest limit** is that a Bash read grant reaches paths a harness file-read rule may deny, so a consumer holding such rules drops `grep` and `wc` here rather than widening around them.

**Deliberately absent, so a reader does not re-derive it:**

- A no-argument twin beside an entry whose only `*` closes it after a space. The harness grants the bare command on that entry alone, and the kit's own readers of an entry read it so too (§The shell guard).
- The harness's built-in read-only `git` subcommands, which need no entry.
- A read-only pipeline's output into a scratch dir. The grant `ro_pipeline` covers its literal spelling from the hook, where no settings entry can reach it.
- The harness's file tools. The harness's own permission mode governs them, and this recommendation adds no `Edit` or `Write` grant on a consumer's behalf.
- A blanket `git` grant. It reaches a force push in a spelling the guard does not read (§The plain read).

**The template assumes the kits are vendored at the repository root**, and where `check-settings-paths` is registered it holds the front-end literal once merged. The set is hand-authored, and the one invariant a hand-authored set can break, the guard refusing a form the template grants, is held by the consumer smoke (§Testing). The smoke resolves the placeholder the way an adopter does and then **executes** the door it granted: a grant that parses is not a grant that spawns, and the union assertion beside it proves only the former.

## The shell guard

**The shell guard refuses a short list of acts** (§The generic ruleset), each because its loss cannot be recovered or falls on work the command does not name. It steers no spelling. Every other call passes to the harness's own decision. A project's own rules run first (§Consumer rules).

**What it does not cover:**

- A listed act in a form the guard does not read (§The plain read) passes to the harness's decision. Where a model makes that decision, it reads the whole call.
- An allow entry, the consumer's or the kit's, runs a matching call with no model reading it. The list is read first and refuses whether or not one matches. A listed act in an unread form under a broad entry meets only §The unread posture's stricter set. `--emit compare-settings-allow` reports an entry that grants a program able to write or execute.
- A script file, an alias, a function, a coprocess and a program that runs another, `xargs rm -rf` among them, are never opened.
- PowerShell's curly quotes, and an assignment there such as `$x = git push -f`, are not read as that shell reads them.
- A hard link shows no other path. A write through one that shares a file with the main checkout reads as a write to the link.
- Rule `untrusted_bundle_read` reads a word as it stands, so a file named inside an option, `grep --file=<path>`, passes.

A payload that does not parse, or a tool the guard has no reader for, passes with an advise naming what was not enforced. A refused knob read blocks every call and names the file. A fault inside the guard passes the call and says what it did not enforce (gate-sdk/SPEC.md §The harness-integration arm).

The before-tool-call guard is a harness-integration member of the gate binary, `--hook shell-guard`, started by the harness with no shell between, as every shipped hook registration is (gate-sdk/SPEC.md §The harness-integration arm). `templates/settings-hooks.json`'s `Bash|PowerShell|Monitor` matcher group names the binary `GATE_SDK_NATIVE_BIN` names under `<project-dir>` as its `command`, with `--hook shell-guard` as its `args`. So an absent binary declines through the harness, and a session that entered a linked worktree starts the main checkout's binary.

**The template spells the binary as the placeholder `@GATE_SDK_NATIVE_BIN@`**, on the allow template's grounds (§The recommended allowlist): the knob's value is per consumer, and `check-door-binding`'s assertion B bars a path to the binary from a kit template. The two templates resolve it by different rules, so each `//` note states its own file's:

- **Here**, the knob's value as the binary prints it, minus any executable suffix, under the project-directory prefix, so one committed settings file serves a Windows and a POSIX clone alike. The harness starts a suffix-less path as the file carrying the host's suffix. A value that is absolute replaces the whole `command`, the prefix with it.
- **In the allow template**, the value *spelled as a command*, with its relative-command prefix, which a hook `command` must not carry.

**An unresolved placeholder here is a guard that is off**, where in an allow entry it only costs a prompt: the harness cannot start the command and lets each call through. `check-settings-paths` reds it where it is registered (context-kit/SPEC.md §check-settings-paths).

**The note names the harness's `onFailure` field** as the adopter's own choice for a hook that should refuse when its program cannot start. The field is stated at the tier it was read at: the harness's published changelog adds `onFailure: "block"`, *a hook that can't start … blocks the action*. No session ran under it here, so the note tells the adopter to try it before relying on it.

<!-- harness-binding: the sentence that declares the binding -->
**The path is anchored at the harness's project directory**, because a hook or statusLine command runs in the session's current directory, which the session's own `cd` moves. The harness substitutes the variable into a hook's `command` and sets it for a shell-form one. Kit prose writes that variable `<project-dir>`, since its name is each harness's own. The binding table spells it (gate-sdk/SPEC.md §The hook contract), the wiring templates and the plugin carry that spelling, and a consumer on another harness substitutes its own. So every kit wiring takes this anchor — the guard hooks here, context-kit's session-start template and delegation-kit's statusLine step. The variable holds the launch directory and a `cd` leaves it there, and project settings load only in a launch at the root, so there it names the root with no spawn. The member then reads its tree from the toplevel it resolves itself, never from the directory the hook started in.

The member is `native/src/hook/shell_guard.rs`, over the reader, the list and the grant under `native/src/guard/`. Its knob slice is every `GUARD_KIT_*` knob a rule, a log or the prior-art advisory reads, `GUARD_KIT_CONSUMER_RULES_CMD` (§Consumer rules), and `GATE_SDK_WORKFLOW_DIR`, which the log defaults derive from.

The member speaks the harness's before-tool-call hook protocol, whose exit-status contract grounds every rule below:

- **exit 2** blocks the call and feeds stderr back to the agent;
- **exit 0** is no decision;
- **every other non-zero status, 127 included, is a non-blocking error after which the call proceeds**, with a `hook error` notice on the first run alone; a `statusLine` command's non-zero status only blanks the line.

**The call**, in order:

1. The member reads stdin whole, once. An absent or empty payload exits 0 with nothing written: no harness sends one, so it marks a hand run, and an advisory there is noise. A payload that is present but does not parse exits 0 with an advisory naming the parse failure.
2. On any payload that parses, the consumer stage runs first, whatever the tool (§Consumer rules), and a consumer decision ends the call.
3. The payload's tool name selects the **shell**: bash for the bash shell tool and the Monitor tool, PowerShell for the PowerShell one. Any other tool name exits 0 with an advisory naming the tool. The advisory says the shell guard serves the bash, PowerShell and Monitor tools, and that a matcher reaching another tool is wired to the tool guard (§The tool guard). A shell tool's payload whose tool input carries no command string exits 0 with an advisory naming the missing field. A Monitor call with none, its `ws` form, runs no shell and exits 0 in silence. None of these is logged, and a consumer-stage fault rides any of them. The command read is the tool input's command with its trailing newlines stripped.
4. The knobs are read, and a bash call's prior-art note is computed (§The prior-art advisory).
5. The list's rules run in order, but for those `GUARD_KIT_OFF_RULES` names, and the first that refuses ends the call (§The generic ruleset). An act that was read over a target that was not is resolved by §The unread posture.
6. A call no rule refused is tested for the one grant (§The generic ruleset).
7. A call nothing decided appends its fall-through line to the friction log and exits 0. A note computed on the way rides whatever verdict the call gets, and stands as an advise of its own where there is none.

**A Monitor call** meets every rule as the same command through the bash tool does. It is never logged as a fall-through: the friction log's lines are the bash and PowerShell tools' calls, which §scan-prompts turns into allowlist candidates spelled for those tools, and a Monitor call's grant is the harness's own form, never measured here. **Honest limit:** a Monitor command is read as bash on every host, on the harness's statement that the script runs in the bash tool's shell environment.

**The verdicts,** each rendered through the crate's hook-JSON serializer (gate-sdk/SPEC.md §The non-gate arm) and never quoted by hand:

- A **block** is exit 2 with `shell-guard: <message>` on stderr. The message names what would be lost and the form that keeps it, and closes with the rule's name in brackets, so the why of a rule rides to the agent in the refusal itself, and a reader can name the rule in `GUARD_KIT_OFF_RULES`.
- An **allow** is a silent grant via the allow envelope.
- An **advise** allows, feeding a note back in the context envelope.

The guard itself never rewrites a call. A consumer's rule may (§Consumer rules).

**The fall-through line** is one line per call: `\`, newline and tab are encoded as `\\`, `\n` and `\t`, and the line is cut to the harness's analysis bound plus one character. A PowerShell call is written as `PowerShell`, a tab, then the encoded command. The encoding leaves no raw tab in a line, so the tab marks the tool and a line without one is a Bash line (§scan-prompts). It is appended to `GUARD_KIT_LOG` best-effort and never affects the decision.

**Knobs resolve in process**, from the static table and the consumer's knob file, with no spawn. **A refused knob read keeps the guard's block**, with the refusal's own text: a malformed knob file or a set-but-missing `GUARD_KIT_KNOB_FILE` blocks every command until the file is repaired. The harness-integration class declines instead, writing its reason to stderr and exiting 0, on one ground: a malformed *unrelated* knob would wedge every guarded call (gate-sdk/SPEC.md §The harness-integration arm). That ground does not reach here: the refused file is guard-kit's own, and its repair tool, the Edit tool, is a call this member never sees, so the block wedges nothing it cannot also clear.

**A closing wildcard in an allow entry** is read as the harness reads it. The prefix idiom's `:*`, and a sole closing ` *`, match the head alone or the head followed by a space, never a longer word that only begins with it. Any other pattern is a shell glob over the whole text. The reading is `guard::allow_match`, shared by §scan-prompts and §compare-settings-allow, the two readers of an allow entry here.

### The plain read

One reader serves both shells, with the shell as a parameter. It reads a command into segments and answers for each one its words, its redirects and its working directory. It never runs or expands anything. The reader is `native/src/guard/plain.rs`, and git's own grammar is `native/src/guard/git.rs`.

- **Blanks** are the shell's own: space, tab and newline in bash, where any other whitespace is part of a word. A backslash-newline there is no character at all, in an operator or a name too.
- **Segments** split at an unquoted newline, `;`, `&&`, `||`, `|`, `|&` and `&`. A comment is dropped. A heredoc's body and a here-string are data and hold no segment, a substitution in an unquoted body included. The end word is read as any other, its quotes removed, and nothing in it is expanded. Only a quoted delimiter makes a body literal, which decides the line it ends at. A leading group mark or keyword (`(`, `{`, `!`, `if`, `then`, `else`, `do`, `while`, `until`, `time`) is stepped over, so the body of a loop or a `case` is read. The body of a function, `[[ … ]]` and `(( … ))` are not.
- **A word** has a value where it is bare, quoted, escaped or a join of those. A word holding an expansion, a substitution or a brace list is **open**, and so is one holding a bare glob, whose pattern is kept. An open word keeps its **lead**, the literal directory ahead of its first open character. `~`, `$HOME` and `${HOME}` at a word's head are read as the home directory. `$'…'` is read through its plain escapes.
- **The program** is the first word after assignments and the wrappers `command`, `nohup`, `env`, `sudo`, `time` and `timeout <n>`, compared by its last path component. `bash -c`, `sh -c` and `zsh -c` with a literal text are read one level down.
- **git** is read past its own options and their values. `-C` moves the directory, and a `-c` setting counts where the rule asks git. Every rule reads the verb's options through one table of those that take a value. A shortened option, as in `git push --forc`, is each option it may stand for, the destructive first. One that spares a call, as `--dry-run` does, holds until its `--no-` form, and `--end-of-options` ends them all. An option of git's own the read does not know, and a repository named by an option or by an environment variable of the call, leave the target unread.
- **The directory** is the payload's, moved by a literal `cd` for the segments after it. A `cd` to an open word leaves relative words unread from there on.
- **PowerShell** differs in its escape, its quoting and its names: `Remove-Item` and its aliases are `rm`, compared case-blind. A backslash separates a path's parts there where the host's own paths use it.

A construct outside this list makes its segment unread, and an unread segment answers nothing. **The reader is not extended to win a spelling back.** A form is added only for a listed act that a recorded call reached in that form.

**What each piece prevents.** Segments: a listed act behind `cd x &&`. Quoting: a commit message naming `rm` read as one. Open words with a lead: `rm -rf ~/*` and `rm -r src/*`. The wrappers and one level of `-c`: the plain habit forms `timeout 60 git …` and `bash -c 'rm …'`. The directory: a state check asked of the wrong tree.

### The unread posture

`GUARD_KIT_UNREAD_POSTURE` is for a consumer where neither a model nor a person judges the calls the guard passes. It takes two values. **`off`**, the default, passes an unread call to the harness. **`refuse`** also refuses:

- a segment whose program is `git`, `rm` or `find` with a listed act read and its target or its state unread, such as `rm -rf "$DIR"` or `git -C "$X" reset --hard`. An open word that is a glob is read where the rule reads globs. A `git checkout` whose one operand can name a branch passes;
- a program that arrives as text the guard cannot read: a pipe into a shell or an interpreter that names no file, `eval` or a shell's `-c` over an open word, and a shell reading a process substitution.

The refusal says which word was unread and asks for its literal value. A confinement target is not in the set: open words are common in ordinary writes, so a refusal there would be for the spelling. **`advise`** is read as `off`, with the notice of §Layout and configuration.

An interpreter reads its input as its program where no option names one and no operand does; `/dev/stdin` and `/dev/fd/0` name the input itself. *Limit:* one started by a program the plain read does not step over, `exec sh` or `nice sh`, or inside a loop the pipe feeds, passes. So does one that reads `/proc/self/fd/0`, and one named with its version, `python3.12`.

The set uses the plain read as it is. It names forms the reader reports as unread and is no ground for reading one more.

## Consumer rules

A consumer's project-specific block, steer and allow rules are a **command** the shell guard runs first, named by `GUARD_KIT_CONSUMER_RULES_CMD` (§Layout and configuration). The placement is the contract: a consumer rule runs ahead of the generic ruleset and can refine it. A project rule that fires must fire ahead of the generic rule it refines, or the generic verdict wins and the project rule is dead code. So a consumer's rules are none of these:

- a second hook registered beside the guard, whose order against the guard is no contract this kit controls;
- a declarative pattern table in the knob file (gate-sdk/SPEC.md §The extensibility model's DSL ground; a command covers every pattern such a table could hold);
- loaded native code (the same section's plugin ground).

This is a placement contract and a protocol, not rule content: guard-kit ships no consumer rule and no consumer-rule template, and names none. What a project blocks or steers is its own toolchain knowledge and stays in its command, so no rule content crosses into the kit. Neither side of the seam is shell by ruling: the kit side is compiled, and the consumer side is whatever the consumer's command is written in.

**The protocol is the harness's own hook protocol** (gate-sdk/SPEC.md §The hook contract), so a consumer rule command is written like any before-tool-call hook command:

- The member spawns the command's argv once per call, directly and with no shell, before the generic ruleset. The payload bytes go to its stdin as received, and the working directory and environment are inherited. The member runs at the repository toplevel, so a relative `argv[0]` carrying a path separator resolves there, whatever directory the session is in. Under a project designation it resolves in the designated project. Away from the session's project the command starts in the project its knobs come from (§Layout and configuration), and a rule reads the call's own directory from the payload's `cwd`. <!-- harness-binding: the payload field naming the call's directory --> A command that exits without reading all of its stdin still ran, and its exit status decides.
- **Exit 2** blocks: the child's stderr is relayed verbatim, the member exits 2, and the generic ruleset does not run.
- **Exit 0 with a note** is a reminder that decides nothing: stdout parses as a JSON object whose one key is `guardKitNote`, holding a non-empty string. The generic ruleset runs, and the note rides its verdict as a fault does, ahead of every other note.
- **Exit 0 with any other stdout** is the consumer's decision. The member relays stdout verbatim and exits 0 when it parses as a JSON object, an allow, an advise or a rewrite; the generic ruleset does not run, and no fall-through is logged.
- **Exit 0 with stdout that is empty or only whitespace** is no decision, and the generic ruleset runs.
- **A fault** is any other exit, a failed spawn, stdout that does not parse as a JSON object, or an object carrying `guardKitNote` beside another key or holding anything but a non-empty string under it. It is loud and never silent, and it never stops the generic ruleset: a fault costs the consumer's rules for that call and nothing else. The member runs the ruleset and carries the fault on its own output:
  - appended to a block's stderr;
  - as the context field, after every other key, on an allow envelope;
  - appended to a generic advise's context on a new line;
  - as an advise naming the command and the fault when the ruleset decides nothing, a call that still logs its fall-through line.

The member reads `GUARD_KIT_CONSUMER_RULES_CMD` first on every payload that parses, and a refused read blocks, as §The shell guard's knob posture does. An empty value is no consumer stage.

**What a consumer command gets from the kit is `--guard-json`**, a top-level flag of the gate binary that resolves no knob, since every value it needs arrives as argv or stdin. Every mode exits 0 but a usage error, which exits 2. Every mode writes LF on every host; a read that finds nothing prints nothing, which its caller reads as the absent field.

- **`field <path>`** reads a payload on stdin and prints the value at `<path>`: a string bare, a number or boolean as JSON spells it, and nothing for null, an absent path, an object, an array, or a path outside the grammar. The path is the crate's pin-path grammar (context-kit/SPEC.md §check-settings-pins) — `.name`, `[N]` and `["key"]` steps — and a step jq's own type rules refuse reads as absent. **`field-or-empty <path>`** is the same except that `false` also prints nothing — `jq -r '<path> // empty'`.
- **`view <view>`** reads a payload on stdin and prints one view of its tool input's command, read as the member reads it, with its trailing newlines stripped. `raw` prints the command and `dequoted` its quotes removed. `masked` drops comments and replaces a quoted span by `SQ` or `DQ` and a heredoc's body by `HD`. That is the quote- and heredoc-inert surface §Writing a consumer rule tells a rule to match on, without a JSON parser of its own. The spellings `sq`, `hdq`, `sq hdq`, `sq dq hd` and `sq dq hdq`, as one operand or as separate words, print that same view. Any other spelling is a usage error. It prints nothing for a tool the guard has no reader for, a payload that does not parse, or an empty command.
- **`words`** reads the same command and prints the words of the plain read (§The plain read), one line per segment. A line is each word's value, an open word as it is written, the words joined by a tab. A backslash, a tab and a newline in a value print as `\\`, `\t` and `\n`, the fall-through line's encoding (§The shell guard). A segment with no word is an empty line, and a heredoc's body is on none. It takes no operand. It prints nothing wherever `view` does, and for a call where any segment is unread. A rule comparing a word whole reads it here: the masked view replaces a quoted word with a mark, and the dequoted view is one string, in which a quoted value naming a flag reads as the flag.

**Placement is a verification decision before it is a seam one.** The generic ruleset carries §Testing's decision-table obligation: every rule there owes a firing and a non-firing case, and the table is the only instrument that reads a *block* at all. The consumer's rules carry none the kit can hold: a consumer's cases are its own table, run by the same arm (§Testing), and no kit check counts them against its rules. A rule that could sit in either therefore belongs in the generic ruleset.

**Honest limits.** A consumer command that hangs holds the call until the harness's hook timeout; the member sets no timeout of its own. A consumer grant is bounded by its author and not by the generic ruleset.

### The tool guard

**A consumer rule on any other tool is a second command, run by its own member.** `tool-guard` is a before-tool-call member that runs the argv `GUARD_KIT_TOOL_RULES_CMD` names on every call its registration routes to it, under the protocol above. Its matcher is the read, search, glob, edit, write and monitor tools, the set guard-kit/README.md prints. `init --user` registers tree-free members only and refuses this one. A consumer registering it on fewer or more tools edits its own entry's matcher, and the member reads whatever reaches it. The member is compiled and rule-free: it runs no generic ruleset, so the consumer's command is the whole decision. It runs inside a repository, as the shell guard does, since its command is the project's.

- **Exit 2** blocks, the child's stderr relayed verbatim.
- **Exit 0 with a note** prints an advise carrying it, since no ruleset runs behind this member and the harness reads no `guardKitNote` key.
- **Exit 0 with any other JSON object on stdout** is relayed verbatim: an allow, an advise, a deny or an input rewrite, in whatever envelope the harness reads for that tool. `--guard-json advise` and `allow` print the first two.
- **Exit 0 with empty stdout** is no decision. The member prints nothing and exits 0, and the harness's own permission system decides.
- **A fault** is an advise naming the command and the fault, the shell guard's form for a call its ruleset leaves undecided. It never blocks, since a fault costs the consumer's rule for one call and nothing else.
- **An empty knob** runs nothing, and the member exits 0 with no output. **A refused knob read** declines: the member exits 0 with an advise naming the knob file and the refusal, and never blocks. Its matcher includes Edit and Write, so a block would stop the edit that repairs the config. The shell guard can block on its refusal because the repair tool is a call it never sees (§The shell guard).

**The payload reaches the command as received.** A rule reads the tool's name, its input and the child id with `--guard-json field` (`.tool_name`, `.tool_input.file_path`, `.tool_input.pattern`, `.agent_id`). The child id is a non-empty string only inside a dispatched session. A rule keyed to the task a child works on reads the consumer's own tracker through its own verb, which the kit does not ship. <!-- harness-binding: the payload fields a consumer rule reads -->

- **Why a second member, not the shell guard on a wider matcher.** The shell guard's ruleset reads a command, and a tool carrying none would run the whole member for a stage the ruleset never reaches. Its consumer command is also written for shell payloads. A consumer wanting one command for both names the same argv in both knobs, and the command reads `tool_name`. <!-- harness-binding: the payload field that tells the tools apart -->
- **Why no generic ruleset behind it.** The kit's rules on the other tools are members of their own, such as the dispatch guard and the workflow-state guard, each owning one subject. A ruleset here would be a third place a rule about a tool could live.
- **Honest limit, beside another hook.** On a tool another member also guards, the two are siblings under the harness's matcher, as the dispatch and budget guards are. A consumer block there holds, and a consumer allow cannot overrule the sibling's block. The placement contract above, a consumer rule refining the generic one, holds in the shell guard alone.

## The prior-art advisory

A session asked to run a procedure sometimes searches a past run's evidence for the commands that run used, and copies them, where a section of the project's documentation owns the procedure. The advisory meets the search with that section. It is a note and never a decision: it changes no verdict, and a call it notes runs exactly as it would without it. With `GUARD_KIT_PRIOR_ART_ROOTS` or `GUARD_KIT_PRIOR_ART_MAP` empty it is off (§Layout and configuration). The advisory is `native/src/guard/prior_art.rs`.

**When it fires.** A bash command fires the advisory when both of these hold over its words (§The plain read), across every segment:

- **A root word.** Some word's value resolves under a member of `GUARD_KIT_PRIOR_ART_ROOTS`. A value opening `~/` is read against `HOME`, a relative value against the payload's working directory, or the toplevel where the payload names none. Both the value and the member are read with `..` folded by the path fold (§The generic ruleset), and each is compared as spelled and, where a link on it leads elsewhere, as it lands on disk. On Windows a value opening `/` is also compared where the path fold reads its drive or its `/tmp`; a key is matched on the spelling alone. A member matches itself and the paths below it at a component boundary. A relative member lies in the project that supplies the configuration. The disk is asked about no share on a Windows host that the working directory does not stand on, so a path on another one is compared as spelled. The boundary is the one the fold's own separators draw, so off Windows a backslash in a word is a filename byte and never a boundary. A glob character in the value is compared as written, so a glob below a root still resolves under it.
- **A verb word.** Some other word's value contains a key of `GUARD_KIT_PRIOR_ART_MAP`, compared ASCII case-insensitively.

No program roster gates it: the roots are the signal, since the consumer names them as past evidence, and a read of one holding a mapped verb is the slip whichever program reads it, a `grep` alone or a `cat` piped into one. A PowerShell command does not fire it: no measurement has ranked a PowerShell spelling of the slip.

**What it says.** One note per mapped key the command holds, in key byte order, with keys whose values name the same section joined into one note. A map value is `<file>§<heading>`: a path relative to the toplevel, then the heading text. The page is the one in the project that supplies the configuration, for a call made outside it too (gate-sdk/SPEC.md §The harness-integration arm), so a repository the call runs in never supplies the quoted command. The advisory reads the file and finds the first section whose heading text equals the map's heading through canon-kit's procedure-declaration reader (canon-kit/SPEC.md §check-procedure-declaration). So the note quotes the declaration the gate judges, and each note for a section found ends "if the section lacks the step, write it there first":

- a command procedure: the file and heading run this procedure with the declared command, quoted, and the session runs that rather than a past run's commands;
- a steps procedure: the procedure is the steps of the file and heading;
- a section with no declaration, or one declaring no command: the file and heading own this procedure;
- a file that cannot be read, or no section with that heading: a note naming the map entry and what failed, so a stale entry is seen at its first use rather than silently dropped.

**Where it rides.** The note is computed after the consumer stage and the knob read, before the list's rules. It is carried on whichever verdict they return, as the consumer stage's fault is (§Consumer rules): appended to a block's stderr, joined to an advise's context, set as an allow envelope's context, and standing as its own advise when no rule decides. A consumer note, this note and a fault ride together in that order. A consumer decision ends the call before the note is computed, as it ends the generic ruleset, so a consumer rule that decides owns the call whole. A refused knob read ends it too, and leaves no knobs to compute a note from. A call the note alone turned into an advise still logs its fall-through line.

- **Why a carried note and not a rule.** A rule decides and ends the walk. As an advise row it would pre-empt the grant `ro_pipeline` after it, and the search would cost a permission decision it never cost before. A carried note leaves every verdict as the rules return it.
- **Why the declaration is read, not restated.** The map names a section, never a command. The command lives once, on the page the gate judges, so a note cannot quote a command the page does not declare.
- **Why the guard calls a gate module.** The declaration grammar has one home, and a second reader here could quote a command the gate never judged (canon-kit/SPEC.md §check-procedure-declaration).

**The hit log.** Each key that fires appends one line to `GUARD_KIT_PRIOR_ART_LOG`: the UTC timestamp, a tab, the **root**, a tab, the **verb**, a tab, and the **section**. The root is the first `GUARD_KIT_PRIOR_ART_ROOTS` member, in knob order, that a root word resolved under, written as the knob holds it. The verb is the key of `GUARD_KIT_PRIOR_ART_MAP`, as the knob holds it. The section is that key's map value, `<file>§<heading>`. A backslash, a tab and a newline in a value are written as the fall-through line writes them (§The shell guard). It is best-effort and never affects the call.

- **Why a hit log.** A consumer reviews the advisory by its hit count, per verb and per section, and a context note leaves no record a count can read.
- **Why no word of the command reaches it.** The line is built from those three configuration values and the clock alone, and carries no word, operand, path below a root or host from the call. A count needs the verb and the section, and the call's words add only what a consumer must keep private, since a command carries a consumer's private paths and hosts; a log carrying them would make the scratch file a place to scrub. The fall-through log (`GUARD_KIT_LOG`) still carries the command of a call the note turned into an advise, as it does for any fall-through; this contract covers the hit log alone.

The hit log is a capture-tier surface on the friction log's terms, counted and reclaimed at the triage pass, and it declares itself so the tier holds the file the first time the advisory fires:

close-surface: .workflow/prior-art-hits.log advisory reclaim=bash gate-sdk/bin/run-gates.sh --emit capture-drain .workflow/prior-art-hits.log

**Honest limits.** The advisory sees only the call's words. A root spelled through an expansion other than the home directory's is not seen. A `--flag=<path>` operand, or a path the program reads from a file list, is not seen. Links are followed as §Untrusted downloads says, with the limits it states. A verb key is a substring, so a short key notes words that merely contain it. A session that copies past commands from its own context, with no shell read, is the gate's page to answer and no call's.

## Untrusted downloads
**It is off until a consumer lists what is untrusted.** `GUARD_KIT_UNTRUSTED_PREFIXES` and `GUARD_KIT_UNTRUSTED_ROOTS` both default to empty, and a member in either is the switch for both halves.

A file a session downloaded is data from an untrusted source, and the danger is in what reads it: a parser with a flaw, an archive that writes outside its directory, or an interpreter that loads code from beside the script. Rule `untrusted_bundle_read` and the `untrusted-read-guard` member refuse a host-side read of such a file. A session handles it through programs that only move its bytes, and reads it in an isolated environment. Both halves read one predicate, `native/src/guard/untrusted.rs`.

**A bundle path** is a path that either:

- **lies under a root**, a member of `GUARD_KIT_UNTRUSTED_ROOTS`, empty by default; or
- **holds a component opening a prefix**, a member of `GUARD_KIT_UNTRUSTED_PREFIXES`, empty by default. The prefix serves a consumer whose bundles are unpacked into directories it names, such as `bundle-`.

A root and a path are read as §The prior-art advisory reads its roots, a `~/`-led value against `HOME`. A relative path is read against the payload's working directory, and a relative root against the toplevel, or away from the session's project against the project its knobs come from (§Layout and configuration). A link on either is followed, so a download is found by any link that leads to it, and a link to the root is the root. Unlike the prior-art fold, a drive or a leading `\` roots and `\` separates on every host, since PowerShell reads both dialects on every host. The payload's working directory itself is taken as that fold takes it, so one it does not root gives way to the toplevel.

**The shell half reads plain forms.** A segment is refused where one of its words, or the target of an input redirect, is a bundle path that exists on disk, and its program is not a member of `GUARD_KIT_UNTRUSTED_HANDLERS`. An open word is judged by its lead. On Windows a word opening `/` is first read by the path fold (§The generic ruleset), so `/c/…` and, in bash, `/tmp/…` are judged where their native spellings are. A listed root and a file tool's path are not, so a root is written natively. Text inside a pattern, a program or a heredoc is not searched for paths, and a word naming nothing on disk is no read.

**Honest limits of the links.** A `..` after a link is folded before the link is followed, so `<link>/../x` is read beside the link. The disk is read before the command runs, so a link the same call makes is not seen. A path whose links cannot be resolved is compared as spelled. A program that takes only the link, as `git add` does, is refused like any other that is no handler.

**The refusal names the consumer's own handlers**, the members its list adds to the kit's default. Where it adds none, the refusal says that programs which move the file may take it and names the knob.

**At the user level, installing the member is the choice.** `init --user` with `untrusted-read-guard` selected writes `GUARD_KIT_UNTRUSTED_ROOTS[] = ~/Downloads` into the knob file it creates for that member. `update --user` writes the same line over an install made before the default was empty, where the file sets neither knob, so that install stays protected. A file that sets either knob, an empty value included, is the user's and is left alone (installer/SPEC.md).

**`untrusted-read-guard` holds the read, search and glob tools to the same predicate.** It is a before-tool-call member on Read, Grep and Glob. It reads the payload's path fields: a Read's `file_path`, and a Grep's or a Glob's `path`, which defaults to the payload's working directory where it is absent. It also reads a Glob's `pattern` where that is rooted or opens `~/`. Where any of them is a bundle path, the member blocks at exit 2 with the shell rule's message, less the program that rule judged. Otherwise it prints nothing and exits 0, so the harness's own permission system decides. A refused knob read declines with an advise naming the knob file, as `tool-guard`'s does, since a block would stop nothing an edit repairs and the member never sees Edit. <!-- harness-binding: the payload fields the member reads -->

- **Why a member of its own.** `tool-guard` runs the consumer's command and no generic ruleset (§The tool guard), and a kit rule on a tool is a member owning one subject. This member is that subject's owner.
- **Under the tree-free mark** (gate-sdk/SPEC.md §The harness-integration arm) the member runs with no repository. A `~/`-led root resolves against the home, as it does inside one, and the resolved value is held to the mark's absolute rule. A relative root, and a `~/`-led one where the home variable is unset, is a knob fault. The member declines through `hook::decline`, naming `GUARD_KIT_UNTRUSTED_ROOTS` and the value, and judges nothing, since a root resolved against the firing directory would name a different directory on each firing. A Grep or Glob with no `path` reads the payload's working directory, which the harness sends absolute.
- **Honest limit: its shell half is not tree-free.** Rule `untrusted_bundle_read` lives in the shell guard, which reads the main checkout or, outside a repository, the session's project. With neither, a Read of a download is refused and a shell read of it is not. Inside a repository with no `--knobs`, both halves read the same project knob file, as before.

## The declared confinement root

A dispatcher that sends an agent to work in a directory the harness cannot start it in declares that directory in the dispatch prompt, on a line of its own: `confinement-root: <absolute path>`. The value is the consumer's; the kit holds the key's spelling and no value.

**Why the prompt.** The dispatch tool takes no working directory and no environment. The prompt is the one value the dispatcher writes that the child's session keeps, and the harness records it as the first user record of the child's transcript before the child's first tool call. A file the dispatcher wrote after the dispatch returned would race a child already writing, and would need the child's id, known only from that return. A record the child wrote itself is a request, and nothing refuses a child that skips it. Each declaration is one child's: a resume and a compaction append to the same `agent-<agent_id>.jsonl`, so that record stays the launch prompt.

**The read.** A payload carrying `agent_id` is a child's. The child's transcript is the file `agent-<agent_id>.jsonl`, found by the four routes the handback guard takes (delegation-kit/SPEC.md §The handback guard) through the binding's one reader of them, so a nested child's, beside its dispatching agent's file, is read as a top-level dispatch's child's is. The content of the first user record is the prompt. Records of other types ahead of it, such as a queued message's attachment, are passed over and declare nothing. The prompt's first line that opens with `confinement-root:`, after any leading blanks, gives the root: the rest of the line, trimmed. The root must be rooted as the path fold reads a root on the host, and is folded by it, with `..` resolved (§The generic ruleset). The read is one function, `native/src/guard/confinement.rs`, shared by `write-confinement-guard`, rule `worktree_confinement`, delegation-kit's D8 (delegation-kit/SPEC.md §The delegation model) and, under its own key, delegation-kit's turn-end hook (delegation-kit/SPEC.md §The turn-end liveness hook), so no two readers disagree on what a declaration is. <!-- harness-binding: the child transcript's location and first user record -->

- **No declaration** leaves the child undeclared.
- **A relative value, or a second `confinement-root:` line** is a malformed declaration. A malformed declaration confines every write: it leaves no own root, so every write into the main checkout outside its scratch dir is refused, and the refusal names the line. A typo in the brief then fails closed at the first write.
- **No transcript at the path, or one whose prompt cannot be read** (no user record, or a record that does not parse ahead of it) is an **unread declaration**, since the harness's transcript layout is a binding the kit reads and does not own. In a linked worktree the worktree's roots apply to it, as to an undeclared child. Elsewhere `GUARD_KIT_UNREAD_ROOT` selects what it reads as:
  - **`advise`**, the default: `write-confinement-guard` writes an advise naming the path, unenforced for that call, and rule `worktree_confinement` reads the child as undeclared, silently, since an advise on every shell call would bury the member's.
  - **`off`**: both read the child as undeclared, silently.
  - **`refuse`**: both read it as a malformed declaration does, with no own root against the main working tree, so every write into the main checkout outside its scratch dir is refused. The refusal names the unread path and three remedies: the dispatcher re-dispatches, so the harness writes a transcript the read reaches; the dispatcher isolates the child in a linked worktree; or the consumer sets the selector to `advise`.

  It is a selector apart from `GUARD_KIT_UNREAD_POSTURE` (§The unread posture), because that posture covers a listed act in a form the guard cannot read, and this one a child whose root is unknown, which no form of its call can state. **Honest limit:** under `refuse` a drift in the harness's transcript layout refuses every child's main-checkout writes outside a linked worktree until the kit reads the new layout or the selector is moved.

**Declaring the main checkout** is the explicit unconfined choice. A stage session working the shared tree declares its own checkout, and nothing then refuses what a working-tree test would not.

**`write-confinement-guard`** is a before-tool-call member on the edit and write tools: Edit, Write and NotebookEdit, and MultiEdit where the harness carries it. It reads each tool's path field from the crate's one roster of edit tools (gate-sdk/SPEC.md §The hook contract), which drift-kit's manual-ops meter reads too. <!-- harness-binding: the edit tools and their path fields --> It applies rule `worktree_confinement`'s predicate (§The generic ruleset). The path is resolved by the path fold against the payload's working directory where that fold reads it as rooted, and against the hook's own otherwise. The scratch members resolve against the main checkout by the rule's own homes.

The member judges two paths. The **spelled path** is the tool's path with `..` folded. The **landing path** is the spelled path with every link followed: its deepest existing ancestor is resolved on disk and the rest is appended. A component that is itself a link with no target on disk is followed by its text, for at most 40 links; past that the write is refused. A component that cannot be read for a reason other than absence leaves the landing path unknown, and the spelled path alone decides. The session's **own root**, each scratch member and the main checkout are held both as spelled and as resolved, and a path under either spelling is inside. The helper is `host::landing`.

The write is blocked at exit 2 where the spelled path or the landing path lies in the **main checkout**, meaning under the main checkout's root, outside the own root and outside every `GUARD_KIT_SCRATCH_DIRS` member of the main checkout. The member takes the two roots from one of three sources:

- **A declared root** gives the own root. The main checkout is the main working tree of the repository holding the root, so a root in another repository than the session's confines the child to that repository's tree. Where git answers no repository for the root, it is the repository holding the payload's working directory, then the hook's own where the payload names none or no repository holds it. It applies whatever the child's working directory is, which covers a child working in the main checkout itself. Where the root's repository is another than the one holding the payload's working directory, the latter's main checkout is held too, outside its scratch dir, so a child declared into a work repository cannot write the tooling repository it works from.

  Git answers the main working tree for each layout: the toplevel from the main checkout itself, the common dir's parent from a linked worktree whose common dir is a `.git`, and the common dir's `core.worktree` otherwise, which is where a submodule records its tree. So a separated git dir and a submodule confine as a plain repository does. **Honest limit:** a linked worktree of a repository made with a separated git dir records its main working tree nowhere, so a declaration there confines nothing.
- **A linked worktree** with no declared root gives the roots as rule `worktree_confinement` takes them. That covers a top-level session started in a linked worktree, and an isolated child, whose writes the harness already refuses (delegation-kit/SPEC.md §The delegation model); the member's block there is the same answer, read off the tree instead of the harness.
- **An unread declaration under `refuse`**, with no linked worktree, gives no own root, as a malformed declaration does, and the main checkout as a declared root's does.

**How far a declared child is held** is `GUARD_KIT_CONFINEMENT_REACH`:

- **`main-checkout`**, the default, refuses a write into the main checkout alone, as above.
- **`own-root`** refuses every write whose landing path is outside the child's own root and the `GUARD_KIT_SCRATCH_DIRS` members too, a sibling worktree and the system temp dir included. A member may be absolute, so a report path outside the root is named there. A malformed declaration leaves no own root, so the scratch members are all that stays open. A root no repository answers for is held to all the same, with no main checkout beside it.

The selector reaches a child that declares a root, well or badly. An undeclared child of a linked worktree and an unread declaration keep the first reach, since neither named a root to be held to. It rules the file tools alone: rule `worktree_confinement` holds the main checkout whatever it says.

The confinement is one function, `host::confinement_for`, which both readers call, so the member and the rule never disagree on whether a child is confined.

With none of these sources, the member prints nothing and exits 0, and the harness's permission system decides. The block names the path, what it resolves to and the landing path where that differs, the own root and where that root came from, and the lawful alternatives: the same file under the own root, and the journal under the main checkout's scratch dir. The member is tree-bound, since its predicate reads a repository, so `init --user` refuses it.

**The member reads three knobs alone**: `GUARD_KIT_SCRATCH_DIRS`, `GUARD_KIT_UNREAD_ROOT` only on an unread declaration, and `GUARD_KIT_CONFINEMENT_REACH` only where a declaration was read. A refused read declines with an advise naming the knob, as `tool-guard`'s does, since the member's matcher includes the edit that repairs the knob file and a block would stop it. The validator judges every knob of the kit at once. So a fault in any of them, even one this member never reads, makes the member decline at its first read and name the faulty knob. The write is then not confined until the file is repaired. A session that reads none of the three declines nothing. In a linked worktree `GUARD_KIT_UNREAD_ROOT` still rules the unread advise, so `off` silences it there too.

- **Why a member of its own.** `tool-guard` runs the consumer's command and no generic ruleset (§The tool guard), and a kit rule on a tool is a member owning one subject (§Untrusted downloads).
- **Honest limits.** The disk is read before the write runs, so a link made or moved in between is not seen. The member reads the file tools; rule `worktree_confinement` holds the same child's shell to the same root. A dispatcher that omits the line leaves its child undeclared, which D8 closes where the consumer switches it on.

## The hook on native Windows

The guard is a hook member the harness starts directly, so the hook's floor on that host is the gate binary alone. The committed wiring (`templates/settings-hooks.json`) is the same on every host, which is what a settings file shared across a team's machines requires: its `command` carries no executable suffix, and the harness starts the file that carries one.

**What was run**, on a native Windows host and on Linux:

- the exec form started the binary with its `args` and the project-directory placeholder substituted;
- a block refused the call and an advisory reached the session;
- a suffix-less path started the file carrying the executable suffix;
- with the binary renamed away the call proceeded on a failed direct spawn, so no shell stands between.

On Linux a registration edited in a running session armed in it, and with the binary renamed away no notice reached the model's channel.

**A silent pass witnesses no wiring.** A passing member exits 0 with no output, as a call whose hook never fired does. A block, an advisory, or a stand-in at the registered path recording its argument vector shows the start.

**Stated limits, each unrun.** The Windows runs of the exec form were on a host carrying Git for Windows, where the harness still found its bash for its own shell tool, so a host with no bash at all is not run. Neither is the linked-worktree placeholder on Windows, nor a registration arming in the session that wrote it.

The member reads the payload bytes itself, so it absorbs no substrate difference in what it reads: a CR LF inside a command's own text is read verbatim on every host, and the binary writes LF on every host.

**One reader serves both shells.** The harness's second shell tool, `PowerShell`, is read by the same reader with the shell as a parameter (§The plain read). A script twin of the guard in a second shell is refused: it would be a second guard, and its rules a second copy.

**What a PowerShell call meets.** On Windows the harness carries the `PowerShell` tool, on by default beside `Bash` and, wherever it is enabled, the primary shell; elsewhere it is opt-in. The shipped `Bash|PowerShell|Monitor` matcher hands its calls to the member. Such a call meets every listed rule and never the grant (§The generic ruleset). When nothing decides it, it is logged as a tab-marked fall-through line that §scan-prompts counts apart.

**The oracle** is the decision table (§Testing), run by the `--run-guard-tests` arm on every leg that runs the crate's tests: each entry of `crate-tests-windows` and `crate-tests-unix`. The `gates` job runs it on the battery's own triple. Every rule's refused and passing case then executes on each operating system and processor the kit publishes for. The binary judged is the one the leg's host builds, so the leg of a musl triple runs its crate tests under musl and the table under the host's own C library. The arm spawns the member directly, so the subject needs no Git Bash.

A step on the Windows x64 leg starts the binary as `--hook shell-guard` from a subdirectory of a scratch repository carrying a malformed knob file and reads the refusal, the arm's root step on that host (gate-sdk/SPEC.md §The harness-integration arm). The crate's tests and `check-settings-paths`' fixture pair run there too, so a suffix-less candidate is held against the file carrying the suffix. The same leg's liveness step reads a record naming a Windows process id through the liveness predicate on this host, so a record written on that host holds a git change there. And the leg runs the scratch runner's seam cases under both of that host's PowerShells.

## The generic ruleset

The rules, in the roster's order. Each is read in both shells and in a Monitor call's command, blocks at exit 2, names what would be lost, and prints the form that keeps it. `GUARD_KIT_OFF_RULES` turns any of them off. Git is asked only once a rule's act has been read, so an ordinary call costs no spawn. Where git gives no answer, the target counts as unread.

**A kit rule's content is harness, shell or git behavior, true in any repository.** A project's names, paths and policies are that project's own rules (§Consumer rules). A rule's refusal and its roster item say what is lost, and cite no incident.

**What the rules share:**

- **The path fold.** A path is judged by a comparison of its parts, never of its text. A relative word is resolved against the segment's directory, `.` and `..` are folded, and containment is tested part by part. The separator is the host's own: `\` separates on native Windows and is an ordinary filename byte elsewhere. Two spellings that both exist name one file where the file system says so. On native Windows `/c`, alone or before a `/`, is the drive `C:`, as Git Bash reads it. In a segment bash reads, `/tmp` is the user's temporary directory, where Git for Windows mounts it. PowerShell reads `/tmp` on its current drive, so there it is not mapped.

  *Limits:* Git Bash's other mounts are not looked up: `/`, `/usr`, `/bin`, `/lib` and any a user added. Only a program started on each such call could tell where they lie, and the shipped ones hold programs, not work. A path under one is read from the drive's own root, where it is normally absent, so a delete of a repository named that way passes. A relative `..` that climbs out of the temporary directory is read on the drive, where Git Bash climbs to its own root. A plain MSYS2 or Cygwin shell keeps `/tmp` under its own root, so there the refusals and the grant both read such a path in the wrong directory.
- **The answers git gives.** A question runs read-only, in the segment's directory, with optional locks off and with every variable that relocates a repository taken from its environment. The guard writes each option of a question itself and passes no word of the call where git could read it as one. A path is **changed** where the work tree differs from the source named. **Uncommitted** work is that against `HEAD`, plus the untracked files no ignore rule matches. A repository holds an **unpushed** commit where a branch, a stash or `HEAD` reaches one no remote-tracking ref does.

  The call may name any repository, so a question runs no program that repository's own configuration names: no file-system monitor, hook, signature check, transport or content filter. A filter you installed globally, such as git-lfs, still runs. No question writes the index: git's own comparison does, so it gets a private copy. Git fetches no object the repository lacks, so a question that needs one has no answer. A file under a filter turned off is compared as it lies on disk, so one whose time stamp alone moved can count as changed, as it does where no copy can be made.
- **The scratch members** are the directories `GUARD_KIT_SCRATCH_DIRS` names, at the homes §Layout and configuration gives them.
- **The child's environment.** A project command the guard runs (§Consumer rules) sees the call's working directory, or the session's project away from it (§Layout and configuration), and none of the variables that would relocate a repository.

**The guard allows one thing itself**, `ro_pipeline`, after the list and the consumer's rules have passed a call. It is no rule: the roster, the primer and `GUARD_KIT_OFF_RULES` do not name it. *It spares a decision on the calls a session makes most, where a harness asks for each or refuses what nothing allows.* The call is granted where all of this holds:

- **The call** is a Bash call, and no segment of it has an open word, an assignment or a wrapper.
- **The repository** the call runs in is the session's own project, the one the harness names to its hooks, or a linked work tree of it. The project's list of programs is its word for its own tree, and for no other. A harness that names no project gets no grant.
- **The text** is judged whole, before any of it is parsed. It holds no control character but newline and tab, no blank outside ASCII, no `<<`, no backslash-newline, no `$` or backtick outside single quotes, and no unquoted `{` or `~`.
- **The places** are the session's checkout and the scratch members. In a linked worktree the checkout is that worktree, and a declared confinement root counts as one beside it. A scratch member that is a link, or stands behind one inside the checkout, is no place. The working directory lies in one of them. So does every path, whether an operand, an option's value or an input redirect, both as spelled and where it lands on disk. A path with a `..` part is in none. `/dev/null` is open to both directions.
- **The program** is `echo`, `true`, `printf` with no option and no `%n`, or a member of `GUARD_KIT_RO_BINS`. For each program it knows, the kit's table (`native/src/guard/grant.rs`) lists the options that only read, and any other option withholds the grant, an abbreviation or a new one included. So does a word that opens with `-` after `--`, or after the program of `awk`, since it can name a file no check saw. A member outside the table needs a `GUARD_KIT_RO_FORMS` entry. `none` admits its options; an entry naming write forms admits the call with no option at all.
- **The output** goes only to a pipe, `/dev/null`, another descriptor, or a literal path under a scratch member that git, asked in the file's own directory, says it does not track, and that has no `.git` part.
- **A program text** is read too. `sed` takes `-n`, `-E`, `-r` or `-e` alone and line addresses with `p`, `d`, `q` or `=`, or one `s` command whose flags are digits, `g`, `p`, `i` or `I`. `awk` takes `-F` and `-v` and a program holding no word that writes, runs, reads another file or reads the environment, and `jq` no option that names a file and a filter with the same limit.
- `uniq` takes one operand, `diff` no directory, and `find` its tests and the actions that print.

`xargs` is never granted, since it runs another program. No call is rewritten. **Why a list of what passes.** A list of write forms is one option short with every release of the program. **Honest limit:** the grant takes a program by its name. A function, an alias, a configuration file or an environment variable that makes `cat` or `rg` do more is out of its sight.

### The rule roster

- **`git_mutation_under_producer`** — a `git` call of `add`, `commit`, `rm`, `mv`, `restore`, `checkout`, `switch`, `reset`, `stash`, `merge`, `rebase`, `cherry-pick`, `revert`, `apply`, `am` or `clean`, while a `*.run` record under a scratch member names a live process. *It prevents a build or a test run reading a tree that changes under it.*
  - `stash list`, `stash show`, a dry run and an `apply` that only checks or counts change nothing, and pass.
  - A record saying `tree=none` holds nothing. One naming a tree holds that work tree, compared by toplevel, and every other passes. One naming no tree holds the whole clone.
  - Where the act is read and its directory is not, the call is refused whatever the posture.
  - The exits: wait for the process on its own artifact, delete the record once it has ended, or have its writer state its tree.
  - **Where no record holds the call**, the rule reads the session's own transcript through the launch reader (`native/src/hook/launches.rs`) and advises, never blocks, where a background command it launched has not ended and has no live record. Commands that open with `until`, `while` or `sleep` are waits, passed over. The advise names the command and says to wait for it or to record it, `tree=none` where it reads no tree. A dispatched child's calls read the child's own transcript. The read covers a bounded tail of the file, and one that fails says nothing.
  - *Limits:* a run that walks into a work tree nested in its own is not protected from changes there. Records are read in the scratch members of the session's own clone. A launch above the tail, one a script makes and another session's unrecorded job are not seen.
- **`discard_uncommitted`** — a call that would destroy uncommitted work it does not name, where git says there is some. *It prevents the loss of edits no commit, index or reflog holds.*

  | the act | refused where |
  |---|---|
  | `git reset --hard` | a tracked file differs from `HEAD` |
  | `git checkout` or `git restore` over a directory, a glob, `.` or `:/` | a tracked file under it differs both from `HEAD` and from what the call restores from, `-` and `<a>...<b>` among the sources |
  | `git checkout -f`, `git switch -f` or `--discard-changes` | a tracked file differs from `HEAD` |
  | `git clean`, forced or where `clean.requireForce` is false, with no path or over the whole tree | its dry run, which the guard writes, lists a path |
  | `git rm -f` | a named file differs from `HEAD` |
  | `git worktree remove -f` | that work tree holds a changed or an untracked file that no ignore rule matches |

  A `git clean` that takes ignored files is judged on them too, since git holds no copy of one. *Limit:* one whose glob covers the whole tree in another spelling than `*` passes.

  A path listed in a `--pathspec-from-file` file is judged as a directory is. `git restore --staged` alone passes, as does a call whose every path is a file, a dry run and an interactive or patch form. The refusal lists five paths, the count and the ways to keep them: a commit, or `git stash push -u` where the project allows it.
- **`delete_root`** — a recursive `rm`, or a `find <dir>` with `-delete` or `-exec rm` and no test between, on one of these. *It prevents losing a repository, a home or a system to one word.*
  - the filesystem root, the home directory, or a directory holding either or the current checkout;
  - a repository's git directory, or its `objects` or `refs`;
  - a linked work tree holding uncommitted work, as `git worktree remove -f` is judged, or a directory holding one this repository registers;
  - another repository's checkout holding uncommitted work or a commit no remote-tracking ref reaches.

  `<dir>/*` reads as `<dir>`, a drive's root among them, and a glob is expanded over the disk. A path is judged as spelled and as it lies on disk, and a registered work tree as it lies there. A link is followed where the command follows it, and is otherwise left out, since only the link goes. Both commands follow one that ends in `/`. `find` also follows one spelled `<link>/.`, one it stands in, and one under `-H`, `-L` or `-follow`. A git directory and another repository under a scratch member or the system temp dir pass, since test clones live there, unless it is the checkout the call runs in. A linked work tree is judged wherever it lies.

  The checkout the call runs in is the tree git answers, and the nearest directory at or above the call's that holds a `.git` entry. The second is read off the disk, so it holds where git is absent, refuses the repository or answers another work tree. *Honest limit:* with git absent, a delete of a checkout made from outside it passes, the session's own project included.

  On Windows a path on a share the command spells, `//host/share/x` in either separator or after PowerShell's `FileSystem::`, is judged where the segment's directory stands on that share. On any other share it is unread (§The unread posture), and the guard never opens it. *Opening one contacts a host that a command not yet approved names, and offers it the user's account.* Elsewhere two leading slashes are an ordinary path's.

  *Limits:* a repository under a parent directory, `rm -rf ~/projects`, is looked for only where this one registers it as a linked work tree. A root that `find` is given after its expression is not read, nor a link that `find -L` meets below its root. A `..` after a link is folded as spelled. On Windows a share is opened where a link, a mapped drive or git's registry leads to one. After a `cd` off the session's own share, a path on that share is unread, as is any path in the `\\?\` and `\\.\` forms.
- **`rm_tracked`** — an `rm`, or a `find … -delete` as above, whose operand is a tracked path or a directory or glob holding one, in the checkout the command runs in. The exit is `git rm -q`, `-r` for a directory, which refuses a file with local changes. *It prevents an unstaged deletion that a later sweep commits, and the loss of a modified tracked file.*
- **`drop_recovery`** — `git stash clear` while a stash exists, `git reflog expire` with `--expire=now`, `--expire-unreachable=now` or `--all`, `git gc --prune=now` or `--prune=all`, and `git prune`. A dry run passes, and `git gc` has none. The exits are `git stash drop <entry>`, which names its victim and prints its commit, and plain `git gc`. *It prevents removing what every other recovery relies on.*
- **`force_push`** — `git push` with `-f`, `--force`, `--mirror` or a refspec that opens with `+`. The exit is `--force-with-lease`. *It prevents overwriting a remote commit this clone has never seen. No local state can show there is one, which is what the lease asks.*
- **`commit_only_paths`** — a `git add` followed in the same call by a `git commit` that takes the whole index. Refused where the add is a sweep (`-A`, `-u`, `.`, or the commit's `-a`), or where the index already holds a path the adds do not name. Passes during a merge or a cherry-pick, where git takes no partial commit. The exit is `git commit -o <paths>`. *It prevents committing what a concurrent session staged.* A pathless commit alone passes.
- **`worktree_confinement`** — a write into the main checkout by a session held to another root (§The declared confinement root), outside the scratch members. *It prevents a dispatched child changing the tree it was kept out of.* It judges **write targets alone**, on the spelled and the landing path that section defines:
  - the target of an output redirect;
  - every operand of `rm`, `rmdir`, `mkdir`, `touch`, `tee`, `truncate`, `chmod`, `chown` and `mv`; the link `ln` makes; the destination of `cp`, `install`, `rsync` and `scp`; the file operands of `sed -i` and `perl -i`; `dd`'s `of=`;
  - the work tree a `git` call of the `git_mutation_under_producer` set acts in.

  No other word is read: not a pattern, not a revision, not a path inside a git object, not a file a program reads. *Limits:* a write by any other program, a PowerShell cmdlet but `Remove-Item` among them, and one to an open word pass to the harness's decision. So a confined child may run a program that sits in the main checkout, by any path, and a write that program makes by itself is not seen. `rm` is judged where the link it removes sits, never where that link leads. A copy into a directory is judged at the directory, so a link already in it under the copied file's name is not seen.
- **`untrusted_bundle_read`** — a read of a downloaded file (§Untrusted downloads), on only where the consumer lists what counts as one.

**Weighed and left to the harness's decision**, so nobody re-derives them:

- **Recoverable:** `git branch -D`, `git tag -d` and `git stash drop`, which print the commit; a `reset`, `rebase` or `--amend`, which the reflog undoes; `git stash`; `git push --delete` of a ref this clone holds; `git add -A`, and a lone `git commit -a`.
- **Names its own victim:** an `rm` or a move of an untracked file or directory; a redirect, `: >`, `truncate`, `cp` or `mv` over a tracked file. The last is how every generated file is rewritten, and an edit tool does the same unasked.
- **Nothing on disk tells the good call from the bad:** `curl … | sh`, `dd`, `mkfs`, `chmod -R`, a release deletion, a package publish. The harness judges those, and §The unread posture's stricter set takes the first.

### Writing a consumer rule

Project rules — build-cache hygiene, container-build concurrency, test-suite serialization, disk reclaim, a tool the project prefers — live in the consumer's rule command, which `GUARD_KIT_CONSUMER_RULES_CMD` names and the shell guard runs before the generic ruleset (§Consumer rules). The command reads the payload on stdin, blocks by exiting 2 with its message on stderr, decides by printing an envelope (`--guard-json advise`, `allow` or `rewrite` renders one) and exiting 0, and says nothing by exiting 0 with empty stdout. A rule that should remind without deciding prints `--guard-json note <msg>`, and the generic ruleset still judges the call.

**Order within the command is its author's**, under three disciplines attested in production use:

- a command about to be *blocked* must never first trigger a side-effecting rule, so blocks go before any reclaim or cleanup rule;
- a narrow rule precedes the broader rule that would catch the same command less precisely;
- a substring rule sees the entire tool input, heredoc bodies included, so prose that merely *names* a guarded command, such as a `git commit -F -` message describing one, false-blocks. Compare words whole, off `--guard-json words`, which reads a quoted or escaped word by the value the shell passes. Where it prints nothing, a segment is unread; match the masked view `--guard-json view masked` prints. Keep longer prose in a quoted `-m` span or a `-F <file>` the hook never reads.

Under the shell tools' matcher a consumer command receives both tools' payloads, and `view` and `words` read each in its own shell, so a rule written for one shell's grammar reads the tool name first (gate-sdk/SPEC.md §The hook contract) and says nothing on the other. Prove a rule with a firing and a non-firing row in the table `GUARD_KIT_CONSUMER_CASES` names; `--run-guard-tests` runs them against your command (§Testing).

**A worked example: a tool that needs a credential.** A session reaching for a token tends to fetch it inline, a command substitution in an environment assignment ahead of the tool. No allow entry can match that spelling, since the harness's matcher refuses every expansion before it matches, so each such call is decided out of band. Put the fetch in a wrapper the consumer owns: a script that reads the credential from its store, sets it in the environment of the one child it starts, and execs the tool with the arguments it was given. The session calls the wrapper with a literal argv, which an allow entry grants, or a consumer rule matching that argv allows. The token then lives only in the child's environment, never in the session's shell or in a command's text.

## scratch-run

`--scratch-run <script> [args…]` runs a script from the consumer's gitignored scratch dir (`GATE_SDK_TMP_DIR`) and shows it as it runs. **The member is the gate binary's arm**, reached through the front end as `bash gate-sdk/bin/run-gates.sh --scratch-run <script> [args…]`. The `--emit-` prefix is load-bearing (gate-sdk/SPEC.md §The non-gate arm) and this member is a runner, so it is spelled bare, as `--wait-probe` and `--upgrade-smoke` are.

**It is the grantable way to run a script nobody has allowlisted.** Probes and multi-line sweeps land in the scratch dir, and nothing allowlists *executing* what lands there, so every run of one would be decided out of band. The runner is the fixed, allowlistable path. Given a target inside the scratch dir, it **echoes the script's contents to stdout**, a header naming the path and then the body, and then **executes those bytes**. It passes stdout, stderr and the child's exit code through and forwards `[args…]` verbatim.

**The echo is the point.** A bare scratch-glob allowlist would auto-approve any script at that path, its contents visible only in an earlier write call: a visible command made silent *and* opaque. Echo-at-execution makes the silent run **self-documenting**, because the executed lines land in the transcript as they run, the evidence a supervisor's post-commit review reads. Inlining the script instead serves a short probe, not the multi-line sweeps (loops, arrays, command substitution) that recur.

**What the allowlist entry buys, and what it costs.** The consumer's entry names this fixed path with a wildcard tail. A guard inspects only the **outer command string**, so an allowlisted runner call passes and the script's *contents* are never guard-inspected: a listed act inside a scratch file meets no rule. The echoed body is the **compensating control**. It relocates review rather than removing it, from *before* execution, where the permission decision put it, to *after*, in the transcript.

**A consumer cannot decline scratch execution without declining the battery.** The runner is an arm-table member, so it is reachable wherever the battery front end is. What a consumer loses is the ability to **separate** the two decisions; the compensating control lives in the code and never lived in the grant. This is a **taken cost**. It does **not** license a port to retire a consumer guarantee whenever a family rule forces its hand: retiring one is an escalation, never a decision inside the cut.

**Scratch execution runs in the harness's own shells: bash always, PowerShell where the consumer names a host.** The runner's interpreter set is the statement of that rule, and its refusal of a body whose file states another interpreter is the enforcement.

**Why the set is the harness's shells and nothing wider.** The runner is reached through the front-end grant (§The recommended allowlist), so each interpreter it runs is run on that grant with no settings edit. An interpreter the harness does not run as a shell tool would turn *run a reviewed body in the session's shell* into *run anything on a reviewed body*, and that stays refused. PowerShell is the harness's second shell tool. The echo covers a PowerShell body as it covers a bash one, and admitting it adds no capability, since a bash body could already call `pwsh` inline. It does widen the grant's reach, so it is the consumer's selection, off by default, made in its own knob file.

**The grant is the front end's, because the runner is an arm-table member** (gate-sdk/SPEC.md §The non-gate arm's forced-family test). A permission set is matched, not versioned, so a relocated arm is a different command string. This one's is the battery front end's, which a consumer's front-end grant buys whole for every non-gate arm. A consumer running lifecycle stages already holds it; one running only the pre-commit hook owes the front-end grant, not one of this tool's.

**What the set costs.** A session wanting a Python scratch script writes a shell script invoking Python with the body inline, or works in a shell the control covers. Other-interpreter scratch runs are few, while the silent hole would apply to every one.

**The interpreter comes from the file, and the extension decides it.** A target whose name ends in `.ps1`, matched without regard to ASCII case, is a **PowerShell body**, and a shebang on it must name `pwsh` or `powershell` or be absent. Every other target is a **bash body**, whose shebang must name `bash` or `sh` or be absent, and one naming `pwsh` or `powershell` is refused with the corrective to name the body `.ps1`. The `/usr/bin/env <interp>` spelling resolves as the direct one does, and the extension decides because it is how PowerShell and Windows name a script. A contradiction exits 2 before the echo, so a refusal prints no body and stays distinguishable from a child that exited 2. A target with **no** shebang is unaffected. This is derivation-first: the file states its own interpreter.

**A PowerShell body needs a host the consumer named.** The arm's knob roster is `GATE_SDK_TMP_DIR` and `GUARD_KIT_SCRATCH_POWERSHELL` (§Layout and configuration). With the knob empty, a PowerShell body is refused before the echo at exit 2, the message saying the PowerShell path is off in this project, naming the knob and giving the bash alternative. With it set, the runner checks that the named host resolves, on `PATH` for a bare name and as a file for a path, and refuses before the echo naming the knob and its value when it does not. After the echo it spawns the host as a consumer command grounded on the knob, never gate-sdk's contributor roster members of the same names, and passes the exit code through. The command is the PowerShell target class's argument list with the snapshot as the file, `[args…]` after it, each flag for the reason gate-sdk/SPEC.md §The gate-authoring surface gives. `-NoProfile` matters most here, since a profile is code the echo never shows. The knob's validator is that class's too, so this knob and `GATE_SDK_POWERSHELL` accept one set.

**Honest limit:** the policy flag sets the process scope only, and Microsoft documents a Group Policy scope, machine or user, as outranking it (gate-sdk/SPEC.md §The gate-authoring surface states it for a gate). On a host whose execution policy Group Policy sets, a PowerShell body can still be refused, and the runner passes the host's exit status through. That precedence is documented, not measured.

**What becomes config and what does not.** Which PowerShell host runs a PowerShell body, if any, is a consumer selection with off among its values (doctrine-kit/DOCTRINE.md, Policy-as-choice). The set itself, the echo, and the snapshot are rule: no knob admits an interpreter outside the harness's shells, and none turns the echo off, which would restore the honour system the rule replaces.

**Fail-closed on reach.** A target resolving outside the scratch dir is refused before any echo or execution, so the tool cannot become a general bypass for running an arbitrary path unreviewed: its reach is exactly the scratch dir. The test reads the *resolved* path, never the spelling, so a traversal out of the dir refuses like any other outsider. A refusal, a missing argument and an absent target are each exit 2 (gate-sdk/SPEC.md §Output contract), which the passthrough makes ambiguous with a child exiting the same; the echo is the discriminator, as a refusal prints no body.

**The runner executes the bytes it echoed, never the path it was given.** An interpreter handed the target re-reads it, and bash reads a script in pieces as it runs. A rewrite landing between the echo and the read would run a body the transcript never showed. So before the echo the runner copies the bytes it read into a **snapshot** beside the target. It echoes those bytes, runs the interpreter on the snapshot with `[args…]` verbatim, and removes the snapshot once the child exits, whatever its code.

- **Where and how it is made.** The snapshot is a new file in the target's resolved directory, so a body's references to its sibling files still resolve. Its name is `.`-led, so a listing does not show it as the target, and carries the target's stem, a token unique to the run and the target's extension. It is created exclusively, never opened over an existing path, and owner read-write only on unix.
- **How it is named to the reader.** The interpreter is handed it as the target's own directory spelling joined to its name, so a relative target stays relative. A second header names both, `=== scratch-run: executing <target> as <snapshot> ===`, which maps an error line naming the snapshot back to the target.
- **Its failures.** A snapshot the runner cannot create or write is refused before the echo at exit 3, naming the directory, so every refusal still prints no body. A failed removal is written to stderr and leaves the exit code alone, because the child's code is the contract.
- **Why not an argument or stdin.** An argument meets the platforms' per-argument and command-line length limits, and a body on stdin is read by any command in it that reads stdin.

**Honest limits.** `$0`, `BASH_SOURCE` and `$PSCommandPath` name the snapshot rather than the target. A runner killed mid-run leaves its snapshot behind, where the scratch dir's own disposal removes it (lifecycle-kit's iteration-boundary wipe, where that kit runs). The snapshot is as writable by the same user as any file, so the control holds against a concurrent session rewriting the shared scratch path and is no boundary against a process targeting the runner's own file.

**The resolution forces the mechanism, and the cheaper alternative is refused on security.** *Resolved, never the spelling* means the arm resolves through `walk::canonicalize`, the crate's only `std::fs::canonicalize` (gate-sdk/SPEC.md §The crate's crosser), and inherits its dialect obligation. The comparison runs on two answers from that one producer, never one canonicalized path against one composed string. The crate's ordinary shape, an absolutise, a lexical normalize and a prefix compare, handles a `..` traversal but does **not** follow a **symlink** out of the scratch dir. A symlink planted inside would then pass, narrowing a fail-closed control, so the seam test asserts the symlink case.

Content-agnostic generic mechanism: the scratch dir comes from gate-sdk's `GATE_SDK_TMP_DIR`, and the one kit knob is the PowerShell host. Both resolve from the kit tables and the consumer's knob file, and an environment-set value still wins, because a scalar's environment value outranks every file (gate-sdk/SPEC.md §The knob file). The consumer's allowlist entry is that consumer's settings, never a kit literal.

The arm is `native/src/emit/scratch_run.rs` and its `ARMS` row. The seam cases live in `gate-tests/scratch-run.test.sh`, on the shell substrate by their own nature.

## rewrite

`--rewrite [--regex] [--expect <n>] [--] <find> <replace> <file>…` replaces text in the named files and does nothing else. It is reached through the front-end as `bash gate-sdk/bin/run-gates.sh --rewrite …`. The `--emit-` prefix is load-bearing (gate-sdk/SPEC.md §The non-gate arm) and this member writes files, so it is spelled bare, as `--scratch-run` is. Its module is `native/src/emit/rewrite.rs`; it spawns no program.

Two richer forms are refused, and both fall to the Edit tool or to `!<command>`:

- **Capture-group replacement** would need a substitution engine inside the matcher, which gate-sdk/SPEC.md §The POSIX ERE matcher sizes out, and a backreference makes the output depend on the matched text — the unpredictability the arm exists to remove.
- **A pattern read from a file** would make the program invisible on the command line, as a script file does.

**What a match is.**

- **Without `--regex`**, `<find>` is a literal matched over each file's whole content, so a match may span lines. Three escapes are read, left to right, in both `<find>` and `<replace>`: `\n` (newline), `\t` (tab) and `\\` (backslash). Any other backslash is literal. A multi-line edit can therefore stay on one command line. An empty `<find>` is a refusal, since it matches everywhere.
- **With `--regex`**, `<find>` is a POSIX extended regular expression (gate-sdk/SPEC.md §The POSIX ERE matcher), applied line by line. A match never spans a newline, and `^` and `$` anchor at the line's ends. A trailing newline ends the last line and opens none, so an empty file holds no line. Matches are leftmost-longest and non-overlapping, scanning on from each match's end. An empty match advances one byte.
- `<replace>` is always literal text after the three escapes. There are no backreferences and nothing is evaluated.

**What it reports.** For every replaced span the arm prints `<file>:<line>:`, the original lines the span touched, each prefixed `-`, and those lines as the file now reads, each prefixed `+`. A span that deleted whole lines prints no `+` line, and two spans on one line each print that line's final form. A file with no match is named on a line of its own (`<file>: no match`) and left untouched. The arm then prints one summary line: `rewrite: <n> replacement(s) in <k> of <m> file(s)`.

**Exit status.**

- **0** — at least one replacement was written.
- **1** — nothing was written, for one of two reasons: no operand matched, or `--expect <n>` was given and the total differs from `<n>`, which prints the matched counts beside `<n>` and no span. `--expect` is the Edit tool's missing-or-ambiguous check carried to a sweep.
- **2** — a refusal. The usage (on stderr), an unparseable pattern, or an operand refused below, bar the cases the next bullet takes. Every refusal happens before the first write.
- **3** — the tool's own: an operand that cannot be read or resolved, or fails the UTF-8 test below, or a changed one its mode denies, all before the first write, and a write that fails part-way.

An unrecognized `-`-prefixed argument before `--` is a refusal, wherever it sits among the operands, and `--` ends option processing, so a `<find>` or `<replace>` beginning with `-` stays reachable (gate-sdk/SPEC.md §The bin/-tool contract's shape half). Help lives at the refusal and in guard-kit/README.md, as for §compare-settings-allow.

**An operand is refused, and nothing is written, when any of these holds:**

- it is not an existing regular file, or it is a symlink — both read off the operand as given;
- its canonical path is not inside the canonical working directory, which the front-end sets to the repository root (both sides resolved through `walk::canonical_path`, gate-sdk/SPEC.md §The crate's crosser, and compared component-wise on their bytes, never on a lossy spelling);
- a component of its path is `.git`, tested on the operand as given and again on its canonical path below the root, so a symlinked directory into `.git` is refused too;
- it resolves to the lifecycle state file (lifecycle-kit/SPEC.md §check-stage-evidence, the `workflow-state-guard` paragraph), tested with that hook's own predicate, `is_state_file`. A predicate that cannot resolve `LIFECYCLE_KIT_STATE_FILE` is a refusal where the hook advises, since a writer that cannot tell whether it is about to write the state file must not write;
- its content, or the content the rewrite would produce, is not UTF-8 or carries a NUL byte — the matcher is byte-wise, so a match can split a multi-byte character;
- it names the same canonical file as an earlier operand, the two paths compared on their bytes.

**The write.** Every operand is read, checked and rewritten in memory before the first byte is written. A changed file whose mode denies the write is refused there too, at exit 3 with nothing written. Each changed file is then written to a temporary file in its own directory and renamed over the original, with its permission bits, and its spans print once it is replaced. The original is the operand's resolved path, its bytes kept (gate-sdk/SPEC.md §The crate's crosser), never its lossy spelling. An I/O error part-way through is exit 3, and the message names the files already replaced, since a rename already done is not undone.

### The rewrite arm's security posture

**Its reach is narrower than what it replaces, and the grant it rides is not widened.** The arm is reached through the front-end grant a consumer already holds, so it needs no settings edit. That is the shape §scratch-run refuses for an interpreter outside the harness's shells, and the difference is what the two widenings would add. Such an interpreter would turn *run a reviewed body in the session's shell* into *run anything*. But the front-end grant already reaches `--scratch-run`, and a bash body run there reaches `sed -i` and `perl -pi` on any path the process can write. So this arm adds **no capability** that grant lacks. What it adds is a **narrower form** of one capability the grant already has: bounded to the repository tree, refusing `.git` and the state file, executing nothing, and deterministic in its effect.

**The compensating control is the printed span, and it relocates review rather than removing it.** A rewrite granted through the front-end is not decided before it runs. Its before-and-after lines land in the transcript as it runs, and the working tree's diff stands until commit. That is §scratch-run's echo posture, applied to an edit rather than a body.

**A path guard on the harness's file tools does not see this arm.** A before-tool-call hook on the file-write tools (gate-sdk/SPEC.md §The hook contract) reads a file-tool call and never a shell command. That is why the arm refuses the state file itself, through the predicate the kit's one shipped path guard uses: a recommended grant must not open the file that guard exists for. **The honest limit:** a consumer's own `Write|Edit` path guard is not consulted, and a file it protects is rewritable here as it already is by `--scratch-run`. Such a consumer's protection is only as wide as its Bash rules.

**What the grant now reads as.** A front-end grant read as "run the gates" also grants silent, bounded rewrites of tracked files, so declining them means declining the battery: §scratch-run's taken cost, for this member.

**The matcher cannot be made to run away.** It is a Thompson-construction matcher with a bounded program (gate-sdk/SPEC.md §The POSIX ERE matcher), so a pattern costs at most linear memory and polynomial time per line, and a construct outside the grammar is a refusal.

## scan-prompts

Advisory: surfaces recurring permission-friction sources from the friction log, filtering against **both** settings files (`GUARD_KIT_SETTINGS` and `GUARD_KIT_SETTINGS_LOCAL`) and the harness's built-in read-only git/docker auto-allows. Matching is **per segment** of the plain read (§The plain read), since the harness matches a compound command so: a logged command is granted only when *every* segment is. A prefix-idiom grant of `git status` (gate-sdk/SPEC.md §The hook contract) against `git status && rm -rf x` therefore counts as prompting.

**The invocation.** The ranker is a non-gate arm, reached through the front-end as `run-gates.sh --emit scan-prompts [--count] [--] [<log>]`. Its declared roster is `GUARD_KIT_LOG`, `GUARD_KIT_SETTINGS` and `GUARD_KIT_SETTINGS_LOCAL`, every one a row of guard-kit's table (§Layout and configuration). That roster **forces arm-table membership** over a top-level flag: the knob-file derivation, `check-reads-couples` and `check-gate-substrate-parity` read a member's declared reads off its row, and a hardcoded flag has no row (gate-sdk/SPEC.md §The non-gate arm).

**What a consumer in a tree with no gate binary loses is one advisory ranking**, the `scan-prompts` step of `templates/close-triage.md`. The kit registers no gate here, so no `gates.list` row depends on it. Such a consumer triages an **unranked** log by reading it.

**The two settings documents are parsed by the arm itself.** A settings read delegated to an external program fails *open* when the program is absent. The allowlist reads empty, every logged command reads as prompting, and the ranking reports a large, plausible, wrong number at exit 0 for a KPI to record as a trend. **The arm's spawned-program set is empty**, stated here because nothing mechanical records it: an arm-table row carries no requirement element, and `--needs` answers for registry members only (gate-sdk/SPEC.md §The non-gate arm).

**What crosses into the binary and what stays the consumer's.** Three command vocabularies travel with the ranker: the harness's built-in read-only `git` and `docker` auto-allows, and the common multi-command binaries the key sub-keys on. They are harness behavior and shell-substrate knowledge, so they stay **kit literals that mint no knob**. Their cost is portability: a second harness with a different built-in set would force a configurable slot. **The allowlist itself never crosses.** The arm reads the consumer's own allow list through the two settings knobs and ships no default allow entry; `templates/settings-allow.json` is a recommendation the consumer merges, and this arm never reads it.

**What "prompting" names.** It counts the calls **nothing in the allowlist grants**, whose decision the harness made out of band. On a harness that interrupts, that set is literally the prompts; on one that decides another way, it is the same set under an inherited name. Either way it is the number the triage criterion reads.

The friction log's fall-throughs split three ways:

- **Committed-covered** — each segment is a harness built-in, or its text meets an allow pattern of the committed settings (§The shell guard, a closing wildcard). Off every list.
- **Prompting** — some segment nothing grants. The headline `<n> prompting call(s)`, grouped and ranked by key. Close triages it by §The triage criterion.
- **Overlay-covered** — granted, but at least one segment relies on the uncommitted `GUARD_KIT_SETTINGS_LOCAL` overlay. It *did not prompt*, so it is off the headline. It is the promote-or-prune candidate the close step must see, so it is ranked in a **separate, visibly-advisory section** below the headline.

**The key** is the first segment's program, with its first argument word for the common multi-command binaries. A call with an unread segment is granted by nothing and joins one group, `unread`, with one line of a call under it as a sample. An entry covers a pattern the plain read reaches or it covers none, so the group is what a triage reads by hand.

**A PowerShell line** (§The shell guard, the fall-through line) is none of the three. The grant test reads the bash tool's rules alone and would call every such line prompting, so it is kept off the headline, the ranking and `--count`. After every other section the report prints `<p> PowerShell fall-through(s), not ranked against the allowlist`, then one row per key with its call count, the program lowercased because PowerShell command names ignore case. The section is absent when the log holds no such line.

**Honest limits.** The ranking does not say whether an entry could reach a call. A harness may match no entry against a command for its shape, such as one holding an expansion, a write redirect or a backgrounding `&`. A call an entry's text covers can then still be decided out of band, and this ranking counts it as covered. The log's lines are cut at a fixed length (§The shell guard), so a longer command is ranked by its opening.

**`--count`** emits the compact `<patterns>/<occurrences>` prompting token, overlay-covered excluded so a counting reader reads true, and an explicit file argument overrides the log path. The two **compose, in either order**, because the argument parse is a loop over argv. A single-argument parse would make `--count <path>` return a real-looking number for the *default* log. The positional selects the rule's **input corpus** rather than where configuration comes from, so it arrives as argv (gate-sdk/SPEC.md §The non-gate arm). Its callers are a **session** through the front-end and `gate-tests/scan-prompts.test.sh`, which keeps the mode named while `kpi-prompt-friction` calls the counter in-crate.

**An unrecognized `-`-prefixed argument is refused with usage on stderr at exit 2.** A free-text positional absorbs whatever it is handed, so a one-character typo of the tool's own flag would read as a log path and report a clean tree at exit 0. `--` ends option processing, so a log path with a leading dash stays reachable. This is gate-sdk/SPEC.md §The bin/-tool contract's shape half. Its `-h`/`--help` half does **not** apply: usage for a non-gate arm lives in the front-end's help and in `guard-kit/README.md`, so `--emit scan-prompts --help` is a refusal.

**What pins it.** `gate-tests/scan-prompts.test.sh` reaches the arm through the front-end and pins the three-way split, the per-segment matching, the *unread* group with its sample, and the true count. It also pins the argument override in both orders, the argv-shape refusal with its `--` escape, and a tab-marked PowerShell line ranked apart with no bash count moving. The key derivation and the log line's decode are pinned in-crate as well.

**A definitional step is recorded here with its readings, and the KPI is not rebased.** A change that re-keys rows or moves calls between granted and prompting steps drift-kit's `kpi-prompt-friction` series without any behavior changing, and its `^[0-9]+/[0-9]+$` contract stays unbroken, so nothing reds. A finer metric is the metric getting better, and rebasing it would trade a legible one-time discontinuity for a permanent lie about granularity. drift-kit reads *trend, not level* and has no annotation affordance, so this list is the annotation, each reading `<patterns>` across `<occurrences>` on one log immediately before and after:

- **The write-shape suffix split one key into two**: 38 across 173, then 44 across the same 173.
- **The wrapper strip became the harness view**, from a `sudo`, `timeout` list: 14 across 68, then 14 across 68.
- **The grant test read a verdict on the call's shape**, moving a write redirect or expansion a glob matched from granted to prompting: 20 across 69, then 23 across 77.
- **Heredocs read as the harness does**: 27 across 43, then 27 across 43.
- **Allow rules and separators read as the harness does**: 27 across 63, then 26 across 62.
- **A new block took a class of call off the log**: 41 across 229 at its landing.
- **The key became the plain read's program and first word**, the *unread* group replacing the write-shape suffix and the shape verdict: 51 across 511, then 52 across 528. The guard's short list lands beside it and refuses no spelling, so more calls reach the log from there, and the series rises for a reason other than behavior.

**Two changes are recorded as no step.** Moving the measurement from a spawn-and-parse to an in-crate call left the keying untouched. Ranking PowerShell lines apart moves no Bash line: 20 across 54 before and after.

## guard-primer

`run-gates.sh --emit guard-primer` prints what the shell guard refuses: one header line, `Shell guard — refused act → its exit:`, then one line per listed act, `• <act> → <exit> [<rule>]` indented two spaces, and the notice of §Layout and configuration where one is owed. **A session re-learns the guard after every compaction**, and a brief re-arms it by carrying this block: the session brief at each compaction (context-kit/SPEC.md §The session-context hook), and the agent brief at each dispatched agent's start and again after its compaction (context-kit/SPEC.md §The agent brief).

The lines are the list's own table (`native/src/guard/list.rs`), so a rule has its line and a line its rule, and a unit test holds the order to the roster's. They are generic shell and git spellings and carry no project's vocabulary. A session meets the full refusal at the refusal itself, so a line is the short form, never a copy of the message. A consumer that wants none leaves the arm out of its brief.

It is an arm-table member, `Arm::Emit`, declaring the guard's knobs for the notice alone. It exits 0, and a refused knob read is a refusal (gate-sdk/SPEC.md §The non-gate arm).

## guard-verdict

`--guard-verdict [--sandbox] [--powershell | --monitor] [--background] [--child [--confinement-root <path>]] [--bin <binary>] (--stdin | [--] <command>)` prints the decision the shell guard returns for `<command>`. **The member is the gate binary's arm**, reached as `bash gate-sdk/bin/run-gates.sh --guard-verdict …`. It is spelled bare because its child runs the consumer's rule command and any binary `--bin` names (gate-sdk/SPEC.md §The non-gate arm).

**What it asks.** It builds the hook payload with `--run-guard-tests`' own builder, carrying the command, the tool `--powershell` or `--monitor` names (else the bash one), and the background flag under `--background` (gate-sdk/SPEC.md §The hook contract). It spawns `<binary> --hook shell-guard` with the payload on stdin. `<binary>` is the running binary, or the path `--bin` names, so a released binary is asked the same question. To ask one, extract it from the Release's per-target archive `checkwright-gates-<version>-<target>.tar.gz`, check it against the sidecar beside it, and mark it executable. No arm fetches it: a fetch would make the arm a network spawner and a second copy of the bootstraps' target resolution and digest check (installer/SPEC.md §The gate binary). The child's `GATE_SDK_NATIVE_BIN` names the binary asked, and its `GUARD_KIT_LOG` and `GUARD_KIT_PRIOR_ART_LOG` each name a file of the arm's own under `GATE_SDK_TMP_DIR`, removed once the child exits. So a verdict probe never files a synthetic command as friction, nor counts a synthetic prior-art hit (§The prior-art advisory).

**`--monitor` takes neither `--powershell` nor `--background`**, since a call names one tool. **`--child` sends the payload with a child id** and a transcript whose first user record declares nothing, so the answer is the one a dispatched session with no declared root meets, whatever `GUARD_KIT_UNREAD_ROOT` says of one that cannot be read. Without it the payload names none and the answer is the main session's. It combines with every other flag.

**`--confinement-root <path>`**, taken only beside `--child`, makes that child declare `<path>`: the transcript's one user record then holds the line `confinement-root: <path>`. The arm writes it under its own scratch, points the payload at it by the route the guard reads (§The declared confinement root), and removes it once the child process exits. The value takes the command's substitutions and is otherwise written as given, so a relative one asks what a malformed declaration meets.

**Where it asks.**

- **In the tree by default**, from the git toplevel. The answer is the one the hook returns there: the consumer's rule command, the knob files, the work tree's state and the liveness records all take part.
- **Under `--sandbox`**, from inside a sandbox `--run-guard-tests` builds, by its own builder, removed once the child exits (§Testing). There the answer is the generic ruleset's alone, the one a row of the decision table pins, and it depends on no knob file: the child's environment drops what a sandboxed case's does (§Testing). That makes it the mode for asking a release: in the tree, a knob a later release added refuses an earlier binary's knob read, and the guard then blocks every command.

The command takes the decision table's substitutions (§Testing), `@ROOT@` naming the mode's root, so a table row's command is pasted as written. The call is judged as a session of that root's project. It arrives as the one operand, read verbatim after `--`, or under `--stdin` as the whole of standard input with one trailing newline dropped. A quoted-delimiter heredoc carries any spelling past the guard that reads the arm's own command line.

**What it prints.** Line one is the decision, in the decision table's ladder (§Testing): `block`, `advise`, `allow`, `rewrite`, `note` or `fallthrough`, or `exit<rc>` and `unknown` for an answer the ladder does not place. The member never prints the note key, so a verdict of the shell guard does not read `note`, and only a consumer's rule makes one read `rewrite`. The child's stdout follows it verbatim, and the child's stderr goes to the arm's stderr verbatim, so a refusal's exit and an allow's reason are read where the hook wrote them. The notice of §Layout and configuration follows on stderr where one is owed. The ladder is `--run-guard-tests`' own function.

**Exit:** 0 when the child answered, whatever its decision. It exits 2 for a usage error, a `--bin` path that is not an executable file, or a working directory outside any repository without `--sandbox`, and 3 for a scratch dir or sandbox that cannot be made, or a child that cannot be spawned. `-h` or `--help` first prints the usage at exit 0. Every grammar refusal prints it on stderr at exit 2:

- a surplus operand;
- a leading-`-` operand before `--`;
- a command operand beside `--stdin`;
- `--monitor` beside `--powershell` or `--background`;
- `--confinement-root` with no value, with one that opens with `-`, or without `--child`;
- no command at all.

Its knob roster is `GATE_SDK_TMP_DIR`, `GATE_SDK_RUN_SCRATCH_DIR` and the shell guard's own knobs, which the child reads itself (gate-sdk/SPEC.md §The non-gate arm, a dispatching arm's declaration). **Honest limits:** the sandbox carries the decision table's fixture files and settings and nothing of the tree's. The arm reports what the binary asked returns, and never what a harness would do with an answer it does not recognize.

The arm is `native/src/emit/guard_verdict.rs` and its `ARMS` row. Its seam cases live in `gate-tests/guard-verdict.test.sh`.

## check-door-binding

Invariant, three assertions over the tracked tree:

- **A — no kit-shipped surface outside the fail-open set names a front-end stub as a command to run**, which holds every adopter-facing surface on the binary;
- **B — no kit template names a path to the gate binary**, which holds the provenance seam A's placeholder depends on;
- **C — over a consumer-configured surface set beyond the kit roots, no door sits on a site that has not declared itself contributor-facing**, which reaches surfaces A cannot see, a consumer's own `README.md` and documentation tree among them.

**The corpora.** A and B read every kit root's `README.md` and its `templates/`, `lib/` and `bin/` trees, minus the fixture and harness corpora `gate-tests/` and `smoke/`. B is scoped to `templates/` alone, the only kit surface an adopter copies and fills.

C reads `GUARD_KIT_DOOR_ROOTS` (§Layout and configuration), each entry a file tracked in the repository that holds it, or a directory yielding the members tracked there, under A's prune. A directory with no tracked member, such as a nested repository's or a submodule's own root, is refused at exit 2, as an entry that is neither is. So is one whose every tracked member the prune drops, such as the parent of a `gate-tests/`, since a clean there would answer for files nobody read. Neither a submodule nor a symbolic link to a directory is a member of a directory entry: the repository tracks no file under either. An absolute entry below its root reads them there, and one for the root is refused as above. A relative entry is read against the project's own tracked files, so any path inside a nested repository is refused alike, and an absolute one is read in the repository that holds it. The knob is **empty by default**, and then C is inert. Tracked rather than walked, because a filesystem walk of a documentation tree reaches a site generator's local build cache, whose copy of a page would red twice over.

**A configured member whose name ends `.rs` is read as Rust source, for its output strings.** A gate's, a hook member's or an emitter's printed remedy reaches an adopter as surely as a page does. It is read up to its test module, the first `#[cfg(test)]` line followed by a `mod tests {` line at any visibility, the cut the crate's `check-reads-couples` reader makes, since a test literal is no output string. A line whose first non-blank characters are `//` is never a door site: a comment is not output, and the crate's comments cite doors in prose. Every other line is read by the markdown reading's predicate unchanged, so a string literal carrying `bash gate-sdk/bin/run-gates.sh --emit x` is a door because an interpreter word precedes it. **Its honest limit is the continuation line.** A literal ending in the stub name, its arm supplied through a `{}` argument, carries neither the interpreter word nor a following arm on its line. The reading catches a door only where the door and its arm share a line.

**C is a third assertion rather than a widened A, because the corpora differ in kind.** A's *kit-shipped* surfaces are adopter-facing by construction and need no per-site declaration, which is why A reds on a bare door. A consumer's own surfaces are **mixed-audience by nature**: a landing page's headline try-it command and a contributor battery register live inside one file. One assertion over both would leave its red line ambiguous about which rule was breached and would move every consumer's A verdict on upgrade. C is additive: with its corpus knob unset, no verdict changes.

**C's discriminator is default-deny plus a site declaration.** The token is `<!-- door-contributor: <reason> -->`, or `// door-contributor: <reason>` in a Rust member. The reason is mandatory on the `comment-tier-exempt:` convention (canon-kit/SPEC.md §The shared spec adapters): an empty reason is malformed and reds rather than exempting. The reason is echoed into the red-line detail as an audit trail, `[drain-exempt:]`'s ground (lifecycle-kit/SPEC.md §check-stage-entry).

- **There is no `door-adopter:` twin.** The unmarked case is adopter-facing, because declaring the complement on every other door would be a roster maintained against itself, as context-kit/SPEC.md §bin/env-probe's audience axis rules for its own empty value. Default-deny closes the failure this assertion exists for: a new page's door reds the day it lands, with no roster to remember to update.
- **No pre-build exemption.** A door on a configured corpus reds even where the site states its own precondition, such as the binary not being built yet, because a stated precondition is prose and the discriminator is the token. The repairs are exactly two: name the arm on the binary the `GATE_SDK_NATIVE_BIN` knob resolves, or declare the site contributor-facing.

**Two scopes, because a one-site-one-declaration grammar is unaffordable.** *Site scope* is the declaration on the door's own line or the line above, the shared exempt window this repo's other valves ride. *Span scope* is a declaration standing alone on its line, covering every door to the end of its enclosing unit, resolved two ways:

- the **fenced block** it immediately precedes, which covers a multi-line command register without HTML comments inside a `bash` fence;
- the **whole file**, when it stands before the file's first `#` heading, which lets one emitter edit cover a whole generated page.

**A door inside a generated region takes its declaration from the emitter, never from the page**, because the next regeneration erases a declaration written into emitted output. **A Rust member takes site scope alone.** It has no fence, and its `#[…]` attribute lines would read as the whole-file scope's first `#` heading. A door inside a multi-line string literal is split into its own literal so the declaration can stand on the line above it.

**Two alternatives are refused.** *A configured roster of adopter-facing sites* is the trivially-true proxy gate-sdk/SPEC.md §When a gate earns its place bars: a page added tomorrow is absent from the roster and reds nowhere, manufacturing confidence exactly where the defect recurs. *A gate-side path heuristic*, a root surface adopter-facing and a docs tree contributor-facing, measures false on the file that matters, both audiences living inside one `README.md`.

**C reuses A's predicate rather than copying it.** `is_door`, `token_span` and `names_fail_open_arm` are one implementation, so A and C cannot disagree about whether a line is a door. The fail-open arm exemption is corpus-wide and keys on the arm alone.

**The door/file discriminator is what makes A decidable.** A mention of `run-gates.sh` or `run-gates.ps1` is a **door** when it is *spawned*, carried by an interpreter word (`bash`, `sh`, or PowerShell's `-File`), or when an **arm** follows it. Every other mention names the program as its subject: `` `run-gates.sh` runs gates, not tests `` is a sentence about a file, and a `GATE_SDK_PORTABILITY_PATHS` entry is a file whose shell dialect is checked. **A stub names itself**, so a file whose own basename is a door spelling is not swept: the spelling is retired as an *adopter-facing* door, not as the file's name.

**A permission pattern is not an invocation.** A door inside a `Bash(…)` grant wrapper tells a harness what to *allow*, not what to run. The recommended allowlist must name every door a session spawns, the binary and the front end a pre-build clone reaches (§The recommended allowlist), so an allowlist naming the front end is required. The wrapper shelters only what it encloses: a `Bash(…)` closed earlier on the line does not exempt an invocation after it. <!-- harness-binding: the gate parses the shipped binding's rule wrapper -->

**The exemption keys on the arm, never on the file.** The fail-open arms, `--hook` and `--statusline`, name the front end in the shell-form registrations that remain: a value the harness can run only through a shell, and the prose publishing one (gate-sdk/SPEC.md §run-gates). A door carrying one is exempt *wherever it sits*, a JSON `command` value included. The set is read from the crate's `FAIL_OPEN_ARMS` declaration, the one `check-front-end-fail-open` holds both stubs to, so neither gate can disagree with the other about which arms those are.

**B reads a path to the artifact, never its bare name.** It can fail for a real reason, an author pasting their own `scripts/checkwright-gates` into a shipped template, and no other gate covers it. The bare name is the kit's own vocabulary, and the basename comes from the crate's package name, so the assertion and the binary cannot drift apart. An assertion that an install arm resolves every template substitution marker is refused. No arm writes an adopter's settings and none is to be built (§The recommended allowlist), so it would red on every marker for a reason no build could fix.

**Red** names the file and the violating line for A, the template and the path literal for B, and the file, line and undeclared door for C. A malformed declaration is its own finding, so the red line says which rule was breached. It **exits 3** on a corpus it cannot read and **2** on a configured entry resolving to neither a tracked file nor a directory, never a false clean. **The clean line prints all three counts**, surfaces swept, templates among them and configured surfaces swept, so a corpus that shrank to nothing is visible on green. The third is a **report, not an assertion**: it has no floor and no exact-count arm, so a pruned corpus prints a smaller number and stays green.

## compare-settings-allow

Advisory: the deterministic prune-candidate set for the close-stage audit, three questions over the local overlay and five over the user-level settings file. Read-only: it reports candidates and never mutates, and the operator prunes. It is the detector, not the policy, so a local entry it does not list can still be one-off junk worth pruning by judgment.

- **Redundancy** — which local allow entries a glob in the committed settings already grants. A committed pattern subsumes a local entry when the local string matches it under shell-glob semantics, with the prefix idiom (gate-sdk/SPEC.md §The hook contract) and a sole closing space-led `*` read word-bounded (§The shell guard). The match core is `guard::allow_match`, shared with §scan-prompts.
- **Breadth** — which local globs would auto-allow a command the consumer called bad, below.
- **Dead path** — which local entries name a script absent from the tree, below.
- **The user-level file** — its dead paths, write forms, lost defaults, shadowed values and project paths, in one section, below.

**The advisory is the `--emit-compare-settings-allow` arm-table member, both halves forced.** It is a **table member** on the forced-family test, as `--emit-scan-prompts` is. Its declared knobs are six rows of guard-kit's table (§Layout and configuration), `GUARD_KIT_SETTINGS`, `GUARD_KIT_SETTINGS_LOCAL`, `GUARD_KIT_BREADTH_PROBES`, `GUARD_KIT_BREADTH_DECLARED`, `GUARD_KIT_SETTINGS_USER` and `GUARD_KIT_RO_FORMS`, and delegation-kit's `DELEGATION_KIT_AGENT_DIR`, and the knob-file derivation and the roster checks read a member's declared roster. It is an **`Arm::Emit`** because every report path returns 0, the advisory never rendering a verdict, and the non-zero paths are the operand refusal at exit 2 and the unparseable committed file at exit 3, so the `{0, 2, 3}` collapse discards nothing. **`--count` does not make it an `Arm::Run`**: answering two integers on stdout is `--emit-queue-index extent`'s reading of the family, a *query* tool rather than a generator.

**Three knobs are collections, read with existing mechanism.** `GUARD_KIT_BREADTH_PROBES` is an indexed knob read as a list, and `GUARD_KIT_BREADTH_DECLARED` and `GUARD_KIT_RO_FORMS` keyed ones read as maps. The whole contract of a breadth declaration is the **key**, so a value-only read would silence nothing and report nothing while passing every element-shape check.

**The member spawns no external program.** Every settings file is read in-crate rather than through `jq`, so an unreadable allowlist never reads as an empty one on a machine that lacks a tool. `--emit scan-prompts` and `--guard-json allow-entries` (§Consumer rules) take the same reader, so no guard-kit reach an adopter runs needs `jq`.

**The overlay comparison distinguishes unreadable from absent.** An **absent** file is zero entries. An unparseable or unreadable **local overlay** takes the no-overlay path, the header and `no <path> — nothing to compare`, or `0 0` under `--count`. An unparseable **committed** file is a **refusal** naming the path, exit 3: reading it as empty would print *no redundant local entries* over every local entry a committed glob may already grant.

**An operand outside the closed set is refused, and its usage lives here.** The one operand is `--count`. Anything else, `--help` included, prints `usage: --emit compare-settings-allow [--count]` on stderr at exit 2. An `--emit-` member has no front-end `case` arm, since `--emit <name>` composes its flag, so its usage lives at its own shape refusal (gate-sdk/SPEC.md §The bin/-tool contract). It is not a *reader instance* of that contract: its one operand comes from a closed set, so validating membership validates shape.

**Breadth.** Redundancy asks whether a committed glob already grants a local entry; breadth asks whether a local glob would auto-allow a command the consumer called bad. Both are one call to `guard::allow_match`, the breadth question swapping its arguments to match the probe against the local glob, so the word-bounded prefix-idiom reading is shared. The findings are distinct sets. The breadth report names the local glob and the one probe witnessing its breadth, and the operator disposes: narrow the glob, or record that the breadth is intended.

**The disposition's criterion is security, not tidiness.** Breadth is kept wherever it is safe: an allow match short-circuits the permission classifier outright, so a broad rule *saves* model calls, and narrowing one costs something on every call it stops matching. Narrowing is warranted only where a **destructive form sits inside a blanket grant**: a hard reset, a working-tree clean, a force push, a bare `checkout --` discarding local changes. A glob broad only in a harmless direction is declared intended, never trimmed.

**Applying the disposition is the operator's authority.** The session the operator is present in applies it on the operator's behalf, never the operator's hand and never a delegated session. A finding here is neither queue work nor build work, and it is not left standing: the allowlist is how the friction the close stage measures is paid down (§The close-stage triage step), so a prepared diff nobody applies leaves that loop open. Impact gates the application: a **high-impact** edit waits for the operator's explicit confirmation, and a **low-impact** edit is applied and then reported, never asked. The file sets the bar, because the files differ in reach:

- **low-impact in any of the files** — an edit that only narrows: pruning a redundant or one-off entry, narrowing a glob, adding a deny or ask entry;
- **high-impact in any of the files** — an edit that relaxes a guard: a removed deny or ask entry, a removed or weakened hook, an env override such as a raised pause threshold;
- **a widening** — a new or broader allow entry — is high-impact in **the committed settings file**, which every clone reads. In **the local overlay** it is high-impact only when it reaches a write, execute, network or destructive form, and a local widening to a read-only command or a fixed literal is low-impact. In **the user-level file** it is high-impact, since every project its owner opens runs under it. So is any edit to that file's auto-mode block, which sets what the classifier blocks: restoring a lost defaults splice restores built-in allow entries as well as built-in refusals.

A **delegated** session may only *prepare* the edit, deriving the diff, stating its security grounds and recording both, and hand it up. The ground is that the work is not executable where a delegated session runs: a permission classifier denies the edit, and no operator is present to give the confirmation its impact may owe. The refusal that remains is permission laundering, a supervising session applying a delegated session's diff **without the confirmation its impact owes**, which turns the permission boundary into a formality. Confirmation is the operator's act, never the supervisor's, and it does not bind the harness. A permission classifier may still deny a confirmed edit in the operator's own session; the session then stops, names the denied edit and lets the operator grant it, never retrying a narrower spelling to slip past the denial. A delegated session that meets the refusal and stops has behaved correctly.

**The probe set is probes rather than a roster** (`GUARD_KIT_BREADTH_PROBES`, §Layout and configuration, consumer config). Each entry is a single witness whose auto-allowance would be bad, not a member of a set claimed complete. A missing probe costs one witness and can never produce a false green, because no completeness is claimed, and a report worded as coverage would be the false-confidence proxy gate-sdk/SPEC.md §When a gate earns its place refuses. With no probes declared the breadth section is omitted entirely rather than printed clean, so a consumer that declared no vocabulary cannot read silence as coverage.

**The second disposition has a mechanism, and where the ruling lives is what makes it durable.** `GUARD_KIT_BREADTH_DECLARED` (§Layout and configuration) maps a permission-rule string to the reason that breadth was ruled intended, a pair because a bare list re-loses the reason. It lives in the **committed** config the consumer tracks, so the ruling survives in a reviewable surface rather than a session's memory or a commit message. That fixes where a declaration *lives*, not what the breadth question *reads*, which stays the local overlay. An over-broad local glob re-reports until a **committed** declaration rules it, and a per-clone declaration cannot silence one.

**The declaration match is exact-string, never glob.** An entry is declared when the exact local allow-rule string is a key of the map. Routing it through `guard::allow_match` is refused: one declaration could then silence globs the operator's ruling never named, and a ruling about intended breadth is a ruling about **one** glob. So narrowing or re-spelling a declared glob drops its declaration and the entry re-reports, which keeps a declaration from outliving the glob it ruled.

**A declared glob is not dropped from the report.** The over-broad set partitions in two and both halves print:

- **narrowing candidates** — over-broad and undeclared, printed with the two-disposition help text above.
- **declared intended** — over-broad and declared, printed as `<glob>  ⊇  <probe>  — <reason>` under its own heading, with help text naming the committed config as where the ruling lives.

Dropping a declared glob would make the knob a silencer whose contents nobody reads, and a field with no named reader is removed rather than shipped (canon-kit/SPEC.md §The causal-completeness check, point 4). An over-broad set that is **entirely** declared therefore prints the declared section and **no** narrowing section, where *no over-broad local entries* would be false. With the map empty, the default, the partition is trivial and the declared subsection is omitted. The asymmetry with `GUARD_KIT_BREADTH_PROBES` is deliberate: an empty probe set omits the whole breadth section because silence there could read as coverage, while an empty declaration set omits only the declared subsection, where an absent section says exactly that nothing was declared.

**The honest limit: a declaration can outlive its subject and nothing notices.** The knob records a ruling; it does not verify that the glob it names is still in `GUARD_KIT_SETTINGS_LOCAL`, still over-broad, or still real. A stale-declaration report is refused, because it would print every declaration naming a **committed** glob as stale. A committed glob is never in this report, so a declaration naming one is a durable record the report does not read, the shape a re-derivation of the committed allowlist produces when it rules a glob safe and keeps it broad. The knob does not make a gate of the tool: the placement ruling below turns on exactly the operator intent it records.

**This is the criterion's home rather than a gate, by ruling.** The subjects are a gitignored per-machine file and a file outside the tree. CI can see neither, and the verdict depends on operator intent (a blanket grant is fine in a throwaway sandbox). That is the high-false-positive shape §When a gate earns its place holds back for an attested miss. What replaces the gate is a scheduled reader, §The close-stage triage step.

**That ruling is about these subjects, not about settings checking generally.** Both clauses fail on the *committed* file: it is tracked, so CI sees it, and "does this path exist" and "does the harness read this key here" are facts no operator intent can move. A predicate of that shape over it is therefore gated, by the kit that owns the committed settings file as a gate subject: context-kit/SPEC.md §check-settings-paths and §check-settings-scope. This kit holds the three allow-list readers in the tree and ships no gate for them; co-location by parsing technique does not outrank placement by governed surface.

**Dead path: which overlay entries grant a script that is gone.** A grant naming a deleted script breaks nothing, but every reader of the overlay must re-verify which lines still mean anything, and a dead grant beside a renamed tool reads as coverage. The report lists each local entry whose command token is a literal `.sh` path that does not resolve, as `<entry> — no such file: <path>`, in a dead-path section between the redundancy and breadth sections. Its clean line carries the checked count, which tells a predicate scoped to the array from one that matched nothing.

- **The token is context-kit/SPEC.md §check-settings-paths' extraction predicate, called rather than copied**, since the scoping is ruled there and a second extraction would drift.
- **Resolution differs.** An absolute token resolves as written, because a per-machine grant is routinely absolute; any other resolves against the repository root, where the front-end runs.
- **It is advisory here** for the reason the placement ruling gives about the overlay, though that section gates the same subject for the committed file.
- **It needs no vocabulary**, existence being a filesystem fact, so it has no probe knob and no opt-in. The no-overlay path prints no dead-path section, and the member's spawned-program set stays empty.

**The user-level file** is `GUARD_KIT_SETTINGS_USER`, by default the user-scope file (gate-sdk/SPEC.md §The hook contract). Every project its owner opens runs under it, and no commit shows it, so its defects have no other reader. The section prints last, whether or not a local overlay exists, one row per finding, grouped by class:

- **Dead path** — an allow rule whose command token is a literal `.sh` path, by the overlay report's own extraction, that is absolute or `~/`-led and names no file. A relative token is counted as skipped, since a user-level rule reaches every project.
- **Write form** — a rule of either shell (gate-sdk/SPEC.md §The hook contract) holding a wildcard, the prefix idiom included, whose command word is a read-only tool with a declared write or execute form. A PowerShell rule's command word is read in lower case, since the harness matches such a rule without regard to case. The lookup is the grant `ro_pipeline`'s: the consumer's `GUARD_KIT_RO_FORMS` entry, else the kit's table. `sed`, `awk` and `xargs` have one by construction. The rule looks like a read and grants a write, as `sed -n` before a wildcard grants `-i`. `find` is excepted, because the harness withholds its write and execute actions from a wildcard rule. A rule that `GUARD_KIT_BREADTH_DECLARED` names prints with its reason instead and counts as no finding.
- **Lost defaults** — an auto-mode list that is set and does not hold the defaults splice, so it replaces the harness's built-in entries instead of adding to them. Each of the block's lists is judged alone, and an empty one is set.
- **Shadowed** — a key whose value does not take effect where a reader expects it. A per-model row replaces the top-level key of the same name for its model, and is listed where the two values differ. The subagent cache setting outranks the cache lifetime each agent definition declares, and is listed with every definition in `DELEGATION_KIT_AGENT_DIR` that declares another.
- **Project path** — an allow rule carrying an absolute or `~/`-led path inside a repository, where a `.git` entry stands in the path's directory or one above it. The rule belongs in that project's own settings. A path is any word of what the rule wraps, an option's or an assignment's value included, and the nearest repository above it is the one read. A repository holding the config home itself is no project here, so a home kept under version control lists nothing.

With no finding the section prints one clean line, with the rules read, the script paths checked and the relative ones skipped. An absent file prints `no <path> — nothing to read`. A file that is unreadable or holds no JSON object prints `cannot read <path>`, and agent definitions that cannot be read print a line saying so, never the clean line. All of them exit 0.

**The honest limits.** The section reads the allow list, the auto-mode block and the keys named above, and no other key. It reads one file, so a value that managed settings, an environment variable or a settings value given at launch outranks is reported as written. A per-model row is often the harness's own, saved when a level is chosen for a model, so a shadowed row is a question and not a fault. A project path that is gone from the disk has no repository to find and is listed only where it names a script.

The write-form class reads a PowerShell rule's command word as the program of that name, and it holds no alias table. On Windows, `sort` is an alias of a cmdlet that writes no file, so its row is a false one, and a breadth or forms declaration clears it. The harness documents that it withholds `find`'s actions for a Bash rule and says nothing of a PowerShell one, so an unlisted PowerShell `find` rule is unread, not cleared. The dead-path class reads Bash rules alone, the extraction it shares being theirs.

**`--count`** emits two bare counts on one line, redundancy first and breadth second. The breadth number counts the **narrowing candidates**, not every over-broad entry, because the count answers *how much is outstanding* and a declared entry is not outstanding. A third number, for the declared or the dead-path set or for the user-level file, which `--count` does not read, is refused: no reader needs it, and a consumer may already parse the two-number line.

## wakeup-guard

Optional second guard, same `--hook` dispatch, opposite posture: it blocks self-scheduled wakeups (the wake tools, gate-sdk/SPEC.md §The hook contract) unconditionally and logs each attempt. A stored prompt re-fires in a later session as if the user typed it, long after its premises are stale, and the scheduling call is invisible at the moment it matters. **Fail-closed**: the matcher proves the tool identity, so a logging failure still denies. Deliberate scheduling stays possible by disabling the hook for a session, since the block is the default, not a capability removal.

Each attempt line is a local-zone stamp in GNU `date -Is`'s shape, `YYYY-MM-DDTHH:MM:SS±HH:MM`, then the payload's `session_id`, `tool_name` and `tool_input` as one JSON object in that key order, `null` for a field the payload lacks. The binary builds the stamp in process and spawns nothing, so a hook started with no userland on `PATH` still stamps. Its offset is the C library's for the instant on unix and the zone bias in force on Windows, held there by a `crate-tests-windows` case. <!-- harness-binding: the attempt log's line grammar -->

**It runs with neither a project nor a repository** (gate-sdk/SPEC.md §The harness-integration arm), and under that arm's tree-free mark `GUARD_KIT_WAKEUP_LOG` must be absolute. A relative value, the default included, or a `--knobs` file the arm cannot use costs the record and never the rule. The call is denied with a denial naming neither a repository nor close's triage. A lost record's sentence names the knob or the file and the fault in place of the logged one, so it is never silent, and a log the append cannot open or write is a lost record too, in a repository as with none.

The attempt log is a capture-tier surface on the friction log's terms: gitignored, advisory, reclaimed by the triage pass. It declares itself so whether or not the consumer wires the hook, because the tier has to hold the file the *first* time the guard fires:

close-surface: .workflow/wakeup-attempts.log advisory reclaim=bash gate-sdk/bin/run-gates.sh --emit capture-drain .workflow/wakeup-attempts.log

### escalation-guard

escalation-guard is the wakeup-guard's sibling, with the same `--hook` dispatch, a tool-targeted matcher and a separate opt-in hook, but **advisory, not fail-closed**, and with the opposite failure posture: an advisory never blocks a message, so any inability to inspect the payload passes silently. Registered as a before-tool-call hook on the message tool (gate-sdk/SPEC.md §The hook contract), it fires only on a message addressed to the lead, which a background stage session reaches as `main`. It advises, feeding the context envelope, when that message lacks any of the decision-shape headers **Question / Options / Recommendation / Evidence**. A downward or peer-directed message, or one already carrying those headers, passes untouched.

It is the mechanical floor under lifecycle-kit's lead protocol (lifecycle-kit/SPEC.md §templates/lead.md): prompts request the escalation shape, and this guard enforces it. The header grammar is the kit's mechanism; the ruling-class roster, what a stage session must escalate at all, stays consumer config in the dispatched agent definition. Opt-in is the consumer's settings registration, the wakeup-guard's valve; absent it the arm goes undispatched, the intended default. **No gate observes the wiring**: `check-settings-pins` and `check-memory-off` stay green either way, so a session decides whether to wire an optional guard by reading this section, never by predicting a gate's verdict or reading the guard's source. It sources no config and writes no log, so nothing accrues for the close-stage triage. It reads its payload alone, so it runs with no repository as it runs in one (gate-sdk/SPEC.md §The harness-integration arm), and a `--knobs` file it cannot use declines with the advise envelope.

## The close-stage triage step

[`templates/close-triage.md`](templates/close-triage.md) is the recurring step a consumer splices into its close-stage skill, filling the `housekeeping` slot of lifecycle-kit's close template. The step, in order:

1. Drain the friction log, run `scan-prompts` over the drain, and resolve each recurring pattern by the triage criterion.
2. Drain and review the wakeup log, if present.
3. Run `compare-settings-allow` and take its **three** dispositions over the overlay: prune the listed redundant local entries, and prune the listed dead-path ones. For each narrowing candidate the breadth report names, narrow the glob or record its breadth as intended in a `GUARD_KIT_BREADTH_DECLARED` entry in the committed config. That moves it to the report's declared section and stops it re-reporting. Then read the user-level section and dispose of each row as the template states for its class.
4. By judgment, prune the remaining one-off exact-string local entries and promote recurring safe patterns to the committed settings as globs.
5. Remove the drained friction log.

Pruning holds two judgments the reports cannot make. An entry naming a **script path** rather than a fixed command is not content-pinned, since it grants whatever the file says at run time; its sanctioned form is the `--scratch-run` arm (§scratch-run), whose echo is the compensating control. And widening the committed set is the consumer's call: a session does not widen its own auto-allow set on its own say-so. The goal is a small local set, every durable pattern in the committed, reviewable allowlist, and no local glob auto-allowing a command the consumer declared bad. One step, two reports, one reader: no new invocation point and no new schedule.

The friction log is a capture-tier surface with no forcing function, since nothing refuses a close that skips it, so it declares itself advisory on the close-surface roster (lifecycle-kit/SPEC.md §The close-surface roster), naming the clear above as its reclaim path:

close-surface: .workflow/prompt-friction.log advisory reclaim=bash gate-sdk/bin/run-gates.sh --emit capture-drain .workflow/prompt-friction.log

## Layout and configuration

```
guard-kit/
  guard-tests/cases.tsv     # expected-decision <TAB> state <TAB> command
  guard-tests/escalation-cases.tsv  # expected-decision <TAB> to <TAB> message; read by the escalation guard's crate test
  gate-tests/compare-settings-allow.test.sh  # the report's sections, counts and refusals
  gate-tests/consumer-rules.test.sh  # the consumer stage's protocol, the tool guard's, --guard-json's seam cases and the consumer and tool lanes'
  gate-tests/door-binding-corpus.test.sh  # assertion C's two fail-closed exits and its split layout, which a one-pair harness cannot spell
  gate-tests/git-mutation-under-producer.test.sh  # the records and the launch advise, over live processes a decision-table row cannot start
  gate-tests/guard-config-knobs.test.sh  # the knob values a decision-table row cannot vary, each under a sandbox GUARD_KIT_KNOB_FILE: the prior-art advisory's notes and hit log, the notice and the knob refusals' block
  gate-tests/guard-primer.test.sh  # the primer's lines and its notice
  gate-tests/guard-questions.test.sh  # a judged call leaves every file of its repository as it was
  gate-tests/guard-verdict.test.sh  # the --guard-verdict arm's grammar, modes and output
  gate-tests/payload-cwd-readers.test.sh  # relative words from a subdirectory session and words through a link, a working directory and a disk a decision-table row cannot vary
  gate-tests/rewrite.test.sh  # the --rewrite arm's operand refusals and write
  gate-tests/scan-prompts.test.sh  # the ranking's split, groups and counts
  gate-tests/scratch-run.test.sh  # the --scratch-run arm's seam cases
  gate-tests/untrusted-read-guard.test.sh  # the untrusted-read-guard member's Read, Grep and Glob payloads under a sandbox HOME
  gate-tests/worktree-confinement.test.sh  # rule `worktree_confinement` from a scratch linked worktree and under a declared root, and the fall-through log's home
  gate-tests/write-confinement-guard.test.sh  # the write-confinement-guard member's edit-tool payloads over a scratch main checkout, its linked worktree and child transcripts
  templates/guard-config.knobs
  templates/settings-hooks.json  # the before-tool-call wiring snippet
  templates/settings-allow.json  # the recommended allow entries, merged by hand
  templates/close-triage.md
  smoke/install.sh
  smoke/violation.sh
```

The shell guard itself is compiled: the member is `native/src/hook/shell_guard.rs` and its reader, list and grant are `native/src/guard/` (§The shell guard), shipped in the gate binary rather than in this kit's tree.

Config is a **knob file**: copy `templates/guard-config.knobs` into the gates dir as `guard-config.knobs` (or point `GUARD_KIT_KNOB_FILE` elsewhere) and set any knob below; defaults fill what the file leaves unset. guard-kit's knobs are **static**: the binary resolves them in process from its own defaults table and the consumer's knob file; `bash gate-sdk/bin/run-gates.sh --emit knob-roster` prints each one with its shape and rendered default. A gitignored `guard-config.local.knobs` in the gates dir is the home for a private value a tracked file cannot carry. The grammar, that `.local` overlay, the environment-over-file precedence for a scalar, and the refusals — a set `GUARD_KIT_KNOB_FILE` that does not exist, a left-behind `guard-config.sh` or `guard-config.local.sh`, a non-empty file named by the retired `GUARD_KIT_CONFIG_FILE` — are gate-sdk/SPEC.md §The knob file's. The shell guard resolves the values in process, and a refusal reaches the hook as a block carrying its text (§The shell guard). A derived default below names the knob it reads as `${NAME}`, or as `${NAME:-<default>}` so the roster's rendered literal reads as agreement.

**Away from the session's project, a hook of this kit keeps that project's configuration.** This holds where the harness names a project to its hooks. A call is away from it in a repository that is neither that project nor a work tree the project lists, or in no work tree git answers (gate-sdk/SPEC.md §The harness-integration arm). *A downloaded repository's own knob file could otherwise switch refusals off, or name a program of its own to run on each call, and one git cannot read could switch every hook off.*

- **The knobs** are the project's, as under a designation naming it (gate-sdk/SPEC.md §Layout and configuration). So are the gate binary, the logs, the producer records, the relative scratch members and the relative untrusted roots. The other repository's own records, and the scratch dirs of its main checkout, count for nothing there.
- **The rule commands** `GUARD_KIT_CONSUMER_RULES_CMD` and `GUARD_KIT_TOOL_RULES_CMD` name start at the project's toplevel, and their relative paths resolve there. Under a designation those paths resolve in the designated project wherever the call is made, a call inside the session's project included. There the command still starts at the toplevel the call stands in, and elsewhere in the designated project (gate-sdk/SPEC.md §The harness-integration arm).
- **The subject** stays what the call acts on. In another repository every rule judges there. With no work tree, the rules judge the paths the call names from its own directory, and a target only git can describe is unread (§The unread posture). The grant is withheld in both (§The generic ruleset).
- **The order.** A `--project` token or `GATE_SDK_PROJECT` comes first, then the marker of the session's project, then the project itself. The other repository's marker is not read.
- **A refused read** is each member's own, as in the project. A named project that is no directory refuses at exit 2 inside a repository where the harness starts the binary itself, and where git answers no work tree the call goes as with none named. Through the front end no binary is found there, so the call is declined at exit 0 (gate-sdk/SPEC.md §The harness-integration arm).
- **With no project named**, the working directory's repository supplies the configuration, and where git answers no work tree a guard that is not tree-free declines.

These knobs hold the consumer's own vocabulary: `GUARD_KIT_BREADTH_PROBES`, `GUARD_KIT_DOOR_ROOTS`, `GUARD_KIT_BREADTH_DECLARED`, `GUARD_KIT_PRIOR_ART_ROOTS` and `GUARD_KIT_PRIOR_ART_MAP`. The kit ships no default entry for any of them, because which command is bad, which surface is governed, which breadth is intended, which directories hold past evidence and which verbs name a procedure are the consumer's facts, never the kit's (gate-sdk/SPEC.md §The provenance seam). A default root would also publish a path. Each defaults empty, and empty turns its feature off. Knobs, with this repo's layout as defaults:

- `GUARD_KIT_CONSUMER_RULES_CMD` — the consumer's rule command (§Consumer rules), a command knob: an indexed argv spawned directly, with no shell (gate-sdk/SPEC.md §The knob file); default empty, which runs no consumer stage.
- `GUARD_KIT_TOOL_RULES_CMD` — the consumer's rule command for the tool guard (§The tool guard), a command knob like `GUARD_KIT_CONSUMER_RULES_CMD`; default empty, which runs nothing.
- `GUARD_KIT_CONSUMER_CASES` — the consumer's own decision table (§Testing, the consumer lane), a repository-relative path in `cases.tsv`'s grammar; default empty, which runs no consumer lane. Under a project designation a relative value of this knob and of the next resolves in the designated project, as the command it drives does. The kit ships no table, because the rows test the consumer's rules.
- `GUARD_KIT_TOOL_CASES` — the consumer's tool-guard table (§Testing, the tool lane), a repository-relative path; default empty, which runs no tool lane.
- `GUARD_KIT_LOG` — derived default `${GATE_SDK_WORKFLOW_DIR:-.workflow}/prompt-friction.log`.
- `GUARD_KIT_WAKEUP_LOG` — derived default `${GATE_SDK_WORKFLOW_DIR:-.workflow}/wakeup-attempts.log`; absolute on a run under the tree-free mark (§wakeup-guard).
- `GUARD_KIT_SETTINGS` — default `.claude/settings.json`.
- `GUARD_KIT_SETTINGS_LOCAL` — default `.claude/settings.local.json`.
- `GUARD_KIT_SETTINGS_USER` — the user-level settings file `compare-settings-allow` reads (§compare-settings-allow). Default empty, which reads the user-scope file in the config home; `off` reads none and omits the section; any other value is the path, `~/`-led or relative to the toplevel included.
- `GUARD_KIT_BREADTH_PROBES` — array of permission-rule strings, each a witness that a local glob is too broad (§compare-settings-allow); empty omits the breadth report. Entries are full permission-rule strings rather than bare commands, matching the settings vocabulary the tool reads on both sides, so a consumer can probe non-`Bash` rules with the same mechanism.
- `GUARD_KIT_DOOR_ROOTS` — array of repo-relative paths, each a tracked file or a directory, naming the surfaces beyond the kit roots that `check-door-binding`'s assertion C sweeps; empty leaves C inert. An entry under the workflow directory is read in the repository holding the project's state, and every other in the subject tree (gate-sdk/SPEC.md §Layout and configuration). A directory entry yields its **tracked** members under assertion A's prune set. A consumer therefore adds a governed tree once, and every tracked page later added under it is swept with no further edit, the derivation-first half of C's default-deny. A local build artifact under that tree is no governed surface and is never swept. A member whose name ends `.rs` is read as Rust source (§check-door-binding). An entry resolving to neither a tracked file nor a directory is exit 2, the posture every sibling here takes, and so is a directory that leaves nothing to sweep.
- `GUARD_KIT_BREADTH_DECLARED` — keyed knob recording the breadths ruled intended (§compare-settings-allow), one `GUARD_KIT_BREADTH_DECLARED[<rule>] = <reason>` line each. The key is a permission-rule string and the value the reason that breadth was ruled intended; empty omits the declared subsection. **Keyed rather than a delimited indexed knob**, because a permission rule may contain any character a command may: every separator an indexed knob would need (`|`, `::`, a tab) is one a legitimate rule can carry. A key holds the rule verbatim, bounded only by the line grammar's key rule (no `]`, `=` or tab, which a live permission rule does not carry), and is unique by construction, so no *which reason wins* question arises. The tool walks the settings file's own allow list and looks each entry up, so report order never depends on the map's iteration order. The user-level section's write-form class takes the same lookup.
- `GUARD_KIT_PRIOR_ART_ROOTS` — array of paths naming the consumer's past evidence, its old run directories and session transcripts, which §The prior-art advisory reads; default empty, which turns the advisory off. A member is absolute, `~/`-led, or relative to the toplevel, the configuration's project for a call made outside that project. Its members are typically private paths, so they live in the `.local` overlay.
- `GUARD_KIT_PRIOR_ART_MAP` — keyed knob mapping a verb to the section owning its procedure, one `GUARD_KIT_PRIOR_ART_MAP[<verb>] = <file>§<heading>` line each; default empty, which turns the advisory off. **Keyed on `GUARD_KIT_BREADTH_DECLARED`'s ground**: a verb is held verbatim and unique by construction. The table validator refuses a value with no `§`, or with an empty file or heading, as a malformed knob (§The shell guard).
- `GUARD_KIT_PRIOR_ART_LOG` — derived default `${GATE_SDK_WORKFLOW_DIR:-.workflow}/prior-art-hits.log`, the advisory's hit log (§The prior-art advisory).
- `GUARD_KIT_RO_BINS` — the read-only programs the grant `ro_pipeline` covers (§The generic ruleset); default the grep/head/cat/find/jq family, plus `sed` and `awk`, whose program text the grant also reads. The kit's table lists each default member's options that only read. Any other member needs a `GUARD_KIT_RO_FORMS` entry, and is not granted without one. A member is one program name, compared whole. `xargs` is never granted, and `git` does not belong here, since most of its subcommands write.
- `GUARD_KIT_RO_FORMS` — keyed knob mapping a member of that roster to its write and execute forms, one `GUARD_KIT_RO_FORMS[<binary>] = <declaration>` line each; default empty. A declaration is a list of blank-separated forms, and a call taking any of them is not granted. For a program outside the kit's table, an entry other than `none` grants only a call with no option. `-x` is met in any cluster of short options and `--long` by any abbreviation of it. A single-dash word such as `-exec` is met whole, and `pos:<n>` where the call has that many operands. `none` declares that the program has no such form. A form of no known kind counts as taken, so a typo withholds. Its readers are the grant and `compare-settings-allow`'s write-form class (§compare-settings-allow). An entry for a program in the kit's table can only withhold more from the grant. In that report it replaces the kit's own forms. **Keyed on `GUARD_KIT_BREADTH_DECLARED`'s ground**: the key is a binary name held verbatim and unique by construction.
- `GUARD_KIT_SCRATCH_DIRS` — the gitignored scratch dirs: where rule `git_mutation_under_producer` reads its records, what rules `delete_root` and `worktree_confinement` leave open, and where the grant `ro_pipeline` lets output go; default `(".tmp")`. **From a linked worktree a relative member resolves against the main checkout**, because that is where delegation-kit homes a liveness record and a journal (delegation-kit/templates/agent-execution.md). Under a declared confinement root it resolves against the main checkout of the repository holding the payload's working directory, where the child's dispatcher reads its records, even where the root's repository is another. The worktree's own copy of a member is then no scratch home, so a record written there holds nothing.
  - **Under a project designation a relative member resolves against the configuration root** instead (gate-sdk/SPEC.md §Layout and configuration), in place of either main checkout, so a session working in a work repository writes its records where its project's readers look.

  **An absolute member also declares a scratch dir in another repository.** Name the scratch dir itself and no parent of it: rule `worktree_confinement` exempts every path under a member, so one that holds the main checkout exempts the whole checkout. The knob's lines replace the default whole, so list `.tmp` too.
- `GUARD_KIT_SCRATCH_POWERSHELL` — the PowerShell host the `--scratch-run` arm hands a `.ps1` body to; default empty, which is off. A value is a program named `pwsh` or `powershell`, bare or as a path, read as `PATH` names it (the final component less the host's executable suffix), and the validator refuses any other, which blocks every guarded call and refuses the runner. Its one reader is the arm (§scratch-run). A selector because whether the runner's grant reaches PowerShell bodies is a calibration.
- `GUARD_KIT_UNREAD_POSTURE` — whether a listed act in a form the guard cannot read is refused (§The unread posture), `off` or `refuse`; empty or unset is `off`. `advise` is read as `off` and draws the notice below, and the kit's validator refuses any other value. A selector because whether a model or a person judges what the guard passes is the consumer's fact (doctrine-kit/DOCTRINE.md, Policy-as-choice).
- `GUARD_KIT_UNREAD_ROOT` — the unread-declaration selector (§The declared confinement root), over `off`, `advise` and `refuse`, default `advise`; an empty value takes the default and any other is refused. Whether a confinement fails closed on a declaration it could not read is a calibration.
- `GUARD_KIT_CONFINEMENT_REACH` — how far the file tools hold a child that declares a root (§The declared confinement root), over `main-checkout` and `own-root`, default `main-checkout`; an empty value takes the default and any other is refused. A selector because the harness's own setting on writes outside its directories is one for the whole session, and whether a dispatched child is held closer is a calibration.
- `GUARD_KIT_OFF_RULES` — array of rule names of §The rule roster that judge no call; default empty. Any listed rule may be named. A removed rule's name loads with the notice below, and a name that never existed is refused.
- `GUARD_KIT_UNTRUSTED_ROOTS` — array of paths whose contents are bundle paths (§Untrusted downloads); default empty, which turns the root half off. A member is absolute, `~/`-led as `~/Downloads` is, or relative, and §Untrusted downloads says to what. A member naming a private directory lives in the `.local` overlay.

- `GUARD_KIT_UNTRUSTED_PREFIXES` — a whitespace list of component prefixes, each making a path holding a component that opens it a bundle path; default empty. The kit's validator refuses a member holding `/`, naming the knob, since a prefix is one component.
- `GUARD_KIT_UNTRUSTED_HANDLERS` — a whitespace list of the programs rule `untrusted_bundle_read` lets take a bundle path; default `ls cp mv rm ln mkdir rmdir touch chmod stat du find xargs cd pushd test [ [[ echo printf realpath readlink basename dirname rsync cksum md5sum b2sum sha1sum sha224sum sha256sum sha384sum sha512sum shasum Get-ChildItem gci dir Copy-Item cpi copy Move-Item mi move Remove-Item ri del erase rd Rename-Item rni ren New-Item ni Get-Item gi Get-FileHash Test-Path Resolve-Path Split-Path Join-Path Set-Location sl chdir Push-Location Write-Output Write-Host Set-Content Add-Content Out-File Out-Null Out-String Select-Object Sort-Object Where-Object Measure-Object Format-Table Format-List`. A program is compared by its command word's last path component, and under PowerShell without regard to case and less a trailing `.exe`. One knob serves both shells, since no PowerShell member is a bash program that reads a file's bytes. `find` and `xargs` are handlers too, so what they run over a bundle path is not judged.

**The notice.** `--emit guard-primer` prints, and `--guard-verdict` writes to standard error, one line for each of these the configuration still holds: a removed knob, a removed rule named by `GUARD_KIT_OFF_RULES`, and `GUARD_KIT_UNREAD_POSTURE` at `advise`. Each says what is gone. A removed knob's line is skipped (gate-sdk/SPEC.md §The knob file). A rule name that never existed is still refused.

The friction, wakeup and prior-art logs are per-iteration scratch: a consumer gitignores them even where its workflow dir is otherwise committed.

## Testing

The gate contracts do not fit hooks: a guard speaks exit 2 and hook JSON, not `OK:`/`FAIL:` lines. The kit therefore ships its own decision-table runner, `--run-guard-tests`, beside its `gate-tests/`.

`guard-tests/cases.tsv` is the kit's one decision table for the shell guard. A row is the expected decision, a **state** and the command, tab-separated. The state names a fixture the run builds once and shares:

- `clean`, `dirty`, `untracked`, `staged` and `stashed`, a checkout holding that and nothing else, with links to directories beside the `dirty` one, junctions on Windows;
- `job`, one with a live record;
- `child`, a dispatched child whose declared root is a linked work tree.

`ps` ahead of any of them makes a PowerShell row, and `strict` runs the row under the stricter set. `foreign` makes the session's project the second repository, and `sibling` the linked work tree; it is the checkout otherwise. The decision is `block`, `pass` or, in the grant's section, `allow`. A comment line naming the rule opens its section, and a `block` row owes that rule and no other.

Each rule has a refused row, a passing row over the state that makes the same command harmless, and a passing row that only quotes the act. The grant has the same three. §check-guard-registration holds that shape.

**One directory has more than one spelling.** The table spells each path once, so a crate test asks `delete_root` by two: the resolved path, and a link to it, or on Windows its short name. It asks again with the second in git's registry of linked work trees, and on Windows with the share that host keeps on the drive, `//localhost/<drive>$`. Where that share does not open, the test prints a `SKIP:` line that names it. A failure prints what the rule read on disk. A row holds on every host, so a crate test also asks each spelling of a bare drive, which is the filesystem root on Windows alone, and a share the command spells, which is unread there. The fold's own test takes the host as a parameter and holds which share is the directory's own.

**A row that names an act is read and never run.** The runner feeds the text to the guard, which judges it. The fixtures are throwaway repositories under the run's own scratch.

**The runner's contract** is a four-valued exit: 0 clean, 1 a verdict mismatch, 2 a request it refuses, 3 an input it could not read or a fixture it could not build. It is an arm-table member because it needs where guard-kit is vendored (gate-sdk/SPEC.md §The non-gate arm). A tree with no guard-kit root is a refusal at exit 2, and the help line names the two ways to one: the installer's `init --with-kit guard-kit`, or `GATE_SDK_KIT_DIRS` set to an extracted guard-kit root of the binary's own version. An operand names another table in the kit's grammar.

**The declared roster is `GATE_SDK_KIT_DIRS`, `GATE_SDK_RUN_SCRATCH_DIR`, `GUARD_KIT_CONSUMER_RULES_CMD`, `GUARD_KIT_CONSUMER_CASES`, `GUARD_KIT_TOOL_RULES_CMD` and `GUARD_KIT_TOOL_CASES`.** The arm reads the four consumer knobs itself, since those lanes spawn the consumer's command without the member. The guard's other knobs are not declared, because the spawned member resolves each itself.

**The harness.** Each kit row spawns the running binary as `<binary> --hook shell-guard`, with the payload on its stdin and the fixture as its working directory.

- **The payload** carries `tool_name`, `tool_input.command`, and for a `child` row an `agent_id` and a transcript declaring the root. <!-- harness-binding: the in-crate payload the decision table is fed as -->
- **The environment** drops every variable the caller inherited under a static kit's prefix and the git repository locators, so no consumer stage runs and no locator resolves the fixture's git. A row's knob file is the runner's own: it names a download root and a small read-only roster, so no row rests on a default a later release may change. The friction log is a scratch path.
- **The substitutions** apply to the command cell in a fixed order: `@ROOT@`, the fixture's root; `@NL@`, a newline; then `@CR@`, a carriage return.
- **The grammar** skips a row whose first field is empty or opens `#`, and the last field takes the line's remainder. The table stays on disk rather than in Rust literals, because a reviewer reads it.
- **The classification** is a ladder in exit-code-then-substring order: exit 2 → `block`; any other non-zero → `exit<rc>`; `"updatedInput"` present → `rewrite`; `"additionalContext"` present → `advise`; `"permissionDecision":"allow"` present → `allow`; `"guardKitNote"` present → `note`; empty output → `fallthrough`; else `unknown`. The first match wins, since a rewrite payload may also carry an `additionalContext`. A kit row's `pass` is met by `fallthrough`, and outside the grant's section by `allow` too. <!-- harness-binding: the classification ladder matches the envelopes' own spelling -->

**The consumer lane** runs a consumer's own rows against its own rule command, after the kit's table and only where `GUARD_KIT_CONSUMER_CASES` names a table. Its grammar is `<decision> <TAB> <command>`, the decision a word of the ladder, with no state:

- Each row is fed as a `Bash` payload to the argv `GUARD_KIT_CONSUMER_RULES_CMD` names, spawned directly with no shell, as the member spawns it (§Consumer rules). A case this lane cannot build, a backgrounded call, a PowerShell payload or a child id, is a tool-lane row: the consumer names the same command in `GUARD_KIT_TOOL_RULES_CMD` too and writes the row in `GUARD_KIT_TOOL_CASES`.
- The working directory is the arm's own, the repository root, since a consumer's command is written for its repository. The command's words resolve as the member's do. `@ROOT@` becomes that root.
- The environment is inherited, with `GATE_SDK_NATIVE_BIN` set to the running binary's absolute path.
- A fault is `exit<rc>` or `unknown`, a mismatch whatever the row expected. Any lane's mismatch makes the exit 1.
- A table set with no rule command is exit 2, and so is one naming no regular file. Each exit-2 precondition of this lane and of the tool lane is read before the kit's first row.
- The summary line adds the lane's row count and table, and names none where the knob is empty.

**The tool lane** runs where `GUARD_KIT_TOOL_CASES` names a table, after the consumer lane. Its grammar is `<decision> <TAB> <tool> <TAB> <child id> <TAB> <tool input>`, the last a JSON object taking the line's remainder, `-` an absent child id. Each row is fed to the argv `GUARD_KIT_TOOL_RULES_CMD` names as a before-tool-call payload carrying `tool_name`, `tool_input` and, where given, `agent_id`. The working directory, environment, substitutions in the input cell, classification ladder, mismatch form and exit-2 preconditions are the consumer lane's, read for this lane's two knobs. A row whose input is no JSON object is exit 3. <!-- harness-binding: the payload fields the lane builds -->

**The subject of both lanes is the consumer's command and not the member.** Running the member under the consumer's knob file would make a non-firing row assert the generic ruleset's verdict at a live root, which a row cannot pin. The member's placement of the consumer stage is `consumer-rules.test.sh`'s subject.

**Ask the guard for a verdict with `--guard-verdict` (§guard-verdict), which points `GUARD_KIT_LOG` at scratch itself. Any other ad-hoc invocation of the shell guard must set it to a scratch path.** The logger's default is the *live* friction log, so a probe would file its synthetic commands as real friction and skew the next close's ranking.

**The table fails on a mismatch in either direction**, so a change that narrows refusal is not cleared by inspection. §scan-prompts cannot stand in for it: a block exits before the fall-through line is written, so that report is blind to every block the guard makes.

**The table is not moved into a crate test, and the discriminator is reach.** A crate test needs a Rust toolchain. This table is the oracle for what the shell guard refuses, so it stays runnable by everyone holding the shipped binary (gate-sdk/SPEC.md §Consumer payload).

A second table, `guard-tests/escalation-cases.tsv` (`<decision> <TAB> <to> <TAB> <message>`), holds the escalation advisory: a headerless message to `main` advises, while a fully shaped block and a non-`main` recipient fall through. Its driver is the crate test under the escalation guard's own module.

`smoke/install.sh` installs into the scratch consumer: the config template into the gates dir, hook wiring merged into the settings file at its default path, log paths gitignored. The install then verifies itself:

- It drives one crafted payload through the wired member, a forced push, asserting a block carrying rule `force_push`'s name, since a knob read the binary refuses blocks too.
- It asserts the merged wiring's `Bash|PowerShell|Monitor` matcher group and drives the same act as a `PowerShell` payload through the same member, asserting the same rule's block.
- It resolves the hook registrations' placeholder at the merge by the hook template's rule (§The shell guard) and fails on one that survives.
- It selects that group's shell-guard registration by its `args` and spawns its `command` with them, no shell between, from a subdirectory it creates, the project-directory variable substituted with the consumer root, and asserts the same block. The other assertions drive the member and this one drives the registration.
- From the same subdirectory it spawns the registration against a malformed knob file at the consumer's root and asserts the knob refusal. A member reading its tree from the hook's working directory misses the file there and allows the call, so this is the oracle for the arm's root step (gate-sdk/SPEC.md §The harness-integration arm).
- The merge asserts that every hook event a co-vendored kit wired before it survives.
- It unions `templates/settings-allow.json`'s entries into the same file beside a sentinel entry written first, asserting the sentinel survives. It then feeds each template entry's literal form through the member, `Bash(` and `)` stripped and each `*` replaced by the word `x`, failing on any block, since a rule blocking a form the recommendation grants would contradict it (§The recommended allowlist). <!-- harness-binding: the smoke strips the shipped binding's rule wrapper -->

`smoke/violation.sh` plants one `check-door-binding` violation: a line naming the front end as a command to run, appended to the vendored kit's `README.md`, which assertion A reads under the shipped defaults. Assertions B and C are held by the gate's fixture pair.

**Each `gate-tests/*.test.sh` holds what a decision row cannot vary**: a live process, a knob value, a working directory, a linked worktree, or a report's text (§Layout and configuration's tree names each subject). `compare-settings-allow.test.sh` sets the settings paths, the home, the config home and the agent directory in the environment, so neither the consumer's own probes nor the machine's own user-level file can leak in. A pure predicate's cases are the crate's unit tests beside it.

**Neither these suites nor `--run-guard-tests` carries a `jq` precondition**, which is owed only where the subject spawns the tool. The member and the arms read every JSON file in-crate.

### check-guard-registration

Invariant: §The rule roster, the crate's rules and the decision table agree. It holds three equalities, each finding at exit 1:

- **The roster and the crate.** The names of §The rule roster's items, in order, equal the crate's rules in the order it asks them. A finding prints the diff (`<` roster, `>` crate).
- **The crate and the decision table.** Every rule, and the grant, has a section in `guard-tests/cases.tsv` holding a deciding row, a passing row that quotes the act, and a second passing row. The quoting row is told by its quote mark.
- **The primer and the crate.** Each primer row names a rule the crate holds. A unit test holds this one (§guard-primer), since both sides are compiled.

An item opens `` - **`<name>`** `` at the start of a line, and the section ends at the next heading of any level. A fenced block is skipped. The crate's rules are read in process, from the binary running the gate, which is the one built from this tree (gate-sdk/SPEC.md §check-gate-binary-fresh).

It fails closed at exit 3 on a SPEC, table or rules file it cannot read, on an absent §The rule roster, and on one with no item. The clean line is `GUARD-REGISTRATION: clean (<n> rule(s): the roster, the crate and the decision table agree)`.

The gate takes no knob of its own. It finds guard-kit as `--run-guard-tests` does, as the kit root named `guard-kit` among the derived kit roots. The positional form `check-guard-registration [spec-file [cases-file [rules-file]]]` points it at a synthetic set, the rules file naming one rule per line.

It is registered from this repo's gates dir rather than shipped in a kit `checks/`, because its subject exists only where guard-kit is authored. A consumer's rules are its own command (§Consumer rules). The exit-3 cases a one-pair harness cannot hold are the sibling `check-guard-registration.test.sh`.

**Its limit:** a citation of a rule in prose is not read, so a renamed rule can leave one stale.

## Out of scope

Every toolchain- and product-coupled guard rule is consumer rule content: build-cache hygiene, container-build concurrency and restart discipline, test-suite serialization rosters and proactive disk reclaim. So are allowlist contents beyond the read-only core, and a memory-policy write guard. The guard steers no spelling and prefers no tool: which form of a harmless command an agent types is the consumer's to teach or to rule. The split is framework and generic rules here, a consumer's rules in its own command.
