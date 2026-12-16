# SPEC amendment — Intel macOS leaves the published targets, refused by name

The queue entry `intel-macos-target-retire` retires `x86_64-apple-darwin` as a published target. The retirement itself is a recorded lead decision of 2026-12-16, on a call the operator delegated. What this amendment settles is how the refusal names the host and the last release that carried the target.

**The last carrying release has one home, the payload's own roster (stage decision, not a ruling).** `native/targets.list` drops its live line and gains one machine-read comment, `# retired: x86_64-apple-darwin 0.88.0`. The packer copies the roster verbatim into the payload, so both bootstraps read the fact there and neither carries a version literal.

- A third state in the platforms table was refused. A row is a support claim, and every reader of the table derives a build or a leg from it. A retired row would need an exemption in each.
- A literal in each bootstrap was refused. It is one fact spelled twice, in two languages, and nothing would hold it true.
- Dropping the host from the detectors was refused. The host would map to nothing, and the refusal could not tell a retired system from one never supported.

**Every present reader of the roster already drops `#` lines**, read at each site: `registry::members`, `rostered` in the POSIX bootstrap, `Get-Roster` in the PowerShell one, and `init`'s whole-line comparison. So the new line changes no reader's live set, and an older bootstrap reading a newer roster refuses as it does today.

**The literal is true only if the removal ships in the release after v0.88.0**, so delta 3 holds it to the pinned release until that release is out.

## What changes

### (1) The roster records a retired target {design-bearing} {user-facing: the 2026-12-16 lead decision, delegated by the operator, to retire the target and refuse the host by name}

gate-sdk/SPEC.md §Consumer payload's paragraph **The target roster is the surface that asserts platform support** gains after its first sentence (**Not yet applied**):

> One comment form in it is read: `# retired: <triple> <version>` records a target the project published once and no longer does, with the last release that carried it. It is no support claim, so no build leg and no packed artifact derives from it. A triple is live or retired, never both. The installer reads the line to refuse such a host by name.

The same section's paragraph **The installer needs the roster** re-phrases its two cases as three, the added one being *this platform was committed to once*, a refusal whose remedy is the last release that carried it.

`native/targets.list` replaces its live `x86_64-apple-darwin` line with `# retired: x86_64-apple-darwin 0.88.0`. Its header states the form in one line and points at that section.

### (2) Both bootstraps refuse a retired host by name {design-bearing} {user-facing: the 2026-12-16 lead decision, as delta 1}

`target_of_host` and `Get-HostTarget` keep their Intel arms, so the host is still detected. `select_artifact` and `Select-Artifact` look the preferred triple up among the roster's `# retired:` lines where neither candidate is rostered, before the unrostered refusal. A hit refuses at exit 2, the same text in both halves:

- **message:** `this host, detected as <os>/<arch>, maps to <triple>, which this release no longer publishes; <version> was the last release that carried it`
- **help:** `install that release instead: set CHECKWRIGHT_VERSION to <version> for the one-line install, or run npx checkwright@<version>. It stays available and gets no further update.`

A payload with no `artifact/` directory holds no roster, so it refuses as unrostered, as today.

installer/SPEC.md §Hosts refused at the bootstrap counts four hosts, three met at selection, and gains the bullet (**Not yet applied**):

> - **A host whose target was retired is refused**, naming the triple and the last release that carried it. Unlike an unrostered host it has an adopter action, installing that release.

§Selection's table gains the row (**Not yet applied**):

> | none in the roster, the preferred one on a `# retired:` line | — | **refuse**: this platform is no longer published; the remedy names the last release that carried it |

Its counts re-phrase with the row: five outcomes, *the five stay told apart*, *both bootstraps owe all five rows*. The paragraph **Every row of the selection table runs under an oracle** names delta 4's case for it.

§Parity between the two bootstraps' comparison table re-counts the same outcomes (**Not yet applied**). Its step 3 row reads *which of the five outcomes each half reached*, and its cells gain the retired host: *unrostered vs. retired vs. verify vs. broken payload vs. does not run*. The paragraph after the table says that four of the five outcomes refuse and that an adopter is owed four answers, the fourth being a platform that was published once, which they meet by installing the last release that carried it.

The PowerShell half's roster reader returns live lines alone and drops every comment, so its retired lookup is a second reader over the same file, and the retired line's two fields are read there as in the shell half. The shell half's whole-line `rostered` test already drops a comment, so a `# retired:` line is never mistaken for a triple.

