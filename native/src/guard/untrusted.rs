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
        let base = base(program, powershell);
        self.handlers.iter().any(|h| *h == base || (powershell && h.eq_ignore_ascii_case(&base)))
    }

    // spec: guard-kit/SPEC.md §The rule roster — a program the shipped roster lists and the project's own
    // leaves out; `xargs` reads its input whatever the roster holds, and an empty roster has its own sentence
    fn leaves_out(&self, program: &str, powershell: bool) -> bool {
        let Ok((_, _, Value::Scalar(shipped))) = knobs::default_of(HANDLERS) else { return false };
        let shipped = Config { handlers: shipped.split_whitespace().map(String::from).collect(), ..Config::default() };
        base(program, powershell) != "xargs"
            && !self.handlers.is_empty()
            && !self.handler(program, powershell)
            && shipped.handler(program, powershell)
    }
}

fn base(program: &str, powershell: bool) -> String {
    if !powershell {
        return program.rsplit('/').next().unwrap_or(program).to_string();
    }
    let base = program.rsplit(['/', '\\']).next().unwrap_or(program).to_ascii_lowercase();
    base.strip_suffix(".exe").unwrap_or(&base).to_string()
}

// spec: guard-kit/SPEC.md §The rule roster — what a handler's option does with its value; `Keyword` is
// an `-o` value, a keyword and its argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Takes {
    Nothing,
    Data,
    Command,
    File,
    Keyword,
}

// spec: guard-kit/SPEC.md §The rule roster — one handler's row of the option table with its inert
// options: a short option is one letter, a long one its name less the dashes, blank-separated.
pub struct Row {
    program: &'static str,
    command: &'static str,
    file: &'static str,
    keyword: &'static str,
    data: &'static str,
    flags: &'static str,
    variables: &'static [&'static [&'static str]],
    // spec: guard-kit/SPEC.md §The rule roster — the second operand opens a remote command.
    pub remote: bool,
}

const SSH_VARIABLES: &[&str] = &["SSH_ASKPASS", "SSH_SK_HELPER"];

const ROWS: &[Row] = &[
    Row {
        program: "rsync",
        command: "e rsh rsync-path",
        file: "config",
        keyword: "",
        data: "B M T @ f address backup-dir block-size bwlimit cc checksum-choice checksum-seed chmod chown \
               compare-dest compress-choice compress-level compress-threads confine-root contimeout copy-as copy-dest \
               debug dparam early-input exclude exclude-from files-from filter groupmap iconv include include-from info \
               link-dest log-file log-file-format log-format max-alloc max-delete max-size min-size modify-window nice \
               only-write-batch out-format outbuf partial-dir password-file port protocol read-batch remote-option \
               skip-compress sockopts stderr stop-after stop-at suffix temp-dir time-limit timeout usermap write-batch \
               zc zl zt",
        flags: "0 4 6 8 A C D E F H I J K L N O P R S U V W X a b c d g h i k l m n o p q r s t u v x y z \
                8-bit-output acls append append-verify archive atimes backup blocking-io cache checksum compress \
                copy-devices copy-dirlinks copy-links copy-unsafe-links crtimes cvs-exclude daemon del delay-symlinks \
                delay-updates delete delete-after delete-before delete-delay delete-during delete-excluded \
                delete-missing-args detach devices dirs drop-D dry-run executability existing extended-attributes \
                fake-super force from0 fsync fuzzy group hard-links help human-readable i-d i-r ignore-errors \
                ignore-existing ignore-missing-args ignore-non-existing ignore-times implied-dirs inc-recursive inplace \
                insecure-links ipv4 ipv6 itemize-changes keep-dirlinks links list-only mkpath motd msgs2stderr \
                munge-links new-compress numeric-ids old-args old-compress old-d old-dirs omit-dir-times \
                omit-link-times one-file-system open-noatime owner partial perms preallocate print-flist-chunk-size \
                progress protect-args prune-empty-dirs qsort quiet recursive relative remove-sent-files \
                remove-source-files safe-links secluded-args sender server size-only sparse specials stats super \
                syslog-trace times trust-sender update verbose version whole-file write-devices xattrs \
                no-8 no-8-bit-output no-A no-D no-H no-J no-N no-O no-R no-S no-U no-W no-X no-acls no-append \
                no-atimes no-backup no-blocking-io no-bwlimit no-c no-cache no-checksum no-compress no-contimeout \
                no-crtimes no-d no-delay-symlinks no-delay-updates no-detach no-devices no-dirs no-drop-D no-force \
                no-from0 no-fuzzy no-g no-group no-h no-hard-links no-human-readable no-i no-i-d no-i-r no-iconv \
                no-ignore-errors no-implied-dirs no-inc-recursive no-inplace no-insecure-links no-itemize-changes \
                no-l no-links no-m no-mkpath no-motd no-msgs2stderr no-munge-links no-nice no-numeric-ids no-o \
                no-old-args no-omit-dir-times no-omit-link-times no-one-file-system no-open-noatime no-owner no-p \
                no-partial no-perms no-progress no-protect-args no-prune-empty-dirs no-r no-recursive no-relative \
                no-s no-secluded-args no-sparse no-specials no-super no-t no-timeout no-times no-v no-verbose \
                no-whole-file no-write-devices no-x no-xattrs no-y no-z",
        variables: &[&["RSYNC_RSH", "RSYNC_CONNECT_PROG", "RSYNC_SHELL"], SSH_VARIABLES],
        remote: false,
    },
    Row {
        program: "scp",
        command: "S D",
        file: "F",
        keyword: "o",
        data: "J P X c i l",
        flags: "3 4 6 A B C O R T p q r v",
        variables: &[SSH_VARIABLES],
        remote: false,
    },
    Row {
        program: "sftp",
        command: "S D",
        file: "F b",
        keyword: "o",
        data: "B J P R X c i l s",
        flags: "4 6 A C N a f p q r v",
        variables: &[SSH_VARIABLES],
        remote: false,
    },
    Row {
        program: "ssh",
        command: "",
        file: "F I",
        keyword: "o",
        data: "B D E J L O P Q R S W b c e i l m p w",
        flags: "4 6 A C G K M N T V X Y Z a f g k n q s t v x y",
        variables: &[SSH_VARIABLES],
        remote: true,
    },
];

impl Row {
    // spec: guard-kit/SPEC.md §The rule roster — a program is compared as the handler roster compares it.
    pub fn of(program: &str, powershell: bool) -> Option<&'static Row> {
        let base = base(program, powershell);
        ROWS.iter().find(|r| r.program == base)
    }

