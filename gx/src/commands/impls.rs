//! `gx impls`: a trait, an interface or a class, and every type that
//! implements or extends it (spec 0006, section F).

use std::fmt::Write as _;

use crate::files::{load_code, missing, parse_where, word};
use crate::opts::Opts;
use crate::par;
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
    let files = load_code(&paths, &o.filter);
    let mut out = String::new();
    let mut provided: Vec<String> = Vec::new();
    let mut required: Vec<String> = Vec::new();
    let mut subject_found = false;
    // The first word of the last subject's label: `trait`, `interface`,
    // `class`, `struct` or `record`.
    let mut subject_word = String::new();
    parse_where(&files, |f| f.may_hold(&name));
    for f in files.iter().filter(|f| f.may_hold(&name)) {
        for s in f
            .parsed()
            .syms
            .iter()
            .filter(|s| s.subject && s.name == name)
        {
            subject_found = true;
            subject_word = s.label.split(' ').next().unwrap_or("").to_string();
            let _ = writeln!(
                out,
                "{}  {}:{}-{}",
                s.label, f.path, s.start_line, s.end_line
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
                if s.provided.is_empty() {
                    "(none)".into()
                } else {
                    s.provided.join(", ")
                }
            );
            provided = s.provided.clone();
            required = s.required.clone();
        }
    }
    let per_file = par::map(&files, |f| {
        let mut rows: Vec<(bool, String)> = Vec::new();
        if !f.may_hold(&name) {
            return rows;
        }
        for s in f.parsed().syms.iter().filter(|s| s.bases.contains(&name)) {
            // Spec 0006, section F: outside Rust, only the functions that
            // are among the subject's names, when a subject was found.
            let methods: Vec<String> = if f.lang.syntax.defines_all() || !subject_found {
                s.defines.clone()
            } else {
                s.defines
                    .iter()
                    .filter(|m| required.contains(m) || provided.contains(m))
                    .cloned()
                    .collect()
            };
            let inherits: Vec<&str> = provided
                .iter()
                .filter(|m| !s.defines.contains(m))
                .map(|m| m.as_str())
                .collect();
            let all = provided.len() + required.len();
            let long_def = methods.len() > 12 && methods.len() >= inherits.len();
            let long_inh = inherits.len() > 12 && inherits.len() > methods.len();
            let defines = if methods.is_empty() {
                "(none)".to_string()
            } else if long_def {
                format!(
                    "{} methods{}",
                    methods.len(),
                    if all > 0 && methods.len() >= all {
                        format!(" (all of the {subject_word})")
                    } else {
                        String::new()
                    }
                )
            } else {
                methods.join(", ")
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
        rows
    });
    let mut rows: Vec<(bool, String)> = per_file.into_iter().flatten().collect();
    let tests = rows.iter().filter(|(t, _)| *t).count();
    let _ = writeln!(
        out,
        "{} impls of {name} ({} production, {tests} test) · searched {} {} files",
        rows.len(),
        rows.len() - tests,
        files.len(),
        word(&files)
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
