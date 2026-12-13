// Seven locality findings: a leading-separator test, std::path's own absoluteness answer, a bare
// prefix composition, a declaration whose reason is empty, a join escaping into a string, and two
// literal-child joins bound to a `Path`, one of a single segment and one of several.
pub fn rooted(p: &str) -> bool {
    p.starts_with('/')
}

pub fn absolute(p: &std::path::Path) -> bool {
    p.is_absolute()
}

pub fn inside(root: &str, p: &str) -> bool {
    let prefix = format!("{}/", root);
    p.starts_with(&prefix)
}

pub fn under_checks(kit: &str, p: &str) -> bool {
    // path-dialect-exempt:
    p.starts_with(&format!("{}/{}", kit, "checks"))
}

pub fn joined(dir: &std::path::Path) -> String {
    dir.join("checks").display().to_string()
}

pub fn held(dir: &std::path::Path) -> std::path::PathBuf {
    dir.join("checks")
}

pub fn nested(dir: &std::path::Path) -> bool {
    dir.join("templates/stages").is_dir()
}
