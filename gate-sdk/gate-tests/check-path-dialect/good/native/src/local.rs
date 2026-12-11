// A module outside the speller that reaches each primitive through a named walk helper. Nothing
// here spells one, so the locality arm sees no occurrence at all — which is the shape every
// routed site takes after the sweep.
use crate::walk;

pub fn inside(root: &str, p: &str) -> bool {
    walk::under(root, p)
}

pub fn rooted(p: &str) -> bool {
    walk::path_root(p)
}

pub fn joined(dir: &std::path::Path) -> String {
    walk::child(dir, "checks").display().to_string()
}

// A join whose value stays a `Path` is no primitive: the dialect question is the string's.
pub fn opened(dir: &std::path::Path) -> bool {
    dir.join("checks").is_dir()
}
