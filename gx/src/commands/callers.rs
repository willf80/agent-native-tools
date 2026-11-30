//! `gx callers`: who calls a function, under what conditions, and who calls
//! those callers (spec 0002, section D).

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

use regex::Regex;

use crate::classify::{Kind, classify_detail};
use crate::files::{CodeFile, line_of, line_starts, load_code, missing, word};
use crate::idents::{similar_words, words_line};
use crate::opts::Opts;
use crate::par;
use crate::query::{find, last_segment};
use crate::render::{WIDTH, clip, cut, missing_notes, note_lines};
use crate::symbols::{Sym, innermost};

use super::search::{FileHits, Hit, build_groups, group_block, omitted_list};
use super::why::context;

/// At most this many definition lines, and names on a budget line.
const MAX_LISTED: usize = 5;

/// `1 call site`, `2 call sites`, `0 call sites`.
fn count(n: usize, one: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {one}s")
    }
}

/// The number of functions in `files` named `name`, whatever their owner.
fn named(files: &[CodeFile], name: &str) -> usize {
    par::map(files, |f| {
        if !f.may_hold(name) {
            return 0;
        }
        f.parsed()
            .syms
            .iter()
            .filter(|s| s.is_fn && s.name == name)
            .count()
    })
    .into_iter()
    .sum()
}

/// The call sites of `name` in `files`: one hit per line holding a
/// whole-word occurrence of `name` classified `call` that is not the name of
/// a macro; with `why`, its `cond` and `guard` lines. Also the number of
/// lines holding an occurrence classified `ref` and none classified `call`.
fn call_sites(files: &[CodeFile], name: &str, why: bool, width: usize) -> (Vec<FileHits>, usize) {
    let re = Regex::new(&format!(r"\b{}\b", regex::escape(name))).expect("escaped name");
    let mut out = Vec::new();
    let mut refs_only = 0;
    for (fh, refs) in par::map(files, |f| file_call_sites(f, &re, why, width)) {
        refs_only += refs;
        out.extend(fh);
    }
    (out, refs_only)
}

/// The call sites of the name that `re` matches in one file, as
/// [`call_sites`] gives them, and its number of lines holding only `ref`
/// occurrences.
fn file_call_sites(f: &CodeFile, re: &Regex, why: bool, width: usize) -> (Option<FileHits>, usize) {
    let mut refs_only = 0;
    if !re.is_match(&f.src) {
        return (None, 0);
    }
    let starts = line_starts(&f.src);
    let lines: Vec<&str> = f.src.lines().collect();
    let root = f.parsed().tree.root_node();
    // Per line: the first call occurrence, and whether a ref was seen.
    let mut per_line: BTreeMap<usize, (Option<(usize, usize)>, bool)> = BTreeMap::new();
    for m in re.find_iter(&f.src) {
        let line = line_of(&starts, m.start());
        let e = per_line.entry(line).or_insert((None, false));
        match classify_detail(f.lang, root, m.start(), m.end()) {
            (Kind::Call, false) => {
                if e.0.is_none() {
                    e.0 = Some((m.start(), m.end()));
                }
            }
            (Kind::Ref, _) => e.1 = true,
            _ => {}
        }
    }
    let syms = &f.parsed().syms;
    let mut hits = Vec::new();
    for (line, (call, has_ref)) in per_line {
        let Some((s, e)) = call else {
            if has_ref {
                refs_only += 1;
            }
            continue;
        };
        let sym = innermost(syms, s);
        hits.push(Hit {
            line,
            kind: Kind::Call,
            sym,
            test: sym.map(|i| syms[i].test).unwrap_or(f.file_test),
            text: cut(lines.get(line - 1).unwrap_or(&"").trim(), width),
            why: if why {
                context(f.lang, root, s, e, &lines, width)
            } else {
                Vec::new()
            },
            byte: s,
            end: e,
            word: None,
        });
    }
    if hits.is_empty() {
        return (None, refs_only);
    }
    let fh = FileHits {
        path: f.path.clone(),
        // No context lines in `callers`: the text is not needed.
        src: String::new(),
        hits,
        syms: syms.clone(),
        file_test: f.file_test,
        why_later: None,
    };
    (Some(fh), refs_only)
}

