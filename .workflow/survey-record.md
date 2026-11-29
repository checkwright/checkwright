# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-11-29 scope — Which of the carried check-rust-orphan-module misreads reproduce on the HEAD binary?
- corpus: native/src/gates/rust_orphan_module.rs
- oracle: ./native/target/release/checkwright-gates --scratch-run .tmp/orphan-probe.sh
- rev: 2b3df4273b0eaf50de130b1f1537b94d15b4c45e
- finding: the scope probe .tmp/orphan-probe.sh builds seven sandbox crates, one per misread, and all seven reproduce: a declared bin table's path leaves the discovered src/bin/<name>.rs reached (clean, cargo drops it); a root-level dotted package.name makes no crate (clean, 0 crates) where exit 3 is promised; a comment inside include!() and inside a path attribute, a \x and a \u escape in a path literal, a path attribute on an inline mod, and a non-ASCII mod name under a path attribute each red the reached file as an orphan
- inferred: none
