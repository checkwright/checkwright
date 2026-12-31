// spec: site-kit/SPEC.md §Knob defaults — site-kit's static knob table
use super::{Kit, Origin, Resolve, Row, Shape, Value};

const RENDERER: &[&str] = &[
    "ruby",
    "-e",
    r#"require "kramdown"; require "kramdown-parser-gfm"; STDOUT.write(Kramdown::Document.new(STDIN.read, input: "GFM").to_html)"#,
];

const RENDERER_BATCH: &[&str] = &[
    "ruby",
    "-e",
    r#"require "kramdown"; require "kramdown-parser-gfm"; d = STDIN.read.split("\x00", -1); d.pop; d.each { |s| STDOUT.write(Kramdown::Document.new(s, input: "GFM").to_html); STDOUT.write("\x00") }"#,
];

const LIQUID_PARSER: &[&str] = &[
    "ruby",
    "-e",
    r#"require "liquid"; STDOUT.binmode; d = STDIN.binmode.read.split("\x00", -1); d.pop; d.each { |s| begin; Liquid::Template.parse(s.force_encoding("UTF-8"), error_mode: :warn, line_numbers: true); rescue Liquid::Error => e; STDOUT.write(e.message.tr("\x00", " ")); end; STDOUT.write("\x00") }"#,
];

// spec: site-kit/SPEC.md §Knob defaults — the one conditional default: a consumer who pinned
// SITE_KIT_RENDERER is never handed this unpinned batch oracle in its place
fn renderer_batch(resolve: Resolve) -> Result<Value, String> {
    let (_, origin) = resolve("SITE_KIT_RENDERER")?;
    Ok(Value::Indexed(if origin == Origin::Default {
        RENDERER_BATCH.iter().map(|s| s.to_string()).collect()
    } else {
        Vec::new()
    }))
}

pub const KIT: Kit = Kit {
    root: "site-kit",
    rows: &[
        Row::scalar("SITE_KIT_CNAME", "docs/CNAME").reader_refuses(),
        Row::scalar("SITE_KIT_SCAN_ROOT", ".").input(),
        Row::scalar("SITE_KIT_DOCS_DIR", "docs").reader_refuses(),
        Row::indexed("SITE_KIT_ALIASES", &[]),
        Row::indexed("SITE_KIT_EXEMPT_PATHS", &["*/gate-tests/*", "*docs/posts/*"]).exempts(),
        Row::scalar("SITE_KIT_HIGHLIGHT_TOKENS", "").reader_refuses(),
        Row::indexed("SITE_KIT_HIGHLIGHT_OVERRIDES", &["docs/_layouts/*.html"]).corpus(),
        Row::scalar("SITE_KIT_HIGHLIGHT_SCOPE", ".highlight"),
        Row::indexed("SITE_KIT_RENDERER", RENDERER).command(),
        Row::derived("SITE_KIT_RENDERER_BATCH", Shape::Indexed, renderer_batch, &["SITE_KIT_RENDERER"]).command(),
        Row::indexed("SITE_KIT_LIQUID_PARSER", LIQUID_PARSER).command(),
        Row::indexed("SITE_KIT_LIQUID_TEMPLATES", &["docs/_layouts/*", "docs/_includes/*", "docs/_posts/*"]).corpus(),
        Row::indexed("SITE_KIT_SINCE_PAGES", &[]).corpus(),
        Row::scalar("SITE_KIT_RELEASE_NOTES_DIR", "").words().reader_refuses(),
    ],
    validate: None,
    open_family: false,
    families: &[],
    retired: &[],
    removed: &[],
    env_only: &[],
};

#[cfg(test)]
mod tests {
    use super::super::{reset, wire};
    use crate::knobenv;

    // spec: site-kit/SPEC.md §Knob defaults — the fill rule, both halves: an unpinned renderer arms
    // the batch default, a pinned one gets an empty batch knob
    #[test]
    fn the_batch_default_fills_only_behind_the_default_renderer() {
        let env = knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-site-fill.{}", std::process::id()));
        std::fs::create_dir_all(&d).expect("scratch");
        env.set("GATE_SDK_GATES_DIR", &d.display().to_string());
        env.remove("SITE_KIT_KNOB_FILE");
        env.remove("SITE_KIT_LOCAL_KNOB_FILE");
        env.remove("SITE_KIT_CONFIG_FILE");
        reset(&env);
        let batch = wire("SITE_KIT_RENDERER_BATCH").unwrap();
        assert!(batch.starts_with("ruby\t-e\t") && batch.contains(r#"split("\x00", -1)"#), "{}", batch);
        std::fs::write(d.join("site-config.knobs"), "SITE_KIT_RENDERER[] = true\n").expect("write");
        reset(&env);
        assert_eq!(wire("SITE_KIT_RENDERER_BATCH").unwrap(), "");
        std::fs::write(d.join("site-config.knobs"), "SITE_KIT_RENDERER[] = true\nSITE_KIT_RENDERER_BATCH[] = cat\n").expect("write");
        reset(&env);
        assert_eq!(wire("SITE_KIT_RENDERER_BATCH").unwrap(), "cat");
        let _ = std::fs::remove_dir_all(&d);
        env.remove("GATE_SDK_GATES_DIR");
        reset(&env);
    }
}
