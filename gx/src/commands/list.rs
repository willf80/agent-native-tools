//! `gx files`: the files `search` would consider, with their line counts
//! (spec 0004, section J).

use std::fmt::Write as _;

use crate::files::{display, read, walk};
use crate::opts::Opts;

/// `1 file`, `2 files`, `0 files`.
fn count(n: usize, one: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {one}s")
    }
}

pub fn cmd_files(o: &Opts) -> Result<String, String> {
    let mut paths = o.args.clone();
    if paths.is_empty() {
        paths.push(".".into());
    }
    let budget = o.budget.unwrap_or(6000);
    let mut rows: Vec<String> = Vec::new();
    let mut lines = 0;
    for f in walk(&paths, &o.filter) {
        let n = match read(&f) {
            Some(src) => {
                let n = src.lines().count();
                lines += n;
                n.to_string()
            }
            None => "-".into(),
        };
        rows.push(format!("{n:>7}  {}\n", display(&f)));
    }
    let mut out = format!("{}, {}\n", count(rows.len(), "file"), count(lines, "line"));
    let mut left = 0;
    for r in &rows {
        if left > 0 || out.len() + r.len() > budget {
            left += 1;
        } else {
            out.push_str(r);
        }
    }
    if left > 0 {
        let _ = writeln!(
            out,
            "budget reached, {left} files not shown: narrow with a path or --include, or raise --budget"
        );
    }
    Ok(out)
}
