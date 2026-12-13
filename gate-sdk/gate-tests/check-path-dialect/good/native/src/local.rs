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

// A computed child is not read, and neither is a slice join over a separator.
pub fn opened(dir: &std::path::Path, name: &str) -> bool {
    dir.join(format!("{}.gate", name)).is_dir() && dir.join(name).is_file()
}

pub fn listed(parts: &[&str]) -> String {
    [parts.join(" "), parts.join(", "), parts.join("\n"),parts.join("/"), parts.join(" and ")].concat()
}

#[cfg(test)]
mod tests {
    // A literal-child join in test code keeps the escape form alone.
    fn scratch(dir: &std::path::Path) -> bool {
        dir.join("checks").is_dir()
    }
}
