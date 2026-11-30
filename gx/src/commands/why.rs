//! `gx search --why`: the conditions under which a hit runs (spec 0001,
//! section D). `cond` lines are the enclosing `if`, `else`, `match` arms and
//! loops; `guard` lines are earlier statements that can leave early.

use tree_sitter::Node;

use crate::lang::{Language, Syntax, row};
use crate::render::cut;

/// One added line: its number, its tag (`cond` or `guard`) and its text.
pub struct Context {
    pub line: usize,
    pub tag: &'static str,
    pub text: String,
}

/// The first exit in source order by which `n` can leave early: a `return`
/// or a `throw`, a `break` outside any loop and switch within `n`, a
/// `continue` outside any loop within `n`; nothing inside a node at which
/// the walk stops counts (spec 0006, section E).
fn first_exit(syn: &dyn Syntax, n: Node, in_loop: bool, in_switch: bool) -> Option<&'static str> {
    let k = n.kind();
    if syn.stops(k) {
        return None;
    }
    match syn.exit(k) {
        Some(w @ ("returns" | "throws")) => return Some(w),
        Some(w @ "breaks") if !in_loop && !in_switch => return Some(w),
        Some(w @ "continues") if !in_loop => return Some(w),
        _ => {}
    }
    let in_loop = in_loop || syn.is_loop(k);
    let in_switch = in_switch || syn.is_switch(k);
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        if let Some(x) = first_exit(syn, ch, in_loop, in_switch) {
            return Some(x);
        }
    }
    None
}

/// The `cond` and `guard` lines of the hit at bytes `start..end`, or none
/// when the hit is not inside a function. Line texts are cut at `width`
/// (spec 0004, section I).
pub fn context(
    lang: &Language,
    root: Node,
    start: usize,
    end: usize,
    lines: &[&str],
    width: usize,
) -> Vec<Context> {
    let syn = lang.syntax;
    let Some(hit) = root.descendant_for_byte_range(start, end) else {
        return Vec::new();
    };
    // The hit and its ancestors up to the innermost function.
    let mut path = vec![hit];
    let mut cur = hit;
    while !syn.stops(cur.kind()) {
        match cur.parent() {
            Some(p) => {
                path.push(p);
                cur = p;
            }
            None => return Vec::new(),
        }
    }
    if !syn.walk_counts(cur) {
        return Vec::new();
    }
    let text = |line: usize| cut(lines.get(line - 1).unwrap_or(&"").trim(), width);
    let mut out = Vec::new();
    let mut conds = Vec::new();
    for w in path.windows(2) {
        let (child, n) = (w[0], w[1]);
        conds.clear();
        syn.conds(n, child, &mut conds);
        for &line in &conds {
            out.push(Context {
                line,
                tag: "cond",
                text: text(line),
            });
        }
        if syn.is_block(n.kind()) {
            let mut c = n.walk();
            for stmt in n.named_children(&mut c) {
                if stmt == child {
                    break;
                }
                if let Some(tag) = first_exit(syn, stmt, false, false) {
                    let line = row(stmt);
                    out.push(Context {
                        line,
                        tag: "guard",
                        text: format!("{}  ({tag})", text(line)),
                    });
                }
            }
        }
    }
    out
}
