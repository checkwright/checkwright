# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2027-01-01 scope — Does each candidate's premise still hold on this tree?
- corpus: native/src/guard/untrusted.rs native/src/guard/prior_art.rs native/src/sessions.rs native/src/emit/manual_ops.rs native/src/hook/mod.rs
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: d437e1a638b8937bd3928bf6f58e73343e7d6b2a
- finding: All seven hold. The path reader folds no /c drive and asks the word in one spelling; manual-ops reports 0 calls for an existing file at exit 0; the census counts a copied pair twice; the human origin mark is on real user records and on queued_command attachments, and no reader takes it; registration needs the binary as the first command word.
- inferred: The drive and mount spellings were read from source and not run on Windows; the hook registration behind cd was read from the grammar and not run.

## 2027-01-01 spec — Which record mark says a person typed a turn, and how do two top-level sessions share a message id?
- corpus: native/src/hook/binding.rs native/src/sessions.rs native/src/emit/stage_economics.rs
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: 03b6073fc6d92a07c35c7781efc2df06b1f525dd
- finding: A user record carries origin.kind: human, peer, task-notification or auto-continuation. A queued_command attachment carries it inside attachment, with the time on the record. No tool result, summary, slash-command or shell-command record carries one, and headless prompts carry none. A skill's slash command is marked human. One top-level pair shares 30 ids with equal usage, time and uuid; the copy starts later. No agent transcript holds a top-level id.
- inferred: Harness versions outside 2.1.332 to 2.1.356 were not read; a fork copied whole from its first record was not met.
