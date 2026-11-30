//! `gx search`: classified, grouped, budgeted regex search.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use regex::Regex;

use crate::classify::{Kind, classify};
use crate::files::{TestFiles, display, line_of, line_starts, missing, read, walk};
use crate::idents::{identifiers_line, similar_words_with, word_at};
use crate::lang;
use crate::opts::Opts;
use crate::par;
use crate::reading::{Choice, choose};
use crate::render::{WIDTH, clip, cut, missing_notes, note_lines, note_lines_stderr};
use crate::symbols::{Sym, innermost, parse};

use super::why::{Context, context};

pub struct Hit {
    pub line: usize,
    pub kind: Kind,
    pub sym: Option<usize>,
    pub test: bool,
    /// The line's text, trimmed and cut at the row width.
    pub text: String,
    /// `cond` and `guard` lines, filled with `--why`.
    pub why: Vec<Context>,
    /// The first byte of the match the line was classified by.
    pub byte: usize,
    /// The byte after that match.
    pub end: usize,
    /// The word that the first match on the line lies inside, if any
    /// (spec 0002, section B).
    pub word: Option<String>,
}

/// What `search` reads: a file, or standard input (spec 0004, section G).
#[derive(Clone)]
pub enum Input {
    File(PathBuf),
    Stdin(String),
}

impl Input {
    /// The text, if it can be read as text.
    pub fn text(&self) -> Option<String> {
        match self {
            Input::File(f) => read(f),
            Input::Stdin(s) => Some(s.clone()),
        }
    }

    /// The name shown for it.
    pub fn path(&self) -> String {
        match self {
            Input::File(f) => display(f),
            Input::Stdin(_) => "(stdin)".into(),
        }
    }
}

pub struct FileHits {
    pub path: String,
    /// The whole text, for context lines.
    pub src: String,
    pub hits: Vec<Hit>,
    pub syms: Vec<Sym>,
    pub file_test: bool,
    /// The `cond` and `guard` lines of each hit, computed while the file
    /// was parsed in case the result is small and they are printed, so
    /// that the file is not read or parsed again (spec 0007, section C).
    pub why_later: Option<Vec<Vec<Context>>>,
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

/// How [`search_sets`] reads its inputs.
pub struct Scan<'a> {
    /// Fill the `cond` and `guard` lines of each hit.
    pub why: bool,
    /// `-v`: the hits are the lines that no pattern matches.
    pub invert: bool,
    /// Parse code files to classify hits and find their symbols.
    pub classify: bool,
    /// Compute the `cond` and `guard` lines of the hits for [`fill_why`]
    /// while a set has at most [`SMALL`] hit lines.
    pub why_later: bool,
    /// Keep the text of the files hit, for context lines and `--plain`;
    /// without it, a file's text is dropped once its hits are read.
    pub keep_src: bool,
    /// `--not`: hit lines matching one of these are dropped.
    pub not: &'a [Regex],
    /// The row width (spec 0004, section I).
    pub width: usize,
}

/// What [`search_sets`] found for one set of patterns.
pub struct Found {
    pub files: Vec<FileHits>,
    /// The number of inputs read as text.
    pub searched: usize,
    /// The number of hit lines dropped by `--not`.
    pub dropped: usize,
}

/// For each set of patterns of `sets`, its hits in `inputs`: a line is a
/// hit when one pattern of the set matches on it (with `-v`, when none
/// does). Also, for each regex of `probes`, whether it matches on a line of
/// at least one input. Each input is read, matched and parsed once for all
/// the sets, on several threads; its text is dropped as soon as its hits
/// are read, unless they need it (spec 0007, sections B and C).
pub fn search_sets(
    sets: &[&[Regex]],
    probes: &[&Regex],
    inputs: &[Input],
    test_files: &TestFiles,
    sc: &Scan,
) -> (Vec<Found>, Vec<bool>) {
    // Per set: the number of hit lines found so far, on any thread.
    let counts: Vec<AtomicUsize> = sets.iter().map(|_| AtomicUsize::new(0)).collect();
    let per_input = par::map(inputs, |input| {
        let src = input.text()?;
        let hit: Vec<bool> = probes.iter().map(|re| matches_a_line(re, &src)).collect();
        Some((
            hit,
            search_input(sets, input, &src, test_files, sc, &counts),
        ))
    });
    let mut out: Vec<Found> = sets
        .iter()
        .map(|_| Found {
            files: Vec::new(),
            searched: 0,
            dropped: 0,
        })
        .collect();
    let mut matched = vec![false; probes.len()];
    for (hit, per_set) in per_input.into_iter().flatten() {
        for (m, h) in matched.iter_mut().zip(hit) {
            *m |= h;
        }
        for (found, (fh, dropped)) in out.iter_mut().zip(per_set) {
            found.searched += 1;
            found.dropped += dropped;
            found.files.extend(fh);
        }
    }
    (out, matched)
}

