# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-13 scope — How many bare delivery terms does the .claude directory carry, for the claude-dir-restatement-terms slice?
- corpus: .claude/agents .claude/commands
- oracle: grep -o -w -i -E 'stage|queue|scope|grant|lane|track' -r .claude/agents .claude/commands | cut -d: -f2 | tr A-Z a-z | sort | uniq -c
- rev: a63225351b2cefc71f7c43aea116a2872b432961
- finding: stage 86, queue 46, scope 13, grant 7, lane 7, track 0 at scope 2026-12-13
- inferred: which hits carry the delivery-tool sense; most are compounds that stay