    // spec: guard-kit/SPEC.md §The rule roster — a long option is matched whole; `None` is one the
    // table does not know.
    pub fn takes(&self, option: &str) -> Option<Takes> {
        [
            (self.command, Takes::Command),
            (self.file, Takes::File),
            (self.keyword, Takes::Keyword),
            (self.data, Takes::Data),
            (self.flags, Takes::Nothing),
        ]
        .into_iter()
        .find_map(|(names, takes)| names.split_whitespace().any(|n| n == option).then_some(takes))
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the programs whose operand can name another host's
    // path beside a local one
    pub fn copies_remotely(&self) -> bool {
        matches!(self.program, "rsync" | "scp")
    }

    pub fn variable(&self, name: &str) -> bool {
        self.variables.iter().any(|v| v.contains(&name))
    }
}

// spec: guard-kit/SPEC.md §The rule roster — a reader's options whose value names a file behind an `@`, by
// where the sign stands: opening the value, behind a name, or opening a part of a form field, where `<`
// names one too. `valued` holds the short options that take any other value.
pub struct Signed {
    program: &'static str,
    whole: &'static str,
    named: &'static str,
    form: &'static str,
    valued: &'static str,
}

const SIGNED: &[Signed] = &[
    Signed {
        program: "curl",
        whole: "d data data-ascii data-binary json H header proxy-header w write-out url httpsig-key",
        named: "data-urlencode url-query variable",
        form: "F form",
        valued: "AbcCDeEhKmoPQrtTuUxXyYz",
    },
    Signed { program: "gh", whole: "", named: "", form: "F field", valued: "fHpqtX" },
];

impl Signed {
    pub fn of(program: &str, powershell: bool) -> Option<&'static Signed> {
        let base = base(program, powershell);
        SIGNED.iter().find(|r| r.program == base)
    }