/// The hits of each set of `sets` in one input of text `src`, and the
/// number of hit lines `--not` dropped; `counts` are the hit lines found
/// so far per set.
fn search_input(
    sets: &[&[Regex]],
    input: &Input,
    src: &str,
    test_files: &TestFiles,
    sc: &Scan,
    counts: &[AtomicUsize],
) -> Vec<(Option<FileHits>, usize)> {
    let matched: Vec<bool> = sets
        .iter()
        .map(|res| sc.invert || res.iter().any(|re| re.is_match(src)))
        .collect();
    if !matched.iter().any(|&m| m) {
        return sets.iter().map(|_| (None, 0)).collect();
    }
    let starts = line_starts(src);
    let lines: Vec<&str> = src.lines().collect();
    let (file_test, language) = match input {
        Input::File(f) => (test_files.is_test(f), lang::of_path(f)),
        Input::Stdin(_) => (false, None),
    };
    let parsed = match language {
        Some(l) if sc.classify && !sc.invert => parse(l, src, file_test).map(|p| (l, p)),
        _ => None,
    };
    let dropped_by_not = |line: usize| {
        let t = lines.get(line - 1).unwrap_or(&"");
        sc.not.iter().any(|n| n.is_match(t))
    };
    let mut out = Vec::new();
    for ((res, &matched), count) in sets.iter().zip(&matched).zip(counts) {
        if !matched {
            out.push((None, 0));
            continue;
        }
        let mut dropped = 0;
        let mut hits = Vec::new();
        if sc.invert {
            for (i, l) in lines.iter().enumerate() {
                if res.iter().any(|re| re.is_match(l)) {
                    continue;
                }
                if dropped_by_not(i + 1) {
                    dropped += 1;
                    continue;
                }
                hits.push(Hit {
                    line: i + 1,
                    kind: Kind::Text,
                    sym: None,
                    test: file_test,
                    text: cut(l.trim(), sc.width),
                    why: Vec::new(),
                    byte: starts[i],
                    end: starts[i],
                    word: None,
                });
            }
        } else {
            // Per line: the match of the lowest kind, as (kind, start, end).
            let mut per_line: BTreeMap<usize, (Kind, usize, usize)> = BTreeMap::new();
            // Per line: the first match, as (start, end).
            let mut first: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
            for re in res.iter() {
                for m in re.find_iter(src) {
                    let line = line_of(&starts, m.start());
                    // Spec 0005, section E: a final newline does not begin
                    // one more line.
                    if line > lines.len() {
                        continue;
                    }
                    let f = first.entry(line).or_insert((m.start(), m.end()));
                    if m.start() < f.0 {
                        *f = (m.start(), m.end());
                    }
                    let kind = match &parsed {
                        Some((l, p)) => {
                            classify(l, p.tree.root_node(), m.start(), m.end().max(m.start() + 1))
                        }
                        None => Kind::Text,
                    };
                    let e = per_line.entry(line).or_insert((kind, m.start(), m.end()));
                    if kind < e.0 {
                        *e = (kind, m.start(), m.end());
                    }
                }
            }
            for (line, (kind, byte, end)) in per_line {
                if dropped_by_not(line) {
                    dropped += 1;
                    continue;
                }
                let syms: &[Sym] = parsed
                    .as_ref()
                    .map(|(_, p)| p.syms.as_slice())
                    .unwrap_or(&[]);
                let sym = innermost(syms, byte);
                let why = match &parsed {
                    Some((l, p)) if sc.why => {
                        let (s, e) = trimmed(src, byte, end);
                        context(l, p.tree.root_node(), s, e, &lines, sc.width)
                    }
                    _ => Vec::new(),
                };
                let word = first.get(&line).and_then(|&(s, e)| word_at(src, s, e));
                hits.push(Hit {
                    line,
                    kind,
                    sym,
                    test: sym.map(|i| syms[i].test).unwrap_or(file_test),
                    text: cut(lines.get(line - 1).unwrap_or(&"").trim(), sc.width),
                    why,
                    byte,
                    end,
                    word,
                });
            }
        }
        if hits.is_empty() {
            out.push((None, dropped));
            continue;
        }
        // A set whose hit lines, on all threads, are past SMALL so far is
        // not small: its `cond` and `guard` lines are not needed.
        let before = count.fetch_add(hits.len(), Ordering::Relaxed);
        let why_later = match &parsed {
            Some((l, p)) if sc.why_later && before + hits.len() <= SMALL => Some(
                hits.iter()
                    .map(|h| {
                        let (s, e) = trimmed(src, h.byte, h.end);
                        context(l, p.tree.root_node(), s, e, &lines, sc.width)
                    })
                    .collect(),
            ),
            _ => None,
        };
        let syms = parsed
            .as_ref()
            .map(|(_, p)| p.syms.clone())
            .unwrap_or_default();
        out.push((
            Some(FileHits {
                path: input.path(),
                src: if sc.keep_src {
                    src.to_string()
                } else {
                    String::new()
                },
                hits,
                syms,
                file_test,
                why_later,
            }),
            dropped,
        ));
    }
    out
}

