// spec: guard-kit/SPEC.md §Untrusted downloads — the bundle-path judge the shell rule and the read-tool
// member share, and the refusal both print
use super::prior_art::{resolve, Anchors};
use crate::knobs::{self, Value};
use crate::walk;

pub const ROOTS: &str = "GUARD_KIT_UNTRUSTED_ROOTS";
pub const PREFIXES: &str = "GUARD_KIT_UNTRUSTED_PREFIXES";
pub const HANDLERS: &str = "GUARD_KIT_UNTRUSTED_HANDLERS";

pub const KNOBS: &[&str] = &[ROOTS, PREFIXES, HANDLERS];

#[derive(Default)]
pub struct Config {
    pub roots: Vec<String>,
    pub prefixes: Vec<String>,
    pub handlers: Vec<String>,
}

fn members(name: &str) -> Result<Vec<String>, String> {
    Ok(match knobs::resolve(name)?.0 {
        Value::Indexed(v) => v.into_iter().filter(|e| !e.is_empty()).collect(),
        Value::Scalar(s) => s.split_whitespace().map(String::from).collect(),
        Value::Keyed(_) => return Err(format!("{} is not a list knob", name)),
    })
}

impl Config {
    pub fn load() -> Result<Config, String> {
        Ok(Config { roots: members(ROOTS)?, prefixes: members(PREFIXES)?, handlers: members(HANDLERS)? })
    }

    pub fn handler(&self, program: &str) -> bool {
        self.handlers.iter().any(|h| h.eq_ignore_ascii_case(program))
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — the members the project's list adds to the shipped one
    fn own_handlers(&self) -> Vec<&str> {
        let shipped = match knobs::default_of(HANDLERS) {
            Ok((_, _, Value::Scalar(s))) => s,
            _ => String::new(),
        };
        let ships = |h: &str| shipped.split_whitespace().any(|s| s == h);
        self.handlers.iter().map(String::as_str).filter(|h| !ships(h)).collect()
    }
}

// spec: guard-kit/SPEC.md §Untrusted downloads — what a hit falls under, each as the knob holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Under {
    Root(String),
    Prefix(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub path: String,
    pub at: String,
    pub under: Under,
}

pub struct Bundles<'a> {
    roots: Vec<(&'a str, String)>,
    prefixes: &'a [String],
    home: Option<&'a str>,
    cwd: &'a str,
}

impl<'a> Bundles<'a> {
    // spec: guard-kit/SPEC.md §Untrusted downloads — `~/`-led against HOME, relative against the toplevel, or away
    // from the session's project the one whose knob it is, under both spellings; a root that resolves nothing judges nothing
    pub fn new(cfg: &'a Config, at: &Anchors<'a>) -> Bundles<'a> {
        let tops = super::host::spellings(crate::hook::away_root().as_deref().unwrap_or(at.top));
        let roots = cfg.roots.iter().flat_map(|r| tops.iter().filter_map(move |t| Some((r.as_str(), resolve(r, at.home, t, true)?)))).collect();
        Bundles { roots, prefixes: &cfg.prefixes, home: at.home, cwd: at.cwd }
    }

    pub fn off(&self) -> bool {
        self.roots.is_empty() && self.prefixes.is_empty()
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — a path, resolved against the working directory,
    // that lies under a root at a component boundary or holds a component opening a prefix.
    pub fn path(&self, value: &str) -> Option<Hit> {
        let at = resolve(value, self.home, self.cwd, true)?;
        let root = self.roots.iter().find(|(_, m)| walk::at_or_under(m, &at)).map(|(r, _)| Under::Root(r.to_string()));
        let opens = |x: &&String| at.split(['/', '\\']).any(|c| c.starts_with(x.as_str()));
        let under = root.or_else(|| self.prefixes.iter().find(opens).map(|x| Under::Prefix(x.clone())))?;
        Some(Hit { path: value.to_string(), at, under })
    }
}

// spec: guard-kit/SPEC.md §Untrusted downloads — the block both halves print: the path, what it falls
// under, and the programs the project lets take it
pub fn message(hit: &Hit, cfg: &Config) -> String {
    let under = match &hit.under {
        Under::Root(r) => format!("it lies under the untrusted root '{}'", r),
        Under::Prefix(p) => format!("a component opens the untrusted prefix '{}'", p),
    };
    let own = cfg.own_handlers();
    let open = if own.is_empty() {
        format!("a program that moves or lists the file may take it, and a wrapper of your own once {} names it", HANDLERS)
    } else {
        format!("'{}' may take it, as this project's own {}", own.join("', '"), HANDLERS)
    };
    format!("don't read '{}' on this host: {}, and a downloaded file can carry instructions or code. Copy it into an isolated environment and read it there; {}.", hit.path, under, open)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(roots: &[&str], prefixes: &[&str]) -> Config {
        let s = |a: &[&str]| a.iter().map(|x| x.to_string()).collect();
        Config { roots: s(roots), prefixes: s(prefixes), handlers: Vec::new() }
    }

    const AT: Anchors = Anchors { home: Some("/hm/u"), top: "/repo", cwd: "/repo/sub" };

    // spec: guard-kit/SPEC.md §Untrusted downloads — a root matches itself and below it at a component
    // boundary, `..` folded, and a prefix opens any component
    #[test]
    fn a_bundle_path_is_under_a_root_or_opens_a_prefix() {
        let _knobs = crate::knobenv::lock();
        let c = cfg(&["~/Downloads", "drop"], &["bundle-"]);
        let b = Bundles::new(&c, &AT);
        let under = |p: &str| b.path(p).map(|h| h.under);
        assert_eq!(under("~/Downloads/a.json"), Some(Under::Root("~/Downloads".into())));
        assert_eq!(under("/w/bundle-7/m.json"), Some(Under::Prefix("bundle-".into())));
        for hit in ["/hm/u/Downloads", "/hm/u/x/../Downloads/a", "../drop/a"] {
            assert!(under(hit).is_some(), "{}", hit);
        }
        assert!(under("/hm/u/Downloadsx/a").is_none() && under("/w/my-bundle-7/m.json").is_none());
        let none = cfg(&[], &[]);
        assert!(Bundles::new(&none, &AT).off());
    }

    #[test]
    fn the_block_names_the_projects_own_handlers_or_the_knob() {
        let _knobs = crate::knobenv::lock();
        let mut c = cfg(&["~/Downloads"], &[]);
        let hit = Bundles::new(&c, &AT).path("~/Downloads/a").expect("a hit");
        c.handlers = vec!["cp".into()];
        assert!(message(&hit, &c).contains("once GUARD_KIT_UNTRUSTED_HANDLERS names it"));
        c.handlers.push("unpack".into());
        let said = message(&hit, &c);
        assert!(said.contains("'unpack' may take it") && !said.contains("'cp'"), "{}", said);
    }
}
