//! `gx search --why`: the conditions under which a hit runs (spec 0001,
//! section D). `cond` lines are the enclosing `if`, `else`, `match` arms and
//! loops; `guard` lines are earlier statements that can leave early.

use tree_sitter::Node;

use crate::render::cut;

/// One added line: its number, its tag (`cond` or `guard`) and its text.
pub struct Context {
    pub line: usize,
    pub tag: &'static str,
    pub text: String,
}

fn row(n: Node) -> usize {
    n.start_position().row + 1
}

/// The line of the first child token of kind `kw`, else the node's own.
fn keyword_line(n: Node, kw: &str) -> usize {
    let mut c = n.walk();
    let line = n
        .children(&mut c)
        .find(|ch| ch.kind() == kw)
        .map(row)
        .unwrap_or_else(|| row(n));
    line
}

fn is_loop(kind: &str) -> bool {
    matches!(
        kind,
        "for_expression" | "while_expression" | "loop_expression"
    )
}

/// The first expression in source order by which `n` can leave early: a
/// `return`, or a `break` / `continue` not inside a loop within `n`; nothing
/// inside a nested function item or closure counts.
fn first_exit(n: Node, in_loop: bool) -> Option<&'static str> {
    match n.kind() {
        "function_item" | "closure_expression" => return None,
        "return_expression" => return Some("returns"),
        "break_expression" if !in_loop => return Some("breaks"),
        "continue_expression" if !in_loop => return Some("continues"),
        _ => {}
    }
    let in_loop = in_loop || is_loop(n.kind());
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        if let Some(x) = first_exit(ch, in_loop) {
            return Some(x);
        }
    }
    None
}

/// The `cond` and `guard` lines of the hit at bytes `start..end`, or none
/// when the hit is not inside a function. Line texts are cut at `width`
/// (spec 0004, section I).
pub fn context(root: Node, start: usize, end: usize, lines: &[&str], width: usize) -> Vec<Context> {
    let Some(hit) = root.descendant_for_byte_range(start, end) else {
        return Vec::new();
    };
    // The hit and its ancestors up to the innermost function or closure.
    let mut path = vec![hit];
    let mut cur = hit;
    loop {
        if matches!(cur.kind(), "function_item" | "closure_expression") {
            break;
        }
        match cur.parent() {
            Some(p) => {
                path.push(p);
                cur = p;
            }
            None => return Vec::new(),
        }
    }
    // A closure counts only inside a function item.
    if cur.kind() == "closure_expression" {
        let mut p = cur.parent();
        while let Some(n) = p {
            if n.kind() == "function_item" {
                break;
            }
            p = n.parent();
        }
        if p.is_none() {
            return Vec::new();
        }
    }
    let text = |line: usize| cut(lines.get(line - 1).unwrap_or(&"").trim(), width);
    let mut out = Vec::new();
    let cond = |line: usize, out: &mut Vec<Context>| {
        out.push(Context {
            line,
            tag: "cond",
            text: text(line),
        })
    };
    for w in path.windows(2) {
        let (child, n) = (w[0], w[1]);
        let via = |field: &str| n.child_by_field_name(field) == Some(child);
        match n.kind() {
            "if_expression" if via("consequence") || via("alternative") => {
                cond(keyword_line(n, "if"), &mut out);
            }
            "else_clause" if child.is_named() => {
                cond(keyword_line(n, "else"), &mut out);
            }
            "match_arm" => {
                if let Some(m) = n
                    .parent()
                    .and_then(|b| b.parent())
                    .filter(|m| m.kind() == "match_expression")
                {
                    cond(keyword_line(m, "match"), &mut out);
                    cond(row(n), &mut out);
                }
            }
            k if is_loop(k) && via("body") => {
                cond(row(n), &mut out);
            }
            "block" => {
                let mut c = n.walk();
                for stmt in n.named_children(&mut c) {
                    if stmt == child {
                        break;
                    }
                    if let Some(tag) = first_exit(stmt, false) {
                        let line = row(stmt);
                        out.push(Context {
                            line,
                            tag: "guard",
                            text: format!("{}  ({tag})", text(line)),
                        });
                    }
                }
            }
            _ => {}
        }
    }
    out
}