    // spec: guard-kit/SPEC.md §The rule roster — the files the words name behind a sign, each with the
    // index of the word that holds it and its option; none behind `--`, and `-` is the input
    pub fn files<'w>(&self, ws: &[&'w str]) -> Vec<(usize, String, &'w str)> {
        let mut out = Vec::new();
        let mut i = 0usize;
        while let Some(v) = ws.get(i).copied().filter(|v| *v != "--") {
            i += 1;
            let (dashes, option, attached) = if let Some(long) = v.strip_prefix("--") {
                let (name, value) = long.split_once('=').map_or((long, None), |(n, a)| (n, Some(a)));
                ("--", name.strip_prefix("expand-").unwrap_or(name), value)
            } else if let Some(cluster) = v.strip_prefix('-') {
                let takes = |c: char| self.valued.contains(c) || self.reads(&c.to_string()).is_some();
                let Some((at, c)) = cluster.char_indices().find(|(_, c)| takes(*c)) else { continue };
                let (option, glued) = cluster[at..].split_at(c.len_utf8());
                ("-", option, Some(glued).filter(|g| !g.is_empty()))
            } else {
                continue;
            };
            let read = self.reads(option);
            if read.is_none() && dashes == "--" {
                continue;
            }
            i += usize::from(attached.is_none());
            let Some(value) = attached.or_else(|| ws.get(i - 1).copied()) else { break };
            let files = read.map_or_else(Vec::new, |read| read(value)).into_iter().filter(|f| !matches!(*f, "" | "-"));
            out.extend(files.map(|f| (i - 1, format!("{}{}", dashes, option), f)));
        }
        out
    }

    fn reads(&self, option: &str) -> Option<Read> {
        [(self.whole, signed_whole as Read), (self.named, signed_named), (self.form, signed_form)]
            .into_iter()
            .find_map(|(names, read)| names.split_whitespace().any(|n| n == option).then_some(read))
    }
}

type Read = fn(&str) -> Vec<&str>;

fn signed_whole(value: &str) -> Vec<&str> {
    value.strip_prefix('@').into_iter().collect()
}

fn signed_named(value: &str) -> Vec<&str> {
    value.find(['@', '=']).and_then(|at| value[at..].strip_prefix('@')).into_iter().collect()
}

// spec: guard-kit/SPEC.md §The rule roster — a form field's parts stand apart by `;`, and the files of one
// by `,`, either quoted
fn signed_form(value: &str) -> Vec<&str> {
    let files = value.split(';').filter_map(|part| part.split_once('=')?.1.trim_start().strip_prefix(['@', '<']));
    files.flat_map(|f| f.split(',')).map(|f| f.trim_matches('"')).collect()
}

// spec: guard-kit/SPEC.md §The rule roster — the git subcommands that take a message, each with the short
// options that take no value and may stand ahead of `m` in a cluster
const MESSAGES: &[(&str, &str)] = &[("commit", "aeinopqsvz"), ("tag", "aefs"), ("merge", "enq"), ("notes", "f"), ("stash", "akpqSu")];

// spec: guard-kit/SPEC.md §The rule roster — the arms of the gate binary whose every word is prose
pub const PROSE_ARMS: &[&str] = &["--emit-file-gap", "--emit-file-consult", "--emit-file-survey", "--emit-journal", "--emit-kfric"];

// spec: guard-kit/SPEC.md §The rule roster — the indexes of a git subcommand's words that hold its message,
// `ws` opening at the subcommand; none behind `--`
pub fn message_words(ws: &[&str]) -> Vec<usize> {
    let Some((_, flags)) = ws.first().and_then(|sub| MESSAGES.iter().find(|(name, _)| name == sub)) else { return Vec::new() };
    let mut out = Vec::new();
    let mut i = 1usize;
    while let Some(v) = ws.get(i).filter(|v| **v != "--") {
        let glued = v.strip_prefix('-').and_then(|c| c.trim_start_matches(|f| flags.contains(f)).strip_prefix('m'));
        if *v == "--message" || glued == Some("") {
            i += 1;
            out.push(i);
        } else if v.starts_with("--message=") || glued.is_some() {
            out.push(i);
        }
        i += 1;
    }
    out
}

