// spec: canon-kit/SPEC.md §check-prose-tells — the mechanical AI-prose tells over the
// consumer-configured prose surfaces, each threshold-gated, with the prose-tell-exempt valve
use crate::exit::Fault;
use crate::ere::Ere;
use crate::spec;
use crate::walk;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-prose-tells: {}", e);
            e.status()
        }
    }
}

// spec: canon-kit/SPEC.md §check-prose-tells — assertion F's allowance: the fixed count, or under
// the rate that count per N words, never below the fixed count
fn tricolon_allowance(max: f64, per_words: Option<usize>, words: usize) -> f64 {
    match per_words {
        Some(n) => max * (words / n).max(1) as f64,
        None => max,
    }
}

struct Thresholds {
    emdash_max: f64,
    emdash_max_raw: String,
    contrast_max: f64,
    contrast_max_raw: String,
    rhythm_min: f64,
    rhythm_cv_min: f64,
    tricolon_max: f64,
    tricolon_max_raw: String,
    tricolon_per_words: Option<usize>,
    abbr_min: Option<usize>,
}

// spec: canon-kit/SPEC.md §check-prose-tells — three non-prose surfaces are held out of what
// the tells measure: inline code spans, markdown table rows, and generated regions
fn strip_code(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut at = 0usize;
    for (start, end) in spec::code_spans(b) {
        out.extend_from_slice(&b[at..start]);
        out.push(b' ');
        at = end;
    }
    out.extend_from_slice(&b[at..]);
    String::from_utf8_lossy(&out).into_owned()
}

// spec: canon-kit/SPEC.md §check-prose-tells — a line's block-quote markers, each a `>` after at
// most three spaces, are no prose
fn unquote(line: &str) -> &str {
    let mut t = line;
    loop {
        let body = t.trim_start_matches(' ');
        match body.strip_prefix('>') {
            Some(rest) if t.len() - body.len() <= 3 => t = rest,
            _ => return t,
        }
    }
}

// spec: canon-kit/SPEC.md §check-prose-tells — a unit read across its wraps: the whitespace run
// spanning a newline and the next line's indentation folds to one space, and each code span is
// blanked in place so a match still maps to its physical line
fn unit_text(para: &spec::Para, lo: usize, hi: usize) -> spec::FlatPara {
    let mut unit = spec::Para::default();
    for k in lo..=hi {
        unit.add(para.fnr[k - 1], unquote(&para.line[k - 1]));
    }
    let mut flat = spec::flatten_para(&unit);
    flat.text = spec::mask_code_spans(&flat.text, &[]);
    flat
}

fn count_matches(re: &Ere, hay: &str) -> usize {
    let mut n = 0usize;
    let mut pos = 0usize;
    while pos <= hay.len() {
        let rest = match hay.get(pos..) {
            Some(r) => r,
            None => {
                pos += 1;
                continue;
            }
        };
        match re.find(rest) {
            Some((s, e)) => {
                n += 1;
                pos += if e > s { e } else { s + 1 };
            }
            None => break,
        }
    }
    n
}

// spec: canon-kit/SPEC.md §check-prose-tells — assertion E's per-sentence word counts over the
// shared split
fn split_sentences(p: &str) -> Vec<usize> {
    spec::sentence_spans(p).into_iter().map(|(s, e)| spec::word_count(&p[s..e]).max(1)).collect()
}

// spec: canon-kit/SPEC.md §check-prose-tells — the first place `phrase` stands in `text` with neither
// end inside a word
fn whole_words(text: &str, phrase: &str) -> Option<usize> {
    let joined = |a: Option<char>, b: Option<char>| [a, b].iter().all(|c| c.is_some_and(char::is_alphanumeric));
    let step = phrase.chars().next()?.len_utf8();
    let mut from = 0;
    while let Some(at) = text[from..].find(phrase).map(|i| from + i) {
        let before = joined(text[..at].chars().next_back(), phrase.chars().next());
        let after = joined(phrase.chars().next_back(), text[at + phrase.len()..].chars().next());
        if !before && !after {
            return Some(at);
        }
        from = at + step;
    }
    None
}

