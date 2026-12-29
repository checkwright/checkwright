# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-29 scope — Which harmless statements on the line above a refused bash call take the refusal off it, and which reader construct is behind each?
- corpus: guard-kit/guard-tests/cases.tsv native/src/guard
- oracle: guard-verdict in its sandbox on the release binary, each block row on the line below one statement; the 149 rows that lost a refusal then run below 14 more statements.
- rev: 9117c458d9d97e920f7863367a3b30255cea8104
- finding: Of the 875 block rows, bash reader only, 818 are refused both alone and below the word true, and those are the base. Lost: a quoted text over two lines 19 (grant_path_slot 14, sed_file 4, append_scratch 1); a regex operand with a # behind ) or | 111; the same operand with no # 43, since the comment and group walks end at a ( or a | in a test; a shift in ((1<<2)) or a[1<<2]=5 the same 43; a comment holding <<E 19, all rm_tracked. Lost none: a closed heredoc, a plain test, ((1+2)), a function, a case, a for, an array, a glob, a dollar-quoted word.
- inferred: That a single walk would retire only the quoted-newline loss and the disagreement between the start tracker and the comment walk. PowerShell was not probed.

## 2026-12-29 spec — Which harmless statement, or pair of them, beside a refused shell call takes the refusal off it, over every kit table?
- corpus: guard-kit/guard-tests native/src/guard
- oracle: guard-verdict in its sandbox on the release binary: each block row below, beside and ahead of each statement of the family, less the rows the word true alone frees.
- rev: d0a8596477d2307051f1369602b5ff1b9b0f2f7d
- finding: Bash, 17,537 asks: 185 rows lose the refusal in 487 row and statement pairs beyond the 39 the word true alone frees (cat_file 12, find_glob 7, git_grep 7, ro_pipeline 6, allowlist_chain 5, two others 1 each). Line above: regex with a # 107, a test with a bar 42, a shift in (( )) 42, a shift in a subscript 42, quoted text 19, comment with an opener 19, here-string 2, background 2, heredoc 0, case 0. Same line: math 56, index 56, regex 44, here-string 16, background 10. Comment behind 30. By rule: rm_tracked 129, emitter_write 20, grant_path_slot 14, bounded_wait 6, sed_file 5, append_scratch 5, script_interpreter 2, four others 1. Pairs above, totals with the 39: the regex with a # then a subscript shift 831 of 923; comment with an opener then that regex 637; comment then a test over two lines 113; echo of an extended pattern alone 81; a test over two lines alone 81. PowerShell, 132 rows by 28 forms: 3, all freed by the plain statement too.
- inferred: That a pair other than those named hides nothing more; ten pairs were asked, not all.