/// Gives the hits of `files` the `cond` and `guard` lines that
/// [`search_sets`] computed for them.
fn fill_why(files: &mut [FileHits]) {
    for fh in files.iter_mut() {
        let Some(why) = fh.why_later.take() else {
            continue;
        };
        for (h, w) in fh.hits.iter_mut().zip(why) {
            h.why = w;
        }
    }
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

/// One row: the line number(s), the tag, and the text; a row whose text is
/// empty ends after its tag (spec 0004, section D).
fn row(nums: &str, tag: &str, text: &str) -> String {
    if text.is_empty() {
        format!("    {nums:>5}  {tag}\n")
    } else {
        format!("    {nums:>5}  {tag:<7} {text}\n")
    }
}

/// The text of a group: its file line when the (file, test) pair differs
/// from `last_file`, its symbol line, then its rows. With `in_order`, the
/// hits with their `cond`, `guard` and `ctx` lines in line order, each line
/// once; without, identical lines of the same kind collapsed. `ctx` are the
/// group's context lines (spec 0004, section D), cut at `width`.
pub fn group_block(
    g: &Group,
    last_file: Option<(&str, bool)>,
    in_order: bool,
    ctx: &[usize],
    width: usize,
) -> String {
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
    if in_order {
        // A hit keeps its own kind, a guard wins over a cond, and both win
        // over a context line.
        let mut rows: BTreeMap<usize, (&str, String)> = BTreeMap::new();
        if !ctx.is_empty() {
            let lines: Vec<&str> = g.fh.src.lines().collect();
            for &l in ctx {
                let t = cut(lines.get(l - 1).unwrap_or(&"").trim(), width);
                rows.insert(l, ("ctx", t));
            }
        }
        for h in &g.hits {
            for c in &h.why {
                let e = rows.entry(c.line).or_insert((c.tag, c.text.clone()));
                if e.0 == "ctx" || c.tag == "guard" {
                    *e = (c.tag, c.text.clone());
                }
            }
        }
        for h in &g.hits {
            rows.insert(h.line, (h.kind.name(), h.text.clone()));
        }
        for (line, (k, t)) in rows {
            block.push_str(&row(&line.to_string(), k, &t));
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
            block.push_str(&row(&nums.join(","), k.name(), t));
        }
    }
    block
}

/// The context lines of each group, in the order of `groups`: the lines
/// within `before` and `after` of its hits, inside the file, that are not
/// a hit listed in a group of the same file and that no earlier group took.
fn context_lines(groups: &[Group], before: usize, after: usize) -> Vec<Vec<usize>> {
    let mut listed: HashMap<&str, BTreeSet<usize>> = HashMap::new();
    for g in groups {
        listed
            .entry(g.fh.path.as_str())
            .or_default()
            .extend(g.hits.iter().map(|h| h.line));
    }
    let mut taken: HashMap<&str, BTreeSet<usize>> = HashMap::new();
    let mut out = Vec::new();
    for g in groups {
        let n = g.fh.src.lines().count();
        let hits = &listed[g.fh.path.as_str()];
        let taken = taken.entry(g.fh.path.as_str()).or_default();
        let mut mine = BTreeSet::new();
        for h in &g.hits {
            let a = h.line.saturating_sub(before).max(1);
            let b = (h.line + after).min(n);
            for l in a..=b {
                if !hits.contains(&l) && taken.insert(l) {
                    mine.insert(l);
                }
            }
        }
        out.push(mine.into_iter().collect());
    }
    out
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

/// Renders one pattern's section. `idents` is printed right after the
/// header: the `note:` lines of spec 0005, then the line of spec 0002,
/// section B (either possibly empty).
pub fn render_search(
    pattern: &str,
    found: &Found,
    o: &Opts,
    budget: usize,
    idents: &str,
) -> String {
    let width = o.width.unwrap_or(WIDTH);
    let found_files = &found.files;
    let shown_kind = |k: Kind| match &o.kinds {
        Some(set) => set.contains(&k),
        None => o.all || !matches!(k, Kind::Comment | Kind::Str),
    };
    let shown =
        |h: &Hit| shown_kind(h.kind) && !(o.no_tests && h.test) && !(o.tests_only && !h.test);

    let mut by_kind: BTreeMap<Kind, usize> = BTreeMap::new();
    let (mut total, mut tests) = (0, 0);
    for fh in found_files {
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
    let _ = write!(
        out,
        "/{pattern}/{} — {total} lines in {} files [{}] (in test/example code: {tests}) · searched {} files",
        if o.invert { " -v" } else { "" },
        found_files.len(),
        kinds.join(", "),
        found.searched
    );
    if found.dropped > 0 {
        let _ = write!(out, " · {} lines dropped by --not", found.dropped);
    }
    out.push('\n');
    out.push_str(idents);

    if o.files_only {
        // Spec 0004, section F: one line per file, in path order.
        let mut left = 0;
        for (i, fh) in found_files.iter().enumerate() {
            let line = format!("{}  ({})\n", fh.path, fh.hits.len());
            if left > 0 || (i > 0 && out.len() + line.len() > budget) {
                left += 1;
            } else {
                out.push_str(&line);
            }
        }
        if left > 0 {
            let _ = writeln!(out, "budget reached, {left} files not shown");
        }
        return out;
    }

    let mut hidden: BTreeMap<&'static str, usize> = BTreeMap::new();
    for fh in found_files {
        for h in fh.hits.iter().filter(|h| !shown(h)) {
            let key = if !shown_kind(h.kind) {
                h.kind.name()
            } else {
                "test"
            };
            *hidden.entry(key).or_default() += 1;
        }
    }
    let groups = build_groups(found_files, &shown);
    let (before, after) = (o.before.unwrap_or(0), o.after.unwrap_or(0));
    let with_ctx = before > 0 || after > 0;
    let ctx = if with_ctx {
        context_lines(&groups, before, after)
    } else {
        vec![Vec::new(); groups.len()]
    };

    let mut omitted: BTreeMap<String, usize> = BTreeMap::new();
    let mut full = false;
    let mut last_file: Option<(&str, bool)> = None;
    for (g, ctx) in groups.iter().zip(&ctx) {
        if full {
            *omitted.entry(g.fh.path.clone()).or_default() += g.hits.len();
            continue;
        }
        let block = group_block(g, last_file, o.why || with_ctx, ctx, width);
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

/// `--plain` (spec 0004, section H): `path:line:text` for a hit and
/// `path-line-text` for a context line, `--` between blocks that are not
/// adjacent when context was asked for. Returns standard output and
/// standard error.
fn render_plain(found: &Found, o: &Opts) -> (String, String) {
    let with_ctx = o.before.is_some() || o.after.is_some();
    let (before, after) = (o.before.unwrap_or(0), o.after.unwrap_or(0));
    // Each output line, with whether it is a line of a file.
    let mut rows: Vec<(bool, String)> = Vec::new();
    for fh in &found.files {
        let hits: BTreeSet<usize> = fh
            .hits
            .iter()
            .filter(|h| !(o.no_tests && h.test) && !(o.tests_only && !h.test))
            .map(|h| h.line)
            .collect();
        if hits.is_empty() {
            continue;
        }
        let lines: Vec<&str> = fh.src.lines().collect();
        let mut all = hits.clone();
        for &l in &hits {
            let a = l.saturating_sub(before).max(1);
            let b = (l + after).min(lines.len());
            all.extend(a..=b);
        }
        let mut prev: Option<usize> = None;
        for l in all {
            let gap = match prev {
                Some(p) => l > p + 1,
                None => !rows.is_empty(),
            };
            if with_ctx && gap {
                rows.push((false, "--\n".into()));
            }
            let sep = if hits.contains(&l) { ':' } else { '-' };
            let t = lines.get(l - 1).unwrap_or(&"");
            rows.push((true, format!("{}{sep}{l}{sep}{t}\n", fh.path)));
            prev = Some(l);
        }
    }
    let mut out = String::new();
    let mut err = String::new();
    for (i, (_, r)) in rows.iter().enumerate() {
        if let Some(b) = o.budget {
            if out.len() + r.len() > b {
                let n = rows[i..].iter().filter(|(line, _)| *line).count();
                err = format!("gx: budget reached, {n} lines not shown\n");
                break;
            }
        }
        out.push_str(r);
    }
    (out, err)
}

/// A result set of at most this many hit lines is printed as if `--all` and
/// `--why` had been given (spec 0002, section A).
const SMALL: usize = 10;

/// Whether `re` matches on at least one line of `src` (spec 0005,
/// sections A and E).
fn matches_a_line(re: &Regex, src: &str) -> bool {
    if !re.is_match(src) {
        return false;
    }
    let starts = line_starts(src);
    let n = src.lines().count();
    re.find_iter(src).any(|m| line_of(&starts, m.start()) <= n)
}

/// What `search` prints: standard output, standard error, and whether it
/// failed because none of the paths named exists (spec 0005, section B).
pub struct SearchOut {
    pub out: String,
    pub err: String,
    pub failed: bool,
}

/// Runs `search`.
pub fn cmd_search(o: &Opts) -> Result<SearchOut, String> {
    let mut patterns = o.patterns.clone();
    let mut paths = o.args.clone();
    if patterns.is_empty() {
        if paths.is_empty() {
            return Err("search needs a pattern".into());
        }
        patterns.push(paths.remove(0));
    } else if let Some(k) = o.before_first_e {
        // Spec 0005, section C: before the first `-e`, an argument that is
        // not an existing file or directory is a pattern.
        let (before, after) = paths.split_at(k.min(paths.len()));
        let (pats, mut kept): (Vec<String>, Vec<String>) = before
            .iter()
            .cloned()
            .partition(|a| a != "-" && !Path::new(a).exists());
        kept.extend_from_slice(after);
        patterns.splice(0..0, pats);
        paths = kept;
    }
    let stdin = paths.iter().any(|p| p == "-");
    if stdin && paths.len() > 1 {
        return Err("- cannot be combined with other paths".into());
    }
    let gone = missing(&paths);
    let failed = !paths.is_empty() && gone.len() == paths.len();
    let (inputs, test_files) = if stdin {
        let mut buf = Vec::new();
        std::io::stdin()
            .read_to_end(&mut buf)
            .map_err(|e| format!("cannot read standard input: {e}"))?;
        let text = String::from_utf8_lossy(&buf).into_owned();
        (vec![Input::Stdin(text)], TestFiles::for_paths(&[]))
    } else {
        if paths.is_empty() {
            paths.push(".".into());
        }
        let files = walk(&paths, &o.filter);
        (
            files.into_iter().map(Input::File).collect::<Vec<_>>(),
            TestFiles::for_paths(&paths),
        )
    };
    let width = o.width.unwrap_or(WIDTH);
    // Spec 0005, section A: each pattern is read on its own. Its first
    // reading is searched for at once; only a pattern whose first reading
    // matches no line is tried under its other readings, reading the files
    // again (spec 0007, section C).
    let firsts: Vec<Regex> = patterns
        .iter()
        .map(|p| choose(p, o.fixed, o.word, o.ignore_case, |_| true).regex)
        .collect();
    let probes: Vec<&Regex> = firsts.iter().collect();
    let choose_all = |matched: &[bool]| -> Vec<Choice> {
        patterns
            .iter()
            .zip(matched)
            .map(|(p, &first_matched)| {
                let mut first = true;
                choose(p, o.fixed, o.word, o.ignore_case, |re| {
                    if std::mem::take(&mut first) {
                        return first_matched;
                    }
                    par::any(&inputs, |i| {
                        i.text().is_some_and(|src| matches_a_line(re, &src))
                    })
                })
            })
            .collect()
    };
    // Whether pattern `k` is read otherwise than by its first reading.
    let other = |choices: &[Choice], k: usize| choices[k].regex.as_str() != firsts[k].as_str();
    // The notes of a section: the pattern's own, those of `--not`, those
    // of the missing paths.
    let notes = |note: &Option<String>| -> Vec<String> {
        let mut v: Vec<String> = note.iter().cloned().collect();
        v.extend(o.not_notes.iter().cloned());
        v.extend(missing_notes(&gone));
        v
    };
    if o.plain {
        let scan = Scan {
            why: false,
            invert: o.invert,
            classify: o.no_tests || o.tests_only,
            why_later: false,
            keep_src: true,
            not: &o.not,
            width: 0,
        };
        let (mut founds, matched) = search_sets(&[&firsts], &probes, &inputs, &test_files, &scan);
        let choices = choose_all(&matched);
        if (0..patterns.len()).any(|k| other(&choices, k)) {
            let res: Vec<Regex> = choices.iter().map(|c| c.regex.clone()).collect();
            founds = search_sets(&[&res], &[], &inputs, &test_files, &scan).0;
        }
        let found = founds.pop().expect("one set");
        let mut all: Vec<String> = choices.iter().flat_map(|c| c.note.clone()).collect();
        all.extend(o.not_notes.iter().cloned());
        all.extend(missing_notes(&gone));
        let (out, err) = render_plain(&found, o);
        return Ok(SearchOut {
            out,
            err: format!("{}{err}", note_lines_stderr(&all)),
            failed,
        });
    }
    let budget = o.budget.unwrap_or(6000) / patterns.len();
    let mut out = String::new();
    let scan = Scan {
        why: o.why && !o.invert,
        invert: o.invert,
        classify: true,
        // Only a small result gets its `cond` and `guard` lines below.
        why_later: !o.why && !o.brief && !o.invert && !o.files_only,
        keep_src: o.before.is_some() || o.after.is_some(),
        not: &o.not,
        width,
    };
    let sets: Vec<&[Regex]> = firsts.iter().map(std::slice::from_ref).collect();
    let (founds, matched) = search_sets(&sets, &probes, &inputs, &test_files, &scan);
    let choices = choose_all(&matched);
    let mut founds: Vec<Option<Found>> = founds.into_iter().map(Some).collect();
    let again: Vec<usize> = (0..patterns.len())
        .filter(|&k| other(&choices, k))
        .collect();
    if !again.is_empty() {
        let sets: Vec<&[Regex]> = again
            .iter()
            .map(|&k| std::slice::from_ref(&choices[k].regex))
            .collect();
        let (refound, _) = search_sets(&sets, &[], &inputs, &test_files, &scan);
        for (&k, f) in again.iter().zip(refound) {
            founds[k] = Some(f);
        }
    }
    let founds = founds
        .into_iter()
        .map(|f| f.expect("every pattern searched"));
    for ((p, choice), mut found) in patterns.iter().zip(&choices).zip(founds) {
        let n: usize = found.files.iter().map(|f| f.hits.len()).sum();
        let mut eo = o.clone();
        if n <= SMALL && !o.brief {
            eo.all = true;
            eo.why = true;
        }
        if o.invert {
            // Spec 0004, section E: no `cond` or `guard` lines with -v.
            eo.why = false;
        }
        if eo.why && !o.why && !o.files_only {
            // The `cond` and `guard` lines of the files hit, computed during
            // the search (spec 0007, section C).
            fill_why(&mut found.files);
        }
        let idents = if o.invert {
            String::new()
        } else {
            let mut matched: BTreeMap<String, usize> = BTreeMap::new();
            for h in found.files.iter().flat_map(|f| &f.hits) {
                if let Some(w) = &h.word {
                    *matched.entry(w.clone()).or_default() += 1;
                }
            }
            identifiers_line(&matched, |w| similar_words_with(w, &inputs, |i| i.text()))
        };
        let after_header = format!("{}{idents}", note_lines(&notes(&choice.note)));
        out.push_str(&render_search(p, &found, &eo, budget, &after_header));
    }
    Ok(SearchOut {
        out,
        err: String::new(),
        failed,
    })
}
