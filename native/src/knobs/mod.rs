// spec: gate-sdk/SPEC.md §lib/gate.sh — a knob has exactly one producer: its owning kit's defaults
// table and knob files, resolved here
use crate::knobfile::{self, Form};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

pub mod canon_kit;
pub mod context_kit;
pub mod dead_path;
pub mod delegation_kit;
pub mod doctrine_kit;
pub mod drift_kit;
pub mod evidence_kit;
pub mod gate_sdk;
pub mod guard_kit;
pub mod lifecycle_kit;
pub mod queue_kit;
pub mod site_kit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Scalar,
    Indexed,
    Keyed,
}

impl Shape {
    pub fn word(self) -> &'static str {
        match self {
            Shape::Scalar => "scalar",
            Shape::Indexed => "indexed",
            Shape::Keyed => "keyed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Scalar(String),
    Indexed(Vec<String>),
    Keyed(Vec<(String, String)>),
}

impl Value {
    // spec: gate-sdk/SPEC.md §lib/gate.sh — the one serialization every in-process reader parses:
    // elements tab-joined, a keyed pair as `<key>=<value>`
    pub fn wire(&self) -> String {
        match self {
            Value::Scalar(s) => s.clone(),
            Value::Indexed(v) => v.join("\t"),
            Value::Keyed(m) => m
                .iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<_>>()
                .join("\t"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Env,
    Local,
    Tracked,
    Default,
    // spec: gate-sdk/SPEC.md §The knob file — the roster's stand-in for a locator input, `${NAME}`: a
    // derivation that probes the filesystem renders its first candidate rather than probe this path
    Placeholder,
}

impl Origin {
    // spec: gate-sdk/SPEC.md §The knob file — a consumer set the value: the environment or a file
    pub fn is_set(self) -> bool {
        matches!(self, Origin::Env | Origin::Local | Origin::Tracked)
    }
}

// spec: gate-sdk/SPEC.md §The knob file — a derived default is a function of already-resolved knobs,
// handed the resolver so it can ask a sibling's value and where that value came from
pub type Resolve<'a> = &'a dyn Fn(&str) -> Result<(Value, Origin), String>;

pub enum Default {
    Scalar(&'static str),
    Indexed(&'static [&'static str]),
    Keyed(&'static [(&'static str, &'static str)]),
    Derived(fn(Resolve) -> Result<Value, String>),
}

pub struct Row {
    pub name: &'static str,
    pub shape: Shape,
    pub default: Default,
    // spec: gate-sdk/SPEC.md §The knob file — every name a derived default reads, so the set is known
    // without running the derivation; empty on every other row
    pub inputs: &'static [&'static str],
    // spec: gate-sdk/SPEC.md §The knob file — an empty layered value answers the default on this row
    pub empty_takes_default: bool,
    // spec: gate-sdk/SPEC.md §The `# graph:` manifest — the named fields an indexed row's elements,
    // or a keyed row's `<key>=<value>` pairs, pack; `None` on a row whose element is itself the pattern
    pub packing: Option<&'static Packing>,
    // spec: gate-sdk/SPEC.md §The `# graph:` manifest — a scalar row whose value is a whitespace-joined
    // word list, which no `knob:` token can expand
    pub words: bool,
    // spec: gate-sdk/SPEC.md §The exemption-width policy — `None` outside the exemption class, else
    // the per-line valve its width refusal names, if any
    pub exemption: Option<Option<&'static str>>,
    // spec: gate-sdk/SPEC.md §Layout and configuration — the base a relative value joins onto
    pub anchor: Anchor,
    // spec: gate-sdk/SPEC.md §Layout and configuration — a derivation that stats or joins a path
    // from a root-anchored input reads that input anchored, where every other reads it as spelled
    pub inputs_anchored: bool,
    // spec: gate-sdk/SPEC.md §The knob file — an indexed row whose value is one command's argv
    pub command: bool,
    pub names: Names,
    // spec: gate-sdk/SPEC.md §The knob file — on a packed row, the one field the word is said of
    pub names_field: Option<&'static str>,
    // spec: gate-sdk/SPEC.md §The knob file — every reader of the row expands its value as a glob
    pub globs: bool,
}

// spec: gate-sdk/SPEC.md §The knob file — what a row's path value names, `Unsaid` on a row holding
// none, and `Silent` carrying why neither a refusal nor a report is owed
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Names {
    Unsaid,
    Input,
    ReaderRefuses,
    Reported,
    Corpus,
    Silent(&'static str),
}

pub const WRITTEN: &str = "a member or an earlier step writes it";
pub const EXCLUSION: &str = "it excludes, and an exclusion of nothing narrows nothing";
pub const COMPARED: &str = "its names are compared or searched for, never opened";
pub const NO_PATH: &str = "its value is no path";
pub const ABSENCE_MEANT: &str = "its SPEC section gives the absence a meaning";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Subject,
    Root,
    // spec: gate-sdk/SPEC.md §Layout and configuration — a roster mixing the subject's surfaces with
    // the project's state: each element under the workflow directory anchors at the root
    WorkflowElements,
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — an element's field separator, each field's name
// with its list separator where the field is a list, and the keyed knob whose keys the first field
// is, where the member's walk splits there rather than at the first separator
pub struct Packing {
    pub sep: char,
    pub fields: &'static [(&'static str, Option<char>)],
    pub head: Option<&'static str>,
}

// spec: gate-sdk/SPEC.md §check-config-surface — an element opening with one of `heads` and the
// separator splits after the longest such head, the one split the gate and its projection share
pub fn split_at_head<'a>(element: &'a str, heads: &[&str], sep: char) -> Option<(&'a str, &'a str)> {
    heads
        .iter()
        .filter(|h| element.len() > h.len() && element.starts_with(**h) && element[h.len()..].starts_with(sep))
        .max_by_key(|h| h.len())
        .map(|h| (&element[..h.len()], &element[h.len() + sep.len_utf8()..]))
}

impl Row {
    const fn plain(name: &'static str, shape: Shape, default: Default) -> Row {
        Row { name, shape, default, inputs: &[], empty_takes_default: false, packing: None, words: false, exemption: None, anchor: Anchor::Subject, inputs_anchored: false, command: false, names: Names::Unsaid, names_field: None, globs: false }
    }

    pub const fn scalar(name: &'static str, v: &'static str) -> Row {
        Row::plain(name, Shape::Scalar, Default::Scalar(v))
    }

    pub const fn indexed(name: &'static str, v: &'static [&'static str]) -> Row {
        Row::plain(name, Shape::Indexed, Default::Indexed(v))
    }

    pub const fn keyed(name: &'static str, v: &'static [(&'static str, &'static str)]) -> Row {
        Row::plain(name, Shape::Keyed, Default::Keyed(v))
    }

    pub const fn derived(
        name: &'static str,
        shape: Shape,
        f: fn(Resolve) -> Result<Value, String>,
        inputs: &'static [&'static str],
    ) -> Row {
        Row { inputs, ..Row::plain(name, shape, Default::Derived(f)) }
    }

    pub const fn empty_takes_default(self) -> Row {
        Row { empty_takes_default: true, ..self }
    }

    pub const fn packed(self, packing: &'static Packing) -> Row {
        Row { packing: Some(packing), ..self }
    }

    pub const fn words(self) -> Row {
        Row { words: true, ..self }
    }

    pub const fn at_root(self) -> Row {
        Row { anchor: Anchor::Root, ..self }
    }

    pub const fn workflow_elements_at_root(self) -> Row {
        Row { anchor: Anchor::WorkflowElements, ..self }
    }

    pub const fn reads_anchored(self) -> Row {
        Row { inputs_anchored: true, ..self }
    }

    pub const fn command(self) -> Row {
        Row { command: true, names: Names::Silent(NO_PATH), ..self }
    }

    pub const fn exempts(self) -> Row {
        Row { exemption: Some(None), names: Names::Silent(EXCLUSION), ..self }
    }

    pub const fn exempts_by(self, valve: &'static str) -> Row {
        Row { exemption: Some(Some(valve)), names: Names::Silent(EXCLUSION), ..self }
    }

    pub const fn input(self) -> Row {
        Row { names: Names::Input, ..self }
    }

    pub const fn reader_refuses(self) -> Row {
        Row { names: Names::ReaderRefuses, ..self }
    }

    pub const fn reported(self) -> Row {
        Row { names: Names::Reported, ..self }
    }

    pub const fn corpus(self) -> Row {
        Row { names: Names::Corpus, globs: true, ..self }
    }

    pub const fn expands_globs(self) -> Row {
        Row { globs: true, ..self }
    }

    pub const fn silent(self, why: &'static str) -> Row {
        Row { names: Names::Silent(why), ..self }
    }

    pub const fn in_field(self, field: &'static str) -> Row {
        Row { names_field: Some(field), ..self }
    }

    // spec: gate-sdk/SPEC.md §The exemption-width policy — the one read of the class flag, which the
    // policy's filters, the roster's subset and the feature roster's settings all call
    pub const fn in_exemption_class(&self) -> bool {
        self.exemption.is_some()
    }
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — a knob reference's name and the declared field it
// projects, split at the first `.`, which no static knob name carries
pub fn reference(r: &str) -> (&str, Option<&str>) {
    match r.split_once('.') {
        Some((name, field)) => (name, Some(field)),
        None => (r, None),
    }
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — a rooted token's knob and glob, split at the
// first `/`, which no knob name carries
pub fn rooted(r: &str) -> Option<(&str, &str)> {
    r.split_once('/')
}

// spec: gate-sdk/SPEC.md §The knob file — the two locators, answered env-or-default rather than
// from a knob file
pub fn is_locator(name: &str) -> bool {
    matches!(name, "GATE_SDK_GATES_DIR" | "GATE_SDK_ROOT")
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — why a name cannot root a glob: a root is a
// directory or a word list of them, so only a locator or a declared unpacked scalar row roots one
pub fn root_refusal(name: &str) -> Option<String> {
    if is_locator(name) {
        return None;
    }
    let Some(row) = owner(name).and_then(|k| k.row(name)) else {
        return Some(format!("{} is no knob a static kit declares", name));
    };
    if row.shape != Shape::Scalar || row.packing.is_some() {
        return Some(format!(
            "{}'s row is {}, and a root is a directory or a word list of them",
            name,
            row.shape.word()
        ));
    }
    None
}

fn row_packing(name: &str) -> Option<&'static Packing> {
    owner(name).and_then(|k| k.row(name)).and_then(|r| r.packing)
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — whether a knob's row is declared a word list
pub fn is_words(name: &str) -> bool {
    owner(name).and_then(|k| k.row(name)).is_some_and(|r| r.words)
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — whether a knob's row declares the named field
pub fn declares_field(name: &str, field: &str) -> bool {
    row_packing(name).is_some_and(|p| p.fields.iter().any(|(f, _)| *f == field))
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — a packed knob is addressed by a declared field,
// never whole, because an element is not a pattern; a keyed knob is refused bare by its row's shape
pub fn refuse_bare(name: &str) -> Result<(), String> {
    let row = owner(name).and_then(|k| k.row(name));
    match (row.and_then(|r| r.packing), row.map(|r| r.shape)) {
        (Some(p), _) => Err(format!(
            "{} packs its elements into fields ({}), so it is not a pattern set — name one field as {}.<field>",
            name,
            p.fields.iter().map(|(f, _)| *f).collect::<Vec<_>>().join(", "),
            name
        )),
        (None, Some(Shape::Keyed)) => Err(format!(
            "{} is a keyed knob of <key>=<value> elements, so it is not a pattern set — declare its element packing and name one field as {}.<field>",
            name, name
        )),
        (None, _) => Ok(()),
    }
}

pub type Unpacked = Vec<(&'static str, Vec<String>)>;

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — each element's declared fields by name, the one
// parser every reader of a packed knob reads through: a missing trailing field reads empty, and a list
// field splits on its separator with empty members dropped
pub fn unpack(name: &str) -> Result<Vec<Unpacked>, String> {
    let packing = row_packing(name).ok_or_else(|| {
        format!("{} declares no element packing, so it has no field to address — name the knob whole", name)
    })?;
    let raw = wire(name)?;
    let heads = match packing.head {
        Some(k) => wire(k)?,
        None => String::new(),
    };
    let heads: Vec<&str> = heads.split('\t').filter(|e| !e.is_empty()).map(|e| e.split_once('=').map_or(e, |(k, _)| k)).collect();
    Ok(unpack_wire(packing, &raw, &heads))
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — a keyed packed knob's resolved pairs read through
// the same parser, the key its first field, for a validator holding the table rather than the wire
pub fn unpack_keyed(packing: &Packing, pairs: &[(String, String)]) -> Vec<Unpacked> {
    let raw: Vec<String> = pairs.iter().map(|(k, v)| format!("{}{}{}", k, packing.sep, v)).collect();
    unpack_wire(packing, &raw.join("\t"), &[])
}

fn unpack_wire(packing: &Packing, raw: &str, heads: &[&str]) -> Vec<Unpacked> {
    if raw.is_empty() {
        return Vec::new();
    }
    raw.split('\t')
        .map(|el| {
            let split: Vec<&str> = match split_at_head(el, heads, packing.sep) {
                Some((head, rest)) => std::iter::once(head).chain(rest.splitn(packing.fields.len().saturating_sub(1).max(1), packing.sep)).collect(),
                None if packing.sep == ' ' && packing.head.is_none() => blank_split(el, packing.fields.len()),
                None => el.splitn(packing.fields.len(), packing.sep).collect(),
            };
            let mut parts = split.into_iter();
            packing
                .fields
                .iter()
                .map(|(field, list)| {
                    let v = parts.next().unwrap_or("");
                    let members = match list {
                        Some(s) => v.split(*s).filter(|m| !m.is_empty()).map(String::from).collect(),
                        None => vec![v.to_string()],
                    };
                    (*field, members)
                })
                .collect()
        })
        .collect()
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — an unheaded space separator is a run of spaces and tabs
// over the trimmed element, the last field keeping the rest trimmed
fn blank_split(el: &str, n: usize) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    let mut rest = el.trim_matches([' ', '\t']);
    while out.len() + 1 < n {
        let Some(at) = rest.find([' ', '\t']) else { break };
        out.push(&rest[..at]);
        rest = rest[at..].trim_start_matches([' ', '\t']);
    }
    out.push(rest);
    out
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — one declared field's members flattened across
// the elements, in element order
pub fn project(name: &str, field: &str) -> Result<Vec<String>, String> {
    if row_packing(name).is_some() && !declares_field(name, field) {
        return Err(format!("{} declares no field '{}' in its element packing", name, field));
    }
    Ok(unpack(name)?
        .into_iter()
        .flat_map(|el| el.into_iter().filter(|(f, _)| *f == field).flat_map(|(_, m)| m))
        .filter(|m| !m.is_empty())
        .collect())
}

// spec: gate-sdk/SPEC.md §The knob file — a declared scalar family: each member's name is the prefix
// and a suffix; a derivation returns `(suffix, value)` defaults, reading only its declared inputs
pub type FamilyDerivation = fn(Resolve) -> Result<Vec<(String, String)>, String>;

pub struct Family {
    pub prefix: &'static str,
    pub derive: Option<FamilyDerivation>,
    pub inputs: &'static [&'static str],
}

// spec: gate-sdk/SPEC.md §The knob file — a member's suffix: non-empty and identifier-shaped
fn is_suffix(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

// spec: gate-sdk/SPEC.md §The knob file — what a kit validator reads: each row's resolved value beside
// its origin, and each underived declared family's members keyed by suffix under its prefix
pub type Values = BTreeMap<&'static str, (Value, Origin)>;

pub type Validator = fn(&Values) -> Vec<String>;

pub struct Kit {
    pub root: &'static str,
    pub rows: &'static [Row],
    // spec: gate-sdk/SPEC.md §The knob file — the config noun the refusal's lead line names, and the
    // check returning every finding, so a malformed config gates nothing
    pub validate: Option<(&'static str, Validator)>,
    // spec: gate-sdk/SPEC.md §The knob file — an undeclared scalar under the prefix is a consumer knob
    pub open_family: bool,
    pub families: &'static [Family],
    // spec: gate-sdk/SPEC.md §The knob file — each retired name with the name that replaced it
    pub retired: &'static [(&'static str, &'static str)],
    // spec: gate-sdk/SPEC.md §The knob file — each removed name with what is gone: its line loads and is
    // skipped, and the kit's own notice reports it
    pub removed: &'static [(&'static str, &'static str)],
    // spec: gate-sdk/SPEC.md §The knob file — names under the prefix the environment alone sets
    pub env_only: &'static [&'static str],
}

pub fn scalar<'a>(v: &'a Values, name: &str) -> Option<&'a str> {
    match v.get(name) {
        Some((Value::Scalar(s), _)) => Some(s.as_str()),
        _ => None,
    }
}

pub fn indexed<'a>(v: &'a Values, name: &str) -> Option<&'a [String]> {
    match v.get(name) {
        Some((Value::Indexed(e), _)) => Some(e.as_slice()),
        _ => None,
    }
}

pub fn keyed<'a>(v: &'a Values, name: &str) -> Option<&'a [(String, String)]> {
    match v.get(name) {
        Some((Value::Keyed(m), _)) => Some(m.as_slice()),
        _ => None,
    }
}

pub fn origin(v: &Values, name: &str) -> Option<Origin> {
    v.get(name).map(|(_, o)| *o)
}

// spec: gate-sdk/SPEC.md §The knob file — the validator rule that turns on set-ness: an existing-file
// knob a consumer set to a path that is not a file; an empty value is each kit's own rule
pub fn set_but_missing(v: &Values, name: &str) -> Option<String> {
    let path = scalar(v, name).filter(|p| !p.is_empty())?;
    if origin(v, name).is_some_and(Origin::is_set) && !Path::new(path).is_file() {
        return Some(format!("{} not found: {}", name, path));
    }
    None
}

impl Kit {
    pub fn stem(&self) -> &'static str {
        self.root.strip_suffix("-kit").unwrap_or(self.root)
    }

    pub fn prefix(&self) -> String {
        format!("{}_", self.root.to_ascii_uppercase().replace('-', "_"))
    }

    pub fn knob_file_var(&self) -> String {
        format!("{}KNOB_FILE", self.prefix())
    }

    pub fn local_knob_file_var(&self) -> String {
        format!("{}LOCAL_KNOB_FILE", self.prefix())
    }

    // spec: gate-sdk/SPEC.md §The knob file — a file layer's path: its locator's value when set, else
    // the kit's default path under the gates dir
    pub fn layer_path(&self, local: bool) -> String {
        let (var, suffix) = if local { (self.local_knob_file_var(), "-config.local.knobs") } else { (self.knob_file_var(), "-config.knobs") };
        std::env::var(var)
            .ok()
            .filter(|v| !v.is_empty())
            .map(|v| crate::walk::anchored(&v))
            .unwrap_or_else(|| format!("{}/{}{}", gates_dir(), self.stem(), suffix))
    }

    fn row(&self, name: &str) -> Option<&'static Row> {
        self.rows.iter().find(|r| r.name == name)
    }

    // spec: canon-kit/SPEC.md §Layout and configuration — whether `stem` names one of this kit's
    // declared families exactly, the table's complete answer for its own prefix
    fn declares_family(&self, stem: &str) -> bool {
        self.families.iter().any(|f| f.prefix == stem)
    }

    // spec: gate-sdk/SPEC.md §The knob file — the declared family a name is a member of: under its
    // prefix with a valid suffix, and never a declared row the prefix also spells
    fn family_of(&self, name: &str) -> Option<&'static Family> {
        if self.row(name).is_some() {
            return None;
        }
        self.families
            .iter()
            .find(|f| name.strip_prefix(f.prefix).is_some_and(is_suffix))
    }

    fn replacement(&self, name: &str) -> Option<&'static str> {
        self.retired.iter().find(|(n, _)| *n == name).map(|(_, r)| *r)
    }

    pub fn is_env_only(&self, name: &str) -> bool {
        self.env_only.contains(&name)
    }

    // spec: gate-sdk/SPEC.md §The knob file — an undeclared scalar line an open kit admits: under its
    // prefix, and neither a locator nor a retired name
    fn admits_consumer_scalar(&self, name: &str) -> bool {
        self.open_family
            && name.starts_with(&self.prefix())
            && name != self.knob_file_var()
            && name != self.local_knob_file_var()
            && name != format!("{}CONFIG_FILE", self.prefix())
            && self.replacement(name).is_none()
    }
}

fn retired_message(name: &str, replacement: &str) -> String {
    format!("{} is retired — set {} instead", name, replacement)
}

