// spec: companion/SPEC.md §The catalog refresh — the lines of the catalog's version update that move
// with a release, printed for a session to file; it posts nothing and opens no connection
use super::support_table::COMPANION_KNOB;
use crate::exit::Fault;
use crate::gates::{release_assets, release_bump};
use crate::{fresh, walk};

pub const USAGE: &str = "usage: --emit catalog-refresh --tag <tag> --sidecar <file>";
const OPERANDS: [&str; 2] = ["--tag", "--sidecar"];
const MANIFEST: &str = "speckit/extension.yml";

// spec: companion/SPEC.md §The catalog refresh — the scalars sit one level under `extension:`, and
// the manifest's other blocks carry a `name:` of their own
fn extension_field(text: &str, key: &str) -> Option<String> {
    fresh::file_lines(text)
        .into_iter()
        .skip_while(|l| l.trim_end() != "extension:")
        .skip(1)
        .take_while(|l| l.trim().is_empty() || l.starts_with(' '))
        .filter_map(|l| l.strip_prefix("  ")?.strip_prefix(key)?.strip_prefix(':').map(str::trim))
        .map(|v| v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(v).to_string())
        .find(|v| !v.is_empty())
}

struct Manifest {
    name: String,
    id: String,
    repository: String,
}

fn manifest(path: &str) -> Result<Manifest, Fault> {
    let text = crate::exit::read_configured(path, "extension manifest")?;
    let field = |key: &str| {
        extension_field(&text, key).ok_or_else(|| Fault::refused(format!("{}: no '{}' under 'extension:'", path, key)))
    };
    Ok(Manifest { name: field("name")?, id: field("id")?, repository: field("repository")? })
}

fn version_of(tag: &str) -> Result<&str, Fault> {
    tag.strip_prefix('v')
        .filter(|v| release_bump::parse_version(v, "--tag").is_ok())
        .ok_or_else(|| Fault::refused(format!("--tag '{}' is not 'v' followed by a release version", tag)))
}

fn digest(sidecar: &str, archive: &str) -> Result<String, Fault> {
    let text = crate::exit::read_configured(sidecar, "sidecar")?;
    match release_assets::sidecar_line(&text) {
        None => Err(Fault::refused(format!("the sidecar {} is not one '<64 lowercase hex>  {}' line", sidecar, archive))),
        Some((_, named)) if named != archive => {
            Err(Fault::refused(format!("the sidecar {} names '{}', not the tag's '{}'", sidecar, named, archive)))
        }
        Some((hex, _)) => Ok(hex.to_string()),
    }
}

fn render(m: &Manifest, tag: &str, version: &str, archive: &str, sha256: &str) -> String {
    let download = format!("{}/releases/download/{}/{}", m.repository, tag, archive);
    let changelog = format!("{}/releases/tag/{}", m.repository, tag);
    [
        format!("[Extension]: Update {} to {}", m.name, version),
        format!("### Version\n\n{}", version),
        format!("### Download URL\n\n{}", download),
        format!("### Changelog URL (optional)\n\n{}", changelog),
        format!("The archive's SHA-256 is `{}`. It matches `{}.sha256` in the release.", sha256, archive),
        format!("specify extension add {} --from {}", m.id, download),
        format!(
            "    \"version\": \"{}\",\n    \"download_url\": \"{}\",\n    \"changelog\": \"{}\",",
            version, download, changelog
        ),
    ]
    .join("\n\n")
        + "\n"
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let [tag, sidecar] = super::named_operands(args, &OPERANDS, USAGE)?;
    produce(&walk::knob_refused(COMPANION_KNOB)?, &tag, &sidecar)
}

