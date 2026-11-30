//! `gx matches`: pattern-match sites on an enum (Rust only).

use std::fmt::Write as _;

use crate::files::{missing, scan_rust};
use crate::lang::rust::{SiteKind, match_sites};
use crate::opts::Opts;
use crate::render::{clip, missing_notes, note_lines};
use crate::symbols::{base_name, innermost};

/// Runs `matches`: its output, and whether none of the paths named exists
/// (spec 0005, section B).
pub fn cmd_matches(o: &Opts) -> Result<(String, bool), String> {
    let name = o.args.first().ok_or("matches needs an enum name")?.clone();
    let mut paths: Vec<String> = o.args[1..].to_vec();
    let gone = missing(&paths);
    let failed = !paths.is_empty() && gone.len() == paths.len();
    if paths.is_empty() {
        paths.push(".".into());
    }
    let budget = o.budget.unwrap_or(6000);
    // verdict, path, line, row
    let mut rows: Vec<(u8, String, usize, String)> = Vec::new();
    // A site names `<name>::`, or `Self::` inside an impl of a type whose
    // base name is that of `name`: either way the file's text holds that
    // base name.
    let base = base_name(&name);
    // Spec 0007: each file is dropped, with its tree, once its rows are
    // written.
    let files = scan_rust(&paths, &o.filter, |f| {
        let mut rows: Vec<(u8, String, usize, String)> = Vec::new();
        if !f.may_hold(&base) {
            return rows;
        }
        let parsed = f.parsed();
        let where_ = |byte: usize| {
            let sym = innermost(&parsed.syms, byte);
            let label = sym
                .map(|i| clip(&parsed.syms[i].path, 80))
                .unwrap_or_else(|| "(top level)".into());
            let test = sym.map(|i| parsed.syms[i].test).unwrap_or(false);
            format!("{label}{}", if test { "  (test)" } else { "" })
        };
        for site in match_sites(parsed.tree.root_node(), f.src.as_bytes(), &name) {
            let line = site.line;
            let (rank, row) = match site.kind {
                SiteKind::Match {
                    end_line,
                    rank,
                    verdict,
                    names,
                } => (
                    rank,
                    format!(
                        "  {}:{}-{}  match  {verdict}\n      in {}\n      names: {}\n",
                        f.path,
                        line,
                        end_line,
                        where_(site.byte),
                        names.join(", ")
                    ),
                ),
                SiteKind::Matches(t) => (
                    1,
                    format!(
                        "  {}:{}  matches!  SILENT  {}\n      in {}\n",
                        f.path,
                        line,
                        clip(&t, 90),
                        where_(site.byte)
                    ),
                ),
                SiteKind::IfLet(t) => (
                    1,
                    format!(
                        "  {}:{}  if-let  SILENT  {}\n      in {}\n",
                        f.path,
                        line,
                        clip(&t, 90),
                        where_(site.byte)
                    ),
                ),
            };
            rows.push((rank, f.path.clone(), line, row));
        }
        rows
    });
    rows.extend(files.iter().flat_map(|(_, r)| r.iter().cloned()));
    rows.sort_by(|a, b| (a.0, &a.1, a.2).cmp(&(b.0, &b.1, b.2)));
    let count = |r: u8| rows.iter().filter(|x| x.0 == r).count();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "sites that pattern-match on {name}:: — if a variant is added: {} break, {} stay silent, {} to check · searched {} Rust files",
        count(0),
        count(1),
        count(2),
        files.len()
    );
    out.push_str(&note_lines(&missing_notes(&gone)));
    let mut left = 0;
    for (_, _, _, row) in &rows {
        if out.len() + row.len() > budget {
            left += 1;
        } else {
            out.push_str(row);
        }
    }
    if left > 0 {
        let _ = writeln!(
            out,
            "budget reached, {left} sites not shown: narrow with a path or raise --budget"
        );
    }
    let _ = writeln!(
        out,
        "note: syntactic check; variants brought in by `use {name}::*` are not seen"
    );
    Ok((out, failed))
}
