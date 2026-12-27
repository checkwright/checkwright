# The docs reader measure: the held-back questions

Stop here if you are editing a page under test: these questions show whether the pages were fitted to the open ones, and they do that only while you have not read them. Read them once the edited pages are committed.

The bindings and the scoring rules are [scripts/docs-reader-questions.md](docs-reader-questions.md)'s, and they hold here.

## Questions and key

### q17

**Question:** On Windows, `npx checkwright init` fails because `sh` cannot be found. Why does it need `sh`, and what is the way past?

**Right:** The npm package's command is a shell script. Put Git for Windows' `usr\bin` on your `PATH`, which the install page's PowerShell block does. Using the PowerShell one-line install in place of `npx` is right too.

**Shown by:** installer/package.json, whose `checkwright` command is `bin/checkwright.sh`, and that file's first line.

### q18

**Question:** You want your own version of one of the shipped checks to run in place of the original, and to survive upgrades. Where do you put it?

**Right:** In your gates directory (`scripts/` by default), as a file with the shipped check's name. An upgrade does not overwrite it.

**Shown by:** `scripts/check-graph.sh` written over an installed gate of that name: `--run` ran it, and it still did after `update`.

### q19

**Question:** Your CI image is Alpine Linux, which has no glibc. Does the install work there, and do you have to pass anything for it?

**Right:** Yes, and nothing: `init` takes the static binary where the glibc one does not run.

**Shown by:** the one line in an Alpine container: the install, its battery and `--doctor`, which named the musl binary.

### q20

**Question:** You installed by hand from a scratch directory that you have since deleted. You no longer know which version it was. How do you uninstall?

**Right:** Run `uninstall` from any release: the one-line install with `uninstall` as its argument, or a fresh download. The version need not match.

**Shown by:** an install made by one release and removed by another's `uninstall`, in one commit.

### q21

**Question:** You installed before the repository had a remote. It is on GitHub now, and there is still no CI workflow for the checks. Why, and how do you get it without writing it yourself?

**Right:** The installer adds the workflow only where the repository has a GitHub remote when it runs. Run `init` or `update` again.

**Shown by:** an install with no remote wrote no workflow and said so. `update`, after a GitHub remote was added, wrote `.github/workflows/gates.yml`.

### q22

**Question:** A project you contribute to will not adopt this tool, so you install it for your own clone alone. Can it refuse your agent's commit when a task is marked done with no recorded test run?

**Right:** No. A personal install takes only `starter` or `prose`, and the check on done claims needs `workflow`, which a personal install refuses because that profile commits its own record.

**Shown by:** `init --personal --profile workflow`, refused at exit 2 naming `starter` and `prose`. `--prove` on a personal install ended `PROVE: not held`.

### q23

**Question:** Your host and your CI container run different builds of the gate binary, one for glibc and one static, so their checksums differ. After an upgrade, how do you tell that both came from the same release source?

**Right:** Run `--source-stamp` on each binary and compare the two lines, which must be equal.

**Shown by:** the glibc and the static binary of one release: different SHA-256 digests, the same stamp.

### q24

**Question:** Your repository's own pre-commit hook rejects the commit that `init` makes. What state does that leave you in, and what do you do next?

**Right:** The vendored files stay staged and uncommitted. Make the hook let the new kit directories pass, then commit the staged files. Running `init` again first is wrong: it refuses, because the worktree is no longer clean.

**Shown by:** an install under a hook that always refuses: every file staged and no commit. A second `init` refused with `the worktree is not clean`.

## The copies round's questions and key

[The copies round](docs-reader-questions.md#the-copies-round) says who may not open these, and until when. `q43` and `q46` are used up, and a later round asks others.

### q41

**Question:** Your build servers cannot reach GitHub or npm. How do you install on one of them?

**Right:** Download the release tarball on another machine and carry it over. Unpack it outside the repository, and run `init` from the unpacked package at the repository root. It needs no network.

**Shown by:** `sh <unpacked>/package/bin/checkwright.sh init` with networking cut off installed in full.

### q42

**Question:** You add a customer's name to `scripts/msg-patterns.list` so that no commit message can carry it. A message with that name still goes through. What is missing?

**Right:** No check that reads the list is registered. Add `check-commit-msg` to `scripts/gates.list`, or install it with `--with-gate check-commit-msg`.

**Shown by:** the word in the list and a message holding it: the commit passed. With the check registered it was refused.

### q43

**Question:** Each failed check prints a link to a public website. Your company wants no such outside link in its logs. Which setting does the link come from, and what is printed once you empty it?

**Right:** `GATE_SDK_SPEC_BASE_URL` in `scripts/gate-sdk-config.knobs`. The check then prints the document's name and section, with no web address.

**Shown by:** the setting emptied: the red printed `spec: canon-kit/SPEC.md §check-md-refs`.

### q44

**Question:** Your repository is on GitLab. After the install there is no CI job. Why, and what does the job you write have to run?

**Right:** The install writes a workflow for GitHub alone. The job runs the whole set of checks in the checkout: the gate binary with `--run`.

**Shown by:** `init` with a gitlab.com remote wrote no workflow. `./scripts/checkwright-gates --run` ran every registered check.

### q45

**Question:** One developer needs another value for one of a kit's settings on her machine. The team's committed settings must not change. Where does she put it?

**Right:** In `scripts/<kit>-config.local.knobs`, beside the kit's committed settings file. She keeps it out of git. Exporting the setting as an environment variable on her machine is right too.

**Shown by:** a value in the guard kit's local file took effect over the committed one.

### q46

**Question:** Your test suite takes forty minutes. You record a clean run and then commit a change to `README.md` alone. Must the suite run again before the work counts as tested? If you want it not to, what do you set?

**Right:** By default it runs again. Name the suite in `EVIDENCE_KIT_REUSE_SUITES[]`, and list the paths that do not matter, `README.md` among them, in `EVIDENCE_KIT_REUSE_IGNORE[]`. The ignored paths must also hold `.workflow`, and an answer may leave that out.

**Shown by:** `--run-validate` twice with no setting ran the suite twice. With both settings, a commit to `README.md` reused the result, and a commit to code did not.

### q47

**Question:** You wired the guard that holds back new agents when your usage limit is near. It has no usage reading at all. Does it stop agents from starting, and what must you give it?

**Right:** No: it reports that the reading is stale and lets them start. It needs something that writes the usage snapshot: the binary's `--statusline` as the harness status line, or `--usage-poll`. Naming either is enough.

**Shown by:** `--hook agent-budget-guard` with no snapshot: exit 0 and a `STALE` line.

### q48

**Question:** You move an install from `full` to the smaller `workflow` profile. Do the kits you no longer use leave your repository, along with their settings files?

**Right:** No. They stay on disk, unregistered, and you remove them yourself. `init` prints the `git rm` line for it, and an answer may leave that out.

**Shown by:** the move on a scratch repository: eight kit directories and their settings files remained, and the smaller set of checks passed.
