# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2027-01-02 scope — Which files read or name the unregistered declaration, its report arm or its helpers
- corpus: canon-kit/smoke/install.sh context-kit/smoke/install.sh docs/gate-sdk/README.md docs/llms-full.txt docs/projection-fan-outs.md docs/running-checks.md docs/upgrade.md evidence-kit/SPEC.md evidence-kit/smoke/install.sh gate-sdk/README.md gate-sdk/SPEC.md gate-sdk/gate-tests/check-gate-substrate-parity.test.sh gate-sdk/gate-tests/check-gate-substrate-parity/bad/expect.txt gate-sdk/gate-tests/check-gate-substrate-parity/bad/scripts/gates.list gate-sdk/gate-tests/unregistered-report.test.sh gate-sdk/smoke/install.sh installer/SPEC.md lifecycle-kit/SPEC.md lifecycle-kit/smoke/install.sh lifecycle-kit/templates/audit/gate-retirement.md lifecycle-kit/templates/upgrade.md native/src/emit/feature_roster.rs native/src/emit/installer_smoke/new_gate.rs native/src/emit/mod.rs native/src/emit/unregistered_report.rs native/src/gates/gate_budget.rs native/src/gates/gate_substrate_parity.rs native/src/installer/init.rs native/src/registry.rs native/src/runner.rs native/tests/installer_commit.rs scripts/gates.list
- oracle: git grep -l -E 'unregistered-report|# unregistered:|UNREGISTERED_READERS|unregistered_declarations|registration_parity|declare_new|reads_declarations' -- ':!docs/posts' ':!TASK-QUEUE.md' ':!.workflow'
- rev: 46f7c8710bada8708ee44efeb0426e490306b65f
- finding: The corpus is the whole list. Assertion J in gate_substrate_parity.rs shares registration_parity and unregistered_declarations with assertion I and reads the declarations in the gate-sdk, canon-kit, context-kit, evidence-kit and lifecycle-kit smoke scripts, so those stay. The reverse finding, a registered name no subcommand answers, sits in the same function and stays. installer_smoke/new_gate.rs and installer_commit.rs assert the line init writes and change with it. gate_budget.rs only uses the line as a comment in a test. docs/llms-full.txt and docs/gate-sdk/README.md are generated.
- inferred: none

## 2027-01-02 scope — What would an untouched project hit if a content check joined the starter profile
- corpus: none
- oracle: none
- rev: 46f7c8710bada8708ee44efeb0426e490306b65f
- finding: Run 2027-01-02 on shallow clones of 16 public repositories, each installed from a package of this tree. Seeded pattern list: home path in 10 trees, the two claude hosts in 0, the session-id trailer in 1, and all patterns together red on 13 of the first 15. Over 1000 commit messages each of 6 histories: claude hosts 0, home path 6, session-id trailer 3, account 2. ShellCheck at warning reds 7 of 11 trees with shell. Scripts without the executable bit in 7 of 11, a shebang on at least one in 4. check-pipe-membership exits 3 on 1. The prose profile passes all 40 checks on 9 of 16; check-md-refs reds the other 6 and a real unclosed fence 1.
- inferred: That the sample stands for a new user's project; it is well-kept open source, sixteen trees.

## 2027-01-02 spec — Which shipped gates read vendored files through a listing filter, and does leaving those files out blind a gate whose subject they are?
- corpus: native/src/walk.rs native/src/gates native/src/emit/mod.rs
- oracle: git grep -n 'path_pruned\|pruned_under\|tracked_shell_tree\|tracked_suites' -- native/src
- rev: c8e25fbbaaaf90944c7483082c612b0606500f7f
- finding: No gate goes blind. 167 shipped gates run on a full install with and without the recorded kit files and the binary pruned by path: no exit code differed, output differed in check-leftover-files, check-path-dialect, check-pipe-membership and check-tree-terms, and six planted faults in vendored files red alike. check-shellcheck and check-psscriptanalyzer glob their targets and are not reached; check-marked-block-fresh, check-member-command and check-door-binding refuse a configured path that the filter empties.
- inferred: the gates with no corpus configured on the test install were read and not run

## 2027-01-02 align — Which shipped gates still open vendored files by a walk or a direct path, outside the listing filters?
- corpus: native/src/walk.rs native/src/gates
- oracle: git grep -n 'find_pruned\|find_matching\|glob_files' -- native/src/gates
- rev: 24e4ea04355531280a9cd0af3bf0e1b3a738b11d
- finding: Run 2027-01-02 on a full-profile install packed from this tree, every shipped gate registered, file opens traced per gate. Before any change, vendored files are opened by walk or direct path in check-assertion-strength, check-test-hermetic (both walk kit roots), check-action-gh-repo, -run-path, -run-shell, -permissions, -pinning (vendored workflow templates), check-knob-default-coupling, check-front-end-fail-open, check-readme-roster, check-close-surfaces, check-doctrine-registration, check-template-registry-parity and check-docs-cmd. A set carried by the listing filters alone does not reach these.
- inferred: the traced opens were not each read as judging content or only resolving a reference; gates with no corpus configured on the install opened nothing
