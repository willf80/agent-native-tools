//! `gx outline`: the symbols of a file.

use std::fmt::Write as _;
use std::path::Path;

use crate::files::{display, in_test_dir, is_rust, read};
use crate::opts::Opts;
use crate::render::clip;
use crate::symbols::parse;

pub fn cmd_outline(o: &Opts) -> Result<String, String> {
    if o.args.is_empty() {
        return Err("outline needs a file".into());
    }
    let budget = o.budget.unwrap_or(6000);
    let mut out = String::new();
    for a in &o.args {
        outline_one(a, &mut out, budget)?;
    }
    Ok(out)
}

/// Appends the outline of file `a` to `out`: a first line with the file and
/// its line count, then one row per symbol while `out` stays within
/// `budget`.
pub fn outline_one(a: &str, out: &mut String, budget: usize) -> Result<(), String> {
    let p = Path::new(a);
    let src = read(p).ok_or(format!("cannot read {a}"))?;
    let _ = writeln!(out, "{}  ({} lines)", display(p), src.lines().count());
    if !is_rust(p) {
        // Spec 0004, section K.
        out.push_str("  no outline: structure is read from Rust files only\n");
        return Ok(());
    }
    let parsed = parse(&src, in_test_dir(p)).ok_or(format!("cannot parse {a}"))?;
    let mut left = 0;
    for s in &parsed.syms {
        let row = format!(
            "  {:>5}-{:<5} {}{}{}\n",
            s.start_line,
            s.end_line,
            "  ".repeat(s.depth),
            clip(&s.label, 110),
            if s.test && (s.depth == 0 || s.kind == "mod_item") {
                "  (test)"
            } else {
                ""
            }
        );
        if out.len() + row.len() > budget {
            left += 1;
        } else {
            out.push_str(&row);
        }
    }
    if left > 0 {
        let _ = writeln!(
            out,
            "budget reached, {left} symbols not shown: raise --budget"
        );
    }
    Ok(())
}
