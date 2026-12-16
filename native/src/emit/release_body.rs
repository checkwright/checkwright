// spec: installer/SPEC.md §The release body — this repository's producer: the record derived from
// the tag, the release note and the packed assets, checked by its own reader before it prints
use crate::declaration::{self, SectionVerdict};
use crate::emit::release_table;
use crate::exit::Fault;
use crate::gates::{release_assets, release_bump};
use crate::release_body::{self as rb, Asset, Item, Reading, Record};
use crate::release_sections as rs;
use crate::{hook, proc, programs, spec, walk};
use std::path::Path;

pub const USAGE: &str = "usage: --emit release-body --tag <tag> --note <file> --note-url <url> --dist <dir>";
const OPERANDS: [&str; 4] = ["--tag", "--note", "--note-url", "--dist"];
const SIDECAR: &str = ".sha256";

fn operands(args: &[String]) -> Result<[String; 4], Fault> {
    let mut got: [Option<String>; 4] = Default::default();
    let mut i = 0;
    while i < args.len() {
        let Some(slot) = OPERANDS.iter().position(|o| *o == args[i]) else {
            return Err(Fault::usage(format!("unknown operand '{}'\n{}", args[i], USAGE)));
        };
        let Some(v) = args.get(i + 1) else {
            return Err(Fault::usage(format!("{} takes a value\n{}", OPERANDS[slot], USAGE)));
        };
        if got[slot].replace(v.clone()).is_some() {
            return Err(Fault::usage(format!("{} is given twice\n{}", OPERANDS[slot], USAGE)));
        }
        i += 2;
    }
    let missing: Vec<&str> = OPERANDS.iter().zip(&got).filter(|(_, g)| g.is_none()).map(|(o, _)| *o).collect();
    if !missing.is_empty() {
        return Err(Fault::usage(format!("missing {}\n{}", missing.join(", "), USAGE)));
    }
    Ok(got.map(Option::unwrap_or_default))
}

fn git_line(args: &[&str]) -> Option<String> {
    let done = proc::run(&programs::GIT, args).ok()?;
    let out = String::from_utf8_lossy(done.stdout()?).trim().to_string();
    (!out.is_empty()).then_some(out)
}

// spec: installer/SPEC.md §The release body — `commit` and `published` both read through
// `refs/tags/<tag>`, so a `--tag` naming no tag resolves to no commit
fn tag_facts(repo: &str, tag: &str) -> Result<(String, String), Fault> {
    let tag_ref = format!("refs/tags/{}", tag);
    let commit = git_line(&["-C", repo, "rev-parse", "--verify", "--quiet", &format!("{}^{{commit}}", tag_ref)])
        .ok_or_else(|| Fault::refused(format!("--tag '{}' resolves to no commit", tag)))?;
    if !(commit.len() == 40 || commit.len() == 64) || !commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err(Fault::input(format!("the commit '{}' is neither 40 nor 64 lowercase hexadecimal digits", commit)));
    }
    let epoch = git_line(&["-C", repo, "for-each-ref", "--format=%(creatordate:unix)", &tag_ref])
        .and_then(|e| e.parse::<i64>().ok())
        .ok_or_else(|| Fault::refused(format!("--tag '{}' carries no creation date", tag)))?;
    Ok((commit, hook::utc_stamp(epoch)))
}

