// spec: installer/SPEC.md §The release body — the record grammar's one writer and one reader, which
// the emitter arm and `check-release-body` both call, so the two cannot hold two dialects
pub const SCHEMA: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub install: String,
    pub change: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub sha256: String,
    pub size: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub version: String,
    pub commit: String,
    pub published: String,
    pub items: Vec<Item>,
    pub assets: Vec<Asset>,
    pub note: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reading {
    NoRecord,
    Record(Record),
    Refused(Vec<(usize, String)>),
}

// spec: installer/SPEC.md §The release body — a byte outside 0x21..0x7E, and `%` itself, is
// `%XX` in uppercase; nothing else is escaped, so every value has one spelling
pub fn encode(value: &str) -> String {
    let mut out = String::new();
    for b in value.bytes() {
        if (0x21..=0x7e).contains(&b) && b != b'%' {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn line(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(k, v)| format!("{}: {}", k, encode(v))).collect::<Vec<_>>().join(" ")
}

pub fn write(r: &Record) -> String {
    let schema = SCHEMA.to_string();
    let mut out = vec![
        line(&[("release-body", &schema)]),
        line(&[("version", &r.version)]),
        line(&[("commit", &r.commit)]),
        line(&[("published", &r.published)]),
    ];
    for i in &r.items {
        out.push(line(&[("item", &i.id), ("install", &i.install), ("change", &i.change)]));
    }
    for a in &r.assets {
        out.push(line(&[("asset", &a.name), ("sha256", &a.sha256), ("size", &a.size)]));
    }
    if let Some(n) = &r.note {
        out.push(line(&[("note", n)]));
    }
    format!("{}\n", out.join("\n"))
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

// spec: installer/SPEC.md §The release body — rule 6: a value is a non-empty run of 0x21..0x7E,
// `%XX` decoded in either case, and the decoded bytes UTF-8
fn decode(raw: &[u8]) -> Result<String, String> {
    if raw.is_empty() {
        return Err("a pair carries an empty value".to_string());
    }
    if let Some(b) = raw.iter().find(|b| !(0x21..=0x7e).contains(*b)) {
        return Err(format!("a value carries the unescaped byte 0x{:02X}", b));
    }
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' {
            match (raw.get(i + 1).and_then(|b| hex_val(*b)), raw.get(i + 2).and_then(|b| hex_val(*b))) {
                (Some(h), Some(l)) => out.push(h * 16 + l),
                _ => return Err("a value carries a malformed '%' escape".to_string()),
            }
            i += 3;
        } else {
            out.push(raw[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| "a decoded value is not UTF-8".to_string())
}

fn is_key(k: &[u8]) -> bool {
    !k.is_empty() && k[0].is_ascii_lowercase() && k.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

fn first_key(l: &[u8]) -> Option<&[u8]> {
    let tok = l.split(|b| *b == b' ').next()?;
    let k = tok.strip_suffix(b":")?;
    is_key(k).then_some(k)
}

// spec: installer/SPEC.md §The release body — a line is pairs joined by one space, a pair a key, a
// colon, one space and a value
fn pairs(l: &[u8]) -> Result<Vec<(String, String)>, String> {
    let toks: Vec<&[u8]> = l.split(|b| *b == b' ').collect();
    if toks.len() % 2 != 0 || toks.iter().any(|t| t.is_empty()) {
        return Err("the line is not a run of 'key: value' pairs joined by single spaces".to_string());
    }
    let mut out = Vec::new();
    for kv in toks.chunks(2) {
        let k = match kv[0].strip_suffix(b":") {
            Some(k) if is_key(k) => k,
            _ => return Err(format!("'{}' is not a key and its colon", String::from_utf8_lossy(kv[0]))),
        };
        out.push((String::from_utf8_lossy(k).into_owned(), decode(kv[1])?));
    }
    Ok(out)
}

const KINDS: [(&str, &[&str]); 7] = [
    ("release-body", &["release-body"]),
    ("version", &["version"]),
    ("commit", &["commit"]),
    ("published", &["published"]),
    ("item", &["item", "install", "change"]),
    ("asset", &["asset", "sha256", "size"]),
    ("note", &["note"]),
];

fn is_hex(v: &str, lens: &[usize]) -> bool {
    lens.contains(&v.len()) && v.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_decimal(v: &str) -> bool {
    !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()) && (v == "0" || !v.starts_with('0'))
}

pub fn is_url(v: &str) -> bool {
    let Some((scheme, rest)) = v.split_once("://") else {
        return false;
    };
    let s = scheme.as_bytes();
    !s.is_empty()
        && s[0].is_ascii_alphabetic()
        && s.iter().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
        && !rest.is_empty()
}

fn is_repo_path(v: &str) -> bool {
    // path-dialect-exempt: a record value naming a file at the tagged commit in its repository, never a location on this host
    !v.starts_with('/') && !v.contains('\\') && !v.split('/').any(|seg| seg == "..")
}

// spec: lifecycle-kit/SPEC.md §The audit roster — the one reader of the UTC instant form, which a
// roster's `last:` time and a peer request's `filed:` share with this record's `published`
pub(crate) fn instant_epoch(v: &str) -> Option<i64> {
    is_instant(v).then(|| crate::emit::kpi::date_epoch(v)).flatten()
}

pub(crate) fn is_instant(v: &str) -> bool {
    let b = v.as_bytes();
    let shape = b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        });
    if !shape {
        return false;
    }
    let n = |r: std::ops::Range<usize>| v[r].parse::<u32>().unwrap_or(u32::MAX);
    let (y, m, d) = (n(0..4), n(5..7), n(8..10));
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&d) && n(11..13) < 24 && n(14..16) < 60 && n(17..19) < 60
}

// spec: installer/SPEC.md §The release body — each fixed pair's value grammar, on the decoded value
fn value_fault(key: &str, v: &str) -> Option<&'static str> {
    let ok = match key {
        "commit" => is_hex(v, &[40, 64]),
        "published" => is_instant(v),
        "install" => is_url(v) || is_repo_path(v),
        "change" => v == "additive" || v == "migrate",
        "asset" => !v.contains('/'),
        "sha256" => is_hex(v, &[64]),
        "size" => is_decimal(v),
        "note" => is_url(v),
        _ => true,
    };
    if ok {
        return None;
    }
    Some(match key {
        "commit" => "is not 40 or 64 lowercase hexadecimal digits",
        "published" => "is not a valid UTC instant YYYY-MM-DDTHH:MM:SSZ",
        "install" => "is neither a URL nor a repository-relative path",
        "change" => "is neither 'additive' nor 'migrate'",
        "asset" => "carries a '/', and an asset name is flat",
        "sha256" => "is not 64 lowercase hexadecimal digits",
        "size" => "is not a decimal byte count without a leading zero",
        _ => "is not a URL",
    })
}

fn strip_cr(l: &[u8]) -> &[u8] {
    l.strip_suffix(b"\r").unwrap_or(l)
}

fn is_blank(l: &[u8]) -> bool {
    l.iter().all(|b| *b == b' ' || *b == b'\t')
}

// spec: installer/SPEC.md §The release body — the reader rules in their order; any violation
// refuses the whole record, and every violation found is returned with its 1-based line
pub fn read(body: &[u8]) -> Reading {
    let mut lines: Vec<&[u8]> = body.split(|b| *b == b'\n').map(strip_cr).collect();
    if body.ends_with(b"\n") {
        lines.pop();
    }
    let Some(first) = lines.first() else {
        return Reading::NoRecord;
    };
    if first_key(first) != Some(b"release-body".as_slice()) {
        return Reading::NoRecord;
    }
    let mut bad: Vec<(usize, String)> = Vec::new();
    match pairs(first) {
        Err(e) => return Reading::Refused(vec![(1, e)]),
        Ok(p) => {
            let v = &p[0].1;
            if !is_decimal(v) || v == "0" {
                return Reading::Refused(vec![(1, format!("schema '{}' is not a decimal integer without a leading zero", v))]);
            }
            if v.parse::<u32>().ok() != Some(SCHEMA) {
                return Reading::Refused(vec![(1, format!("schema {} is not one this reader implements ({})", v, SCHEMA))]);
            }
            if p.iter().skip(1).any(|(k, _)| k == "release-body") {
                bad.push((1, "the release-body line repeats its fixed pair 'release-body'".to_string()));
            }
        }
    }
    let mut version = None;
    let mut commit = None;
    let mut published = None;
    let mut note = None;
    let mut items = Vec::new();
    let mut assets: Vec<Asset> = Vec::new();
    let mut rank = 0usize;
    let mut seen = [false; 7];
    for (i, l) in lines.iter().enumerate().skip(1) {
        let n = i + 1;
        if is_blank(l) {
            continue;
        }
        let Some(key) = first_key(l) else {
            bad.push((n, "the line is not a run of 'key: value' pairs".to_string()));
            continue;
        };
        let key = String::from_utf8_lossy(key).into_owned();
        let Some(kind_rank) = KINDS.iter().position(|(k, _)| *k == key) else {
            continue;
        };
        seen[kind_rank] = true;
        let fixed = KINDS[kind_rank].1;
        let p = match pairs(l) {
            Ok(p) => p,
            Err(e) => {
                bad.push((n, e));
                continue;
            }
        };
        let mut fault = false;
        for (j, f) in fixed.iter().enumerate() {
            match p.get(j) {
                Some((k, v)) if k == f => {
                    if let Some(why) = value_fault(f, v) {
                        bad.push((n, format!("'{}' value '{}' {}", f, encode(v), why)));
                        fault = true;
                    }
                }
                _ => {
                    bad.push((n, format!("the {} line lacks its fixed pair '{}' in place", key, f)));
                    fault = true;
                }
            }
        }
        if let Some((k, _)) = p.iter().skip(fixed.len()).find(|(k, _)| fixed.contains(&k.as_str())) {
            bad.push((n, format!("the {} line repeats its fixed pair '{}'", key, k)));
            fault = true;
        }
        let singleton = !matches!(key.as_str(), "item" | "asset");
        if kind_rank < rank || (kind_rank == rank && singleton) || kind_rank == 0 {
            let why = if kind_rank == rank || kind_rank == 0 { "occurs more than once" } else { "is out of order" };
            bad.push((n, format!("the {} line {} (header, version, commit, published, items, assets, note)", key, why)));
            continue;
        }
        rank = kind_rank;
        if fault {
            continue;
        }
        let v = |j: usize| p[j].1.clone();
        match key.as_str() {
            "version" => version = Some(v(0)),
            "commit" => commit = Some(v(0)),
            "published" => published = Some(v(0)),
            "item" => items.push(Item { id: v(0), install: v(1), change: v(2) }),
            "asset" => {
                if assets.iter().any(|a| a.name == p[0].1) {
                    bad.push((n, format!("asset '{}' repeats an earlier asset name", encode(&p[0].1))));
                    continue;
                }
                assets.push(Asset { name: v(0), sha256: v(1), size: v(2) });
            }
            _ => note = Some(v(0)),
        }
    }
    for (r, (k, _)) in KINDS.iter().enumerate().take(4).skip(1) {
        if !seen[r] {
            bad.push((lines.len(), format!("the record carries no {} line, which it needs exactly once", k)));
        }
    }
    if !bad.is_empty() {
        bad.sort_by_key(|(n, _)| *n);
        return Reading::Refused(bad);
    }
    Reading::Record(Record {
        version: version.unwrap_or_default(),
        commit: commit.unwrap_or_default(),
        published: published.unwrap_or_default(),
        items,
        assets,
        note,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const C40: &str = "0123456789abcdef0123456789abcdef01234567";

    fn record() -> Record {
        Record {
            version: "v1.2.0".to_string(),
            commit: C40.to_string(),
            published: "2026-11-29T12:00:00Z".to_string(),
            items: vec![
                Item { id: "check-x".to_string(), install: "https://e.test/n#gates".to_string(), change: "migrate".to_string() },
                Item { id: "a surface ü".to_string(), install: "docs/n.md".to_string(), change: "additive".to_string() },
            ],
            assets: vec![Asset { name: "a-1.2.0.tgz".to_string(), sha256: "a".repeat(64), size: "0".to_string() }],
            note: Some("https://e.test/n".to_string()),
        }
    }

    fn refused(body: &str) -> Vec<(usize, String)> {
        match read(body.as_bytes()) {
            Reading::Refused(v) => v,
            other => panic!("{:?} was not refused", other),
        }
    }

    fn head(rest: &str) -> String {
        format!("release-body: 1\nversion: v1\ncommit: {}\npublished: 2026-01-01T00:00:00Z\n{}", C40, rest)
    }

    #[test]
    fn the_writer_escapes_its_set_and_nothing_else() {
        assert_eq!(encode("a b"), "a%20b");
        assert_eq!(encode("ü"), "%C3%BC");
        assert_eq!(encode("100%"), "100%25");
        assert_eq!(encode("https://x.test/p#f:g"), "https://x.test/p#f:g");
    }

    #[test]
    fn a_written_record_reads_back_whole() {
        let r = record();
        let text = write(&r);
        assert!(!text.contains("\n\n"));
        assert_eq!(read(text.as_bytes()), Reading::Record(r));
    }

    #[test]
    fn rule_1_a_crlf_body_reads_as_its_lf_twin() {
        let text = write(&record()).replace('\n', "\r\n");
        assert_eq!(read(text.as_bytes()), Reading::Record(record()));
    }

    #[test]
    fn rule_2_a_prose_or_blank_first_line_carries_no_record() {
        assert_eq!(read(b"Full release note:\n\nhttps://x.test/\n"), Reading::NoRecord);
        assert_eq!(read(b"\nrelease-body: 1\n"), Reading::NoRecord);
        assert_eq!(read(b""), Reading::NoRecord);
    }

    #[test]
    fn rule_3_an_unknown_or_malformed_schema_is_refused() {
        assert!(refused("release-body: 2\n")[0].1.contains("not one this reader implements"));
        assert!(refused("release-body: 01\n")[0].1.contains("leading zero"));
        assert!(refused("release-body: x\n")[0].1.contains("leading zero"));
    }

    #[test]
    fn rules_4_5_and_7_blank_lines_unknown_kinds_and_trailing_pairs_are_ignored() {
        let body = head("\nfuture: x y: z\nitem: a install: p change: additive extra: 1\nnote: https://x.test/\n");
        match read(body.as_bytes()) {
            Reading::Record(r) => assert_eq!(r.items.len(), 1),
            other => panic!("{:?}", other),
        }
    }

    #[test]
    fn rule_6_a_line_that_is_not_pairs_is_refused() {
        assert!(refused(&head("item: a  install: p change: additive\n"))[0].1.contains("not a run"));
        assert!(refused(&head("item: a%2 install: p change: additive\n"))[0].1.contains("malformed '%'"));
        assert!(refused(&head("item: %FF install: p change: additive\n"))[0].1.contains("not UTF-8"));
        assert!(refused(&head("just prose\n"))[0].1.contains("not a run"));
    }

    #[test]
    fn rule_7_a_missing_malformed_or_repeated_fixed_pair_is_refused() {
        assert!(refused(&head("item: a change: additive\n"))[0].1.contains("lacks its fixed pair 'install'"));
        assert!(refused(&head("item: a install: p change: maybe\n"))[0].1.contains("neither 'additive'"));
        assert!(refused(&head("item: a install: p change: additive item: b\n"))[0].1.contains("repeats its fixed pair"));
        assert!(refused(&head("item: a install: /abs change: additive\n"))[0].1.contains("repository-relative"));
        assert!(refused(&head("item: a install: x/../y change: additive\n"))[0].1.contains("repository-relative"));
        assert!(refused(&head("asset: a/b sha256: x size: 1\n")).len() >= 2);
        assert!(refused(&head("asset: a sha256: x size: 01\n")).len() == 2);
    }

    #[test]
    fn a_size_past_any_integer_is_carried_as_written() {
        let big = "184467440737095516160000";
        match read(head(&format!("asset: a sha256: {} size: {}\n", "a".repeat(64), big)).as_bytes()) {
            Reading::Record(r) => assert_eq!(r.assets[0].size, big),
            other => panic!("{:?}", other),
        }
    }

    #[test]
    fn the_commit_takes_40_or_64_digits_and_nothing_between() {
        let with = |c: &str| format!("release-body: 1\nversion: v1\ncommit: {}\npublished: 2026-01-01T00:00:00Z\n", c);
        assert!(matches!(read(with(&"a".repeat(64)).as_bytes()), Reading::Record(_)));
        for n in [39, 41, 63, 65] {
            assert!(refused(&with(&"a".repeat(n)))[0].1.contains("40 or 64"), "{}", n);
        }
        assert!(refused(&with(&"A".repeat(40)))[0].1.contains("40 or 64"));
    }

    #[test]
    fn the_instant_is_a_valid_calendar_date_and_time() {
        assert!(is_instant("2024-02-29T23:59:59Z"));
        assert!(!is_instant("2023-02-29T00:00:00Z"));
        assert!(!is_instant("2026-13-01T00:00:00Z"));
        assert!(!is_instant("2026-01-01T24:00:00Z"));
        assert!(!is_instant("2026-01-01 00:00:00Z"));
    }

    #[test]
    fn rule_8_order_cardinality_and_a_repeated_asset_are_refused() {
        let asset = format!("asset: a sha256: {} size: 1\n", "a".repeat(64));
        let v = refused(&head(&format!("{}item: a install: p change: additive\n", asset)));
        assert!(v[0].1.contains("out of order"), "{:?}", v);
        assert!(refused(&head(&format!("{0}{0}", asset)))[0].1.contains("repeats an earlier asset"));
        assert!(refused(&head("note: https://x.test/\nnote: https://x.test/\n"))[0].1.contains("more than once"));
        assert!(refused(&head("version: v2\n"))[0].1.contains("out of order"));
        assert!(refused(&head("release-body: 1\n"))[0].1.contains("more than once"));
        let v = refused("release-body: 1\ncommit: x\n");
        assert!(v.iter().any(|(_, m)| m.contains("no version line")), "{:?}", v);
        assert!(v.iter().any(|(_, m)| m.contains("no published line")), "{:?}", v);
        assert!(!v.iter().any(|(_, m)| m.contains("no commit line")), "{:?}", v);
    }

    #[test]
    fn an_item_id_may_repeat_and_a_url_needs_a_scheme_and_more() {
        let body = head("item: a install: p change: additive\nitem: a install: q change: migrate\n");
        assert!(matches!(read(body.as_bytes()), Reading::Record(_)));
        assert!(is_url("git+ssh://h/x"));
        assert!(!is_url("https://"));
        assert!(!is_url("1x://h"));
        assert!(!is_url("no-scheme"));
    }
}
