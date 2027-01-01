# The docs reader measure: this repo's bindings and open questions

The method is [drift-kit/templates/docs-reader.md](../drift-kit/templates/docs-reader.md). Nothing below changes once a round has started. A key found wrong drops its question from every round, and the record says so.

## Bindings

- **Pages under test:** docs/index.md, docs/install.md, docs/requirements.md, docs/manual-install.md, docs/maintenance.md, docs/choosing.md, docs/binary-only.md, installer/README.md.
- **Start pages:** docs/index.md, installer/README.md.
- **Corpus:** the tracked files under docs/, and installer/README.md, at their own paths under `.tmp/docs-reader/`.
- **Question files:** this one, `q01` to `q16`, two for each page in the order above; then the held-back `scripts/docs-reader-held.md`, `q17` to `q24`, one for each page in the same order. Whoever edits a page under test does not open the second until the edited pages are committed.
- **Agent class:** `mechanical`.
- **Record:** `.workflow/docs-reader-record.txt`, its letters in the order `q01` to `q24`.
- **Rounds:** `baseline`, `rewrite`. [The copies round](#the-copies-round) binds its own.

## How an answer is scored

- The first claim an answer commits to is the one scored.
- An answer that offers two claims and picks neither is wrong.
- A right claim is right whether marked sure or unsure.
- `not found`, and an answer that claims nothing, is no answer.
- An answer is right when it states everything under **Right**. It may say more, unless what it adds contradicts the key.

## Questions and key

### q01

**Question:** You ran the front page's one-line install exactly as printed. Later an agent marks a task done and stamps the work validated, with no test run recorded, and the commit goes through. Why was it not refused, and what do you change?

**Right:** The line as printed installs the `starter` profile, which does not check done claims. Install `workflow` or a profile that contains it (`delegation`, `full`).

**Shown by:** `init` with no argument reported the starter profile, and `--prove` there ended `PROVE: not held`. After `init --profile workflow` it ended `PROVE: held`.

### q02

**Question:** On Windows you add `demo` to the end of the PowerShell line that pipes the install script to `iex`, and it does not run the demo. Why, and what command does?

**Right:** A script piped to `iex` receives no arguments. Run it as a script block: `& ([scriptblock]::Create((irm https://checkwright.dev/install.ps1))) demo`.

**Shown by:** docs/install.ps1, which takes its verb from `$args` and runs `init` when there is none. Running `npx checkwright demo` answers the second half as well.

### q03

**Question:** You installed from a WSL shell and placed the git hooks. Committing to the same repository from Git for Windows now fails when the hook starts. Why, and what do you do?

**Right:** The placed hook is the Linux gate binary, which Windows cannot start. Commit from WSL.

**Shown by:** `file .git/gate-hooks/pre-commit` after a Linux install: an ELF executable.

### q04

**Question:** On Linux you run `curl -fsSL https://checkwright.dev/install.sh | sh -s -- --profile workflow`. It prints usage text and exits 2, and nothing is installed. What is wrong with the command, and what is the right one?

**Right:** The verb is missing: `init` is supplied only when there is no argument at all. Use `sh -s -- init --profile workflow`.

**Shown by:** the command run against a local release, exit 2; the same line with `init` first installed three kits. docs/install.sh sets `init` only where `$#` is 0.

### q05

**Question:** Your change breaks two of the checks that run at commit. The refused commit shows only one of them. Why, and how do you see both without committing?

**Right:** The hook runs its checks one after another and stops at the first that fails. Run the whole battery: the gate binary with `--run`.

**Shown by:** a commit breaking `check-pipe-membership` and a second registered gate was refused naming the first alone. `--run` then ended `2 of 13 gates FAILED`, naming both.

### q06

**Question:** Your Mac has only the bash 3.2 that Apple ships. You want the default install and no checks of your own. Must you install a newer bash first, and what would change the answer?

**Right:** No. A newer bash is needed only if you register a check written in shell, or your docs mark a code block as runnable. Naming either condition is enough.

**Shown by:** the default install, its hooks, a commit and `--run`, all passing with no `bash` on `PATH`.

### q07

**Question:** An agent runs `gh attestation verify` on the downloaded release and captures its output. The output is empty. Did the check pass, and how can the agent tell?

**Right:** Empty output does not decide it: `gh` prints its success report only to a terminal. Read the exit status, or ask for `--format json`. Naming either is enough.

**Shown by:** the command on a real release through a pipe: a pass printed nothing at status 0. With `--format json` it printed its result.

### q08

**Question:** You downloaded and unpacked the release inside your repository, then ran `init` from the unpacked package. It refuses because the worktree is not clean, though you changed no file of yours. Why, and what is the way past?

**Right:** The unpacked files are themselves untracked files in the repository. Unpack outside it, in a scratch directory, and run `init` from the repository root.

**Shown by:** a clean repository with the package copied into it: `init` refused with `the worktree is not clean`.

### q09

**Question:** The install added a GitHub workflow that runs the checks. A pull request shows it red, and GitHub still lets you merge. Why, and what do you change?

**Right:** The workflow only reports. Make its check required in the branch's protection settings.

**Shown by:** `init` with a GitHub remote writes `.github/workflows/gates.yml` and calls no GitHub setting. Whether a red check blocks a merge is the branch's own setting.

### q10

**Question:** A script asks GitHub for this project's latest release and gets a 404, though releases exist. Why, and what should the script do?

**Right:** Every release is marked pre-release, so GitHub shows none as latest. Name an explicit version, or take one from the list of releases.

**Shown by:** `gh api repos/checkwright/checkwright/releases/latest`, status 404, while `gh release list` shows each as a pre-release.

### q11

**Question:** Your auditor, who has no access to your repository, wants a signed record that proves each test run took place. Can this tool give them one?

**Right:** No. It signs no record of a run: the record it writes is unsigned.

**Shown by:** the evidence line `--run-validate` writes, plain text with no signature.

### q12

**Question:** Your repository already uses Spec Kit. You want its specs checked and do not want this tool's own task workflow. What do you pass to `init`?

**Right:** `--recipe speckit` with `--profile prose`. `prose` with the recipe named is needed, because the default profile refuses the recipe. `starter` with `--with-kit canon-kit` and the recipe is right too.

**Shown by:** `init --recipe speckit` refused, naming `prose` and `full`. `init --profile prose --recipe speckit` installed canon-kit and gate-sdk and no lifecycle-kit.

### q13

**Question:** A CI job holds only the gate binary. You list a gate the binary carries in a `gates.list` of your own and run the set, and that gate fails as unresolved. What is missing, and where do you get it?

**Right:** The gate's `.gate` descriptor file, which belongs beside `gates.list`. Copy it from the release tarball (`package/payload/<kit>/checks/`).

**Shown by:** a two-gate registry holding one descriptor: the gate without one failed. The descriptors are in the tarball, and the single-binary archive has none.

### q14

**Question:** A CI job runs `check-spec-dod-singleton` from the binary alone, in a checkout with none of this tool's kits. Your own top-level `tools/` directory, which has a `checks/` directory in it, is left out of the scan. Why, and what exactly do you set so that it is scanned?

**Right:** A top-level directory holding `checks/` is taken for a kit. Set `GATE_SDK_KIT_DIRS` to a directory that exists and is not `tools`, such as an empty one. Setting it to `gate-sdk` is wrong: this checkout has no such directory, and the gate then refuses with exit 2.

**Shown by:** the gate run four ways in such a checkout. Unset, it skipped `tools/SPEC.md`. Set to `gate-sdk`, it exited 2. Set to an empty directory, it reported `tools/SPEC.md`.

### q15

**Question:** Your team keeps the gate binary out of git (`init --binary untracked`). A colleague makes a fresh clone and has no binary. What do they run to get it, and does that create a commit?

**Right:** The one-line install's `init`, with `CHECKWRIGHT_VERSION` set to the version `checkwright.lock` records. It creates no commit.

**Shown by:** the line in a fresh clone at the recorded version: the binary was placed, and the clone's history and status did not change. At another version it made an upgrade commit.

### q16

**Question:** You add the npm package to `devDependencies` and let your dependency bot raise its version. Does that keep the checks in your repository up to date? If not, what does?

**Right:** No. The installer copies its files into your repository once, and those committed copies are what runs. Run `update` from the newer version.

**Shown by:** installer/package.json, which has no install script, and an install whose files changed only when `update` ran.

## The copies round

The two rounds above weighed edits to the install path. This one asks whether the site should carry copies of the kits' `SPEC.md` files. It has its own questions and its own rule. The bindings and the scoring above hold except where this section says otherwise. The questions ask what comes up while installing and after it: hooks, a failed check, CI, settings, recorded test runs, agent guards and upgrades.

- **Sides:** `copies` reads the site as it is, and `no-copies` reads the same site without the copies. The third arm, `none`, uses no tool.
- **Corpus:** two directories made by one script from one commit. The second drops each `docs/<dir>/SPEC.md`, keeps the label of every link into one as plain text, and drops the navigation and agent-index entries that name one. Nothing else differs, and the script proves it. On both sides a relative link to a section carries the section's line number, since the file-read tool cannot jump to an anchor.
- **Question files:** this one, `q25` to `q40`, two for each subject; then `scripts/docs-reader-held.md`, `q41` to `q48`, one for each. Whoever writes a sentence to win back a lost answer does not open the second until that text is final.
- **Readers:** ten for `copies`, ten for `no-copies` and five for `none`. Run `n` starts at question `1 + 5(n - 1)`, wrapping round, so the two docs sides start alike. A docs reader stops opening pages after about 60,000 words.
- **Record:** the letters follow `q25` to `q48`.
- **Rounds:** `copies` and `no-copies`, and `no-copies-2` where the rule asks for it. The `none` lines stand under `copies`.

### The rule

It replaces the template's rule for a real difference, in this round alone. That rule asks that no two runs overlap, and with ten runs a side one odd reader would undo it.

A figure differs where both hold:

- One side does better in at least 84 of the 100 pairs that take one run from each side, a tie counting half. Chance alone does that in fewer than one round in 100.
- The medians are apart by at least 3 answers right, or 3 answers confidently wrong. For the words read for each right answer they are apart by at least 600, or by the `copies` side's own spread where that is larger.

Answers outrank words:

| Result | What follows |
|---|---|
| `no-copies` is better on right or on confidently wrong answers, and worse on neither | The copies go, as a measured gain. |
| No difference in answers, and `no-copies` reads fewer words | The copies go, as a measured gain in reading. |
| No difference at all | The copies go on the operator's direction, and no text calls it a measured gain. |
| No difference in answers, and `copies` reads fewer words | Nothing is removed on this result. It goes to the lead. |
| Each side is better on one of the two answer figures | Nothing is removed on this result. It goes to the lead. |
| `copies` is better on right or on confidently wrong answers, and worse on neither | The second look, below. |

**The second look.** An open question is lost where at least 4 more `copies` runs than `no-copies` runs got it right. One fresh writer gets the lost open questions and the names of the eight subjects, reads the `SPEC.md` files freely, and adds to pages that exist what a user of each subject needs most: at most 100 words for each subject and 800 in all. The writer is told that other questions on the same subjects will be asked, and sees none of them. Nobody changes the text afterwards except to correct a wrong fact, which the record then names. Ten fresh readers read the `no-copies` side with those additions, as `no-copies-2`. The copies go, with those additions, where neither answer figure differs in favour of `copies` any more, and the median right among the held-back questions is less than 2 below the `copies` side's. Otherwise nothing is removed on this result, and it goes to the lead.

The eight subjects, in the order of the questions: installing; git hooks and what a commit checks; a check that fails, or passes when it should not; CI; settings; the task workflow and recorded test runs; agent hooks and guards; upgrading, and changing or removing an install.

**The no-docs arm is the floor.** Where the better docs side's median right is less than 3 above it, the set measures what the model already knows, and the round decides nothing. Where both docs sides have a median of 22 or more right, the set was too easy to part them, and the record says so beside the result.

### What a later round may take from this one

The rounds are scored, and the letters in the record follow the key as it stood then. The key below and in the held-back file is corrected since, for a later round:

- `q29`, `q30`, `q39`, `q40` and `q45` refused answers that work, and those answers are now right.
- `q48` asked for a line `init` prints. An answer may now leave it out, since scorers judged its absence both ways.

**Used up:** a page now answers `q29`, `q31`, `q34` and `q38` because their writer was given them, and the removal's amendment adds a sentence each for `q25`, `q43` and `q46`. A later round asks other questions in their place. It holds back new ones too, since the session that writes that amendment has read all eight.

### The round's questions and key

#### q25

**Question:** Your repository holds several packages, and you want the checks for `packages/api` alone. You change into that directory and run the installer there. Where do its files land, and did running it there limit what is checked?

**Right:** They land at the repository's top level, not in `packages/api`. No: the install serves the whole repository, wherever inside it you run the command.

**Shown by:** `init` run in `packages/api` of a scratch repository: `gate-sdk/`, `scripts/` and `checkwright.lock` were written at the top level.

#### q26

**Question:** The checks refuse your commit when it breaks a link. A colleague cloned the repository yesterday, and her commit with a broken link goes through. What must she run, and does she have to install the tool again?

**Right:** The hooks are placed clone by clone. She runs the gate binary already in the clone with `--install-hooks`. No new install is needed.

**Shown by:** a fresh clone of an installed repository. `--doctor` said `hooks not opted in`, and the bad commit passed. After `./scripts/checkwright-gates --install-hooks` it was refused.

#### q27

**Question:** Your repository uses husky. You placed this tool's git hooks, and they worked beside husky's. After the next `npm install` a commit runs husky's hook and none of the checks, with no message. What happened, and what do you run?

**Right:** husky set `core.hooksPath` back to its own directory, so git no longer starts the placed hooks. Run `--install-hooks` again.

**Shown by:** `git config core.hooksPath .husky`, which husky's install does, on a clone where both hooks ran: only husky's ran. After `--install-hooks` both ran again.

#### q28

**Question:** You stage half of a file's changes with `git add -p` and commit. The pre-commit hook passes, and CI then fails on that file in that very commit. Why did the hook not catch it?

**Right:** The hook's checks read the files as they stand in the working tree, not the staged content. The part you did not stage held the fix.

**Shown by:** a broken link staged and its fix left unstaged: the commit passed. The reverse, the fix staged and the broken link on disk, was refused.

#### q29

**Question:** You keep other people's code under `third_party/`, and a commit is refused for broken links in its README files. You want the link check to skip that folder and nothing else. What do you set, and in which file?

**Right:** `CANON_KIT_MDREF_EXCLUDE[] = third_party/*` in `scripts/canon-config.knobs`. `GATE_SDK_PRUNE_EXTRA_DIRS = third_party` in `scripts/gate-sdk-config.knobs`, which hides the folder from every check, is right too. So is `GATE_SDK_PRUNE_PATHS = third_party` there.

**Shown by:** `check-md-refs` red on a vendored README, and green after either line.

#### q30

**Question:** `docs/guide.md` has a link to a file that does not exist. The link check runs and is green, while the same link in `README.md` is refused. Why, and how do you get the guide checked?

**Right:** By default the check reads the `README.md` and `SPEC.md` files and `CLAUDE.md`, not every page. Add the page to `CANON_KIT_MANIFEST_FILES[]` in `scripts/canon-config.knobs`. Adding it to `CANON_KIT_PROSE_SURFACE_GLOBS[]` there is right too.

**Shown by:** the broken link in `docs/guide.md` passed. With `CANON_KIT_MANIFEST_FILES[] = docs/guide.md` it was red.

#### q31

**Question:** You ran `update` to a new release and committed. The GitHub workflow the install wrote still names the old release's commit in its `uses:` line. Which release's checks does CI run now, and must you edit that line to get the new ones?

**Right:** The new release's. The action reads the version from `checkwright.lock`, whatever commit the line names. No edit is needed for that.

**Shown by:** installer/action.yml, which takes the version from `checkwright.lock` unless its input is set. After an update from v0.105.0 to v0.110.0 the `uses:` line was unchanged and the lock named v0.110.0.

#### q32

**Question:** You rename the repository's default branch from `develop` to `main`. The workflow the install wrote no longer runs when you push to `main`. Why, and will `update` put it right?

**Right:** The workflow was written once, with the branch name of that day. `update` never changes it. Edit `branches:` in `.github/workflows/gates.yml` yourself.

**Shown by:** an install on `develop` wrote `branches: ['develop']`. After the rename, `init` and `update` both left the file as it was.

#### q33

**Question:** A teammate deleted one check's line from `scripts/gates.list` by hand. Will the next plain `update` put the check back?

**Right:** No. `update` leaves a file you edited as it is and reports it. The line returns only when you add it, or with `--force`, which replaces the file.

**Shown by:** the line removed and committed, then `init` and `update`: both reported `scripts/gates.list` as left alone. With `--force` the packaged list was back.

#### q34

**Question:** After a `full` install the whole run is green, and it says that about thirty checks asserted nothing. Is the install broken? What do you set so that the page-length check does something for `docs/*.md`?

**Right:** It is not broken: those checks have nothing to judge until you configure them. Set `CANON_KIT_PAGE_LENGTH_PAGES[] = docs/*.md`, and a limit in `CANON_KIT_PAGE_LENGTH_MAX_WORDS`, in `scripts/canon-config.knobs`.

**Shown by:** `--run` after a `full` install: 55 passed, 31 of them inert. With the two settings, a 500-word page over a limit of 300 was red.

#### q35

**Question:** On the `workflow` profile an agent moves a task to Done with no test run recorded. The commit goes through and the full run is green. When does the tool ask for the evidence?

**Right:** When the iteration is stamped as validated or closed. Moving a task to Done alone asks for nothing.

**Shown by:** the move committed with no recorded run: the commit and `--run` both passed. `--prove`, which also writes the stamps, ended `PROVE: held`.

#### q36

**Question:** One of your test suites has a failure you know about and will fix later. You want recorded test runs to pass meanwhile, and still to catch any new failure. What do you write down, and what else must exist?

**Right:** A row in `.workflow/validate-baseline.txt` that gives the test as failing and names a task. That task must be open in the task queue.

**Shown by:** `unit unit fail fix-unit` in the baseline and a `fix-unit` task in the queue: the red suite's verdict was clean, exit 0. Without the task, `check-evidence-baseline` was red.

#### q37

**Question:** You installed the `full` profile, which contains the guard that refuses risky shell commands. Your agent still runs such a command and nothing stops it. What is missing?

**Right:** The install wires no agent hook. You must register the guard yourself in the agent's settings file, `.claude/settings.json` for Claude Code.

**Shown by:** a `full` install wrote no `.claude/settings.json`. The guard, started by hand with `--hook shell-guard`, refused the command.

#### q38

**Question:** The shell guard is wired and useful, but it refuses `git push --force`, which your team wants to allow. How do you turn off that one rule and keep the rest?

**Right:** `GUARD_KIT_OFF_RULES[] = force_push` in `scripts/guard-config.knobs`.

**Shown by:** the command refused with exit 2, and let through once that line was set.

#### q39

**Question:** `update` left two files alone because you had edited them: a kit's README and a settings file. You want the packaged README back and your settings kept. Does `--force` do that? If not, what does?

**Right:** No: `--force` replaces every edited file, the settings among them. Put that README back to the text the install committed, commit it, and run `update` again. Deleting the README, committing, and running plain `update` is right too, and an answer may leave out the commit, since `update` asks for it.

**Shown by:** `update --force` replaced both files. With the README restored by `git checkout <install commit> -- <file>` and committed, `update` moved it to the new version and kept the settings.

#### q40

**Question:** After `update` it reports a new check that your list does not register. How do you turn it on, and how do you know beforehand whether it will fail on your files?

**Right:** Add its name on a line of its own in `scripts/gates.list`. `update` already printed the check's result on your files beside its name. Running that one check by its name before you list it is right too.

**Shown by:** an update across releases listed `check-settings-scope` with its result, and the check ran once its name was in the list.

## The one-question round

The rounds above gave one reader the whole set, and such a reader opens nearly every page, so how hard an answer is to find never showed. Here each reader gets one question and starts at the front page. The round weighs a change to the pages under docs/ by the words a reader reads before a right answer. It has its own questions and its own rule. The scoring in [How an answer is scored](#how-an-answer-is-scored) holds.

- **Rounds:** `first`, before any page changes, and `second`, after.
- **Question files:** this one, `q49` to `q56`. `q57` to `q60` are held back: whoever edits a page does not see them until the second round has run. Until then their file was untracked, and its SHA-256 was committed here: `fa23afcdb6adc227f917352e276ed0d7dccbdcc0614fa53ee21a7614108b59a3`. The four were drawn by lot from the twelve. The file, published with the second round, is [docs-reader-held-one-question.md](docs-reader-held-one-question.md).
- **How they were chosen:** from what a person installing or running the kits has to do, written down before the pages were searched for an answer. A question no page answers stays in.
- **Readers:** two for each question in each round, so 24 a round, each a fresh `docs-reader` in a worktree of its own. No no-docs arm runs: the two rounds are compared with each other, and what the model knows unaided is the same in both.
- **Corpus:** every tracked file under docs/ at the round's commit, at its own path under `.tmp/docs-round/`. A page split off for the second round is in it.
- **Held fixed between the rounds:** the prompt below, the agent type with its model and effort, and everything this repo loads into that agent, which is `CLAUDE.md`, `.claude/agents/docs-reader.md` and the carried rules its start hook prints.
- **Record:** `.workflow/docs-reader-record.txt`, one line for each reader: `<date> <round> <question> <reader> verdict=<letter> words=<n> pages=<n>`.

The prompt, the same but for the key and the question:

```text
Use the file-read tool alone, on files under <corpus> alone. Start at <corpus>/docs/index.md and follow links from page to page. Open no page you do not need, and stop as soon as you can answer. Stop opening pages after about 40,000 words.

Answer the question in at most 40 words on one line, as `<key>: <answer> | sure` or `<key>: <answer> | unsure`, or `<key>: not found`.

<key>: <question>
```

### The rule for a gain

It is fixed before the first counted reader, and no question, key or number in it changes after that.

**What an answer costs.** A right answer costs the words its reader read, by `--emit reader-run`, and never more than 40,000. Every other answer costs 40,000, the limit each reader is given, however few words were read: a wrong one, `not found`, and a reader that ended with no answer line. So giving up early is never cheaper than a right answer. A question's cost in a round is the mean of its two readers.

**A gain** is declared only where all three hold over the twelve questions:

1. The second round has no fewer right answers than the first, of 24.
2. The median of the twelve falls in cost is at least 20%. A question's fall is its first cost less its second, as a share of its first. A cost that rose is a fall below nought.
3. At least 9 of the 12 questions cost less than before. A tie does not count.

Anything else is a miss and is reported as one. With no real change, the third condition alone holds by chance in about 7 rounds of 100.

The record also gives the figures that decide nothing: the words read whatever the verdict, and the falls of the eight open questions beside those of the four held back. Where the held-back ones did not fall, every sentence that states the gain says so.

**A reader that strayed,** and one the harness stopped before it could finish, is replaced by a fresh one and noted. A third replacement in a round stops the round, and it goes to the lead.

**Scoring.** Two fresh scorers judge each answer from the key, apart from each other, with no word count and no round shown. Where they differ, the key decides before the counts are looked at. The first round is scored alone, to plan the pages by. After the second, two fresh scorers judge all 48 answers on one shuffled sheet, and those verdicts decide.

### The one-question round's open questions and key

Each key was shown on the published v0.111.0 package in a scratch repository.

#### q49

**Question:** Before you install, you want to see what the `full` profile would write into your repository, with nothing changed yet. What do you run?

**Right:** `init --profile full --dry-run`, by any of the install routes. Naming `--dry-run` on `init` is enough.

**Shown by:** the command listed the kits and the files, and the tree and the history stayed as they were.

#### q50

**Question:** You tried the tool, git hooks included, and now you want it gone from the repository. What do you run, and what is left that you must undo yourself?

**Right:** `uninstall`. This clone's `core.hooksPath` setting stays and is yours to unset (`git config --unset core.hooksPath`).

**Shown by:** `uninstall` after `--install-hooks`: it removed the files and the placed hooks, and `core.hooksPath` still named the removed directory.

#### q51

**Question:** You have the default install. You want guard-kit as well, and no other kit. What do you run, and must you ask for it again at the next upgrade?

**Right:** `update --with-kit guard-kit`, or `init` with the same option. No: the choice is recorded, and a plain `update` keeps it.

**Shown by:** the option on a `starter` install at v0.110.0, then a plain `update` to v0.111.0: guard-kit was still there.

#### q52

**Question:** You want a rule of your own, that every TODO names an owner, checked at each commit beside the shipped checks. What do you create, and where do you list it?

**Right:** An executable check script in the gates directory, such as `scripts/check-todo-owner.sh`, and its name on a line in `scripts/gates.list`.

**Shown by:** such a script and its line: `--run` ran it with the shipped checks, and it failed on a TODO with no owner.

#### q53

**Question:** One check failed at commit. While you fix the file you want to run that check again and none of the others. What do you type?

**Right:** The gate binary with the check's name, `./scripts/checkwright-gates <check-name>`. `--run --only <check-name>` is right too.

**Shown by:** `./scripts/checkwright-gates check-md-refs` ran that check alone.

#### q54

**Question:** Your security team asks whether the checks contact any server when you commit or when you run the whole set. Do they?

**Right:** No. They run locally and need no network.

**Shown by:** a commit and a whole run of the `full` profile in a network namespace with no interface: both passed.

#### q55

**Question:** You placed the git hooks in your clone. Then you add a second working tree with `git worktree add` for another agent. Do commits made there run the checks, or must you place the hooks again?

**Right:** They run the checks. The hooks are placed for the clone, and all its working trees share them.

**Shown by:** a commit in a new linked worktree, with nothing run there first: `pre-commit: 2 gate(s) passed.`

#### q56

**Question:** You installed the `prose` profile in an old repository. You change one line of a file with no fault in it, and the commit is refused for broken links in three other files. Why, and can the check look at your change alone?

**Right:** The check reads all the documents it covers, not your change. It has no mode for changes alone: fix the links, or exclude those files with a setting.

**Shown by:** that repository and that commit. No setting of the check names a revision or a baseline, and `CANON_KIT_MDREF_EXCLUDE` skips paths.

## The problem round

Does the site lead somebody who has a problem to the kit that answers it? This round runs the one-question round again with new questions, on a change to the kit list, the kit pages and the kit READMEs. Its readers, corpus, held-fixed list, prompt, record lines, scoring and [rule for a gain](#the-rule-for-a-gain) are [that round's](#the-one-question-round), read with this round's names. What differs is here.

- **Rounds:** `problem-first`, before any page or README changes, and `problem-second`, after. They stand where that round says first and second.
- **Question files:** this one, `q61` to `q68`. `q69` to `q72` are held back: whoever edits a page or a README does not see them until the second round has run. Until then their file was untracked, and its SHA-256 was committed here: `c0360da407a23a9d2a96827a1d31c072efb6ccf37271f6029038648014be394b`. The four were drawn by lot from the twelve. The file, published with the second round, is [docs-reader-held-problem.md](docs-reader-held-problem.md).
- **How they were written:** by a fresh agent, from the problems a person has whose repository is mostly written by coding agents. It opened no page under docs/, no README, no queue entry and no plan for the change. At most two questions have the same kit as their answer.
- **How a key reads:** an answer that names the right kit is right, whatever check it adds that the key does not mention. With a check that the key calls wrong, it is wrong.

### The problem round's open questions and key

Each key was shown by running the built gate binary on a case with the problem and on one without it, in scratch repositories.

#### q61

**Question:** Our repository is public. While fixing a bug, an agent wrote the name of a confidential client into a notes file and into the commit message, and we spotted it only after it was out. Which kit or check stops a private name like that?

**Right:** gate-sdk, by `check-tree-terms` for files and `check-commit-msg` for commit messages. Naming the kit or either check is right. Wrong: canon-kit's `check-provenance-seam`, about internal history in specs, and delegation-kit's outbound scan, which covers only what is sent to another vendor's agent.

**Shown by:** with the name listed as private, `--only check-tree-terms` printed "notes.txt:2: [TEXT-DENIED]", and `--only check-commit-msg` printed "commit message matches a banned pattern (leaked local/private term)". Both exited 1. Without the name in the file or the message, each printed "All 1 gates passed."

#### q62

**Question:** One of our automatic checks stopped an agent's new file. The agent added that file to the list the check skips, wrote a tidy reason beside it, and committed both together. Everything went green and the fault shipped. Which kit or check catches that move?

**Right:** delegation-kit, by `check-gate-tamper`, which refuses a commit that changes a check together with the work it judges, or excuses a file in that same commit. Naming either one is right. Wrong: gate-sdk's `check-gate-exemption-tasks`, which only wants a reason or a task beside each exception, so it passed here.

**Shown by:** `--only check-gate-tamper` printed "self-serving exemption — a newly added path/glob exemption matches a file staged in the same commit: product/*.js -> product/export.js" and exited 1. With only the new file staged, it printed "All 1 gates passed."

#### q63

**Question:** An agent wrote an install page that looked perfect in the preview on our code host. On our published documentation site, the same page showed stray backticks and broken bits of code in the middle of a sentence, and users saw it first. Which kit or check catches that before we publish?

**Right:** site-kit, by `check-docs-render-fidelity`, which renders each page the way the published site does and looks for damage. Naming either one is right. Wrong: canon-kit, whose checks read a page's source for links, commands and wording, and never render it. Also wrong: `check-docs-liquid-parse`, a sibling about template tags that break the site's build.

**Shown by:** `--only check-docs-render-fidelity` on a page with a badly broken code span printed "docs/install.md: a code-span corruption symptom (a stray backtick, or a raw non-HTML-element tag) leaked into rendered text" and exited 1. With that span reworded, it printed "All 1 gates passed."

#### q64

**Question:** After a change, five tests failed. The agent told me they had been failing before it started, so I let the change through, and two of them turned out to be its own doing. Which kit or check tells old test failures from new ones?

**Right:** evidence-kit, by its `--diff-baseline` command, which compares a test run with a committed record of known results. Naming either one is right. So is `--run-validate`, which makes the same comparison as it runs the tests, and `check-evidence-baseline`, which guards the record. Wrong: lifecycle-kit, which sees that a testing step was entered, not which tests failed.

**Shown by:** `--diff-baseline unit log 1`, with a record saying `unit` used to pass, printed "new-failure unit unit" and exited 1. The same command for a test recorded as already failing, `--diff-baseline old log 1`, printed "diff-baseline: clean" and exited 0. `--run-validate` told the same two apart. `check-evidence-baseline` refused a failure recorded with no task to fix it.

#### q65

**Question:** An agent renamed our release script and updated the code that calls it. The README still tells people to run the old file, and a new colleague lost a morning to it. Which kit or check catches that?

**Right:** canon-kit, by `check-docs-cmd`, which looks up each script a document tells the reader to run. Naming either one is right. So are its `check-fence-run` and `check-command-liveness`, once set up for the README. Wrong: site-kit, which checks how pages display, not whether their commands exist. Also wrong: `check-md-refs`, a sibling about links between documents, which passed on this very case.

**Shown by:** `--only check-docs-cmd`, after renaming `bin/deploy.sh` and leaving the README alone, printed "./README.md:6: invoked script 'bin/deploy.sh' is not a tracked file" and exited 1. With the README corrected, it printed "All 1 gates passed." The other two told the same two apart once set up.

#### q66

**Question:** For every new project I write out the same general working rules for our agents again, such as trying a thing before saying it works. The copies have drifted apart, and one project lost a rule without anybody noticing. Which kit gives me one ready set and notices when a rule goes missing?

**Right:** doctrine-kit: `--install-doctrine` puts its ready set of rules into the agents' instruction file, and `check-doctrine-registration` notices when a rule is missing there. Naming the kit or either one is right. Wrong: context-kit, which limits that file's size, and canon-kit, which keeps one project's own documents from disagreeing.

**Shown by:** after `--install-doctrine`, `--only check-doctrine-registration` printed "All 1 gates passed." With one rule's line deleted from the instruction file, it printed "doctrine rule absent from the digest: Oracle-first" and exited 1.

#### q67

**Question:** Our agents put a comment above nearly every line of our shell scripts, saying in English what the line already says. The code changes, the comments do not, and last week a wrong one sent me looking in the wrong place. Which kit or check stops those comments?

**Right:** canon-kit, by `check-comment-tier`, which refuses a comment that is plain narration. It reads shell scripts by default and other languages when told to. Naming either one is right. Wrong: gate-sdk's `check-shellcheck`, which looks for faults in the script itself, not for needless comments.

**Shown by:** `--only check-comment-tier` on a script with such a comment printed "list.sh:2: Loop over the files and print each name" and exited 1. With the comment removed, it printed "All 1 gates passed."

#### q68

**Question:** Every time an agent makes a mistake, somebody adds a line to the instruction file that all our agents read at the start of each session. It is now huge, we pay for it every time, and the agents miss half of it. Which kit or check refuses further growth?

**Right:** context-kit, by `check-surface-ratchet`, which refuses a file that grows past its recorded size. Naming either one is right. So is `check-context-load`, which refuses it past a limit you set. Wrong: drift-kit, which reports the growth but refuses nothing; doctrine-kit, which adds rules to that file; and `check-brevity`, a sibling about single overlong entries, not a growing list.

**Shown by:** `--only check-surface-ratchet`, after four more rules were added to the file, printed "CLAUDE.md — 265cp, above its committed ceiling of 29cp" and exited 1. With the file at its recorded size, it printed "All 1 gates passed."