// spec: guard-kit/SPEC.md §The rule roster — an `-o` keyword's argument by keyword, read without regard
// to case; `None` is one whose argument is code text.
pub fn keyword_takes(keyword: &str) -> Option<Takes> {
    const TABLE: &[(&str, Takes)] = &[
        ("ProxyCommand LocalCommand KnownHostsCommand", Takes::Command),
        ("PKCS11Provider SecurityKeyProvider XAuthLocation Include", Takes::File),
        (
            "IdentityFile CertificateFile UserKnownHostsFile GlobalKnownHostsFile ControlPath IdentityAgent RevokedHostKeys",
            Takes::Data,
        ),
    ];
    TABLE.iter().find_map(|(names, takes)| names.split_whitespace().any(|n| n.eq_ignore_ascii_case(keyword)).then_some(*takes))
}

// spec: guard-kit/SPEC.md §The rule roster — what a loader variable's value holds; a library with no `/`
// is searched for, never a path.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holds {
    Libraries,
    Directories,
    One,
}

type Apart = fn(char) -> bool;

// spec: guard-kit/SPEC.md §The rule roster — the loader variables, blank-separated, with what sets the
// elements of the value apart; `ENV` is off the table, since only an interactive shell reads it.
const LOADERS: &[(&str, Holds, Apart)] = &[
    ("LD_PRELOAD", Holds::Libraries, |c| c == ':' || c.is_whitespace()),
    ("LD_AUDIT DYLD_INSERT_LIBRARIES", Holds::Libraries, |c| c == ':'),
    ("LD_LIBRARY_PATH", Holds::Directories, |c| matches!(c, ':' | ';')),
    (
        "PATH DYLD_LIBRARY_PATH DYLD_FALLBACK_LIBRARY_PATH DYLD_VERSIONED_LIBRARY_PATH DYLD_FRAMEWORK_PATH \
         DYLD_FALLBACK_FRAMEWORK_PATH DYLD_VERSIONED_FRAMEWORK_PATH",
        Holds::Directories,
        |c| c == ':',
    ),
    ("BASH_ENV ZDOTDIR", Holds::One, |_| false),
];

// spec: guard-kit/SPEC.md §The rule roster — a value cut into its elements, never inside an expansion.
fn elements(value: &str, apart: Apart) -> Vec<&str> {
    let (mut out, mut from, mut depth, mut tick) = (Vec::new(), 0usize, 0usize, false);
    let mut before = ' ';
    for (at, c) in value.char_indices() {
        match c {
            '`' => tick = !tick,
            '{' | '(' if depth > 0 || before == '$' => depth += 1,
            '}' | ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 && !tick && apart(c) => {
                out.push(&value[from..at]);
                from = at + c.len_utf8();
            }
            _ => {}
        }
        before = c;
    }
    out.push(&value[from..]);
    out
}

// spec: guard-kit/SPEC.md §The rule roster — an assignment word of a loader variable: its name and the
// elements of its value that name a path. `None` is any other word.
pub fn loaded(word: &str) -> Option<(&str, Vec<&str>)> {
    let (name, value) = word.split_once('=')?;
    let (name, joins) = name.strip_suffix('+').map_or((name, false), |n| (n, true));
    let &(_, holds, apart) = LOADERS.iter().find(|(names, ..)| names.split_whitespace().any(|n| n == name))?;
    let parts = elements(value, apart);
    let several = parts.len() > 1;
    let paths = parts
        .into_iter()
        .enumerate()
        .filter_map(|(k, e)| match e {
            "" => (several && holds == Holds::Directories && !(joins && k == 0)).then_some("."),
            _ if e.contains(['$', '`']) || (holds == Holds::Libraries && !e.contains('/')) => None,
            _ => Some(e),
        })
        .collect();
    Some((name, paths))
}

