//! `gx impls`: a trait and every impl of it.

use std::fmt::Write as _;

use crate::files::{load_rust, missing};
use crate::opts::Opts;
use crate::render::{clip, missing_notes, note_lines};

/// Runs `impls`: its output, and whether none of the paths named exists
/// (spec 0005, section B).
pub fn cmd_impls(o: &Opts) -> Result<(String, bool), String> {
    let name = o.args.first().ok_or("impls needs a trait name")?.clone();
    let mut paths: Vec<String> = o.args[1..].to_vec();
    let gone = missing(&paths);
    let failed = !paths.is_empty() && gone.len() == paths.len();
    if paths.is_empty() {
        paths.push(".".into());
    }
    let budget = o.budget.unwrap_or(6000);
    let files = load_rust(&paths, &o.filter);
    let mut out = String::new();
    let mut provided: Vec<String> = Vec::new();
    let mut required: Vec<String> = Vec::new();
    for f in files.iter().filter(|f| f.may_hold(&name)) {
        for s in f
            .parsed()
            .syms
            .iter()
            .filter(|s| s.kind == "trait_item" && s.name == name)
        {
            let _ = writeln!(
                out,
                "trait {name}  {}:{}-{}",
                f.path, s.start_line, s.end_line
            );
            let _ = writeln!(
                out,
                "  required: {}",
                if s.required.is_empty() {
                    "(none)".into()
                } else {
                    s.required.join(", ")
                }
            );
            let _ = writeln!(
                out,
                "  provided: {}",
                if s.methods.is_empty() {
                    "(none)".into()
                } else {
                    s.methods.join(", ")
                }
            );
            provided = s.methods.clone();
            required = s.required.clone();
        }
    }
    let mut rows: Vec<(bool, String)> = Vec::new();
    for f in files.iter().filter(|f| f.may_hold(&name)) {
        for s in f
            .parsed()
            .syms
            .iter()
            .filter(|s| s.kind == "impl_item" && s.trait_base.as_deref() == Some(&name))
        {
            let inherits: Vec<&str> = provided
                .iter()
                .filter(|m| !s.methods.contains(m))
                .map(|m| m.as_str())
                .collect();
            let all = provided.len() + required.len();
            let long_def = s.methods.len() > 12 && s.methods.len() >= inherits.len();
            let long_inh = inherits.len() > 12 && inherits.len() > s.methods.len();
            let defines = if s.methods.is_empty() {
                "(none)".to_string()
            } else if long_def {
                format!(
                    "{} methods{}",
                    s.methods.len(),
                    if all > 0 && s.methods.len() >= all {
                        " (all of the trait)"
                    } else {
                        ""
                    }
                )
            } else {
                s.methods.join(", ")
            };
            let mut row = format!(
                "  {}:{}-{}  {}{}\n      defines: {defines}",
                f.path,
                s.start_line,
                s.end_line,
                clip(&s.label, 120),
                if s.test { "  (test)" } else { "" },
            );
            if !provided.is_empty() {
                let inh = if inherits.is_empty() {
                    "(none)".to_string()
                } else if long_inh {
                    format!(
                        "{} provided methods (every one not listed in defines)",
                        inherits.len()
                    )
                } else {
                    inherits.join(", ")
                };
                let _ = write!(row, "\n      inherits default: {inh}");
            }
            row.push('\n');
            rows.push((s.test, row));
        }
    }
    let tests = rows.iter().filter(|(t, _)| *t).count();
    let _ = writeln!(
        out,
        "{} impls of {name} ({} production, {tests} test) · searched {} Rust files",
        rows.len(),
        rows.len() - tests,
        files.len()
    );
    out.push_str(&note_lines(&missing_notes(&gone)));
    rows.sort_by_key(|(t, _)| *t);
    let mut left = 0;
    for (_, row) in &rows {
        if out.len() + row.len() > budget {
            left += 1;
        } else {
            out.push_str(row);
        }
    }
    if left > 0 {
        let _ = writeln!(
            out,
            "budget reached, {left} impls not shown: narrow with a path or raise --budget"
        );
    }
    Ok((out, failed))
}
