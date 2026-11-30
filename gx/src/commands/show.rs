//! `gx show`: numbered source by line range or symbol query.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use regex::Regex;

use crate::files::{display, read, scan_code, scan_word};
use crate::opts::Opts;
use crate::par;
use crate::query::{Target, classify_args, find_in};
use crate::render::clip;
use crate::symbols::Sym;

use super::outline::outline_text;

/// What `show` keeps of a file for its symbol queries.
struct Held {
    arg: String,
    path: String,
    /// Its text, while a query can still show one of its symbols.
    src: Option<String>,
    /// Per query, its symbols found.
    found: Vec<Vec<Sym>>,
}

/// Symbol queries that match more than this many symbols are not shown.
const MAX_SHOWN: usize = 3;

enum Chunk {
    /// Lines `a..=b` of a file: (path as an argument, path for display,
    /// source, a, b, label).
    Lines {
        arg: String,
        path: String,
        src: String,
        a: usize,
        b: usize,
        label: String,
    },
    /// A whole file (spec 0002, section E): shown in full if it fits in
    /// what remains of the budget, else its outline.
    File { path: String, src: String },
    /// Text printed as is.
    Note(String),
}

/// Whether a symbol query `q` is in fact a file that does not exist: a
/// `file:range` whose file does not exist, or, without a range, an argument
/// containing `/` or ending in `.rs` (spec 0002, section E).
fn missing_file(q: &str) -> bool {
    let range = Regex::new(r"^\d+(?:-\d+)?$").unwrap();
    if let Some((file, r)) = q.rsplit_once(':') {
        if range.is_match(r) {
            return !Path::new(file).exists();
        }
    }
    (q.contains('/') || q.ends_with(".rs")) && !Path::new(q).exists()
}

/// One numbered row (spec 0003, section A): the line number unpadded, then
/// one space and the text if the line is not empty.
fn row(ln: usize, text: &str) -> String {
    if text.is_empty() {
        format!("{ln}\n")
    } else {
        format!("{ln} {text}\n")
    }
}

fn lines_of(src: &str) -> Vec<&str> {
    src.lines().collect()
}

