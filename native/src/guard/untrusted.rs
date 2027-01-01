// spec: guard-kit/SPEC.md §Untrusted downloads — the judge the shell rule and the read-tool member share
use super::prior_art::{holding, placed, spelled, Anchors};
use crate::knobs;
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

impl Config {
    pub fn load() -> Result<Config, String> {
        Ok(Config { roots: super::host::list(ROOTS)?, prefixes: walk::knob_words(PREFIXES)?, handlers: walk::knob_words(HANDLERS)? })
    }

    pub fn off(&self) -> bool {
        self.roots.is_empty() && self.prefixes.is_empty()
    }

    pub fn handler(&self, program: &str) -> bool {
        self.handlers.iter().any(|h| h.eq_ignore_ascii_case(program))
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — the members the project's list adds to the shipped one
    fn own_handlers(&self) -> Vec<&str> {
        let shipped = knobs::default_of(HANDLERS).map_or(String::new(), |(_, _, v)| v.wire());
        self.handlers.iter().map(String::as_str).filter(|h| !shipped.split_whitespace().any(|s| s == *h)).collect()
    }
}

// spec: guard-kit/SPEC.md §Untrusted downloads — the spelling of a path that hit, and what it falls under
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub at: String,
    pub under: String,
}

pub struct Bundles<'a> {
    cfg: &'a Config,
    roots: Vec<(usize, String)>,
    at: Anchors<'a>,
}

impl<'a> Bundles<'a> {
    // spec: guard-kit/SPEC.md §Untrusted downloads — `~/`-led against HOME, relative against the toplevel, or away
    // from the session's project the one whose knob it is; a root that resolves nothing judges nothing
    pub fn new(cfg: &'a Config, at: Anchors<'a>) -> Bundles<'a> {
        let away = crate::hook::away_root();
        let roots = placed(&cfg.roots, &Anchors { top: away.as_deref().unwrap_or(at.top), ..at }, true);
        Bundles { cfg, roots, at }
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — a path, resolved against `cwd`, judged in each spelling
    pub fn path(&self, value: &str, cwd: &str) -> Option<Hit> {
        let path = spelled(value, cwd, &Anchors { cwd, ..self.at }, true);
        let root = holding(&self.roots, &path, true).map(|(i, at)| (at, format!("it lies under the untrusted root '{}'", self.cfg.roots[i])));
        let opens = |x: &String| path.iter().find(|p| p.split(['/', '\\']).any(|c| c.starts_with(x.as_str())));
        let prefix = |x: &String| Some((opens(x)?, format!("a component opens the untrusted prefix '{}'", x)));
        let (at, under) = root.or_else(|| self.cfg.prefixes.iter().find_map(prefix))?;
        Some(Hit { at: at.clone(), under })
    }
}

// spec: guard-kit/SPEC.md §Untrusted downloads — the block both halves print, the path as the call spells it
pub fn message(path: &str, hit: &Hit, cfg: &Config) -> String {
    let own = cfg.own_handlers();
    let open = if own.is_empty() {
        format!("a program that moves or lists the file may take it, and a wrapper of your own once {} names it", HANDLERS)
    } else {
        format!("'{}' may take it, as this project's own {}", own.join("', '"), HANDLERS)
    };
    format!("don't read '{}' on this host: {}, and a downloaded file can carry instructions or code. Copy it into an isolated environment and read it there; {}.", path, hit.under, open)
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
        let b = Bundles::new(&c, AT);
        let under = |p: &str| b.path(p, AT.cwd).map(|h| h.under);
        assert_eq!(under("~/Downloads/a.json").as_deref(), Some("it lies under the untrusted root '~/Downloads'"));
        assert_eq!(under("/w/bundle-7/m.json").as_deref(), Some("a component opens the untrusted prefix 'bundle-'"));
        for hit in ["/hm/u/Downloads", "/hm/u/x/../Downloads/a", "../drop/a"] {
            assert!(under(hit).is_some(), "{}", hit);
        }
        assert!(under("/hm/u/Downloadsx/a").is_none() && under("/w/my-bundle-7/m.json").is_none());
        assert!(cfg(&[], &[]).off() && !c.off());
    }

    #[test]
    fn the_block_names_the_projects_own_handlers_or_the_knob() {
        let _knobs = crate::knobenv::lock();
        let mut c = cfg(&["~/Downloads"], &[]);
        let hit = Bundles::new(&c, AT).path("~/Downloads/a", AT.cwd).expect("a hit");
        c.handlers = vec!["cp".into()];
        assert!(message("~/Downloads/a", &hit, &c).contains("once GUARD_KIT_UNTRUSTED_HANDLERS names it"));
        c.handlers.push("unpack".into());
        let said = message("~/Downloads/a", &hit, &c);
        assert!(said.contains("'unpack' may take it") && !said.contains("'cp'"), "{}", said);
    }
}
