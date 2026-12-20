// spec: SPEC-widget.md §The widget contract — the crate arm's pointer resolves
// spec: vendored-kit/SPEC.md §Anything — withheld, not dangling: the kit root resolves
// as a directory and only its SPEC file is absent, so this is counted and not a finding
// spec: rfc 9110 §12.5.1 — a declared tool's token leads, so the rest is opaque and unresolved
// spec: openapi@3.1 §Paths — a declared tool's token with a version, external likewise
pub fn widget() -> usize {
    1
}
