// spec: installer/SPEC.md §The install size — the page's block carries the arm's rendering,
// compared in process; a positional emission stands in for the index's, and without one the page
// is read from that same index, so both sides are one tree
use crate::emit::install_size;
use crate::exit::Fault;
use crate::fresh;
use crate::programs;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-install-size-fresh: {}", e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let page = fresh::positional_or_knob(args, 0, install_size::PAGE_KNOB).map_err(Fault::refused)?;
    let (want, source, text) = match args.get(1).filter(|a| !a.is_empty()) {
        Some(e) => {
            let text = fresh::read_captured(e).map_err(|err| Fault::reading(e, format!("{}: {}", e, err)))?;
            let page_text = fresh::read_captured(&page).map_err(|e| Fault::reading(&page, format!("{}: {}", page, e)))?;
            (format!("\n{}\n", text.trim_matches('\n')), e.to_string(), page_text)
        }
        None => (install_size::render().map_err(Fault::input)?, "the index".to_string(), staged(None, &page)?),
    };
    let blk = install_size::block(&page, &text).map_err(Fault::input)?;
    if blk.actual != want {
        println!(
            "check-install-size-fresh: 1 stale block — {}:{} differs from the figure {} derives:",
            page, blk.line, source
        );
        fresh::print_capped_diff(&blk.actual, &want);
        println!("  help: stage the commit's paths, regenerate, then stage the page — {}", super::door_command("--emit install-size --write").map_err(Fault::refused)?);
        return Ok(1);
    }
    println!("INSTALL-SIZE-FRESH: clean ({} carries the figure {} derives)", page, source);
    Ok(0)
}

// spec: installer/SPEC.md §The install size — the page's staged copy, never its working copy, which
// a concurrent session's unstaged edit can move under a commit that stages neither
fn staged(top: Option<&str>, page: &str) -> Result<String, Fault> {
    let spec = format!(":{}", page);
    let mut args: Vec<&str> = Vec::new();
    if let Some(t) = top {
        args.extend(["-C", t]);
    }
    args.extend(["cat-file", "-e", spec.as_str()]);
    if crate::proc::run(&programs::GIT, &args).map_err(Fault::tool)?.code() != Some(0) {
        return Err(Fault::refused(format!("{} is not in the index, so it has no staged block to compare", page)));
    }
    let n = args.len();
    args[n - 2] = "-p";
    let done = crate::proc::run(&programs::GIT, &args).map_err(Fault::tool)?;
    let out = done.stdout().ok_or_else(|| Fault::tool(format!("git cat-file -p {} failed", spec)))?;
    Ok(String::from_utf8_lossy(out).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc;

    #[test]
    fn the_page_is_read_from_the_index_and_an_untracked_page_is_refused() {
        let root = proc::temp_base().unwrap().join(format!("install-size-page-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let top = root.display().to_string();
        let git = |a: &[&str]| {
            let mut v = vec!["-C", top.as_str()];
            v.extend(a);
            assert!(proc::run(&programs::GIT, &v).expect("git ran").stdout().is_some(), "git {:?} failed", a);
        };
        git(&["init", "-q"]);
        std::fs::write(root.join("page.md"), "staged").unwrap();
        git(&["add", "page.md"]);
        std::fs::write(root.join("page.md"), "a working copy no commit stages").unwrap();
        assert_eq!(staged(Some(&top), "page.md").expect("read"), "staged");
        assert_eq!(staged(Some(&top), "absent.md").unwrap_err().status(), 2);
        let _ = std::fs::remove_dir_all(&root);
    }
}
