# The docs reader measure: this repo's bindings and open questions

The method is [drift-kit/templates/docs-reader.md](../drift-kit/templates/docs-reader.md). Nothing below changes once a round has started. A key found wrong drops its question from every round, and the record says so.

## Bindings

- **Pages under test:** docs/index.md, docs/install.md, docs/requirements.md, docs/manual-install.md, docs/maintenance.md, docs/choosing.md, docs/binary-only.md, installer/README.md.
- **Start pages:** docs/index.md, installer/README.md.
- **Corpus:** the tracked files under docs/, and installer/README.md, at their own paths under `.tmp/docs-reader/`.
- **Question files:** this one, `q01` to `q16`, two for each page in the order above; then the held-back `scripts/docs-reader-held.md`, `q17` to `q24`, one for each page in the same order. Whoever edits a page under test does not open the second until the edited pages are committed.
- **Agent class:** `mechanical`.
- **Record:** `.workflow/docs-reader-record.txt`, its letters in the order `q01` to `q24`.
- **Rounds:** `baseline`, `rewrite`.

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
