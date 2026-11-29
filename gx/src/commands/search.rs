//! `gx search`: classified, grouped, budgeted regex search.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use regex::Regex;

use crate::classify::{Kind, classify};
use crate::files::{TestFiles, display, is_rust, line_of, line_starts, read, walk};
use crate::idents::{identifiers_line, similar_words, word_at};
use crate::opts::{Opts, build_regex};
use crate::render::clip;
use crate::symbols::{Sym, innermost, parse};

use super::why::{Context, context};

pub struct Hit {
    pub line: usize,
    pub kind: Kind,
    pub sym: Option<usize>,
    pub test: bool,
    pub text: String,
    /// `cond` and `guard` lines, filled with `--why`.
    pub why: Vec<Context>,
    /// The first byte of the match the line was classified by.
    pub byte: usize,
    /// The word that the first match on the line lies inside, if any
    /// (spec 0002, section B).
    pub word: Option<String>,
}

pub struct FileHits {
    /// The file as walked.
    pub file: PathBuf,
    pub path: String,
    pub hits: Vec<Hit>,
    pub syms: Vec<Sym>,
    pub file_test: bool,
}

/// The match `start..end` without its leading and trailing whitespace, so
/// that `--why` starts from the code the match is on.
pub fn trimmed(src: &str, start: usize, end: usize) -> (usize, usize) {
    let m = &src[start..end];
    let t = m.trim_start();
    let s = start + (m.len() - t.len());
    let e = s + t.trim_end().len();
    if e > s {
        (s, e)
    } else {
        (start, end.max(start + 1))
    }
}

/// The hits of one pattern, and the number of files read as text.
pub fn search_one(
    re: &Regex,
    files: &[PathBuf],
    test_files: &TestFiles,
    why: bool,
) -> (Vec<FileHits>, usize) {
    let mut out = Vec::new();
    let mut searched = 0;
    for f in files {
        let Some(src) = read(f) else { continue };
        searched += 1;
        if !re.is_match(&src) {
            continue;
        }
        let starts = line_starts(&src);
        let lines: Vec<&str> = src.lines().collect();
        let file_test = test_files.is_test(f);
        let parsed = if is_rust(f) {
            parse(&src, file_test)
        } else {
            None
        };
        // Per line: the match of the lowest kind, as (kind, start, end).
        let mut per_line: BTreeMap<usize, (Kind, usize, usize)> = BTreeMap::new();
        // Per line: the first match, as (start, end).
        let mut first: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
        for m in re.find_iter(&src) {
            let line = line_of(&starts, m.start());
            first.entry(line).or_insert((m.start(), m.end()));
            let kind = match &parsed {
                Some(p) => classify(p.tree.root_node(), m.start(), m.end().max(m.start() + 1)),
                None => Kind::Text,
            };
            let e = per_line.entry(line).or_insert((kind, m.start(), m.end()));
            if kind < e.0 {
                *e = (kind, m.start(), m.end());
            }
        }
        let hits = per_line
            .into_iter()
            .map(|(line, (kind, byte, end))| {
                let syms: &[Sym] = parsed.as_ref().map(|p| p.syms.as_slice()).unwrap_or(&[]);
                let sym = innermost(syms, byte);
                let why = match &parsed {
                    Some(p) if why => {
                        let (s, e) = trimmed(&src, byte, end);
                        context(p.tree.root_node(), s, e, &lines)
                    }
                    _ => Vec::new(),
                };
                let word = first.get(&line).and_then(|&(s, e)| word_at(&src, s, e));
                Hit {
                    line,
                    kind,
                    sym,
                    test: sym.map(|i| syms[i].test).unwrap_or(file_test),
                    text: clip(lines.get(line - 1).unwrap_or(&"").trim(), 150),
                    why,
                    byte,
                    word,
                }
            })
            .collect();
        let syms = parsed.map(|p| p.syms).unwrap_or_default();
        out.push(FileHits {
            file: f.clone(),
            path: display(f),
            hits,
            syms,
            file_test,
        });
    }
    (out, searched)
}

/// The hits of one (file, enclosing symbol), test code apart.
pub struct Group<'a> {
    pub fh: &'a FileHits,
    pub sym: Option<usize>,
    pub hits: Vec<&'a Hit>,
    pub test: bool,
    no_def: bool,
}

