// spec: delegation-kit/SPEC.md §check-brief-authority — a brief grants no authority the consumer
// forbids and carries every section it requires
use crate::ere::Ere;
use crate::exit::Fault;
use crate::fresh;
use crate::walk;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Directive {
    Forbid,
    Unless,
    Require,
    When,
}

pub(crate) struct Rule {
    directive: Directive,
    pattern: String,
    ere: Ere,
}

// spec: delegation-kit/SPEC.md §check-brief-authority — `when` scopes a file, not a rule, so a
// file's scope travels with its rules
pub(crate) struct RuleFile {
    rules: Vec<Rule>,
}

impl RuleFile {
    fn of(&self, d: Directive) -> impl Iterator<Item = &Rule> {
        self.rules.iter().filter(move |r| r.directive == d)
    }

    // spec: delegation-kit/SPEC.md §check-brief-authority — several `when` lines are alternatives,
    // and a file with none binds every brief
    fn binds(&self, lines: &[&str]) -> bool {
        let mut scope = self.of(Directive::When).peekable();
        scope.peek().is_none() || scope.any(|w| lines.iter().any(|l| w.ere.is_match(l)))
    }
}

// spec: delegation-kit/SPEC.md §check-brief-authority — one directive and one POSIX ERE per live
// line; another directive, no pattern or a malformed pattern refuses naming the file and the line
pub(crate) fn parse_rules(file: &str, text: &str) -> Result<RuleFile, String> {
    let mut rules: Vec<Rule> = Vec::new();
    for (i, raw) in fresh::file_lines(text).into_iter().enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if !fresh::live_line(line) {
            continue;
        }
        let at = format!("{}:{}", file, i + 1);
        let line = line.trim_start_matches([' ', '\t']);
        let (word, rest) = line.split_once([' ', '\t']).unwrap_or((line, ""));
        let directive = match word {
            "forbid" => Directive::Forbid,
            "unless" => Directive::Unless,
            "require" => Directive::Require,
            "when" => Directive::When,
            other => return Err(format!("{}: unknown directive '{}' (forbid, unless, require or when)", at, other)),
        };
        let pattern = rest.trim_start_matches([' ', '\t']);
        if pattern.is_empty() {
            return Err(format!("{}: '{}' carries no pattern", at, word));
        }
        let ere = Ere::compile(pattern).map_err(|e| format!("{}: malformed pattern '{}': {}", at, pattern, e))?;
        rules.push(Rule { directive, pattern: pattern.to_string(), ere });
    }
    Ok(RuleFile { rules })
}

// spec: delegation-kit/SPEC.md §check-brief-authority — one loader for the gate and rule D7, each
// giving the path a rule-file word opens as
pub(crate) fn load_rules(path: &dyn Fn(&str) -> Result<String, String>) -> Result<Vec<RuleFile>, Fault> {
    let mut files: Vec<RuleFile> = Vec::new();
    for word in walk::knob_words("DELEGATION_KIT_BRIEF_RULES").map_err(Fault::refused)? {
        let f = path(&word).map_err(Fault::refused)?;
        if !Path::new(&f).is_file() {
            return Err(Fault::refused(format!("rule file not found: {} (DELEGATION_KIT_BRIEF_RULES)", f)));
        }
        let bytes = std::fs::read(&f).map_err(|e| Fault::input(format!("cannot read rule file {}: {}", f, e)))?;
        files.push(parse_rules(&f, &String::from_utf8_lossy(&bytes)).map_err(Fault::refused)?);
    }
    Ok(files)
}

