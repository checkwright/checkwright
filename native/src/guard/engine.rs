// spec: guard-kit/SPEC.md §The generic ruleset — the engine: the rule table walked in dispatch order,
// each rule handed its declared views through a context and nothing else.
use super::host::Host;
use super::reader::{self, Reader, View, Word};
use super::rules::{literal_call, TABLE};

// spec: guard-kit/SPEC.md §The shell guard — the four decisions a rule can take, each rendered as
// the envelope the library printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Block(String),
    Advise(String),
    Allow(String),
    Rewrite(String, String),
}

// spec: guard-kit/SPEC.md §The unread posture — what a rule's test returns: a decision, or the unread
// outcome carrying the construct its walk did not model, which the engine alone resolves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Decides(Verdict),
    Unread(String),
}

impl From<Verdict> for Outcome {
    fn from(v: Verdict) -> Outcome {
        Outcome::Decides(v)
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — a rule asked for a view its row does not declare.
#[derive(Debug, PartialEq, Eq)]
pub struct Fault {
    pub rule: &'static str,
    pub view: View,
}

pub type Decided = Result<Option<Outcome>, Fault>;

// spec: guard-kit/SPEC.md §The generic ruleset — the shells a rule applies to, spelled as an item's
// shells clause writes them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shell {
    Bash,
    PowerShell,
}

impl Shell {
    pub const ALL: [Shell; 2] = [Shell::Bash, Shell::PowerShell];

    pub fn spelling(self) -> &'static str {
        match self {
            Shell::Bash => "bash",
            Shell::PowerShell => "powershell",
        }
    }

    pub fn from_spelling(s: &str) -> Option<Shell> {
        Shell::ALL.into_iter().find(|sh| sh.spelling() == s)
    }
}

// spec: guard-kit/SPEC.md §The unread posture — a rule's posture row: none, a fixed posture, or the
// rule's own block/advise/off selector, named by its knob.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Posture {
    None,
    Deny,
    Advise,
    Selector(Selector),
}

impl Posture {
    pub fn spelling(self) -> Option<String> {
        match self {
            Posture::None => None,
            Posture::Deny => Some("deny".to_string()),
            Posture::Advise => Some("advise".to_string()),
            Posture::Selector(s) => Some(format!("selector:{}", s.knob())),
        }
    }
}

// spec: guard-kit/SPEC.md §The unread posture — the rules' own block/advise/off selectors, each read
// through the host by variant, so a selector row with no host value cannot compile.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Selector {
    ExecOverwrite,
    InlineEval,
}

impl Selector {
    // spec: guard-kit/SPEC.md §The unread posture — every variant in declaration order, so a variant
    // is its own index into the host's values
    pub const ALL: [Selector; 2] = [Selector::ExecOverwrite, Selector::InlineEval];

