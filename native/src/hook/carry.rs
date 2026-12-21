// spec: context-kit/SPEC.md §The carried rules — the carry file's rules, each a `## <rule>` section
// whose body is the instruction, paired with the roles its key declares: the one reader both
// carriers and the load report take them from.
use crate::section;

pub const FILE_KNOB: &str = "CONTEXT_KIT_CARRY_FILE";
pub const ROLES_KNOB: &str = "CONTEXT_KIT_CARRY_ROLES";

#[derive(Debug, PartialEq)]
pub struct Rule {
    pub name: String,
    pub body: String,
    pub roles: Vec<String>,
}

// spec: context-kit/SPEC.md §The carried rules — a section opens at a level-two heading and runs to
// the next; its body is the lines between, trimmed of blank lines at either end
pub fn sections(text: &str) -> Vec<(String, String)> {
    let lines = section::split_lines(text);
    section::items(&lines, |l| section::heading_level(l) == 2)
        .into_iter()
        .map(|it| {
            let name = lines[it.start][2..].trim().to_string();
            let body: Vec<&str> = lines[it.start + 1..it.end]
                .iter()
                .copied()
                .skip_while(|l| section::blank(l))
                .collect();
            let end = body.iter().rposition(|l| !section::blank(l)).map_or(0, |i| i + 1);
            (name, body[..end].join("\n"))
        })
        .collect()
}

// spec: context-kit/SPEC.md §The carried rules — a role list is comma-separated, each role trimmed
pub fn roles(value: &str) -> Vec<String> {
    value.split(',').map(str::trim).filter(|r| !r.is_empty()).map(String::from).collect()
}

// spec: context-kit/SPEC.md §The carried rules — every section in file order, with the roles its
// key declares; a section with no key declares none
pub fn rules(text: &str, keyed: &[(String, String)]) -> Vec<Rule> {
    sections(text)
        .into_iter()
        .map(|(name, body)| {
            let roles = keyed.iter().find(|(k, _)| *k == name).map(|(_, v)| roles(v)).unwrap_or_default();
            Rule { name, body, roles }
        })
        .collect()
}

// spec: context-kit/SPEC.md §The carried rules — the two knobs, read before a carrier's first line
pub struct Knobs {
    pub file: String,
    pub keyed: Vec<(String, String)>,
}

pub fn knobs() -> Result<Knobs, String> {
    Ok(Knobs { file: crate::walk::anchored(&crate::walk::knob_scalar(FILE_KNOB)?), keyed: crate::walk::knob_map(ROLES_KNOB)? })
}

// spec: context-kit/SPEC.md §The carried rules — the configured rules, none where the file knob is
// empty or its file unreadable
pub fn load(k: &Knobs) -> Vec<Rule> {
    if k.file.is_empty() {
        return Vec::new();
    }
    std::fs::read(&k.file).map(|b| rules(&String::from_utf8_lossy(&b), &k.keyed)).unwrap_or_default()
}

// spec: context-kit/SPEC.md §The carried rules — the session brief carries every rule declaring
// `main`
pub fn for_main(rules: &[Rule]) -> Vec<&Rule> {
    rules.iter().filter(|r| r.roles.iter().any(|x| x == "main")).collect()
}

// spec: context-kit/SPEC.md §The carried rules — the agent brief carries every rule declaring bare
// `agent` or the child's own `agent:<type>`
pub fn for_agent<'a>(rules: &'a [Rule], child_type: &str) -> Vec<&'a Rule> {
    rules
        .iter()
        .filter(|r| r.roles.iter().any(|x| x == "agent" || x.strip_prefix("agent:") == Some(child_type)))
        .collect()
}

// spec: context-kit/SPEC.md §The carried rules — each body printed whole, a blank line after it
pub fn print(rules: &[&Rule]) -> String {
    let mut out = String::new();
    for r in rules.iter().filter(|r| !r.body.trim().is_empty()) {
        out.push_str(&r.body);
        out.push_str("\n\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "# Rules\n\nintro\n\n## one\n\nfirst body\nline two\n\n## two\nsecond\n### deeper\nkept\n\n## three\n";

    // spec: context-kit/SPEC.md §The carried rules — a section is a level-two heading's body, a
    // deeper heading inside it, and blank edges trimmed
    #[test]
    fn a_rule_is_a_level_two_section_its_body_trimmed() {
        let got = sections(FILE);
        assert_eq!(
            got,
            [
                ("one".to_string(), "first body\nline two".to_string()),
                ("two".to_string(), "second\n### deeper\nkept".to_string()),
                ("three".to_string(), String::new()),
            ]
        );
    }

    // spec: context-kit/SPEC.md §The carried rules — `main` selects the session brief's rules, bare
    // `agent` and a matching `agent:<type>` the agent brief's, and a skill role neither
    #[test]
    fn each_carrier_selects_the_rules_its_role_declares() {
        let keyed: Vec<(String, String)> = [("one", "main, agent:review"), ("two", "agent"), ("three", "skill:x")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let all = rules(FILE, &keyed);
        let names = |rs: Vec<&Rule>| rs.iter().map(|r| r.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(for_main(&all)), ["one"]);
        assert_eq!(names(for_agent(&all, "review")), ["one", "two"]);
        assert_eq!(names(for_agent(&all, "build")), ["two"]);
        assert_eq!(print(&for_agent(&all, "review")), "first body\nline two\n\nsecond\n### deeper\nkept\n\n");
        assert!(rules(FILE, &[]).iter().all(|r| r.roles.is_empty()));
    }
}
