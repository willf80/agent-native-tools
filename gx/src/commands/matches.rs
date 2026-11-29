//! `gx matches`: pattern-match sites on an enum.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use regex::Regex;
use tree_sitter::Node;

use crate::files::load_rust;
use crate::opts::Opts;
use crate::render::{clip, one_line, text};
use crate::symbols::{innermost, walk_nodes};

pub fn cmd_matches(o: &Opts) -> Result<String, String> {
    let name = o.args.first().ok_or("matches needs an enum name")?.clone();
    let mut paths: Vec<String> = o.args[1..].to_vec();
    if paths.is_empty() {
        paths.push(".".into());
    }
    let budget = o.budget.unwrap_or(6000);
    let variant = Regex::new(&format!(r"\b{}::(\w+)", regex::escape(&name))).unwrap();
    let binding = Regex::new(r"^[a-z_][a-z0-9_]*$").unwrap();
    let files = load_rust(&paths);
    // verdict, path, line, row
    let mut rows: Vec<(u8, String, usize, String)> = Vec::new();
    for f in &files {
        let src = f.src.as_bytes();
        walk_nodes(f.parsed.tree.root_node(), &mut |n| {
            let where_ = |n: Node| {
                let sym = innermost(&f.parsed.syms, n.start_byte());
                let label = sym
                    .map(|i| clip(&f.parsed.syms[i].path, 80))
                    .unwrap_or_else(|| "(top level)".into());
                let test = sym.map(|i| f.parsed.syms[i].test).unwrap_or(false);
                format!("{label}{}", if test { "  (test)" } else { "" })
            };
            match n.kind() {
                "match_expression" => {
                    let Some(body) = n.child_by_field_name("body") else {
                        return;
                    };
                    let mut variants: BTreeSet<String> = BTreeSet::new();
                    let (mut top_wild, mut nested_wild) = (None, false);
                    let mut c = body.walk();
                    for arm in body.children(&mut c).filter(|a| a.kind() == "match_arm") {
                        let Some(pat) = arm.child_by_field_name("pattern") else {
                            continue;
                        };
                        let guarded = pat.child_by_field_name("condition").is_some();
                        let t = one_line(text(pat, src));
                        for cap in variant.captures_iter(&t) {
                            variants.insert(cap[1].to_string());
                        }
                        if !guarded && (t == "_" || binding.is_match(&t)) {
                            top_wild = Some(arm.start_position().row + 1);
                        } else if t.contains('_')
                            && Regex::new(r"(^|[^\w])_([^\w]|$)").unwrap().is_match(&t)
                        {
                            nested_wild = true;
                        }
                    }
                    if variants.is_empty() {
                        return;
                    }
                    let (rank, verdict) = match (top_wild, nested_wild) {
                        (Some(l), _) => (1, format!("SILENT  wildcard arm at line {l}")),
                        (None, true) => (
                            2,
                            "CHECK   no top-level wildcard, but a nested `_`".to_string(),
                        ),
                        (None, false) => (0, "BREAKS  no wildcard arm".to_string()),
                    };
                    let line = n.start_position().row + 1;
                    let v: Vec<&str> = variants.iter().map(|s| s.as_str()).collect();
                    rows.push((
                        rank,
                        f.path.clone(),
                        line,
                        format!(
                            "  {}:{}-{}  match  {verdict}\n      in {}\n      names: {}\n",
                            f.path,
                            line,
                            n.end_position().row + 1,
                            where_(n),
                            v.join(", ")
                        ),
                    ));
                }
                "macro_invocation" => {
                    let is_matches = n
                        .child_by_field_name("macro")
                        .map(|m| text(m, src) == "matches")
                        .unwrap_or(false);
                    let t = one_line(text(n, src));
                    if is_matches && variant.is_match(&t) {
                        let line = n.start_position().row + 1;
                        rows.push((
                            1,
                            f.path.clone(),
                            line,
                            format!(
                                "  {}:{}  matches!  SILENT  {}\n      in {}\n",
                                f.path,
                                line,
                                clip(&t, 90),
                                where_(n)
                            ),
                        ));
                    }
                }
                "let_condition" => {
                    let t = n
                        .child_by_field_name("pattern")
                        .map(|p| one_line(text(p, src)))
                        .unwrap_or_default();
                    if variant.is_match(&t) {
                        let line = n.start_position().row + 1;
                        rows.push((
                            1,
                            f.path.clone(),
                            line,
                            format!(
                                "  {}:{}  if-let  SILENT  {}\n      in {}\n",
                                f.path,
                                line,
                                clip(&t, 90),
                                where_(n)
                            ),
                        ));
                    }
                }
                _ => {}
            }
        });
    }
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
    Ok(out)
}