    pub fn knob(self) -> &'static str {
        match self {
            Selector::InlineEval => "GUARD_KIT_INLINE_EVAL",
            Selector::ExecOverwrite => "GUARD_KIT_EXEC_OVERWRITE",
        }
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — one row: the rule's name, the shells it applies to,
// the views it declares, its unread posture, and its test.
pub struct Rule {
    pub name: &'static str,
    pub shells: &'static [Shell],
    pub views: &'static [View],
    pub posture: Posture,
    pub test: fn(&Ctx) -> Decided,
}

// spec: guard-kit/SPEC.md §The unread posture — what an unread outcome does under the knob and the
// rule's row: nothing, an advisory, or a refusal.
#[derive(PartialEq, Eq, Debug)]
enum Unread {
    Silent,
    Advised,
    Refused,
}

fn unread_class(rule: &Rule, host: &Host) -> Unread {
    let posture = match rule.posture {
        Posture::Selector(s) => match host.selector(s) {
            "advise" => Posture::Advise,
            _ => Posture::Deny,
        },
        p => p,
    };
    match (host.unread_posture.as_str(), posture) {
        (_, Posture::None) | ("off" | "", _) => Unread::Silent,
        ("refuse", Posture::Deny) => Unread::Refused,
        _ => Unread::Advised,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — a command a rule holds but cannot read except
// through its context: the text is private to this module.
pub struct Cmd(String);

impl Cmd {
    pub fn new(s: impl Into<String>) -> Cmd {
        Cmd(s.into())
    }
}

pub struct Ctx<'a> {
    reader: &'a dyn Reader,
    shell: Shell,
    rule: &'static Rule,
    host: &'a Host,
    cmd: &'a Cmd,
}

impl<'a> Ctx<'a> {
    pub fn cmd(&self) -> &'a Cmd {
        self.cmd
    }

    pub fn host(&self) -> &'a Host {
        self.host
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the shell `decide` was called with, which an
    // applied rule reads where its test differs by shell.
    pub fn shell(&self) -> Shell {
        self.shell
    }

    fn declared(&self, view: View) -> Result<(), Fault> {
        if self.rule.views.contains(&view) {
            Ok(())
        } else {
            Err(Fault { rule: self.rule.name, view })
        }
    }

    pub fn raw<'c>(&self, c: &'c Cmd) -> Result<&'c str, Fault> {
        self.declared(View::Raw)?;
        Ok(&c.0)
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a skeleton view, never ending in a newline.
    pub fn view(&self, c: &Cmd, view: View) -> Result<String, Fault> {
        self.declared(view)?;
        Ok(self.reader.view(&c.0, view).unwrap_or_default())
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a raw-command expansion decline, answered by the
    // reader: bash's own test on the raw command, or under PowerShell any `$` the `sq hdq` view keeps.
    pub fn expands(&self, c: &Cmd, bash: fn(&str) -> bool) -> Result<bool, Fault> {
        self.declared(View::Raw)?;
        Ok(match self.shell {
            Shell::Bash => bash(&c.0),
            Shell::PowerShell => self.reader.view(&c.0, View::SqHdq).unwrap_or_default().contains('$'),
        })
    }

    pub fn dequoted(&self, c: &Cmd) -> Result<Option<String>, Fault> {
        self.declared(View::Dequoted)?;
        Ok(self.reader.view(&c.0, View::Dequoted))
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the word read, built from the three views
    // a caller declares; it faults as an undeclared view does.
    pub fn word_read(&self, c: &Cmd) -> Result<Option<Vec<Vec<Word>>>, Fault> {
        for view in [View::Raw, View::SqDqHd, View::Dequoted] {
            self.declared(view)?;
        }
        Ok(self.reader.word_read(&c.0))
    }

    pub fn body(&self, c: &Cmd, k: usize) -> Result<String, Fault> {
        self.declared(View::Body)?;
        Ok(self.reader.body(&c.0, k))
    }

    pub fn segments(&self, t: &str) -> Vec<String> {
        self.reader.segments(t)
    }

    pub fn segment_ends(&self, t: &str) -> Vec<String> {
        self.reader.segment_ends(t)
    }

    pub fn statements(&self, t: &str) -> Vec<String> {
        self.reader.statements(t)
    }

    pub fn residue_statements(&self, t: &str) -> Vec<String> {
        self.reader.residue_statements(t)
    }

    pub fn pipes(&self, t: &str) -> Vec<String> {
        self.reader.pipes(t)
    }

    pub fn redirect_pairs(&self, t: &str) -> Vec<String> {
        self.reader.redirect_pairs(t)
    }

    pub fn heredoc_terms(&self, t: &str) -> Vec<String> {
        self.reader.heredoc_terms(t)
    }

    pub fn heredoc_openers(&self, t: &str) -> Vec<String> {
        self.reader.heredoc_openers(t)
    }

    pub fn without_heredocs(&self, c: &Cmd) -> Option<Cmd> {
        self.reader.without_heredocs(&c.0).map(Cmd::new)
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a text the shell runs as a command of its own,
    // as the rules judge the call's own
    pub fn judged(&self, t: &str) -> String {
        reader::judged(self.reader, t).unwrap_or_else(|| t.to_string())
    }

    pub fn harness_view<'t>(&self, seg: &'t str) -> &'t str {
        self.reader.harness_view(seg)
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — another rule's test taken as a predicate runs
    // under that rule's own declared views.
    pub fn under<T>(&self, rule: &'static str, f: impl FnOnce(&Ctx) -> Result<T, Fault>) -> Result<T, Fault> {
        let row = row(rule);
        f(&Ctx { reader: self.reader, shell: self.shell, rule: row, host: self.host, cmd: self.cmd })
    }
}

pub fn row(name: &str) -> &'static Rule {
    match TABLE.iter().find(|r| r.name == name) {
        Some(r) => r,
        None => panic!("no rule named {} in the rule table", name),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the first rule that decides ends the call; a view
// fault decides nothing and says so loudly.
// spec: guard-kit/SPEC.md §The unread posture — the walk, each advised unread outcome pushed as an
// advisory that rides the verdict as a note does.
pub fn decide(reader: &dyn Reader, shell: Shell, host: &Host, cmd: &Cmd, notes: &mut Vec<String>) -> Option<Verdict> {
    decide_over(TABLE, reader, shell, host, cmd, notes)
}

// spec: guard-kit/SPEC.md §The rule roster — a rule whose own selector reads `off` declines, so the
// walk never runs it.
fn walked<'a>(table: &'static [Rule], shell: Shell, host: &'a Host) -> impl Iterator<Item = &'static Rule> + 'a {
    table.iter().filter(move |r| {
        r.shells.contains(&shell) && !matches!(r.posture, Posture::Selector(s) if host.selector(s) == "off")
    })
}

// spec: guard-kit/SPEC.md §The reader and its views — the decision the walk ends at with every comment
// read as text, and its rule; `None` where it ends at none, at an unread outcome or at a scoped-out rule
fn decided_as_received(
    table: &'static [Rule],
    reader: &dyn Reader,
    shell: Shell,
    host: &Host,
    cmd: &Cmd,
) -> Option<(&'static str, Verdict)> {
    for rule in walked(table, shell, host) {
        match (rule.test)(&Ctx { reader, shell, rule, host, cmd }) {
            Ok(None) => {}
            Ok(Some(_)) if host.scoped_out(rule.name) => return None,
            Ok(Some(Outcome::Unread(_))) if !matches!(unread_class(rule, host), Unread::Refused) => {}
            Ok(Some(Outcome::Decides(v @ (Verdict::Allow(_) | Verdict::Rewrite(..))))) => {
                if literal_call(rule.name, &cmd.0) {
                    return Some((rule.name, v));
                }
            }
            Ok(Some(Outcome::Decides(v))) => return Some((rule.name, v)),
            _ => return None,
        }
    }
    None
}

// spec: guard-kit/SPEC.md §The generic ruleset — a grant or a rewrite on a call the literal test
// refuses is a decline, and the walk goes on; an unread outcome is resolved by the posture.
// spec: guard-kit/SPEC.md §The session scope — a scoped-out rule's test still runs, and where it would
// have decided or is unread, every later grant and rewrite on the call is a decline
// spec: guard-kit/SPEC.md §The reader and its views — each rule judges the call with its comments and
// its outer blank lines dropped, and a grant or a rewrite stands only where the walk over the call as
// received ends at the same rule's same decision; a rewrite whose rule blocks that call blocks
fn decide_over(
    table: &'static [Rule],
    reader: &dyn Reader,
    shell: Shell,
    host: &Host,
    cmd: &Cmd,
    notes: &mut Vec<String>,
) -> Option<Verdict> {
    let mut withheld = false;
    let bare = reader::judged(reader, &cmd.0).map(Cmd);
    let stands = |rule: &Rule, v: Verdict| {
        let received = match bare {
            Some(_) => decided_as_received(table, reader, shell, host, cmd).filter(|(name, _)| *name == rule.name).map(|(_, r)| r),
            None => literal_call(rule.name, &cmd.0).then(|| v.clone()),
        };
        match (received?, v) {
            (block @ Verdict::Block(_), Verdict::Rewrite(..)) => Some(block),
            (r, v) => (std::mem::discriminant(&r) == std::mem::discriminant(&v)).then_some(v),
        }
    };
    for rule in walked(table, shell, host) {
        match (rule.test)(&Ctx { reader, shell, rule, host, cmd: bare.as_ref().unwrap_or(cmd) }) {
            Ok(Some(_)) if host.scoped_out(rule.name) => withheld = true,
            Ok(Some(Outcome::Decides(v @ (Verdict::Allow(_) | Verdict::Rewrite(..))))) => {
                if let Some(v) = (!withheld).then(|| stands(rule, v)).flatten() {
                    return Some(v);
                }
            }
            Ok(Some(Outcome::Unread(what))) => match unread_class(rule, host) {
                Unread::Silent => {}
                Unread::Advised => {
                    host.log_unread("advised", rule.name, &cmd.0, shell);
                    notes.push(unread_advice(rule.name, &what));
                }
                Unread::Refused => {
                    host.log_unread("refused", rule.name, &cmd.0, shell);
                    return Some(Verdict::Block(refusal(rule.name, &what)));
                }
            },
            Ok(Some(Outcome::Decides(v))) => return Some(v),
            Ok(None) => {}
            Err(f) => return Some(Verdict::Advise(fault_message(&f))),
        }
    }
    None
}

// spec: guard-kit/SPEC.md §The unread posture — the simple-command form a refusal and an advisory name.
const SIMPLE_FORM: &str = "the same call with each word unquoted and unescaped, no `command` lead, one statement per call, and the construct named here dropped or spelled as the rule reads it";

pub fn unread_advice(rule: &str, what: &str) -> String {
    format!(
        "shell-guard: rule `{}` could not read this call — {} — so it did not decide it. To have it judged, re-issue it in the simple form the rule reads: {}.",
        rule, what, SIMPLE_FORM
    )
}

pub fn refusal(rule: &str, what: &str) -> String {
    format!(
        "rule `{}` cannot read this call — {} — and this project refuses what a guard cannot read (GUARD_KIT_UNREAD_POSTURE=refuse), since no later gate reads this act and a prompt on a shape nobody reads guards nothing. Re-issue it in the simple form the rule reads: {}. That form is decided on its merits. If you genuinely need this spelling, run it yourself with !<command>.",
        rule, what, SIMPLE_FORM
    )
}

pub fn fault_message(f: &Fault) -> String {
    format!(
        "shell-guard: internal fault — rule `{}` read the `{}` view, which its row in the rule table does not declare, so the guard did not decide this call and it takes the harness's own permission path. Fix the rule or its declaration.",
        f.rule,
        f.view.spelling()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guard::host::Session;

    fn grant(_: &Ctx) -> Decided {
        Ok(Some(Verdict::Allow("stub".to_string()).into()))
    }

    fn rewrite(_: &Ctx) -> Decided {
        Ok(Some(Verdict::Rewrite("ls".to_string(), "stub".to_string()).into()))
    }

    fn steer(_: &Ctx) -> Decided {
        Ok(Some(Verdict::Block("stub".to_string()).into()))
    }

    fn unread(_: &Ctx) -> Decided {
        Ok(Some(Outcome::Unread("the stub construct".to_string())))
    }

    fn decline(_: &Ctx) -> Decided {
        Ok(None)
    }

    fn later(_: &Ctx) -> Decided {
        Ok(Some(Verdict::Block("later".to_string()).into()))
    }

    fn fault(ctx: &Ctx) -> Decided {
        ctx.raw(ctx.cmd()).map(|_| None)
    }

    const NONE: Posture = Posture::None;

    static GRANTS: &[Rule] = &[
        Rule { name: "stub_grant", shells: &[Shell::Bash], views: &[], posture: NONE, test: grant },
        Rule { name: "stub_rewrite", shells: &[Shell::Bash], views: &[], posture: NONE, test: rewrite },
    ];
    static STEERS: &[Rule] = &[
        Rule { name: "stub_grant", shells: &[Shell::Bash], views: &[], posture: NONE, test: grant },
        Rule { name: "stub_steer", shells: &[Shell::Bash], views: &[], posture: NONE, test: steer },
    ];
    static UNREAD: &[Rule] = &[
        Rule { name: "stub_advise", shells: &[Shell::Bash], views: &[], posture: Posture::Advise, test: unread },
        Rule { name: "stub_deny", shells: &[Shell::Bash], views: &[], posture: Posture::Deny, test: unread },
        Rule { name: "stub_steer", shells: &[Shell::Bash], views: &[], posture: NONE, test: steer },
    ];
    static SELECTED: &[Rule] = &[
        Rule {
            name: "stub_selector",
            shells: &[Shell::Bash],
            views: &[],
            posture: Posture::Selector(Selector::InlineEval),
            test: unread,
        },
        Rule { name: "stub_steer", shells: &[Shell::Bash], views: &[], posture: NONE, test: steer },
    ];
    static SCOPED_GRANT: &[Rule] = &[
        Rule { name: "stub_scoped", shells: &[Shell::Bash], views: &[], posture: Posture::Advise, test: steer },
        Rule { name: "stub_rewrite", shells: &[Shell::Bash], views: &[], posture: NONE, test: rewrite },
        Rule { name: "stub_grant", shells: &[Shell::Bash], views: &[], posture: NONE, test: grant },
    ];
    static SCOPED_UNREAD: &[Rule] = &[
        Rule { name: "stub_scoped", shells: &[Shell::Bash], views: &[], posture: Posture::Advise, test: unread },
        Rule { name: "stub_grant", shells: &[Shell::Bash], views: &[], posture: NONE, test: grant },
    ];
    static SCOPED_DECLINE: &[Rule] = &[
        Rule { name: "stub_scoped", shells: &[Shell::Bash], views: &[], posture: Posture::Advise, test: decline },
        Rule { name: "stub_grant", shells: &[Shell::Bash], views: &[], posture: NONE, test: grant },
    ];
    static SCOPED_BLOCK: &[Rule] = &[
        Rule { name: "stub_scoped", shells: &[Shell::Bash], views: &[], posture: Posture::Advise, test: steer },
        Rule { name: "stub_grant", shells: &[Shell::Bash], views: &[], posture: NONE, test: grant },
        Rule { name: "stub_later", shells: &[Shell::Bash], views: &[], posture: Posture::Deny, test: later },
    ];
    static SCOPED_FAULT: &[Rule] = &[
        Rule { name: "stub_scoped", shells: &[Shell::Bash], views: &[], posture: Posture::Advise, test: fault },
    ];

    // spec: guard-kit/SPEC.md §The unread posture — off is a silent decline; advise notes every
    // unread rule and the walk goes on; refuse blocks at a deny row's position and advises an advise
    // row's; a selector row reads its selector's value
    #[test]
    fn an_unread_outcome_is_resolved_by_the_posture_and_the_row() {
        let _knobs = crate::knobenv::lock();
        let mut host = Host::load(false).expect("the guard's knobs load");
        let dir = crate::scratch::temp(format!("unread-engine-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch dir");
        host.unread_log = crate::walk::child(&dir, "unread.log").to_string_lossy().into_owned();
        let reader = super::super::bash::Bash;
        let steer = Some(Verdict::Block("stub".to_string()));
        let ask = |host: &Host, table: &'static [Rule]| {
            let mut notes = Vec::new();
            let v = decide_over(table, &reader, Shell::Bash, host, &Cmd::new("ls"), &mut notes);
            (v, notes.len())
        };
        host.unread_posture = "off".to_string();
        assert_eq!(ask(&host, UNREAD), (steer.clone(), 0));
        host.unread_posture = "advise".to_string();
        assert_eq!(ask(&host, UNREAD), (steer.clone(), 2));
        host.unread_posture = "refuse".to_string();
        let (v, notes) = ask(&host, UNREAD);
        assert!(matches!(&v, Some(Verdict::Block(m)) if m.contains("`stub_deny` cannot read")), "{:?}", v);
        assert_eq!(notes, 1);
        host.set_selector(Selector::InlineEval, "off");
        assert_eq!(ask(&host, SELECTED), (steer.clone(), 0));
        host.set_selector(Selector::InlineEval, "advise");
        assert_eq!(ask(&host, SELECTED), (steer.clone(), 1));
        host.set_selector(Selector::InlineEval, "block");
        assert!(matches!(ask(&host, SELECTED).0, Some(Verdict::Block(m)) if m.contains("stub_selector")));
        let log = std::fs::read_to_string(&host.unread_log).expect("the unread log is written");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            log.lines().collect::<Vec<_>>(),
            vec![
                "advised\tstub_advise\tls",
                "advised\tstub_deny\tls",
                "advised\tstub_advise\tls",
                "refused\tstub_deny\tls",
                "advised\tstub_selector\tls",
                "refused\tstub_selector\tls",
            ]
        );
    }

    // spec: guard-kit/SPEC.md §The session scope — on a main call for a child-only rule, and on every
    // call for one turned off, the rule abstains silently and withholds every later grant and rewrite
    // where it would have decided or is unread, and leaves a later block and a view fault standing
    #[test]
    fn a_rule_out_of_scope_abstains_and_withholds_later_grants() {
        let _knobs = crate::knobenv::lock();
        let mut host = Host::load(false).expect("the guard's knobs load");
        host.unread_posture = "advise".to_string();
        host.unread_log = String::new();
        let reader = super::super::bash::Bash;
        let ask = |host: &Host, table: &'static [Rule]| {
            let mut notes = Vec::new();
            let v = decide_over(table, &reader, Shell::Bash, host, &Cmd::new("ls"), &mut notes);
            (v, notes.len())
        };
        let stub = Some(Verdict::Block("stub".to_string()));
        let allowed = Some(Verdict::Allow("stub".to_string()));
        host.session = Session::Main;
        assert_eq!(ask(&host, SCOPED_GRANT), (stub.clone(), 0), "an unset list scopes nothing");
        host.child_only_rules = vec!["stub_scoped".to_string()];
        for judged in [Session::Child, Session::Unreadable] {
            host.session = judged;
            assert_eq!(ask(&host, SCOPED_GRANT), (stub.clone(), 0), "{:?}", judged);
            assert_eq!(ask(&host, SCOPED_UNREAD), (allowed.clone(), 1), "{:?}", judged);
        }
        host.session = Session::Main;
        assert_eq!(ask(&host, SCOPED_GRANT), (None, 0));
        assert_eq!(ask(&host, SCOPED_UNREAD), (None, 0));
        assert_eq!(ask(&host, SCOPED_DECLINE), (allowed, 0));
        assert_eq!(ask(&host, SCOPED_BLOCK), (Some(Verdict::Block("later".to_string())), 0));
        assert!(matches!(ask(&host, SCOPED_FAULT).0, Some(Verdict::Advise(m)) if m.contains("internal fault")));
        (host.child_only_rules, host.off_rules) = (Vec::new(), vec!["stub_scoped".to_string()]);
        for class in [Session::Child, Session::Main, Session::Unreadable] {
            host.session = class;
            assert_eq!(ask(&host, SCOPED_GRANT), (None, 0), "{:?}", class);
            assert_eq!(ask(&host, SCOPED_UNREAD), (None, 0), "{:?}", class);
            assert_eq!(ask(&host, SCOPED_BLOCK), (Some(Verdict::Block("later".to_string())), 0), "{:?}", class);
        }
    }

    // spec: guard-kit/SPEC.md §The unread posture — each selector owns its own knob and its own slot
    // in the host, so setting one leaves the other as loaded
    #[test]
    fn each_selector_reads_and_writes_its_own_slot() {
        let _knobs = crate::knobenv::lock();
        let mut host = Host::load(false).expect("the guard's knobs load");
        for (i, s) in Selector::ALL.into_iter().enumerate() {
            assert_eq!(s as usize, i);
        }
        assert_ne!(Selector::ExecOverwrite.knob(), Selector::InlineEval.knob());
        let exec = host.selector(Selector::ExecOverwrite).to_string();
        host.set_selector(Selector::InlineEval, "probe");
        assert_eq!(host.selector(Selector::InlineEval), "probe");
        assert_eq!(host.selector(Selector::ExecOverwrite), exec);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the engine holds the literal test over every
    // grant verdict, so a rule that omits it grants nothing outside it and a later rule still reads
    // the call.
    #[test]
    fn a_grant_on_a_call_the_literal_test_refuses_is_a_decline() {
        let _knobs = crate::knobenv::lock();
        let host = Host::load(false).expect("the guard's knobs load");
        let reader = super::super::bash::Bash;
        let ask = |table: &'static [Rule], c: &str| decide_over(table, &reader, Shell::Bash, &host, &Cmd::new(c), &mut Vec::new());
        assert_eq!(ask(GRANTS, "echo a >> .tmp/j.md"), Some(Verdict::Allow("stub".to_string())));
        for refused in [
            "echo \"a b\" >> .tmp/j.md",
            "echo 'a' >> .tmp/j.md",
            "echo a\\ b >> .tmp/j.md",
            "ls .tmp/o*",
            "ls .tmp/o?",
            "ls .tmp/[ab]",
            "ls ~/x",
            "echo $HOME",
            "echo `x`",
            "cat <<EOF\nx\nEOF",
            "cat <<<x",
            "ls\r",
            "(ls)",
        ] {
            assert_eq!(ask(GRANTS, refused), None, "{:?}", refused);
            assert_eq!(ask(STEERS, refused), Some(Verdict::Block("stub".to_string())), "{:?}", refused);
        }
        for literal in ["until [ -f .tmp/x ]; do sleep 5; done", "[[ -f .tmp/x ]]", "ls .tmp/a~ a=b"] {
            assert_eq!(ask(GRANTS, literal), Some(Verdict::Allow("stub".to_string())), "{:?}", literal);
        }
    }

    fn grant_uncommented(ctx: &Ctx) -> Decided {
        if ctx.raw(ctx.cmd())?.contains('#') {
            return Ok(None);
        }
        grant(ctx)
    }

    fn block_naming(ctx: &Ctx, word: &str) -> Decided {
        if !ctx.raw(ctx.cmd())?.contains(word) {
            return Ok(None);
        }
        steer(ctx)
    }

    fn block_touch(ctx: &Ctx) -> Decided {
        block_naming(ctx, "touch")
    }

    fn block_make(ctx: &Ctx) -> Decided {
        block_naming(ctx, "make")
    }

    // spec: guard-kit/SPEC.md §The reader and its views — every rule judges the call with its comments
    // dropped, and a grant is held to the call as received too, so a comment widens none
    #[test]
    fn a_dropped_comment_hides_no_line_and_widens_no_grant() {
        static COMMENTED: &[Rule] = &[
            Rule { name: "stub_touch", shells: &[Shell::Bash], views: &[View::Raw], posture: NONE, test: block_touch },
            Rule { name: "stub_bare", shells: &[Shell::Bash], views: &[View::Raw], posture: NONE, test: grant_uncommented },
        ];
        static PLAIN: &[Rule] = &[Rule { name: "stub_grant", shells: &[Shell::Bash], views: &[], posture: NONE, test: grant }];
        let _knobs = crate::knobenv::lock();
        let host = Host::load(false).expect("the guard's knobs load");
        let reader = super::super::bash::Bash;
        let ask = |table: &'static [Rule], c: &str| decide_over(table, &reader, Shell::Bash, &host, &Cmd::new(c), &mut Vec::new());
        let (blocked, allowed) = (Some(Verdict::Block("stub".to_string())), Some(Verdict::Allow("stub".to_string())));
        static TOUCHED: &[Rule] = &[
            Rule { name: "stub_touch", shells: &[Shell::Bash], views: &[View::Raw], posture: NONE, test: block_touch },
            Rule { name: "stub_grant", shells: &[Shell::Bash], views: &[], posture: NONE, test: grant },
            Rule { name: "stub_make", shells: &[Shell::Bash], views: &[View::Raw], posture: NONE, test: block_make },
        ];
        assert_eq!(ask(TOUCHED, "ls a # b"), allowed);
        assert_eq!(ask(TOUCHED, "ls a # touch b"), None, "a grant on a call another rule blocks as received is a decline");
        assert_eq!(ask(TOUCHED, "make a # touch b"), blocked, "and the walk goes on past it");
        assert_eq!(ask(COMMENTED, "ls # touch a"), None, "a word in a comment is judged by no rule");
        assert_eq!(ask(COMMENTED, "# it's\ntouch a"), blocked);
        assert_eq!(ask(COMMENTED, "ls a"), allowed);
        assert_eq!(ask(COMMENTED, "ls a # b"), None, "a grant given without the comment alone is a decline");
        assert_eq!(ask(PLAIN, "ls a # b"), allowed, "a grant given on both texts stands");
        assert_eq!(ask(PLAIN, "ls a # it's"), None, "the literal test reads the call as received");
        static RESPELT: &[Rule] = &[
            Rule { name: "stub_rewrite", shells: &[Shell::Bash], views: &[View::Raw], posture: NONE, test: rewrite_uncommented },
            Rule { name: "stub_grant", shells: &[Shell::Bash], views: &[], posture: NONE, test: grant },
        ];
        assert_eq!(ask(RESPELT, "ls a"), Some(Verdict::Rewrite("ls".to_string(), "stub".to_string())));
        assert_eq!(ask(RESPELT, "ls a # b"), blocked, "a rewrite whose rule blocks the call as received blocks");
        assert_eq!(ask(&RESPELT[1..], "ls a # b"), allowed);
    }

    fn rewrite_uncommented(ctx: &Ctx) -> Decided {
        if ctx.raw(ctx.cmd())?.contains('#') {
            return steer(ctx);
        }
        rewrite(ctx)
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `bounded_wait`'s arm (B) record statement is the
    // literal test's one exemption, byte for byte, and the rest of the call stays held to the test
    #[test]
    fn the_record_template_alone_is_set_aside_for_bounded_wait() {
        let launch = "git status > .tmp/k.log 2>&1 & echo \"pid=$! run=k\" > .tmp/k.run; wait; rm -f .tmp/k.run";
        assert!(literal_call("bounded_wait", launch));
        assert!(!literal_call("bounded_write", launch), "the exemption is rule `bounded_wait`'s alone");
        for off in [
            "git status > .tmp/k.log 2>&1 & echo  \"pid=$! run=k\" > .tmp/k.run; wait",
            "git status > .tmp/k.log 2>&1 & echo \"pid=$! run=k\" >.tmp/k.run; wait",
            "git \"status\" > .tmp/k.log 2>&1 & echo \"pid=$! run=k\" > .tmp/k.run; wait",
            "git status > .tmp/k.log 2>&1 & echo \"pid=$! run=k\" > .tmp/k.run; wait; rm -f .tmp/*.run",
        ] {
            assert!(!literal_call("bounded_wait", off), "{:?}", off);
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — arm (B0)'s tree statement is read without its quote
    // pair, so its path is held to the literal test and the statement is set aside nowhere else
    #[test]
    fn the_tree_statement_is_literal_but_for_its_quote_pair() {
        let head = "git status > .tmp/k.log 2>&1 & echo \"pid=$! run=k\" > .tmp/k.run; ";
        let treed = format!("{}echo \"tree=/r/w\" >> .tmp/k.run; wait; rm -f .tmp/k.run", head);
        assert!(literal_call("bounded_wait", &treed));
        let whole = format!("{}echo \"tree=\" >> .tmp/k.run; wait; rm -f .tmp/k.run", head);
        assert!(literal_call("bounded_wait", &whole), "the whole-clone statement is set aside as `echo tree= >> <path>`");
        for off in [
            "echo \"tree=/r/w*\" >> .tmp/k.run; wait",
            "echo \"tree=/r/$w\" >> .tmp/k.run; wait",
            "echo \"tree=/r/(w)\" >> .tmp/k.run; wait",
            "echo \"tree=/r/w\" >> .tmp/j.run; wait",
            "echo \"tree=/r/w\" > .tmp/k.run; wait",
            "echo 'tree=/r/w' >> .tmp/k.run; wait",
            "wait; echo \"tree=/r/w\" >> .tmp/k.run",
        ] {
            assert!(!literal_call("bounded_wait", &format!("{}{}", head, off)), "{:?}", off);
        }
    }
}