// spec: guard-kit/SPEC.md §Untrusted downloads — what a hit falls under, each as the knob holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Under {
    Root(String),
    Prefix(String),
}

// spec: guard-kit/SPEC.md §The rule roster — what handed the judged program over: an option or a
// variable, an option the table does not know beside the path, or a loader variable ahead of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Carrier {
    Named(String),
    Unknown(String),
    Loaded(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub path: String,
    pub under: Under,
    pub program: Option<String>,
    pub carrier: Option<Carrier>,
}

impl Hit {
    // spec: guard-kit/SPEC.md §The rule roster — the first program and carrier given, the innermost, stay.
    pub fn judged(mut self, program: &str) -> Hit {
        self.program.get_or_insert_with(|| program.to_string());
        self
    }

    pub fn carried(mut self, carrier: Carrier) -> Hit {
        self.carrier.get_or_insert(carrier);
        self
    }

    // spec: guard-kit/SPEC.md §The rule roster — whether the bundle path is the judged program's own, which
    // no roster entry clears
    fn is_program(&self, program: &str) -> bool {
        self.path == program && program.contains(['/', '\\'])
    }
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
        let hit = |under| Some(Hit { path: value.to_string(), under, program: None, carrier: None });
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

    // spec: guard-kit/SPEC.md §The rule roster — the same test over a word of a reader, whose short option
    // can hold the path as well.
    pub fn operand(&self, value: &str) -> Option<Hit> {
        self.word(value).or_else(|| self.glued(value))
    }