/// One group per (file, enclosing symbol) of the hits that `shown` keeps.
/// Production code first, files holding a shown definition first, tests and
/// examples last, then by path and line.
pub fn build_groups<'a>(found: &'a [FileHits], shown: &dyn Fn(&Hit) -> bool) -> Vec<Group<'a>> {
    let mut groups: Vec<Group> = Vec::new();
    for fh in found {
        let no_def = !fh.hits.iter().any(|h| shown(h) && h.kind == Kind::Def);
        let mut last: Option<usize> = None;
        for h in fh.hits.iter().filter(|h| shown(h)) {
            match last {
                Some(i) if groups[i].sym == h.sym && groups[i].test == h.test => {
                    groups[i].hits.push(h)
                }
                _ => {
                    groups.push(Group {
                        fh,
                        sym: h.sym,
                        hits: vec![h],
                        test: h.test,
                        no_def,
                    });
                    last = Some(groups.len() - 1);
                }
            }
        }
    }
    groups.sort_by(|a, b| {
        (a.test, a.no_def, &a.fh.path, a.hits[0].line).cmp(&(
            b.test,
            b.no_def,
            &b.fh.path,
            b.hits[0].line,
        ))
    });
    groups
}

/// The text of a group: its file line when the (file, test) pair differs
/// from `last_file`, its symbol line, then its rows. With `why`, the hits
/// with their `cond` and `guard` lines in line order, each line once;
/// without, identical lines of the same kind collapsed.
pub fn group_block(g: &Group, last_file: Option<(&str, bool)>, why: bool) -> String {
    let mut block = String::new();
    if last_file != Some((g.fh.path.as_str(), g.test)) {
        let tag = if g.fh.file_test {
            "  (test/example file)"
        } else if g.test {
            "  (test code)"
        } else {
            ""
        };
        let _ = writeln!(block, "{}{tag}", g.fh.path);
    }
    match g.sym {
        Some(i) => {
            let s = &g.fh.syms[i];
            let _ = writeln!(
                block,
                "  {}  [{}-{}]",
                clip(&s.path, 110),
                s.start_line,
                s.end_line
            );
        }
        None => {
            let _ = writeln!(block, "  (top level)");
        }
    }
    if why {
        // A hit keeps its own kind, a guard wins over a cond.
        let mut rows: BTreeMap<usize, (&str, &str)> = BTreeMap::new();
        for h in &g.hits {
            for c in &h.why {
                let e = rows.entry(c.line).or_insert((c.tag, &c.text));
                if c.tag == "guard" {
                    *e = (c.tag, &c.text);
                }
            }
        }
        for h in &g.hits {
            rows.insert(h.line, (h.kind.name(), &h.text));
        }
        for (line, (k, t)) in rows {
            let _ = writeln!(block, "    {line:>5}  {k:<7} {t}");
        }
    } else {
        let mut seen: Vec<(Kind, &str, Vec<usize>)> = Vec::new();
        for h in &g.hits {
            match seen
                .iter_mut()
                .find(|(k, t, _)| *k == h.kind && *t == h.text)
            {
                Some((_, _, ls)) => ls.push(h.line),
                None => seen.push((h.kind, &h.text, vec![h.line])),
            }
        }
        for (k, t, ls) in seen {
            let nums: Vec<String> = ls.iter().map(|l| l.to_string()).collect();
            let _ = writeln!(block, "    {:>5}  {:<7} {}", nums.join(","), k.name(), t);
        }
    }
    block
}

/// `<p> (<n>), …` for at most 12 files, then `, +<K> files`.
pub fn omitted_list(omitted: &BTreeMap<String, usize>) -> String {
    let v: Vec<String> = omitted
        .iter()
        .take(12)
        .map(|(p, n)| format!("{p} ({n})"))
        .collect();
    let more = if omitted.len() > 12 {
        format!(", +{} files", omitted.len() - 12)
    } else {
        String::new()
    };
    format!("{}{more}", v.join(", "))
}