/// The name of the innermost function enclosing `h`, if that function is
/// not test code.
fn enclosing_fn(syms: &[Sym], h: &Hit) -> Option<String> {
    syms.iter()
        .filter(|s| s.is_fn && s.start_byte <= h.byte && h.byte < s.end_byte)
        .max_by_key(|s| s.depth)
        .filter(|s| !s.test)
        .map(|s| s.name.clone())
}

/// Runs `callers`: its output, and whether none of the paths named exists
/// (spec 0005, section B).
pub fn cmd_callers(o: &Opts) -> Result<(String, bool), String> {
    let mut failed = false;
    let out = callers(o, &mut failed)?;
    Ok((out, failed))
}

fn callers(o: &Opts, failed: &mut bool) -> Result<String, String> {
    const NEEDS: &str = "callers needs a function name (name or Owner::name)";
    let query = o.args.first().ok_or(NEEDS)?.clone();
    let name = last_segment(&query).to_string();
    if name.is_empty() {
        return Err(NEEDS.into());
    }
    let mut paths: Vec<String> = o.args[1..].to_vec();
    let gone = missing(&paths);
    *failed = !paths.is_empty() && gone.len() == paths.len();
    if paths.is_empty() {
        paths.push(".".into());
    }
    let depth = o.depth.unwrap_or(2);
    let budget = o.budget.unwrap_or(6000);
    let width = o.width.unwrap_or(WIDTH);
    let files = load_code(&paths, &o.filter);

    let (found, refs_only) = call_sites(&files, &name, true, width);
    let all: Vec<&Hit> = found.iter().flat_map(|f| &f.hits).collect();
    let tests = all.iter().filter(|h| h.test).count();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "callers of {query} — {} in {} (in test/example code: {tests}) · searched {} {} files",
        count(all.len(), "call site"),
        count(found.len(), "file"),
        files.len(),
        word(&files)
    );
    out.push_str(&note_lines(&missing_notes(&gone)));

    // Definitions.
    let defs: Vec<(usize, usize)> = find(&files, &query)
        .into_iter()
        .filter(|&(fi, si)| files[fi].parsed().syms[si].is_fn)
        .collect();
    if defs.is_empty() {
        let _ = writeln!(
            out,
            "  no function named {query} is defined in the searched files"
        );
    }
    for &(fi, si) in defs.iter().take(MAX_LISTED) {
        let f = &files[fi];
        let s = &f.parsed().syms[si];
        let _ = writeln!(
            out,
            "  defined  {}:{}-{}  {}",
            f.path,
            s.start_line,
            s.end_line,
            clip(&s.path, 110)
        );
    }
    if defs.len() > MAX_LISTED {
        let _ = writeln!(out, "  … and {} more", defs.len() - MAX_LISTED);
    }
    let d = named(&files, &name);
    if d >= 2 {
        let _ = writeln!(
            out,
            "  {d} functions are named {name}: receivers are not resolved, a call site may reach any of them"
        );
    }
    out.push_str(&words_line(
        "similar identifiers not matched",
        &similar_words(
            &name,
            &files.iter().map(|f| f.src.as_str()).collect::<Vec<_>>(),
        ),
    ));

    // Level 1.
    let shown = |h: &Hit| !(o.no_tests && h.test);
    let groups = build_groups(&found, &shown);
    let mut omitted: BTreeMap<String, usize> = BTreeMap::new();
    let mut last_file: Option<(&str, bool)> = None;
    let mut printed = 0;
    for g in &groups {
        if !omitted.is_empty() {
            *omitted.entry(g.fh.path.clone()).or_default() += g.hits.len();
            continue;
        }
        let block = group_block(g, last_file, true, &[], width);
        if last_file.is_some() && out.len() + block.len() > budget {
            *omitted.entry(g.fh.path.clone()).or_default() += g.hits.len();
            continue;
        }
        out.push_str(&block);
        last_file = Some((g.fh.path.as_str(), g.test));
        printed += 1;
    }
    if o.no_tests && tests > 0 {
        let _ = writeln!(
            out,
            "not listed: {} in test code (drop --no-tests to list)",
            count(tests, "call site")
        );
    }
    if refs_only > 0 {
        let _ = writeln!(
            out,
            "other uses of {name} that are not calls: {refs_only} (gx search -w {name} -k ref)"
        );
    }
    if !omitted.is_empty() {
        let n: usize = omitted.values().sum();
        let _ = writeln!(
            out,
            "budget reached, {} not shown: {}\n  narrow with a path, --no-tests, or raise --budget",
            count(n, "call site"),
            omitted_list(&omitted)
        );
        return Ok(out);
    }

    // Further levels: the functions enclosing the production call sites
    // listed at the level before, in the order they were printed.
    let mut prev: Vec<String> = groups[..printed]
        .iter()
        .flat_map(|g| g.hits.iter().map(move |h| (g, h)))
        .filter(|(_, h)| !h.test)
        .filter_map(|(g, h)| enclosing_fn(&g.fh.syms, h))
        .collect();
    let mut followed: HashSet<String> = HashSet::from([name.clone()]);
    for level in 2..=depth {
        let mut fns: Vec<String> = Vec::new();
        for g in prev {
            if followed.insert(g.clone()) {
                fns.push(g);
            }
        }
        if fns.is_empty() {
            break;
        }
        let mut next: Vec<String> = Vec::new();
        for (i, g) in fns.iter().enumerate() {
            let mut section = String::new();
            let mut callers: Vec<String> = Vec::new();
            let d = named(&files, g);
            if d == 1 {
                let (found, _) = call_sites(&files, g, false, width);
                let n: usize = found.iter().map(|f| f.hits.len()).sum();
                if n == 0 {
                    let _ = writeln!(
                        section,
                        "level {level} — callers of {g} — no call site found"
                    );
                } else {
                    let _ = writeln!(
                        section,
                        "level {level} — callers of {g} — {}",
                        count(n, "call site")
                    );
                }
                let groups = build_groups(&found, &shown);
                let mut last_file: Option<(&str, bool)> = None;
                for gr in &groups {
                    section.push_str(&group_block(gr, last_file, true, &[], width));
                    last_file = Some((gr.fh.path.as_str(), gr.test));
                    callers.extend(
                        gr.hits
                            .iter()
                            .filter(|h| !h.test)
                            .filter_map(|h| enclosing_fn(&gr.fh.syms, h)),
                    );
                }
                // Spec 0003, section D: what --no-tests left out of this
                // section.
                let left = found
                    .iter()
                    .flat_map(|f| &f.hits)
                    .filter(|h| h.test)
                    .count();
                if o.no_tests && left > 0 {
                    let _ = writeln!(
                        section,
                        "not listed: {} in test code (drop --no-tests to list)",
                        count(left, "call site")
                    );
                }
            } else {
                let _ = writeln!(
                    section,
                    "level {level} — {g} is not followed: {d} functions are named {g}"
                );
            }
            if out.len() + section.len() > budget {
                let rest = &fns[i..];
                let names: Vec<&str> = rest.iter().take(MAX_LISTED).map(|s| s.as_str()).collect();
                let more = if rest.len() > MAX_LISTED {
                    format!(", +{} more", rest.len() - MAX_LISTED)
                } else {
                    String::new()
                };
                let _ = writeln!(
                    out,
                    "budget reached, level {level} not shown for: {}{more}\n  raise --budget, or run gx callers on one of them",
                    names.join(", ")
                );
                return Ok(out);
            }
            out.push_str(&section);
            next.extend(callers);
        }
        prev = next;
    }
    Ok(out)
}
