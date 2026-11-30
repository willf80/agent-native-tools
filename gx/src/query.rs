//! Arguments of `def` and `show`: line ranges, paths and symbol queries
//! (spec 0001, section A), and matching a symbol query against symbols.

use std::path::Path;

use regex::Regex;

use crate::files::CodeFile;
use crate::par;
use crate::symbols::{Sym, base_name};

/// One target of `def` or `show`, in the order given.
pub enum Target {
    /// Lines `a..=b` of `file`, `file` as typed.
    Range { file: String, a: usize, b: usize },
    /// A symbol query: segments separated by `::` or `.`.
    Query(String),
    /// A whole file, as typed (spec 0003, section E; `show` only).
    File(String),
}

pub struct Args {
    pub targets: Vec<Target>,
    /// Paths that restrict where symbol queries look; `.` when none given.
    pub paths: Vec<String>,
}

fn parse_range(c: &regex::Captures) -> (usize, usize) {
    let a: usize = c[1].parse().unwrap_or(1);
    let b: usize = c
        .get(2)
        .map(|m| m.as_str().parse().unwrap_or(a))
        .unwrap_or(a);
    (a, b)
}

/// Classifies positional arguments in the order of spec 0001, section A.
/// `ranges` is true for `show`, the only command that takes line ranges.
pub fn classify_args(args: &[String], ranges: bool) -> Result<Args, String> {
    let range = Regex::new(r"^(\d+)(?:-(\d+))?$").unwrap();
    enum Raw {
        Range(String, usize, usize),
        Bare(usize, usize),
        Query(String),
        Path(String),
    }
    let mut raw: Vec<Raw> = Vec::new();
    let mut paths: Vec<String> = Vec::new();
    for arg in args {
        if let Some((file, r)) = arg.rsplit_once(':') {
            if let Some(c) = range.captures(r) {
                if Path::new(file).is_file() {
                    if !ranges {
                        return Err(format!("line ranges are only for show: {arg}"));
                    }
                    let (a, b) = parse_range(&c);
                    raw.push(Raw::Range(file.to_string(), a, b));
                    continue;
                }
            }
        }
        if let Some(c) = range.captures(arg) {
            if !ranges {
                return Err(format!("line ranges are only for show: {arg}"));
            }
            let (a, b) = parse_range(&c);
            raw.push(Raw::Bare(a, b));
            continue;
        }
        if Path::new(arg).exists() {
            paths.push(arg.clone());
            raw.push(Raw::Path(arg.clone()));
            continue;
        }
        raw.push(Raw::Query(arg.clone()));
    }
    let files: Vec<&String> = paths.iter().filter(|p| Path::new(p).is_file()).collect();
    // Spec 0003, section E: in `show` with no symbol query, a file that no
    // bare range applies to is a whole-file target, at its place. A bare
    // range applies to the single file argument, so with any bare range no
    // file is shown whole.
    let whole = ranges
        && !raw
            .iter()
            .any(|r| matches!(r, Raw::Query(_) | Raw::Bare(..)));
    let mut targets = Vec::new();
    for r in raw {
        targets.push(match r {
            Raw::Path(p) => {
                if whole && Path::new(&p).is_file() {
                    Target::File(p)
                } else {
                    continue;
                }
            }
            Raw::Range(file, a, b) => Target::Range { file, a, b },
            Raw::Bare(a, b) => {
                if files.len() != 1 {
                    return Err(format!(
                        "a bare range ({a}-{b}) needs exactly one file argument; \
                         or write <file>:{a}-{b}"
                    ));
                }
                Target::Range {
                    file: files[0].clone(),
                    a,
                    b,
                }
            }
            Raw::Query(q) => Target::Query(q),
        });
    }
    if paths.is_empty() {
        paths.push(".".into());
    }
    Ok(Args { targets, paths })
}

/// The base names a symbol answers to as an enclosing segment: its own, and
/// for an `impl`, also its trait's.
fn owner_names(s: &Sym) -> [Option<String>; 2] {
    [Some(base_name(&s.name)), s.alias.clone()]
}

/// The segments of a symbol query: `Owner::name` and `Owner.name` are the
/// same query (spec 0006, section F).
pub fn segments(query: &str) -> Vec<&str> {
    query.split("::").flat_map(|s| s.split('.')).collect()
}

/// The last segment of a symbol query: the name it looks for.
pub fn last_segment(query: &str) -> &str {
    segments(query).pop().unwrap_or("")
}

/// Whether symbol `i` matches `query`: the last segment equals its base
/// name, and each earlier segment equals the base name of an enclosing
/// symbol, outer to inner, not necessarily adjacent.
pub fn matches_query(syms: &[Sym], i: usize, query: &str) -> bool {
    let segs = segments(query);
    let (last, owners) = segs.split_last().expect("split yields one segment");
    if base_name(&syms[i].name) != *last {
        return false;
    }
    // Enclosing symbols, outer to inner.
    let mut chain = Vec::new();
    let mut p = syms[i].parent;
    while let Some(j) = p {
        chain.push(j);
        p = syms[j].parent;
    }
    chain.reverse();
    let mut k = 0;
    for j in chain {
        if k == owners.len() {
            break;
        }
        if owner_names(&syms[j])
            .iter()
            .flatten()
            .any(|n| n == owners[k])
        {
            k += 1;
        }
    }
    k == owners.len()
}

/// Every symbol matching `query`, as (file index, symbol index), ordered by
/// file path, then by line. A file whose text cannot hold the last segment
/// is not parsed.
pub fn find(files: &[CodeFile], query: &str) -> Vec<(usize, usize)> {
    let per_file = par::map(files, |f| find_in(f, query));
    per_file
        .into_iter()
        .enumerate()
        .flat_map(|(fi, v)| v.into_iter().map(move |i| (fi, i)))
        .collect()
}

/// The symbols of `f` matching `query`, by line ([`find`] for one file).
pub fn find_in(f: &CodeFile, query: &str) -> Vec<usize> {
    if !f.may_hold(last_segment(query)) {
        return Vec::new();
    }
    let syms = &f.parsed().syms;
    let mut v: Vec<usize> = (0..syms.len())
        .filter(|&i| matches_query(syms, i, query))
        .collect();
    v.sort_by_key(|&i| (syms[i].start_line, syms[i].start_byte));
    v
}