/// Renders one pattern's section. `idents` is the line of spec 0002,
/// section B (possibly empty), printed right after the header.
pub fn render_search(
    pattern: &str,
    found: &[FileHits],
    searched: usize,
    o: &Opts,
    budget: usize,
    idents: &str,
) -> String {
    let shown_kind = |k: Kind| match &o.kinds {
        Some(set) => set.contains(&k),
        None => o.all || !matches!(k, Kind::Comment | Kind::Str),
    };
    let shown =
        |h: &Hit| shown_kind(h.kind) && !(o.no_tests && h.test) && !(o.tests_only && !h.test);

    let mut by_kind: BTreeMap<Kind, usize> = BTreeMap::new();
    let (mut total, mut tests) = (0, 0);
    for fh in found {
        for h in &fh.hits {
            total += 1;
            *by_kind.entry(h.kind).or_default() += 1;
            if h.test {
                tests += 1;
            }
        }
    }
    let kinds: Vec<String> = by_kind
        .iter()
        .map(|(k, n)| format!("{} {n}", k.name()))
        .collect();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "/{pattern}/ — {total} lines in {} files [{}] (in test/example code: {tests}) · searched {searched} files",
        found.len(),
        kinds.join(", ")
    );
    out.push_str(idents);

    let mut hidden: BTreeMap<&'static str, usize> = BTreeMap::new();
    for fh in found {
        for h in fh.hits.iter().filter(|h| !shown(h)) {
            let key = if !shown_kind(h.kind) {
                h.kind.name()
            } else {
                "test"
            };
            *hidden.entry(key).or_default() += 1;
        }
    }
    let groups = build_groups(found, &shown);

    let mut omitted: BTreeMap<String, usize> = BTreeMap::new();
    let mut full = false;
    let mut last_file: Option<(&str, bool)> = None;
    for g in &groups {
        if full {
            *omitted.entry(g.fh.path.clone()).or_default() += g.hits.len();
            continue;
        }
        let block = group_block(g, last_file, o.why);
        if out.len() + block.len() > budget && last_file.is_some() {
            full = true;
            *omitted.entry(g.fh.path.clone()).or_default() += g.hits.len();
        } else {
            out.push_str(&block);
            last_file = Some((g.fh.path.as_str(), g.test));
        }
    }
    if !hidden.is_empty() {
        let v: Vec<String> = hidden.iter().map(|(k, n)| format!("{n} {k}")).collect();
        let _ = writeln!(
            out,
            "not listed: {} (--all, -k <kind> or drop --no-tests to list)",
            v.join(", ")
        );
    }
    if !omitted.is_empty() {
        let n: usize = omitted.values().sum();
        let _ = writeln!(
            out,
            "budget reached, {n} lines not shown: {}\n  narrow with a path, -k <kind>, --no-tests, or raise --budget",
            omitted_list(&omitted)
        );
    }
    out
}

/// A result set of at most this many hit lines is printed as if `--all` and
/// `--why` had been given (spec 0002, section A).
const SMALL: usize = 10;

pub fn cmd_search(o: &Opts) -> Result<String, String> {
    let mut patterns = o.patterns.clone();
    let mut paths = o.args.clone();
    if patterns.is_empty() {
        if paths.is_empty() {
            return Err("search needs a pattern".into());
        }
        patterns.push(paths.remove(0));
    }
    if paths.is_empty() {
        paths.push(".".into());
    }
    let files = walk(&paths);
    let test_files = TestFiles::for_paths(&paths);
    let budget = o.budget.unwrap_or(6000) / patterns.len();
    let mut out = String::new();
    for p in &patterns {
        let re = build_regex(p, o)?;
        let (mut found, searched) = search_one(&re, &files, &test_files, o.why);
        let n: usize = found.iter().map(|f| f.hits.len()).sum();
        let mut eo = o.clone();
        if n <= SMALL && !o.brief {
            eo.all = true;
            eo.why = true;
        }
        if eo.why && !o.why {
            // Read again, with `cond` and `guard` lines, only the files hit.
            let hit: Vec<PathBuf> = found.iter().map(|f| f.file.clone()).collect();
            found = search_one(&re, &hit, &test_files, true).0;
        }
        let mut matched: BTreeMap<String, usize> = BTreeMap::new();
        for h in found.iter().flat_map(|f| &f.hits) {
            if let Some(w) = &h.word {
                *matched.entry(w.clone()).or_default() += 1;
            }
        }
        let idents = identifiers_line(&matched, |w| {
            similar_words(w, files.iter().filter_map(|f| read(f)))
        });
        out.push_str(&render_search(p, &found, searched, &eo, budget, &idents));
    }
    Ok(out)
}