// spec: gate-sdk/SPEC.md §The knob file — the removed names a kit's configuration still holds, in a file
// layer or the environment, each with what the table says of it
pub fn removed_held(kit: &'static Kit) -> Result<Vec<(&'static str, &'static str)>, String> {
    let mut held: Vec<String> = Vec::new();
    for path in [kit.layer_path(false), kit.layer_path(true)] {
        if let Ok(text) = std::fs::read_to_string(&path) {
            held.extend(knobfile::parse(&text, &path)?.into_iter().map(|e| e.name));
        }
    }
    let still = |n: &str| held.iter().any(|h| h == n) || std::env::var_os(n).is_some();
    Ok(kit.removed.iter().copied().filter(|(n, _)| still(n)).collect())
}

pub const STATIC_KITS: &[&Kit] = &[
    &canon_kit::KIT,
    &context_kit::KIT,
    &delegation_kit::KIT,
    &doctrine_kit::KIT,
    &drift_kit::KIT,
    &evidence_kit::KIT,
    &gate_sdk::KIT,
    &guard_kit::KIT,
    &lifecycle_kit::KIT,
    &queue_kit::KIT,
    &site_kit::KIT,
];

// spec: canon-kit/SPEC.md §check-docs-cmd — every name a static kit's reader reads: its declared
// knobs, its two file locators, the retired locator the legacy refusal still reads, each retired
// name the refusal names, and the environment-only names
pub fn static_names() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for kit in STATIC_KITS {
        out.extend(kit.rows.iter().map(|r| r.name.to_string()));
        out.push(kit.knob_file_var());
        out.push(kit.local_knob_file_var());
        out.push(format!("{}CONFIG_FILE", kit.prefix()));
        out.extend(kit.retired.iter().chain(kit.removed).map(|(n, _)| n.to_string()));
        out.extend(kit.env_only.iter().map(|n| n.to_string()));
    }
    out
}

// spec: canon-kit/SPEC.md §check-knob-default-coupling — a row whose default the table computes
// rather than spells
pub fn is_derived(name: &str) -> bool {
    owner(name)
        .and_then(|k| k.row(name))
        .is_some_and(|r| matches!(r.default, Default::Derived(_)))
}

// spec: gate-sdk/SPEC.md §The knob file — a kit owns every name its `<KIT>_` prefix spells, declared
// or not
pub fn owner(name: &str) -> Option<&'static Kit> {
    STATIC_KITS
        .iter()
        .copied()
        .find(|k| name.starts_with(&k.prefix()))
}

// spec: gate-sdk/SPEC.md §The knob file — every variable this process inherited under a static
// kit's prefix: the set stripped from a child that must resolve its own tree's knobs
pub fn inherited_under_static_prefixes() -> Vec<String> {
    let prefixes: Vec<String> = STATIC_KITS.iter().map(|k| k.prefix()).collect();
    std::env::vars_os()
        .filter_map(|(k, _)| k.into_string().ok())
        .filter(|k| prefixes.iter().any(|p| k.starts_with(p.as_str())))
        .collect()
}

// spec: gate-sdk/SPEC.md §The knob file — the names a child that must resolve its own tree's knobs
// has stripped: the inherited kit knobs, and git's repository locators where the child runs git
pub struct Scrub(Vec<String>);

impl Scrub {
    pub fn inherited() -> Self {
        Scrub(inherited_under_static_prefixes())
    }

    pub fn and_git_locators(mut self) -> Self {
        self.0.extend(crate::proc::GIT_REPO_LOCATORS.iter().map(|k| k.to_string()));
        self
    }

    pub fn names(&self) -> Vec<&str> {
        self.0.iter().map(String::as_str).collect()
    }
}

// spec: canon-kit/SPEC.md §Layout and configuration — a scanned member resolves through a stem
// only when that stem is a declared family: a static kit's table names it exactly, and a stem no
// static table owns falls back to what its kit source spells
pub fn is_declared_family(stem: &str) -> bool {
    owner(stem).is_some_and(|k| k.declares_family(stem))
}

// spec: gate-sdk/SPEC.md §The knob file — the gates directory is a locator, env-or-default, because
// a file cannot name its own directory
pub const GATES_DIR_DEFAULT: &str = "scripts";

// spec: gate-sdk/SPEC.md §The knob file — a locator a derived default reads: its value, set when the
// environment carries it
fn locator(name: &str) -> Option<(Value, Origin)> {
    let value = match name {
        "GATE_SDK_GATES_DIR" => gates_dir(),
        "GATE_SDK_ROOT" => crate::walk::sdk_root(),
        _ => return None,
    };
    let origin = if std::env::var(name).is_ok_and(|v| !v.is_empty()) { Origin::Env } else { Origin::Default };
    Some((Value::Scalar(value), origin))
}

const GATES_DIR_VAR: &str = "GATE_SDK_GATES_DIR";

pub fn gates_dir() -> String {
    crate::walk::anchored(&gates_dir_spelled())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the gates directory before its anchor, for a
// reader naming it inside a tree no designation reaches
pub fn gates_dir_spelled() -> String {
    std::env::var(GATES_DIR_VAR)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| GATES_DIR_DEFAULT.to_string())
}

// spec: gate-sdk/SPEC.md §The knob file — the help a failed arm prints where the locator is unset and
// its default names no directory, so the knob files it would hold were never read
pub fn gates_dir_help() -> Option<String> {
    let set = std::env::var(GATES_DIR_VAR).is_ok_and(|v| !v.is_empty());
    let dir = gates_dir();
    (!set && !std::path::Path::new(&dir).is_dir()).then(|| {
        format!(
            "help: {} is unset and {}, where the knob files are looked for, is no directory, so no setting of this project was read; where its gates directory has another name, run the command again with {} naming it",
            GATES_DIR_VAR, dir, GATES_DIR_VAR
        )
    })
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a root-anchored row's value against the
// configuration root: a scalar, each word of a words row, each value of a keyed row, each element of
// an indexed row; a per-element row anchors only what lies under the workflow directory, as spelled
fn anchor(row: &Row, v: Value) -> Result<Value, String> {
    if row.anchor == Anchor::Subject {
        return Ok(v);
    }
    let state = match row.anchor {
        Anchor::WorkflowElements => Some(spelled_held("GATE_SDK_WORKFLOW_DIR")?.0.wire()),
        _ => None,
    };
    let moves = |m: &str| state.as_ref().map_or(true, |d| crate::walk::at_or_under(d, m));
    Ok(match v {
        Value::Indexed(e) => {
            Value::Indexed(e.into_iter().map(|m| if moves(&m) { crate::walk::anchored(&m) } else { m }).collect())
        }
        Value::Scalar(s) if row.words => {
            Value::Scalar(s.split_whitespace().map(crate::walk::anchored).collect::<Vec<_>>().join(" "))
        }
        Value::Scalar(s) => Value::Scalar(crate::walk::anchored(&s)),
        Value::Keyed(m) => Value::Keyed(m.into_iter().map(|(k, v)| (k, crate::walk::anchored(&v))).collect()),
    })
}

// spec: gate-sdk/SPEC.md §The knob file — an indexed knob's lines in file order: an element, or a
// reference carrying the `<file>:<line>` its refusal names
#[derive(Debug, Clone)]
enum Piece {
    Element(String),
    Reference { other: String, at: String },
}

#[derive(Debug, Clone)]
enum Held {
    Value(Value),
    Pieces(Vec<Piece>),
}

type Layer = BTreeMap<String, Held>;

struct Layers {
    local: Layer,
    tracked: Layer,
}

type CacheKey = (&'static str, String, String, String, String, bool, Option<String>, String);
type Loaded = Arc<Result<Layers, String>>;
type Cache = Mutex<Vec<(CacheKey, Loaded)>>;

fn cache() -> &'static Cache {
    static CACHE: Cache = Mutex::new(Vec::new());
    &CACHE
}

type Checked = Mutex<Vec<(CacheKey, Result<(), String>)>>;

fn checked() -> &'static Checked {
    static CHECKED: Checked = Mutex::new(Vec::new());
    &CHECKED
}

#[cfg(test)]
pub fn reset(_guard: &crate::knobenv::KnobEnv) {
    cache().lock().unwrap_or_else(|e| e.into_inner()).clear();
    checked().lock().unwrap_or_else(|e| e.into_inner()).clear();
    declared_cache().lock().unwrap_or_else(|e| e.into_inner()).clear();
}

fn cache_key(kit: &'static Kit) -> CacheKey {
    (
        kit.root,
        gates_dir(),
        crate::walk::anchored(&std::env::var(kit.knob_file_var()).unwrap_or_default()),
        crate::walk::anchored(&std::env::var(format!("{}CONFIG_FILE", kit.prefix())).unwrap_or_default()),
        crate::walk::anchored(&std::env::var(kit.local_knob_file_var()).unwrap_or_default()),
        crate::hook::tree_free(),
        crate::hook::knob_file(),
        std::env::var(OVERLAYS_VAR).unwrap_or_default(),
    )
}

pub const OVERLAYS_VAR: &str = "GATE_SDK_KNOB_OVERLAYS";

// spec: gate-sdk/SPEC.md §The knob file — the overlay switch, read from the environment only: unset,
// empty or `on` reads every static kit's overlay, `off` skips it, anything else is refused
pub fn overlays() -> Result<bool, String> {
    match std::env::var(OVERLAYS_VAR).unwrap_or_default().as_str() {
        "" | "on" => Ok(true),
        "off" => Ok(false),
        other => Err(format!("{} must be on|off (got '{}')", OVERLAYS_VAR, other)),
    }
}

// spec: gate-sdk/SPEC.md §The knob file — the overlay files a run under `off` leaves unread: each
// static kit's default or named overlay path that exists, tested and never opened
pub fn unread_overlays() -> Vec<String> {
    if crate::hook::knob_file().is_some() || !matches!(overlays(), Ok(false)) {
        return Vec::new();
    }
    STATIC_KITS
        .iter()
        .map(|kit| kit.layer_path(true))
        .filter(|p| Path::new(p).is_file())
        .collect()
}

fn layers(kit: &'static Kit) -> Loaded {
    let key = cache_key(kit);
    let mut held = cache().lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, l)) = held.iter().find(|(k, _)| *k == key) {
        return l.clone();
    }
    let l = Arc::new(load(kit, &key.1, &key.2, &key.3, &key.4));
    held.push((key, l.clone()));
    l
}

// spec: gate-sdk/SPEC.md §The knob file — the legacy refusals come first, because a shell config left
// behind at upgrade would otherwise be silently ignored and drop the consumer's values
fn load(
    kit: &'static Kit,
    dir: &str,
    knob_file: &str,
    config_file: &str,
    local_file: &str,
) -> Result<Layers, String> {
    if let Some(file) = crate::hook::knob_file() {
        let text = std::fs::read_to_string(&file).map_err(|e| format!("cannot read {}: {}", file, e))?;
        return Ok(Layers { local: Layer::new(), tracked: hook_layer(kit, &file, &text)? });
    }
    let stem = kit.stem();
    // spec: gate-sdk/SPEC.md §The knob file — under `off` the overlay layer's locator, file and
    // refusals are skipped whole
    let overlay = overlays()?;
    let local_file = if overlay { local_file } else { "" };
    // spec: gate-sdk/SPEC.md §The knob file — under the tree-free mark a locator opens only where it
    // is absolute: a default one is skipped unread, a relative one the consumer set is an error
    let free = crate::hook::tree_free();
    if free {
        let set_dir = std::env::var(GATES_DIR_VAR).unwrap_or_default();
        for (var, value) in [
            (GATES_DIR_VAR.to_string(), set_dir.as_str()),
            (kit.knob_file_var(), knob_file),
            (kit.local_knob_file_var(), local_file),
        ] {
            if !value.is_empty() && !crate::walk::host_absolute(value) {
                return Err(format!(
                    "{} is '{}', and a run with no repository takes absolute locators only — set it to an \
                     absolute path, or unset it",
                    var, value
                ));
            }
        }
    }
    let defaults = !free || crate::walk::host_absolute(dir);
    let read_config = !free || crate::walk::host_absolute(config_file);
    for legacy in [
        format!("{}/{}-config.sh", dir, stem),
        format!("{}/{}-config.local.sh", dir, stem),
    ] {
        if defaults && (overlay || !legacy.ends_with(".local.sh")) && Path::new(&legacy).exists() {
            return Err(format!(
                "{} is a shell config, and {}'s knobs are read from a knob file now — rewrite it as \
                 {}/{}-config{}.knobs (`NAME = value`, one `NAME[] = element` line per array \
                 element) and delete it (gate-sdk/SPEC.md §The knob file)",
                legacy,
                kit.root,
                dir,
                stem,
                if legacy.ends_with(".local.sh") { ".local" } else { "" }
            ));
        }
    }
    if read_config
        && !config_file.is_empty()
        && std::fs::metadata(config_file).map(|m| m.len() > 0).unwrap_or(false)
    {
        return Err(format!(
            "{}CONFIG_FILE names {}, a shell config — rewrite it in the knob-file grammar and point \
             {} at it instead (gate-sdk/SPEC.md §The knob file)",
            kit.prefix(),
            config_file,
            kit.knob_file_var()
        ));
    }
    let (tracked_path, local_path) = layer_paths(kit, dir, knob_file, local_file, defaults, overlay)?;
    Ok(Layers {
        local: read_layer(kit, &local_path)?,
        tracked: read_layer(kit, &tracked_path)?,
    })
}

// spec: gate-sdk/SPEC.md §The knob file — the tracked and the local layer's file, empty where a
// default locator does not open or the overlay switch is off; a file a locator names must exist
fn layer_paths(
    kit: &'static Kit,
    dir: &str,
    knob_file: &str,
    local_file: &str,
    defaults: bool,
    overlay: bool,
) -> Result<(String, String), String> {
    let stem = kit.stem();
    let tracked_path = if knob_file.is_empty() {
        if !defaults {
            String::new()
        } else {
            format!("{}/{}-config.knobs", dir, stem)
        }
    } else {
        if !Path::new(knob_file).is_file() {
            return Err(format!(
                "{} names {}, which does not exist — point it at the knob file, or unset it to read \
                 {}/{}-config.knobs",
                kit.knob_file_var(),
                knob_file,
                dir,
                stem
            ));
        }
        knob_file.to_string()
    };
    let local_path = if !overlay {
        String::new()
    } else if local_file.is_empty() {
        if !defaults {
            String::new()
        } else {
            format!("{}/{}-config.local.knobs", dir, stem)
        }
    } else {
        if !Path::new(local_file).is_file() {
            return Err(format!(
                "{} names {}, which does not exist — point it at the local overlay, or unset it to \
                 read {}/{}-config.local.knobs",
                kit.local_knob_file_var(),
                local_file,
                dir,
                stem
            ));
        }
        local_file.to_string()
    };
    Ok((tracked_path, local_path))
}

// spec: gate-sdk/SPEC.md §run-gates — one static kit's knob layer as `gateSet` reads it
pub struct LayerFile {
    pub kit: &'static str,
    pub layer: &'static str,
    pub path: String,
}

// spec: gate-sdk/SPEC.md §run-gates — every static kit's knob layer files as `load` resolves them,
// the kits in table order and `tracked` first; whether each exists is the reader's question
pub fn layer_files() -> Result<Vec<LayerFile>, String> {
    let mut out = Vec::new();
    for kit in STATIC_KITS {
        let (tracked, local) = match crate::hook::knob_file() {
            Some(file) => (file, String::new()),
            None => {
                let (_, dir, knob_file, _, local_file, free, _, _) = cache_key(kit);
                let defaults = !free || crate::walk::host_absolute(&dir);
                layer_paths(kit, &dir, &knob_file, &local_file, defaults, overlays()?)?
            }
        };
        for (layer, path) in [("tracked", tracked), ("local", local)] {
            if !path.is_empty() {
                out.push(LayerFile { kit: kit.root, layer, path });
            }
        }
    }
    Ok(out)
}

// spec: installer/SPEC.md §Payload recipes — a composed seam is refused before any write by the
// grammar its kit's reader applies at the battery's first run; a file no static kit reads is no finding
pub fn check_seam(file_name: &str, text: &str) -> Result<(), String> {
    let Some(kit) = STATIC_KITS
        .iter()
        .find(|k| format!("{}-config.knobs", k.stem()) == file_name)
    else {
        return Ok(());
    };
    layer(kit, file_name, text).map(|_| ())
}

// spec: gate-sdk/SPEC.md §The knob file — the `--knobs` file checked whole before the member runs:
// absolute, readable, every line in the grammar and owned by a kit, and each kit's lines its own
pub fn check_hook_file(path: &str) -> Result<(), String> {
    if !crate::walk::host_absolute(path) {
        return Err(format!("names a relative path: {}, and takes an absolute file only", path));
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e))?;
    if let Some(e) = knobfile::parse(&text, path)?.into_iter().find(|e| owner(&e.name).is_none()) {
        return Err(format!("{}:{}: {} is not a knob any kit declares", path, e.lno, e.name));
    }
    STATIC_KITS.iter().try_for_each(|kit| hook_layer(kit, path, &text).map(|_| ()))
}

// spec: gate-sdk/SPEC.md §The knob file — one kit's layer of the `--knobs` file: every line another
// kit owns blanked in place, so a refusal still names its own line
fn hook_layer(kit: &'static Kit, path: &str, text: &str) -> Result<Layer, String> {
    let theirs: Vec<usize> = knobfile::parse(text, path)?
        .into_iter()
        .filter(|e| !owner(&e.name).is_some_and(|k| std::ptr::eq(k, kit)))
        .map(|e| e.lno)
        .collect();
    let mine: Vec<&str> =
        text.lines().enumerate().map(|(i, l)| if theirs.contains(&(i + 1)) { "" } else { l }).collect();
    layer(kit, path, &mine.join("\n"))
}

fn read_layer(kit: &'static Kit, path: &str) -> Result<Layer, String> {
    if path.is_empty() || !Path::new(path).is_file() {
        return Ok(Layer::new());
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e))?;
    layer(kit, path, &text)
}

// spec: gate-sdk/SPEC.md §The knob file — a knob named in a file is replaced whole, and a line whose
// form disagrees with the declared shape is refused with its file and line
fn layer(kit: &'static Kit, path: &str, text: &str) -> Result<Layer, String> {
    let mut out = Layer::new();
    let mut emptied: Vec<String> = Vec::new();
    let at = |lno: usize, what: String| format!("{}:{}: {}", path, lno, what);
    for e in knobfile::parse(text, path)? {
        let twice = || at(e.lno, format!("{} is given twice — keep one line for it", e.name));
        if let Some(replacement) = kit.replacement(&e.name) {
            return Err(at(e.lno, retired_message(&e.name, replacement)));
        }
        if kit.removed.iter().any(|(n, _)| *n == e.name) {
            continue;
        }
        if kit.is_env_only(&e.name) {
            return Err(at(
                e.lno,
                format!("{} is not read from a knob file — it is read from the environment, never from a knob file", e.name),
            ));
        }
        let Some(row) = kit.row(&e.name) else {
            if let Some(fam) = kit.family_of(&e.name) {
                if e.form != Form::Scalar {
                    return Err(at(
                        e.lno,
                        format!(
                            "{} is a member of the {} family, and a member is a scalar — write `{} = value`",
                            e.name, fam.prefix, e.name
                        ),
                    ));
                }
                if out.contains_key(&e.name) {
                    return Err(twice());
                }
                out.insert(e.name.clone(), Held::Value(Value::Scalar(e.value.clone())));
                continue;
            }
            if e.form == Form::Scalar && kit.admits_consumer_scalar(&e.name) {
                if out.contains_key(&e.name) {
                    return Err(twice());
                }
                out.insert(e.name.clone(), Held::Value(Value::Scalar(e.value.clone())));
                continue;
            }
            return Err(at(
                e.lno,
                format!(
                    "{} is not a {} knob — `--emit knob-roster` lists the names this file may set",
                    e.name, kit.root
                ),
            ));
        };
        let shape_word = row.shape.word();
        let mismatch = || {
            at(
                e.lno,
                format!(
                    "{} is declared {} and this line is not that form — write {}",
                    e.name,
                    shape_word,
                    match row.shape {
                        Shape::Scalar => format!("`{} = value`", e.name),
                        Shape::Indexed => format!("one `{}[] = element` line per element", e.name),
                        Shape::Keyed => format!("one `{}[key] = value` line per pair", e.name),
                    }
                ),
            )
        };
        match (row.shape, &e.form) {
            (Shape::Scalar, Form::Scalar) => {
                if out.contains_key(&e.name) {
                    return Err(twice());
                }
                out.insert(e.name.clone(), Held::Value(Value::Scalar(e.value.clone())));
            }
            (Shape::Indexed | Shape::Keyed, Form::Scalar) if e.value.is_empty() => {
                if out.contains_key(&e.name) {
                    return Err(twice());
                }
                emptied.push(e.name.clone());
                let v = if row.shape == Shape::Indexed {
                    Held::Pieces(Vec::new())
                } else {
                    Held::Value(Value::Keyed(Vec::new()))
                };
                out.insert(e.name.clone(), v);
            }
            (Shape::Indexed, Form::Indexed | Form::Reference(_)) => {
                if emptied.contains(&e.name) {
                    return Err(twice());
                }
                let piece = match &e.form {
                    Form::Reference(other) => {
                        refuse_referent(row, other).map_err(|what| at(e.lno, what))?;
                        Piece::Reference {
                            other: other.clone(),
                            at: format!("{}:{}", path, e.lno),
                        }
                    }
                    _ => Piece::Element(e.value.clone()),
                };
                match out
                    .entry(e.name.clone())
                    .or_insert_with(|| Held::Pieces(Vec::new()))
                {
                    Held::Pieces(v) => v.push(piece),
                    _ => return Err(mismatch()),
                }
            }
            (Shape::Scalar | Shape::Keyed, Form::Reference(_)) => {
                return Err(at(
                    e.lno,
                    format!(
                        "{} is declared {}, and a reference splices elements into an indexed knob — \
                         write {}",
                        e.name,
                        shape_word,
                        if row.shape == Shape::Scalar {
                            format!("`{} = value`", e.name)
                        } else {
                            format!("one `{}[key] = value` line per pair", e.name)
                        }
                    ),
                ));
            }
            (Shape::Keyed, Form::Keyed(key)) => {
                if emptied.contains(&e.name) {
                    return Err(twice());
                }
                match out
                    .entry(e.name.clone())
                    .or_insert_with(|| Held::Value(Value::Keyed(Vec::new())))
                {
                    Held::Value(Value::Keyed(m)) => {
                        if m.iter().any(|(k, _)| k == key) {
                            return Err(twice());
                        }
                        m.push((key.clone(), e.value.clone()));
                        m.sort();
                    }
                    _ => return Err(mismatch()),
                }
            }
            _ => return Err(mismatch()),
        }
    }
    Ok(out)
}

