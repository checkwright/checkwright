// spec: canon-kit/SPEC.md §The enforcement catalog — the one reader of a catalog, for every reader
// the crate has
use crate::ere::Ere;
use crate::exit::Fault;
use serde_json::{Map, Value};
use std::path::Path;

pub const KNOB: &str = "CANON_KIT_ENFORCEMENT_CATALOGS";
const SCHEMA: &str = "enforcement-catalog/v1";
const NAME: &str = "enforcement-catalog/";
const KINDS: &[&str] = &["hook", "change-gate", "brief-rule", "record-check", "other"];
const MODES: &[&str] = &["block", "advise", "off"];
const OFF: &str = "off";

// spec: canon-kit/SPEC.md §The enforcement catalog — the fields the reader reads, which the
// contract's schema names one for one
#[cfg(test)]
const FIELDS: &[&str] = &["checks", "owner", "schema"];
#[cfg(test)]
const CHECK_FIELDS: &[&str] = &["anchors", "enforces", "id", "kind", "mode", "source", "trigger"];

pub struct Check {
    pub id: String,
    pub live: bool,
    pub anchors: Vec<Ere>,
}

pub struct Catalog {
    pub path: String,
    pub owner: String,
    pub checks: Vec<Check>,
}

// spec: canon-kit/SPEC.md §The enforcement catalog — a refusal names its rule by the malformed
// file's name that breaks it
#[derive(Debug, PartialEq)]
struct Broken {
    rule: &'static str,
    what: String,
}

fn broken(rule: &'static str, what: impl Into<String>) -> Broken {
    Broken { rule, what: what.into() }
}

fn field<'a>(o: &'a Map<String, Value>, at: &str, name: &str, out: &mut Vec<Broken>) -> Option<&'a Value> {
    let v = o.get(name);
    if v.is_none() {
        out.push(broken("field-missing", format!("{}no '{}' field", at, name)));
    }
    v
}

fn text<'a>(o: &'a Map<String, Value>, at: &str, name: &str, out: &mut Vec<Broken>) -> Option<&'a str> {
    let v = field(o, at, name, out)?;
    let s = v.as_str();
    if s.is_none() {
        out.push(broken("field-type", format!("{}'{}' is not a string", at, name)));
    }
    s
}

fn filled<'a>(o: &'a Map<String, Value>, at: &str, name: &str, out: &mut Vec<Broken>) -> Option<&'a str> {
    let s = text(o, at, name, out)?;
    if s.is_empty() {
        out.push(broken("string-empty", format!("{}'{}' is empty", at, name)));
    }
    Some(s)
}

fn member(o: &Map<String, Value>, at: &str, name: &str, set: &[&str], rule: &'static str, out: &mut Vec<Broken>) -> Option<String> {
    let s = text(o, at, name, out)?;
    if !set.contains(&s) {
        out.push(broken(rule, format!("{}{} '{}' is outside {}", at, name, s, set.join(", "))));
    }
    Some(s.to_string())
}

fn check(v: &Value, n: usize, ids: &mut Vec<String>, out: &mut Vec<Broken>) -> Option<Check> {
    let Some(o) = v.as_object() else {
        out.push(broken("field-type", format!("checks[{}] is not an object", n)));
        return None;
    };
    let id = filled(o, &format!("checks[{}]: ", n), "id", out).map(str::to_string);
    let at = match &id {
        Some(id) => format!("check '{}': ", id),
        None => format!("checks[{}]: ", n),
    };
    if let Some(id) = &id {
        if ids.contains(id) {
            out.push(broken("id-repeated", format!("{}the id is repeated", at)));
        }
        ids.push(id.clone());
    }
    member(o, &at, "kind", KINDS, "kind-unknown", out);
    let mode = member(o, &at, "mode", MODES, "mode-unknown", out);
    for name in ["enforces", "trigger", "source"] {
        filled(o, &at, name, out);
    }
    let mut anchors = Vec::new();
    match field(o, &at, "anchors", out).map(Value::as_array) {
        Some(None) => out.push(broken("field-type", format!("{}'anchors' is not an array", at))),
        Some(Some(list)) => {
            for (k, a) in list.iter().enumerate() {
                match a.as_str().map(|p| (p, Ere::compile(p))) {
                    None => out.push(broken("field-type", format!("{}anchors[{}] is not a string", at, k))),
                    Some((p, Err(e))) => out.push(broken("anchor-invalid", format!("{}anchors[{}] '{}' is not an ERE: {}", at, k, p, e))),
                    Some((_, Ok(ere))) => anchors.push(ere),
                }
            }
        }
        None => {}
    }
    Some(Check { id: id?, live: mode? != OFF, anchors })
}

