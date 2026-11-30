//! `gx outline`: the symbols of a file.

use std::fmt::Write as _;
use std::path::Path;

use crate::files::{display, is_test_path, read};
use crate::lang;
use crate::opts::Opts;
use crate::par;
use crate::render::clip;
use crate::symbols::{Sym, parse};

pub fn cmd_outline(o: &Opts) -> Result<String, String> {
    if o.args.is_empty() {
        return Err("outline needs a file".into());
    }
    let budget = o.budget.unwrap_or(6000);
    let mut out = String::new();
    // Spec 0007, section B: the files are read and parsed on several
    // threads, and printed in the order given.
    for read in par::map(&o.args, |a| read_outline(a)) {
        render_outline(&read?, &mut out, budget);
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

/// A file read and parsed for its outline.
struct Outline {
    /// The first line, without its newline.
    first: String,
    /// The line range asked for, if any.
    range: Option<(usize, usize)>,
    /// The file's symbols; `None` for a file whose structure is not read.
    syms: Option<Vec<Sym>>,
}

/// Reads and parses file `a` for its outline: a first line with the file
/// and its line count, then its symbols. With `a` written `<file>:<A>-<B>`,
/// only the symbols of which at least one line is in A to B.
fn read_outline(a: &str) -> Result<Outline, String> {
    let (a, range) = match with_range(a) {
        Some((f, x, y)) => (f, Some((x, y))),
        None => (a, None),
    };
    let src = read(Path::new(a)).ok_or(format!("cannot read {a}"))?;
    outline_of(a, &src, range)
}

/// Appends the outline of file `a`, whose text `src` is already read, to
/// `out` (`a` is a file, without a line range).
pub fn outline_text(a: &str, src: &str, out: &mut String, budget: usize) -> Result<(), String> {
    render_outline(&outline_of(a, src, None)?, out, budget);
    Ok(())
}

/// Parses file `a` of text `src` for its outline, of the lines `range`.
fn outline_of(a: &str, src: &str, range: Option<(usize, usize)>) -> Result<Outline, String> {
    let p = Path::new(a);
    let n = src.lines().count();
    let first = match range {
        Some((x, y)) => format!(
            "{}  ({n} lines; items that touch lines {x}-{y})",
            display(p)
        ),
        None => format!("{}  ({n} lines)", display(p)),
    };
    let syms = match lang::of_path(p) {
        Some(l) => Some(
            parse(l, src, is_test_path(p))
                .ok_or(format!("cannot parse {a}"))?
                .syms,
        ),
        None => None,
    };
    Ok(Outline { first, range, syms })
}

/// Appends an outline read by [`read_outline`] to `out`: its first line,
/// then one row per symbol while `out` stays within `budget`.
fn render_outline(o: &Outline, out: &mut String, budget: usize) {
    let _ = writeln!(out, "{}", o.first);
    let Some(syms) = &o.syms else {
        // Spec 0004, section K, and spec 0006, section G.
        out.push_str(
            "  no outline: structure is read from Rust, TypeScript, JavaScript and C# files only\n",
        );
        return;
    };
    let range = o.range;
    let mut left = 0;
    let touches = |s: &Sym| match range {
        Some((x, y)) => s.start_line <= y && s.end_line >= x,
        None => true,
    };
    for s in syms.iter().filter(|s| touches(s)) {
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
}
