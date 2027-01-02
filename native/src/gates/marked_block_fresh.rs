// spec: gate-sdk/SPEC.md §check-marked-block-fresh — a generated block in a hand-written page matches
// what its command prints now
use crate::exit::{lookup, Fault, Lookup};
use crate::gates::member_command::verdict;
use crate::knobs::Unpacked;
use crate::programs::Program;
use crate::{fresh, marker, proc, walk};

const NAME: &str = "check-marked-block-fresh";
const BLOCKS: &str = "GATE_SDK_MARKED_BLOCKS";
const TIMEOUT: &str = "GATE_SDK_MARKED_BLOCK_TIMEOUT";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(code) => code,
        Err(fault) => {
            let fault = fault.prefixed(NAME);
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

pub(crate) struct Block {
    at: String,
    page: String,
    key: String,
    argv: Vec<String>,
}

impl Block {
    fn markers(&self) -> (String, String) {
        (format!("<!-- {}:begin -->", self.key), format!("<!-- {}:end -->", self.key))
    }
}

fn keyed(key: &str) -> bool {
    key.starts_with(|c: char| c.is_ascii_alphanumeric()) && key.chars().all(|c| c.is_ascii_alphanumeric() || "._:-".contains(c))
}

// spec: gate-sdk/SPEC.md §check-marked-block-fresh — one element's four fields, each refusal naming
// the element
fn declared(rows: &[Unpacked], tracked: &[String], prune: &walk::Prune) -> Result<Vec<Block>, Fault> {
    let mut out: Vec<Block> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let field = |name: &str| row.iter().find(|(n, _)| *n == name).map(|(_, m)| m.clone()).unwrap_or_default();
        let one = |name: &str| field(name).into_iter().next().unwrap_or_default();
        let (page, key, inputs) = (one("page"), one("key"), field("inputs"));
        let argv: Vec<String> = one("command").split([' ', '\t']).filter(|w| !w.is_empty()).map(String::from).collect();
        let at = format!("{} element {} ('{} {}')", BLOCKS, i + 1, page, key);
        let refused = |why: String| Err(Fault::refused(format!("{} {}", at, why)));
        if argv.is_empty() {
            return refused("has fewer than four fields — write `<page> <key> <inputs> <command words…>`".to_string());
        }
        if !keyed(&key) {
            return refused("has a key outside `[A-Za-z0-9][A-Za-z0-9._:-]*` — respell it, in the page's markers too".to_string());
        }
        if !tracked.contains(&page) {
            return refused("names a page that is not one tracked path — spell it from the toplevel as `git ls-files` prints it, and `git add` a new page".to_string());
        }
        if out.iter().any(|b| b.page == page && b.key == key) {
            return refused("repeats the page and key of an earlier element — keep one".to_string());
        }
        let dead: Vec<&str> = inputs
            .iter()
            .filter(|g| !tracked.iter().any(|f| !walk::path_pruned(f, prune) && walk::pattern_match(g, f)))
            .map(String::as_str)
            .collect();
        if inputs.is_empty() || !dead.is_empty() {
            let named = if dead.is_empty() { "nothing".to_string() } else { dead.join(", ") };
            return refused(format!("names the inputs {}, matching no unpruned tracked path — correct or drop each", named));
        }
        out.push(Block { at, page, key, argv });
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-marked-block-fresh — a side as the comparison reads it: one trailing
// carriage return off each line, the blank lines at the end gone
fn settled(lines: &[&[u8]]) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = lines.iter().map(|l| l.strip_suffix(b"\r").unwrap_or(l).to_vec()).collect();
    while out.last().is_some_and(|l| l.iter().all(u8::is_ascii_whitespace)) {
        out.pop();
    }
    out
}

fn text(lines: &[Vec<u8>]) -> String {
    String::from_utf8_lossy(&lines.join(&b'\n')).into_owned()
}

fn help(block: &Block, lead: &str) -> String {
    let (begin, end) = block.markers();
    format!(
        "  help: {}run `{}` from the toplevel and put its output between `{}` and `{}` in {} (gate-sdk/SPEC.md §check-marked-block-fresh)",
        lead,
        block.argv.join(" "),
        begin,
        end,
        block.page
    )
}

// spec: gate-sdk/SPEC.md §check-marked-block-fresh — every element is judged and every page read
// before the first command runs, so a command rewriting its page is compared with what stood there;
// each finding is emitted as its run ends; the block and red counts
fn check(
    rows: &[Unpacked],
    tracked: &[String],
    prune: &walk::Prune,
    secs: u64,
    read: &dyn Fn(&str) -> Result<Vec<u8>, Fault>,
    spawn: &mut dyn FnMut(&Block) -> Result<proc::Captured, Fault>,
    emit: &mut dyn FnMut(String),
) -> Result<(usize, usize), Fault> {
    let mut held: Vec<(Block, Vec<Vec<u8>>)> = Vec::new();
    for block in declared(rows, tracked, prune)? {
        let (begin, end) = block.markers();
        let page = read(&block.page).map_err(|f| f.prefixed(&block.at))?;
        let stored = marker::sole_block(&block.page, &page, &begin, &end).map_err(|e| Fault::refused(format!("{}: {}", block.at, e)))?;
        let stored = settled(&stored);
        held.push((block, stored));
    }
    let mut red = 0usize;
    for (block, stored) in &held {
        let ran = spawn(block)?;
        if let Some((why, lines)) = verdict(&ran, secs) {
            emit(format!("block command failed: {} {} ({})", block.page, block.key, why));
            for l in &lines {
                emit(format!("    {}", l));
            }
            emit(help(block, "fix the command, then "));
            red += 1;
            continue;
        }
        let printed = settled(&marker::byte_lines(&ran.1));
        if printed.is_empty() {
            emit(format!("empty block command: {} {}", block.page, block.key));
            emit(help(block, "make the command print the block, then "));
            red += 1;
        } else if &printed != stored {
            emit(format!("stale block: {} {}", block.page, block.key));
            for l in fresh::capped_diff(&text(stored), &text(&printed)) {
                emit(l);
            }
            emit(help(block, ""));
            red += 1;
        }
    }
    Ok((held.len(), red))
}

// spec: gate-sdk/SPEC.md §Output contract — the required split: a tracked page with no regular file
// at its path is refused, one there that cannot be reached or read is input
fn read(page: &str) -> Result<Vec<u8>, Fault> {
    let unread = |e: std::io::Error| Fault::input(format!("cannot read {}: {}", page, e));
    match lookup(std::path::Path::new(page)) {
        Lookup::Absent => Err(Fault::refused(format!("the working tree has no regular file at its page {} — restore the page or drop the element", page))),
        Lookup::Unreached(e) => Err(unread(e)),
        Lookup::File => std::fs::read(page).map_err(unread),
    }
}

fn spawn(block: &Block, secs: u64) -> Result<proc::Captured, Fault> {
    let (head, rest) = block.argv.split_first().ok_or_else(|| Fault::refused(format!("{} names no command", block.at)))?;
    let args: Vec<&str> = rest.iter().map(String::as_str).collect();
    proc::run_bounded_capture_err(&Program::consumer("GATE_SDK_MARKED_BLOCKS", head.as_str()), &args, secs)
        .map_err(|e| Fault::tool(format!("{}: its command could not be spawned: {}", block.at, e)))
}

// spec: gate-sdk/SPEC.md §check-marked-block-fresh — `off` is a bound no clock reaches
fn bound(value: &str) -> Result<u64, Fault> {
    if value == "off" {
        return Ok(u64::MAX);
    }
    crate::knobs::gate_sdk::positive_of::<u64>(value)
        .ok_or_else(|| Fault::refused(format!("{} must be a positive integer or off (got '{}')", TIMEOUT, value)))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    if let Some(a) = args.first() {
        return Err(Fault::usage(format!("unexpected argument {} — usage: {}", a, NAME)));
    }
    let rows = crate::knobs::unpack(BLOCKS).map_err(Fault::refused)?;
    if rows.is_empty() {
        println!("MARKED-BLOCK-FRESH: clean (not applicable: {} is empty, so no command runs and nothing was checked)", BLOCKS);
        return Ok(0);
    }
    let secs = bound(&walk::knob_scalar(TIMEOUT).map_err(Fault::refused)?)?;
    let prune = walk::prune_dirs().map_err(Fault::refused)?.without_vendored();
    let tracked = crate::listing::tracked_files(None, &[]).map_err(|e| Fault::tool(e.text()))?;
    let (blocks, red) = check(&rows, &tracked, &prune, secs, &read, &mut |b| spawn(b, secs), &mut |l| println!("{}", l))?;
    if red > 0 {
        return Ok(1);
    }
    println!("MARKED-BLOCK-FRESH: clean ({} block(s) match what their commands print)", blocks);
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn row(page: &str, key: &str, inputs: &[&str], command: &str) -> Unpacked {
        vec![("page", s(&[page])), ("key", s(&[key])), ("inputs", s(inputs)), ("command", s(&[command]))]
    }

    const PAGE: &str = "intro\n<!-- a:begin -->\none\n<!-- a:end -->\nprose\n<!-- b.2:begin -->\r\ntwo\r\n\r\n<!-- b.2:end -->\r\n";

    struct Seen {
        lines: Vec<String>,
        ran: Vec<String>,
        end: Result<(usize, usize), Fault>,
    }

    fn over(page: &str, rows: &[Unpacked], answer: &dyn Fn(&Block) -> Result<proc::Captured, Fault>) -> Seen {
        let (mut lines, mut ran) = (Vec::new(), Vec::new());
        let end = check(
            rows,
            &s(&["docs/p.md", "gen.sh", "target/x.sh"]),
            &walk::Prune::names(s(&["target"])),
            5,
            &|_| Ok(page.as_bytes().to_vec()),
            &mut |b| {
                ran.push(b.key.clone());
                answer(b)
            },
            &mut |l| lines.push(l),
        );
        Seen { lines, ran, end }
    }

    fn prints(out: &str) -> Result<proc::Captured, Fault> {
        Ok((Some(0), out.as_bytes().to_vec(), Vec::new()))
    }

    // spec: gate-sdk/SPEC.md §check-marked-block-fresh — the dormant arm, which no fixture can hold
    #[test]
    fn with_no_block_declared_nothing_runs() {
        let env = crate::knobenv::lock();
        let empty = crate::scratch::temp(format!("checkwright-marked-block-dormant.{}", std::process::id()));
        std::fs::write(&empty, "").expect("an empty knob file");
        env.set("GATE_SDK_KNOB_FILE", &empty.display().to_string());
        crate::knobs::reset(&env);
        let dormant = rule(&[]);
        env.remove("GATE_SDK_KNOB_FILE");
        crate::knobs::reset(&env);
        assert_eq!(dormant.expect("dormant"), 0);
        let seen = over(PAGE, &[], &|_| prints("x"));
        assert_eq!((seen.end.expect("nothing to refuse"), seen.ran.len(), seen.lines.len()), ((0, 0), 0, 0));
    }

    #[test]
    fn blocks_match_across_line_endings_and_trailing_blank_lines() {
        let rows = [row("docs/p.md", "a", &["gen.sh"], "bash gen.sh a"), row("docs/p.md", "b.2", &["*.sh", "docs/*"], "bash gen.sh b")];
        let seen = over(PAGE, &rows, &|b| prints(if b.key == "a" { "one\r\n \n\n" } else { "two\n" }));
        assert_eq!((seen.end.expect("clean"), seen.lines), ((2, 0), Vec::new()));
        assert_eq!(seen.ran, ["a", "b.2"]);
    }

    // spec: gate-sdk/SPEC.md §check-marked-block-fresh — each exit 2 condition refuses naming the
    // element with no command run, which no fixture can hold since a `bad/` case exits 1
    #[test]
    fn a_malformed_element_is_refused_before_any_command_runs() {
        let ok = || row("docs/p.md", "a", &["gen.sh"], "bash gen.sh");
        let cases = [
            (PAGE, row("docs/p.md", "b.2", &["gen.sh"], ""), "fewer than four fields"),
            (PAGE, row("docs/none.md", "b.2", &["gen.sh"], "x"), "not one tracked path"),
            (PAGE, row("docs/*.md", "b.2", &["gen.sh"], "x"), "not one tracked path"),
            (PAGE, row("docs/p.md", "-b", &["gen.sh"], "x"), "key outside"),
            (PAGE, row("docs/p.md", "b/2", &["gen.sh"], "x"), "key outside"),
            (PAGE, row("docs/p.md", "a", &["gen.sh"], "x"), "repeats the page and key"),
            (PAGE, row("docs/p.md", "b.2", &["gen.sh", "no/*"], "x"), "the inputs no/*, matching no unpruned"),
            (PAGE, row("docs/p.md", "b.2", &["target/*"], "x"), "the inputs target/*, matching no unpruned"),
            (PAGE, row("docs/p.md", "b.2", &[], "x"), "the inputs nothing, matching no unpruned"),
            (PAGE, row("docs/p.md", "c", &["gen.sh"], "x"), "no `<!-- c:begin -->` marker"),
            ("<!-- a:begin -->\n<!-- a:end -->\n<!-- c:end -->\n", row("docs/p.md", "c", &["gen.sh"], "x"), "no `<!-- c:begin -->` marker"),
            ("<!-- a:begin -->\n<!-- a:end -->\n<!-- c:begin -->\n", row("docs/p.md", "c", &["gen.sh"], "x"), "end marker missing"),
            ("<!-- a:begin -->\n<!-- a:end -->\n<!-- c:end -->\n<!-- c:begin -->\n", row("docs/p.md", "c", &["gen.sh"], "x"), "precedes its begin"),
            (
                "<!-- a:begin -->\n<!-- a:end -->\n<!-- c:begin -->\n<!-- c:end -->\n<!-- c:begin -->\n<!-- c:end -->\n",
                row("docs/p.md", "c", &["gen.sh"], "x"),
                "2 `<!-- c:begin -->` markers",
            ),
        ];
        for (page, bad, why) in cases {
            let seen = over(page, &[ok(), bad], &|_| prints("one"));
            let refused = seen.end.expect_err(why);
            let said = refused.to_string();
            assert_eq!(refused.status(), 2, "{}", said);
            assert!(said.contains(why) && said.contains("GATE_SDK_MARKED_BLOCKS element 2 ('docs/"), "{} -> {}", why, said);
            assert!(seen.ran.is_empty(), "a command ran before {}", why);
        }
    }

    // spec: gate-sdk/SPEC.md §check-marked-block-fresh — a tracked page the working tree lacks and one
    // replaced by a directory are each exit 2 naming the element, with no command run
    #[test]
    fn a_tracked_page_that_is_no_regular_file_is_refused_naming_its_element() {
        let s_dir = crate::scratch::temp(format!("checkwright-marked-block-page.{}", std::process::id()));
        std::fs::create_dir_all(s_dir.join("dir.md")).expect("scratch");
        std::fs::write(s_dir.join("ok.md"), PAGE).expect("a page");
        let at = |f: &str| format!("{}/{}", s_dir.display(), f);
        let judged = |page: &str| {
            let mut ran = 0;
            let rows = [row(&at("ok.md"), "a", &["gen.sh"], "x"), row(page, "a", &["gen.sh"], "x")];
            let tracked = [at("ok.md"), page.to_string(), "gen.sh".to_string()];
            let end = check(
                &rows,
                &tracked,
                &walk::Prune::default(),
                5,
                &read,
                &mut |_| {
                    ran += 1;
                    prints("one")
                },
                &mut |_| {},
            );
            (end, ran)
        };
        for gone in [at("gone.md"), at("dir.md")] {
            let (end, ran) = judged(&gone);
            let refused = end.expect_err(&gone);
            let said = refused.to_string();
            assert_eq!((refused.status(), ran), (2, 0), "{}", said);
            assert!(said.contains("GATE_SDK_MARKED_BLOCKS element 2 (") && said.contains("no regular file at its page"), "{}", said);
        }
        let _ = std::fs::remove_dir_all(&s_dir);
    }

    #[test]
    fn each_red_names_its_block_its_command_and_its_markers() {
        let rows = [row("docs/p.md", "a", &["gen.sh"], "bash  gen.sh a"), row("docs/p.md", "b.2", &["gen.sh"], "bash gen.sh b")];
        let help = "run `bash gen.sh a` from the toplevel and put its output between `<!-- a:begin -->` and `<!-- a:end -->` in docs/p.md";
        let cases: [(proc::Captured, &[&str]); 4] = [
            ((Some(0), b"uno\n".to_vec(), Vec::new()), &["stale block: docs/p.md a", "1c1", "< one", "---", "> uno"]),
            ((Some(0), b" \r\n\n".to_vec(), b"why\n".to_vec()), &["empty block command: docs/p.md a"]),
            ((Some(4), b"one\n".to_vec(), b"broke\n".to_vec()), &["block command failed: docs/p.md a (exit 4)", "    broke"]),
            ((None, b"one\n".to_vec(), b"slow\n".to_vec()), &["block command failed: docs/p.md a (timed out after 5s)", "    slow"]),
        ];
        for (ran, want) in cases {
            let seen = over(PAGE, &rows, &|b| if b.key == "a" { Ok(ran.clone()) } else { prints("two") });
            assert_eq!(seen.end.expect("a finding"), (2, 1));
            let (last, head) = seen.lines.split_last().expect("lines");
            assert_eq!(head, want);
            assert!(last.starts_with("  help: ") && last.contains(help), "{}", last);
            assert_eq!(seen.ran, ["a", "b.2"], "a finding stopped the run");
        }
        let empty = over("<!-- a:begin -->\n<!-- a:end -->\n", &rows[..1], &|_| prints("\n"));
        assert_eq!(empty.lines[0], "empty block command: docs/p.md a", "two empty sides compared equal");
    }

    // spec: gate-sdk/SPEC.md §check-marked-block-fresh — a spawn failure is exit 3, the finding before
    // it already out
    #[test]
    fn a_later_spawn_fault_keeps_the_findings_already_emitted() {
        let rows = [row("docs/p.md", "a", &["gen.sh"], "x"), row("docs/p.md", "b.2", &["gen.sh"], "checkwright-no-such-program")];
        let seen = over(PAGE, &rows, &|b| if b.key == "a" { prints("uno") } else { spawn(b, 5) });
        let fault = seen.end.expect_err("the second block's spawn fault");
        assert_eq!(fault.status(), 3, "{}", fault);
        assert!(fault.to_string().contains("element 2 ('docs/p.md b.2')"), "{}", fault);
        assert_eq!(seen.lines[0], "stale block: docs/p.md a");
    }

    // spec: gate-sdk/SPEC.md §check-marked-block-fresh — a command writing its own block into the page
    // is still compared with the page as it stood
    #[test]
    fn a_command_that_rewrites_its_page_does_not_make_its_block_pass() {
        let page = RefCell::new("<!-- a:begin -->\nold\n<!-- a:end -->\n".to_string());
        let mut lines = Vec::new();
        let end = check(
            &[row("docs/p.md", "a", &["docs/p.md"], "x")],
            &s(&["docs/p.md"]),
            &walk::Prune::default(),
            5,
            &|_| Ok(page.borrow().clone().into_bytes()),
            &mut |_| {
                *page.borrow_mut() = "<!-- a:begin -->\nnew\n<!-- a:end -->\n".to_string();
                prints("new\n")
            },
            &mut |l| lines.push(l),
        );
        assert_eq!(end.expect("a finding"), (1, 1));
        assert_eq!(lines[0], "stale block: docs/p.md a");
    }

    #[test]
    fn the_bound_is_a_positive_integer_or_off() {
        assert_eq!(bound("600").expect("a count"), 600);
        for bad in ["0", "-1", "1.5", "Off", "none", ""] {
            let refused = bound(bad).expect_err(bad);
            assert_eq!(refused.status(), 2);
            assert!(refused.to_string().contains(TIMEOUT), "{}", refused);
        }
        let block = declared(&[row("p.md", "a", &["p.md"], "git --version")], &s(&["p.md"]), &walk::Prune::default()).expect("declared").remove(0);
        let ran = spawn(&block, bound("off").expect("off")).expect("an unbounded run");
        assert_eq!(ran.0, Some(0), "an unbounded run was killed");
    }
}