pub fn cmd_show(o: &Opts) -> Result<String, String> {
    let args = classify_args(&o.args, true)?;
    if args.targets.is_empty() {
        return Err(
            "show needs at least one target (file:120-160, 120-160 with one file, \
             name, or Owner::name)"
                .into(),
        );
    }
    let budget = o.budget.unwrap_or(12000);
    // Spec 0007, section B: the files named are read on several threads,
    // each once.
    let mut named: Vec<&String> = Vec::new();
    for t in &args.targets {
        if let Target::File(file) | Target::Range { file, .. } = t
            && !named.contains(&file)
        {
            named.push(file);
        }
    }
    let texts: HashMap<&String, Option<String>> = named
        .iter()
        .copied()
        .zip(par::map(&named, |f| read(Path::new(f))))
        .collect();
    // The symbol queries, each looked up in one pass over the files
    // (spec 0007): of each file, only the symbols found are kept, and its
    // text only while the query can still be shown (at most MAX_SHOWN
    // matches so far).
    let queries: Vec<&String> = args
        .targets
        .iter()
        .filter_map(|t| match t {
            Target::Query(q) if !missing_file(q) => Some(q),
            _ => None,
        })
        .collect();
    let counts: Vec<AtomicUsize> = queries.iter().map(|_| AtomicUsize::new(0)).collect();
    let files = if queries.is_empty() {
        Vec::new()
    } else {
        scan_code(&args.paths, &o.filter, |f| {
            let mut keep = false;
            let found: Vec<Vec<Sym>> = queries
                .iter()
                .zip(&counts)
                .map(|(q, count)| {
                    let all = find_in(&f, q);
                    let syms = &f.parsed().syms;
                    // A match inside another match of the same query is
                    // dropped.
                    let found: Vec<Sym> = all
                        .iter()
                        .filter(|&&si| {
                            let s = &syms[si];
                            !all.iter().any(|&sj| {
                                let r = &syms[sj];
                                sj != si && r.start_byte <= s.start_byte && s.end_byte <= r.end_byte
                            })
                        })
                        .map(|&si| syms[si].clone())
                        .collect();
                    let n = found.len();
                    if n > 0 && count.fetch_add(n, Ordering::Relaxed) + n <= MAX_SHOWN {
                        keep = true;
                    }
                    found
                })
                .collect();
            Held {
                arg: f.arg.clone(),
                path: f.path.clone(),
                src: if keep { Some(f.src.clone()) } else { None },
                found,
            }
        })
    };
    let mut k = 0;
    let mut chunks: Vec<Chunk> = Vec::new();
    for t in &args.targets {
        match t {
            // A whole file (spec 0002, section E), at its place in argument
            // order (spec 0003, section E).
            Target::File(file) => {
                let src = texts[file].clone().ok_or(format!("cannot read {file}"))?;
                chunks.push(Chunk::File {
                    path: display(Path::new(file)),
                    src,
                });
            }
            Target::Range { file, a, b } => {
                let src = texts[file].clone().ok_or(format!("cannot read {file}"))?;
                let n = lines_of(&src).len();
                chunks.push(Chunk::Lines {
                    arg: file.clone(),
                    path: display(Path::new(file)),
                    src,
                    a: (*a).max(1),
                    b: (*b).min(n),
                    label: format!("lines {a}-{b}"),
                });
            }
            Target::Query(q) if missing_file(q) => {
                chunks.push(Chunk::Note(format!("── {q}: no such file\n")));
            }
            Target::Query(q) => {
                let found: Vec<(&Held, &Sym)> = files
                    .iter()
                    .flat_map(|(_, h)| h.found[k].iter().map(move |s| (h, s)))
                    .collect();
                k += 1;
                if found.is_empty() {
                    chunks.push(Chunk::Note(format!(
                        "── {q}: no such symbol · searched {} {} files\n",
                        files.len(),
                        scan_word(&files)
                    )));
                } else if found.len() > MAX_SHOWN {
                    let mut note = format!(
                        "── {q}: {} matches, not shown; narrow with Owner::name or a path\n",
                        found.len()
                    );
                    for (f, s) in found {
                        let _ = writeln!(
                            note,
                            "  {}:{}-{}  {}{}",
                            f.path,
                            s.start_line,
                            s.end_line,
                            clip(&s.path, 110),
                            if s.test { "  (test)" } else { "" }
                        );
                    }
                    chunks.push(Chunk::Note(note));
                } else {
                    for (f, s) in found {
                        chunks.push(Chunk::Lines {
                            arg: f.arg.clone(),
                            path: f.path.clone(),
                            src: f
                                .src
                                .clone()
                                .expect("the text of a file with a symbol to show is kept"),
                            a: s.start_line,
                            b: s.end_line,
                            label: s.path.clone(),
                        });
                    }
                }
            }
        }
    }
    let mut out = String::new();
    for c in chunks {
        let (arg, path, src, a, b, label) = match c {
            Chunk::Note(t) => {
                out.push_str(&t);
                continue;
            }
            Chunk::File { path, src } => {
                let lines = lines_of(&src);
                let n = lines.len();
                let mut block = format!("── {path}:1-{n}  lines 1-{n}\n");
                for (i, l) in lines.iter().enumerate() {
                    block.push_str(&row(i + 1, l));
                }
                if out.len() + block.len() <= budget {
                    out.push_str(&block);
                } else {
                    let _ = writeln!(
                        out,
                        "── {path}: {n} lines, too long for the budget; outline instead"
                    );
                    let mut outline = String::new();
                    outline_text(&path, &src, &mut outline, 6000)?;
                    if let Some((_, rest)) = outline.split_once('\n') {
                        out.push_str(rest);
                    }
                    let _ = writeln!(
                        out,
                        "  show a part: gx show {path}:<from>-<to>  or  gx show <name> {path}"
                    );
                }
                continue;
            }
            Chunk::Lines {
                arg,
                path,
                src,
                a,
                b,
                label,
            } => (arg, path, src, a, b, label),
        };
        let lines = lines_of(&src);
        let _ = writeln!(out, "── {path}:{a}-{b}  {}", clip(&label, 110));
        for ln in a..=b {
            let row = row(ln, lines.get(ln - 1).unwrap_or(&""));
            if out.len() + row.len() > budget {
                let _ = writeln!(
                    out,
                    "budget reached at line {ln}: continue with `gx show {arg} {ln}-{b}`"
                );
                return Ok(out);
            }
            out.push_str(&row);
        }
    }
    Ok(out)
}
