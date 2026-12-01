// spec: installer/SPEC.md §What init seeds — the crate's one host reader: a remote URL's host as
// git reads the spelling, and the hosts of the remotes a repository's configuration records
use std::path::Path;

use crate::{proc, programs};

// spec: installer/SPEC.md §What init seeds — lowercased, so hosts compare case-insensitively; a
// local path, a Windows drive and `file://` name none
pub fn host(url: &str) -> Option<String> {
    let u = url.trim();
    let u = u.strip_prefix("git+").unwrap_or(u);
    let authority = match u.split_once("://") {
        Some((scheme, rest)) => {
            if scheme.eq_ignore_ascii_case("file") {
                return None;
            }
            let auth = rest.split('/').next().unwrap_or("");
            let auth = auth.rsplit_once('@').map_or(auth, |(_, h)| h);
            match auth.strip_prefix('[') {
                Some(v6) => v6.split(']').next().unwrap_or(""),
                None => auth.split(':').next().unwrap_or(""),
            }
        }
        None => {
            let (before, _) = u.split_once(':')?;
            if before.contains('/') || before.contains('\\') {
                return None;
            }
            if before.len() == 1 && before.bytes().all(|b| b.is_ascii_alphabetic()) {
                return None;
            }
            before.rsplit_once('@').map_or(before, |(_, h)| h)
        }
    };
    (!authority.is_empty()).then(|| authority.to_ascii_lowercase())
}

// spec: installer/SPEC.md §What init seeds — every `remote.<name>.url` the repository's git
// configuration records, read as configured; git's "no such key" exit is no remote, any other
// failure is the caller's to report
pub fn remote_hosts(root: &Path) -> Result<Vec<String>, String> {
    let root = root.to_string_lossy().into_owned();
    let c = proc::run(&programs::GIT, &["-C", &root, "config", "--get-regexp", r"^remote\..*\.url$"])?;
    let out = match (c.stdout(), c.code()) {
        (Some(o), _) => String::from_utf8_lossy(o).into_owned(),
        (None, Some(1)) => return Ok(Vec::new()),
        (None, _) => {
            return Err(c
                .failure_report()
                .map_or_else(|| "git config could not read the remotes".to_string(), |r| format!("git config: {}", r)))
        }
    };
    Ok(out
        .lines()
        .filter_map(|l| l.split_once(char::is_whitespace).and_then(|(_, url)| host(url)))
        .collect())
}

pub fn has_remote_on(root: &Path, on: &str) -> Result<bool, String> {
    Ok(remote_hosts(root)?.iter().any(|h| h.eq_ignore_ascii_case(on)))
}

#[cfg(test)]
mod tests {
    use super::host;

    #[test]
    fn each_spelling_reads_its_host() {
        let cases: &[(&str, Option<&str>)] = &[
            ("https://github.com/o/r.git", Some("github.com")),
            ("git+https://GitHub.com/o/r", Some("github.com")),
            ("ssh://git@github.com:22/o/r.git", Some("github.com")),
            ("git://example.org/r", Some("example.org")),
            ("https://user:secret@example.org:8443/r", Some("example.org")),
            ("ssh://[::1]:22/r", Some("::1")),
            ("git@github.com:o/r.git", Some("github.com")),
            ("Example.ORG:r.git", Some("example.org")),
            ("file:///srv/r.git", None),
            ("FILE://server/r", None),
            ("/srv/r.git", None),
            ("../r.git", None),
            ("./a:b", None),
            ("C:/repos/r.git", None),
            (r"C:\repos\r.git", None),
            ("", None),
        ];
        for (url, want) in cases {
            assert_eq!(host(url).as_deref(), *want, "{}", url);
        }
    }
}
