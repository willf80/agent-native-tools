//! `gx outline`: the symbols of a file.

use std::fmt::Write as _;
use std::path::Path;

use crate::files::{display, is_test_path, read};
use crate::lang;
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

/// `<file>:<A>-<B>` when `a` is not itself a file and `<file>` is one
/// (spec 0005, section E): the file and the range.
fn with_range(a: &str) -> Option<(&str, usize, usize)> {
    if Path::new(a).is_file() {
        return None;
    }
    let (file, r) = a.rsplit_once(':')?;
    let (x, y) = r.split_once('-')?;
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    if !digits(x) || !digits(y) || !Path::new(file).is_file() {
        return None;
    }
    Some((file, x.parse().ok()?, y.parse().ok()?))
}

/// Appends the outline of file `a` to `out`: a first line with the file and
/// its line count, then one row per symbol while `out` stays within
/// `budget`. With `a` written `<file>:<A>-<B>`, only the symbols of which
/// at least one line is in A to B.
pub fn outline_one(a: &str, out: &mut String, budget: usize) -> Result<(), String> {
    let (a, range) = match with_range(a) {
        Some((f, x, y)) => (f, Some((x, y))),
        None => (a, None),
    };
    let p = Path::new(a);
    let src = read(p).ok_or(format!("cannot read {a}"))?;
    let n = src.lines().count();
    match range {
        Some((x, y)) => {
            let _ = writeln!(
                out,
                "{}  ({n} lines; items that touch lines {x}-{y})",
                display(p)
            );
        }
        None => {
            let _ = writeln!(out, "{}  ({n} lines)", display(p));
        }
    }
    let Some(l) = lang::of_path(p) else {
        // Spec 0004, section K, and spec 0006, section G.
        out.push_str(
            "  no outline: structure is read from Rust, TypeScript, JavaScript and C# files only\n",
        );
        return Ok(());
    };
    let parsed = parse(l, &src, is_test_path(p)).ok_or(format!("cannot parse {a}"))?;
    let mut left = 0;
    let touches = |s: &crate::symbols::Sym| match range {
        Some((x, y)) => s.start_line <= y && s.end_line >= x,
        None => true,
    };
    for s in parsed.syms.iter().filter(|s| touches(s)) {
        let row = format!(
            "  {:>5}-{:<5} {}{}{}\n",
            s.start_line,
            s.end_line,
            "  ".repeat(s.depth),
            clip(&s.label, 110),
            if s.test && (s.depth == 0 || s.test_scope) {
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
