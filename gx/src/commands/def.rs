//! `gx def`: where symbols are defined, with their signatures.

use std::fmt::Write as _;

use crate::files::{CodeFile, scan_code, scan_word};
use crate::opts::Opts;
use crate::query::{Target, classify_args, find_in};
use crate::render::{clip, one_line};
use crate::symbols::Sym;

/// The item's source from the start of its signature up to its `{` body,
/// whitespace collapsed; for an item with no body, the whole item without
/// its `;`.
pub fn signature(f: &CodeFile, s: &Sym) -> String {
    let end = s.body_start.unwrap_or(s.end_byte);
    let raw = f.src.get(s.sig_start..end).unwrap_or("");
    let mut sig = one_line(raw);
    if s.body_start.is_none() {
        if let Some(t) = sig.strip_suffix(';') {
            sig = t.trim_end().to_string();
        }
    }
    clip(&sig, 200)
}

pub fn cmd_def(o: &Opts) -> Result<String, String> {
    let args = classify_args(&o.args, false)?;
    let queries: Vec<&String> = args
        .targets
        .iter()
        .filter_map(|t| match t {
            Target::Query(q) => Some(q),
            Target::Range { .. } | Target::File(_) => None,
        })
        .collect();
    if queries.is_empty() {
        return Err("def needs a symbol name (name or Owner::name)".into());
    }
    // Spec 0007: each file is read and parsed once for all the queries,
    // and dropped once its rows are written.
    let scanned = scan_code(&args.paths, &o.filter, |f| {
        queries
            .iter()
            .map(|q| {
                find_in(&f, q)
                    .into_iter()
                    .map(|si| {
                        let s = &f.parsed().syms[si];
                        format!(
                            "  {}:{}-{}  {}{}\n      {}\n",
                            f.path,
                            s.start_line,
                            s.end_line,
                            clip(&s.path, 110),
                            if s.test { "  (test)" } else { "" },
                            signature(&f, s)
                        )
                    })
                    .collect::<Vec<String>>()
            })
            .collect::<Vec<_>>()
    });
    let mut out = String::new();
    for (k, q) in queries.iter().enumerate() {
        let rows: Vec<&String> = scanned.iter().flat_map(|(_, r)| &r[k]).collect();
        if rows.is_empty() {
            let _ = writeln!(
                out,
                "def {q} — 0 definitions · searched {} {} files",
                scanned.len(),
                scan_word(&scanned)
            );
            continue;
        }
        let n = rows.len();
        let _ = writeln!(
            out,
            "def {q} — {n} {}",
            if n == 1 { "definition" } else { "definitions" }
        );
        for row in rows {
            out.push_str(row);
        }
    }
    Ok(out)
}