// spec: installer/SPEC.md §The release body — one item per bullet of each declaration-bearing
// section, in roster then bullet order, read through the holder the releases table reads
fn items(note: &str, text: &str, url: &str, roster: &[rs::Section]) -> Result<Vec<Item>, Fault> {
    let mut out = Vec::new();
    for s in roster {
        let Some(rule) = s.role.token_rule() else {
            continue;
        };
        let names = s.names();
        match declaration::section_tokens(text, &names, rule) {
            SectionVerdict::Absent | SectionVerdict::ExplicitNone => continue,
            SectionVerdict::Unparsed(bad) => {
                return Err(Fault::input(format!(
                    "{}: section '{}' does not parse under its token rule: {}",
                    note,
                    s.heading,
                    bad.join(" | ")
                )))
            }
            SectionVerdict::Tokens(_) => {}
        }
        let heading = declaration::section_heading(text, &names).unwrap_or(&s.heading);
        let install = format!("{}#{}", url, spec::anchor_slug(heading));
        for b in declaration::section_bullets(text, &names).unwrap_or_default() {
            let Some(id) = declaration::bullet_token(b, rule) else {
                continue;
            };
            out.push(Item {
                id: id.replace('`', ""),
                install: install.clone(),
                change: if release_table::bullet_needs_action(s.role, b) { "migrate" } else { "additive" }.to_string(),
            });
        }
    }
    Ok(out)
}

// spec: installer/SPEC.md §The release body — every non-sidecar file in the directory, by name,
// its digest copied from its sidecar and never recomputed
fn assets(dist: &str) -> Result<Vec<Asset>, Fault> {
    if let Err(e) = std::fs::metadata(dist) {
        if crate::exit::names_nothing(&e) {
            return Err(Fault::refused(format!("--dist names nothing: {}", dist)));
        }
    }
    let mut entries = walk::list_dir(Path::new(dist)).map_err(Fault::input)?;
    entries.sort();
    let base = dist.trim_end_matches('/');
    let mut out = Vec::new();
    for (name, is_dir) in &entries {
        if *is_dir || name.ends_with(SIDECAR) {
            continue;
        }
        let path = format!("{}/{}", base, name);
        let sidecar = format!("{}{}", path, SIDECAR);
        let text = std::fs::read_to_string(&sidecar)
            .map_err(|e| Fault::input(format!("cannot read the sidecar {}: {}", sidecar, e)))?;
        let sha256 = match release_assets::sidecar_line(&text) {
            Some((hex, n)) if n == name => hex.to_string(),
            _ => {
                return Err(Fault::input(format!(
                    "the sidecar {} is not one '<64 lowercase hex>  {}' line",
                    sidecar, name
                )))
            }
        };
        let size = std::fs::metadata(&path)
            .map_err(|e| Fault::input(format!("cannot read {}: {}", path, e)))?
            .len()
            .to_string();
        out.push(Asset { name: name.clone(), sha256, size });
    }
    if out.is_empty() {
        return Err(Fault::input(format!("--dist {} holds no asset", dist)));
    }
    Ok(out)
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let [tag, note, url, dist] = operands(args)?;
    produce(".", &tag, &note, &url, &dist)
}

