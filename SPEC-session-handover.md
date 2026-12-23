# SPEC amendment: a session knows whether it can be cleared, and the next one starts from live state

Amends **context-kit/SPEC.md** §The session-context hook, §The agent brief, §The load report, §The load limits, §Layout and configuration and §Testing, **gate-sdk/SPEC.md** §The hook contract and §The non-gate arm, **evidence-kit/SPEC.md** §The producer-liveness lock, **drift-kit/SPEC.md** §The failure census, and **lifecycle-kit/templates/lead.md** §Economics with its spec section, for queue entries `compaction-handoff-decision` and `agent-brief-type-key`.

Clearing a main session drops its context. Compacting it keeps a summary that nothing checks. Neither choice has a tool behind it today: no command says whether a clear would lose something, and the session after a clear starts with no reading of what is running.

**Stage decisions:**

- **One arm answers, and its output is a contract.** `--clear-verdict` prints what it read, one fact per line, then the answer. A consumer's own command prints the same lines.
- **The state format is settled.** An adopter read the draft against its own command, and delta 1 holds the result (lead ruling, 2026-12-23).
- **Only what this session would lose, or cannot tell, answers no.** Another session's producer, another worktree's changes, an expected monitor and an untracked file are facts. A tree with over a hundred worktrees would otherwise never read clear.
- **The verdict reads other worktrees and the brief does not.** `git status` over 120 worktrees of about 3,900 files each, files cached, took 14 to 28 seconds one at a time and 2 to 4 seconds eight at a time. `git worktree list` took 0.03 seconds, so the brief prints the count alone.
- **An expected monitor is matched by its whole command, exactly.** A prefix or a pattern can match an unrelated monitor; an equal command cannot be one.
- **A liveness record can name its session** (delta 11). The grammar names none today, so no record could be read as another session's.
- **It fails closed.** A source that cannot be read, or cannot tell, is a line that answers no. What git and the harness's record cannot show is a question, and an unanswered question answers no.
- **Nothing here clears a session or starts one.** The user types the clear.
- **Rules are printed by their own tool.** The brief keeps running `--emit guard-primer`, and the notes take no rule. A compaction summary that listed guard spellings did not hold them in an adopter's session.
- **No lifecycle arm is added.** The brief already prints the stage's queue and the captured directions, and the lead journal already holds a lead's working state.
- **No size limit ships.** No measurement here says at which context size a clear pays. The verdict prints the size, and a consumer that sets a limit writes it in its own text, marked unmeasured.
- **It does not discharge** the iceboxed signal for a session under context pressure. The answer is asked for at a task boundary and warns nobody mid-task.

**Always-loaded cost:** none in the project file. Under a posture other than `off` the session brief gains one heading line and the state lines, about 100 bytes each and at most 4,000 bytes with the notes. Under `clear` it gains one more line. This repository's brief is 4,451 bytes of its 9,000 today. The lead skill gains about 300 code points.

## What changes

### (1) The state format {design-bearing} {user-facing: lead direction, 2026-12-23, that the format is a contract an adopter reads before it settles, and lead ruling, 2026-12-23, on that reading}

context-kit/SPEC.md gains a section **The session state format** before §The carried rules (**Not yet applied**):