// spec: canon-kit/SPEC.md §The enforcement catalog — every rule the document breaks, or its owner
// and checks; an unknown field is ignored
fn parse(text_of: &str) -> Result<(String, Vec<Check>), Vec<Broken>> {
    let doc: Value = serde_json::from_str(text_of).map_err(|e| vec![broken("not-json", format!("not JSON: {}", e))])?;
    let Some(o) = doc.as_object() else {
        return Err(vec![broken("field-type", "the document is not an object")]);
    };
    let mut out = Vec::new();
    match text(o, "", "schema", &mut out) {
        Some(SCHEMA) | None => {}
        Some(s) if s.starts_with(NAME) => {
            out.push(broken("schema-unknown", format!("schema '{}' names a major this reader does not know; it reads {}", s, SCHEMA)))
        }
        Some(s) => out.push(broken("schema-unknown", format!("schema '{}' names no contract this reader knows; it reads {}", s, SCHEMA))),
    }
    let owner = filled(o, "", "owner", &mut out).map(str::to_string);
    let mut checks = Vec::new();
    match field(o, "", "checks", &mut out).map(Value::as_array) {
        Some(None) => out.push(broken("field-type", "'checks' is not an array")),
        Some(Some(list)) => {
            let mut ids = Vec::new();
            for (n, v) in list.iter().enumerate() {
                checks.extend(check(v, n, &mut ids, &mut out));
            }
        }
        None => {}
    }
    match owner {
        Some(owner) if out.is_empty() => Ok((owner, checks)),
        _ => Err(out),
    }
}