fn produce(repo: &str, tag: &str, note: &str, url: &str, dist: &str) -> Result<String, Fault> {
    let roster = rs::roster().map_err(Fault::refused)?;
    let text = release_bump::read_text(note).map_err(|m| Fault::reading(note, m))?;
    let release = release_bump::front_matter_release(&text).unwrap_or_default();
    if release != tag {
        return Err(Fault::input(format!("{}: its release: key is '{}', not --tag '{}'", note, release, tag)));
    }
    let (commit, published) = tag_facts(repo, tag)?;
    let record = Record {
        version: tag.to_string(),
        commit,
        published,
        items: items(note, &text, url, &roster)?,
        assets: assets(dist)?,
        note: Some(url.to_string()),
    };
    let body = rb::write(&record);
    match rb::read(body.as_bytes()) {
        Reading::Record(_) => Ok(body),
        Reading::NoRecord => Err(Fault::input("the record written reads as carrying no record")),
        Reading::Refused(v) => Err(Fault::input(format!(
            "the record written is refused by its own reader: {}",
            v.iter().map(|(n, m)| format!("line {}: {}", n, m)).collect::<Vec<_>>().join("; ")
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn a_malformed_argv_refuses_with_the_usage() {
        let _knobs = crate::knobenv::lock();
        let full = ["--tag", "v1", "--note", "n", "--note-url", "u", "--dist", "d"];
        for args in [&full[..6], &["--tag", "v1", "--tag", "v2"][..], &["--bogus", "x"][..], &["--tag"][..]] {
            let fault = emit(&s(args)).expect_err("a malformed argv must refuse");
            assert_eq!(fault.status(), crate::exit::USAGE, "{:?}", args);
            assert!(fault.message.ends_with(USAGE), "{:?}", fault.message);
        }
    }

    fn roster() -> Vec<rs::Section> {
        rs::parse(
            &s(&["brief: In brief", "gates: New and tightened gates", "knobs: Knob changes", "behavior: Behavior changes"]),
            &s(&["gates: Old gates"]),
        )
        .expect("roster refused")
    }

    #[test]
    fn items_run_in_roster_then_bullet_order_with_the_change_rule_per_role() {
        let note = "---\nrelease: v1\n---\n\n## In brief\n\n- **ignored**\n\n## Knob changes\n\n- `K_OLD` → `K_NEW`\n- `K_ADD` — new.\n\n## Old gates\n\n- `check-a` — new.\n  - `check-b` — nested.\n\n## Behavior changes\n\nNone.\n";
        let got = items("n.md", note, "https://e.test/n", &roster()).expect("refused");
        let flat: Vec<(String, String, String)> = got.into_iter().map(|i| (i.id, i.install, i.change)).collect();
        assert_eq!(
            flat,
            vec![
                ("check-a".into(), "https://e.test/n#old-gates".into(), "migrate".into()),
                ("check-b".into(), "https://e.test/n#old-gates".into(), "migrate".into()),
                ("K_OLD".into(), "https://e.test/n#knob-changes".into(), "migrate".into()),
                ("K_ADD".into(), "https://e.test/n#knob-changes".into(), "additive".into()),
            ]
        );
        let bad = "## Knob changes\n\n- **`K`** bold\n";
        assert_eq!(items("n.md", bad, "u", &roster()).unwrap_err().status(), crate::exit::INPUT);
        let behavior = "## Behavior changes\n\n- **`kit/bin/t.sh`** refuses a pair.\n";
        let got = items("n.md", behavior, "u", &roster()).expect("refused");
        assert_eq!((got[0].id.as_str(), got[0].change.as_str()), ("kit/bin/t.sh", "additive"));
    }

    #[test]
    fn a_dropped_platform_and_an_added_one_are_classed_apart() {
        let roster = rs::parse(&s(&["platforms: Platforms"]), &[]).expect("roster refused");
        let note = "## Platforms\n\n- `new-1` — added: Minimum v1, Status joined\n- `old-1` — removed (was Minimum v1, Status joined)\n";
        let got = items("n.md", note, "u", &roster).expect("refused");
        let flat: Vec<(&str, &str)> = got.iter().map(|i| (i.id.as_str(), i.change.as_str())).collect();
        assert_eq!(flat, vec![("new-1", "additive"), ("old-1", "migrate")]);
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let root = proc::temp_base().unwrap().join(format!("release-body-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn assets_are_sorted_and_each_digest_is_its_sidecar_s() {
        let d = scratch("assets");
        let hex = "b".repeat(64);
        for n in ["z.tgz", "a.tar.gz"] {
            fs::write(d.join(n), "12345").unwrap();
            fs::write(d.join(format!("{}.sha256", n)), format!("{}  {}\n", hex, n)).unwrap();
        }
        let dist = d.display().to_string();
        let got = assets(&dist).expect("refused");
        assert_eq!(got.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), vec!["a.tar.gz", "z.tgz"]);
        assert_eq!((got[0].sha256.as_str(), got[0].size.as_str()), (hex.as_str(), "5"));
        fs::write(d.join("z.tgz.sha256"), format!("{}  other\n", hex)).unwrap();
        assert_eq!(assets(&dist).unwrap_err().status(), crate::exit::INPUT);
        fs::remove_file(d.join("z.tgz.sha256")).unwrap();
        assert_eq!(assets(&dist).unwrap_err().status(), crate::exit::INPUT);
        let empty = scratch("assets-empty");
        assert!(assets(&empty.display().to_string()).unwrap_err().message.contains("holds no asset"));
        assert_eq!(assets("/nonexistent-release-body-dist").unwrap_err().status(), crate::exit::REFUSED);
        fs::write(empty.join("plain"), "x").unwrap();
        assert_eq!(assets(&walk::child(&empty, "plain/under").display().to_string()).unwrap_err().status(), crate::exit::REFUSED);
        assert_eq!(assets(&walk::child(&empty, "plain").display().to_string()).unwrap_err().status(), crate::exit::INPUT);
        let _ = fs::remove_dir_all(&d);
        let _ = fs::remove_dir_all(&empty);
    }

    fn git(dir: &Path, args: &[&str]) {
        let mut full = vec!["-C", dir.to_str().unwrap()];
        full.extend_from_slice(args);
        let done = proc::run(&programs::GIT, &full).expect("git did not run");
        assert!(done.stdout().is_some(), "git {:?}: {:?}", args, done.failure_report());
    }

    #[test]
    fn the_record_from_an_annotated_tag_a_note_and_a_dist() {
        let _knobs = crate::knobenv::lock();
        let d = scratch("repo");
        let repo = d.join("repo");
        fs::create_dir_all(repo.join("dist")).unwrap();
        git(&repo, &["init", "-q"]);
        git(&repo, &["-c", "user.name=t", "-c", "user.email=t@e.test", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", "commit", "-q", "--allow-empty", "-m", "x"]);
        git(
            &repo,
            &["-c", "user.name=t", "-c", "user.email=t@e.test", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", "tag", "-a", "v1.0.0", "-m", "v1.0.0"],
        );
        let note = repo.join("note.md");
        fs::write(
            &note,
            "---\nrelease: v1.0.0\n---\n\n## In brief\n\nx\n\n## New and tightened gates\n\n- `check-a` — new.\n\n## Knob changes\n\nNone.\n",
        )
        .unwrap();
        for n in ["b.tgz", "a.tgz"] {
            fs::write(repo.join("dist").join(n), "xy").unwrap();
            fs::write(repo.join("dist").join(format!("{}.sha256", n)), format!("{}  {}\n", "c".repeat(64), n)).unwrap();
        }
        let r = repo.display().to_string();
        let dist = walk::child(&repo, "dist").display().to_string();
        let run = |tag: &str, note: &str| {
            produce(&r, tag, &walk::child(&repo, note).display().to_string(), "https://e.test/posts/n", &dist)
        };
        let body = run("v1.0.0", "note.md").expect("refused");
        let lines: Vec<&str> = body.lines().collect();
        assert_eq!(lines[0], "release-body: 1");
        assert_eq!(lines[1], "version: v1.0.0");
        assert!(lines[2].starts_with("commit: ") && lines[2].len() == 48, "{}", lines[2]);
        assert!(lines[3].starts_with("published: ") && lines[3].ends_with('Z'), "{}", lines[3]);
        assert_eq!(lines[4], "item: check-a install: https://e.test/posts/n#new-and-tightened-gates change: migrate");
        assert!(lines[5].starts_with("asset: a.tgz sha256: ") && lines[5].ends_with(" size: 2"));
        assert!(lines[6].starts_with("asset: b.tgz "));
        assert_eq!(lines[7], "note: https://e.test/posts/n");
        assert_eq!(lines.len(), 8);
        assert_eq!(run("v9.9.9", "note.md").unwrap_err().status(), crate::exit::INPUT);
        fs::write(&note, "---\nrelease: v9.9.9\n---\n").unwrap();
        assert_eq!(run("v9.9.9", "note.md").unwrap_err().status(), crate::exit::REFUSED);
        assert_eq!(run("v9.9.9", "absent.md").unwrap_err().status(), crate::exit::REFUSED);
        assert_eq!(run("v9.9.9", "dist").unwrap_err().status(), crate::exit::REFUSED);
        let _ = fs::remove_dir_all(&d);
    }
}