§Platform resolution's paragraph **Each half's mapped triple set is machine-read** re-phrases its second-copy sentence (**Not yet applied**):

> The `case` and `switch` arms own the triples, and a roster comment beside them listing what they map would be a second copy, the drift `check-install-platforms` exists to catch. A retired triple's arm stays, so the host can be named; the roster's `# retired:` line owns only the release that last carried it.

§update gains after **Most of what you see comes from `init` and says so** (**Not yet applied**):

> **On a host whose target was retired, `update` refuses before it starts.** Every route to a newer release passes the bootstrap, which refuses at selection (§Selection) with nothing written, so the installed release and its checks keep working. **Honest limit:** the update notice of that installed release still names the newer version and the command, since it compares versions and reads no roster. A tree that another host has upgraded is past the remedy too, since installing the older release over it is a stale downgrade.

### (3) The platforms gate reads the retired line {design-bearing}

`native/src/gates/install_platforms.rs` parses the roster's `# retired:` lines. `registry::members` and `roster_triples` stay as they are. Four findings join:

- a `# retired:` line that is not exactly a triple and a bare `X.Y.Z` version, or a triple retired twice;
- a retired triple that is also a live roster line, or that a platforms-table row declares;
- a retired triple a detector does not emit. Arm E's equality becomes each detector's emitted set against the declared set joined with the retired one;
- a retired triple the **pinned** release's roster still carries as a live line, whose stated version is not the pinned one. The arm reads the roster arm G already reads at the pinned tag. It is dormant where the tag does not resolve or that roster no longer carries the triple.

The last finding reds on any disposition, since correcting the version needs no release. The clean line states the retired count. The help text's equality sentence covers the retired set.

docs/install-parity-contracts.md's platforms paragraph re-phrases (**Not yet applied**): the state sentence stays *two states and no third*, and the absent sentence gains that a platform published once is absent too, its roster line naming the last release that carried it. Each detector's emitted set is held equal to the declared set joined with the retired one. `bad/` gains a line per finding, and `good/` a retired triple both detectors emit. The fixture detectors and tables otherwise keep their triples, which are sample data; the unit test whose comment line spells the triple keeps it, being a comment the live reader must still drop.

### (4) The installer smoke runs the retired refusal {mechanical}

`native/src/emit/installer_smoke/artifact.rs` gains a case after the undeclared one. It writes a roster of one foreign triple and `# retired: <host triple> <version>`, with a version the case chooses. It asserts exit 2, the detected shape, the triple, the version and `CHECKWRIGHT_VERSION` in the remedy, the absence of the no-adopter-action text, and nothing written. The case runs on every install-smoke leg and against both bootstraps. The closing line's *two of the three selection refusals* re-counts. installer/SPEC.md §The consumer smoke's artifact-arm paragraph names the case.

### (5) The target leaves the runners, the workflow and the docs' leg prose {mechanical}

- `native/runners.list` drops its `x86_64-apple-darwin` line. Its header re-phrases on one darwin line: the class sentence, the attested-path sentence, the label paragraph without its Intel labels and *both macOS lines*.
- `.github/workflows/platform-legs.yml` drops the `install-smoke-sh-macos-intel` job whole and the `Darwin/x86_64` arm of `crate-tests-unix`'s pinned shellcheck step. The producer and crate-test matrices derive from the platforms table, so delta 6's row is their edit.
- installer/SPEC.md §Requirements' *The macOS remedy* bullet drops its last sentence. §The consumer smoke's **Probe steps report and never fail** drops its Intel clause, and **A remedy step runs the page's block verbatim** drops its Intel sentence.
- docs/install-block-contracts.md drops the sentence that names the Intel leg.
- docs/install-parity-contracts.md names the per-triple legs without an Intel member, and its worked instances of a one-edit flip keep the Windows triple alone.

The edit to either list owes `bash gate-sdk/bin/build-native.sh`, both being under the crate root.

### (6) The requirements page drops the row {mechanical} {user-facing: the 2026-12-16 lead decision, as delta 1}

`docs/requirements.md` drops the *macOS on Intel* row. Its status paragraph's *On any other system `init` refuses* gains (**Not yet applied**):

> Where an earlier release supported your system, the refusal names the last one that did and how to install it.

No version appears on the page: the roster owns it. The page serves this text from the push, while the one-line install still pins the last carrying release until the next pin, so an Intel host meets a working install in that window and never a false refusal.

