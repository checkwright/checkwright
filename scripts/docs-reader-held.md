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