> ## The session state format
>
> Session state is lines of UTF-8 text, one fact per line. A line is five fields separated by one tab:
>
> `<kind>	<subject>	<value>	<source>	<time>`
>
> - **Fields.** No field is empty: one with nothing to say is `-`. `<source>` names what was read, a command, a file or a person. `<time>` is when it was read, in UTC to the second, `2026-01-31T14:05:09Z`. A `note` carries the time it was recorded.
> - **Escapes.** Inside a field a backslash is `\\`, a tab `\t`, a newline `\n`, a carriage return `\r`, and any other control character or byte that is not UTF-8 is `\x` and two hexadecimal digits. Any other backslash pair is malformed.
> - **Line ends.** A line ends in a newline. A reader drops one carriage return before it and one byte-order mark at the start, so a command that writes either still parses.
>
> **The kind says what the line does to the answer:**
>
> | kind | holds | answer |
> | --- | --- | --- |
> | `agent` | a running or just-launched agent | no |
> | `job` | a background command, monitor or recorded producer of this session, still running | no |
> | `work` | uncommitted changes to tracked files, or a git operation left half done | no |
> | `duty` | something owed that no store holds yet, a note left by an earlier session included | no |
> | `unsure` | a source that could not be read, or cannot tell | no |
> | `ask` | a question that this session, and only this session, can answer now | no, until answered |
> | `note` | something said in this session that no other store holds | none |
> | `fact` | state that a clear does not lose, or that is not this session's; untracked files alone | none |
> | `state` | `state	none	-	<source>	<time>`: the source was read and holds nothing | none |
>
> **Waiting on the user is not an `ask`.** A question already put to the user and recorded in a file or a tracker is a `fact`: a clear loses nothing of it, and this session cannot answer it. One recorded nowhere is a `duty`, until it is written down.
>
> **An unknown kind answers no**, so a reader older than its writer fails closed.
>
> **Output that must be shortened loses facts first.** This holds for every producer. It drops `fact` lines from the end and prints one, `fact	cut	<n> fact lines cut	<source>	<time>`, in their place. If the other lines still do not fit, one `unsure` line that names the producer and counts them takes the place of those that do not. No other kind is dropped silently.
>
> **The last line is the answer:** `clear	yes|no	<reason>	<source>	<time>`. A `no` carries the first blocking line's kind, subject and value as its reason, with `, and <n> more` where others block, and that line's source. Blocking lines print first, in the table's order.

Two examples, in the same section, with `→` standing for a tab:

> ```
> agent→a1b2c3d4→audit-sweep, launched 14:01, no completion yet→session transcript→2026-01-31T14:05:09Z
> work→.→3 tracked files changed: src/a.rs, src/b.rs, docs/a.md→git status→2026-01-31T14:05:09Z
> ask→chat→Is a direction, agreement, refusal or reason held only in this chat? File it, or record a note.→session→2026-01-31T14:05:09Z
> ask→outside→Is work of this session running that its harness did not launch: a detached process, a remote run, a timer?→session→2026-01-31T14:05:09Z
> note→warning#2→the staging key rotates on Friday→the user→2026-01-31T13:40:00Z
> fact→worktrees→112 others: 2 hold uncommitted paths (.worktrees/agent-a1b2c3d4 of this session, ../fix-login), 0 half done, 0 not read→git status→2026-01-31T14:05:09Z
> fact→repo→branch main, 2 commits not pushed, 0 stashes→git→2026-01-31T14:05:09Z
> fact→record nightly-build→a live producer of session 5e6f7a8b→.tmp/nightly-build.run→2026-01-31T14:05:09Z
> clear→no→agent a1b2c3d4: audit-sweep, launched 14:01, no completion yet, and 3 more→session transcript→2026-01-31T14:05:09Z
> ```
>
> ```
> ask→chat→Is a direction, agreement, refusal or reason held only in this chat? File it, or record a note.→session→2026-01-31T15:10:44Z
> ask→outside→Is work of this session running that its harness did not launch: a detached process, a remote run, a timer?→session→2026-01-31T15:10:44Z
> fact→untracked→2 untracked paths: notes.txt, out/→git status→2026-01-31T15:10:44Z
> fact→session→context 91204 tokens→session transcript→2026-01-31T15:10:44Z
> fact→repo→branch main, 0 commits not pushed, 0 stashes→git→2026-01-31T15:10:44Z
> fact→monitor b7c8d9e0→expected: tools/watch-ci --all→session transcript→2026-01-31T15:10:44Z
> fact→waiting#41→a question to the user, recorded in the tracker→tools/open-questions→2026-01-31T15:10:12Z
> clear→yes→nothing open; answered: chat, outside→session→2026-01-31T15:10:44Z
> ```

### (2) `--clear-verdict` reads the sources and answers {design-bearing} {user-facing: operator direction, 2026-12-22, that the clear signal be built, and lead direction, 2026-12-23, that it fails closed}

A new arm of context-kit's, an `Arm::Run`, since its 1 is a verdict: `--clear-verdict [--answered <subject>[,<subject>…]]`.

§The session-context hook's sibling section **The clear verdict** lands after the format's (**Not yet applied**):