// spec: canon-kit/SPEC.md §The enforcement catalog — each member read against the scan root: a
// member naming no file, an empty member and a shared owner are exit 2, the rest exit 3
pub fn read_all(root: &Path, members: &[String]) -> Result<Vec<Catalog>, Fault> {
    let mut out: Vec<Catalog> = Vec::new();
    for (k, m) in members.iter().enumerate() {
        if m.is_empty() {
            return Err(Fault::refused(format!("{}[{}] is empty: name a catalog's path, or drop the member", KNOB, k)));
        }
        let raw = crate::exit::read_configured(root.join(m), "enforcement catalog")?;
        let (owner, checks) = parse(&raw).map_err(|all| {
            let lines: Vec<String> = all.iter().map(|b| format!("  {}: {}", b.rule, b.what)).collect();
            Fault::input(format!(
                "the enforcement catalog {} breaks the contract (canon-kit/SPEC.md §The enforcement catalog):\n{}",
                m,
                lines.join("\n")
            ))
        })?;
        if let Some(prior) = out.iter().find(|c| c.owner == owner) {
            return Err(Fault::refused(format!(
                "the enforcement catalogs {} and {} both carry owner '{}': one catalog per owner",
                prior.path, m, owner
            )));
        }
        out.push(Catalog { path: m.clone(), owner, checks });
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) fn parsed(text_of: &str) -> Vec<Check> {
    parse(text_of).unwrap_or_else(|b| panic!("the catalog breaks {:?}", b)).1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emit::test_shard_plan::rules::{contract_file, contract_json, failures};
    use crate::exit::Kind;

    const C: &str = "enforcement-catalog";

    // spec: canon-kit/SPEC.md §The enforcement catalog — each malformed file, the rule its name
    // says, and the keyword location the schema fails it at where the schema can state the rule
    const MALFORMED: &[(&str, Option<&str>)] = &[
        ("schema-unknown", Some("/properties/schema/const")),
        ("kind-unknown", Some("/properties/checks/items/$ref/properties/kind/enum")),
        ("mode-unknown", Some("/properties/checks/items/$ref/properties/mode/enum")),
        ("id-repeated", None),
        ("anchor-invalid", None),
        ("field-missing", Some("/properties/checks/items/$ref/required")),
    ];

    fn rules(text_of: &str) -> Vec<&'static str> {
        match parse(text_of) {
            Ok(_) => Vec::new(),
            Err(all) => all.iter().map(|b| b.rule).collect(),
        }
    }

    fn scratch(tag: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("cw-enforcement-catalog-{}.{}", tag, std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("cannot make the scratch tree");
        for (name, body) in files {
            std::fs::write(dir.join(name), body).expect("cannot write a scratch file");
        }
        dir
    }

    fn owned(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    // spec: canon-kit/SPEC.md §The enforcement catalog — the schema's property names and
    // `required` sets are the fields the reader reads
    #[test]
    fn the_schema_names_the_fields_the_reader_reads() {
        let schema = contract_json(C, "schema.json");
        let both = |s: &Value| -> (Vec<String>, Vec<String>) {
            let mut keys: Vec<String> = s["properties"].as_object().unwrap().keys().cloned().collect();
            keys.sort();
            let mut req: Vec<String> = s["required"].as_array().unwrap().iter().map(|r| r.as_str().unwrap().to_string()).collect();
            req.sort();
            (keys, req)
        };
        assert_eq!(both(&schema), (owned(FIELDS), owned(FIELDS)), "the catalog's fields");
        assert_eq!(both(&schema["$defs"]["check"]), (owned(CHECK_FIELDS), owned(CHECK_FIELDS)), "a check's fields");
        let set = |v: &Value| -> Vec<String> { v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect() };
        assert_eq!(schema["properties"]["schema"]["const"], SCHEMA);
        assert_eq!(set(&schema["$defs"]["check"]["properties"]["kind"]["enum"]), owned(KINDS));
        assert_eq!(set(&schema["$defs"]["check"]["properties"]["mode"]["enum"]), owned(MODES));
    }

    // spec: canon-kit/SPEC.md §The enforcement catalog — the golden reads clean, holding every kind
    // and every mode and a check with no anchor, and each malformed file is refused naming its rule
    #[test]
    fn the_golden_reads_clean_and_each_malformed_file_breaks_its_own_rule() {
        let golden = contract_json(C, "catalog.json");
        let kinds: Vec<&str> = golden["checks"].as_array().unwrap().iter().map(|c| c["kind"].as_str().unwrap()).collect();
        let modes: Vec<&str> = golden["checks"].as_array().unwrap().iter().map(|c| c["mode"].as_str().unwrap()).collect();
        assert!(KINDS.iter().all(|k| kinds.contains(k)) && MODES.iter().all(|m| modes.contains(m)));
        let checks = parsed(&contract_file(C, "catalog.json"));
        assert!(checks.iter().any(|c| c.anchors.is_empty()));
        assert_eq!(checks.iter().filter(|c| !c.live).count(), 1);
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/contracts").join(C).join("v1");
        assert!(read_all(&dir, &owned(&["catalog.json"])).is_ok());
        for (name, _) in MALFORMED {
            let member = format!("malformed/{}.json", name);
            assert_eq!(rules(&contract_file(C, &member)), vec![*name], "{}", member);
            let e = read_all(&dir, std::slice::from_ref(&member)).err().expect("a malformed catalog is refused");
            assert_eq!(e.kind, Kind::Input, "{}", member);
            assert!(e.message.contains(&member) && e.message.contains(&format!("  {}: ", name)), "{}", e.message);
        }
    }

    // spec: canon-kit/SPEC.md §The enforcement catalog — the schema-rules reader keeps the golden
    // and fails each malformed file at exactly its rule, the repeated id and the anchor excepted
    #[test]
    fn the_schema_fails_each_malformed_file_at_its_own_rule_alone() {
        let schema = contract_json(C, "schema.json");
        assert_eq!(failures(&schema, &contract_json(C, "catalog.json")), Vec::<String>::new());
        for (name, at) in MALFORMED {
            let want: Vec<String> = at.iter().map(|s| s.to_string()).collect();
            assert_eq!(failures(&schema, &contract_json(C, &format!("malformed/{}.json", name))), want, "malformed/{}.json", name);
        }
    }

    // spec: canon-kit/SPEC.md §The enforcement catalog — the shape rules beyond the malformed set:
    // a wrong type, an empty required string, a schema naming another contract, and no JSON
    #[test]
    fn a_wrong_type_an_empty_string_or_another_contract_is_refused() {
        let doc = |checks: &str| format!("{{\"schema\":\"enforcement-catalog/v1\",\"owner\":\"o\",\"checks\":{}}}", checks);
        let one = |extra: &str| doc(&format!("[{{\"id\":\"a\",\"kind\":\"hook\",\"mode\":\"advise\",\"enforces\":\"e\",\"trigger\":\"t\",\"source\":\"s\",\"anchors\":[]{}}}]", extra));
        assert_eq!(rules(&one("")), Vec::<&str>::new());
        assert_eq!(rules(&one(",\"extra\":1")), Vec::<&str>::new());
        assert_eq!(rules(&doc("[]")), Vec::<&str>::new());
        assert_eq!(rules(&doc("{}")), vec!["field-type"]);
        assert_eq!(rules(&doc("[1]")), vec!["field-type"]);
        assert_eq!(rules(&one("").replace("\"anchors\":[]", "\"anchors\":[3]")), vec!["field-type"]);
        assert_eq!(rules(&one("").replace("\"source\":\"s\"", "\"source\":\"\"")), vec!["string-empty"]);
        assert_eq!(rules(&one("").replace("\"owner\":\"o\"", "\"owner\":\"\"")), vec!["string-empty"]);
        assert_eq!(rules(&one("").replace("enforcement-catalog/v1", "shard-result/v1")), vec!["schema-unknown"]);
        assert_eq!(rules("[]"), vec!["field-type"]);
        assert_eq!(rules("{"), vec!["not-json"]);
    }

    // spec: canon-kit/SPEC.md §The enforcement catalog — a member naming no file, an empty member
    // and a shared owner are exit 2; a catalog breaking a rule is exit 3, naming catalog and rule
    #[test]
    fn the_exit_class_splits_on_the_member_and_the_document() {
        let good = contract_file(C, "catalog.json");
        let dir = scratch("exits", &[("a.json", &good), ("b.json", &good), ("bad.json", "{")]);
        let kind = |m: &[&str]| read_all(&dir, &owned(m)).err().map(|e| e.kind);
        assert!(read_all(&dir, &owned(&["a.json"])).is_ok());
        assert_eq!(kind(&["missing.json"]), Some(Kind::Refused));
        assert_eq!(kind(&["a.json", ""]), Some(Kind::Refused));
        let shared = read_all(&dir, &owned(&["a.json", "b.json"])).err().expect("a shared owner is refused");
        assert_eq!(shared.kind, Kind::Refused);
        assert!(shared.message.contains("a.json and b.json"), "{}", shared.message);
        let bad = read_all(&dir, &owned(&["bad.json"])).err().expect("no JSON is refused");
        assert_eq!(bad.kind, Kind::Input);
        assert!(bad.message.contains("bad.json") && bad.message.contains("not-json"), "{}", bad.message);
        std::fs::remove_dir_all(&dir).ok();
    }
}
