// spec: installer/SPEC.md §The manifest — the crate's owner of the `checkwright.lock` schema:
// the wire key, the field accessors, and how a recorded content hash is obtained, so the arm that
// writes the manifest and the arms that read it share one definition instead of a copy each.
use super::{refuse, Refusal};
use crate::{exit, proc, programs};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

// spec: installer/SPEC.md §The manifest — the versioned wire key; a build refuses a schema it
// does not know rather than guessing at an unknown shape.
pub const SCHEMA: &str = "checkwright-lock v1";
pub const FILE: &str = "checkwright.lock";

// spec: installer/SPEC.md §The manifest — the fields whose wire type is an array rather than a
// string, which is knowledge only the schema owner has: `emit` splits exactly these on the space
// the reader below joins them with, so one module holds both halves of the representation.
const ARRAY_FIELDS: &[&str] = &["kits", "recipes"];

pub const UNTRACKED: &str = "untracked";
// spec: installer/SPEC.md §The libc preference — the `libc` key's one recorded value
pub const MUSL: &str = "musl";

pub fn path(root: &Path) -> PathBuf {
    root.join(FILE)
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — `gate_absent_bin_remedy` in the crate, the front ends' four
// lines in lower case, for a refusal that places one inside a sentence
pub fn absent_bin_remedy(root: &Path, crate_dir: &str) -> String {
    let (version, untracked) = recorded_lines(&path(root));
    let init = format!("re-run init with CHECKWRIGHT_VERSION={} set before the one-line install", version);
    if !version.is_empty() {
        return if untracked {
            format!("fetch it: {}", init)
        } else {
            format!("restore it: git checkout the path GATE_SDK_NATIVE_BIN names, or {}", init)
        };
    }
    if crate::walk::child(&root.join(crate_dir), "Cargo.toml").is_file() {
        return "build it: bash gate-sdk/bin/build-native.sh".to_string();
    }
    "place it: put a released gate binary at the path GATE_SDK_NATIVE_BIN names, since this tree holds no checkwright.lock naming a release and no crate to build".to_string()
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the version and the untracked mode as the shell library reads
// them, line by line in the shape `emit` writes, so a lock that is no JSON gets the front ends' line
fn recorded_lines(lock: &Path) -> (String, bool) {
    let bytes = std::fs::read(lock).unwrap_or_default();
    let mode = format!("  \"binary\": \"{}\"", UNTRACKED);
    let (mut version, mut untracked) = (String::new(), false);
    for line in String::from_utf8_lossy(&bytes).split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.strip_suffix(',').unwrap_or(line) == mode {
            untracked = true;
        } else if let Some(rest) = line.strip_prefix("  \"version\": \"") {
            version = rest.split('"').next().unwrap_or_default().to_string();
        }
    }
    (version, untracked)
}

// spec: gate-sdk/SPEC.md §Consumer payload — the installed release a published address names, read
// from the lock at the tree's top level; no lock, one that does not parse, a schema this build does
// not know and a lock naming no semantic version are one answer, so no version is ever guessed
pub fn installed_version(root: &Path) -> Option<String> {
    let m = Manifest::read(&path(root)).filter(Manifest::schema_ok)?;
    let version = m.doc.get("version")?.as_str()?;
    crate::provenance::semver(version).then(|| version.to_string())
}

// spec: gate-sdk/SPEC.md §run-gates — the note's opening, which the installer smoke reads
pub const BINARY_NOTE: &str = "note: this gate binary is release ";

// spec: gate-sdk/SPEC.md §run-gates — *A run says when its binary is not the lock's release*: the line
// owed under `untracked` where an exact stamp and the lock's version differ, or none
pub fn binary_note(m: &Manifest, stamp: &str, exact: bool, target: &str) -> Option<String> {
    let version = m.field("version");
    let comparable = exact && !stamp.is_empty() && m.schema_ok() && crate::provenance::semver(&version);
    if !comparable || m.field("binary") != UNTRACKED || version == stamp {
        return None;
    }
    let digests = m.digests();
    let placed = crate::install::placed_target(target, m.musl(), &digests);
    let head = format!("{}{}, and {} records {}", BINARY_NOTE, stamp, FILE, version);
    Some(if digests.contains_key(&placed) {
        format!("{}; run the install line again here with CHECKWRIGHT_VERSION set to {}", head, version)
    } else {
        format!("{}, which has no binary for {}", head, placed)
    })
}

// spec: gate-sdk/SPEC.md §run-gates — `binary_note` over the lock in the working directory and this
// build's own stamp and target
pub fn print_binary_note() {
    let (stamp, exact) = crate::provenance::stamp();
    let note = Manifest::read(&path(Path::new(".")))
        .and_then(|m| binary_note(&m, stamp, exact, env!("CHECKWRIGHT_TARGET")));
    if let Some(line) = note {
        eprintln!("{}", line);
    }
}

// spec: installer/SPEC.md §The manifest — git's object hash, never a SHA-256: macOS ships
// `shasum` and not `sha256sum`, and git is already a floor-contract member, so the manifest's
// change detection stays inside the toolchain the contract asserts.
pub fn hash(file: &Path) -> Result<String, String> {
    let p = file.to_string_lossy().into_owned();
    let out = proc::run(&programs::GIT, &["hash-object", "--", &p])?;
    let text = out
        .stdout()
        .map(|o| String::from_utf8_lossy(o).into_owned())
        .ok_or_else(|| format!("git hash-object could not hash {}", p))?;
    Ok(text.trim().to_string())
}

// spec: installer/SPEC.md §init — two manifest texts that say the same but for the hash of one file
pub fn differs_by_one_hash(held: &str, next: &str, rel: &str) -> bool {
    let read = |t: &str| serde_json::from_str::<Value>(t).ok();
    let (Some(mut a), Some(mut b)) = (read(held), read(next)) else {
        return false;
    };
    let take = |v: &mut Value| v.get_mut("files").and_then(Value::as_object_mut).and_then(|f| f.remove(rel));
    take(&mut a).is_some() && take(&mut b).is_some() && a == b
}

// spec: installer/SPEC.md §The manifest — a roster is hashed in one `--stdin-paths` child
pub fn hash_all(files: &[PathBuf]) -> Vec<String> {
    if files.is_empty() {
        return Vec::new();
    }
    let per_file = || files.iter().map(|f| hash(f).unwrap_or_default()).collect::<Vec<_>>();
    let paths: Vec<String> = files.iter().map(|f| f.to_string_lossy().into_owned()).collect();
    if paths
        .iter()
        .any(|p| p.contains('\n') || p.contains('\r') || p.starts_with('"'))
    {
        return per_file();
    }
    let mut body = paths.join("\n");
    body.push('\n');
    let Ok(out) = proc::run_with_stdin(&programs::GIT, &["hash-object", "--stdin-paths"], body.as_bytes())
    else {
        return per_file();
    };
    let Some(stdout) = out.stdout() else {
        return per_file();
    };
    let hashes: Vec<String> = String::from_utf8_lossy(stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .collect();
    if hashes.len() != files.len() || hashes.iter().any(String::is_empty) {
        return per_file();
    }
    hashes
}

pub struct Manifest {
    doc: Value,
}

impl Manifest {
    pub fn read(path: &Path) -> Option<Manifest> {
        Manifest::parse(&std::fs::read_to_string(path).ok()?)
    }

    pub fn parse(text: &str) -> Option<Manifest> {
        let doc: Value = serde_json::from_str(text).ok()?;
        Some(Manifest { doc })
    }

    // spec: installer/SPEC.md §The manifest — the one refusing reader: text that is not JSON and a
    // schema this build does not know are two faults with two remedies, `named` the file as said
    pub fn known(text: &str, named: &str) -> Result<Manifest, Refusal> {
        let Some(m) = Manifest::parse(text) else {
            return Err(refuse(
                format!("{} is not JSON", named),
                "a merge that left its markers in the file is the usual cause. Restore it from git with 'git checkout HEAD -- checkwright.lock', or from an earlier commit where HEAD holds the same text, then re-run.",
                exit::INPUT,
            ));
        };
        if !m.schema_ok() {
            return Err(refuse(
                format!("{} carries a schema this build does not know", named),
                "this manifest was written by a different Checkwright release. Upgrade the installer rather than letting it guess at a shape it was not built for.",
                exit::INPUT,
            ));
        }
        Ok(m)
    }

    pub fn held(path: &Path) -> Result<Manifest, Refusal> {
        let text = std::fs::read_to_string(path).map_err(|e| refuse(format!("could not read {}: {}", FILE, e), "", exit::INPUT))?;
        Manifest::known(&text, FILE)
    }

    pub fn schema_ok(&self) -> bool {
        self.doc.get("schema").and_then(Value::as_str) == Some(SCHEMA)
    }

    // spec: installer/SPEC.md §The manifest — arrays space-joined on read, the inverse of the
    // split `emit` makes on write, so a caller needs no second grammar to pass one.
    pub fn field(&self, name: &str) -> String {
        match self.doc.get(name) {
            None | Some(Value::Null) => String::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                })
                .collect::<Vec<_>>()
                .join(" "),
            Some(Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
        }
    }

    // spec: installer/SPEC.md §The libc preference — the recorded preference, `true` for `musl`
    pub fn musl(&self) -> bool {
        self.field("libc") == MUSL
    }

    // spec: installer/SPEC.md §The manifest — the recorded roster, in the wire's own key order.
    pub fn files(&self) -> Vec<(String, String)> {
        match self.doc.get("files") {
            Some(Value::Object(map)) => map
                .iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn file_count(&self) -> usize {
        match self.doc.get("files") {
            Some(Value::Object(map)) => map.len(),
            _ => 0,
        }
    }

    // spec: installer/SPEC.md §The manifest — resolve one of the consumer's *own* seam files by
    // exact key, which is what `files` holds. A tail match cannot: the vendored kits carry fixture
    // trees with their own `scripts/gates.list`, so a suffix picks whichever sorts first.
    pub fn own_file(&self, rel: &str) -> String {
        match self.doc.get("files") {
            Some(Value::Object(map)) if map.contains_key(rel) => rel.to_string(),
            _ => String::new(),
        }
    }

    // spec: installer/SPEC.md §The manifest — one array of an optional object, empty when either
    // is absent
    pub fn nested_list(&self, object: &str, key: &str) -> Vec<String> {
        match self.doc.get(object).and_then(|o| o.get(key)) {
            Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).map(String::from).collect(),
            _ => Vec::new(),
        }
    }

    pub fn artifact(&self) -> (String, String) {
        let at = |k: &str| {
            self.doc
                .get("artifact")
                .and_then(|v| v.get(k))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        (at("target"), at("digest"))
    }

    // spec: installer/SPEC.md §The manifest — `artifact.digests`, every payload target's SHA-256
    pub fn digests(&self) -> std::collections::BTreeMap<String, String> {
        match self.doc.get("artifact").and_then(|a| a.get("digests")) {
            Some(Value::Object(map)) => map
                .iter()
                .filter_map(|(k, v)| v.as_str().map(|d| (k.clone(), d.to_string())))
                .collect(),
            _ => std::collections::BTreeMap::new(),
        }
    }
}

// spec: installer/SPEC.md §The manifest — the single writer of the wire shape, so a second
// writing arm cannot drift from the first: keys sorted at every nesting level, and an identity
// field present exactly when the caller supplied it rather than as an empty placeholder.
type Arrays = Vec<(String, Vec<String>)>;

pub struct Emit {
    idents: Vec<(String, String)>,
    artifact: Option<(String, String)>,
    digests: Vec<(String, String)>,
    files: Vec<(String, String)>,
    lists: Vec<(String, Arrays)>,
}

impl Emit {
    pub fn new() -> Emit {
        Emit {
            idents: Vec::new(),
            artifact: None,
            digests: Vec::new(),
            files: Vec::new(),
            lists: Vec::new(),
        }
    }

    // spec: installer/SPEC.md §The manifest — an object of arrays, each array present only when
    // non-empty and the object only when one is
    pub fn lists(mut self, key: &str, arrays: &[(&str, &Vec<String>)]) -> Emit {
        let kept: Arrays = arrays
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| (k.to_string(), (*v).clone()))
            .collect();
        if !kept.is_empty() {
            self.lists.push((key.to_string(), kept));
        }
        self
    }

    pub fn ident(mut self, key: &str, value: &str) -> Emit {
        self.idents.push((key.to_string(), value.to_string()));
        self
    }

    pub fn artifact(mut self, target: &str, digest: &str) -> Emit {
        self.artifact = Some((target.to_string(), digest.to_string()));
        self
    }

    pub fn digests(mut self, rows: &[(String, String)]) -> Emit {
        self.digests = rows.to_vec();
        self
    }

    pub fn file(mut self, path: &str, hash: &str) -> Emit {
        self.files.push((path.to_string(), hash.to_string()));
        self
    }

    pub fn render(&self) -> String {
        let mut doc = Map::new();
        doc.insert("schema".to_string(), Value::String(SCHEMA.to_string()));
        for (k, v) in &self.idents {
            let value = if ARRAY_FIELDS.contains(&k.as_str()) {
                Value::Array(
                    v.split_whitespace()
                        .map(|s| Value::String(s.to_string()))
                        .collect(),
                )
            } else {
                Value::String(v.clone())
            };
            doc.insert(k.clone(), value);
        }
        let mut files = Map::new();
        for (p, h) in &self.files {
            files.insert(p.clone(), Value::String(h.clone()));
        }
        doc.insert("files".to_string(), Value::Object(files));
        for (key, arrays) in &self.lists {
            let mut o = Map::new();
            for (k, v) in arrays {
                o.insert(k.clone(), Value::Array(v.iter().map(|s| Value::String(s.clone())).collect()));
            }
            doc.insert(key.clone(), Value::Object(o));
        }
        let mut a = Map::new();
        if let Some((target, digest)) = &self.artifact {
            a.insert("target".to_string(), Value::String(target.clone()));
            a.insert("digest".to_string(), Value::String(digest.clone()));
        }
        if !self.digests.is_empty() {
            let rows: Map<String, Value> =
                self.digests.iter().map(|(t, d)| (t.clone(), Value::String(d.clone()))).collect();
            a.insert("digests".to_string(), Value::Object(rows));
        }
        if !a.is_empty() {
            doc.insert("artifact".to_string(), Value::Object(a));
        }
        // comment-tier-exempt: serde_json's map is a BTreeMap, so every nesting level is emitted in
        // key order without a sorting pass — the property the wire shape asserts, obtained rather
        // than imposed
        let mut text = serde_json::to_string_pretty(&Value::Object(doc)).unwrap_or_default();
        text.push('\n');
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the shell library's line and this module's agree on every
    // tree, letter case of the first letter aside
    #[test]
    fn the_absent_binary_remedy_is_the_shell_library_s() {
        let env = crate::knobenv::lock();
        for n in ["GATE_SDK_GATES_DIR", "GATE_SDK_NATIVE_CRATE", "GATE_SDK_KNOB_FILE", "GATE_SDK_LOCAL_KNOB_FILE"] {
            env.remove(n);
        }
        let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk/lib/gate.sh");
        let lib = lib.to_string_lossy();
        let tracked = "{\n  \"version\": \"9.8.7\"\n}\n";
        let untracked = "{\n  \"binary\": \"untracked\",\n  \"version\": \"9.8.7\"\n}\n";
        let residual = "{\n  \"files\": {}\n}\n";
        let conflicted = "{\n  \"binary\": \"untracked\",\n<<<<<<< ours\n  \"version\": \"9.8.6\"\n=======\n  \"version\": \"9.8.7\"\n>>>>>>> theirs\n}\n";
        let marked = format!("\u{feff}{}", tracked);
        let one_line = "{\"binary\":\"untracked\",\"version\":\"9.8.7\"}\n";
        let crlf = untracked.replace('\n', "\r\n");
        let cases = [
            (Some(untracked), true, "fetch it: re-run init with CHECKWRIGHT_VERSION=9.8.7 set"),
            (Some(tracked), true, "restore it: git checkout the path GATE_SDK_NATIVE_BIN names, or re-run init with CHECKWRIGHT_VERSION=9.8.7 set"),
            (Some(tracked), false, "restore it: "),
            (Some(residual), true, "build it: bash gate-sdk/bin/build-native.sh"),
            (Some(residual), false, "place it: "),
            (Some(conflicted), true, "fetch it: re-run init with CHECKWRIGHT_VERSION=9.8.7 set"),
            (Some(conflicted), false, "fetch it: re-run init with CHECKWRIGHT_VERSION=9.8.7 set"),
            (Some(&marked), true, "restore it: "),
            (Some(&crlf), true, "fetch it: re-run init with CHECKWRIGHT_VERSION=9.8.7 set"),
            (Some(one_line), true, "build it: "),
            (None, true, "build it: "),
            (None, false, "place it: put a released gate binary at the path GATE_SDK_NATIVE_BIN names"),
        ];
        for (i, (lock, crate_present, want)) in cases.into_iter().enumerate() {
            let d = crate::scratch::temp(format!("checkwright-absent-remedy-{}.{}", i, std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(d.join("native")).expect("scratch");
            if let Some(text) = lock {
                std::fs::write(d.join(FILE), text).expect("lock");
            }
            if crate_present {
                std::fs::write(d.join("native/Cargo.toml"), "").expect("crate");
            }
            let ours = absent_bin_remedy(&d, "native");
            let root = d.to_string_lossy();
            let out = proc::run(&programs::BASH, &["-c", "source \"$1\" && cd \"$2\" && gate_absent_bin_remedy", "bash", &lib, &root])
                .expect("cannot run the shell library");
            let shell = String::from_utf8_lossy(out.stdout().expect("the shell library failed")).trim_end().to_string();
            let _ = std::fs::remove_dir_all(&d);
            assert!(ours.starts_with(want), "case {}: {}", i, ours);
            assert_eq!(ours[..1].to_ascii_uppercase() + &ours[1..], shell, "case {}", i);
        }
    }

    // spec: gate-sdk/SPEC.md §Consumer payload — the version a published address names is the lock's,
    // and every lock that names none gives none
    #[test]
    fn a_lock_naming_no_version_gives_no_installed_version() {
        let dir = crate::scratch::temp(format!("cw-lock-version-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("cannot make the scratch tree");
        assert_eq!(installed_version(&dir), None, "no lock");
        let good = Emit::new().ident("version", "0.111.0").render();
        let cases = [
            (good.clone(), Some("0.111.0")),
            (good.replace("lock v1", "lock v2"), None),
            (Emit::new().render(), None),
            (Emit::new().ident("version", "").render(), None),
            (Emit::new().ident("version", "main").render(), None),
            (Emit::new().ident("version", "0.111").render(), None),
            (good.replace("\"0.111.0\"", "111"), None),
            (format!("<<<<<<< ours\n{}", good), None),
            (String::new(), None),
        ];
        for (i, (text, want)) in cases.iter().enumerate() {
            std::fs::write(path(&dir), text).expect("cannot write the scratch manifest");
            assert_eq!(installed_version(&dir).as_deref(), *want, "case {}", i);
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: gate-sdk/SPEC.md §run-gates — *A run says when its binary is not the lock's release*: one
    // line shape in both directions, the ending that names no fetch, and every silent case
    #[test]
    fn a_binary_off_the_lock_s_release_is_named_and_every_other_case_is_silent() {
        const GNU: &str = "x86_64-unknown-linux-gnu";
        const MUSL_TARGET: &str = "x86_64-unknown-linux-musl";
        let lock = |mode: &str, version: &str, libc: &str, rows: &[&str]| {
            let rows: Vec<(String, String)> = rows.iter().map(|t| (t.to_string(), "d".to_string())).collect();
            Emit::new().ident("binary", mode).ident("version", version).ident("libc", libc).digests(&rows).render()
        };
        let note = |text: &str, stamp: &str, exact: bool| {
            binary_note(&Manifest::parse(text).expect("the lock did not parse"), stamp, exact, GNU)
        };
        let good = lock(UNTRACKED, "0.112.0", "", &[GNU]);
        for stamp in ["0.111.0", "0.113.0"] {
            assert_eq!(
                note(&good, stamp, true),
                Some(format!(
                    "note: this gate binary is release {}, and checkwright.lock records 0.112.0; run the install line again here with CHECKWRIGHT_VERSION set to 0.112.0",
                    stamp
                ))
            );
        }
        let silent = [
            ("equal", good.clone(), "0.112.0", true),
            ("an inexact stamp", good.clone(), "0.111.0-3-gabcdef0", false),
            ("an empty stamp", good.clone(), "", true),
            ("a tracked binary", lock("tracked", "0.112.0", "", &[GNU]), "0.111.0", true),
            ("no recorded mode", Emit::new().ident("version", "0.112.0").render(), "0.111.0", true),
            ("an unknown schema", good.replace("lock v1", "lock v2"), "0.111.0", true),
            ("no semantic version", lock(UNTRACKED, "main", "", &[GNU]), "0.111.0", true),
        ];
        for (name, text, stamp, exact) in &silent {
            assert_eq!(note(text, stamp, *exact), None, "{}", name);
        }
        assert_eq!(
            note(&lock(UNTRACKED, "0.112.0", "", &["aarch64-apple-darwin"]), "0.111.0", true),
            Some(format!("note: this gate binary is release 0.111.0, and checkwright.lock records 0.112.0, which has no binary for {}", GNU))
        );
        let musl = note(&lock(UNTRACKED, "0.112.0", MUSL, &[MUSL_TARGET]), "0.111.0", true).expect("the sibling's row owes a line");
        assert!(musl.ends_with("; run the install line again here with CHECKWRIGHT_VERSION set to 0.112.0"), "{}", musl);
    }

    // spec: installer/SPEC.md §The manifest — the wire shape: the schema key, sorted keys at
    // every level, an array field split on the space the reader joins it with, and an identity
    // field present exactly when the caller supplied it.
    #[test]
    fn the_wire_shape_is_sorted_and_omits_what_the_caller_did_not_supply() {
        let text = Emit::new()
            .ident("version", "1.2.3")
            .ident("kits", "gate-sdk canon-kit")
            .file("b.txt", "hb")
            .file("a.txt", "ha")
            .render();
        assert!(text.ends_with("\n"));
        assert!(!text.contains("artifact"), "an unsupplied key was written");
        let doc: Value = serde_json::from_str(&text).expect("the emitted manifest is not JSON");
        assert_eq!(doc["schema"], Value::String(SCHEMA.to_string()));
        assert_eq!(doc["kits"][0], Value::String("gate-sdk".to_string()));
        assert!(
            text.find("\"a.txt\"").unwrap() < text.find("\"b.txt\"").unwrap(),
            "the files map is not in key order"
        );

        let with = Emit::new().artifact("t", "d").render();
        let doc: Value = serde_json::from_str(&with).expect("the emitted manifest is not JSON");
        assert_eq!(doc["artifact"]["target"], Value::String("t".to_string()));

        // spec: installer/SPEC.md §The binary mode — an untracked install's `artifact` is its
        // `digests` alone, read back row for row
        let rows = vec![("b-target".to_string(), "db".to_string()), ("a-target".to_string(), "da".to_string())];
        let untracked = Emit::new().ident("binary", "untracked").digests(&rows).render();
        let m = Manifest::parse(&untracked).expect("the emitted manifest is not JSON");
        assert_eq!(m.field("binary"), "untracked");
        assert_eq!(m.artifact(), (String::new(), String::new()));
        assert_eq!(m.digests().get("a-target").map(String::as_str), Some("da"));
        assert_eq!(m.digests().len(), 2);
        assert!(!Emit::new().digests(&[]).render().contains("artifact"), "an empty table was written");

        let (full, empty) = (vec!["b".to_string(), "a".to_string()], Vec::new());
        let listed = Emit::new().lists("selection", &[("z", &full), ("y", &empty)]).render();
        let doc: Value = serde_json::from_str(&listed).expect("the emitted manifest is not JSON");
        assert_eq!(doc["selection"]["z"][0], Value::String("b".to_string()), "the given order was not kept");
        assert!(doc["selection"].get("y").is_none(), "an empty array was written");
        assert!(!Emit::new().lists("selection", &[("y", &empty)]).render().contains("selection"));
    }

    // spec: installer/SPEC.md §The manifest — the reader's inverse: an array joins on the space
    // the writer split, an absent field reads empty, and `own_file` is an exact key lookup rather
    // than a tail match.
    #[test]
    fn the_reader_inverts_the_writer_and_owns_by_exact_key() {
        let dir = crate::scratch::temp(format!("cw-lock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the scratch tree");
        let p = path(&dir);
        std::fs::write(
            &p,
            Emit::new()
                .ident("kits", "gate-sdk canon-kit")
                .file("scripts/gates.list", "h")
                .render(),
        )
        .expect("cannot write the scratch manifest");
        let m = Manifest::read(&p).expect("the scratch manifest did not parse");
        assert!(m.schema_ok());
        assert_eq!(m.field("kits"), "gate-sdk canon-kit");
        assert_eq!(m.field("version"), "");
        assert_eq!(m.own_file("scripts/gates.list"), "scripts/gates.list");
        assert_eq!(m.own_file("gates.list"), "");
        assert_eq!(m.file_count(), 1);
        assert!(m.nested_list("selection", "with-kits").is_empty());
        std::fs::write(&p, Emit::new().lists("selection", &[("with-kits", &vec!["k".to_string()])]).render())
            .expect("cannot rewrite the scratch manifest");
        let m = Manifest::read(&p).expect("the scratch manifest did not parse");
        assert_eq!(m.nested_list("selection", "with-kits"), vec!["k".to_string()]);
        std::fs::write(&p, "{\"schema\":\"other\"}").expect("cannot rewrite the scratch manifest");
        assert!(!Manifest::read(&p).expect("did not parse").schema_ok());
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §The manifest — the batch answers what one child per file answers
    #[test]
    fn the_batched_hash_answers_what_one_child_per_file_answers_in_order() {
        let dir = crate::scratch::temp(format!("cw-lock-batch-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).expect("cannot make the scratch tree");
        let crlf = dir.join("crlf.txt");
        let spaced = dir.join("sub/with space.md");
        let plain = dir.join("plain.txt");
        std::fs::write(&crlf, "a\r\nb\r\n").expect("cannot write the scratch file");
        std::fs::write(&spaced, "x\ny\n").expect("cannot write the scratch file");
        std::fs::write(&plain, "q\n").expect("cannot write the scratch file");
        let one_by_one = |files: &[PathBuf]| -> Vec<String> {
            files.iter().map(|f| hash(f).unwrap_or_default()).collect()
        };

        assert!(hash_all(&[]).is_empty());

        let present = vec![crlf.clone(), spaced.clone(), plain.clone()];
        let batched = hash_all(&present);
        assert_eq!(batched, one_by_one(&present));
        assert!(batched.iter().all(|h| !h.is_empty()), "a present file hashed empty");

        // comment-tier-exempt: a missing file fails the whole batch child, which is the fallback path
        let with_gap = vec![crlf, dir.join("absent.txt"), plain];
        let answered = hash_all(&with_gap);
        assert_eq!(answered, one_by_one(&with_gap));
        assert_eq!(answered[1], "");
        assert!(!answered[0].is_empty() && !answered[2].is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }
}