fn produce(companion: &str, tag: &str, sidecar: &str) -> Result<String, Fault> {
    let version = version_of(tag)?;
    let m = manifest(&format!("{}/{}", companion.trim_end_matches('/'), MANIFEST))?;
    let archive = format!("checkwright-companion-{}.zip", version);
    let sha256 = digest(sidecar, &archive)?;
    Ok(render(&m, tag, version, &archive, &sha256))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exit::USAGE as USAGE_EXIT;
    use std::fs;

    const YML: &str = "schema_version: \"1.0\"\n\nextension:\n  id: \"demo\"\n  name: \"Demo\"\n  version: \"0.0.0\"\n  repository: \"https://e.test/o/r\"\n\nrequires:\n  tools:\n    - name: \"git\"\n  name: \"other\"\n";

    struct Tree {
        root: std::path::PathBuf,
    }

    impl Tree {
        fn new(name: &str, yml: &str) -> Self {
            let root = crate::proc::temp_base().unwrap().join(format!("catalog-refresh-{}-{}", name, std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(walk::child(&root, "speckit")).unwrap();
            fs::write(walk::child(&root, MANIFEST), yml).unwrap();
            Tree { root }
        }

        fn sidecar(&self, text: &str) -> String {
            let p = walk::child(&self.root, "s.sha256");
            fs::write(&p, text).unwrap();
            p.display().to_string()
        }

        fn run(&self, tag: &str, sidecar: &str) -> Result<String, Fault> {
            produce(&self.root.display().to_string(), tag, sidecar)
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn line(version: &str) -> String {
        format!("{}  checkwright-companion-{}.zip\n", "a".repeat(64), version)
    }

    #[test]
    fn the_moved_lines_are_rendered_for_one_release() {
        let t = Tree::new("render", YML);
        let got = t.run("v1.2.3", &t.sidecar(&line("1.2.3"))).expect("refused");
        let url = "https://e.test/o/r/releases/download/v1.2.3/checkwright-companion-1.2.3.zip";
        let log = "https://e.test/o/r/releases/tag/v1.2.3";
        let want = format!(
            "[Extension]: Update Demo to 1.2.3\n\n### Version\n\n1.2.3\n\n### Download URL\n\n{url}\n\n### Changelog URL (optional)\n\n{log}\n\n\
             The archive's SHA-256 is `{hex}`. It matches `checkwright-companion-1.2.3.zip.sha256` in the release.\n\n\
             specify extension add demo --from {url}\n\n    \"version\": \"1.2.3\",\n    \"download_url\": \"{url}\",\n    \"changelog\": \"{log}\",\n",
            hex = "a".repeat(64)
        );
        assert_eq!(got, want);
    }

    #[test]
    fn a_malformed_argv_refuses_with_the_usage() {
        let _knobs = crate::knobenv::lock();
        for args in [
            &[][..],
            &["--tag", "v1.2.3"][..],
            &["--sidecar", "s"][..],
            &["--tag", "v1.2.3", "--sidecar"][..],
            &["--tag", "v1.2.3", "--tag", "v1.2.4"][..],
            &["--tag", "v1.2.3", "--sidecar", "s", "--write"][..],
        ] {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            let fault = emit(&args).expect_err("a malformed argv must refuse");
            assert_eq!(fault.status(), USAGE_EXIT, "{:?}", args);
            assert!(fault.message.ends_with(USAGE), "{:?}", fault.message);
        }
    }

    #[test]
    fn a_tag_that_is_no_release_version_refuses() {
        let t = Tree::new("tag", YML);
        let side = t.sidecar(&line("1.2.3"));
        for tag in ["1.2.3", "v1.2", "v1.2.3-rc1", "v", "", "vv1.2.3"] {
            assert_eq!(t.run(tag, &side).expect_err(tag).status(), 2, "{}", tag);
        }
    }

    #[test]
    fn a_manifest_without_a_field_refuses_by_name() {
        for key in ["name", "id", "repository"] {
            let held: String = YML
                .lines()
                .filter(|l| !l.starts_with(&format!("  {}: ", key)) || l.contains("other"))
                .map(|l| format!("{}\n", l))
                .collect();
            let t = Tree::new(key, &held);
            let e = t.run("v1.2.3", &t.sidecar(&line("1.2.3"))).expect_err(key);
            assert!(e.status() == 2 && e.message.contains(&format!("no '{}'", key)), "{}", e);
        }
        let t = Tree::new("absent", YML);
        fs::remove_file(walk::child(&t.root, MANIFEST)).unwrap();
        assert_eq!(t.run("v1.2.3", &t.sidecar(&line("1.2.3"))).expect_err("absent").status(), 2);
    }

    #[test]
    fn a_sidecar_that_is_not_the_tags_refuses() {
        let t = Tree::new("sidecar", YML);
        let absent = walk::child(&t.root, "none.sha256").display().to_string();
        assert_eq!(t.run("v1.2.3", &absent).expect_err("absent").status(), 2);
        for text in ["", "abc  checkwright-companion-1.2.3.zip\n", &format!("{0}{0}", line("1.2.3"))] {
            let e = t.run("v1.2.3", &t.sidecar(text)).expect_err("malformed");
            assert!(e.status() == 2 && e.message.contains("is not one"), "{}", e);
        }
        let e = t.run("v1.2.3", &t.sidecar(&line("1.2.2"))).expect_err("another release's");
        assert!(e.status() == 2 && e.message.contains("names 'checkwright-companion-1.2.2.zip'"), "{}", e);
    }
}