> ## The clear verdict
>
> `--clear-verdict` prints this session's state in the format above and answers whether clearing it is safe. It writes nothing and changes nothing. Clearing is the user's act.
>
> **What it reads:**
>
> - **The session's own transcript** (gate-sdk/SPEC.md §The hook contract, the transcript row), for every launch the harness recorded: an agent, a resumed agent, a background command, a monitor. A launch is live until a completion notification or a stop names it. A launch call with no result yet is live. An agent whose transcript was written after its last notification is live.
> - **An expected monitor is a `fact`.** `CONTEXT_KIT_HANDOVER_MONITORS` lists the commands of monitors a consumer keeps running across a clear. An element matches a monitor whose whole command equals it, byte for byte, blanks at either end aside. No element is a prefix or a pattern, and none matches a background command.
> - **The liveness records** (evidence-kit/SPEC.md §The producer-liveness lock), for each live producer. One that names this session is a `job`, and so is one whose `run=<key>` a live launch in the transcript wrote, printed with that launch as one line. One that names another session is a `fact`. One that names none is `unsure`, since the arm cannot tell whose it is.
> - **Git, in the worktree the session works in.** Changes to tracked files, and a merge, rebase, cherry-pick or bisect left open, are `work`, whoever made them. Untracked paths are a `fact`, `untracked`. Each line names the count and the first three. The branch, the commits not pushed and the stashes are one `fact`, `repo`.
> - **The context size** (delegation-kit/SPEC.md §The context-size check) is a `fact`, `session`.
> - **Git, in every other worktree**, in one `fact` line, `worktrees`: how many there are, how many hold uncommitted paths with the first three named, how many hold a git operation half done, and how many were not read. The worktrees that agents of this session left, by the `worktreePath` of their records, are read and named first. Eight are read at a time, taking no index lock, for at most ten seconds. The line never blocks: a consumer whose rules make another worktree this session's business prints `work` or `duty` for it from its own command.
> - **The notes** (§The handover notes).
> - **Each `CONTEXT_KIT_HANDOVER_COMMANDS` element**, run on the configured-command rule (§The session-context hook). It prints lines of the format, or the one `state` line, and never a `clear` line. It cuts its own output by the format's rule to stay within its limit.
>
> The arm holds its own output to 8,000 bytes by the same rule. `worktrees` and `untracked` are the first facts it prints, so the last it cuts.
>
> **What it cannot see it asks.** Two questions always print: `chat`, for what was said and written nowhere, and `outside`, for work the harness did not launch. The session settles each, then runs the arm again with `--answered chat,outside`. Every source is read again, and each question still prints. A subject that no `ask` line carries is refused.
>
> **A source that fails is an `unsure` line.** So are a transcript that is missing, or holds a line that does not parse, a last one still being written excepted; a record that names no process; a git call in the session's own worktree, or the listing of the others, that fails; and a command that cannot start, exits non-zero, runs past 30 seconds, prints nothing, or prints more than 4,000 bytes, a malformed line or a `clear` line. The `unsure` line names the source and the cause. The command's well-formed lines print beside it.
>
> **Inside a dispatched agent** the answer is one `unsure` line and `clear no`, since a user clears a main session.
>
> **Exit.** 0 for `clear yes`. 1 for `clear no`, an unreadable source included. 2 for a refused argument or a malformed knob, and 3 where no answer could be formed, both with nothing on stdout. A caller reads anything but 0 as no.
>
> **Honest limits.** The arm believes `--answered`. A process started detached with no liveness record, or on another machine, is seen by the question alone. What an agent launched is on that agent's transcript, not the session's, so what it left running after it ended is seen only by a liveness record or the session's own knowledge of it. A transcript is written by the harness, so one it writes late reads as it stood. **`clear yes` can stand beside uncommitted work in another worktree**, one that an agent of this session left included, and beside worktrees it had no time to read. The `worktrees` line shows both, so read it before you suggest the clear. An untracked file can be the session's own new work, and the `untracked` line is where it shows. An expected monitor is one the consumer named: the arm does not know whether its notices reach anyone after the clear.

`native/src/hook/handback.rs`'s launch reader moves to a shared module and gains the other launch forms, each handed back with its kind. The handback guard keeps calling it for background commands alone, so its verdicts do not move. The context size is delegation-kit's one reading function (delegation-kit/SPEC.md §The context-size check).

