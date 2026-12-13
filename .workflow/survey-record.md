# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-13 scope — How many production Path::join sites take a literal child in native/src?
- corpus: native/src
- oracle: find native/src -name '*.rs' -not -name tests.rs -not -path '*/tests/*' | xargs awk over each file counting .join(literal) lines before its #[cfg(test)] line, separator joins excluded
- rev: 660d981c9d106baae65b40d33970b088ff80b031
- finding: 108 sites in 30 files; check-path-dialect's join arm reads only a same-line escape, so a lint steering every literal-child Path::join to walk::child migrates all 108
- inferred: how many escape into a string compare, the defect class, rather than reach the filesystem only

## 2026-12-13 scope — How wide is the domain-term qualification sweep (bare scope, stage, track, lane, grant, queue in tracked prose, docs/posts excluded)?
- corpus: '*.md'
- oracle: git ls-files '*.md' | grep -v '^docs/posts/' | xargs grep -o -i -w -h -E 'scope|stage|track|lane|grant|queue' | tr A-Z a-z | sort | uniq -c
- rev: 660d981c9d106baae65b40d33970b088ff80b031
- finding: 781 files; bare hits stage 4125, queue 2733, scope 1149, grant 601, lane 129, track 37; already qualified queue file 199, scope stage 10, iteration stage 8, operator grant 5, test lane 4. Wide: the sweep is its own judged entry, not part of the page unit
- inferred: which hits carry the delivery-tool sense rather than a qualified or mechanism-bound use