// spec: delegation-kit/SPEC.md §check-brief-authority — the files a brief's lines scope in pool
// their rules; a forbid match on a line no unless rule matches is a grant, and a require rule no
// line matches is a missing section
pub(crate) fn judge(brief: &str, text: &str, files: &[RuleFile]) -> (Vec<String>, Vec<String>) {
    let lines: Vec<&str> = fresh::file_lines(text).into_iter().map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let bound: Vec<&RuleFile> = files.iter().filter(|f| f.binds(&lines)).collect();
    let of = |d: Directive| bound.iter().flat_map(move |f| f.of(d));
    let mut grants: Vec<String> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if of(Directive::Unless).any(|r| r.ere.is_match(line)) {
            continue;
        }
        if let Some(r) = of(Directive::Forbid).find(|r| r.ere.is_match(line)) {
            grants.push(format!("{}:{}: grants forbidden authority (forbid {})", brief, i + 1, r.pattern));
        }
    }
    let missing: Vec<String> = of(Directive::Require)
        .filter(|r| !lines.iter().any(|l| r.ere.is_match(l)))
        .map(|r| format!("{}: lacks a required section (require {})", brief, r.pattern))
        .collect();
    (grants, missing)
}

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-brief-authority: {}", e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    // spec: delegation-kit/SPEC.md §check-brief-authority — no brief is a tracked surface, so the
    // battery's no-operand run reads nothing
    if args.is_empty() {
        println!("BRIEF-AUTHORITY: clean (not applicable: no brief operand — a brief is read where it is dispatched, never as a tracked surface; skipped)");
        return Ok(0);
    }
    let rules = load_rules(&|word| Ok(word.to_string()))?;
    let mut briefs: Vec<(String, String)> = Vec::new();
    for b in args {
        if !Path::new(b).is_file() {
            return Err(Fault::refused(format!("brief not found: {}", b)));
        }
        let bytes = std::fs::read(b).map_err(|e| Fault::input(format!("cannot read brief {}: {}", b, e)))?;
        briefs.push((b.clone(), String::from_utf8_lossy(&bytes).into_owned()));
    }

    let (mut grants, mut missing) = (Vec::new(), Vec::new());
    for (b, text) in &briefs {
        let (g, m) = judge(b, text, &rules);
        grants.extend(g);
        missing.extend(m);
    }
    for g in &grants {
        println!("{}", g);
    }
    if !grants.is_empty() {
        println!("  help: drop the grant from the brief, or phrase the line as a prohibition an unless rule names; keep one instruction per line");
    }
    for m in &missing {
        println!("{}", m);
    }
    if !missing.is_empty() {
        println!("  help: add the section the require rule names to the brief before dispatching it");
    }
    if !grants.is_empty() || !missing.is_empty() {
        return Ok(1);
    }
    // spec: delegation-kit/SPEC.md §check-brief-authority — the counts are the rules loaded across
    // every named file, a scoped file's included
    let count = |d: Directive| rules.iter().map(|f| f.of(d).count()).sum::<usize>();
    println!(
        "BRIEF-AUTHORITY: clean ({} brief(s); {} forbid, {} unless, {} require rule(s))",
        briefs.len(),
        count(Directive::Forbid),
        count(Directive::Unless),
        count(Directive::Require)
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grammar_refuses_an_unknown_directive_an_empty_pattern_and_a_malformed_one() {
        let err = |t: &str| parse_rules("r.list", t).err().expect("refused");
        assert!(err("# c\n\nallow push\n").contains("r.list:3: unknown directive 'allow'"));
        assert!(err("forbid   \n").contains("r.list:1: 'forbid' carries no pattern"));
        assert!(err("require\n").contains("'require' carries no pattern"));
        assert!(err("forbid (push\n").contains("r.list:1: malformed pattern '(push'"));
        assert!(err("allow push\n").contains("(forbid, unless, require or when)"));
        assert!(err("when \n").contains("r.list:1: 'when' carries no pattern"));
        assert!(err("when (## Review\n").contains("r.list:1: malformed pattern '(## Review'"));
    }

    #[test]
    fn comments_and_blanks_are_skipped_and_each_directive_keeps_its_whole_pattern() {
        let file = parse_rules("r.list", "# intent\n\n  forbid \tgit push( |$)\nunless never\r\nrequire ^> \nwhen ^## Review\n").expect("parses");
        let got: Vec<(Directive, &str)> = file.rules.iter().map(|r| (r.directive, r.pattern.as_str())).collect();
        assert_eq!(
            got,
            [
                (Directive::Forbid, "git push( |$)"),
                (Directive::Unless, "never"),
                (Directive::Require, "^> "),
                (Directive::When, "^## Review")
            ]
        );
    }

    #[test]
    fn an_unless_match_excuses_its_whole_line_and_a_require_reads_every_line() {
        let rules = [parse_rules("r", "forbid push\nforbid install\nunless never\nrequire ^> ").expect("parses")];
        let (g, m) = judge("b.md", "> the request\nnever push the branch\npush the branch\r\nnever push; install it\n", &rules);
        assert_eq!(g, ["b.md:3: grants forbidden authority (forbid push)"]);
        assert!(m.is_empty());
        let (_, m) = judge("b.md", "push nothing here\n", &[parse_rules("r", "require ^> ").expect("parses")]);
        assert_eq!(m, ["b.md: lacks a required section (require ^> )"]);
    }

    // spec: delegation-kit/SPEC.md §check-brief-authority — a scoped file binds a brief carrying its
    // line, is inert over one without it, takes its `when` lines as alternatives, and its unless
    // excuses nothing while inert
    #[test]
    fn a_when_scoped_file_binds_only_the_briefs_carrying_its_line() {
        let scoped = || parse_rules("review.list", "when ^## Review scope\nwhen ^## Audit scope\nrequire ^Scope:\nunless never\n").expect("parses");
        let lacks = ["b.md: lacks a required section (require ^Scope:)"];
        assert_eq!(judge("b.md", "## Review scope\nthe work\n", &[scoped()]).1, lacks);
        assert_eq!(judge("b.md", "## Audit scope\nthe work\n", &[scoped()]).1, lacks);
        assert_eq!(judge("b.md", "## Review scope\nScope: native/\n", &[scoped()]), (vec![], vec![]));
        assert_eq!(judge("b.md", "## Build\nthe work\n", &[scoped()]), (vec![], vec![]));
        let both = [parse_rules("base.list", "forbid push\n").expect("parses"), scoped()];
        let (g, m) = judge("b.md", "## Build\nnever push\n", &both);
        assert_eq!(g, ["b.md:2: grants forbidden authority (forbid push)"]);
        assert!(m.is_empty());
    }

    #[test]
    fn a_no_operand_run_is_a_clean_skip_and_a_missing_brief_or_rule_file_refuses() {
        let knobs = crate::knobenv::lock();
        assert_eq!(rule(&[]).expect("skips"), 0);
        let scratch = crate::scratch::temp(format!("brief-authority-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).expect("mkdir");
        let brief = scratch.join("brief.md");
        std::fs::write(&brief, "do the work\n").expect("write");
        let absent = walk::child(&scratch, "absent.list").display().to_string();
        let brief = brief.display().to_string();
        let missing_brief = rule(&[walk::child(&scratch, "nope.md").display().to_string()]);
        knobs.set("DELEGATION_KIT_BRIEF_RULES", &absent);
        let missing_rules = rule(std::slice::from_ref(&brief));
        knobs.remove("DELEGATION_KIT_BRIEF_RULES");
        let _ = std::fs::remove_dir_all(&scratch);
        assert!(missing_brief.expect_err("refused").contains("brief not found"));
        assert!(missing_rules.expect_err("refused").contains("rule file not found"));
    }
}