The kit's table validator refuses at exit 2 a `CONTEXT_KIT_HANDOVER_MONITORS` element that is empty, holds a control character, or repeats another. A monitor whose command spans lines, or changes from run to run, cannot be listed and stays a `job`.

An agent's worktree is read off the record beside its transcript, where the harness keeps `worktreePath` for a worktree it did not remove. All 19 such records on this machine name one. The constant joins `native/src/hook/binding.rs`.

gate-sdk/SPEC.md §The non-gate arm, the forced-out members, gains (**Not yet applied**): "`--clear-verdict` (context-kit/SPEC.md §The clear verdict) returns 0 clear, 1 not clear, 2 a refused call and 3 no answer formed. The 1 is the answer a caller acts on, and the collapse would report a busy session as an error."

### (3) The harness spellings the launch reader needs {mechanical}

gate-sdk/SPEC.md §The hook contract, the transcript row, after "carries `toolUseResult` with `backgroundTaskId`" (**Not yet applied**): "An agent launch's carries `status` `async_launched` and `agentId`, a message that revives a finished agent `resumedAgentId`, and a monitor's `taskId`. A stop call names its task in `task_id`. In a main session's transcript a call's own line is written before the call runs, so a launch is on record before its result is. The meta record of a child whose worktree the harness did not remove carries `worktreePath`. A hook that served a session start leaves an `attachment` of `type` `hook_success` whose `hookName` is `SessionStart:<source>`, carrying `command`, `content` and `stdout`." The constants join `native/src/hook/binding.rs` beside `LAUNCH_TASK_ID`, each spelled in the table, which the module's table test holds in lockstep.

The premise is read off this machine's seven top-level transcripts: 685 agent launches carry the form, 131 revivals and 11 monitors, and a call's line was found by a sibling call of the same message while both ran.

### (4) The handover notes {design-bearing} {user-facing: the queue entry's notes part, lead direction, 2026-12-23}

A new arm of context-kit's, `--emit handover-note`. A section **The handover notes** follows the verdict's (**Not yet applied**):

> ## The handover notes
>
> A note holds what no other store does, until its next reader moves it to one. `CONTEXT_KIT_HANDOVER_NOTES` names the file, one `note` line of the state format each.
>
> - `--emit handover-note <type> --by "<who>" "<text>"` adds one. `<type>` is `agreement`, `refusal`, `reason` or `warning`. The subject is the type and a number no earlier line of the file used, `warning#2`.
> - `--emit handover-note --drop <n>` removes one, once its content has a home or no use.
>
> **A note is a record, never a permission.** A session that reads "the user agreed" confirms it with the user before it acts on it. A rule is not a note: it is printed by the tool that owns it.
>
> **A note outlives one clear only.** One recorded before the reading session's transcript began prints as `duty` and answers no until it is dropped.
>
> The arm refuses at exit 2, writing nothing: a type outside the four, a missing `--by`, an empty text, a number no line carries, a linked worktree, a file git does not ignore, since a note can quote a private conversation, and an addition that takes the file past 2,000 bytes, which the refusal answers with the lines that could be dropped. A file it cannot read or write is exit 3.

The knob's default is `${GATE_SDK_WORKFLOW_DIR:-.workflow}/handover-notes.log`, outside the scratch directory that a sweep and a stage boundary empty. This repository's `.gitignore` gains the path.

### (5) The posture, and what the brief prints under it {design-bearing} {user-facing: the queue entry's posture item, a selectable set with `off` among its values, lead direction, 2026-12-23}

`CONTEXT_KIT_HANDOVER` is `off`, `compact` or `clear`, default `off`. The kit's table validator refuses any other value.

§The session-context hook, step 3, gains a sub-bullet after the brief commands (**Not yet applied**):

> - **The session state** follows them where `CONTEXT_KIT_HANDOVER` is not `off`: the line `Session state (a note is a record, not a permission):`, then the lines of §The clear verdict's reading in the state format, without the `ask` and `clear` lines, held to 4,000 bytes by the format's cut rule. It does not read the other worktrees: its `worktrees` line gives their count and `not read here`. It is read in process at every session start, a compaction's and a clear's included, against the payload's transcript. A session whose transcript does not exist yet has launched nothing. Under `clear` one line follows: `At a task boundary run <door> --clear-verdict, and on "clear yes" suggest that the user clear the session. Mid-task, compact.` The lines never fold.

