# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-12 scope — Which guard sites test a word or value for a root, or fold one, with the host-insensitive walk helpers rather than the host forms (host::rooted, host::lexical_against)?
- corpus: native/src/guard
- oracle: grep -rn 'walk::path_root\|walk::normalize_abs\|walk::abs_against' native/src/guard
- rev: 3dc942f24559b37b30bdf2b7090d23df08542a07
- finding: 16 lines: confinement.rs:40,43; prior_art.rs:31,38,136; host.rs:314,315 (working_dir: path_root filter + normalize_abs fold, the backslash-in-cwd finding), 351, 495; untrusted.rs:111; rules/exec.rs:211; rules/bundle.rs:275; rules/grants.rs:227,244,750; rules/reach.rs:1303. The two inbox findings named 7 of them.
- inferred: which sites read a shell word or payload value (owed the host form) versus a text scan of a PowerShell or drive-path spelling (may keep the insensitive test) is judged per site at spec, not run