fn default_value(row: &'static Row, resolve: Resolve) -> Result<Value, String> {
    Ok(match &row.default {
        Default::Scalar(s) => Value::Scalar(s.to_string()),
        Default::Indexed(v) => Value::Indexed(v.iter().map(|s| s.to_string()).collect()),
        Default::Keyed(m) => {
            let mut pairs: Vec<(String, String)> =
                m.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            pairs.sort();
            Value::Keyed(pairs)
        }
        Default::Derived(f) => f(resolve)?,
    })
}

fn undeclared(kit: &Kit, name: &str) -> String {
    if let Some(replacement) = kit.replacement(name) {
        return retired_message(name, replacement);
    }
    format!(
        "{} is not a {} knob — `--emit knob-roster` lists the names it declares",
        name, kit.root
    )
}

fn static_row(name: &str) -> Result<(&'static Kit, &'static Row), String> {
    let kit = owner(name).ok_or_else(|| format!("{} is not a statically owned knob", name))?;
    let row = kit.row(name).ok_or_else(|| undeclared(kit, name))?;
    Ok((kit, row))
}

// spec: gate-sdk/SPEC.md §The knob file — the referent refusals a file line can be held to alone:
// itself, and an unowned or non-indexed name
fn refuse_referent(named: &'static Row, other: &str) -> Result<(), String> {
    let name = named.name;
    if other == name {
        return Err(format!("{} references itself — write its elements instead", name));
    }
    let Some(kit) = owner(other) else {
        return Err(format!(
            "{} is not statically owned — write its elements here instead",
            other
        ));
    };
    if kit.row(other).filter(|r| r.shape == Shape::Indexed).is_none() {
        return Err(format!(
            "{} is not a declared indexed {} knob — a reference splices an indexed knob's elements",
            other, kit.root
        ));
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §The knob file — a held value made whole, one pass, a referent's elements
// as spelled so that the referring row's own base decides where each resolves
fn materialize(held: &Held) -> Result<(Value, bool), String> {
    let pieces = match held {
        Held::Value(v) => return Ok((v.clone(), false)),
        Held::Pieces(p) => p,
    };
    let mut out: Vec<String> = Vec::new();
    let mut spliced = false;
    for piece in pieces {
        match piece {
            Piece::Element(e) => out.push(e.clone()),
            Piece::Reference { other, at } => {
                spliced = true;
                let (v, _, nested) = spelled_held(other)?;
                if nested {
                    return Err(format!(
                        "{}: {}'s own value carries a reference, and resolution is one pass — write its \
                         elements here instead",
                        at, other
                    ));
                }
                match v {
                    Value::Indexed(e) => out.extend(e),
                    _ => return Err(format!("{}: {} did not resolve to elements", at, other)),
                }
            }
        }
    }
    Ok((Value::Indexed(out), spliced))
}

// spec: gate-sdk/SPEC.md §The knob file — the precedence, highest first: the environment for a
// scalar only, the local overlay, the tracked file; `None` leaves the kit default to the caller
fn layered(kit: &'static Kit, name: &str, shape: Shape) -> Result<Option<(Value, Origin, bool)>, String> {
    let l = layers(kit);
    layered_from(l.as_ref().as_ref().map_err(String::clone)?, name, shape)
}

fn layered_from(l: &Layers, name: &str, shape: Shape) -> Result<Option<(Value, Origin, bool)>, String> {
    if shape == Shape::Scalar {
        if let Ok(v) = std::env::var(name) {
            return Ok(Some((Value::Scalar(v), Origin::Env, false)));
        }
    }
    for (layer, origin) in [(&l.local, Origin::Local), (&l.tracked, Origin::Tracked)] {
        if let Some(held) = layer.get(name) {
            let (v, spliced) = materialize(held)?;
            return Ok(Some((v, origin, spliced)));
        }
    }
    Ok(None)
}

// spec: gate-sdk/SPEC.md §The knob file — a row flagged `empty_takes_default` answers its default for
// an empty layered scalar, where every other row keeps the empty value
fn lookup_held(name: &str) -> Result<(Value, Origin, bool), String> {
    let (_, row) = static_row(name)?;
    let (v, o, s) = spelled_held(name)?;
    Ok((anchor(row, v)?, o, s))
}

fn spelled_held(name: &str) -> Result<(Value, Origin, bool), String> {
    let (kit, row) = static_row(name)?;
    or_default(row, layered(kit, row.name, row.shape)?)
}

fn or_default(row: &'static Row, got: Option<(Value, Origin, bool)>) -> Result<(Value, Origin, bool), String> {
    or_default_by(row, got, derivation_input(row))
}

fn derivation_input(row: &Row) -> Resolve<'static> {
    if row.inputs_anchored {
        &anchored_input
    } else {
        &input
    }
}

fn or_default_by(
    row: &'static Row,
    got: Option<(Value, Origin, bool)>,
    resolve: Resolve,
) -> Result<(Value, Origin, bool), String> {
    match got {
        Some((Value::Scalar(s), _, _)) if s.is_empty() && row.empty_takes_default => {
            Ok((default_value(row, resolve)?, Origin::Default, false))
        }
        Some((v, origin, spliced)) => Ok((commanded(row, stripped(row, v)), origin, spliced)),
        None => Ok((default_value(row, resolve)?, Origin::Default, false)),
    }
}

// spec: gate-sdk/SPEC.md §The knob file — a command knob of empty elements alone is no command, a
// rule this read applies so no reader does
fn commanded(row: &Row, v: Value) -> Value {
    match v {
        Value::Indexed(argv) if row.command && argv.iter().all(String::is_empty) => Value::Indexed(Vec::new()),
        v => v,
    }
}

// spec: gate-sdk/SPEC.md §The exemption-width policy — the policy knob, `off`, `file` or `bound`
pub const EXEMPTION_WIDTH: &str = "GATE_SDK_EXEMPTION_WIDTH";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Binding {
    Task(String),
    Permanent(String),
}

// spec: gate-sdk/SPEC.md §The exemption-width policy — one value of a class row with its binding,
// or the fault that leaves it unbound
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub raw: String,
    pub value: String,
    pub binding: Option<Binding>,
    pub fault: Option<&'static str>,
}

fn binding_word(w: &str) -> Option<Result<Binding, &'static str>> {
    if let Some(slug) = w.strip_prefix("task:") {
        let b = slug.as_bytes();
        return Some(match crate::registry::slug_at(b, 0) {
            Some(end) if end == b.len() => Ok(Binding::Task(slug.to_string())),
            _ => Err("its task: binding names no slug-shaped task"),
        });
    }
    let reason = w.strip_prefix("permanent:")?;
    let shaped = !reason.is_empty() && reason.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c));
    Some(if shaped { Ok(Binding::Permanent(reason.to_string())) } else { Err("its permanent: binding carries no one-word reason of [A-Za-z0-9._-]") })
}

const NO_VALUE: &str = "its binding follows no value";
const TWO_BINDINGS: &str = "it carries two bindings";
const INTERIOR: &str = "a binding-shaped word sits before its last word, which is no binding — write the binding last";

// spec: gate-sdk/SPEC.md §The exemption-width policy — an indexed element binds by its last word, a
// word-list scalar by the word after the value
pub fn bound(row: &Row, v: &Value) -> Vec<Bound> {
    let item = |raw: &str, value: &str, binding: Option<Binding>, fault: Option<&'static str>| Bound {
        raw: raw.to_string(),
        value: value.to_string(),
        binding,
        fault,
    };
    match v {
        Value::Indexed(els) => els
            .iter()
            .filter(|e| !e.trim().is_empty())
            .map(|e| {
                let t = e.trim();
                let (head, last) = t.rsplit_once(char::is_whitespace).map_or(("", t), |(h, l)| (h.trim_end(), l));
                let interior = head.split_whitespace().any(|w| binding_word(w).is_some());
                match binding_word(last) {
                    None if interior => item(e, t, None, Some(INTERIOR)),
                    None => item(e, t, None, None),
                    Some(_) if head.is_empty() => item(e, t, None, Some(NO_VALUE)),
                    Some(Err(f)) => item(e, head, None, Some(f)),
                    Some(Ok(_)) if interior => item(e, head, None, Some(TWO_BINDINGS)),
                    Some(Ok(b)) => item(e, head, Some(b), None),
                }
            })
            .collect(),
        Value::Scalar(s) if row.words => {
            let mut out: Vec<Bound> = Vec::new();
            for w in s.split_whitespace() {
                let Some(b) = binding_word(w) else {
                    out.push(item(w, w, None, None));
                    continue;
                };
                let Some(prev) = out.last_mut().filter(|p| !p.value.is_empty()) else {
                    out.push(item(w, "", None, Some(NO_VALUE)));
                    continue;
                };
                prev.raw = format!("{} {}", prev.raw, w);
                if prev.fault.is_some() {
                    continue;
                }
                if prev.binding.is_some() {
                    prev.binding = None;
                    prev.fault = Some(TWO_BINDINGS);
                    continue;
                }
                match b {
                    Ok(b) => prev.binding = Some(b),
                    Err(f) => prev.fault = Some(f),
                }
            }
            out
        }
        Value::Scalar(s) => vec![item(s, s, None, None)],
        Value::Keyed(_) => Vec::new(),
    }
}

// spec: gate-sdk/SPEC.md §The exemption-width policy — the binding is stripped under every policy, so
// a reader of the knob, in process or over the wire, meets the value alone
fn stripped(row: &Row, v: Value) -> Value {
    if !row.in_exemption_class() {
        return v;
    }
    match &v {
        Value::Indexed(_) => Value::Indexed(bound(row, &v).into_iter().map(|b| b.value).collect()),
        Value::Scalar(_) if row.words => {
            Value::Scalar(bound(row, &v).into_iter().map(|b| b.value).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))
        }
        _ => v,
    }
}

// spec: gate-sdk/SPEC.md §The exemption-width policy — wider than one file by spelling alone, a
// wildcard or a directory on disk, so the verdict never moves as the tree grows
fn wide(value: &str) -> bool {
    value.contains(['*', '?', '[']) || Path::new(value).is_dir()
}