`compact` is the live state alone, for a consumer that compacts and wants the summary's stale half replaced. `clear` adds the suggestion. The two print the same state, so a trial can compare them.

§The load limits: "while both `CONTEXT_KIT_LOAD_LIMITS` and `CONTEXT_KIT_CARRY_FILE` are empty the gate measures nothing and is not applicable" reads (**Not yet applied**) "while both are empty and `CONTEXT_KIT_HANDOVER` is `off`, the gate measures nothing and is not applicable". **Red** gains: "under a posture other than `off`, a settings file that registers `--hook shell-guard` where no `CONTEXT_KIT_BRIEF_COMMANDS` element runs `--emit guard-primer`: a cleared or compacted session then holds no guard spelling but the ones its summary guessed."

`SPEC-context-load-residue.md` delta 2 edits the same sentence and the same **Red** list. Whichever merges second keeps both, as that delta states.

§Layout and configuration gains the rows `CONTEXT_KIT_HANDOVER`, `CONTEXT_KIT_HANDOVER_COMMANDS` (indexed, default empty), `CONTEXT_KIT_HANDOVER_MONITORS` (indexed, default empty: every running monitor answers no) and `CONTEXT_KIT_HANDOVER_NOTES`.

### (6) An agent command can name its types {design-bearing} {user-facing: the queue entry `agent-brief-type-key`, taken with this unit, lead decision, 2026-12-23}

§The agent brief, item 2 reads (**Not yet applied**):

> 2. each `CONTEXT_KIT_AGENT_COMMANDS` element that serves this child's type, run on the configured-command rule (§The session-context hook), its stdout printed with a blank line after it. An element that opens with `@<type>[,<type>…]` and a blank serves those types alone, and the rest of it is the command. Any other element serves every type. `--emit guard-primer` is one value it takes, so the guard digest reaches an agent type (guard-kit/SPEC.md §guard-primer).

A type's letters are the matcher's: letters, digits, `_`, `-` and `:`. The table validator refuses at exit 2 a selector that names no type, holds another character, or has no command after it. The same reading serves the compacted agent's brief. §The load report's `no-definition` sentence adds a selector to the two things that can name an undefined type, so a misspelled one shows.

A selector was taken over handing the type to the command, because an arm of this binary then serves one type with no script. A keyed knob holds one value for a key, so it could not give a type two commands.

### (7) The failure census reads the calls after a boundary {design-bearing} {user-facing: the queue entry's trial, whose measure is named first, lead direction, 2026-12-23}

drift-kit/SPEC.md §The failure census gains (**Not yet applied**):

> **`--boundary [--since <date>]`** prints one line per kind of context boundary in place of the buckets: `boundary=<compact|clear> windows=<n> context=<c> before-work=<b> no-work=<k> refusal=<r> error=<e> correction=<x>`. A window is the first `DRIFT_KIT_BOUNDARY_WINDOW` calls after a boundary, default 50, cut at the next boundary. `context` is the median first reading in it, `before-work` the median count of calls before the first write, edit or dispatch, and `no-work` the windows holding none. A window with no call is not counted. `--since` keeps the boundaries on or after a UTC date. A clear is read off the session-start record a hook leaves, so a tree that registers no session-start hook shows none.

### (8) The lead suggests a clear at an iteration's close {design-bearing} {user-facing: the lead's leaning on the queue entry, 2026-12-23, a clean handover at a task boundary and compaction mid-task}

lifecycle-kit/templates/lead.md §Economics, the bullet **Then, optionally, suggest a compact at the paying acceptance boundaries**, ends "The keep-instruction is the handoff bullet's, unchanged." It gains (**Not yet applied**): "At the iteration's close no stage session is left to resume, so there run `--clear-verdict` where the consumer binds a clear posture (context-kit/SPEC.md §The clear verdict), settle its questions, read its `worktrees` and `untracked` lines, and on `clear yes` suggest the clear instead."