struct Sink<'a> {
    th: &'a Thresholds,
    contrast_re: &'a Ere,
    tricolon_re: &'a Ere,
    phrases: &'a [(String, String)],
    allow: &'a [String],
    out: Vec<String>,
    sec_startline: usize,
    sec_buf: String,
    file_buf: String,
    gen: spec::GenRegion,
}

impl Sink<'_> {
    fn emit(&mut self, file: &str, ln: usize, code: &str, msg: &str) {
        self.out.push(format!("{}:{}: [{}] {}", file, ln, code, msg));
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — assertion A, em-dash density over a paragraph
    fn a_emdash(&mut self, file: &str, para: &str, ln: usize) {
        let n = para.matches('—').count();
        if n as f64 > self.th.emdash_max {
            let m = format!(
                "em-dash density ({} em-dashes > {}) in a paragraph",
                n, self.th.emdash_max_raw
            );
            self.emit(file, ln, "A", &m);
        }
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — assertion B, any bundled or consumer-supplied
    // throat-clearing phrase, case-insensitive and in whole words, reported at the line it starts on
    fn b_phrases(&mut self, file: &str, unit: &spec::FlatPara) {
        let lc = unit.text.to_ascii_lowercase();
        let hits: Vec<(usize, String)> = self
            .phrases
            .iter()
            .filter_map(|(orig, low)| {
                whole_words(&lc, low).map(|at| (unit.line_at(at), format!("throat-clearing phrase \"{}\"", orig)))
            })
            .collect();
        for (ln, m) in hits {
            self.emit(file, ln, "B", &m);
        }
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — assertion E, sentence-rhythm variance
    fn e_rhythm(&mut self, file: &str, para: &str, ln: usize) {
        let words = split_sentences(para);
        let ns = words.len();
        if (ns as f64) < self.th.rhythm_min {
            return;
        }
        let sum: usize = words.iter().sum();
        let mean = sum as f64 / ns as f64;
        if mean <= 0.0 {
            return;
        }
        let sq: f64 = words
            .iter()
            .map(|w| (*w as f64 - mean) * (*w as f64 - mean))
            .sum();
        let cv = (sq / ns as f64).sqrt() / mean;
        if cv < self.th.rhythm_cv_min {
            let m = format!(
                "metronomic rhythm ({} sentences, word-count CV {:.3} < {:.2})",
                ns, cv, self.th.rhythm_cv_min
            );
            self.emit(file, ln, "E", &m);
        }
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — assertions C and F, flushed at each level-1/2
    // heading and at the end of the file
    fn flush_section(&mut self, file: &str) {
        if self.sec_buf.is_empty() {
            return;
        }
        let contrast_re = self.contrast_re;
        let tricolon_re = self.tricolon_re;
        let lc = self.sec_buf.to_ascii_lowercase();
        let n = count_matches(contrast_re, &lc);
        if n as f64 > self.th.contrast_max {
            let m = format!(
                "contrast cadence ({} \"not X, it's Y\" turns > {}) in a section",
                n, self.th.contrast_max_raw
            );
            let at = self.sec_startline;
            self.emit(file, at, "C", &m);
        }
        let sec = self.sec_buf.clone();
        let n = count_matches(tricolon_re, &sec);
        let words = sec
            .split_whitespace()
            .filter(|w| w.chars().any(char::is_alphanumeric))
            .count();
        let allowed = tricolon_allowance(self.th.tricolon_max, self.th.tricolon_per_words, words);
        if n as f64 > allowed {
            let m = match self.th.tricolon_per_words {
                None => format!(
                    "tricolon density ({} \"A, B, and C\" triples > {}) in a section",
                    n, self.th.tricolon_max_raw
                ),
                Some(per) => format!(
                    "tricolon density ({} \"A, B, and C\" triples > {} allowed over {} words at {} per {}) in a section",
                    n, allowed, words, self.th.tricolon_max_raw, per
                ),
            };
            let at = self.sec_startline;
            self.emit(file, at, "F", &m);
        }
        self.sec_buf.clear();
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — assertion D, an all-caps token never expanded
    // anywhere in the file and absent from the allow-list
    fn flush_file(&mut self, file: &str) {
        // spec: canon-kit/SPEC.md §check-prose-tells — `off` skips assertion D alone
        let Some(min) = self.th.abbr_min else { return };
        let allow = self.allow.to_vec();
        let buf = self.file_buf.clone();
        let b = buf.as_bytes();
        let mut seen: Vec<String> = Vec::new();
        let mut i = 0usize;
        while i < b.len() {
            if !b[i].is_ascii_uppercase() {
                i += 1;
                continue;
            }
            let mut j = i + 1;
            while j < b.len() && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit()) {
                j += 1;
            }
            if j - i < min {
                i += 1;
                continue;
            }
            let before = if i > 0 { b[i - 1] } else { b' ' };
            let tok = String::from_utf8_lossy(&b[i..j]).into_owned();
            i = j;
            if before.is_ascii_alphanumeric() {
                continue;
            }
            if seen.contains(&tok) {
                continue;
            }
            seen.push(tok.clone());
            if allow.contains(&tok) {
                continue;
            }
            if is_defined(&buf, &tok) {
                continue;
            }
            let m = format!(
                "undefined abbreviation \"{}\" (never expanded in-file, not in the allow-list)",
                tok
            );
            self.emit(file, 1, "D", &m);
        }
    }
}

// spec: canon-kit/SPEC.md §check-prose-tells — an expansion is either a parenthesized gloss
// opening with the token, or the token immediately preceding an opening parenthesis
fn is_defined(buf: &str, tok: &str) -> bool {
    if buf.contains(&format!("({}", tok)) {
        return true;
    }
    let b = buf.as_bytes();
    let t = tok.as_bytes();
    let mut i = 0usize;
    while i + t.len() <= b.len() {
        match b[i..].windows(t.len()).position(|w| w == t) {
            Some(off) => {
                let mut j = i + off + t.len();
                while j < b.len() && b[j] == b' ' {
                    j += 1;
                }
                if j < b.len() && b[j] == b'(' {
                    return true;
                }
                i = i + off + 1;
            }
            None => return false,
        }
    }
    false
}

impl spec::ProseSink for Sink<'_> {
    // spec: canon-kit/SPEC.md §check-prose-tells — a heading is never prose: a level-1/2 head
    // closes the section span, and any head stays out of the paragraph and file buffers
    fn on_line(&mut self, file: &str, fnr: usize, raw: &str) {
        let s = self;
        if s.gen.holds(raw) {
            return;
        }
        let lvl = spec::prose_heading_level(raw);
        if lvl > 0 {
            if lvl <= 2 {
                let f = file.to_string();
                s.flush_section(&f);
                s.sec_startline = fnr;
            }
            return;
        }
        if spec::is_table_row(raw) {
            return;
        }
        let clean = strip_code(unquote(raw).trim());
        if spec::is_list_item(raw) {
            s.sec_buf.push_str(" .");
            s.file_buf.push_str(" .");
        }
        s.sec_buf.push(' ');
        s.sec_buf.push_str(&clean);
        s.file_buf.push(' ');
        s.file_buf.push_str(&clean);
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — each blank-line paragraph is unitized: the run
    // before the first list item, and every list item with its continuations, is its own A/B/E unit
    fn on_pflush(&mut self, file: &str, para: &spec::Para) {
        let n = para.len();
        if n == 0 || self.gen.is_open() {
            return;
        }
        let first = &para.line[0];
        if spec::prose_heading_level(first) > 0 || spec::is_table_row(first) {
            return;
        }
        let mut ustart = 1usize;
        let mut units: Vec<(usize, usize)> = Vec::new();
        for i in 2..=n {
            if spec::is_list_item(&para.line[i - 1]) {
                units.push((ustart, i - 1));
                ustart = i;
            }
        }
        units.push((ustart, n));
        for (lo, hi) in units {
            let unit = unit_text(para, lo, hi);
            let ln = para.fnr[lo - 1];
            self.a_emdash(file, &unit.text, ln);
            self.b_phrases(file, &unit);
            self.e_rhythm(file, &unit.text, ln);
        }
    }
}

const EXEMPT: &str = "prose-tell-exempt:";

// spec: canon-kit/SPEC.md §check-prose-tells — assertion G's two vocabularies, each lowercased
// once; an empty set turns its half of G off
struct Absence {
    tokens: Vec<String>,
    openers: Vec<String>,
}

impl Absence {
    fn new(tokens: Vec<String>, openers: Vec<String>) -> Self {
        let low = |v: Vec<String>| -> Vec<String> {
            v.into_iter().filter(|s| !s.is_empty()).map(|s| s.to_lowercase()).collect()
        };
        Absence { tokens: low(tokens), openers: low(openers) }
    }

    fn is_placeholder(&self, line: &str) -> bool {
        let s = strip_emphasis(strip_marker(line));
        let s = strip_emphasis(s.strip_suffix('.').unwrap_or(s)).to_lowercase();
        self.tokens.contains(&s)
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — a member ends at a non-alphanumeric character,
    // and one ending in a space and `…` needs a word after the part before the `…`
    fn opens(&self, sentence: &str) -> bool {
        let lc = strip_emphasis(sentence).to_lowercase();
        self.openers.iter().any(|o| match o.strip_suffix('…').filter(|p| p.ends_with(' ')) {
            Some(head) => lc
                .strip_prefix(head)
                .is_some_and(|r| r.chars().next().is_some_and(|c| c.is_alphanumeric())),
            None => lc.starts_with(o.as_str()) && !lc[o.len()..].chars().next().is_some_and(|c| c.is_alphanumeric()),
        })
    }
}

fn strip_marker(s: &str) -> &str {
    let t = s.trim();
    if !spec::is_list_item(t) {
        return t;
    }
    let t = t.trim_start_matches(|c: char| c.is_ascii_digit());
    t[1..].trim_start()
}

fn strip_emphasis(s: &str) -> &str {
    s.trim_matches(|c| c == '*' || c == '_').trim()
}

#[derive(Default)]
struct AbsenceSection {
    ln: usize,
    title: String,
    valved: bool,
    body: Vec<String>,
    units: usize,
    gap: bool,
    code: bool,
}

impl AbsenceSection {
    fn add(&mut self, line: &str) {
        if self.gap || spec::is_list_item(line) {
            self.units += 1;
        }
        self.gap = false;
        self.body.push(line.to_string());
    }

    fn verdict(&self, vocab: &Absence) -> Option<&'static str> {
        if self.valved || self.code || self.body.is_empty() {
            return None;
        }
        if self.body.len() == 1 && vocab.is_placeholder(&self.body[0]) {
            return Some("a placeholder");
        }
        if self.units != 1 {
            return None;
        }
        let joined: Vec<&str> = self.body.iter().map(|l| strip_marker(l)).collect();
        let joined = joined.join(" ");
        let spans = spec::sentence_spans(&joined);
        match spans.as_slice() {
            [(s, e)] if vocab.opens(&joined[*s..*e]) => Some("one negative-existential sentence"),
            _ => None,
        }
    }
}

// spec: canon-kit/SPEC.md §check-prose-tells — assertion G: a section is a heading of any level
// to the next, and its body is its non-blank lines less comment-only lines and generated regions
fn g_absence(file: &str, text: &str, vocab: &Absence) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let raw: Vec<&str> = text.lines().collect();
    let mut flush = |sec: Option<AbsenceSection>| {
        if let Some(s) = sec {
            if let Some(what) = s.verdict(vocab) {
                out.push(format!(
                    "{}:{}: [G] absence section \"{}\" (its whole body is {})",
                    file, s.ln, s.title, what
                ));
            }
        }
    };
    let body = spec::front_matter_span(&raw);
    let mut fence = spec::Fence::with_tilde();
    let mut gen = spec::GenRegion::default();
    let mut comment = false;
    let mut cur: Option<AbsenceSection> = None;
    for (i, line) in raw.iter().enumerate() {
        let marked = line.contains(EXEMPT);
        if i < body {
            continue;
        }
        if gen.is_open() {
            gen.holds(line);
            continue;
        }
        if let Some(s) = cur.as_mut() {
            s.valved |= marked;
        }
        if comment {
            comment = !line.contains("-->");
            continue;
        }
        // spec: canon-kit/SPEC.md §The shared spec adapters — the fence is stepped on every line,
        // a block above the first heading included, or its closer would read as an opener
        if fence.delimits(line) {
            if let Some(s) = cur.as_mut() {
                s.code = true;
            }
            continue;
        }
        if fence.is_open() {
            continue;
        }
        if gen.holds(line) {
            continue;
        }
        if spec::prose_heading_level(line) > 0 {
            flush(cur.take());
            let above = i > 0 && raw[i - 1].contains(EXEMPT);
            cur = Some(AbsenceSection {
                ln: i + 1,
                title: line.trim_start().trim_start_matches('#').trim().to_string(),
                valved: marked || above,
                gap: true,
                ..AbsenceSection::default()
            });
            continue;
        }
        let Some(s) = cur.as_mut() else { continue };
        let t = line.trim();
        if t.is_empty() {
            s.gap = true;
            continue;
        }
        if t.starts_with("<!--") {
            if !t.contains("-->") {
                comment = true;
                continue;
            }
            if t.ends_with("-->") {
                continue;
            }
        }
        s.add(line);
    }
    flush(cur.take());
    out
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — the scanned surfaces are the consumer's
    // glob sets; both empty means nothing scanned, the unconfigured-consumer no-op
    let corpus = |knob: &str| -> Result<Vec<String>, Fault> {
        let globs = walk::knob_array(knob).map_err(Fault::refused)?;
        let mut files: Vec<String> = Vec::new();
        if !globs.is_empty() {
            for p in walk::glob_corpus(Path::new(root), &globs).map_err(Fault::input)? {
                files.push(p.display().to_string());
            }
        }
        files.sort();
        files.dedup();
        Ok(files)
    };
    let files = corpus("CANON_KIT_PROSE_TELL_GLOBS")?;
    let absence = corpus("CANON_KIT_PROSE_TELL_ABSENCE_GLOBS")?;
    if files.is_empty() && absence.is_empty() {
        println!("PROSE-TELLS: clean (not applicable: 0 configured surface(s); nothing scanned)");
        return Ok(0);
    }

    let phrases: Vec<(String, String)> = crate::spec::vocabulary("CANON_KIT_PROSE_TELL_PHRASES", "CANON_KIT_PROSE_TELL_PHRASES_EXTRA").map_err(Fault::refused)?
        .into_iter()
        .filter(|p| !p.trim().is_empty())
        .map(|p| {
            let low = p.split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase();
            (p, low)
        })
        .collect();
    let allow: Vec<String> = crate::spec::vocabulary("CANON_KIT_PROSE_TELL_ABBR_ALLOW", "CANON_KIT_PROSE_TELL_ABBR_ALLOW_EXTRA").map_err(Fault::refused)?
        .into_iter()
        .filter(|a| !a.is_empty())
        .collect();

    let threshold = |name: &str| -> Result<(String, f64), Fault> {
        let raw = walk::knob_refused(name)?;
        let n = spec::knob_number(name, &raw)?;
        Ok((raw, n))
    };
    let (emdash_max_raw, emdash_max) = threshold("CANON_KIT_PROSE_TELL_EMDASH_MAX")?;
    let (contrast_max_raw, contrast_max) = threshold("CANON_KIT_PROSE_TELL_CONTRAST_MAX")?;
    let (tricolon_max_raw, tricolon_max) = threshold("CANON_KIT_PROSE_TELL_TRICOLON_MAX")?;
    let th = Thresholds {
        emdash_max,
        emdash_max_raw,
        contrast_max,
        contrast_max_raw,
        rhythm_min: threshold("CANON_KIT_PROSE_TELL_RHYTHM_MIN_SENTENCES")?.1,
        rhythm_cv_min: threshold("CANON_KIT_PROSE_TELL_RHYTHM_CV_MIN")?.1,
        tricolon_max,
        tricolon_max_raw,
        tricolon_per_words: spec::knob_int_or_off("CANON_KIT_PROSE_TELL_TRICOLON_PER_WORDS")?,
        abbr_min: spec::knob_int_or_off("CANON_KIT_PROSE_TELL_ABBR_MIN_LEN")?,
    };

    let contrast_re = Ere::compile("not[^.]*(—|, but)[^.]*it('s| is)")
        .map_err(|e| Fault::tool(format!("the contrast-cadence expression failed to compile: {}", e)))?;
    let tricolon_re = Ere::compile("[A-Za-z][^,.]*, [^,.]*, and [^,.]*[A-Za-z]")
        .map_err(|e| Fault::tool(format!("the tricolon expression failed to compile: {}", e)))?;

    let mut findings: Vec<String> = Vec::new();
    // spec: canon-kit/SPEC.md §check-prose-tells — the walk runs per file, because assertion D
    // is an in-file assertion and a shared walk would pool every file's tokens into one buffer
    for f in &files {
        let mut sink = Sink {
            th: &th,
            contrast_re: &contrast_re,
            tricolon_re: &tricolon_re,
            phrases: &phrases,
            allow: &allow,
            out: Vec::new(),
            sec_startline: 1,
            sec_buf: String::new(),
            file_buf: String::new(),
            gen: spec::GenRegion::default(),
        };
        spec::walk_prose(std::slice::from_ref(f), &[EXEMPT], spec::ProseReader { tilde: true, front_matter: true }, &mut sink).map_err(Fault::input)?;
        sink.flush_section(f);
        sink.flush_file(f);
        findings.extend(sink.out);
    }
    let vocab = Absence::new(
        crate::spec::vocabulary("CANON_KIT_PROSE_TELL_ABSENCE_TOKENS", "CANON_KIT_PROSE_TELL_ABSENCE_TOKENS_EXTRA").map_err(Fault::refused)?,
        crate::spec::vocabulary("CANON_KIT_PROSE_TELL_ABSENCE_OPENERS", "CANON_KIT_PROSE_TELL_ABSENCE_OPENERS_EXTRA").map_err(Fault::refused)?,
    );
    let mut absent: Vec<String> = Vec::new();
    for f in &absence {
        absent.extend(g_absence(f, &spec::read_text(Path::new(f)).map_err(Fault::input)?, &vocab));
    }

    findings.retain(|l| !l.trim().is_empty());
    findings.sort();
    findings.dedup();
    if !findings.is_empty() || !absent.is_empty() {
        println!(
            "check-prose-tells: {} mechanical AI-prose tell(s) across {} configured surface(s) and {} absence surface(s):",
            findings.len() + absent.len(),
            files.len(),
            absence.len()
        );
        for l in findings.iter().chain(&absent) {
            println!("{}", l);
        }
        if !findings.is_empty() {
            println!("  help: rewrite the flagged prose — break the em-dash-dense paragraph, cut the throat-clearing opener, vary sentence length, spell out the abbreviation once, thin the contrast/tricolon cadence — or, for a deliberate keep, tag '<!-- prose-tell-exempt: <reason> -->' on the flagged line or directly above it (a reason is mandatory). Thresholds are the CANON_KIT_PROSE_TELL_* knobs (canon-kit/SPEC.md §Layout and configuration).");
        }
        if !absent.is_empty() {
            println!("  help: delete the body so the heading stands alone, or, where a reader must tell considered-and-none from unfilled, keep the token and tag '<!-- prose-tell-exempt: <reason> -->' on the heading or the body.");
        }
        return Ok(1);
    }
    println!(
        "PROSE-TELLS: clean ({} configured surface(s), {} absence surface(s); no mechanical AI-prose tell tripped)",
        files.len(),
        absence.len()
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn abbreviations(buf: &str, min: &str) -> Vec<String> {
        let th = Thresholds {
            emdash_max: 0.0,
            emdash_max_raw: String::new(),
            contrast_max: 0.0,
            contrast_max_raw: String::new(),
            rhythm_min: 0.0,
            rhythm_cv_min: 0.0,
            tricolon_max: 0.0,
            tricolon_max_raw: String::new(),
            tricolon_per_words: None,
            abbr_min: (min != "off").then(|| min.parse().expect("a validated value")),
        };
        let re = Ere::compile("x").expect("compiles");
        let mut sink = Sink {
            th: &th,
            contrast_re: &re,
            tricolon_re: &re,
            phrases: &[],
            allow: &[],
            out: Vec::new(),
            sec_startline: 1,
            sec_buf: String::new(),
            file_buf: buf.to_string(),
            gen: spec::GenRegion::default(),
        };
        sink.flush_file("f.md");
        sink.out
            .iter()
            .map(|l| l.split('"').nth(1).unwrap_or("").to_string())
            .collect()
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — assertion D reads all-caps tokens at least
    // CANON_KIT_PROSE_TELL_ABBR_MIN_LEN long, and `off` skips it
    #[test]
    fn the_abbreviation_floor_is_the_knob_and_off_skips_the_assertion() {
        let buf = " An OK run, a TLA, and a K8S node. ";
        assert_eq!(abbreviations(buf, "2"), vec!["OK", "TLA", "K8S"]);
        assert_eq!(abbreviations(buf, "3"), vec!["TLA", "K8S"]);
        assert!(abbreviations(buf, "off").is_empty());
    }

    fn words(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn bundled() -> Absence {
        Absence::new(
            words(&["none", "n/a", "nothing", "-", "—"]),
            words(&["none", "nothing", "there is no", "there are no", "not applicable", "n/a", "no …"]),
        )
    }

    fn absent_lines(text: &str) -> Vec<String> {
        g_absence("f.md", text, &bundled())
            .iter()
            .map(|l| l.split(": ").next().unwrap_or("").to_string())
            .collect()
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — assertion G's boundary: a placeholder or one
    // negative-existential sentence reds; a heading alone, a reason, a list, code, a generated
    // region and the valve stay clean
    #[test]
    fn an_absence_section_is_a_lone_placeholder_or_one_negative_sentence() {
        let text = "# T\n\n## A\n\nThere are no known limitations.\n\n## B\n\n- *None.*\n\n## C\n\n## D\n\nNone. The kit reads no network.\n\n## E\n\n- No cache.\n- No lock.\n\n## F\n\n```\nnone\n```\n\n## G\n<!-- roster:begin -->\nNone.\n<!-- roster:end -->\n\n## H <!-- prose-tell-exempt: a declaration token -->\n\nNone.\n\n### I\n\nNobody reads it.\n\n### J\n\n<!-- a note -->\nNo network access is made.\n";
        assert_eq!(absent_lines(text), vec!["f.md:3", "f.md:7", "f.md:41"]);
    }

    #[test]
    fn a_placeholder_is_the_reduced_line_and_an_opener_ends_at_a_word() {
        let v = bundled();
        assert!(v.is_placeholder("- None"));
        assert!(v.is_placeholder("**N/A**."));
        assert!(v.is_placeholder("—"));
        assert!(v.is_placeholder("1. nothing"));
        assert!(!v.is_placeholder("None yet"));
        assert!(v.opens("No known issues"));
        assert!(v.opens("*Nothing* applies"));
        assert!(!v.opens("Nonetheless it runs"));
        assert!(!v.opens("Notably it runs"));
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — an opener ending in a space and `…` needs a
    // word after its head, and an empty set turns its half of G off
    #[test]
    fn an_ellipsis_member_needs_a_word_and_an_empty_set_is_off() {
        let v = bundled();
        assert!(v.opens("No changes."));
        assert!(!v.opens("No-op builds are fast."));
        assert!(!v.opens("No"));
        let kein = Absence::new(Vec::new(), words(&["kein …"]));
        assert!(kein.opens("Kein Eintrag."));
        assert!(!kein.opens("No changes."));
        assert!(!kein.is_placeholder("None"));
    }

    fn phrase_lines(lines: &[&str]) -> Vec<String> {
        let th = Thresholds {
            emdash_max: 99.0,
            emdash_max_raw: String::new(),
            contrast_max: 0.0,
            contrast_max_raw: String::new(),
            rhythm_min: 99.0,
            rhythm_cv_min: 0.0,
            tricolon_max: 0.0,
            tricolon_max_raw: String::new(),
            tricolon_per_words: None,
            abbr_min: None,
        };
        let re = Ere::compile("x").expect("compiles");
        let phrases = vec![("That said".to_string(), "that said".to_string())];
        let mut sink = Sink {
            th: &th,
            contrast_re: &re,
            tricolon_re: &re,
            phrases: &phrases,
            allow: &[],
            out: Vec::new(),
            sec_startline: 1,
            sec_buf: String::new(),
            file_buf: String::new(),
            gen: spec::GenRegion::default(),
        };
        let mut para = spec::Para::default();
        for (i, l) in lines.iter().enumerate() {
            para.add(i + 1, l);
        }
        spec::ProseSink::on_pflush(&mut sink, "f.md", &para);
        sink.out.iter().map(|l| l.split(": ").next().unwrap_or("").to_string()).collect()
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — a phrase split at a wrap matches as it does
    // unwrapped, through indentation and block-quote markers, at the line it starts on; a code span
    // and a list-item boundary each part it
    #[test]
    fn a_phrase_wrapped_across_lines_is_read_at_its_first_line() {
        assert_eq!(phrase_lines(&["One line opens.", "Then that", "said ends it."]), vec!["f.md:2"]);
        assert_eq!(phrase_lines(&["- An item runs on.", "  Then that", "      said ends it."]), vec!["f.md:2"]);
        assert_eq!(phrase_lines(&["> A quote runs on.", "> Then that", ">   said ends it."]), vec!["f.md:2"]);
        assert_eq!(phrase_lines(&["> > Nested that", "> > said too."]), vec!["f.md:1"]);
        assert!(phrase_lines(&["A span `that", "said` is code."]).is_empty());
        assert!(phrase_lines(&["- An item ends on that", "- said opens the next."]).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — a phrase inside a longer word is no match, and the
    // search runs on past it
    #[test]
    fn a_phrase_is_matched_as_whole_words() {
        for clean in ["A cap that saidism holds.", "Of what said the owner.", "\u{e9}that said it.", "3that said it."] {
            assert!(phrase_lines(&[clean]).is_empty(), "{}", clean);
        }
        for hit in ["That said", "(that said)", "_that said_", "\u{2014}that said\u{2014}", "that said's"] {
            assert_eq!(phrase_lines(&[hit]), vec!["f.md:1"], "{}", hit);
        }
        assert_eq!(phrase_lines(&["Of what said the owner.", "That said, it ends."]), vec!["f.md:2"]);
    }

    #[test]
    fn a_quote_marker_is_a_gt_after_at_most_three_spaces() {
        assert_eq!(unquote("> a"), " a");
        assert_eq!(unquote("   >> a"), " a");
        assert_eq!(unquote("    > a"), "    > a");
        assert_eq!(unquote("a > b"), "a > b");
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — the rate never narrows the fixed count
    #[test]
    fn the_tricolon_rate_widens_by_whole_spans_and_off_is_the_fixed_count() {
        assert_eq!(tricolon_allowance(2.0, Some(100), 40), 2.0, "a section below N words keeps the fixed count");
        assert_eq!(tricolon_allowance(2.0, Some(100), 100), 2.0, "exactly N words earns one span");
        assert_eq!(tricolon_allowance(2.0, Some(100), 199), 2.0, "a part span earns nothing");
        assert_eq!(tricolon_allowance(2.0, Some(100), 300), 6.0, "a multiple of N earns that many spans");
        assert_eq!(tricolon_allowance(2.0, None, 300), 2.0, "off is the fixed count whatever the length");
        assert_eq!(tricolon_allowance(0.0, Some(10), 500), 0.0, "a zero count stays zero under the rate");
    }
}
