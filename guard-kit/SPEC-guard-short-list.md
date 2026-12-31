# SPEC amendment: the shell guard as a short list

Amends **guard-kit/SPEC.md**, **gate-sdk/SPEC.md** §The knob file and **doctrine-kit/DOCTRINE.md**, for queue entry `guard-simplification`, so that the shell guard refuses a short list of acts whose loss cannot be recovered or falls on another session's work, passes every other call to the harness's own decision, and loses the readers, rules, knobs and tests that served anything else.

**Stage decisions:**

- **One principle picks the list.** An act is on it when it destroys something git or the session cannot bring back, when it takes effect on work the command does not name, or when the lead ruled it stays. Each test reads real state where state decides. Everything else passes.
- **A named victim passes, a swept one is asked about.** `rm notes.txt` and `git checkout -- a.rs` name what they destroy. `git checkout -- .` and `git clean -fd` do not, and those are what loses another session's edits.
- **Every refusal has an exit that is always open.** For uncommitted work it is a commit or `git stash push -u`, both recoverable. So `git stash` leaves the list: a stash moves work and does not lose it, and refusing it would take the exit away. A consumer whose sessions share a checkout and want it refused writes that in its own rules.
- **The stricter set reuses `GUARD_KIT_UNREAD_POSTURE`.** A consumer on `refuse` keeps a refusal under a smaller meaning, and no knob is minted.
- **Built and deleted in one batch, as two commits.** Keeping the old guard compiling beside the new one would need an allowance for dead code and two table formats. The first commit switches the hook, the second deletes, and the replay runs after each. The Rust files the switch leaves uncompiled, and the gate tests that assert the old rules, go in the first: `check-rust-orphan-module` and the kit's suite would refuse a tree that kept them. No crate source moves in the second, so one binary answers both replays (build decision, 2026-12-30).
- **Size bound.** `native/src/guard/` ends at 4,500 lines or fewer, its tests included, from about 21,800. A build that cannot meet it brings the excess to the lead, by what it serves.

## What changes

### (1) The contract and the plain read {design-bearing} {user-facing: operator direction, 2026-12-30}

guard-kit/SPEC.md §The shell guard keeps its payload, envelope, consumer-stage and logging contract. Its opening, §What the steering is buying and §The fail-open postures give way to (**Not yet applied**):

> **The shell guard refuses a short list of acts** (§The generic ruleset), each because its loss cannot be recovered or falls on work the command does not name. It steers no spelling. Every other call passes to the decision the harness makes for any call. A project's own rules run first (§Consumer rules).
>
> **What it does not cover, stated so nobody relies on it:**
>
> - A listed act in a form the guard does not read (§The plain read) passes to the harness's decision. Where a model makes that decision, it reads the whole call.
> - An allow entry, the consumer's or the kit's, runs a matching call with no model reading it. The list is read before any allow entry and refuses whether or not one matches. A listed act in an unread form under a broad entry meets nothing. What covers that is the entry: `--emit compare-settings-allow` reports an entry that grants a program able to write or execute, and §The unread posture's stricter set refuses the unread form.
> - A script file, an alias, a function and a program that runs another are never opened.
>
> A payload that does not parse, or a tool the guard has no reader for, passes with an advise naming what was not enforced. A refused knob read blocks every call and names the file.

§The reader and its views is replaced whole by (**Not yet applied**):

> ### The plain read
>
> One reader serves both shells, with the dialect as a parameter. It reads a command into segments and answers for each one its words, its redirects and its working directory. It never runs or expands anything.
>
> - **Segments** split at an unquoted newline, `;`, `&&`, `||`, `|`, `|&` and `&`. A comment is dropped. A heredoc's body and a here-string are data and hold no segment. A leading group mark or keyword (`(`, `{`, `!`, `if`, `then`, `else`, `do`, `while`, `until`, `time`) is stepped over.
> - **A word** has a value where it is bare, quoted, escaped or a join of those. A word holding an expansion, a substitution or a brace list is **open**, and so is one holding a bare glob, whose pattern is kept. An open word keeps its **lead**, the literal directory ahead of its first open character. `~`, `$HOME` and `${HOME}` at a word's head are read as the home directory.
> - **The program** is the first word after assignments and the wrappers `command`, `nohup`, `env`, `sudo`, `time` and `timeout <n>`, compared by its last path component. `bash -c`, `sh -c` and `zsh -c` with a literal text are read one level down.
> - **git** is read past `-C`, `-c`, `--git-dir`, `--work-tree` and the options that take no value. `-C` moves the directory. An option the read does not know, and a repository named by an option or by an environment variable of the call, leave the target unread.
> - **The directory** is the payload's, moved by a literal `cd` for the segments after it. A `cd` to an open word leaves relative words unread from there on.
> - **PowerShell** differs in its escape, its quoting and its names: `Remove-Item` and its aliases are `rm`, compared without regard to case.
>
> A construct outside this list makes its segment unread, and an unread segment answers nothing. **The reader is not extended to win a spelling back.** A form is added only for a listed act that a recorded call reached in that form.

- **Why one reader:** each reader kept is one more reading of the same text to hold in step. The harness-view model, the skeleton and its placeholder views, the call split and the variant forms go with the rules that needed them.
- **What each kept piece prevents:** segments, a listed act behind `cd x &&`; quoting, a commit message naming `rm` read as one; open words with a lead, `rm -rf ~/*` and `rm -r src/*`; wrappers and one level of `-c`, the plain habit forms `timeout 60 git …` and `bash -c 'rm …'`; the directory, a state check asked of the wrong tree.

### (2) The list {design-bearing} {user-facing: operator direction, 2026-12-30}

guard-kit/SPEC.md §The generic ruleset and §The rule roster are replaced by this text, the headings kept (**Not yet applied**):