// spec: gate-sdk/SPEC.md §The exemption-width policy — every consumer-set value of a kit's class rows:
// the binding grammar under every policy, the width under `file`, a binding on each under `bound`, a kit default's value
// unjudged
fn width_findings(kit: &'static Kit) -> Result<Vec<String>, String> {
    let class: Vec<&'static Row> = kit.rows.iter().filter(|r| r.in_exemption_class()).collect();
    if class.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let policy = lookup(EXEMPTION_WIDTH)?.0.wire();
    let (file, owned) = (policy == "file", policy == "bound");
    if !file && !owned && policy != "off" {
        out.push(format!("{} must be off|file|bound (got '{}')", EXEMPTION_WIDTH, policy));
    }
    for row in class {
        let Some((raw, _, _)) = layered(kit, row.name, row.shape)? else {
            continue;
        };
        let defaults: Vec<String> = bound(row, &default_value(row, derivation_input(row))?).into_iter().map(|b| b.value).collect();
        for b in bound(row, &raw) {
            if let Some(f) = b.fault {
                out.push(format!("{}: `{}` — {}", row.name, b.raw, f));
            } else if b.binding.is_some() || defaults.contains(&b.value) {
                continue;
            } else if owned {
                let valve = row.exemption.flatten().map(|v| format!(", or drop the value and mark each held line {}", v)).unwrap_or_default();
                out.push(format!(
                    "{}: `{}` names no owner under {}=bound — bind it with task:<slug> or permanent:<reason> after it{}",
                    row.name, b.value, EXEMPTION_WIDTH, valve
                ));
            } else if file && wide(&b.value) {
                let valve = row.exemption.flatten().map(|v| format!(", or mark each held line {}", v)).unwrap_or_default();
                out.push(format!(
                    "{}: `{}` is wider than one file under {}=file — name each file, bind it with task:<slug> \
                     or permanent:<reason> after it{}",
                    row.name, b.value, EXEMPTION_WIDTH, valve
                ));
            }
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The exemption-width policy — the one reader of a binding: each value of a
// class knob as spelled, with its binding, in the order the stripped value holds them. The kit is
// validated first, so a malformed binding refuses
pub fn class_bindings(name: &str) -> Result<Vec<(String, Option<Binding>)>, String> {
    let (kit, row) = static_row(name)?;
    resolve(name)?;
    let raw = match layered(kit, row.name, row.shape)? {
        Some((raw, _, _)) => raw,
        None => default_value(row, derivation_input(row))?,
    };
    Ok(bound(row, &raw).into_iter().map(|b| (b.value, b.binding)).collect())
}

// spec: gate-sdk/SPEC.md §check-gate-exemption-tasks — every `task:` binding on a consumer-set class
// value, as knob, value and slug
pub fn task_bindings() -> Result<Vec<(&'static str, String, String)>, String> {
    let mut out = Vec::new();
    for row in STATIC_KITS.iter().flat_map(|k| k.rows).filter(|r| r.in_exemption_class()) {
        for (value, binding) in class_bindings(row.name)? {
            if let Some(Binding::Task(slug)) = binding {
                out.push((row.name, value, slug));
            }
        }
    }
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-provenance-seam — every static indexed or keyed knob a consumer set,
// beside the elements its default does not carry, a keyed pair spelled `<key>=<value>`
pub fn consumer_elements() -> Result<Vec<(&'static str, Vec<String>)>, String> {
    // spec: gate-sdk/SPEC.md §Layout and configuration — an anchored derivation input makes a default
    // element absolute, so both sides are compared folded onto the subject tree
    let els = |v: &Value| -> Vec<String> {
        match v {
            Value::Scalar(_) => Vec::new(),
            Value::Indexed(e) => e.iter().map(|m| crate::walk::folded(m)).collect(),
            Value::Keyed(m) => m.iter().map(|(k, v)| format!("{}={}", k, crate::walk::folded(v))).collect(),
        }
    };
    let mut out = Vec::new();
    for kit in STATIC_KITS {
        for row in kit.rows.iter().filter(|r| r.shape != Shape::Scalar) {
            let (resolved, origin) = resolve(row.name)?;
            if !origin.is_set() {
                continue;
            }
            // spec: gate-sdk/SPEC.md §Layout and configuration — kit prose never holds an anchored
            // element, so a row the root anchors is read as spelled
            let value = if row.anchor == Anchor::Subject { resolved } else { spelled_held(row.name)?.0 };
            let mut default = els(&default_value(row, derivation_input(row))?);
            // spec: canon-kit/SPEC.md §check-provenance-seam — a default derived from an input a
            // designation anchors is also the default the consumer spells
            default.extend(els(&default_value(row, &spelled_input)?));
            let fresh: Vec<String> = els(&value).into_iter().filter(|e| !default.contains(e)).collect();
            if !fresh.is_empty() {
                out.push((row.name, fresh));
            }
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The knob file — a declared static knob's owning kit, and `None` for a name
// the kit's prefix spells without declaring
pub fn static_owner(name: &str) -> Option<&'static Kit> {
    owner(name).filter(|k| k.row(name).is_some())
}

// spec: installer/SPEC.md §doctor — one static knob resolved as a battery run at the root `anchor`
// of a tree whose gates directory is `gates_dir` resolves it, without entering that tree: the same
// precedence and legacy refusals, read uncached because the process's own tree is a different one
pub fn wire_in(anchor: &Path, gates_dir: &str, name: &str) -> Result<String, String> {
    wire_in_value(anchor, gates_dir, name).map(|(v, _)| v.wire())
}

// spec: installer/SPEC.md §impact — every static knob the tree rooted at `anchor` sets, by the set
// origin, with its elements: a scalar's value, an indexed knob's elements, a keyed knob's values; a
// row that does not resolve there is read as unset
pub fn set_in(anchor: &Path, gates_dir: &str) -> Vec<(&'static str, Vec<String>)> {
    let mut out = Vec::new();
    for kit in STATIC_KITS {
        for row in kit.rows {
            let Ok((value, origin)) = wire_in_value(anchor, gates_dir, row.name) else {
                continue;
            };
            if !origin.is_set() {
                continue;
            }
            let els = match value {
                Value::Scalar(s) => vec![s],
                Value::Indexed(e) => e,
                Value::Keyed(m) => m.into_iter().map(|(_, v)| v).collect(),
            };
            out.push((row.name, els.into_iter().filter(|e| !e.is_empty()).collect()));
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §The exemption-width policy — the class flag by name, false off the tables
pub fn is_exemption_class(name: &str) -> bool {
    static_owner(name).and_then(|k| k.row(name)).is_some_and(Row::in_exemption_class)
}

// spec: gate-sdk/SPEC.md §The feature roster — `settings`: a static knob's default and its value in
// the tree at `anchor`, where they differ; a locator or a knob that does not resolve there is `None`
pub fn moved_in(anchor: &Path, gates_dir: &str, name: &str) -> Option<(Value, Value)> {
    if locator(name).is_some() {
        return None;
    }
    let (_, row) = static_row(name).ok()?;
    let (value, _) = wire_in_value(anchor, gates_dir, name).ok()?;
    let default = default_value(row, &at_defaults).ok()?;
    let (default, value) = (keys_sorted(default), keys_sorted(value));
    (default != value).then_some((default, value))
}

fn at_defaults(name: &str) -> Result<(Value, Origin), String> {
    if let Some(l) = locator(name) {
        return Ok(l);
    }
    let (_, row) = static_row(name)?;
    Ok((default_value(row, &at_defaults)?, Origin::Default))
}

fn keys_sorted(v: Value) -> Value {
    match v {
        Value::Keyed(mut m) => {
            m.sort();
            Value::Keyed(m)
        }
        other => other,
    }
}

// spec: installer/SPEC.md §doctor — a derived default's static siblings resolve in that tree too, and
// a relative file locator opens against its root, where that battery runs, never this process's
fn wire_in_value(anchor: &Path, gates_dir: &str, name: &str) -> Result<(Value, Origin), String> {
    let (kit, row) = static_row(name)?;
    let at_root = |var: String| {
        let v = std::env::var(var).unwrap_or_default();
        if v.is_empty() || crate::walk::path_root(&v).is_some() {
            v
        } else {
            crate::walk::child(anchor, &v).display().to_string()
        }
    };
    let knob_file = at_root(kit.knob_file_var());
    let config_file = at_root(format!("{}CONFIG_FILE", kit.prefix()));
    let local_file = at_root(kit.local_knob_file_var());
    let l = load(kit, gates_dir, &knob_file, &config_file, &local_file)?;
    let tree = |n: &str| input_in(anchor, gates_dir, n);
    or_default_by(row, layered_from(&l, row.name, row.shape)?, &tree).map(|(v, o, _)| (v, o))
}

fn input_in(anchor: &Path, gates_dir: &str, name: &str) -> Result<(Value, Origin), String> {
    match locator(name) {
        Some(l) => Ok(l),
        None => wire_in_value(anchor, gates_dir, name),
    }
}

fn lookup(name: &str) -> Result<(Value, Origin), String> {
    lookup_held(name).map(|(v, o, _)| (v, o))
}

// spec: gate-sdk/SPEC.md §The knob file — a derivation's resolver: a static sibling through the
// table as spelled, a locator from the environment or its default, anchored
fn input(name: &str) -> Result<(Value, Origin), String> {
    if let Some(l) = locator(name) {
        return Ok(l);
    }
    spelled_held(name).map(|(v, o, _)| (v, o))
}

fn spelled_input(name: &str) -> Result<(Value, Origin), String> {
    match locator(name) {
        Some((_, origin)) if name == GATES_DIR_VAR => Ok((Value::Scalar(gates_dir_spelled()), origin)),
        _ => input(name),
    }
}

fn anchored_input(name: &str) -> Result<(Value, Origin), String> {
    if let Some(l) = locator(name) {
        return Ok(l);
    }
    lookup(name)
}

// spec: gate-sdk/SPEC.md §The knob file — an exported indexed or keyed name is refused naming the two
// file layers that set it, each the locator's value when set, else its default path
fn exported_message(kit: &'static Kit, row: &Row) -> String {
    let (tracked, local) = (kit.layer_path(false), kit.layer_path(true));
    let article = if row.shape == Shape::Indexed { "an" } else { "a" };
    format!(
        "{}: {} is {} {} knob, and the environment sets no indexed or keyed knob — set it in {} or {}",
        kit.root,
        row.name,
        article,
        row.shape.word(),
        tracked,
        local
    )
}

// spec: gate-sdk/SPEC.md §The knob file — the kit validator runs once per process per kit, at its
// first resolution, and refuses with every finding under the kit's malformed-config lead line; a
// retired scalar or an indexed or keyed name exported in the environment is refused there too
fn validated(kit: &'static Kit) -> Result<(), String> {
    let key = cache_key(kit);
    if let Some((_, r)) = checked()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(k, _)| *k == key)
    {
        return r.clone();
    }
    let run = || -> Result<(), String> {
        if let Some((name, replacement)) = kit.retired.iter().find(|(n, _)| std::env::var_os(n).is_some()) {
            return Err(format!("{}: {}", kit.root, retired_message(name, replacement)));
        }
        if let Some(row) = kit.rows.iter().find(|r| r.shape != Shape::Scalar && std::env::var_os(r.name).is_some()) {
            return Err(exported_message(kit, row));
        }
        let mut findings = Vec::new();
        if let Some((_, check)) = kit.validate {
            let mut values = Values::new();
            for row in kit.rows {
                values.insert(row.name, lookup(row.name)?);
            }
            for fam in kit.families.iter().filter(|f| f.derive.is_none()) {
                let members = declared_family(kit, fam)?
                    .into_iter()
                    .filter_map(|(n, v)| n.strip_prefix(fam.prefix).map(|s| (s.to_string(), v)))
                    .collect();
                values.insert(fam.prefix, (Value::Keyed(members), Origin::Default));
            }
            findings = check(&values);
        }
        findings.extend(width_findings(kit)?);
        if findings.is_empty() {
            return Ok(());
        }
        let noun = kit.validate.map_or_else(|| format!("{} config", kit.stem()), |(n, _)| n.to_string());
        Err(format!(
            "{}: malformed {} — the gates cannot run:\n  {}",
            kit.root,
            noun,
            findings.join("\n  ")
        ))
    };
    let r = run();
    checked()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((key, r.clone()));
    r
}

pub fn resolve(name: &str) -> Result<(Value, Origin), String> {
    let (kit, _) = static_row(name)?;
    validated(kit)?;
    lookup(name)
}

// spec: gate-sdk/SPEC.md §The knob file — a kit's family read. A declared family's prefix answers its
// members: derived, then either file's, then the environment's, each replacing the one before. Any
// other prefix answers every declared scalar under it, then an open kit's consumer scalars
pub fn family(prefix: &str) -> Result<Vec<(String, String)>, String> {
    let kit = owner(prefix).ok_or_else(|| format!("{} is not a statically owned prefix", prefix))?;
    validated(kit)?;
    if let Some(fam) = kit.families.iter().find(|f| f.prefix == prefix) {
        return declared_family(kit, fam);
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for row in kit.rows.iter().filter(|r| r.shape == Shape::Scalar && r.name.starts_with(prefix)) {
        out.push((row.name.to_string(), lookup(row.name)?.0.wire()));
    }
    if kit.open_family {
        let l = layers(kit);
        let l = l.as_ref().as_ref().map_err(String::clone)?;
        let consumer: std::collections::BTreeSet<&String> = l
            .local
            .keys()
            .chain(l.tracked.keys())
            .filter(|n| kit.row(n).is_none() && n.starts_with(prefix))
            .collect();
        for name in consumer {
            if let Some((v, _, _)) = layered(kit, name, Shape::Scalar)? {
                out.push((name.clone(), v.wire()));
            }
        }
    }
    Ok(out)
}

fn declared_family(kit: &'static Kit, fam: &'static Family) -> Result<Vec<(String, String)>, String> {
    let mut members: BTreeMap<String, String> = BTreeMap::new();
    if let Some(derive) = fam.derive {
        for (suffix, value) in derive(&anchored_input)? {
            members.insert(format!("{}{}", fam.prefix, suffix), value);
        }
    }
    let l = layers(kit);
    let l = l.as_ref().as_ref().map_err(String::clone)?;
    for layer in [&l.tracked, &l.local] {
        for (name, held) in layer {
            if let (Some(f), Held::Value(Value::Scalar(v))) = (kit.family_of(name), held) {
                if f.prefix == fam.prefix {
                    members.insert(name.clone(), v.clone());
                }
            }
        }
    }
    for (name, v) in std::env::vars() {
        if kit.family_of(&name).is_some_and(|f| f.prefix == fam.prefix) {
            members.insert(name, v);
        }
    }
    Ok(members.into_iter().collect())
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the one function every knob read resolves through, in the
// serialization every reader parses: a locator from the environment or its default, any other name
// from its owning kit, and a name no static kit owns is refused
pub fn wire(name: &str) -> Result<String, String> {
    if let Some((v, _)) = locator(name) {
        return Ok(v.wire());
    }
    if owner(name).is_none() {
        return declared_wire(name);
    }
    resolve(name).map(|(v, _)| v.wire())
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a knob as spelled, before its row's anchor: the
// read of a corpus member of the subject tree or a spelling rendered into a tracked file
pub fn wire_spelled(name: &str) -> Result<String, String> {
    if let Some((v, _)) = locator(name) {
        return Ok(v.wire());
    }
    let (kit, _) = static_row(name)?;
    validated(kit)?;
    spelled_held(name).map(|(v, _, _)| v.wire())
}

type Declared = Arc<Result<Vec<crate::registry::DeclaredKnob>, String>>;

fn declared_cache() -> &'static Mutex<Vec<(String, Declared)>> {
    static DECLARED: Mutex<Vec<(String, Declared)>> = Mutex::new(Vec::new());
    &DECLARED
}

// spec: gate-sdk/SPEC.md §The declaration cohort — a name no static kit owns resolves only where a
// descriptor in the resolved gates directory declares it: from the environment, the wire's own
// serialization for an indexed knob, then the declaring line's value
fn declared_wire(name: &str) -> Result<String, String> {
    let dir = gates_dir();
    let set = {
        let mut held = declared_cache().lock().unwrap_or_else(|e| e.into_inner());
        match held.iter().find(|(d, _)| *d == dir) {
            Some((_, s)) => s.clone(),
            None => {
                let s: Declared = Arc::new(crate::registry::descriptor_knobs(&dir));
                held.push((dir.clone(), s.clone()));
                s
            }
        }
    };
    let set = set.as_ref().as_ref().map_err(String::clone)?;
    let Some(d) = set.iter().find(|d| d.name == name) else {
        return Err(format!(
            "{} is not a statically owned knob, and no descriptor in {} declares it on a `{}` line",
            name,
            dir,
            crate::registry::KNOB_LINE
        ));
    };
    match std::env::var(name) {
        Ok(v) => Ok(v),
        Err(_) => Ok(d.value.wire()),
    }
}

// spec: gate-sdk/SPEC.md §The non-gate arm — one line per element in the roster's grammar, and one
// line with an empty third field for an empty collection
fn render(out: &mut String, row: &'static Row, v: Value) {
    let lines: Vec<String> = match v {
        Value::Scalar(s) => vec![s],
        Value::Indexed(e) => e,
        Value::Keyed(m) => m.into_iter().map(|(k, v)| format!("{}={}", k, v)).collect(),
    };
    if lines.is_empty() {
        out.push_str(&format!("{}\t{}\t\n", row.name, row.shape.word()));
    }
    for l in lines {
        out.push_str(&format!("{}\t{}\t{}\n", row.name, row.shape.word(), l));
    }
}

fn defaults_only(name: &str) -> Result<(Value, Origin), String> {
    if locator(name).is_some() {
        return Ok((Value::Scalar(format!("${{{}}}", name)), Origin::Placeholder));
    }
    let (_, row) = static_row(name)?;
    Ok((default_value(row, &defaults_only)?, Origin::Default))
}

// spec: gate-sdk/SPEC.md §check-hook-knobs-fresh — a knob's owning kit, shape word and the default
// `--emit knob-roster` renders for it
pub fn default_of(name: &str) -> Result<(&'static str, &'static str, Value), String> {
    let (kit, row) = static_row(name)?;
    let (v, _) = defaults_only(name)?;
    Ok((kit.root, row.shape.word(), v))
}

// spec: gate-sdk/SPEC.md §The non-gate arm — `--emit knob-roster`, a locator input rendered as
// `${NAME}` because its value is the invoking environment's; `class_only` is `--exemption-class`
pub fn roster(class_only: bool) -> Result<String, String> {
    let mut out = String::new();
    for kit in STATIC_KITS {
        for row in kit.rows.iter().filter(|r| !class_only || r.in_exemption_class()) {
            let (v, _) = defaults_only(row.name)?;
            render(&mut out, row, v);
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the subset operand, the one token the arm's grammar names
pub const EXEMPTION_CLASS_FLAG: &str = "--exemption-class";

pub fn emit(args: &[String]) -> Result<String, crate::exit::Fault> {
    roster(args.iter().any(|a| a == EXEMPTION_CLASS_FLAG)).map_err(crate::exit::Fault::refused)
}

// spec: gate-sdk/SPEC.md §The non-gate arm — `--emit knob-values`: the resolved value of each named
// static knob in the invoking tree, in the roster's grammar; its declared set is its argv's closure
pub const ARGV_STATIC_KNOBS: &str = "@argv-static-knobs";

pub const VALUES_USAGE: &str = "usage: --emit knob-values <NAME>...";

pub fn values(args: &[String]) -> Result<String, crate::exit::Fault> {
    use crate::exit::Fault;
    if args.is_empty() {
        return Err(Fault::usage(format!("needs at least one static knob name\n{}", VALUES_USAGE)));
    }
    let mut out = String::new();
    for name in args {
        let (_, row) = static_row(name).map_err(|e| Fault::refused(format!("{}\n{}", e, VALUES_USAGE)))?;
        let (v, _) = resolve(name).map_err(Fault::refused)?;
        render(&mut out, row, v);
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the two-repository seam a split-layout reader
// is cased on: the subject tree is this checkout, and a second git repository holding the project's
// state is designated as the configuration root, every static knob at its default
#[cfg(test)]
pub(crate) struct Split {
    pub root: String,
    pub subject: String,
}

#[cfg(test)]
impl Split {
    pub fn path(&self, rel: &str) -> String {
        format!("{}/{}", self.root, rel)
    }

    pub fn write(&self, rel: &str, body: &str) -> String {
        let p = self.path(rel);
        if let Some(parent) = std::path::Path::new(&p).parent() {
            std::fs::create_dir_all(parent).expect("the holder's directory");
        }
        std::fs::write(&p, body).expect("a holder file");
        p
    }

    pub fn git(&self, args: &[&str]) -> String {
        let mut full = vec!["-C", &self.root, "-c", "user.name=t", "-c", "user.email=t@e.test", "-c", "commit.gpgsign=false"];
        full.extend_from_slice(args);
        let done = crate::proc::run(&crate::programs::GIT, &full).expect("git did not run");
        let out = done.stdout().unwrap_or_else(|| panic!("git {:?}: {:?}", args, done.failure_report()));
        String::from_utf8_lossy(out).trim().to_string()
    }

    pub fn commit_all(&self, msg: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", msg]);
        self.git(&["rev-parse", "HEAD"])
    }
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the case holds the guard; the designation and
// every knob the case's environment carried are restored after `f`, a panicking one's included
#[cfg(test)]
pub(crate) fn split_layout(env: &crate::knobenv::KnobEnv, tag: &str, f: impl FnOnce(&Split)) {
    let held: Vec<(String, String)> = std::env::vars()
        .filter(|(n, _)| owner(n).is_some() || n == crate::walk::PROJECT_VAR)
        .collect();
    for (n, _) in &held {
        env.remove(n);
    }
    let d = crate::scratch::temp_spelled(crate::walk::child, &format!("checkwright-split-{}.{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("scratch");
    let split = Split { root: d.display().to_string(), subject: crate::walk::toplevel().expect("the subject tree") };
    split.git(&["init", "-q"]);
    env.set(crate::walk::PROJECT_VAR, &split.root);
    reset(env);
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&split)));
    env.remove(crate::walk::PROJECT_VAR);
    for (n, v) in &held {
        env.set(n, v);
    }
    reset(env);
    if let Err(e) = run {
        std::panic::resume_unwind(e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::knobenv;

    #[test]
    fn a_headed_packing_splits_after_the_longest_head_and_else_at_the_first_separator() {
        let p = Packing { sep: ' ', fields: &[("path", None), ("key", None)], head: Some("UNUSED") };
        let heads = ["my conf", "my conf.d/b c"];
        let got: Vec<Vec<String>> = unpack_wire(&p, "my conf KEY V\tmy conf.d/b c K\tother.conf KEY", &heads)
            .into_iter()
            .map(|el| el.into_iter().flat_map(|(_, m)| m).collect())
            .collect();
        assert_eq!(got, vec![vec!["my conf", "KEY V"], vec!["my conf.d/b c", "K"], vec!["other.conf", "KEY"]]);
    }

    #[test]
    fn an_unheaded_space_packing_splits_at_a_blank_run_as_the_width_element_reads() {
        let p = Packing { sep: ' ', fields: &[("width", None), ("glob", None)], head: None };
        let got: Vec<Vec<String>> = unpack_wire(&p, "120 docs/*.md\t 80   README.md \t72", &[])
            .into_iter()
            .map(|el| el.into_iter().flat_map(|(_, m)| m).collect())
            .collect();
        assert_eq!(got, vec![vec!["120", "docs/*.md"], vec!["80", "README.md"], vec!["72", ""]]);
    }

    struct Scratch(crate::scratch::Scratch);

    impl Scratch {
        fn new(tag: &str) -> Scratch {
            let d = crate::scratch::temp_spelled(
                crate::walk::child,
                &format!("checkwright-knobs-{}.{}", tag, std::process::id()),
            );
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).expect("scratch");
            Scratch(d)
        }
        fn write(&self, rel: &str, body: &str) -> String {
            let p = crate::walk::child(&self.0, rel);
            std::fs::write(&p, body).expect("write");
            p.display().to_string()
        }
        fn dir(&self) -> String {
            self.0.display().to_string()
        }
    }

    fn clean(env: &knobenv::KnobEnv, dir: &str) {
        env.set("GATE_SDK_GATES_DIR", dir);
        env.remove(OVERLAYS_VAR);
        for k in STATIC_KITS {
            env.remove(&k.knob_file_var());
            env.remove(&k.local_knob_file_var());
            env.remove(&format!("{}CONFIG_FILE", k.prefix()));
            for r in k.rows {
                env.remove(r.name);
            }
            for (n, _) in k.retired.iter().chain(k.removed) {
                env.remove(n);
            }
        }
        reset(env);
    }

    const SDK_INPUTS: &[&str] = &["GATE_SDK_WORKFLOW_DIR", "GATE_SDK_TMP_DIR", "GATE_SDK_QUEUE_FILE"];

    fn pin_inputs(env: &knobenv::KnobEnv, dir: &str) {
        for n in SDK_INPUTS {
            env.set(n, dir);
        }
    }

    fn unpin(env: &knobenv::KnobEnv) {
        for n in SDK_INPUTS {
            env.remove(n);
        }
    }

    fn restore(env: &knobenv::KnobEnv) {
        env.remove("GATE_SDK_GATES_DIR");
        reset(env);
    }

    #[test]
    fn precedence_is_env_then_local_then_tracked_then_default() {
        let env = knobenv::lock();
        let s = Scratch::new("precedence");
        clean(&env, &s.dir());
        assert_eq!(resolve("DOCTRINE_KIT_AGENT_FILE").unwrap(), (Value::Scalar("CLAUDE.md".into()), Origin::Default));
        s.write("doctrine-config.knobs", "DOCTRINE_KIT_AGENT_FILE = TRACKED.md\n");
        reset(&env);
        assert_eq!(resolve("DOCTRINE_KIT_AGENT_FILE").unwrap().1, Origin::Tracked);
        s.write("doctrine-config.local.knobs", "DOCTRINE_KIT_AGENT_FILE = LOCAL.md\n");
        reset(&env);
        assert_eq!(resolve("DOCTRINE_KIT_AGENT_FILE").unwrap(), (Value::Scalar("LOCAL.md".into()), Origin::Local));
        env.set("DOCTRINE_KIT_AGENT_FILE", "ENV.md");
        assert_eq!(resolve("DOCTRINE_KIT_AGENT_FILE").unwrap(), (Value::Scalar("ENV.md".into()), Origin::Env));
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: installer/SPEC.md §doctor — a tree's knob read from its own gates directory, not the
    // process's: the tracked file there answers, the environment still leads, and an empty tree
    // answers the default
    #[test]
    fn a_knob_resolves_in_a_named_gates_directory_without_entering_it() {
        let env = knobenv::lock();
        let here = Scratch::new("wire-in-here");
        let tree = Scratch::new("wire-in-tree");
        clean(&env, &here.dir());
        here.write("gate-sdk-config.knobs", "GATE_SDK_PORTABILITY_PATHS = here.sh\n");
        assert_eq!(wire_in(Path::new(&tree.dir()), &tree.dir(), "GATE_SDK_PORTABILITY_PATHS").unwrap(), "");
        tree.write("gate-sdk-config.knobs", "GATE_SDK_PORTABILITY_PATHS = tree.sh\n");
        assert_eq!(wire_in(Path::new(&tree.dir()), &tree.dir(), "GATE_SDK_PORTABILITY_PATHS").unwrap(), "tree.sh");
        env.set("GATE_SDK_PORTABILITY_PATHS", "env.sh");
        assert_eq!(wire_in(Path::new(&tree.dir()), &tree.dir(), "GATE_SDK_PORTABILITY_PATHS").unwrap(), "env.sh");
        assert!(wire_in(Path::new(&tree.dir()), &tree.dir(), "PROBE_KIT_ARMING").is_err());
        clean(&env, &here.dir());
        restore(&env);
    }

    // spec: installer/SPEC.md §doctor — a derived default's static sibling resolves in the named
    // tree, never the process's own
    #[test]
    fn a_derived_default_resolves_its_sibling_in_the_named_tree() {
        let env = knobenv::lock();
        let here = Scratch::new("wire-in-derived-here");
        let tree = Scratch::new("wire-in-derived-tree");
        clean(&env, &here.dir());
        here.write("gate-sdk-config.knobs", "GATE_SDK_QUEUE_FILE = HERE.md\n");
        tree.write("gate-sdk-config.knobs", "GATE_SDK_QUEUE_FILE = TREE.md\n");
        reset(&env);
        assert_eq!(wire_in(Path::new(&tree.dir()), &tree.dir(), "LIFECYCLE_KIT_QUEUE_FILE").unwrap(), "TREE.md");
        clean(&env, &here.dir());
        restore(&env);
    }

    // spec: canon-kit/SPEC.md §Layout and configuration — the lookup command and its bound default to
    // gate-sdk's, and a canon-kit command set empty keeps its readers on the queue
    #[test]
    fn the_task_lookup_knobs_default_to_gate_sdks_and_an_empty_canon_command_is_no_command() {
        let env = knobenv::lock();
        let s = Scratch::new("task-lookup-derived");
        clean(&env, &s.dir());
        let read = || (resolve("CANON_KIT_TASK_LOOKUP_CMD").unwrap(), resolve("CANON_KIT_TASK_LOOKUP_TIMEOUT").unwrap());
        reset(&env);
        assert_eq!(
            read(),
            ((Value::Indexed(vec![]), Origin::Default), (Value::Scalar("10".into()), Origin::Default))
        );
        s.write("gate-sdk-config.knobs", "GATE_SDK_TASK_LOOKUP_CMD[] = bash\nGATE_SDK_TASK_LOOKUP_CMD[] = look.sh\nGATE_SDK_TASK_LOOKUP_TIMEOUT = 3\n");
        reset(&env);
        let argv = Value::Indexed(vec!["bash".into(), "look.sh".into()]);
        assert_eq!(read(), ((argv.clone(), Origin::Default), (Value::Scalar("3".into()), Origin::Default)));
        s.write("canon-config.knobs", "CANON_KIT_TASK_LOOKUP_CMD =\n");
        reset(&env);
        assert_eq!(resolve("CANON_KIT_TASK_LOOKUP_CMD").unwrap(), (Value::Indexed(vec![]), Origin::Tracked));
        assert_eq!(resolve("GATE_SDK_TASK_LOOKUP_CMD").unwrap().0, argv);
        clean(&env, &s.dir());
        restore(&env);
    }

    fn command_rows() -> Vec<(&'static Kit, &'static Row)> {
        STATIC_KITS.iter().flat_map(|k| k.rows.iter().filter(|r| r.command).map(move |r| (*k, r))).collect()
    }

    // spec: gate-sdk/SPEC.md §The knob file — every indexed `_CMD` row is a command row, the foreign
    // adapter tables excepted, whose elements each name an adapter
    #[test]
    fn every_indexed_command_name_is_a_command_row() {
        let table = |n: &str| n.starts_with("DELEGATION_KIT_FOREIGN_");
        let named: Vec<&str> = STATIC_KITS
            .iter()
            .flat_map(|k| k.rows)
            .filter(|r| r.shape == Shape::Indexed && r.name.ends_with("_CMD") && !table(r.name))
            .map(|r| r.name)
            .collect();
        let rows: Vec<&str> = command_rows().iter().map(|(_, r)| r.name).filter(|n| !n.starts_with("SITE_KIT_")).collect();
        assert_eq!(rows, named);
        assert!(named.len() > 1);
        for r in ["SITE_KIT_RENDERER", "SITE_KIT_RENDERER_BATCH", "SITE_KIT_LIQUID_PARSER"] {
            assert!(command_rows().iter().any(|(_, c)| c.name == r), "{}", r);
        }
        assert!(command_rows().iter().all(|(_, r)| r.shape == Shape::Indexed));
    }

    // spec: gate-sdk/SPEC.md §The knob file — on every command knob empty elements alone are no command,
    // the consumer's setting still the one that answers, and any other argv stands as written
    #[test]
    fn a_command_knob_of_empty_elements_alone_is_no_command() {
        let env = knobenv::lock();
        let s = Scratch::new("command-empty");
        clean(&env, &s.dir());
        for (kit, row) in command_rows() {
            let file = format!("{}-config.knobs", kit.stem());
            let set = |els: &[&str]| {
                s.write(&file, &els.iter().map(|e| format!("{}[] = {}\n", row.name, e)).collect::<String>());
                reset(&env);
                (resolve(row.name).unwrap(), crate::walk::knob_array(row.name).unwrap())
            };
            for empty in [&[""][..], &["", ""], &["", "", ""]] {
                assert_eq!(set(empty), ((Value::Indexed(vec![]), Origin::Tracked), vec![]), "{} {:?}", row.name, empty);
            }
            for argv in [&["", "x"][..], &["x", ""], &["x", "", "y"]] {
                let want: Vec<String> = argv.iter().map(|e| e.to_string()).collect();
                assert_eq!(set(argv), ((Value::Indexed(want.clone()), Origin::Tracked), want), "{}", row.name);
            }
            s.write(&file, "");
        }
        s.write("queue-config.knobs", "QUEUE_KIT_TRACKS[] =\nQUEUE_KIT_TRACKS[] =\n");
        reset(&env);
        assert_eq!(lookup("QUEUE_KIT_TRACKS").unwrap().0, Value::Indexed(vec!["".into(), "".into()]));
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: installer/SPEC.md §doctor — a relative knob-file override opens against the named tree's
    // root, where its battery runs: a file only there answers, and a root lacking it is refused
    #[test]
    fn a_relative_knob_file_override_opens_against_the_named_root() {
        let env = knobenv::lock();
        let here = Scratch::new("wire-in-rel-here");
        let root = Scratch::new("wire-in-rel-root");
        clean(&env, &here.dir());
        let rel = format!("wire-in-rel-{}.knobs", std::process::id());
        assert!(!Path::new(&rel).exists(), "{} sits in the process directory", rel);
        root.write(&rel, "GATE_SDK_PORTABILITY_PATHS = root.sh\n");
        env.set("GATE_SDK_KNOB_FILE", &rel);
        let got = wire_in(Path::new(&root.dir()), &here.dir(), "GATE_SDK_PORTABILITY_PATHS");
        let absent = wire_in(Path::new(&here.dir()), &here.dir(), "GATE_SDK_PORTABILITY_PATHS");
        assert_eq!(got.unwrap(), "root.sh");
        let absent = absent.unwrap_err();
        assert!(absent.contains("GATE_SDK_KNOB_FILE") && absent.contains(&here.dir()), "{}", absent);
        clean(&env, &here.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The declaration cohort — a descriptor-declared knob resolves from the
    // environment, then its declaring line, a scalar and an indexed knob alike
    #[test]
    fn a_declared_scalar_and_indexed_knob_resolve_environment_first() {
        let env = knobenv::lock();
        let s = Scratch::new("declared");
        clean(&env, &s.dir());
        env.remove("GATE_LOCAL_PROBE_PAGE");
        env.remove("GATE_LOCAL_PROBE_SITES");
        s.write(
            "check-probe.gate",
            "# graph: couples=x tier=precommit\n# knob: GATE_LOCAL_PROBE_PAGE = docs/page.md\n\
             # knob: GATE_LOCAL_PROBE_SITES[] = a.md\n# knob: GATE_LOCAL_PROBE_SITES[] = b c.md\n",
        );
        reset(&env);
        assert_eq!(wire("GATE_LOCAL_PROBE_PAGE").unwrap(), "docs/page.md");
        assert_eq!(crate::walk::knob_array("GATE_LOCAL_PROBE_SITES").unwrap(), vec!["a.md", "b c.md"]);
        env.set("GATE_LOCAL_PROBE_PAGE", "env.md");
        env.set("GATE_LOCAL_PROBE_SITES", "x.md\ty.md");
        assert_eq!(wire("GATE_LOCAL_PROBE_PAGE").unwrap(), "env.md");
        assert_eq!(crate::walk::knob_array("GATE_LOCAL_PROBE_SITES").unwrap(), vec!["x.md", "y.md"]);
        env.remove("GATE_LOCAL_PROBE_PAGE");
        env.remove("GATE_LOCAL_PROBE_SITES");
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The declaration cohort — each name has one producer: a static kit's
    // name on a `# knob:` line and a name two descriptors declare are refused, naming the files
    #[test]
    fn a_static_name_or_a_second_declaration_on_a_knob_line_refuses() {
        let env = knobenv::lock();
        let s = Scratch::new("declared-refusals");
        clean(&env, &s.dir());
        s.write("check-a.gate", "# knob: GATE_SDK_WORKFLOW_DIR = elsewhere\n");
        reset(&env);
        let e = wire("GATE_LOCAL_PROBE_PAGE").unwrap_err();
        assert!(e.contains("check-a.gate:1") && e.contains("gate-sdk"), "{}", e);
        s.write("check-a.gate", "# knob: GATE_LOCAL_PROBE_PAGE = a.md\n");
        s.write("check-b.gate", "# graph: couples=x\n# knob: GATE_LOCAL_PROBE_PAGE = b.md\n");
        reset(&env);
        let e = wire("GATE_LOCAL_PROBE_PAGE").unwrap_err();
        assert!(e.contains("check-b.gate:2") && e.contains("check-a.gate"), "{}", e);
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The declaration cohort — an undeclared name stays refused, so the
    // environment alone never makes a name a knob
    #[test]
    fn an_undeclared_local_name_stays_refused_whatever_the_environment_carries() {
        let env = knobenv::lock();
        let s = Scratch::new("declared-undeclared");
        clean(&env, &s.dir());
        s.write("check-a.gate", "# knob: GATE_LOCAL_PROBE_PAGE = a.md\n");
        env.set("GATE_LOCAL_PROBE_SITES", "x.md");
        reset(&env);
        let e = wire("GATE_LOCAL_PROBE_SITES").unwrap_err();
        assert!(e.contains("no descriptor"), "{}", e);
        env.remove("GATE_LOCAL_PROBE_SITES");
        clean(&env, &s.dir());
        restore(&env);
    }

    #[test]
    fn an_indexed_knob_is_refused_from_the_environment_and_replaced_whole() {
        let env = knobenv::lock();
        let s = Scratch::new("indexed");
        clean(&env, &s.dir());
        env.set("SITE_KIT_EXEMPT_PATHS", "from-env");
        assert!(wire("SITE_KIT_EXEMPT_PATHS").unwrap_err().contains("SITE_KIT_EXEMPT_PATHS is an indexed knob"));
        env.remove("SITE_KIT_EXEMPT_PATHS");
        reset(&env);
        assert_eq!(wire("SITE_KIT_EXEMPT_PATHS").unwrap(), "*/gate-tests/*\t*docs/posts/*");
        s.write("site-config.knobs", "SITE_KIT_EXEMPT_PATHS[] = only one\n");
        reset(&env);
        assert_eq!(wire("SITE_KIT_EXEMPT_PATHS").unwrap(), "only one");
        s.write("site-config.knobs", "SITE_KIT_EXEMPT_PATHS =\n");
        reset(&env);
        assert_eq!(wire("SITE_KIT_EXEMPT_PATHS").unwrap(), "");
        clean(&env, &s.dir());
        restore(&env);
    }

    #[test]
    fn every_file_refusal_names_its_file_and_line() {
        let env = knobenv::lock();
        let s = Scratch::new("refusals");
        let undeclared_line = format!("{}NOPE = 1\n", site_kit::KIT.prefix());
        for (body, want) in [
            (undeclared_line.as_str(), "not a site-kit knob"),
            ("SITE_KIT_CNAME[] = x\n", "is declared scalar"),
            ("SITE_KIT_ALIASES = x\n", "is declared indexed"),
            ("SITE_KIT_ALIASES[k] = x\n", "is declared indexed"),
            ("SITE_KIT_CNAME = a\nSITE_KIT_CNAME = b\n", "given twice"),
            ("SITE_KIT_ALIASES =\nSITE_KIT_ALIASES[] = a\n", "given twice"),
            ("GATE_SDK_TMP_DIR = x\n", "not a site-kit knob"),
            ("site_kit_cname = x\n", "SCREAMING_SNAKE"),
        ] {
            clean(&env, &s.dir());
            let p = s.write("site-config.knobs", &format!("# header\n{}", body));
            reset(&env);
            let e = resolve("SITE_KIT_CNAME").expect_err(body);
            let lno = body.lines().count() + 1;
            assert!(e.starts_with(&format!("{}:{}: ", p, lno)), "{:?}: {}", body, e);
            assert!(e.contains(want), "{:?}: {}", body, e);
        }
        clean(&env, &s.dir());
        restore(&env);
    }

    #[test]
    fn the_legacy_configs_and_a_set_missing_knob_file_are_refused() {
        let env = knobenv::lock();
        let s = Scratch::new("legacy");
        clean(&env, &s.dir());
        s.write("site-config.local.sh", "SITE_KIT_CNAME=x\n");
        assert!(resolve("SITE_KIT_CNAME").unwrap_err().contains("site-config.local.knobs"));
        std::fs::remove_file(s.0.join("site-config.local.sh")).unwrap();
        s.write("site-config.sh", "SITE_KIT_CNAME=x\n");
        reset(&env);
        assert!(resolve("SITE_KIT_CNAME").unwrap_err().contains("is a shell config"));
        std::fs::remove_file(s.0.join("site-config.sh")).unwrap();

        let empty = s.write("empty.sh", "");
        env.set("SITE_KIT_CONFIG_FILE", &empty);
        reset(&env);
        assert!(resolve("SITE_KIT_CNAME").is_ok(), "an empty pinned shell config is inert");
        let full = s.write("full.sh", "SITE_KIT_CNAME=x\n");
        env.set("SITE_KIT_CONFIG_FILE", &full);
        assert!(resolve("SITE_KIT_CNAME").unwrap_err().contains("SITE_KIT_KNOB_FILE"));
        env.remove("SITE_KIT_CONFIG_FILE");

        env.set("SITE_KIT_KNOB_FILE", &format!("{}/absent.knobs", s.dir()));
        assert!(resolve("SITE_KIT_CNAME").unwrap_err().contains("does not exist"));
        let pinned = s.write("pinned.knobs", "SITE_KIT_CNAME = PINNED\n");
        env.set("SITE_KIT_KNOB_FILE", &pinned);
        assert_eq!(wire("SITE_KIT_CNAME").unwrap(), "PINNED");

        s.write("site-config.local.knobs", "SITE_KIT_CNAME = BESIDE\n");
        reset(&env);
        assert_eq!(wire("SITE_KIT_CNAME").unwrap(), "BESIDE", "a relocated tracked file leaves the overlay where it is");
        env.set("SITE_KIT_LOCAL_KNOB_FILE", &format!("{}/absent.local.knobs", s.dir()));
        let absent = resolve("SITE_KIT_CNAME").unwrap_err();
        assert!(absent.contains("SITE_KIT_LOCAL_KNOB_FILE") && absent.contains("does not exist"), "{}", absent);
        let named = s.write("named.local.knobs", "SITE_KIT_CNAME = NAMED\n");
        env.set("SITE_KIT_LOCAL_KNOB_FILE", &named);
        assert_eq!(wire("SITE_KIT_CNAME").unwrap(), "NAMED");
        let none = s.write("none.local.knobs", "");
        env.set("SITE_KIT_LOCAL_KNOB_FILE", &none);
        assert_eq!(wire("SITE_KIT_CNAME").unwrap(), "PINNED", "a named empty overlay leaves the one beside the gates directory unread");
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — `on` and empty read the overlay, `off` reads the tracked
    // file past it with no reset between, and any other value refuses naming the switch
    #[test]
    fn the_overlay_switch_skips_the_local_layer_under_off() {
        let env = knobenv::lock();
        let s = Scratch::new("overlays-off");
        clean(&env, &s.dir());
        s.write("site-config.knobs", "SITE_KIT_CNAME = TRACKED\n");
        s.write("site-config.local.knobs", "SITE_KIT_CNAME = LOCAL\n");
        assert_eq!(resolve("SITE_KIT_CNAME").unwrap(), (Value::Scalar("LOCAL".into()), Origin::Local));
        for on in ["on", ""] {
            env.set(OVERLAYS_VAR, on);
            assert_eq!(wire("SITE_KIT_CNAME").unwrap(), "LOCAL", "under '{}'", on);
        }
        env.set(OVERLAYS_VAR, "off");
        assert_eq!(resolve("SITE_KIT_CNAME").unwrap(), (Value::Scalar("TRACKED".into()), Origin::Tracked));
        for bad in ["Off", "no"] {
            env.set(OVERLAYS_VAR, bad);
            let e = resolve("SITE_KIT_CNAME").unwrap_err();
            assert!(e.contains(&format!("{} must be on|off (got '{}')", OVERLAYS_VAR, bad)), "{}", e);
        }
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — under `off` the layer's own refusals go with it: a
    // set-but-missing locator, a relative one in a tree-free read and a legacy local shell config
    #[test]
    fn the_overlay_layers_refusals_are_skipped_under_off() {
        let env = knobenv::lock();
        let s = Scratch::new("overlays-off-refusals");
        clean(&env, &s.dir());
        env.set(OVERLAYS_VAR, "off");
        env.set("SITE_KIT_LOCAL_KNOB_FILE", &format!("{}/absent.local.knobs", s.dir()));
        assert!(resolve("SITE_KIT_CNAME").is_ok());
        env.set("SITE_KIT_LOCAL_KNOB_FILE", "relative.local.knobs");
        crate::hook::set_tree_free(true);
        reset(&env);
        let free = resolve("SITE_KIT_CNAME");
        crate::hook::set_tree_free(false);
        assert!(free.is_ok(), "{:?}", free);
        env.remove("SITE_KIT_LOCAL_KNOB_FILE");
        s.write("site-config.local.sh", "SITE_KIT_CNAME=x\n");
        reset(&env);
        assert!(resolve("SITE_KIT_CNAME").is_ok());
        s.write("site-config.sh", "SITE_KIT_CNAME=x\n");
        reset(&env);
        assert!(resolve("SITE_KIT_CNAME").unwrap_err().contains("is a shell config"), "the tracked legacy refusal stays");
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — under `off` no local layer is listed, and the note's
    // files are the overlays present at their default or named path
    #[test]
    fn under_off_no_local_layer_is_listed_and_each_present_overlay_is_noted() {
        let env = knobenv::lock();
        let s = Scratch::new("overlays-off-files");
        clean(&env, &s.dir());
        let local = s.write("site-config.local.knobs", "SITE_KIT_CNAME = LOCAL\n");
        let named = s.write("elsewhere.local.knobs", "");
        env.set("DOCTRINE_KIT_LOCAL_KNOB_FILE", &named);
        assert!(layer_files().unwrap().iter().any(|f| f.layer == "local"));
        assert!(unread_overlays().is_empty(), "nothing is unread under on");
        env.set(OVERLAYS_VAR, "off");
        assert!(layer_files().unwrap().iter().all(|f| f.layer == "tracked"));
        let mut got = unread_overlays();
        got.sort();
        let mut want = vec![named, local];
        want.sort();
        assert_eq!(got, want);
        clean(&env, &s.dir());
        restore(&env);
    }

    static KEYED_KIT: Kit = Kit {
        root: "probe-kit",
        rows: &[Row::keyed("PROBE_KIT_MAP", &[])],
        validate: None,
        open_family: false,
        families: &[],
        retired: &[],
        removed: &[],
        env_only: &[],
    };

    #[test]
    fn a_keyed_knob_takes_pairs_sorted_and_refuses_a_repeated_key_or_an_element() {
        let _env = crate::knobenv::lock();
        let got = layer(&KEYED_KIT, "f", "PROBE_KIT_MAP[b] = 2 = two\nPROBE_KIT_MAP[a] = 1\n").expect("parses");
        assert_eq!(materialize(&got["PROBE_KIT_MAP"]).unwrap().0.wire(), "a=1\tb=2 = two");
        assert!(layer(&KEYED_KIT, "f", "PROBE_KIT_MAP[a] = 1\nPROBE_KIT_MAP[a] = 2\n").unwrap_err().starts_with("f:2: "));
        assert!(layer(&KEYED_KIT, "f", "PROBE_KIT_MAP[] = 1\n").unwrap_err().contains("is declared keyed"));
        assert_eq!(materialize(&layer(&KEYED_KIT, "f", "PROBE_KIT_MAP =\n").expect("empties")["PROBE_KIT_MAP"]).unwrap().0.wire(), "");
    }

    // spec: gate-sdk/SPEC.md §The knob file — a scratch tree holding one kit root with a fixture suite
    // and its checks, named by the kit-root override the family derivation reads
    fn fixture_tree(env: &knobenv::KnobEnv, s: &Scratch) -> String {
        let kit = s.0.join("probe-kit");
        std::fs::create_dir_all(kit.join("gate-tests")).expect("tests dir");
        std::fs::create_dir_all(kit.join("checks")).expect("checks dir");
        pin_inputs(env, &s.dir());
        let here = crate::walk::cwd().expect("the test has a working directory");
        let rel = crate::walk::relative_to(&here, &kit.display().to_string());
        env.set("GATE_SDK_KIT_DIRS", &rel);
        env.set("GATE_SDK_ROOT", "sdk");
        reset(env);
        rel
    }

    fn unfixture(env: &knobenv::KnobEnv) {
        unpin(env);
        env.remove("GATE_SDK_KIT_DIRS");
        env.remove("GATE_SDK_ROOT");
        reset(env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — a declared family's members: derived, replaced by a file
    // member of the same name, outranked by the environment; a declared row the prefix spells is no
    // member, and an indexed line under the prefix is refused
    #[test]
    fn a_declared_family_resolves_its_members_and_refuses_the_rest() {
        let env = knobenv::lock();
        let s = Scratch::new("family");
        clean(&env, &s.dir());
        let kit = fixture_tree(&env, &s);
        env.remove("EVIDENCE_KIT_RUN_probe_kit");
        env.remove("EVIDENCE_KIT_RUN_demo");
        env.set("GATE_SDK_NATIVE_BIN", "bin/cw");
        reset(&env);
        let get = |n: &str| {
            family("EVIDENCE_KIT_RUN_").expect("the family reads").into_iter().find(|(k, _)| k == n).map(|(_, v)| v)
        };
        assert_eq!(
            get("EVIDENCE_KIT_RUN_probe_kit").as_deref(),
            Some(format!("./bin/cw --run-gate-tests {0}/gate-tests {0}/checks", kit).as_str())
        );
        env.remove("GATE_SDK_NATIVE_BIN");
        assert_eq!(get("EVIDENCE_KIT_RUN_ID"), None, "a declared row is never a member");
        s.write("evidence-config.knobs", "EVIDENCE_KIT_RUN_demo = from-file\nEVIDENCE_KIT_RUN_probe_kit = replaced\n");
        reset(&env);
        assert_eq!(get("EVIDENCE_KIT_RUN_demo").as_deref(), Some("from-file"));
        assert_eq!(get("EVIDENCE_KIT_RUN_probe_kit").as_deref(), Some("replaced"));
        env.set("EVIDENCE_KIT_RUN_demo", "from-env");
        assert_eq!(get("EVIDENCE_KIT_RUN_demo").as_deref(), Some("from-env"));
        env.remove("EVIDENCE_KIT_RUN_demo");
        assert_eq!(
            walk_suffixes("EVIDENCE_KIT_PARSER_"),
            Vec::<String>::new(),
            "a family with no derivation and no member is empty"
        );
        for (body, want) in [
            ("EVIDENCE_KIT_RUN_demo[] = x\n", "a member is a scalar"),
            ("EVIDENCE_KIT_RUN_demo[k] = x\n", "a member is a scalar"),
            ("EVIDENCE_KIT_RUN_ = x\n", "not a evidence-kit knob"),
            ("EVIDENCE_KIT_RUN_demo = a\nEVIDENCE_KIT_RUN_demo = b\n", "given twice"),
        ] {
            s.write("evidence-config.knobs", body);
            reset(&env);
            assert!(family("EVIDENCE_KIT_RUN_").unwrap_err().contains(want), "{:?}", body);
        }
        unfixture(&env);
        clean(&env, &s.dir());
        restore(&env);
    }

    fn walk_suffixes(prefix: &str) -> Vec<String> {
        family(prefix).expect("the family reads").into_iter().map(|(k, _)| k).collect()
    }

    // spec: gate-sdk/SPEC.md §The knob file — a reference to a row whose default derives from the kit
    // roots splices its resolved elements, from any referencing row
    #[test]
    fn a_reference_to_a_derived_row_splices_its_resolved_elements() {
        let env = knobenv::lock();
        let s = Scratch::new("referents");
        clean(&env, &s.dir());
        fixture_tree(&env, &s);
        s.write(
            "evidence-config.knobs",
            "EVIDENCE_KIT_SUITES[] = gates\nEVIDENCE_KIT_SUITES[] <- EVIDENCE_KIT_FIXTURE_SUITES\nEVIDENCE_KIT_SUITES[] = tail\n",
        );
        reset(&env);
        assert_eq!(wire("EVIDENCE_KIT_SUITES").unwrap(), "gates\tprobe_kit\ttail");
        s.write("evidence-config.knobs", "EVIDENCE_KIT_PERMANENT_SLUGS[] <- EVIDENCE_KIT_FIXTURE_SUITES\n");
        reset(&env);
        assert_eq!(wire("EVIDENCE_KIT_PERMANENT_SLUGS").unwrap(), "probe_kit");
        unfixture(&env);
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — the validator reads a spliced value whole, so the elements
    // a file writes beside a reference are checked with the spliced ones
    #[test]
    fn the_validator_checks_the_elements_written_beside_a_splice() {
        let env = knobenv::lock();
        let s = Scratch::new("referent-validate");
        clean(&env, &s.dir());
        pin_inputs(&env, &s.dir());
        s.write(
            "evidence-config.knobs",
            "EVIDENCE_KIT_SUITES[] <- EVIDENCE_KIT_FIXTURE_SUITES\nEVIDENCE_KIT_SUITES[] = bad-name\n",
        );
        reset(&env);
        let e = resolve("EVIDENCE_KIT_RUNNER_DOC").unwrap_err();
        assert!(e.contains("malformed evidence config") && e.contains("'bad-name'"), "{}", e);
        s.write("evidence-config.knobs", "EVIDENCE_KIT_SUITES[] <- EVIDENCE_KIT_FIXTURE_SUITES\n");
        reset(&env);
        assert_eq!(resolve("EVIDENCE_KIT_RUNNER_DOC").unwrap().0, Value::Scalar("README.md".into()));
        unpin(&env);
        clean(&env, &s.dir());
        restore(&env);
    }

    fn values_of(row: &Row, v: Value) -> Vec<(String, Option<Binding>, Option<&'static str>)> {
        bound(row, &v).into_iter().map(|b| (b.value, b.binding, b.fault)).collect()
    }

    #[test]
    fn a_binding_is_the_word_after_its_value_and_a_malformed_one_is_a_fault() {
        let (_, el) = static_row("CANON_KIT_MDREF_EXCLUDE").unwrap();
        let (_, words) = static_row("GATE_SDK_LEXICON_EXEMPT").unwrap();
        let task = |s: &str| Some(Binding::Task(s.into()));
        let indexed = |e: &[&str]| Value::Indexed(e.iter().map(|s| s.to_string()).collect());
        assert_eq!(
            values_of(el, indexed(&["docs/*", "docs/a b.md task:live-one", "notes/* permanent:immutable.v2"])),
            vec![
                ("docs/*".into(), None, None),
                ("docs/a b.md".into(), task("live-one"), None),
                ("notes/*".into(), Some(Binding::Permanent("immutable.v2".into())), None),
            ]
        );
        for (e, fault) in [
            ("task:live-one", NO_VALUE),
            ("docs/* task:Not_A_Slug", "its task: binding names no slug-shaped task"),
            ("docs/* task:", "its task: binding names no slug-shaped task"),
            ("docs/* permanent:", "its permanent: binding carries no one-word reason of [A-Za-z0-9._-]"),
            ("docs/* permanent:a/b", "its permanent: binding carries no one-word reason of [A-Za-z0-9._-]"),
            ("docs/* task:live-one permanent:why", TWO_BINDINGS),
            ("docs/a.md task:closed junk permanent:structural", TWO_BINDINGS),
            ("docs/a.md permanent:why junk task:live-one", TWO_BINDINGS),
            ("docs/a.md task:Not_A_Slug junk permanent:structural", TWO_BINDINGS),
            ("docs/a.md task:closed junk", INTERIOR),
            ("docs/a.md permanent:why junk", INTERIOR),
            ("task:live-one docs/a.md", INTERIOR),
        ] {
            let got = values_of(el, indexed(&[e]));
            assert_eq!((got[0].1.clone(), got[0].2), (None, Some(fault)), "{}", e);
        }
        assert_eq!(
            values_of(words, Value::Scalar("a/* task:live-one b.md permanent:why".into())),
            vec![("a/*".into(), task("live-one"), None), ("b.md".into(), Some(Binding::Permanent("why".into())), None)]
        );
        for (s, fault) in [
            ("task:live-one a.md", NO_VALUE),
            ("a/* task:live-one permanent:why", TWO_BINDINGS),
            ("a/* permanent:", "its permanent: binding carries no one-word reason of [A-Za-z0-9._-]"),
        ] {
            let got = values_of(words, Value::Scalar(s.into()));
            assert_eq!(got[0].2, Some(fault), "{}", s);
        }
        assert_eq!(
            stripped(words, Value::Scalar("a/* task:live-one b.md".into())),
            Value::Scalar("a/* b.md".into())
        );
        assert_eq!(stripped(el, indexed(&["docs/* task:live-one"])), indexed(&["docs/*"]));
    }

    #[test]
    fn the_width_policy_refuses_a_wide_value_under_file_and_an_unowned_one_under_bound() {
        let env = knobenv::lock();
        let s = Scratch::new("exemption-width");
        clean(&env, &s.dir());
        pin_inputs(&env, &s.dir());
        let refusal = |policy: &str, body: &str| -> Option<String> {
            env.set(EXEMPTION_WIDTH, policy);
            s.write("site-config.knobs", body);
            reset(&env);
            resolve("SITE_KIT_EXEMPT_PATHS").err()
        };
        let wide = "SITE_KIT_EXEMPT_PATHS[] = docs/only-one-*.md\n";
        let e = refusal("file", wide).expect("a wildcard is refused under file");
        assert!(
            e.contains("site-kit: malformed site config")
                && e.contains("SITE_KIT_EXEMPT_PATHS: `docs/only-one-*.md` is wider than one file")
                && e.contains("task:<slug>")
                && e.contains("permanent:<reason>"),
            "{}",
            e
        );
        assert!(refusal("file", "SITE_KIT_EXEMPT_PATHS[] = src\n").is_some(), "a directory is refused");
        for ok in [
            "SITE_KIT_EXEMPT_PATHS[] = no/such/file.md\n",
            "SITE_KIT_EXEMPT_PATHS[] = */gate-tests/*\n",
            "SITE_KIT_EXEMPT_PATHS[] = docs/only-one-*.md task:live-one\n",
            "SITE_KIT_EXEMPT_PATHS[] = docs/only-one-*.md permanent:immutable\n",
        ] {
            assert_eq!(refusal("file", ok), None, "{}", ok);
        }
        assert_eq!(refusal("off", wide), None);
        let e = refusal("wide", wide).expect("a third value is refused");
        assert!(e.contains("GATE_SDK_EXEMPTION_WIDTH must be off|file|bound (got 'wide')"), "{}", e);
        for unowned in [wide, "SITE_KIT_EXEMPT_PATHS[] = no/such/file.md
", "SITE_KIT_EXEMPT_PATHS[] = src
"] {
            let e = refusal("bound", unowned).expect("an unbound value is refused under bound");
            assert!(e.contains("names no owner under GATE_SDK_EXEMPTION_WIDTH=bound") && !e.contains("wider than one file"), "{}", e);
        }
        for owned in [
            "
",
            "SITE_KIT_EXEMPT_PATHS[] = */gate-tests/*
",
            "SITE_KIT_EXEMPT_PATHS[] = no/such/file.md task:live-one
",
            "SITE_KIT_EXEMPT_PATHS[] = docs/only-one-*.md permanent:immutable
",
        ] {
            assert_eq!(refusal("bound", owned), None, "{}", owned);
        }
        for malformed in ["SITE_KIT_EXEMPT_PATHS[] = a.md permanent:\n", "SITE_KIT_EXEMPT_PATHS[] = a.md permanent:a,b\n"] {
            assert!(refusal("off", malformed).is_some(), "{}", malformed);
            assert!(refusal("file", malformed).is_some(), "{}", malformed);
            assert!(refusal("bound", malformed).is_some(), "{}", malformed);
        }
        env.set(EXEMPTION_WIDTH, "file");
        s.write("site-config.knobs", "SITE_KIT_EXEMPT_PATHS[] = docs/only-one-*.md task:live-one\n");
        reset(&env);
        assert_eq!(wire("SITE_KIT_EXEMPT_PATHS").unwrap(), "docs/only-one-*.md");
        assert_eq!(
            task_bindings().unwrap(),
            vec![("SITE_KIT_EXEMPT_PATHS", "docs/only-one-*.md".to_string(), "live-one".to_string())]
        );
        // spec: gate-sdk/SPEC.md §The exemption-width policy — the reader beside the stripped value:
        // each binding form, an unbound value, and a kit default carrying none
        env.set(EXEMPTION_WIDTH, "off");
        s.write(
            "site-config.knobs",
            "SITE_KIT_EXEMPT_PATHS[] = a.md task:live-one\nSITE_KIT_EXEMPT_PATHS[] = b*.md\nSITE_KIT_EXEMPT_PATHS[] = c.md permanent:generated\n",
        );
        reset(&env);
        let read = class_bindings("SITE_KIT_EXEMPT_PATHS").unwrap();
        assert_eq!(
            read,
            vec![
                ("a.md".to_string(), Some(Binding::Task("live-one".to_string()))),
                ("b*.md".to_string(), None),
                ("c.md".to_string(), Some(Binding::Permanent("generated".to_string()))),
            ]
        );
        assert_eq!(wire("SITE_KIT_EXEMPT_PATHS").unwrap(), read.iter().map(|(v, _)| v.as_str()).collect::<Vec<_>>().join("\t"));
        assert_eq!(task_bindings().unwrap(), vec![("SITE_KIT_EXEMPT_PATHS", "a.md".to_string(), "live-one".to_string())]);
        s.write("site-config.knobs", "\n");
        reset(&env);
        let defaults = class_bindings("SITE_KIT_EXEMPT_PATHS").unwrap();
        assert!(!defaults.is_empty() && defaults.iter().all(|(_, b)| b.is_none()), "{:?}", defaults);
        assert_eq!(task_bindings().unwrap(), Vec::new());
        env.remove(EXEMPTION_WIDTH);
        unpin(&env);
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — a name no static kit owns is refused, an undeclared name under
    // a kit's prefix is that kit's refusal, and a locator reads the environment or its default
    #[test]
    fn an_unowned_name_is_refused_and_a_locator_reads_the_environment() {
        let env = knobenv::lock();
        assert!(wire(&format!("{}NOT_A_KNOB", site_kit::KIT.prefix())).unwrap_err().contains("not a site-kit knob"));
        assert!(wire("PROBE_ROUTED").unwrap_err().contains("not a statically owned knob"));
        env.set("GATE_SDK_ROOT", "vendored/gate-sdk");
        assert_eq!(wire("GATE_SDK_ROOT").unwrap(), "vendored/gate-sdk");
        env.remove("GATE_SDK_ROOT");
        assert_eq!(wire("GATE_SDK_ROOT").unwrap(), crate::walk::SDK_ROOT_DEFAULT);
    }

    #[test]
    fn the_roster_prints_one_line_per_element_and_an_empty_default_as_an_empty_field() {
        let _knobs = crate::knobenv::lock();
        let r = roster(false).expect("renders");
        assert!(r.contains("SITE_KIT_CNAME\tscalar\tdocs/CNAME\n"));
        assert!(r.contains("SITE_KIT_ALIASES\tindexed\t\n"));
        assert!(r.contains("SITE_KIT_EXEMPT_PATHS\tindexed\t*/gate-tests/*\nSITE_KIT_EXEMPT_PATHS\tindexed\t*docs/posts/*\n"));
        for line in r.lines() {
            assert_eq!(line.split('\t').count(), 3, "{:?}", line);
        }
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — the operand keeps the flagged rows alone, each line the
    // full roster's own, and any other token is refused with the usage
    #[test]
    fn the_exemption_class_operand_prints_the_flagged_rows_in_the_rosters_grammar() {
        let _knobs = crate::knobenv::lock();
        let full = roster(false).expect("renders");
        let (_, arm, _) = crate::emit::ARMS.iter().find(|(n, _, _)| *n == "--emit-knob-roster").expect("row");
        let crate::emit::Arm::Emit(f, grammar) = arm else { panic!("an emitting row") };
        let sub = crate::emit::dispatch("--emit-knob-roster", *f, grammar, &[EXEMPTION_CLASS_FLAG.to_string()]).expect("subset");
        let flagged: Vec<&str> = STATIC_KITS.iter().flat_map(|k| k.rows.iter()).filter(|r| r.exemption.is_some()).map(|r| r.name).collect();
        let mut named: Vec<&str> = sub.lines().map(|l| l.split('\t').next().unwrap_or("")).collect();
        named.dedup();
        assert_eq!(named, flagged);
        let kept: String = full.lines().filter(|l| flagged.contains(&l.split('\t').next().unwrap_or(""))).map(|l| format!("{}\n", l)).collect();
        assert_eq!(sub, kept);
        let err = crate::emit::dispatch("--emit-knob-roster", *f, grammar, &["--class".to_string()]).expect_err("unknown");
        assert_eq!(err.kind, crate::exit::Kind::Usage);
        assert!(err.ends_with("usage: --emit knob-roster [--exemption-class]"), "{}", err);
    }

    // spec: gate-sdk/SPEC.md §The knob file — an environment-only name is refused in a file with the
    // remedy, and a retired name exported in the environment is refused naming its replacement
    #[test]
    fn a_locator_in_a_file_and_a_retired_gate_sdk_name_are_refused() {
        let env = knobenv::lock();
        let s = Scratch::new("env-only");
        clean(&env, &s.dir());
        for name in gate_sdk::KIT.env_only {
            let p = s.write("gate-sdk-config.knobs", &format!("{} = x\n", name));
            reset(&env);
            let e = resolve("GATE_SDK_TMP_DIR").unwrap_err();
            assert!(e.starts_with(&format!("{}:1: ", p)) && e.contains("read from the environment, never from a knob file"), "{}", e);
        }
        std::fs::remove_file(s.0.join("gate-sdk-config.knobs")).unwrap();
        env.set("GATE_SDK_GRAPH_THEME", "old.sh");
        reset(&env);
        assert!(resolve("GATE_SDK_TMP_DIR").unwrap_err().contains("set GATE_SDK_GRAPH_THEME_DIR instead"));
        env.remove("GATE_SDK_GRAPH_THEME");
        s.write("gate-sdk-config.sh", "GATE_SDK_TMP_DIR=x\n");
        reset(&env);
        assert!(resolve("GATE_SDK_TMP_DIR").unwrap_err().contains("gate-sdk-config.knobs"));
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — an exported indexed or keyed name is refused at the
    // kit's first resolution naming both file layers, and an exported scalar still resolves
    #[test]
    fn an_exported_indexed_knob_is_refused_naming_both_files() {
        let env = knobenv::lock();
        let s = Scratch::new("exported-indexed");
        clean(&env, &s.dir());
        env.set("CONTEXT_KIT_BREVITY_CAP", "400");
        reset(&env);
        assert_eq!(resolve("CONTEXT_KIT_BREVITY_CAP").unwrap().0, Value::Scalar("400".into()));
        env.set("CONTEXT_KIT_SURFACES", "AGENTS.md");
        reset(&env);
        let e = resolve("CONTEXT_KIT_BREVITY_CAP").unwrap_err();
        assert!(e.starts_with("context-kit: CONTEXT_KIT_SURFACES is an indexed knob"), "{}", e);
        assert!(
            e.contains(&format!("{}/context-config.knobs", s.dir()))
                && e.contains(&format!("{}/context-config.local.knobs", s.dir())),
            "{}",
            e
        );
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — a name a kit reads or hands through the environment
    // takes an `env_only` entry, so LIFECYCLE_KIT_SESSIONS_DIR and DRIFT_KIT_ITERATION_START are both
    // in `static_names()` (§check-docs-cmd's defined set) and refused at exit 2 in a knob file
    #[test]
    fn the_two_environment_resolved_names_are_defined_and_refused_in_a_file() {
        assert!(static_names().contains(&"LIFECYCLE_KIT_SESSIONS_DIR".to_string()));
        assert!(static_names().contains(&"DRIFT_KIT_ITERATION_START".to_string()));

        let env = knobenv::lock();
        let s = Scratch::new("env-only-handed-through");
        clean(&env, &s.dir());
        s.write("lifecycle-config.knobs", "LIFECYCLE_KIT_SESSIONS_DIR = x\n");
        reset(&env);
        let e = resolve("LIFECYCLE_KIT_FIRST_STAGE").unwrap_err();
        assert!(e.contains("read from the environment, never from a knob file"), "{}", e);
        std::fs::remove_file(s.0.join("lifecycle-config.knobs")).unwrap();

        s.write("drift-config.knobs", "DRIFT_KIT_ITERATION_START = x\n");
        reset(&env);
        let e = resolve("DRIFT_KIT_STAGES").unwrap_err();
        assert!(e.contains("read from the environment, never from a knob file"), "{}", e);

        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The `# graph:` manifest — a scalar whose static default holds whitespace is a
    // word list and declares `.words()`, unless named here as one value — a heading, a regex
    #[test]
    fn a_whitespace_default_scalar_is_declared_words() {
        const ONE_VALUE: &[&str] = &[
            "CANON_KIT_DOD_HEADING",
            "CANON_KIT_GLOSSARY_TERM_SECTION",
            "DOCTRINE_KIT_DIGEST_SECTION",
            "QUEUE_KIT_PRECONDITION_REGEX",
            "QUEUE_KIT_PRECONDITION_PAST_REGEX",
        ];
        let mut undeclared: Vec<&str> = Vec::new();
        for kit in STATIC_KITS {
            for row in kit.rows {
                if let Default::Scalar(v) = row.default {
                    if v.contains(char::is_whitespace) && !ONE_VALUE.contains(&row.name) && !row.words {
                        undeclared.push(row.name);
                    }
                }
            }
        }
        assert!(undeclared.is_empty(), "defaulting to a word list and not declared `.words()`: {:?}", undeclared);
        for p in ONE_VALUE {
            assert!(owner(p).and_then(|k| k.row(p)).is_some_and(|r| !r.words), "{} is no longer an undeclared one-value row", p);
        }
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the word splitter refuses a row not declared `.words()`
    #[test]
    fn knob_words_refuses_an_undeclared_row() {
        let _knobs = crate::knobenv::lock();
        let e = crate::walk::knob_words("GATE_SDK_QUEUE_FILE").unwrap_err();
        assert!(e.contains("GATE_SDK_QUEUE_FILE") && e.contains(".words()"), "{}", e);
    }

    // spec: gate-sdk/SPEC.md §The knob file — a row of any kit's table flagged `empty_takes_default`
    // answers its default for an empty value from the environment or a file, and an unflagged row
    // keeps the empty value
    #[test]
    fn an_empty_value_takes_the_default_exactly_on_a_flagged_row() {
        let env = knobenv::lock();
        let s = Scratch::new("empty-default");
        clean(&env, &s.dir());
        let rows = || STATIC_KITS.iter().flat_map(|k| k.rows.iter());
        assert!(rows().any(|r| r.empty_takes_default), "no flagged row to hold");
        let unflagged_held = |r: &Row| r.name.starts_with(&gate_sdk::KIT.prefix());
        for row in rows().filter(|r| r.shape == Shape::Scalar && (r.empty_takes_default || unflagged_held(r))) {
            let default = default_value(row, &input).expect("the default renders");
            env.set(row.name, "");
            reset(&env);
            let (got, _) = resolve(row.name).expect("an empty scalar resolves");
            if row.empty_takes_default {
                assert_eq!(got, default, "{} is flagged and did not take its default", row.name);
            } else {
                assert_eq!(got, Value::Scalar(String::new()), "{} is unflagged and dropped its empty value", row.name);
            }
            env.remove(row.name);
        }
        s.write("gate-sdk-config.knobs", "GATE_SDK_GH_HOST =\nGATE_SDK_QUEUE_FILE =\n");
        reset(&env);
        assert_eq!(resolve("GATE_SDK_GH_HOST").unwrap(), (Value::Scalar("github.com".into()), Origin::Default));
        assert_eq!(resolve("GATE_SDK_QUEUE_FILE").unwrap(), (Value::Scalar(String::new()), Origin::Tracked));
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §run-gate-tests — the harness pin is an environment value, so a case's
    // own knob file naming the scratch dir cannot redirect a member's writes into the corpus
    #[test]
    fn a_case_knob_file_does_not_outrank_the_harness_pin() {
        let env = knobenv::lock();
        let s = Scratch::new("harness-pin");
        clean(&env, &s.dir());
        s.write("gate-sdk-config.knobs", "GATE_SDK_TMP_DIR = inside-the-case\n");
        s.write("gate-sdk-config.local.knobs", "GATE_SDK_TMP_DIR = inside-the-overlay\n");
        env.set("GATE_SDK_TMP_DIR", "/pinned/scratch");
        reset(&env);
        assert_eq!(
            resolve("GATE_SDK_TMP_DIR").unwrap(),
            (Value::Scalar("/pinned/scratch".into()), Origin::Env)
        );
        env.remove("GATE_SDK_TMP_DIR");
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — each derived row's declared inputs are held to what its
    // derivation asks, under a recording resolver that answers a locator with its placeholder
    #[test]
    fn every_derived_row_reads_only_its_declared_inputs() {
        let mut derived = 0usize;
        for kit in STATIC_KITS {
            for row in kit.rows {
                let Default::Derived(f) = row.default else {
                    assert!(row.inputs.is_empty(), "{} declares inputs but derives nothing", row.name);
                    continue;
                };
                derived += 1;
                let asked = std::cell::RefCell::new(Vec::<String>::new());
                let record = |n: &str| -> Result<(Value, Origin), String> {
                    asked.borrow_mut().push(n.to_string());
                    let (_, r) = match static_row(n) {
                        Ok(v) => v,
                        Err(_) => return Ok((Value::Scalar("in".into()), Origin::Placeholder)),
                    };
                    Ok((default_value(r, &|_| Ok((Value::Scalar("in".into()), Origin::Placeholder)))?, Origin::Default))
                };
                f(&record).unwrap_or_else(|e| panic!("{}: {}", row.name, e));
                for n in asked.borrow().iter() {
                    assert!(row.inputs.contains(&n.as_str()), "{} reads {}, which its row does not declare", row.name, n);
                }
            }
            for fam in kit.families {
                let Some(f) = fam.derive else {
                    assert!(fam.inputs.is_empty(), "{} declares inputs but derives nothing", fam.prefix);
                    continue;
                };
                derived += 1;
                let asked = std::cell::RefCell::new(Vec::<String>::new());
                let record = |n: &str| -> Result<(Value, Origin), String> {
                    asked.borrow_mut().push(n.to_string());
                    Ok((Value::Scalar("in".into()), Origin::Placeholder))
                };
                f(&record).unwrap_or_else(|e| panic!("{}: {}", fam.prefix, e));
                for n in asked.borrow().iter() {
                    assert!(fam.inputs.contains(&n.as_str()), "{} reads {}, which it does not declare", fam.prefix, n);
                }
            }
        }
        assert!(derived > 0, "no derived row to hold");
    }

    // spec: gate-sdk/SPEC.md §The knob file — every kit default passes its own validator, so a consumer
    // setting nothing is never refused
    #[test]
    fn every_kit_default_passes_its_validator() {
        for kit in STATIC_KITS {
            let Some((_, check)) = kit.validate else {
                continue;
            };
            let mut values = Values::new();
            for row in kit.rows {
                let v = default_value(row, &|n| match static_row(n) {
                    Ok((_, r)) => Ok((default_value(r, &|b| Ok((Value::Scalar(format!("dir-{}", b)), Origin::Placeholder)))?, Origin::Default)),
                    Err(_) => Ok((Value::Scalar(format!("dir-{}", n)), Origin::Placeholder)),
                })
                .expect("a default renders");
                values.insert(row.name, (v, Origin::Default));
            }
            assert_eq!(check(&values), Vec::<String>::new(), "{}'s defaults fail its validator", kit.root);
        }
    }

    // spec: gate-sdk/SPEC.md §The knob file — a value's surrounding blanks are unexpressible in a file,
    // so no default carries one: a consumer can always restate a default verbatim
    #[test]
    fn no_default_element_carries_a_surrounding_blank() {
        let bare = |s: &str| s == s.trim_matches([' ', '\t']);
        for kit in STATIC_KITS {
            for row in kit.rows {
                let elements: Vec<&str> = match &row.default {
                    Default::Scalar(s) => vec![s],
                    Default::Indexed(v) => v.to_vec(),
                    Default::Keyed(v) => v.iter().flat_map(|(k, e)| [*k, *e]).collect(),
                    Default::Derived(_) => continue,
                };
                for e in elements {
                    assert!(bare(e), "{}'s default element {:?} carries a surrounding blank", row.name, e);
                }
            }
        }
    }

    // spec: gate-sdk/SPEC.md §The knob file — a malformed file value is refused at the kit's first
    // read with every finding
    #[test]
    fn a_malformed_config_is_refused_at_first_resolution_with_every_finding() {
        let env = knobenv::lock();
        let s = Scratch::new("validate");
        clean(&env, &s.dir());
        assert_eq!(resolve("LIFECYCLE_KIT_FIRST_STAGE").unwrap().0, Value::Scalar("scope".into()));
        s.write("lifecycle-config.knobs", "LIFECYCLE_KIT_FIRST_STAGE = nope\nLIFECYCLE_KIT_SHIM_NGRAM = x\n");
        reset(&env);
        let e = resolve("LIFECYCLE_KIT_STAGES").unwrap_err();
        assert!(e.starts_with("lifecycle-kit: malformed stage-machine config"), "{}", e);
        assert!(e.contains("'nope' is not in LIFECYCLE_KIT_STAGES") && e.contains("'x' is not a positive integer"), "{}", e);
        clean(&env, &s.dir());
        restore(&env);
    }

    #[test]
    fn knob_values_prints_the_resolved_value_and_refuses_an_unowned_name() {
        let env = knobenv::lock();
        let s = Scratch::new("values");
        clean(&env, &s.dir());
        s.write("queue-config.knobs", "QUEUE_KIT_TRACKS[] = a\nQUEUE_KIT_TRACKS[] = b\nQUEUE_KIT_HORIZONS[] = now\n");
        reset(&env);
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            values(&args(&["QUEUE_KIT_TRACKS", "QUEUE_KIT_PROSE_SURFACE_GLOBS"])).unwrap(),
            "QUEUE_KIT_TRACKS\tindexed\ta\nQUEUE_KIT_TRACKS\tindexed\tb\nQUEUE_KIT_PROSE_SURFACE_GLOBS\tindexed\t\n"
        );
        assert!(values(&args(&["GATE_PRUNE_DIRS"])).is_err());
        assert!(values(&[format!("{}NOPE", queue_kit::KIT.prefix())]).is_err());
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — the roster renders a sibling at its own default and a
    // locator input as `${NAME}`
    #[test]
    fn the_roster_renders_a_sibling_default_and_a_locator_by_name() {
        let _knobs = crate::knobenv::lock();
        let r = roster(false).expect("renders");
        assert!(r.contains("LIFECYCLE_KIT_STATE_FILE\tscalar\t.workflow/WORKFLOW-STATE.txt\n"), "{}", r);
        assert!(r.contains("LIFECYCLE_KIT_PERMANENT_SURFACE_GLOBS\tindexed\tTASK-QUEUE.md\n"), "{}", r);
        assert!(r.contains("GATE_SDK_ROOT_ALLOWLIST\tscalar\t${GATE_SDK_GATES_DIR}/root-allowlist.list\n"), "{}", r);
        assert!(r.contains("LIFECYCLE_KIT_PREDECESSOR\tkeyed\talign=scope\n"), "{}", r);
    }

    // spec: gate-sdk/SPEC.md §The knob file — a reference contributes its referent's resolved elements
    // at its own position among the knob's element lines, same-kit or across kits, whatever layer
    // supplied the referent
    #[test]
    fn a_reference_splices_the_referents_resolved_elements_at_its_position() {
        let env = knobenv::lock();
        let s = Scratch::new("splice");
        clean(&env, &s.dir());
        s.write(
            "canon-config.knobs",
            "CANON_KIT_MANIFEST_FILES[] = a.md\nCANON_KIT_MANIFEST_FILES[] = b.md\n\
             CANON_KIT_MEASURED_SURFACE_GLOBS[] = first\n\
             CANON_KIT_MEASURED_SURFACE_GLOBS[] <- CANON_KIT_MANIFEST_FILES\n\
             CANON_KIT_MEASURED_SURFACE_GLOBS[] = last\n\
             CANON_KIT_PROSE_TELL_GLOBS[] <- CANON_KIT_MANIFEST_FILES\n\
             CANON_KIT_PROSE_TELL_GLOBS[] = tail\n",
        );
        reset(&env);
        assert_eq!(wire("CANON_KIT_MEASURED_SURFACE_GLOBS").unwrap(), "first\ta.md\tb.md\tlast");
        assert_eq!(wire("CANON_KIT_PROSE_TELL_GLOBS").unwrap(), "a.md\tb.md\ttail");
        s.write("drift-config.knobs", "DRIFT_KIT_STAGES[] <- LIFECYCLE_KIT_STAGES\n");
        reset(&env);
        assert_eq!(wire("DRIFT_KIT_STAGES").unwrap(), "scope\talign\tbuild\tvalidate\tclose");
        s.write("lifecycle-config.local.knobs", "LIFECYCLE_KIT_STAGES[] = one\nLIFECYCLE_KIT_STAGES[] = two\n");
        reset(&env);
        assert_eq!(wire("DRIFT_KIT_STAGES").unwrap(), "one\ttwo");
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — every reference refusal names the file and line
    #[test]
    fn every_reference_refusal_names_its_file_and_line() {
        let env = knobenv::lock();
        let s = Scratch::new("reference-refusals");
        for (body, want) in [
            ("CANON_KIT_SPEC_NAME[] <- CANON_KIT_MANIFEST_FILES\n", "is declared scalar"),
            ("CANON_KIT_MANIFEST_FILES[] <- CANON_KIT_SPEC_NAME\n", "not a declared indexed"),
            ("CANON_KIT_MANIFEST_FILES[] <- GATE_PRUNE_DIRS\n", "not statically owned"),
            ("CANON_KIT_MANIFEST_FILES[] <- CANON_KIT_MANIFEST_FILES\n", "references itself"),
            ("CANON_KIT_MANIFEST_FILES =\nCANON_KIT_MANIFEST_FILES[] <- CANON_KIT_DUP_SURFACES\n", "given twice"),
        ] {
            clean(&env, &s.dir());
            let p = s.write("canon-config.knobs", &format!("# header\n{}", body));
            reset(&env);
            let e = resolve("CANON_KIT_SPEC_NAME").expect_err(body);
            let lno = body.lines().count() + 1;
            assert!(e.starts_with(&format!("{}:{}: ", p, lno)), "{:?}: {}", body, e);
            assert!(e.contains(want), "{:?}: {}", body, e);
        }
        clean(&env, &s.dir());
        let p = s.write(
            "canon-config.knobs",
            "CANON_KIT_MANIFEST_FILES[] <- CANON_KIT_DUP_SURFACES\nCANON_KIT_MEASURED_SURFACE_GLOBS[] <- CANON_KIT_MANIFEST_FILES\n",
        );
        reset(&env);
        let e = wire("CANON_KIT_SPEC_NAME").unwrap_err();
        assert!(e.starts_with(&format!("{}:2: ", p)) && e.contains("one pass"), "{}", e);
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — an open kit admits an undeclared scalar under its prefix
    // into its family read, with the environment first; an indexed form, a locator and a closed kit's
    // undeclared name stay refused
    #[test]
    fn an_open_family_admits_a_consumer_scalar_and_refuses_the_rest() {
        let env = knobenv::lock();
        let s = Scratch::new("open-family");
        clean(&env, &s.dir());
        pin_inputs(&env, &s.dir());
        s.write("drift-config.knobs", "DRIFT_KIT_SMOKE_CUSTOM = reached\n");
        reset(&env);
        let get = |n: &str| {
            let fam = family("DRIFT_KIT_").expect("the family reads");
            fam.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone())
        };
        assert_eq!(get("DRIFT_KIT_SMOKE_CUSTOM").as_deref(), Some("reached"));
        assert_eq!(get("DRIFT_KIT_DONE_SECTION").as_deref(), Some("Done"));
        assert_eq!(get("DRIFT_KIT_STAGES"), None, "an indexed row is not a family scalar");
        env.set("DRIFT_KIT_SMOKE_CUSTOM", "env");
        assert_eq!(get("DRIFT_KIT_SMOKE_CUSTOM").as_deref(), Some("env"));
        env.remove("DRIFT_KIT_SMOKE_CUSTOM");
        assert!(wire("DRIFT_KIT_SMOKE_CUSTOM").unwrap_err().contains("not a drift-kit knob"));
        for (body, want) in [
            ("DRIFT_KIT_SMOKE_CUSTOM[] = x\n", "not a drift-kit knob"),
            ("DRIFT_KIT_KNOB_FILE = x\n", "not a drift-kit knob"),
            ("DRIFT_KIT_LOCAL_KNOB_FILE = x\n", "not a drift-kit knob"),
            ("DRIFT_KIT_CONFIG_FILE = x\n", "not a drift-kit knob"),
            ("DRIFT_KIT_SMOKE_CUSTOM = a\nDRIFT_KIT_SMOKE_CUSTOM = b\n", "given twice"),
        ] {
            s.write("drift-config.knobs", body);
            reset(&env);
            assert!(family("DRIFT_KIT_").unwrap_err().contains(want), "{:?}", body);
        }
        s.write("site-config.knobs", &format!("{}CUSTOM = x\n", site_kit::KIT.prefix()));
        reset(&env);
        assert!(resolve("SITE_KIT_CNAME").unwrap_err().contains("not a site-kit knob"));
        unpin(&env);
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — a probing derivation renders its first candidate for the
    // roster's placeholder rather than an empty value true of no tree
    #[test]
    fn the_roster_renders_a_probing_default_through_the_placeholder() {
        let _knobs = crate::knobenv::lock();
        let r = roster(false).expect("renders");
        assert!(r.contains("DRIFT_KIT_KPIS_FILE\tscalar\t${GATE_SDK_GATES_DIR}/kpis.list\n"), "{}", r);
        assert!(
            r.contains("CONTEXT_KIT_HOOK_CMD\tindexed\tbash\nCONTEXT_KIT_HOOK_CMD\tindexed\t${GATE_SDK_GATES_DIR}/run-gates.sh\n"),
            "{}",
            r
        );
        assert!(r.contains("DELEGATION_KIT_USAGE_FILE\tscalar\t\n"), "{}", r);
    }

    // spec: gate-sdk/SPEC.md §The knob file — a validator reads origin beside value: a consumer-set
    // existing-file knob naming no file is refused, the same path at its default is not
    #[test]
    fn a_set_but_missing_file_knob_is_refused_by_origin() {
        let env = knobenv::lock();
        let s = Scratch::new("origin");
        clean(&env, &s.dir());
        pin_inputs(&env, &s.dir());
        assert!(resolve("CONTEXT_KIT_BREVITY_FILE").is_ok(), "the default settings path may be absent");
        s.write("context-config.knobs", "CONTEXT_KIT_SETTINGS_FILE = nowhere/settings.json\n");
        reset(&env);
        let e = resolve("CONTEXT_KIT_BREVITY_FILE").unwrap_err();
        assert!(e.contains("CONTEXT_KIT_SETTINGS_FILE not found: nowhere/settings.json"), "{}", e);
        clean(&env, &s.dir());
        pin_inputs(&env, &s.dir());
        assert_eq!(resolve("DRIFT_KIT_KPIS_FILE").unwrap().0, Value::Scalar(String::new()));
        env.set("DRIFT_KIT_KPIS_FILE", "");
        reset(&env);
        assert!(resolve("DRIFT_KIT_DONE_SECTION").is_ok(), "an empty registry is the not-adopted answer");
        env.set("DRIFT_KIT_KPIS_FILE", &format!("{}/absent.list", s.dir()));
        reset(&env);
        assert!(resolve("DRIFT_KIT_DONE_SECTION").unwrap_err().contains("DRIFT_KIT_KPIS_FILE not found"));
        let present = s.write("kpis.list", "kpi-task-split\n");
        env.set("DRIFT_KIT_KPIS_FILE", &present);
        reset(&env);
        assert!(resolve("DRIFT_KIT_DONE_SECTION").is_ok());
        unpin(&env);
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — a row whose name ends in a path word, or whose default
    // holds a slash, says what its value names
    #[test]
    fn a_path_shaped_row_says_what_its_value_names() {
        const PATH_WORDS: &[&str] = &[
            "FILE", "FILES", "DIR", "DIRS", "ROOT", "ROOTS", "PATH", "PATHS", "GLOB", "GLOBS", "LOG", "DOC", "DOCS",
            "PAGE", "PAGES", "SURFACE", "SURFACES", "CORPUS",
        ];
        let env = knobenv::lock();
        every_default(&env, "path-words", false, |_| {
            let mut judged = 0;
            let mut unsaid = Vec::new();
            for row in STATIC_KITS.iter().flat_map(|k| k.rows) {
                let held = defaults_only(row.name).unwrap_or_else(|e| panic!("{}: {}", row.name, e)).0.wire();
                let named = row.name.rsplit('_').next().is_some_and(|w| PATH_WORDS.contains(&w));
                if !named && !held.contains('/') {
                    continue;
                }
                judged += 1;
                if row.names == Names::Unsaid {
                    unsaid.push(format!("{} = {}", row.name, held));
                }
            }
            assert!(judged > 0, "no row is path-shaped");
            assert!(unsaid.is_empty(), "path-shaped rows that say nothing of their value:\n{}", unsaid.join("\n"));
        });
    }

    fn dispatched(name: &str) -> Result<Vec<String>, String> {
        dead_path::at_dispatch("check-probe", &[name])
    }

    // spec: gate-sdk/SPEC.md §The knob file — an absent default is the feature left off; the same path
    // set in any layer refuses naming that layer, and an overlay naming a present file does not
    #[test]
    fn a_set_path_that_names_nothing_is_refused_from_each_layer_and_its_default_is_not() {
        let env = knobenv::lock();
        let s = Scratch::new("dead-layers");
        clean(&env, &s.dir());
        let name = "GATE_SDK_DENY_TERMS";
        assert_eq!(dispatched(name), Ok(Vec::new()), "the default may be absent");
        let absent = format!("{}/absent.list", s.dir());
        let line = format!("{} = {}\n", name, absent);
        let refused = |layer: &str| {
            let e = dispatched(name).expect_err("a set path that names nothing");
            let want = format!("check-probe: {} names nothing on disk: {} (set in {})\n  help: ", name, absent, layer);
            assert!(e.starts_with(&want) && e.contains("gate-sdk-config.local.knobs"), "{}", e);
        };
        env.set(name, &absent);
        refused("the environment");
        env.remove(name);
        let tracked = s.write("gate-sdk-config.knobs", &line);
        reset(&env);
        refused(&tracked);
        let present = s.write("present.list", "");
        let overlay = s.write("gate-sdk-config.local.knobs", &format!("{} = {}\n", name, present));
        reset(&env);
        assert_eq!(dispatched(name), Ok(Vec::new()), "the overlay names a present file");
        s.write("gate-sdk-config.knobs", "");
        s.write("gate-sdk-config.local.knobs", &line);
        reset(&env);
        refused(&overlay);
        env.set(OVERLAYS_VAR, "off");
        reset(&env);
        assert_eq!(dispatched(name), Ok(Vec::new()), "the switched-off overlay leaves the default");
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — each word of a scalar word list, and each value of a
    // keyed knob, is judged alone
    #[test]
    fn a_word_list_and_a_keyed_value_are_judged_per_element() {
        let env = knobenv::lock();
        let s = Scratch::new("dead-elements");
        clean(&env, &s.dir());
        let present = s.write("present.list", "");
        let words = format!("GATE_SDK_LEXICONS = {p} {d}/one.list {d}/two.list\n", p = present, d = s.dir());
        s.write("gate-sdk-config.knobs", &words);
        reset(&env);
        let e = dispatched("GATE_SDK_LEXICONS").expect_err("two dead words");
        assert_eq!(e.matches("GATE_SDK_LEXICONS names nothing on disk: ").count(), 2, "{}", e);
        assert!(!e.contains(&present) && e.contains("/one.list") && e.contains("/two.list"), "{}", e);
        assert_eq!(e.matches("  help: ").count(), 1, "one help for the kit: {}", e);
        let nudges = format!(
            "CONTEXT_KIT_BRIEF_NUDGES[build] = {p}\nCONTEXT_KIT_BRIEF_NUDGES[close] = {d}/gone.md\n",
            p = present,
            d = s.dir()
        );
        s.write("context-config.knobs", &nudges);
        reset(&env);
        let e = dispatched("CONTEXT_KIT_BRIEF_NUDGES").expect_err("one dead value");
        assert_eq!(e.matches("names nothing on disk: ").count(), 1, "{}", e);
        assert!(e.contains("/gone.md"), "{}", e);
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §run-gates — the battery's line is fed by the two notes that say a knob
    // has nothing left, and by no other
    #[test]
    fn only_a_whole_knob_note_names_its_knob_for_the_battery() {
        let whole = |l: &str| dead_path::whole_note(l).map(str::to_string);
        assert_eq!(whole("note: check-a: A_KIT_GLOBS matches no file at all: x/*, y/*"), Some("A_KIT_GLOBS".into()));
        assert_eq!(whole("note: check-a: A_KIT_DIR names nothing on disk: x"), Some("A_KIT_DIR".into()));
        assert_eq!(whole("note: check-a: A_KIT_GLOBS matches no file: x/*"), None);
        assert_eq!(whole("check-a: clean (1 file)"), None);
    }

    // spec: gate-sdk/SPEC.md §The knob file — a retired name is refused naming its replacement, from a
    // file line with its file and line, and from the environment at the kit's first resolution
    #[test]
    fn a_retired_name_is_refused_naming_its_replacement() {
        let env = knobenv::lock();
        let s = Scratch::new("retired");
        clean(&env, &s.dir());
        pin_inputs(&env, &s.dir());
        let p = s.write("context-config.knobs", "# h\nCONTEXT_KIT_BREVITY_SECTION = ## X\n");
        reset(&env);
        let e = resolve("CONTEXT_KIT_BREVITY_FILE").unwrap_err();
        assert!(e.starts_with(&format!("{}:2: ", p)) && e.contains("set CONTEXT_KIT_BREVITY_SECTIONS instead"), "{}", e);
        std::fs::remove_file(&p).unwrap();
        env.set("CONTEXT_KIT_BREVITY_SECTION", "## X");
        reset(&env);
        assert!(resolve("CONTEXT_KIT_BREVITY_FILE").unwrap_err().contains("CONTEXT_KIT_BREVITY_SECTION is retired"));
        assert!(wire("CONTEXT_KIT_BREVITY_SECTION").unwrap_err().contains("CONTEXT_KIT_BREVITY_SECTIONS"));
        assert!(static_names().contains(&"CONTEXT_KIT_BREVITY_SECTION".to_string()));
        unpin(&env);
        clean(&env, &s.dir());
        restore(&env);
    }

    // spec: gate-sdk/SPEC.md §The knob file — the gates-directory default is spelled here and in
    // lib/gate.sh, and no single owner can hold a locator until gate-sdk migrates
    #[test]
    fn the_gates_dir_default_agrees_with_the_shell_library() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let out = std::process::Command::new("env")
            .args(["-u", "GATE_SDK_GATES_DIR", "bash", "-c", "source gate-sdk/lib/gate.sh; gate_sdk_gates_dir"])
            .current_dir(&root)
            .output()
            .expect("cannot run the shell library");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), GATES_DIR_DEFAULT);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — every static knob at its default, with or
    // without a scratch directory designated as the configuration root, which `f` receives; the
    // case holds the guard
    fn every_default(env: &knobenv::KnobEnv, tag: &str, designate: bool, f: impl FnOnce(Option<&str>)) {
        let held: Vec<(String, String)> = std::env::vars()
            .filter(|(n, _)| owner(n).is_some() || n == crate::walk::PROJECT_VAR)
            .collect();
        for (n, _) in &held {
            env.remove(n);
        }
        let d = Scratch::new(tag);
        if designate {
            env.set(crate::walk::PROJECT_VAR, &d.0.display().to_string());
        }
        reset(env);
        let root = crate::walk::config_root().expect("designation");
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(root.as_deref())));
        env.remove(crate::walk::PROJECT_VAR);
        for (n, v) in &held {
            env.set(n, v);
        }
        reset(env);
        if let Err(e) = run {
            std::panic::resume_unwind(e);
        }
    }

    #[test]
    fn a_scalar_row_declares_the_root_exactly_when_its_designated_default_lies_under_the_root() {
        let env = knobenv::lock();
        every_default(&env, "anchor-declared", true, |root| {
            let root = root.expect("designated");
            let under = |s: &str| !s.is_empty() && s.split_whitespace().all(|w| crate::walk::under(root, w));
            let (mut judged, mut wrong) = (0, Vec::new());
            for row in STATIC_KITS.iter().flat_map(|k| k.rows).filter(|r| r.shape == Shape::Scalar) {
                let carried = default_value(row, &anchored_input).unwrap_or_else(|e| panic!("{}: {}", row.name, e));
                let Ok(Value::Scalar(v)) = anchor(row, carried) else { continue };
                if v.is_empty() {
                    continue;
                }
                judged += 1;
                if under(&v) != (row.anchor == Anchor::Root) {
                    wrong.push(format!("{} = {} declares {:?}", row.name, v, row.anchor));
                } else if row.anchor == Anchor::Root {
                    assert_eq!(lookup(row.name).map(|(v, _)| v), Ok(Value::Scalar(v.clone())), "{} anchors last", row.name);
                }
            }
            assert!(judged > 0, "no scalar row resolved a value");
            assert!(wrong.is_empty(), "{} of {} non-empty scalar rows misdeclare their anchor:\n{}", wrong.len(), judged, wrong.join("\n"));
        });
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the project's state follows a designation
    // to a second repository: the queue a verb reads and writes, the state file a stamp lands in,
    // a metric append and the roadmap link's spelled inputs; undesignated each reads the subject
    #[test]
    fn each_state_reader_lands_in_the_designated_repository_and_in_the_subject_without_one() {
        const QUEUE: &str = "QUEUE_KIT_QUEUE_FILE";
        const STATE: &str = "LIFECYCLE_KIT_STATE_FILE";
        const METRIC: &str = "DRIFT_KIT_OVERHEAD_LOG";
        const PAGE: &str = "QUEUE_KIT_ROADMAP_FILE";
        let env = knobenv::lock();
        let subject = crate::walk::toplevel().expect("the subject tree");
        let read = |n: &str| (crate::walk::knob_scalar(n).expect(n), crate::walk::knob_spelled(n).expect(n));
        let mut links = Vec::new();
        every_default(&env, "state-undesignated", false, |root| {
            assert_eq!(root, None);
            for n in [QUEUE, STATE, METRIC] {
                let (value, spelled) = read(n);
                assert_eq!(value, spelled, "{} reads as spelled undesignated", n);
            }
            let (queue, _) = read(QUEUE);
            let held = crate::queue::git_held(&queue).expect("git").expect("a work tree");
            assert_eq!(held, (subject.clone(), queue.clone()), "the verb's history is the subject's");
            let (state, _) = read(STATE);
            assert_eq!(crate::emit::enter_stage::repo_anchored(&state), Ok(format!("{}/{}", subject, state)));
            links.push((read(PAGE).1, read(QUEUE).1));
        });
        every_default(&env, "state-designated", true, |root| {
            let root = root.expect("designated");
            let git = std::process::Command::new("git").args(["-C", root, "init", "-q"]).status().expect("git init");
            assert!(git.success(), "a second repository at the root");
            for n in [QUEUE, STATE, METRIC] {
                let (value, spelled) = read(n);
                assert_eq!(value, format!("{}/{}", root, spelled), "{} reads the project", n);
            }
            let (queue, spelled_queue) = read(QUEUE);
            std::fs::write(&queue, "# the project's queue\n").expect("queue");
            assert_eq!(crate::emit::read_text(&queue), Ok("# the project's queue\n".to_string()));
            let (top, rel) = crate::queue::git_held(&queue).expect("git").expect("the second repository");
            assert_ne!(top, subject, "the verb's history is the project's");
            assert_eq!(rel, spelled_queue);
            let (state, _) = read(STATE);
            assert_eq!(crate::emit::enter_stage::repo_anchored(&state), Ok(state.clone()), "a stamp lands in the project");
            let (metric, _) = read(METRIC);
            assert_eq!(crate::walk::capture_path(&metric), metric, "a metric append lands in the project");
            links.push((read(PAGE).1, read(QUEUE).1));
        });
        assert_eq!(links[0], links[1], "the roadmap link's inputs are the same with or without a designation");
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a new row in either list is a decision: an
    // indexed row declares the root only where each element is one state file's path
    #[test]
    fn the_indexed_rows_declaring_a_base_of_their_own_are_exactly_these() {
        let on = |a: Anchor| -> Vec<&str> {
            STATIC_KITS.iter().flat_map(|k| k.rows).filter(|r| r.shape == Shape::Indexed && r.anchor == a).map(|r| r.name).collect()
        };
        assert_eq!(on(Anchor::Root), ["LIFECYCLE_KIT_BOUNDARY_TRUNCATE", "LIFECYCLE_KIT_BOUNDARY_REQUIRE"]);
        assert_eq!(on(Anchor::WorkflowElements), ["GUARD_KIT_DOOR_ROOTS"]);
        let elsewhere = STATIC_KITS.iter().flat_map(|k| k.rows).filter(|r| r.shape != Shape::Indexed && r.anchor == Anchor::WorkflowElements);
        assert_eq!(elsewhere.count(), 0, "only a roster has elements to judge");
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the consumer's knob files a case sets a kit's
    // rows through, since the environment carries no indexed knob; the variables are dropped after `f`
    fn with_knob_files(env: &knobenv::KnobEnv, s: &Scratch, files: &[(&str, &str)], f: impl FnOnce()) {
        let var = |kit: &str| STATIC_KITS.iter().find(|k| k.root == kit).expect("a static kit").knob_file_var();
        for (kit, body) in files {
            env.set(&var(kit), &s.write(&format!("{}.knobs", kit), body));
        }
        reset(env);
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        for (kit, _) in files {
            env.remove(&var(kit));
        }
        reset(env);
        if let Err(e) = run {
            std::panic::resume_unwind(e);
        }
    }

    const NAMED_STATE: &[(&str, &str)] = &[
        ("canon-kit", "CANON_KIT_SUPERSESSION_FILE = .workflow/gone.txt\nCANON_KIT_MANIFEST_FILES[] <- LIFECYCLE_KIT_BOUNDARY_TRUNCATE\n"),
        (
            "lifecycle-kit",
            "LIFECYCLE_KIT_AUDIT_ROSTER_FILE = .workflow/roster.txt\nLIFECYCLE_KIT_PREFLIGHT_VALVE_FILE = ledgers/valve.txt\n\
             LIFECYCLE_KIT_BOUNDARY_TRUNCATE[] = ledgers/valve.txt\nLIFECYCLE_KIT_BOUNDARY_TRUNCATE[] = .workflow/disposed.txt\n\
             LIFECYCLE_KIT_BOUNDARY_REQUIRE[] = .workflow/disposed.txt\n",
        ),
        (
            "guard-kit",
            "GUARD_KIT_DOOR_ROOTS[] = docs\nGUARD_KIT_DOOR_ROOTS[] = .workflow/declared.md\nGUARD_KIT_DOOR_ROOTS[] = .workflow\n\
             GUARD_KIT_DOOR_ROOTS[] = .workflowed/page.md\n",
        ),
    ];

    // spec: gate-sdk/SPEC.md §Layout and configuration — each row's relative value under a second
    // repository's designation, the subject's own and none, the per-element row moving only what lies
    // under the workflow directory at a component boundary
    #[test]
    fn a_state_file_a_consumer_names_follows_the_designation() {
        let at = |root: Option<&str>| {
            let j = |v: &str| root.map_or(v.to_string(), |r| format!("{}/{}", r, v));
            let got = |n: &str| wire(n).unwrap_or_else(|e| panic!("{}: {}", n, e));
            assert_eq!(got("CANON_KIT_SUPERSESSION_FILE"), j(".workflow/gone.txt"));
            assert_eq!(got("LIFECYCLE_KIT_AUDIT_ROSTER_FILE"), j(".workflow/roster.txt"));
            assert_eq!(got("LIFECYCLE_KIT_PREFLIGHT_VALVE_FILE"), j("ledgers/valve.txt"));
            assert_eq!(got("LIFECYCLE_KIT_BOUNDARY_TRUNCATE"), [j("ledgers/valve.txt"), j(".workflow/disposed.txt")].join("\t"));
            assert_eq!(got("LIFECYCLE_KIT_BOUNDARY_REQUIRE"), j(".workflow/disposed.txt"));
            assert_eq!(
                got("GUARD_KIT_DOOR_ROOTS"),
                ["docs".to_string(), j(".workflow/declared.md"), j(".workflow"), ".workflowed/page.md".to_string()].join("\t")
            );
            assert_eq!(got("CANON_KIT_MANIFEST_FILES"), "ledgers/valve.txt\t.workflow/disposed.txt", "a glob roster splices them as spelled");
        };
        let env = knobenv::lock();
        let s = Scratch::new("named-state");
        every_default(&env, "named-undesignated", false, |root| {
            assert_eq!(root, None);
            with_knob_files(&env, &s, NAMED_STATE, || at(None));
        });
        every_default(&env, "named-designated", true, |root| {
            with_knob_files(&env, &s, NAMED_STATE, || at(root));
            let subject = crate::walk::toplevel().expect("the subject tree");
            env.set(crate::walk::PROJECT_VAR, &subject);
            with_knob_files(&env, &s, NAMED_STATE, || at(Some(&subject)));
        });
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — an absolute or empty value is the consumer's
    // own under any designation
    #[test]
    fn an_absolute_or_empty_state_file_stays_as_the_consumer_spelled_it() {
        let env = knobenv::lock();
        let s = Scratch::new("named-absolute");
        let held = s.dir();
        let files = format!(
            "LIFECYCLE_KIT_AUDIT_ROSTER_FILE =\nLIFECYCLE_KIT_BOUNDARY_TRUNCATE[] = {0}/t.txt\nLIFECYCLE_KIT_BOUNDARY_REQUIRE[] = {0}/r.txt\n",
            held
        );
        every_default(&env, "absolute-designated", true, |_| {
            with_knob_files(&env, &s, &[("lifecycle-kit", files.as_str())], || {
                assert_eq!(wire("LIFECYCLE_KIT_AUDIT_ROSTER_FILE"), Ok(String::new()));
                assert_eq!(wire("LIFECYCLE_KIT_BOUNDARY_TRUNCATE"), Ok(format!("{}/t.txt", held)));
                assert_eq!(wire("LIFECYCLE_KIT_BOUNDARY_REQUIRE"), Ok(format!("{}/r.txt", held)));
            });
        });
    }

    // spec: canon-kit/SPEC.md §check-provenance-seam — kit prose is searched for the element as the
    // consumer spelled it, whatever repository the designation reads it in
    #[test]
    fn a_consumers_state_files_are_searched_for_as_spelled_under_a_designation() {
        let env = knobenv::lock();
        let s = Scratch::new("named-searched");
        let els = |v: &[&str]| v.iter().map(|e| e.to_string()).collect::<Vec<_>>();
        let want = vec![
            ("GUARD_KIT_DOOR_ROOTS", els(&["docs", ".workflow/declared.md", ".workflow", ".workflowed/page.md"])),
            ("LIFECYCLE_KIT_BOUNDARY_REQUIRE", els(&[".workflow/disposed.txt"])),
            ("LIFECYCLE_KIT_BOUNDARY_TRUNCATE", els(&["ledgers/valve.txt", ".workflow/disposed.txt"])),
        ];
        for designate in [false, true] {
            every_default(&env, "searched", designate, |_| {
                with_knob_files(&env, &s, NAMED_STATE, || {
                    let mut got = consumer_elements().expect("the rosters");
                    got.retain(|(n, _)| want.iter().any(|(w, _)| w == n));
                    got.sort_by_key(|(n, _)| *n);
                    assert_eq!(got, want, "designated: {}", designate);
                });
            });
        }
    }

    // spec: canon-kit/SPEC.md §check-provenance-seam — an element equal to a derived default is the
    // kit's own, whatever repository the designation reads that default's input in
    #[test]
    fn a_restated_derived_default_is_no_consumer_element_under_a_designation() {
        let env = knobenv::lock();
        let s = Scratch::new("restated-default");
        let files = format!("DELEGATION_KIT_META_PATHS[] = {}/\nDELEGATION_KIT_META_PATHS[] = .workflow/\nDELEGATION_KIT_META_PATHS[] = native/\n", GATES_DIR_DEFAULT);
        for designate in [false, true] {
            every_default(&env, "restated", designate, |_| {
                with_knob_files(&env, &s, &[("delegation-kit", files.as_str())], || {
                    let mut got = consumer_elements().expect("the rosters");
                    got.retain(|(n, _)| *n == "DELEGATION_KIT_META_PATHS");
                    assert_eq!(got, vec![("DELEGATION_KIT_META_PATHS", vec!["native/".to_string()])], "designated: {}", designate);
                });
            });
        }
    }
}