lifecycle-kit/SPEC.md §templates/lead.md, the sentence rostering the economics, reads "the economics of batching, tiering, compaction and the clear at close" (**Not yet applied**), with the ground beside it: a cleared lead cannot resume the agents of the session it left, so mid-iteration a clear costs every resumable stage session.

### (9) This repository binds the posture as a trial {design-bearing} {user-facing: lead direction, 2026-12-23, that the measure, baseline, review count and revert signal are named before the posture ships}

`scripts/context-config.knobs` sets `CONTEXT_KIT_HANDOVER = clear`. `.claude/commands/lead.md`'s ruling-config gains one term beside the gate-batch tally (**Not yet applied**):

> - **Clear trial.** Read `--emit failure-census --all --boundary` at every tenth clear. Baseline: after a compaction, 4 calls before the first work over 84 windows, a first context of 60,278 tokens, and 105 refusals and 36 errors in 82 windows. Review at 20 clears against the compactions since live state printed. A duty found lost is tallied here the day it is found. Set the posture to `compact` at two lost duties traced to a clear, or when a clear's `before-work` is more than double a compaction's at review. Tally: 0 clears, 0 lost duties.

Two clears are on record with a median of 7 calls before work and a first context of 33,490 tokens, too few to read.

### (10) Cases, rosters and the declaration {mechanical}

- Unit cases for the format: each escape, an empty field, a carriage return and a byte-order mark, an unknown kind; and the cut rule, over facts alone, over facts and blocking lines that then fit, and over blocking lines that do not.
- A hermetic test for the verdict, `gate-tests/clear-verdict.test.sh`: every kind of launch live and ended, a launch with no result, an agent written after its notification, a malformed transcript line, a changed tracked file, an untracked file alone, an open rebase, other worktrees clean, changed, half done and left by this session's agent, each beside `clear yes`; a record naming this session, another, none, and a key its own launch wrote; an expected monitor, one that differs by a trailing argument, and each refused element; an inherited note, a command failing in each way delta 2 lists, `--answered` complete, partial and naming no question, a dispatched caller, and one clean `clear yes`.
- Cases for the note arm's refusals, the brief under each posture and each start source, the selector, and the census's boundary lines.
- `gate-tests/check-context-load/` gains the primer finding in `bad/` and its satisfied form in `good/`.
- `context-kit/README.md` names both arms, and `drift-kit/README.md` the census flag.
- `.workflow/release-declarations.md` declares the arms, the knobs, the selector and the flag, none of which moves an adopter's output at the defaults, and the record line of delta 11.

### (11) A liveness record can name its session {design-bearing} {user-facing: lead ruling, 2026-12-23, that a record naming another session is a fact}

evidence-kit/SPEC.md §The producer-liveness lock gains after the `tree=` paragraphs (**Not yet applied**):

> **A later line, `session=<id>`, may name the session that launched the run**: the harness's session id, which it exports to every shell it starts (gate-sdk/SPEC.md §The hook contract). `<id>` is non-empty and holds no blank, and the line ends in a newline, one carriage return before it dropped. It may stand second or third. Like the `tree=` line it never makes a record malformed: an absent, malformed or repeated line names no session. Its one reader is context-kit's clear verdict (context-kit/SPEC.md §The clear verdict), and no kit writer writes it: its producer is whoever launches the run. An agent's shells carry its main session's id, so its records name that session.

The sentence "Every other reader takes the first line alone", under the same section's note that the `tree=` line has one reader, reads (**Not yet applied**) "Every other reader judges liveness on the first line alone".

§check-producer-liveness's sentence "A record's `tree=` line moves no verdict here" reads "Neither its `tree=` nor its `session=` line moves a verdict here" (**Not yet applied**). A record whose second line is `session=` still holds the whole clone for guard-kit, as any second line that is not a `tree=` line does now.

delegation-kit/SPEC.md, the paragraph that opens "The payload's session id is shared by a dispatched agent and its dispatcher", reads in its place of "the record grammar carries no writer identity" (**Not yet applied**): "a record names its writer's session only where the launcher chose to, by the `session=` line, and never which agent of that session wrote it". Its turn-end hook still reads the whole set, for the reason the paragraph gives.

