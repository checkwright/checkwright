# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-20 scope — Can foreign-outbound-scan's gzip handling adopt an inflate crate rather than write a decoder?
- corpus: native/Cargo.toml native/src gate-sdk/SPEC.md
- oracle: cargo info miniz_oxide; cargo info adler2; grep -rniE 'inflate|deflate|gzip' native/src
- rev: b55f6b2a29733d544070e66af8dc3a060a1571fe
- finding: The crate holds no decoder (only test fixtures name zlib). gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency, admits a crate that walks no filesystem, spawns nothing, opens no socket, sits at or under the MSRV floor and has a small enumerable transitive set. On crates.io, miniz_oxide 0.9.1 (MIT/Zlib/Apache-2.0) has one default dependency, adler2 2.0.1 (0BSD/MIT/Apache-2.0). Adopting it leaves the gzip member header and trailer, about forty lines, hand-written; spec measures the floor with a build at the pinned toolchain and admits both in walk.rs's allowlist.
- inferred: both crates declare no rust-version, so their floor against the crate's 1.71 pin is unmeasured; that neither walks, spawns or opens a socket is from their purpose, not their source
