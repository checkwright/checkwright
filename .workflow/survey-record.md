# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-11 scope — Do the four verdict-moving intake findings (backslash containment, payload-cwd readers, agent-tier early return, nested cacheTtl) reproduce at this head?
- corpus: native/src/walk.rs native/src/guard native/src/hook native/src/gates/agent_tier_explicit.rs native/src/emit/agent_tiers.rs
- oracle: ./native/target/release/checkwright-gates --scratch-run .tmp/repro-scope.sh (scratch script, wiped at the next boundary; each row prints got and want)
- rev: 893d17c249af46f987962fb66d36eda3a0f3b8b1
- finding: All reproduce: a worktree session's touch of '<wt>\outside' falls through and a Write to it or to '<main>/.tmp\j.md' is allowed, controls blocking; a subdirectory session's 'touch .tmp/a.txt' is granted where '/.tmp/' ignores the toplevel only; check-agent-tier-explicit is clean on an empty or absent agent dir under a set context and variant binding, and on a definition nesting cacheTtl one level under experimental:. The shell journal grant on '<main>/.tmp\j.md' already blocks.
- inferred: none

## 2026-12-11 scope — How many sites would a check-path-dialect arm on Path::join escaping into a string flag?
- corpus: native/src
- oracle: ./native/target/release/checkwright-gates --scratch-run .tmp/join-census.sh (scratch script, wiped at the next boundary)
- rev: 893d17c249af46f987962fb66d36eda3a0f3b8b1
- finding: 196 single-line sites outside walk.rs where a .join(...) result reaches .display(), .to_string_lossy() or .to_str(): 38 in production code, 158 inside cfg(test) modules.
- inferred: multi-line join chains are not counted; whether each site's value reaches a reader that splits on / is unjudged

## 2026-12-11 spec — How many join chains split across lines escape into a string, beyond the single-line census?
- corpus: native/src
- oracle: ./native/target/release/checkwright-gates --scratch-run .tmp/join-multiline.sh (scratch script, wiped at the next boundary)
- rev: 6f1cfdecaf29028b19d4ca65c1b9f5c8b797e8ca
- finding: outside walk.rs, a line carrying .join( followed by a line opening .display(), .to_string_lossy() or .to_str(): 10, none in production (marker.rs 8, emit/install_lifecycle.rs 1, hook/workflow_state.rs 1)
- inferred: the test/production split reads a file's first #[cfg(test)] as the start of its test code
