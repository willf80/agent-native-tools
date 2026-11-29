//! `gx show`: numbered source by line range or symbol query.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use crate::files::{RustFile, display, load_rust, read};
use crate::opts::Opts;
use crate::query::{Target, classify_args, find};
use crate::render::clip;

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
    /// Text printed as is.
    Note(String),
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
    let mut texts: HashMap<String, String> = HashMap::new();
    let mut rust: Option<Vec<RustFile>> = None;
    let mut chunks: Vec<Chunk> = Vec::new();
    for t in &args.targets {
        match t {
            Target::Range { file, a, b } => {
                if !texts.contains_key(file) {
                    let src = read(Path::new(file)).ok_or(format!("cannot read {file}"))?;
                    texts.insert(file.clone(), src);
                }
                let src = texts[file].clone();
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
            Target::Query(q) => {
                let files = rust.get_or_insert_with(|| load_rust(&args.paths));
                let mut found = find(files, q);
                // A match inside another match of the same query is dropped.
                let all = found.clone();
                found.retain(|&(fi, si)| {
                    let s = &files[fi].parsed.syms[si];
                    !all.iter().any(|&(fj, sj)| {
                        let r = &files[fj].parsed.syms[sj];
                        fj == fi
                            && sj != si
                            && r.start_byte <= s.start_byte
                            && s.end_byte <= r.end_byte
                    })
                });
                if found.is_empty() {
                    chunks.push(Chunk::Note(format!(
                        "── {q}: no such symbol · searched {} Rust files\n",
                        files.len()
                    )));
                } else if found.len() > MAX_SHOWN {
                    let mut note = format!(
                        "── {q}: {} matches, not shown; narrow with Owner::name or a path\n",
                        found.len()
                    );
                    for (fi, si) in found {
                        let f = &files[fi];
                        let s = &f.parsed.syms[si];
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
                    for (fi, si) in found {
                        let f = &files[fi];
                        let s = &f.parsed.syms[si];
                        chunks.push(Chunk::Lines {
                            arg: f.arg.clone(),
                            path: f.path.clone(),
                            src: f.src.clone(),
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
            let row = format!("{ln:>5}  {}\n", lines.get(ln - 1).unwrap_or(&""));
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