### (7) The release declaration {mechanical} {user-facing: the 2026-12-16 lead decision, as delta 1}

`.workflow/release-declarations.md` gains an entry under the behavior role with its `Problem:` and `Probe:` clauses: an Intel Mac is refused by this release's bootstrap, stays on the release it has, and installs that release by the remedy delta 2 prints. The probe is the host's own `uname -s` and `uname -m` reading `Darwin` and `x86_64`. The Platforms section is derived at composition and is not declared.

## Producers and consumers

- **Producers:** `native/targets.list`, the retired line; `--pack-installer`, its copy in the payload. Any host whose `uname` reads `Darwin`/`x86_64` reaches the refusal.
- **Consumers:** both bootstraps' selection; `check-install-platforms`; the installer smoke, over a roster it writes. The line's two fields each have a named reader: the triple in the lookup, the version in the message and in delta 3's hold.
- **Red on narrowing:** the platforms table and the roster each lose a member. `check-install-platforms` reds where one moves without the other, or where a detector drops the arm. The workflow's per-triple legs index the roster step's output by triple, so the Intel job would otherwise be skipped for good on an absent key; it goes in the same commit.
- **Every declared family keeps a prerequisite:** the macOS family stays declared by its arm64 row, so the prerequisites table moves nowhere.
- **Release surface:** the derived Platforms section and delta 7's entry.

## Existing sections updated

The roster is from `git grep -n -E "x86_64-apple-darwin|macos-intel|macos-15-intel|macos-26-intel|Intel"` over the tracked tree outside `docs/posts`, `docs/evidence-data.md` and the generated mirrors, and from `git grep -n "targets.list"` for the roster's readers.

- `gate-sdk/SPEC.md` §Consumer payload — delta 1.
- `native/targets.list` — delta 1.
- `installer/bin/checkwright.sh` — delta 2.
- `installer/bin/checkwright.ps1` — delta 2.
- `installer/SPEC.md` §Hosts refused at the bootstrap, §Platform resolution, §Selection, §Parity between the two bootstraps and §update — delta 2.
- `installer/SPEC.md` §Requirements — delta 5.
- `installer/SPEC.md` §The consumer smoke — deltas 4 and 5.
- `native/src/gates/install_platforms.rs` — delta 3.
- `scripts/gate-tests/check-install-platforms/` — delta 3.
- `docs/install-parity-contracts.md` — deltas 3 and 5.
- `native/src/emit/installer_smoke/artifact.rs` — delta 4.
- `native/runners.list` — delta 5.
- `.github/workflows/platform-legs.yml` — delta 5.
- `docs/install-block-contracts.md` — delta 5.
- `docs/requirements.md` — delta 6.
- `.workflow/release-declarations.md` — delta 7.
- `docs/gate-sdk/SPEC.md` — delta 1, by regenerating the mirror.
- `docs/installer/SPEC.md` — deltas 2, 4 and 5, by regenerating the mirror.
- `docs/llms-full.txt` — all deltas, by regenerating it.
- `TASK-QUEUE.md` — delta 5: `crate-tests-intel-floor` and `intel-smoke-timeout` name the removed leg until they close with this entry.

## Retired spellings

- `install-smoke-sh-macos-intel` — the Intel install-smoke job (delta 5)
- `macos-15-intel` — the Intel runner label (delta 5)
- `macos-26-intel` — the second Intel runner label, named in prose alone (delta 5)

## Definition of Done

- [ ] gate-sdk/SPEC.md §Consumer payload and the installer/SPEC.md sections above carry the text as one document, and every **Not yet applied** marker here is gone.
- [ ] Both bootstraps refuse a retired host with delta 2's text, and the smoke's new case passes on this host for the POSIX half.
- [ ] `check-install-platforms` holds the retired line with a `bad/` line per finding, and is clean on this tree.
- [ ] No `x86_64-apple-darwin` row, live roster line, runner line or job is left, and the binary is rebuilt after the list edits.
- [ ] `crate-tests-intel-floor` and `intel-smoke-timeout` close with this entry, their subject gone.
- [ ] Battery and suites — the full battery green, the gate-sdk fixture suite and `--installer-smoke` run.
- [ ] The mid-iteration push is green on its binding runs, and its `install-smoke-pwsh-windows` leg ran the new case against the PowerShell half. The entry is pushed with `[spec: installer/SPEC.md]` and moves to Done at a stage before the drain stage once that run is read.
