// spec: guard-kit/SPEC.md §Untrusted downloads — the bundle path predicate the shell rule and the
// read-tool member share: under a root, or holding a component that opens a prefix.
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

    // spec: guard-kit/SPEC.md §Layout and configuration — a program is compared by its command word's
    // last path component, and under PowerShell without regard to case and less a trailing `.exe`
    pub fn handler(&self, program: &str, powershell: bool) -> bool {
        if !powershell {
            let base = program.rsplit('/').next().unwrap_or(program);
            return self.handlers.iter().any(|h| h == base);
        }
        let base = program.rsplit(['/', '\\']).next().unwrap_or(program).to_ascii_lowercase();
        let base = base.strip_suffix(".exe").unwrap_or(&base);
        self.handlers.iter().any(|h| h.eq_ignore_ascii_case(base))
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
    pub under: Under,
}

pub struct Bundles<'a> {
    roots: Vec<(&'a str, String)>,
    prefixes: &'a [String],
    home: Option<&'a str>,
    cwd: &'a str,
}

impl<'a> Bundles<'a> {
    // spec: guard-kit/SPEC.md §Untrusted downloads — a root as prior-art reads one: `~/`-led against
    // HOME, relative against the toplevel; a root that resolves nothing judges nothing. A root and a
    // path read in either dialect on every host, as the rule's PowerShell arm owes.
    pub fn new(cfg: &'a Config, at: &Anchors<'a>) -> Bundles<'a> {
        let roots = cfg.roots.iter().filter_map(|r| Some((r.as_str(), resolve(r, at.home, at.top, true)?))).collect();
        Bundles { roots, prefixes: &cfg.prefixes, home: at.home, cwd: at.cwd }
    }

    pub fn off(&self) -> bool {
        self.roots.is_empty() && self.prefixes.is_empty()
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — a path, resolved against the working directory,
    // that lies under a root at a component boundary or holds a component opening a prefix.
    pub fn path(&self, value: &str) -> Option<Hit> {
        let p = resolve(value, self.home, self.cwd, true)?;
        let hit = |under| Some(Hit { path: value.to_string(), under });
        if let Some((r, _)) = self.roots.iter().find(|(_, m)| walk::at_or_under(m, &p)) {
            return hit(Under::Root(r.to_string()));
        }
        let parts: Vec<&str> = p.split(['/', '\\']).collect();
        let pre = self.prefixes.iter().find(|x| parts.iter().any(|c| c.starts_with(x.as_str())))?;
        hit(Under::Prefix(pre.clone()))
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — code text names a bundle path through a
    // path-shaped run alone.
    pub fn text(&self, text: &str) -> Option<Hit> {
        runs(text).find_map(|r| self.path(r))
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `untrusted_bundle_read`'s word test: the value
    // is a bundle path, or holds a path-shaped run that is one.
    pub fn word(&self, value: &str) -> Option<Hit> {
        self.path(value).or_else(|| self.text(value))
    }
}

fn run_break(c: char) -> bool {
    c.is_whitespace() || "'\"`()[]{}<>|&;,=:".contains(c)
}

// spec: guard-kit/SPEC.md §Untrusted downloads — the path-shaped runs of code text: maximal runs
// free of blanks, quotes and the separators, rooted or opening `~/`.
pub fn runs(text: &str) -> impl Iterator<Item = &str> {
    text.split(run_break).filter(|r| walk::path_root(r).is_some() || r.starts_with("~/"))
}

// spec: guard-kit/SPEC.md §Untrusted downloads — the block both halves print: the path, what it
// falls under, and the remedy, whose open routes are the handler roster's.
pub fn message(hit: &Hit, cfg: &Config) -> String {
    let under = match &hit.under {
        Under::Root(r) => format!("it lies under the untrusted root '{}'", r),
        Under::Prefix(p) => format!("a component opens the untrusted prefix '{}'", p),
    };
    let open = if cfg.handlers.is_empty() {
        format!("{} is empty, so every program here is refused it; guard-kit/templates/guard-config.knobs carries the default roster, commented", HANDLERS)
    } else {
        "listing, copying, moving and hashing it here stay open".to_string()
    };
    format!(
        "don't read '{}' on this host — {}. Copy it into an isolated environment and read it there, started by a fixed-argv wrapper of your own listed on {}, never by its runtime; {}.",
        hit.path, under, HANDLERS, open
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(roots: &[&str], prefixes: &[&str]) -> Config {
        let s = |a: &[&str]| a.iter().map(|x| x.to_string()).collect();
        Config { roots: s(roots), prefixes: s(prefixes), handlers: Vec::new() }
    }

    const AT: Anchors = Anchors { home: Some("/hm/u"), top: "/repo", cwd: "/repo/sub" };

    // spec: guard-kit/SPEC.md §Untrusted downloads — a run is rooted or opens `~/`, and quotes, blanks and
    // the separators cut it
    #[test]
    fn a_path_shaped_run_is_cut_at_the_separators() {
        let got: Vec<&str> = runs("json.load(open('~/Downloads/a.json')); x=/tmp/b,c:/d rel/e").collect();
        assert_eq!(got, ["~/Downloads/a.json", "/tmp/b", "/d"]);
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — a root matches itself and below it at a component
    // boundary, `..` folded, and a prefix opens any component
    #[test]
    fn a_bundle_path_is_under_a_root_or_opens_a_prefix() {
        let c = cfg(&["~/Downloads", "drop"], &["bundle-"]);
        let b = Bundles::new(&c, &AT);
        assert_eq!(b.path("~/Downloads/a.json").map(|h| h.under), Some(Under::Root("~/Downloads".into())));
        assert!(b.path("/hm/u/Downloads").is_some());
        assert!(b.path("/hm/u/Downloadsx/a").is_none());
        assert!(b.path("/hm/u/x/../Downloads/a").is_some());
        assert!(b.path("../drop/a").is_some(), "a relative root resolves against the toplevel");
        assert_eq!(b.path("/w/bundle-7/m.json").map(|h| h.under), Some(Under::Prefix("bundle-".into())));
        assert!(b.path("/w/my-bundle-7/m.json").is_none());
        assert!(b.text("open('/hm/u/Downloads/a')").is_some());
        assert!(b.text("Downloads/a").is_none(), "a relative run in code text reads as no path");
        assert!(b.word("--input=~/Downloads/a").is_some());
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — with both knobs empty both halves are off
    #[test]
    fn empty_knobs_judge_nothing() {
        let c = cfg(&[], &[]);
        let b = Bundles::new(&c, &AT);
        assert!(b.off() && b.path("/hm/u/Downloads/a").is_none());
        let h = Config { handlers: vec!["cp".into()], ..Config::default() };
        assert!(h.handler("/usr/bin/cp", false) && !h.handler("jq", false));
        assert!(!h.handler("CP", false) && h.handler("CP", true) && h.handler("C:\\bin\\cp.EXE", true));
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — the remedy names the wrapper route, and the
    // routes it calls open are the handler roster's: none under an empty one
    #[test]
    fn the_block_names_the_wrapper_route_and_only_the_routes_the_roster_opens() {
        let hit = Hit { path: "~/Downloads/a.json".into(), under: Under::Root("~/Downloads".into()) };
        let some = message(&hit, &Config { handlers: vec!["ls".into()], ..Config::default() });
        let none = message(&hit, &Config::default());
        for m in [&some, &none] {
            assert!(m.contains("fixed-argv wrapper of your own listed on GUARD_KIT_UNTRUSTED_HANDLERS, never by its runtime"), "{}", m);
        }
        assert!(some.contains("stay open") && !some.contains("is empty"), "{}", some);
        assert!(none.contains("GUARD_KIT_UNTRUSTED_HANDLERS is empty") && none.contains("guard-kit/templates/guard-config.knobs"), "{}", none);
        assert!(!none.contains("stay open"), "{}", none);
    }
}
