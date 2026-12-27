# SEALED until the second round of the one-question docs measure has run.
# If you edit, or will edit, any page under docs/ in this iteration: stop reading here.
#
#
#
#
#
#
#
#
#
#
#
#

# The one-question round: the held-back questions and key

The rule, the prompt and the scoring are scripts/docs-reader-questions.md §The one-question round.

#### q57

**Question:** A new release is out. Before you upgrade, you want to know whether its checks would fail on your repository, with nothing changed there. What do you run?

**Right:** The new release's `impact`, such as `npx checkwright@latest impact`. Running the release you already have is wrong, since `impact` previews the package it sits in.

**Shown by:** `impact` from the v0.111.0 package in a v0.110.0 install: it ended `IMPACT: 0 red-until-fixed, 5 silent`, and the tree was unchanged.

#### q58

**Question:** You upgraded this morning, and the new release causes you trouble. How do you go back to the release you had?

**Right:** Revert the commit the upgrade made, with git. Running the old release's `update --force` is right too; without `--force` it refuses.

**Shown by:** `git revert` of the upgrade commit: `diff` was clean and `--doctor` named the old release. The old package's plain `update` refused a silent downgrade.

#### q59

**Question:** Your tests run with `make test`. You have the `full` install and want the tool to run them and record the result as evidence. What do you set, in which file, and what do you run?

**Right:** In `scripts/evidence-config.knobs`, a suite's name in `EVIDENCE_KIT_SUITES[]` and its command in `EVIDENCE_KIT_RUN_<suite>`. Then the gate binary with `--run-validate`. An answer may leave out the baseline line and the iteration's name.

**Shown by:** those two settings, the baseline line and an iteration's name: `--run-validate` ended `unit -> clean` and wrote the evidence line.

#### q60

**Question:** Your agent commits with `git commit --no-verify`, which skips every check. The shell guard is wired. Does it refuse that command as shipped, and if not, how do you make it?

**Right:** No, it lets the command through. Add a rule of your own, by the command `GUARD_KIT_CONSUMER_RULES_CMD` names. A deny rule in the agent's own permission settings is right too.

**Shown by:** `--guard-verdict` on the command in a `full` install: `fallthrough`. With a consumer rule that names `--no-verify` it was `block`.

nonce:
79c6b4339406eca09d993592