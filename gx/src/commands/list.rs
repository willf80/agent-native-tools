//! `gx files`: the files `search` would consider, with their line counts
//! (spec 0004, section J).

use std::fmt::Write as _;

use crate::files::{display, missing, read, walk};
use crate::opts::Opts;
use crate::par;
use crate::render::{missing_notes, note_lines};

/// `1 file`, `2 files`, `0 files`.
fn count(n: usize, one: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {one}s")
    }
}

/// Runs `files`: its output, and whether none of the paths named exists
/// (spec 0005, section B).
pub fn cmd_files(o: &Opts) -> Result<(String, bool), String> {
    let mut paths = o.args.clone();
    let gone = missing(&paths);
    let failed = !paths.is_empty() && gone.len() == paths.len();
    if paths.is_empty() {
        paths.push(".".into());
    }
    let budget = o.budget.unwrap_or(6000);
    let mut rows: Vec<String> = Vec::new();
    let mut lines = 0;
    let files = walk(&paths, &o.filter);
    let counts = par::map(&files, |f| read(f).map(|src| src.lines().count()));
    for (f, n) in files.iter().zip(counts) {
        let n = match n {
            Some(n) => {
                lines += n;
                n.to_string()
            }
            None => "-".into(),
        };
        rows.push(format!("{n:>7}  {}\n", display(f)));
    }
    let mut out = format!("{}, {}\n", count(rows.len(), "file"), count(lines, "line"));
    out.push_str(&note_lines(&missing_notes(&gone)));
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
    Ok((out, failed))
}