> Nine rules, in this order. Each is read in both shells and in a Monitor call's command, blocks at exit 2, names what would be lost, and prints the form that keeps it. `GUARD_KIT_OFF_RULES` turns any of them off. Git is asked only once a rule's act has been read, so an ordinary call costs no spawn. Where git gives no answer, the target counts as unread.
>
> - **`git_mutation_under_producer`** — a `git` call of `add`, `commit`, `rm`, `mv`, `restore`, `checkout`, `switch`, `reset`, `stash`, `merge`, `rebase`, `cherry-pick`, `revert`, `apply`, `am` or `clean`, while a `*.run` record under a `GUARD_KIT_SCRATCH_DIRS` member names a live process. `stash list` and `stash show` are none. *It prevents a build or a test run reading a tree that changes under it.*
>   - A record saying `tree=none` holds nothing. One naming a tree holds that work tree, compared by toplevel, and every other passes. One naming no tree holds the whole clone.
>   - Where the act is read and its directory is not, the call is refused: the act is known, and only the way out of the hold is not.
>   - The exits: wait for the process on its own artifact, delete the record once it has ended, or have its writer state its tree.
>   - *Limits:* a run that walks into a work tree nested in its own is not protected from changes there.
> - **`discard_uncommitted`** — a call that would destroy uncommitted work it does not name, where git says there is some. *It prevents the loss of edits no commit, index or reflog holds, another session's among them.*
>
>   | the act | refused where |
>   |---|---|
>   | `git reset --hard` | a tracked file differs from `HEAD` |
>   | `git checkout` or `git restore` over a directory, a glob, `.` or `:/` | a tracked file under it differs from what the call restores from |
>   | `git checkout -f`, `git switch -f` or `--discard-changes` | a tracked file differs from `HEAD` |
>   | `git clean -f` with no path, or over the whole tree | its dry run, with the same options, lists a path |
>   | `git rm -f` | a named file differs from `HEAD` |
>   | `git worktree remove -f` | that work tree holds a changed or an untracked file that no ignore rule matches |
>
>   `git restore --staged` alone passes, as does a call whose every path is a file. The refusal lists the first five paths and the count, and prints the ways to keep them, the commit first and then `git stash push -u` where the project allows a stash, so that it reads true where a consumer's own rule refuses one (lead decision, 2026-12-30).
> - **`delete_root`** — a recursive `rm`, or a `find <dir>` with `-delete` or `-exec rm` and no test between, on one of these. *It prevents losing a repository, a home or a system to one word.*
>   - the filesystem root, the home directory, or a directory holding either or the current checkout;
>   - a repository's git directory, or its `objects` or `refs`;
>   - a linked work tree holding uncommitted work, as `git worktree remove -f` is judged;
>   - another repository's checkout holding uncommitted work or a commit no remote-tracking ref reaches.
>
>   `<dir>/*` reads as `<dir>`. A git directory and another repository under a `GUARD_KIT_SCRATCH_DIRS` member or the system temp dir pass, since test clones live there, unless it is the checkout the call runs in. A linked work tree is judged wherever it lies.
> - **`rm_tracked`** — an `rm`, or a `find … -delete` as above, whose operand is a tracked path or a directory or glob holding one, in the checkout the command runs in. The exit is `git rm -q`, `-r` for a directory, which refuses a file with local changes. *It prevents an unstaged deletion that a later sweep commits, and the loss of a modified tracked file.*
> - **`drop_recovery`** — `git stash clear` while a stash exists, `git reflog expire` with `--expire=now`, `--expire-unreachable=now` or `--all`, `git gc --prune=now` or `--prune=all`, and `git prune`. The exits are `git stash drop <entry>`, which names its victim and prints its commit, and plain `git gc`. *It prevents removing what every other recovery relies on.*
> - **`force_push`** — `git push` with `-f`, `--force`, `--mirror` or a refspec that opens with `+`. The exit is `--force-with-lease`. *It prevents overwriting a remote commit this clone has never seen. No local state can show there is one, which is what the lease asks.*
> - **`commit_only_paths`** — a `git add` followed in the same call by a `git commit` that takes the whole index. Refused where the add is a sweep (`-A`, `-u`, `.`, or the commit's `-a`), or where the index already holds a path the adds do not name. Passes during a merge, where git takes no partial commit. The exit is `git commit -o <paths>`. *It prevents committing what a concurrent session staged.* A pathless commit alone passes, as the ordinary commit of a single session.
> - **`worktree_confinement`** — a write into the main checkout by a session held to another root (§The declared confinement root), outside the scratch members. *It prevents a dispatched child changing the tree it was kept out of.* It judges **write targets alone**, on the spelled and the landing path that section defines:
>   - the target of an output redirect;
>   - every operand of `rm`, `rmdir`, `mkdir`, `touch`, `tee`, `truncate`, `chmod`, `chown`, `ln` and `mv`; the destination of `cp`, `install`, `rsync` and `scp`; the file operands of `sed -i` and `perl -i`; `dd`'s `of=`;
>   - the work tree a `git` call of the first rule's set acts in.
>
>   No other word is read: not a pattern, not a revision, not a path inside a git object, not a file a program reads. *Limits:* a write by any other program, a PowerShell cmdlet but `Remove-Item` among them, and one to an open word pass to the harness's decision.
> - **`untrusted_bundle_read`** — a read of a downloaded file (§Untrusted downloads), on only where the consumer lists what counts as one.
>
> **Weighed and left to the harness's decision**, so nobody re-derives them:
>
> - **Recoverable:** `git branch -D`, `git tag -d` and `git stash drop`, which print the commit; a `reset`, `rebase` or `--amend`, which the reflog undoes; `git stash`; `git push --delete` of a ref this clone holds; `git add -A`, and a lone `git commit -a`.
> - **Names its own victim:** an `rm` or a move of an untracked file or directory; a redirect, `: >`, `truncate`, `cp` or `mv` over a tracked file. The last is how every generated file is rewritten, and an edit tool does the same unasked.
> - **Nothing on disk tells the good call from the bad:** `curl … | sh`, `dd`, `mkfs`, `chmod -R`, a release deletion, a package publish. The harness judges those, and §The unread posture's stricter set takes the first.

### (3) A live job with no record is said, not refused {design-bearing} {user-facing: operator direction, 2026-12-30}

No launch is refused for a missing record. guard-kit/SPEC.md §The rule roster gains, under `git_mutation_under_producer` (**Not yet applied**):

> **Where no record holds the call**, the rule reads the session's own transcript through the crate's one launch reader (`native/src/hook/launches.rs`) and advises, never blocks, where a background command it launched has not ended and has no live record. Commands that open with `until`, `while` or `sleep` are waits and are passed over. The advise names the command and says to wait for it or to record it, `tree=none` where it reads no tree. A dispatched child's calls read the child's own transcript. The read covers a bounded tail of the file, since it runs at each git change, and one that fails says nothing. *Limits:* a launch above the tail, one a script makes and another session's unrecorded job are not seen.

- **Why advise:** the transcript says a job lives, and not which tree it reads. Refusing on it would hold every commit beside a development server.
- **Producer and reader:** the harness writes the launch and its end into the transcript, and the reader exists and is shared with the handback guard. The recorded job stays the one that is held, so delegation-kit's instruction to record a launch stands.

### (4) Untrusted downloads {design-bearing} {user-facing: lead decision, 2026-12-30}

guard-kit/SPEC.md §Untrusted downloads keeps its opening, its bundle-path definition and the read-tool member. It changes so (**Not yet applied**):

> **It is off until a consumer lists what is untrusted.** `GUARD_KIT_UNTRUSTED_PREFIXES` and `GUARD_KIT_UNTRUSTED_ROOTS` both default to empty, and a member in either is the switch for both halves.
>
> **The shell half reads plain forms.** A segment is refused where one of its words, or the target of an input redirect, is a bundle path that exists on disk, and its program is not a member of `GUARD_KIT_UNTRUSTED_HANDLERS`. An open word is judged by its lead. Text inside a pattern, a program or a heredoc is not searched for paths, and a word naming nothing on disk is no read.
>
> **The refusal names the consumer's own handlers**, the members its list adds to the kit's default. Where it adds none, the refusal says that programs which move the file may take it and names the knob.

- **At the user level, installing the member is the choice** (lead decision, 2026-12-30). `init --user` with `untrusted-read-guard` selected writes `GUARD_KIT_UNTRUSTED_ROOTS[] = ~/Downloads` into the knob file it creates for that member. `update --user` over an install made before this change writes the same line where the file sets neither knob, so an existing install stays protected. A file that sets either knob, an empty value included, is the user's and is left alone. The kit's own default stays off. This reaches `native/src/installer/user.rs`, installer/SPEC.md, the hook's page and a test of both arms.

The paragraph **Path-shaped text** goes. `GUARD_KIT_UNTRUSTED_ROOTS` is kept although a prefix can name the same directory: a config that sets it today would otherwise lose its protection in silence, and it costs one comparison.

### (5) The stricter set {design-bearing} {user-facing: operator direction, 2026-12-30}

guard-kit/SPEC.md §The unread posture is replaced whole, its heading kept, and §The session scope is removed (**Not yet applied**):

> `GUARD_KIT_UNREAD_POSTURE` is for a consumer where neither a model nor a person judges the calls the guard passes. It takes two values. **`off`**, the default, passes an unread call to the harness. **`refuse`** also refuses:
>
> - a segment whose program is `git`, `rm` or `find` with a listed act read and its target or its state unread, such as `rm -rf "$DIR"` or `git -C "$X" reset --hard`. An open word that is a glob is read where the rule reads globs;
> - a program that arrives as text the guard cannot read: a pipe into a shell or an interpreter that names no file, `eval` or a shell's `-c` over an open word, and a shell reading a process substitution.
>
> The refusal says which word was unread and asks for its literal value. A confinement target is not in the set: open words are common in ordinary writes, so a refusal there would be for the spelling. **`advise`** is read as `off`, with the notice of §Layout and configuration.
>
> The set uses the plain read as it is. It names forms the reader reports as unread and is no ground for reading one more.

- **Selected** by one line in the consumer's knob file. Of the postures the old section held, the per-rule table, the marked sites, the advise arm and the unread log go.

### (6) One grant {design-bearing} {user-facing: operator direction, 2026-12-30}

guard-kit/SPEC.md §The generic ruleset gains, after the list (**Not yet applied**):

> **The guard allows one thing itself**, `ro_pipeline`, after the list and the consumer's rules have passed a call. It is none of the nine rules: the roster, the primer and `GUARD_KIT_OFF_RULES` do not name it. *It spares a decision on the calls a session makes most, where a harness asks for each or refuses what nothing allows.* The call is granted where all of this holds:
>
> - **The call** is a Bash call, and no segment of it has an open word, an assignment or a wrapper.
> - **The text** is judged whole, before any of it is parsed. It holds no control character but newline and tab, no blank outside ASCII, no `<<`, no backslash-newline, no `$` or backtick outside single quotes, and no unquoted `{` or `~`.
> - **The places** are the session's checkout and the scratch members. In a linked worktree the checkout is that worktree, and a declared confinement root counts as one beside it. The working directory lies in one of them. So does every path, whether an operand, an option's value or an input redirect, both as spelled and where it lands on disk. A path with a `..` part is in none. `/dev/null` is open to both directions.
> - **The program** is `echo`, `true`, `printf` with no option and no `%n`, or a member of `GUARD_KIT_RO_BINS`. For each program it knows, the kit's table (`native/src/guard/grant.rs`) lists the options that only read, and any other option withholds the grant, an abbreviation or a new one included. A member outside the table needs a `GUARD_KIT_RO_FORMS` entry. `none` admits its options; an entry naming write forms admits the call with no option at all.
> - **The output** goes only to a pipe, `/dev/null`, another descriptor, or a literal path under a scratch member that git, asked in the file's own directory, says it does not track, and that has no `.git` part.
> - **A program text** is read too. `sed` takes `-n`, `-E`, `-r` or `-e` alone and line addresses with `p`, `d`, `q` or `=`, or one `s` command whose flags are digits, `g`, `p`, `i` or `I`. `awk` takes `-F` and `-v` and a program holding no word that writes, runs, reads another file or reads the environment, and `jq` no option that names a file and a filter with the same limit.
> - `uniq` takes one operand, `diff` no directory, and `find` its tests and the actions that print.
>
> `xargs` is never granted, since it runs another program. Nothing else is granted, and no call is rewritten.

**The reach is a lead decision of 2026-12-31**, after a review found granted calls that delete, execute and read outside the checkout. It replaces a list of the write forms that withhold with a list of the options that pass, and holds every path inside the session's checkout and the scratch members. Three points are narrower than the decision's words, for a shorter check: any `..` part withholds rather than one that leaves the checkout, a here-string withholds with a heredoc, and any unquoted `~` withholds.

**Three more ways out of the checkout are closed (lead decision, 2026-12-31)**, after a second review reached files through each. A word that opens with a dash after `--` or after `awk`'s program withholds, a scratch member that is a link is no place, and only a call in the session's own project is granted, a linked work tree of it included. The same decision has the reader take a heredoc's end word as bash does and git fetch nothing while the guard asks it. It states three forms as limits: a `git clean` glob that covers the tree in another spelling, a `find` root after the expression, and `/proc/self/fd/0` or a versioned interpreter under posture `refuse`.

The rules `bounded_wait`, `bounded_write`, `truncate_scratch`, `append_scratch`, `abs_script`, `abs_prefix`, `brace_glyph`, `grant_path_slot` and `allowlist_chain` go. **The wait-loop forms go with them, as rules and as grants:** a wait loses nothing that cannot be recovered, and a consumer whose other hooks prescribe a form is refused twice for one wait. delegation-kit's instruction on waiting stands as an instruction.

### (7) The arms that read commands {design-bearing} {user-facing: operator direction, 2026-12-30}

- **`--guard-json`** (guard-kit/SPEC.md §Consumer rules) keeps `field`, `field-or-empty`, `allow-entries`, `advise`, `allow`, `rewrite`, `note`, `view` and `words`. `words` keeps its output form, a segment's word values joined by a tab on one line with a backslash, a tab and a newline escaped, and takes the words from the plain read, an open word as written. It prints nothing for a call where any segment is unread. `view raw` prints the command and `view dequoted` its quotes removed; every other spelling the mode takes today prints one masked view, with comments dropped, quoted spans as `sq` and `dq` marks and heredoc bodies as `HD`. `calls` is removed and is a usage error. Prose for `calls` and for the views' differences goes.
- **`--emit scan-prompts`** (guard-kit/SPEC.md §scan-prompts) keys a command on its segments' program and first word. A command with an unread segment joins one group, *unread*, with a sample. The reachability marks go with the matcher model that decided them, and an entry covers a command where each segment's text meets an allow pattern through `allow_match`. `--count`'s output keeps its form. The change is a new definitional step on the KPI that reads it, recorded in the list that section keeps.
- **`--emit compare-settings-allow`** (guard-kit/SPEC.md §compare-settings-allow) keeps `allow_match`, the write-form table and the path check. It reads no command. The write-form table is read through the word split in `text.rs` and a lookup in `rules/`, both in files delta 11 deletes or cuts, so the build keeps those two with the table.
- **`--emit guard-primer`** (guard-kit/SPEC.md §guard-primer) prints a header, one line per listed act with its exit, and the notice of delta 8 where one is owed. It is keyed to the roster by a unit test, as now, and reads the guard's knob names to say the notice.
- **The binary-count note** (guard-kit/SPEC.md §The binary-count note) goes. It is advice on a search's result and guards no loss.
- **The prior-art advisory, the tool guard, `wakeup-guard`, `escalation-guard`, `--rewrite` and `--scratch-run`** stay. The first is opt-in by its roots and reads its words from the plain read. The rest read no command. Whether `--scratch-run`, which exists to avoid a refusal that goes, is still wanted is filed as a gap and not ruled here.

### (8) Removed knobs and rule names load with a notice {design-bearing} {user-facing: operator direction, 2026-12-30}

gate-sdk/SPEC.md §The knob file gains, after the paragraph on retired names (**Not yet applied**):

> **A kit's table may also list removed names**, each with a sentence on what is gone and what to do. A removed name has no replacement to set, so its line loads and is skipped, in any of the line forms, and one exported in the environment is ignored. Refusing it would stop the kit's readers over a setting that no longer does anything, and a guard hook that cannot read its config blocks every command. A skipped name is reported by the kit's own notice and never passed over in silence. A retired name is still refused, since its value would be lost.

guard-kit/SPEC.md §Layout and configuration (**Not yet applied**) drops the fifteen knobs below, and gains:

> **The notice.** `--emit guard-primer` prints, and `--guard-verdict` writes to standard error, one line for each of these the configuration still holds: a removed knob, a removed rule named by `GUARD_KIT_OFF_RULES`, and `GUARD_KIT_UNREAD_POSTURE` at `advise`. Each says what no longer happens. A rule name that never existed is still refused.

- **Removed knobs:** `GUARD_KIT_GREP_BINARY_NOTE`, `GUARD_KIT_RO_SCRIPTS`, `GUARD_KIT_NONPATH_ARGS`, `GUARD_KIT_APPEND_BINS`, `GUARD_KIT_WRITE_BINS`, `GUARD_KIT_SEARCH_TOOLS`, `GUARD_KIT_SCRIPT_INTERPRETERS`, `GUARD_KIT_WORKTREE_READS`, `GUARD_KIT_EXEC_OVERWRITE`, `GUARD_KIT_INLINE_EVAL`, `GUARD_KIT_CHILD_ONLY_RULES`, `GUARD_KIT_MONITOR`, `GUARD_KIT_RECORD_TREE`, `GUARD_KIT_UNREAD_LOG`, `GUARD_KIT_CONSUMER_VARIANT_LIMITS`.
- **The notice for `GUARD_KIT_CHILD_ONLY_RULES`** says that no rule is held to children alone: every rule the list could name is gone.
- **Release declarations owed**, appended to `.workflow/release-declarations.md` by the landing commit. *Knob changes:* one bullet per removed knob, and the changed defaults and values of `GUARD_KIT_UNTRUSTED_ROOTS` and `GUARD_KIT_UNREAD_POSTURE`. *Behavior changes:* the guard is a short list and spelling refusals are gone, with the removed rules named; `GUARD_KIT_OFF_RULES` now turns off any listed rule; the four new rules, each with its exit; the untrusted-download refusal turns off by default, for the shell and for the read tools, and one listed prefix or root turns it on; a launch with no record is no longer refused; an unread call passes unless `refuse` is set, and what `refuse` now covers; `git stash` on a shared checkout passes; the grants that are gone; `--guard-json calls` is gone and `view` has one masked form; the binary-count note is gone; `--emit scan-prompts` groups a command it cannot read as *unread* and drops its reachability marks.

### (9) The doctrine rule {design-bearing} {user-facing: operator direction, 2026-12-30}

doctrine-kit/DOCTRINE.md's rule *A guard refuses what it cannot read* is replaced, its number kept, by (**Not yet applied**):

> 49. **A guard refuses what cannot be undone.** A guard's refusals are a short list of acts, each there because its loss cannot be recovered or falls on someone else's work. Each act is judged on the state it meets and not on its spelling: a hard reset over uncommitted work is refused, and the same command over a clean tree runs. A refusal says what would be lost and names the way that keeps it. The guard reads the plain forms of those acts. A call it cannot read is not refused for that: it goes to the decision that is made for any other call, and the guard's document states what that leaves uncovered. A guard that cannot run at all lets the call pass and says loudly what it did not enforce. Where no person and no model makes the decision, a consumer may select a stricter set that also refuses a listed act it cannot read. Which acts a consumer takes is the adopter's calibration.
>
>     *Under agent work:* an agent spells one act in many ways, and almost every call it makes harms nothing. A guard that refuses what it cannot read refuses mostly those, at a re-issue each, and grows a reader for every new form. Meanwhile the act that empties a work tree passes, because its spelling was plain and no one had listed it.
>
>     *Enforced by:* partly mechanism. guard-kit's shell guard carries such a list with the stricter set as a consumer's choice, and `check-guard-registration` holds the list in lockstep with its rules and with a refused and a passing case for each ([guard-kit/SPEC.md](../guard-kit/SPEC.md) §The generic ruleset). Whether a loss is beyond recovery, and whether a refusal's exit is open, are judged at review. This rule is *A tool obtains what it can, and names the repair for what it cannot*'s sibling for a guard: that rule says what a refusal must carry, and this one says what a guard may refuse.
>
>     *Stages:* spec, build

delegation-kit/SPEC.md's outbound-scan bullet borrowed the old rule and needs its own ground. It becomes (**Not yet applied**):

> - **Why a hit for what it cannot read.** The scan is the last look before content leaves, and nothing brings it back. A caller sends such a file uncompressed or not at all.

### (10) Tests and the registration gate {design-bearing}

guard-kit/SPEC.md §Testing is rewritten to this (**Not yet applied**):

> `guard-tests/cases.tsv` is the kit's one decision table for the shell guard, about 200 rows. A row is the expected decision, a **state**, and the command. The state names a fixture the run builds once and shares: `clean`, `dirty`, `untracked`, `staged`, `stashed`, `job` with a live record, and `child` declared to a linked work tree, with `ps` ahead of any of them for a PowerShell row and `strict` for the stricter set. Each rule has a refused row, a passing row over the state that makes the same command harmless, and a passing row that only quotes the act. The grant has the same three.
>
> The consumer's table and lane are unchanged: `GUARD_KIT_CONSUMER_CASES` keeps its grammar.

The variant, statement and separator lanes, their limits tables, and the background, Monitor, session and PowerShell tables go. guard-kit/SPEC.md §check-guard-registration keeps three equalities: the roster's rules, the compiled rules and the primer's keys are one set, and every rule has the rows above. The view, posture and citation-grammar halves go. Queue cases of `guard-simplification` are rows of the table.

### (11) What is deleted {mechanical}

Line counts are `wc -l` of today's tree. The right column is inferred.

| what | today | left |
|---|---|---|
| `native/src/guard/`: `bash.rs`, `bash/`, `powershell.rs`, `powershell/`, `shape.rs`, `text.rs`, `binary_count.rs`, and `rules/` but for the listed rules; `engine.rs`, `reader.rs`, `host.rs`, `mod.rs`, `untrusted.rs` cut | 21,800 | 3,500 to 4,500 |
| `native/src/emit/`: `guard_variants.rs`, `guard_ps_variants.rs` whole; `run_guard_tests.rs`, `scan_prompts.rs`, `compare_settings_allow.rs` cut | 4,450 | 1,900 |
| `native/src/gates/guard_registration.rs`, `native/src/hook/shell_guard.rs` cut | 1,170 | 700 |
| `guard-kit/guard-tests/`: every table but `cases.tsv` and `escalation-cases.tsv`; the first rewritten | 3,540 | 250 |
| `guard-kit/gate-tests/`: `exec-overwrite`, `inline-eval`, `host-dialect`, `ignored-target`, `unread-posture` whole; `worktree-confinement`, `git-mutation-under-producer`, `payload-cwd-readers`, `consumer-rules`, `guard-config-knobs`, `scan-prompts` cut to what the table cannot ask | 3,690 | 900 |
| `guard-kit/SPEC.md`, whose reader, roster, posture and testing sections are most of it | 2,340 | 1,000 |

About 37,000 lines become about 9,000, and `guard-kit/SPEC.md` goes from 563 KB to under 220 KB.

Tests outside that row assert behavior that goes, and each is rewritten with the change that removes it: `guard-verdict`, `guard-primer` and `untrusted-read-guard` in `guard-kit/gate-tests/`, `gate-sdk/gate-tests/run-gates-linked-worktree.test.sh`, and `scripts/gate-tests/check-guard-registration.test.sh` with its fixtures.

- **Rules removed:** `cd_compound`, `git_c_root`, `scratch_redirect`, `abs_script`, `abs_prefix`, `expansion`, `brace_glyph`, `sed_file`, `inline_eval`, `find_glob`, `find_exec`, `cat_file`, `git_grep`, `pgrep_self_match`, `bare_sleep`, `background_no_record`, `wait_no_producer`, `git_stash`, `exec_in_place_write`, `watch_interval`, `truncate_scratch`, `append_scratch`, `bounded_wait`, `bounded_write`, `allowlist_chain`, `git_rewrite`, `script_interpreter`, `grant_path_slot`, `emitter_write`, `shell_wrapper`.
- **Symlink-mode constants.** The copies that `guard-source-copies` lists outside the guard are folded into `since_base::LINK` in the first commit.
- **Entries retired as mooted,** in the commit that deletes their subject: the eleven whose tag line names `guard-simplification`; in the icebox `expansion-rule-backtick-blind`, `waiter-loop-condition-predicate-gap`, `probe-evidence-sufficiency` (rule `pgrep_self_match` goes), `scan-prompts-truncation-quote-desync` (the views that lost step go), `guard-steer-grant-mismatch` (no steer is left to pair with a grant) and `consumer-ranked-guard-digest` (the primer prints the whole list, so there is nothing to rank); and Deferred `interpreter-option-tables`, since one of its two tables goes with rule `inline_eval`.
- **What outlives `guard-generated-comparison`** is filed as a gap of its own before that entry closes: whether a kit states a memory and time limit for any script that starts a program on generated input. `scan-prompts-blocking-half-blind` stands, since the KPI still cannot see a refused command.

### (12) The acceptance check {design-bearing}

A one-shot script under the scratch dir, dead with the batch. **Corpus:** the recorded calls already measured, about 5,000, made distinct, and beside them the calls of confined children under their own declared roots. **Three scratch clones:** one clean; one seeded with a changed tracked file, an untracked file, a foreign staged path and a stash; and one clean but for a live record, kept apart because its rule would answer for the others. The seeded clone also has a linked work tree holding a change, a second repository beside it holding an unpushed commit, and a file under a download prefix that its knob file alone adds. Each carries this repo's knob files with the values of delta 13. Calls are asked with `--guard-verdict --stdin`, four at a time, never run. A confined call is asked with `--child --confinement-root`. The old binary's answers are taken once and kept.

It passes where all of these hold:

1. Every refusal of the new guard names a listed rule, and a reader finds the act in the command. No call is refused for its spelling.
2. Each call the old guard refused under `rm_tracked`, `commit_only_paths`, `git_mutation_under_producer`, `worktree_confinement` or `untrusted_bundle_read` and the new one passes is read, and is a form this amendment names as passing or was a false refusal.
3. Rule `worktree_confinement` refuses no call that writes nothing in the main checkout, and no call that writes there in a plain form, outside the scratch members, passes.
4. Every granted call only reads, inside the session's checkout and the scratch members, and each is read to show it (lead decision, 2026-12-31, with delta 6). The calls that lose the grant are counted and reported.
5. Every plain form of delta 2 is refused in the seeded clone, or in the one with the record for a git change, and in the clean one those whose loss needs state pass.

**After the deletion** the same calls are asked of the rebuilt binary. The decision and the rule named are identical for every call, or the deletion does not land.

**How it stays short:** a call that names neither `git`, `rm` nor `find` is asked in the clean clone alone, one that names no `git` skips the clone with the record, and the clones run side by side within the four. The expected time is two minutes; a run past five is cut into parts and not thinned.

### (13) This repo's own configuration {mechanical}

The lead applies these at the first commit's landing, since a session does not loosen the guard that judges it. In `scripts/guard-config.knobs`: `GUARD_KIT_UNREAD_POSTURE` goes to `off`, a model deciding here; the removed knobs' lines go; `GUARD_KIT_UNTRUSTED_ROOTS[] = ~/Downloads` is added, so this repo keeps the protection the kit's default no longer gives (lead decision, 2026-12-30). `.gitignore` keeps its line for the unread log, since clones still hold one (lead decision, 2026-12-30). `scripts/guard-rules.sh` needs no edit to keep working, since the modes it calls stay. It takes `git stash` on the shared checkout as a rule of this project's own, in the same commit (lead decision, 2026-12-30): it refuses the forms rule `git_stash` refuses today, with a refused and a passing row in `scripts/guard-rules-cases.tsv`.

### (14) The prose outside the kit {mechanical}

Other kits' SPECs and templates cite rules and knobs that go. Each such passage loses the claim that a guard rule enforces it. Where a rule carried an instruction the kit still wants, recording a launch, waiting on an artifact, a wait bounded by its subject, the passage stays as that kit's instruction and names what still enforces it: delegation-kit's turn-end hook, and `git_mutation_under_producer` for a recorded job. A passage that only described the guard is deleted.

## Producers and consumers

- **The four new rules and the kept five:** produced by the plain read on each shell and Monitor call, consumed by the harness through the hook's exit and envelope. Their roster-holding readers are §The rule roster, `check-guard-registration`, the primer, the case table, and `GUARD_KIT_OFF_RULES`' validator.
- **The state answers** (changed, untracked, staged, stashed, job): each asked of git or of the record directory by one rule and dropped after its test. The path list is read by the refusal's message.
- **The transcript advise:** produced by the harness's transcript, read by one rule, consumed by the session as an advise.
- **The removed-name list:** produced by `native/src/knobs/guard_kit.rs`, read by the loader's file and environment arms, by the static roster of names that canon-kit's docs check reads, and by the notice. No other kit lists one, so no other kit's loading changes.
- **`GUARD_KIT_UNREAD_POSTURE`:** its one reader is the shell guard. context-kit's settings check wants a primer in the brief under its own handover knob's posture, not this one (context-kit/SPEC.md), so it holds unchanged.
- **Narrowed corpora.** `check-guard-registration` reds where a rule is in one of the roster, the crate and the primer and not in the others, or lacks one of its rows. `--run-guard-tests` reds where a row's decision differs. drift-kit's prompt-friction KPI reads `--count`, whose form is unchanged, and reports the step at the change.
- **Obliged members.** Every rule owes three rows, and each of the nine has a state that satisfies them: `untrusted_bundle_read`'s is a listed prefix with a file on disk, `force_push`'s harmless twin is the lease.

## Existing sections updated

From `git grep` over tracked files, outside docs/posts/ and `*/gate-tests/*`, for each removed knob, for each removed rule's name and for the old doctrine title. The build runs it again.

- `guard-kit/SPEC.md` — the sections named by deltas 1 to 8 and 10; §The friction loop loses the steering ground, and §The triage criterion and §The recommended allowlist lose the rules they cite and keep the entries (deltas 1, 6, 11); §Out of scope gains that the guard steers no spelling (delta 1).
- `guard-kit/README.md` — the ruleset, consumer-rule and limits sections (all deltas).
- `guard-kit/templates/guard-config.knobs` — the removed knobs' lines and the commented values of the two changed knobs (deltas 4, 5, 8).
- `guard-kit/templates/settings-hooks.json` — the note naming the Monitor selector (delta 8).
- `guard-kit/templates/close-triage.md` — the steps that read a steer or the unread log (deltas 8, 11).
- `guard-kit/smoke/install.sh` — the refusal and the grant it asserts are taken from the new list (deltas 2, 6).
- `guard-kit/guard-tests/cases.tsv` — rewritten (delta 10).
- `guard-kit/guard-tests/background-cases.tsv` — deleted (delta 11).
- `guard-kit/guard-tests/monitor-cases.tsv` — deleted (delta 11).
- `guard-kit/guard-tests/powershell-background-cases.tsv` — deleted (delta 11).
- `guard-kit/guard-tests/powershell-cases.tsv` — deleted (delta 11).
- `guard-kit/guard-tests/session-cases.tsv` — deleted (delta 11).
- `guard-kit/guard-tests/statement-limits.tsv` — deleted (delta 11).
- `guard-kit/guard-tests/variant-limits.tsv` — deleted (delta 11).
- `gate-sdk/SPEC.md` — §The knob file (delta 8), §The hook contract's search-tools item (delta 8), and the passages citing a removed rule or the old arms (delta 14).
- `doctrine-kit/DOCTRINE.md` — the rule replaced (delta 9), and the rule *Wait on progress, bounded by its subject*, whose enforcement line names two rules that go: an agent's wait becomes convention read at review, as a test's is (delta 14).
- `delegation-kit/SPEC.md` — the outbound-scan bullet (delta 9) and the passages on recorded launches, waits and probes (delta 14).
- `delegation-kit/templates/agent-execution.md` — the two rules cited as enforcement (delta 14).
- `evidence-kit/SPEC.md` — the record grammar's readers (delta 14).
- `lifecycle-kit/SPEC.md` — the passages citing a guard rule (delta 14).
- `context-kit/SPEC.md` — the primer's description (deltas 7, 14).
- `drift-kit/SPEC.md` — the prompt-friction KPI's note (deltas 7, 14).
- `installer/SPEC.md` — two citations (delta 14).
- `.claude/commands/close.md` — two citations (delta 14).
- `scripts/guard-config.knobs` — the lead's edit (delta 13).
- `scripts/guard-rules.sh` — the stash rule (delta 13).
- `scripts/guard-rules-cases.tsv` — the stash rows, and a header that cites the deleted limits table (delta 13).
- `scripts/guard-rules-variant-limits.tsv` — deleted with its knob (deltas 10, 13).
- `scripts/docs-reader-questions.md` — the question on a removed rule (delta 14).
- `docs/guard-kit/README.md` — generated mirror, refreshed by its own command (all deltas).
- `docs/doctrine-kit/DOCTRINE.md` — generated mirror (delta 9).
- `docs/hooks/untrusted-read-guard.md` — the authored prose that states the `~/Downloads` default; its knob table is regenerated (delta 4).
- `native/src/knobs/mod.rs` — the removed-name list and its loader arms (delta 8).
- `native/src/knobs/guard_kit.rs` — the rows that go and the removed names (delta 8).
- `native/src/hook/shell_guard.rs` — the hook (deltas 1, 5, 8).
- `native/src/emit/run_guard_tests.rs` — the lanes (delta 10).
- `native/src/emit/guard_variants.rs` — deleted (delta 11).
- `native/src/emit/scan_prompts.rs` — its reading of a command (delta 7).
- `native/src/emit/guard_verdict.rs` — the Monitor selector it reads and the notice (delta 8).
- `native/src/emit/guard_primer.rs` — what it prints (deltas 7, 8).
- `native/src/gates/guard_registration.rs` — the equalities it keeps (delta 10).
- `native/src/evidence.rs` — one citation of a removed rule (delta 14).
- `native/src/guard/bash.rs` — deleted (delta 11).
- `native/src/guard/text.rs` — deleted (delta 11).
- `native/src/guard/engine.rs` — cut (delta 11).
- `native/src/guard/host.rs` — cut (delta 11).
- `native/src/guard/mod.rs` — cut (delta 11).
- `native/src/guard/rules/exec.rs` — deleted (delta 11).
- `native/src/guard/rules/grants.rs` — cut to one grant (delta 6).
- `native/src/guard/rules/liveness.rs` — cut (deltas 3, 11).
- `native/src/guard/rules/mod.rs` — the rule table (delta 11).
- `native/src/guard/rules/reach.rs` — cut (delta 11).
- `native/src/guard/rules/spelling.rs` — deleted (delta 11).
- `native/src/guard/rules/tools.rs` — deleted (delta 11).
- `native/tests/dead_path_knobs.rs` — a knob it names (delta 8).
- `native/tests/grant_link_reach.rs` — a grant it names (delta 6).
- `native/tests/hook_tree_free.rs` — the guard calls it makes (delta 11).
- `native/src/emit/compare_settings_allow.rs` — the allow match and write-form reader it shares with the grant (delta 6).
- `native/src/emit/feature_roster.rs` — the shell-guard row and its locator (delta 11).
- `native/src/emit/mod.rs` — the arms that go, and the read-only arm roster whose one reader goes (delta 11).
- `native/src/gates/context_load.rs`, with `context-kit/gate-tests/check-context-load/bad/expect.txt` — the finding that names the guard's reading (delta 1).
- `native/src/hook/binding.rs` — the rewrite envelope nothing prints (delta 11).
- `native/src/hook/untrusted_read.rs` — the empty default (delta 4).
- `native/src/hook/write_confinement.rs` — the confinement read it shares with rule `worktree_confinement` (delta 2).
- `native/src/installer/user.rs`, with `installer/SPEC.md` — the root a user-level install writes (delta 4).
- `native/src/proc.rs`, `native/src/walk.rs` — source-scan tests that name the guard's modules, and a nested-tree read only the old guard asked (delta 11).
- `native/src/knobs/` — every other kit's table, whose removed-name list is empty (delta 8).
- `scripts/check-guard-registration.gate`, its fixtures and its sibling test (delta 10).
- `gate-sdk/gate-tests/run-gates-linked-worktree.test.sh` — the guard call it makes (delta 11).
- `gate-sdk/gate-tests/check-hook-knobs-fresh/good/hooks/untrusted-read-guard.md` — the default it prints (delta 4).
- `.github/workflows/platform-legs.yml` — the PowerShell re-spelling step (delta 11).
- `.workflow/release-declarations.md` — the declarations owed (delta 8).
- `TASK-QUEUE.md` — the entries it retires (delta 11).

These release posts name what goes. They are history and stand (`git grep` as above, over docs/posts/ alone):

- `docs/posts/2026-09-26-checkwright-v0-26-0.md` — stands (delta 11).
- `docs/posts/2026-10-23-checkwright-v0-32-0.md` — stands (delta 11).
- `docs/posts/2026-12-03-checkwright-v0-66-0.md` — stands (delta 11).
- `docs/posts/2026-12-04-checkwright-v0-67-0.md` — stands (delta 11).
- `docs/posts/2026-12-08-checkwright-v0-74-0.md` — stands (delta 11).
- `docs/posts/2026-12-08-checkwright-v0-75-0.md` — stands (deltas 9, 11).
- `docs/posts/2026-12-09-checkwright-v0-76-0.md` — stands (delta 11).
- `docs/posts/2026-12-09-checkwright-v0-77-0.md` — stands (delta 11).
- `docs/posts/2026-12-11-checkwright-v0-78-0.md` — stands (delta 11).
- `docs/posts/2026-12-11-checkwright-v0-80-0.md` — stands (delta 11).
- `docs/posts/2026-12-12-checkwright-v0-81-0.md` — stands (delta 11).
- `docs/posts/2026-12-12-checkwright-v0-82-0.md` — stands (delta 11).
- `docs/posts/2026-12-16-checkwright-v0-89-0.md` — stands (delta 11).
- `docs/posts/2026-12-19-checkwright-v0-94-0.md` — stands (delta 11).
- `docs/posts/2026-12-19-checkwright-v0-95-0.md` — stands (delta 11).
- `docs/posts/2026-12-19-checkwright-v0-96-0.md` — stands (delta 11).
- `docs/posts/2026-12-20-checkwright-v0-97-0.md` — stands (delta 11).
- `docs/posts/2026-12-20-checkwright-v0-98-0.md` — stands (delta 11).
- `docs/posts/2026-12-20-checkwright-v0-99-0.md` — stands (delta 11).
- `docs/posts/2026-12-21-checkwright-v0-100-0.md` — stands (delta 11).
- `docs/posts/2026-12-21-checkwright-v0-101-0.md` — stands (delta 11).
- `docs/posts/2026-12-24-checkwright-v0-106-0.md` — stands (delta 11).
- `docs/posts/2026-12-25-checkwright-v0-107-0.md` — stands (delta 11).
- `docs/posts/2026-12-26-checkwright-v0-108-0.md` — stands (delta 11).
- `docs/posts/2026-12-26-checkwright-v0-109-0.md` — stands (delta 11).
- `docs/posts/2026-12-27-checkwright-v0-110-0.md` — stands (delta 11).
- `docs/posts/2026-12-27-checkwright-v0-111-0.md` — stands (delta 11).
- `docs/posts/2026-12-28-checkwright-v0-112-0.md` — stands (delta 11).
- `docs/posts/2026-12-28-checkwright-v0-113-0.md` — stands (delta 11).
- `docs/posts/2026-12-29-checkwright-v0-114-0.md` — stands (delta 11).
- `docs/posts/2026-12-29-checkwright-v0-115-0.md` — stands (delta 11).

## Retired spellings

A removed knob's name and a removed rule's name stay in `native/src/knobs/guard_kit.rs`, in the lists that let an old config load.

- `GUARD_KIT_GREP_BINARY_NOTE` — knob (delta 8).
- `GUARD_KIT_RO_SCRIPTS` — knob (delta 8).
- `GUARD_KIT_NONPATH_ARGS` — knob (delta 8).
- `GUARD_KIT_APPEND_BINS` — knob (delta 8).
- `GUARD_KIT_WRITE_BINS` — knob (delta 8).
- `GUARD_KIT_SEARCH_TOOLS` — knob (delta 8).
- `GUARD_KIT_SCRIPT_INTERPRETERS` — knob (delta 8).
- `GUARD_KIT_WORKTREE_READS` — knob (delta 8).
- `GUARD_KIT_EXEC_OVERWRITE` — knob (delta 8).
- `GUARD_KIT_INLINE_EVAL` — knob (delta 8).
- `GUARD_KIT_CHILD_ONLY_RULES` — knob (delta 8).
- `GUARD_KIT_MONITOR` — knob (delta 8).
- `GUARD_KIT_RECORD_TREE` — knob (delta 8).
- `GUARD_KIT_UNREAD_LOG` — knob (delta 8).
- `GUARD_KIT_CONSUMER_VARIANT_LIMITS` — knob (delta 8).
- `cd_compound` — rule (delta 11).
- `git_c_root` — rule (delta 11).
- `scratch_redirect` — rule (delta 11).
- `abs_script` — rule (delta 11).
- `abs_prefix` — rule (delta 11).
- `brace_glyph` — rule (delta 11).
<!-- retired-spelling-exempt: identifiers that have nothing to do with the rule end in the same letters; the update roster names the files that cite the rule -->
- `sed_file` — rule (delta 11).
- `inline_eval` — rule (delta 11).
- `find_glob` — rule (delta 11).
- `find_exec` — rule (delta 11).
- `cat_file` — rule (delta 11).
- `git_grep` — rule (delta 11).
- `pgrep_self_match` — rule (delta 11).
- `bare_sleep` — rule (delta 11).
- `background_no_record` — rule (delta 11).
- `wait_no_producer` — rule (delta 11).
- `git_stash` — rule (delta 11).
- `exec_in_place_write` — rule (delta 11).
- `watch_interval` — rule (delta 11).
- `truncate_scratch` — rule (delta 11).
- `append_scratch` — rule (delta 11).
- `bounded_wait` — rule (delta 11).
- `bounded_write` — rule (delta 11).
- `allowlist_chain` — rule (delta 11).
- `git_rewrite` — rule (delta 11).
- `script_interpreter` — rule (delta 11).
- `grant_path_slot` — rule (delta 11).
- `emitter_write` — rule (delta 11).
- `shell_wrapper` — rule (delta 11).
<!-- retired-spelling-exempt: `expansion` is a common word, so a scan for it returns prose and not the rule -->
- `expansion` — rule (delta 11).
- `A guard refuses what it cannot read` — the doctrine title (delta 9).

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
