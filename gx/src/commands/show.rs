//! `gx show`: numbered source by range or symbol.

use std::fmt::Write as _;
use std::path::Path;

use regex::Regex;

use crate::files::{display, in_test_dir, is_rust, read};
use crate::opts::Opts;
use crate::render::clip;
use crate::symbols::parse;

pub fn cmd_show(o: &Opts) -> Result<String, String> {
    let file = o.args.first().ok_or("show needs a file")?;
    if o.args.len() < 2 {
        return Err("show needs at least one target (120-160, name, or Type::name)".into());
    }
    let budget = o.budget.unwrap_or(12000);
    let p = Path::new(file);
    let src = read(p).ok_or(format!("cannot read {file}"))?;
    let lines: Vec<&str> = src.lines().collect();
    let parsed = if is_rust(p) {
        parse(&src, in_test_dir(p))
    } else {
        None
    };
    let range = Regex::new(r"^(\d+)(?:-(\d+))?$").unwrap();
    let mut chunks: Vec<(usize, usize, String)> = Vec::new();
    for t in &o.args[1..] {
        if let Some(c) = range.captures(t) {
            let a: usize = c[1].parse().unwrap_or(1);
            let b: usize = c
                .get(2)
                .map(|m| m.as_str().parse().unwrap_or(a))
                .unwrap_or(a);
            chunks.push((a.max(1), b.min(lines.len()), format!("lines {a}-{b}")));
            continue;
        }
        let Some(parsed) = &parsed else {
            return Err(format!("{file}: symbol targets need a Rust file"));
        };
        let (owner, name) = match t.rsplit_once("::") {
            Some((a, b)) => (Some(a), b),
            None => (None, t.as_str()),
        };
        let mut n = 0;
        for s in &parsed.syms {
            let hit = (s.name == name || s.label == *t)
                && owner.map(|ow| s.path.contains(ow)).unwrap_or(true);
            if hit {
                chunks.push((s.start_line, s.end_line, s.path.clone()));
                n += 1;
            }
        }
        if n == 0 {
            chunks.push((
                0,
                0,
                format!("{t}: no such symbol (try `gx outline {file}`)"),
            ));
        }
    }
    let mut out = String::new();
    for (a, b, label) in chunks {
        if a == 0 {
            let _ = writeln!(out, "── {label}");
            continue;
        }
        let _ = writeln!(out, "── {}:{a}-{b}  {}", display(p), clip(&label, 110));
        for ln in a..=b {
            let row = format!("{ln:>5}  {}\n", lines.get(ln - 1).unwrap_or(&""));
            if out.len() + row.len() > budget {
                let _ = writeln!(
                    out,
                    "budget reached at line {ln}: continue with `gx show {file} {ln}-{b}`"
                );
                return Ok(out);
            }
            out.push_str(&row);
        }
    }
    Ok(out)
}
