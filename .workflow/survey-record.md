# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-29 scope — Which harmless statements on the line above a refused bash call take the refusal off it, and which reader construct is behind each?
- corpus: guard-kit/guard-tests/cases.tsv native/src/guard
- oracle: guard-verdict in its sandbox on the release binary, each block row on the line below one statement; the 149 rows that lost a refusal then run below 14 more statements.
- rev: 9117c458d9d97e920f7863367a3b30255cea8104
- finding: Of the 875 block rows, bash reader only, 818 are refused both alone and below the word true, and those are the base. Lost: a quoted text over two lines 19 (grant_path_slot 14, sed_file 4, append_scratch 1); a regex operand with a # behind ) or | 111; the same operand with no # 43, since the comment and group walks end at a ( or a | in a test; a shift in ((1<<2)) or a[1<<2]=5 the same 43; a comment holding <<E 19, all rm_tracked. Lost none: a closed heredoc, a plain test, ((1+2)), a function, a case, a for, an array, a glob, a dollar-quoted word.
- inferred: That a single walk would retire only the quoted-newline loss and the disagreement between the start tracker and the comment walk. PowerShell was not probed.