`native/src/evidence.rs` parses the line beside the tree line, with cases for each shape above.

## Producers and consumers

- **The state lines.** Producer: `--clear-verdict`'s reading, plus each command `CONTEXT_KIT_HANDOVER_COMMANDS` names. The core half needs no knob. Consumers: the session that ran the arm; the session brief under a posture other than `off`, which this repository sets (delta 9). `kind` is read by the answer, `subject` by `--answered` and `--drop`, `value` and `source` by the `clear` line's reason, `time` by the inherited-note test. Every producer shortens by the one cut rule: the arm, the brief and a consumer's command.
- **The `worktrees` line.** Producer: git, and the `worktreePath` the harness leaves for an agent's worktree. Consumer: the session, before it suggests the clear. In the brief it is a count alone.
- **`CONTEXT_KIT_HANDOVER_MONITORS`.** Producer: a consumer's knob line. Consumers: the verdict and the brief. This repository lists none.
- **The `session=` line.** Producer: a consumer's own launcher, which has the id in its environment; no kit writer or clause writes it. Consumer: the verdict and the brief. A tree where nothing writes it reads a live record of another session as `unsure`, and so not clear.
- **The answer.** Producer: the arm. Consumers: the lead template's close bullet (delta 8) and the brief's line under `clear` (delta 5).
- **The notes file.** Producer: the note arm, run by the session that was told something. Consumers: the verdict and the brief. It leaves by `--drop`, which the `duty` line forces before the next yes.
- **`CONTEXT_KIT_HANDOVER`.** Readers: the brief, `check-context-load` and the lead binding. Under `off`, the default, every reader answers as it does now.
- **The type selector.** Producer: a consumer's knob line. Consumers: the agent brief, the compacted agent's brief and the load report, which runs the live member per type. A line that opens `@` was started as a program before, and none in this tree does (`git grep -n 'AGENT_COMMANDS'` over the knob files).
- **The corpus `check-context-load` reads** widens, never narrows. The satisfying value of the new obligation is one `CONTEXT_KIT_BRIEF_COMMANDS` line, which this repository has.
- **The census line.** Producer: the flag. Consumer: the lead's trial term (delta 9).

## Existing sections updated

- `context-kit/SPEC.md` §The session-context hook, its step 3 and §The agent brief (deltas 5, 6); new sections §The session state format, §The clear verdict and §The handover notes (deltas 1, 2, 4); §The load report and §The load limits (deltas 5, 6); §Layout and configuration's tree, validator list and knob rows (deltas 2, 4, 5, 6, 10); §Testing (delta 10).
- `evidence-kit/SPEC.md` §The producer-liveness lock, §check-producer-liveness and §Producers and consumers, whose field list gains the line (delta 11).
- `gate-sdk/SPEC.md` §The hook contract's transcript row (delta 3) and §The non-gate arm's forced-out members (delta 2).
- `delegation-kit/SPEC.md` §The handback guard, where it names the reader the shared module now holds (delta 2), and the paragraph on writer identity (delta 11).
- `drift-kit/SPEC.md` §The failure census and §Layout and configuration (delta 7).
- `lifecycle-kit/templates/lead.md` §Economics, and `lifecycle-kit/SPEC.md` §templates/lead.md (delta 8).
- `scripts/context-config.knobs`, `.claude/commands/lead.md` and `.gitignore` (deltas 4, 9).
- `context-kit/README.md`, `drift-kit/README.md` and `.workflow/release-declarations.md` (delta 10).
- `docs/context-kit/SPEC.md` and the other generated mirrors, rosters and catalogs that `docs/generated-projections.md` lists (all deltas).

## Retired spellings

- None — the arms, knobs, selector and flag are additions, and the lead template keeps its bullet's name.

## Definition of Done

- [ ] The arm, the brief and a consumer's command each print facts last and cut them first, and no blocking line is cut without an `unsure` in its place.
- [ ] `--clear-verdict` answers `yes` once and `no` once in this repository's own main session, and both outputs parse under the format's reader.
- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the lead template and binding carry no grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the text it refines, and the merged specs read as one document each.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — cross-component gaps found during the work are filed.
- [ ] Both queue entries moved to Done in a stage before the drain stage.
