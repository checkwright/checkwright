// spec: gate-sdk/SPEC.md §The lexicon — `--emit term-retired`: where the tracked tree still spells
// an own lexicon's retired name, one row per name per line, for a rollout to burn down
use crate::exit::Fault;
use crate::gates::tree_terms;
use crate::lexicon;
use crate::walk;

pub const KNOBS: &[&str] = tree_terms::KNOBS;
pub const USAGE: &str = "usage: --emit term-retired";

const WHO: &str = "term-retired";

// spec: gate-sdk/SPEC.md §The lexicon — one hit: its path, its line (`None` for a binary file's
// one row per name), and the name as its row spells it
type Hit = (String, Option<usize>, String);

// spec: gate-sdk/SPEC.md §The lexicon — the hits of one file's text against the names judging it
fn file_hits(path: &str, bytes: &[u8], names: &[String]) -> Vec<Hit> {
    let text = String::from_utf8_lossy(bytes);
    let lines = crate::fresh::file_lines(&text);
    if walk::binary(bytes) {
        return names
            .iter()
            .filter(|n| lines.iter().any(|l| lexicon::retired_hits(l, n)))
            .map(|n| (path.to_string(), None, n.clone()))
            .collect();
    }
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        for n in names.iter().filter(|n| lexicon::retired_hits(l, n)) {
            out.push((path.to_string(), Some(i + 1), n.clone()));
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §The lexicon — ordered by path in byte order, then line, then folded name
fn render(mut hits: Vec<Hit>) -> String {
    hits.sort_by(|a, b| {
        (a.0.as_bytes(), a.1, lexicon::fold(&a.2)).cmp(&(b.0.as_bytes(), b.1, lexicon::fold(&b.2)))
    });
    hits.iter()
        .map(|(path, line, name)| match line {
            Some(n) => format!("{}:{}:{}\n", path, n, name),
            None => format!("{}:-:{}\n", path, name),
        })
        .collect()
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    tree_terms::enter_root(WHO)?;
    if !args.is_empty() {
        return Err(Fault::usage(USAGE));
    }
    let Some(set) = tree_terms::retired_set(WHO)? else {
        return Ok(String::new());
    };
    let listing = crate::listing::tracked(None, &["."]).map_err(|e| Fault::tool(format!("{}: {}", WHO, e.text())))?;
    let mut hits = Vec::new();
    for path in &listing {
        let names = set.retired_judging(path);
        if names.is_empty() || !std::path::Path::new(path).is_file() {
            continue;
        }
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        hits.extend(file_hits(path, &bytes, names));
    }
    Ok(render(hits))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_order_by_path_then_line_then_folded_name_and_a_binary_file_prints_once_per_name() {
        let names = vec!["Old".to_string(), "acme::x".to_string()];
        let mut hits = file_hits("b.txt", b"old and ACME::X\nnone\nitem_old old\n", &names);
        hits.extend(file_hits("a.bin", b"old\0\nold acme::x\n", &names));
        assert_eq!(render(hits), "a.bin:-:acme::x\na.bin:-:Old\nb.txt:1:acme::x\nb.txt:1:Old\nb.txt:3:Old\n");
    }
}
