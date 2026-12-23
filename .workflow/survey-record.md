# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-23 scope — Which native sites start a repository or a clone, and which of them inherit git's exported locators?
- corpus: native/src
- oracle: grep -rnE '"init"|"clone"' native/src --include=*.rs
- rev: 8f9dd0b05f4a61bf7253ef35768689247a7c8183
- finding: Outside test modules, inheriting: csmoke (tracked_scratch, tracked_history_scratch, and the init near its line 270, unread for its caller), agents_md_smoke, demo, front_end_parity, upgrade_smoke, installer_smoke staging and untracked. Already stripped: run_guard_tests, kit_roots_dialect, foreign_run, installer/prove. proc::command strips a git child only where its aimed directory carries a git mark of another repository, so an init into an unmarked directory always inherits. A probe in a throwaway repository wrote core.bare = true into the shared config.
- inferred: upgrade_smoke, installer_smoke/staging and installer_smoke/untracked inherit the locators, read from their call shape and not run; what git clone itself does under an exported GIT_DIR was not probed

## 2026-12-23 align — Which readers parse a liveness record, and does any reject or misread a session= line?
- corpus: native/src
- oracle: grep -rn 'lock_read(' native/src
- rev: 4b27be823aeaf46c4fa3f8f76cd904eb6412b1a6
- finding: Every reader goes through evidence::lock_read: the run_validate lock, the producer-liveness gate, guard/host and the stop_liveness hook. A second line that is not tree= reads as the whole clone, and no reader rejects the record or misreads it for a session= second or third line.
- inferred: no reader outside native/src was searched for