    // spec: guard-kit/SPEC.md §The rule roster — the value glued to a short option, which may close a
    // cluster: what stands behind each letter or digit the word opens with.
    fn glued(&self, value: &str) -> Option<Hit> {
        let cluster = value.strip_prefix('-')?;
        let letters = cluster.bytes().take_while(u8::is_ascii_alphanumeric).count();
        (1..=letters).map(|at| &cluster[at..]).filter(|v| !v.is_empty()).find_map(|v| self.path(v))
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
    refusal(hit, cfg, false)
}

// spec: guard-kit/SPEC.md §The rule roster — the same block in the shell whose names the roster is read by.
pub fn refusal(hit: &Hit, cfg: &Config, powershell: bool) -> String {
    let under = match &hit.under {
        Under::Root(r) => format!("it lies under the untrusted root '{}'", r),
        Under::Prefix(p) => format!("a component opens the untrusted prefix '{}'", p),
    };
    let judged = match (&hit.program, &hit.carrier) {
        (Some(p), None) => format!(" It reaches '{}', judged a reader.", p),
        (Some(p), Some(Carrier::Named(c))) => format!(" It reaches '{}', judged a reader, through '{}'.", p, c),
        (Some(p), Some(Carrier::Unknown(o))) => format!(" It stands beside '{}', an option of '{}' this guard does not know.", o, p),
        (Some(p), Some(Carrier::Loaded(v))) => format!(" It is loaded through '{}', ahead of '{}'.", v, p),
        (None, Some(Carrier::Loaded(v))) => format!(" It is loaded through '{}', set for the call's later commands.", v),
        (None, _) => String::new(),
    };
    let dropped = match (&hit.program, &hit.carrier) {
        (Some(p), None | Some(Carrier::Named(_))) if cfg.leaves_out(p, powershell) && !hit.is_program(p) => {
            format!(" '{}' is on the shipped default of {} and missing from this project's own list.", p, HANDLERS)
        }
        _ => String::new(),
    };
    let open = if cfg.handlers.is_empty() {
        format!("{} is empty, so every program here is refused it; guard-kit/templates/guard-config.knobs carries the default roster, commented", HANDLERS)
    } else {
        let held: Vec<String> = ["ls", "cp", "mv", "sha256sum"].iter().filter(|r| cfg.handler(r, false)).map(|r| format!("'{}'", r)).collect();
        let such = if held.is_empty() { String::new() } else { format!(", such as {},", held.join(", ")) };
        format!("a program listed there may take it here{} as the command's own program, not one behind 'env', 'sudo' or 'ssh'", such)
    };
    format!(
        "don't read '{}' on this host — {}.{}{} Copy it into an isolated environment and read it there, started by a fixed-argv wrapper of your own listed on {}, never by its runtime; {}.",
        hit.path, under, judged, dropped, HANDLERS, open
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
        for glued in ["-f/hm/u/Downloads/a", "-nf/hm/u/Downloads/a", "-0a~/Downloads/a", "-f../drop/a"] {
            assert!(b.operand(glued).is_some() && b.word(glued).is_none(), "{}", glued);
        }
        for other in ["-f/hm/u/a", "-f", "--f/hm/u/Downloads/a", "-fdrop/a", "f/hm/u/Downloads/a", "-"] {
            assert!(b.operand(other).is_none(), "{}", other);
        }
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
        let hit = Hit { path: "~/Downloads/a.json".into(), under: Under::Root("~/Downloads".into()), program: None, carrier: None };
        let of = |h: &[&str]| message(&hit, &Config { handlers: h.iter().map(|x| x.to_string()).collect(), ..Config::default() });
        let some = of(&["ls", "cp", "mybox"]);
        let own = of(&["mybox"]);
        let none = message(&hit, &Config::default());
        for m in [&some, &own, &none] {
            assert!(m.contains("fixed-argv wrapper of your own listed on GUARD_KIT_UNTRUSTED_HANDLERS, never by its runtime"), "{}", m);
        }
        assert!(some.contains("may take it here, such as 'ls', 'cp', as the command's own program") && !some.contains("is empty"), "{}", some);
        assert!(own.contains("may take it here as the command's own program, not one behind 'env', 'sudo' or 'ssh'."), "{}", own);
        assert!(none.contains("GUARD_KIT_UNTRUSTED_HANDLERS is empty") && none.contains("guard-kit/templates/guard-config.knobs"), "{}", none);
        assert!(!none.contains("may take it here"), "{}", none);
        assert!(!none.contains("judged"), "a read-tool hit names no program: {}", none);
    }

    // spec: guard-kit/SPEC.md §The rule roster — the block names the program judged a reader and what
    // handed it over, the innermost of each, or the option the table does not know
    #[test]
    fn the_block_names_the_program_and_its_carrier() {
        let hit = Hit { path: "/d/x".into(), under: Under::Root("/d".into()), program: None, carrier: None };
        let of = |h: Hit| message(&h, &Config::default());
        assert!(of(hit.clone().judged("jq")).contains(" It reaches 'jq', judged a reader. "));
        let named = hit.clone().judged("bash").carried(Carrier::Named("-e".into())).judged("rsync").carried(Carrier::Named("-exec".into()));
        assert!(of(named).contains(" It reaches 'bash', judged a reader, through '-e'. "));
        assert!(of(hit.clone().judged("rsync").carried(Carrier::Unknown("--zz".into()))).contains("beside '--zz', an option of 'rsync'"));
        let alone = of(hit.clone().carried(Carrier::Loaded("PATH".into())));
        assert!(alone.contains(" It is loaded through 'PATH', set for the call's later commands. "), "{}", alone);
        let loaded = of(hit.judged("cp").carried(Carrier::Loaded("LD_PRELOAD".into())));
        assert!(loaded.contains(" It is loaded through 'LD_PRELOAD', ahead of 'cp'. ") && !loaded.contains("judged"), "{}", loaded);
    }

    // spec: guard-kit/SPEC.md §The rule roster — a reader the project's roster leaves out of the shipped one
    // is named as such; a program on neither or both, `xargs`, any program under an empty roster, and one that
    // lies in the bundle itself are not
    #[test]
    fn the_block_names_a_shipped_handler_the_project_leaves_out() {
        let hit = Hit { path: "/d/x".into(), under: Under::Root("/d".into()), program: None, carrier: None };
        for (path, ps) in [("/d/rm", false), ("C:\\d\\rm.exe", true)] {
            let own = Hit { path: path.into(), ..hit.clone() }.judged(path).carried(Carrier::Named("-exec".into()));
            let m = refusal(&own, &Config { handlers: vec!["ls".into()], ..Config::default() }, ps);
            assert!(m.contains("judged a reader") && !m.contains("shipped default"), "{}", m);
        }
        let of = |h: &Hit, own: &[&str], ps: bool| refusal(h, &Config { handlers: own.iter().map(|x| x.to_string()).collect(), ..Config::default() }, ps);
        for (program, ps) in [("mv", false), ("/bin/mv", false), ("Copy-Item", true), ("MV.exe", true)] {
            let m = of(&hit.clone().judged(program), &["ls"], ps);
            let said = format!(" '{}' is on the shipped default of GUARD_KIT_UNTRUSTED_HANDLERS and missing from this project's own list. ", program);
            assert!(m.contains(&said), "{}", m);
        }
        for (program, own, ps) in [("jq", &["ls"][..], false), ("MV", &["ls"], false), ("mv", &["mv"], false), ("mv", &[], false), ("xargs", &["ls"], false)] {
            let m = of(&hit.clone().judged(program), own, ps);
            assert!(!m.contains("shipped default"), "{}", m);
        }
        for carrier in [Carrier::Loaded("PATH".into()), Carrier::Unknown("--zz".into())] {
            assert!(!of(&hit.clone().judged("mv").carried(carrier), &["ls"], false).contains("shipped default"));
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — each separator cuts its own variables alone, an empty
    // element is the working directory beside another and nothing alone, a library with no `/` and an
    // element holding an expansion name nothing
    #[test]
    fn a_loader_variable_is_read_by_its_elements() {
        for (word, want) in [
            ("LD_PRELOAD=/a:/b /c", &["/a", "/b", "/c"][..]),
            ("LD_PRELOAD=libm.so:./x.so", &["./x.so"]),
            ("LD_PRELOAD=", &[]),
            ("LD_PRELOAD=:", &[]),
            ("LD_AUDIT=/a:/b /c", &["/a", "/b /c"]),
            ("DYLD_INSERT_LIBRARIES=/a:b", &["/a"]),
            ("LD_LIBRARY_PATH=/a;b:/c", &["/a", "b", "/c"]),
            ("PATH=/a;b:c", &["/a;b", "c"]),
            ("PATH=", &[]),
            ("PATH=/a:", &["/a", "."]),
            ("PATH=/a::/b", &["/a", ".", "/b"]),
            ("PATH+=:/a", &["/a"]),
            ("PATH+=:", &["."]),
            ("PATH+=/a", &["/a"]),
            ("PATH=/a${PATH:+:$PATH}", &[]),
            ("PATH=/a:${PATH:+:$PATH}:/b", &["/a", "/b"]),
            ("PATH=$(x a:b):`y c:d`:/b", &["/b"]),
            ("DYLD_FALLBACK_FRAMEWORK_PATH=/a:/b", &["/a", "/b"]),
            ("BASH_ENV=/a:/b", &["/a:/b"]),
            ("ZDOTDIR=", &[]),
        ] {
            assert_eq!(loaded(word).map(|(_, e)| e).as_deref(), Some(want), "{}", word);
        }
        for off in ["FOO=/a", "ENV=/a", "MYPATH=/a", "PATH", "/a"] {
            assert!(loaded(off).is_none(), "{}", off);
        }
        assert_eq!(loaded("PATH+=:/a").map(|(n, _)| n), Some("PATH"));
        let c = cfg(&["drop"], &[]);
        let under = Bundles::new(&c, &Anchors { cwd: "/repo/drop/x", ..AT });
        let above = Bundles::new(&c, &AT);
        let hits = |b: &Bundles, word: &str| loaded(word).is_some_and(|(_, e)| e.iter().any(|p| b.path(p).is_some()));
        for word in ["PATH=bin:/usr/bin", "PATH=/usr/bin:", "LD_PRELOAD=./x.so", "BASH_ENV=rc"] {
            assert!(hits(&under, word) && !hits(&above, word), "{}", word);
        }
        assert!(!hits(&under, "PATH=/usr/bin") && !hits(&under, "PATH=") && !hits(&under, "PATH=/usr/bin:$PATH"));
        assert!(hits(&above, "PATH=/usr/bin:../drop"));
    }

    // spec: guard-kit/SPEC.md §The rule roster — a file is read behind the sign where the option loads one,
    // in each spelling it takes, and a literal value, another option's value and an operand name none
    #[test]
    fn a_sign_names_the_file_its_option_loads() {
        for (line, want) in [
            ("-d @a u", &["-d a"][..]),
            ("-d@a u", &["-d a"]),
            ("-sSd @a u", &["-d a"]),
            ("--data-binary @a", &["--data-binary a"]),
            ("--json=@a", &["--json a"]),
            ("--expand-data @a", &["--data a"]),
            ("--data-urlencode n@a", &["--data-urlencode a"]),
            ("--data-urlencode @a", &["--data-urlencode a"]),
            ("--data-urlencode n=b@a", &[]),
            ("-F n=@a;type=x", &["-F a"]),
            ("-F n=<a", &["-F a"]),
            ("-F n=@\"a,b\";headers=@c", &["-F a", "-F b", "-F c"]),
            ("-F n=@a -d @b", &["-F a", "-d b"]),
            ("-F n=u@a", &[]),
            ("-d @-", &[]),
            ("-d x@a", &[]),
            ("--data-raw @a", &[]),
            ("--form-string n=@a", &[]),
            ("-od @a", &[]),
            ("-X -d @a", &[]),
            ("-- -d @a", &[]),
            ("@a", &[]),
            ("-d", &[]),
        ] {
            let ws: Vec<&str> = line.split(' ').collect();
            let curl = Signed::of("/usr/bin/curl", false).expect("curl has a row");
            let got: Vec<String> = curl.files(&ws).into_iter().map(|(_, o, f)| format!("{} {}", o, f)).collect();
            assert_eq!(got, want, "{}", line);
        }
        let gh = Signed::of("gh", false).expect("gh has a row");
        assert_eq!(gh.files(&["api", "x", "-F", "body=@a"]), [(3, "-F".to_string(), "a")]);
        assert!(gh.files(&["api", "x", "-f", "body=@a"]).is_empty());
        assert!(Signed::of("CURL.exe", true).is_some() && Signed::of("wget", false).is_none());
    }

    // spec: guard-kit/SPEC.md §The rule roster — a message option's value in each spelling, under a
    // subcommand that takes one, and no other word
    #[test]
    fn a_message_word_is_the_message_options_value() {
        for (line, want) in [
            ("commit -m x -m y f", &[2usize, 4][..]),
            ("commit -am x", &[2]),
            ("commit -mx", &[1]),
            ("commit --message x --message=y", &[2, 3]),
            ("tag -am x v1", &[2]),
            ("notes add -m x", &[3]),
            ("stash push -m x", &[3]),
            ("commit -Fm x", &[]),
            ("commit -um x", &[]),
            ("merge -sm x", &[]),
            ("commit -- -m x", &[]),
            ("commit f", &[]),
            ("checkout -m x", &[]),
        ] {
            assert_eq!(message_words(&line.split(' ').collect::<Vec<_>>()), want, "{}", line);
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — an option stands in one list of its row, so no list
    // shadows another, and a long option is matched whole
    #[test]
    fn a_row_holds_each_option_once() {
        let mut held = 0usize;
        for r in ROWS {
            let mut seen = std::collections::BTreeSet::new();
            for n in [r.command, r.file, r.keyword, r.data, r.flags].iter().flat_map(|l| l.split_whitespace()) {
                assert!(seen.insert(n), "{} {}", r.program, n);
                held += 1;
            }
        }
        assert!(held > 0);
        let rsync = Row::of("/usr/bin/rsync", false).expect("rsync has a row");
        assert_eq!(rsync.takes("rsh"), Some(Takes::Command));
        assert_eq!(rsync.takes("rs"), None);
        assert!(Row::of("RSYNC.exe", true).is_some() && Row::of("RSYNC", false).is_none());
        assert_eq!(keyword_takes("proxycommand"), Some(Takes::Command));
        assert_eq!(keyword_takes("Match"), None);
    }
}
