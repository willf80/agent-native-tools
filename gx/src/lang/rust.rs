//! Rust: the first language gx read, moved here unchanged (spec 0006,
//! "Code organisation and tests", item 2).

use std::collections::BTreeSet;

use regex::Regex;
use tree_sitter::Node;

use super::{Members, SymInfo, Syntax, field_text, keyword_line, row, via};
use crate::classify::Kind;
use crate::render::{one_line, text};
use crate::symbols::base_name;

pub struct Rust;

const SYM_KINDS: &[&str] = &[
    "function_item",
    "function_signature_item",
    "impl_item",
    "struct_item",
    "enum_item",
    "union_item",
    "trait_item",
    "mod_item",
    "macro_definition",
    "const_item",
    "static_item",
    "type_item",
];

const DEF_KINDS: &[&str] = &[
    "function_item",
    "function_signature_item",
    "struct_item",
    "enum_item",
    "union_item",
    "trait_item",
    "mod_item",
    "macro_definition",
    "const_item",
    "static_item",
    "type_item",
    "enum_variant",
    "field_declaration",
];

fn is_loop(kind: &str) -> bool {
    matches!(
        kind,
        "for_expression" | "while_expression" | "loop_expression"
    )
}

/// The names of the children of kind `kind` of the body of `n`.
fn body_fns(n: Node, src: &[u8], kind: &str) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(body) = n.child_by_field_name("body") {
        let mut c = body.walk();
        for ch in body.children(&mut c) {
            if ch.kind() == kind {
                if let Some(name) = ch.child_by_field_name("name") {
                    v.push(text(name, src).to_string());
                }
            }
        }
    }
    v
}

/// Whether `node` is an identifier inside the token tree of a macro
/// invocation (not within a macro definition) whose next sibling token is a
/// parenthesised group (spec 0002, section C).
fn macro_arg_call(node: Node) -> bool {
    if node.kind() != "identifier" {
        return false;
    }
    let paren = node
        .next_sibling()
        .filter(|n| n.kind() == "token_tree")
        .and_then(|n| n.child(0))
        .map(|c| c.kind() == "(")
        .unwrap_or(false);
    if !paren {
        return false;
    }
    let mut in_tree = false;
    let mut cur = node.parent();
    while let Some(n) = cur {
        match n.kind() {
            "token_tree" => {}
            "macro_invocation" if in_tree => {
                // Not inside a macro definition, at any depth.
                let mut up = n.parent();
                while let Some(u) = up {
                    if u.kind() == "macro_definition" {
                        return false;
                    }
                    up = u.parent();
                }
                return true;
            }
            _ => return false,
        }
        in_tree = true;
        cur = n.parent();
    }
    false
}

impl Syntax for Rust {
    fn symbol(&self, n: Node, src: &[u8]) -> Option<SymInfo> {
        if !SYM_KINDS.contains(&n.kind()) {
            return None;
        }
        let f = |field: &str| field_text(n, field, src);
        let word = match n.kind() {
            "function_item" | "function_signature_item" => "fn",
            "impl_item" => {
                let ty = f("type")?;
                let tp = f("type_parameters").unwrap_or_default();
                let label = match f("trait") {
                    Some(tr) => format!("impl{tp} {tr} for {ty}"),
                    None => format!("impl{tp} {ty}"),
                };
                return Some(SymInfo {
                    label,
                    name: ty,
                    is_fn: false,
                    ctor: false,
                });
            }
            "struct_item" => "struct",
            "enum_item" => "enum",
            "union_item" => "union",
            "trait_item" => "trait",
            "mod_item" => "mod",
            "macro_definition" => "macro",
            "const_item" => "const",
            "static_item" => "static",
            "type_item" => "type",
            _ => return None,
        };
        let x = f("name")?;
        let label = if n.kind() == "macro_definition" {
            format!("macro {x}!")
        } else {
            format!("{word} {x}")
        };
        Some(SymInfo {
            label,
            name: x,
            is_fn: matches!(n.kind(), "function_item" | "function_signature_item"),
            ctor: false,
        })
    }

    fn test_attr(&self, n: Node, src: &[u8]) -> bool {
        let mut p = n.prev_sibling();
        while let Some(s) = p {
            match s.kind() {
                "attribute_item" => {
                    let t: String = text(s, src)
                        .chars()
                        .filter(|c| !c.is_whitespace())
                        .collect();
                    if t.contains("cfg(test)")
                        || t.contains("cfg(all(test")
                        || t.contains("cfg(any(test")
                        || t == "#[test]"
                        || t.ends_with("::test]")
                    {
                        return true;
                    }
                }
                "line_comment" | "block_comment" => {}
                _ => break,
            }
            p = s.prev_sibling();
        }
        false
    }

    fn test_scope(&self, n: Node) -> bool {
        n.kind() == "mod_item"
    }

    fn subject(&self, n: Node) -> bool {
        n.kind() == "trait_item"
    }

    fn bases(&self, n: Node, src: &[u8]) -> Vec<String> {
        self.owner_alias(n, src).into_iter().collect()
    }

    fn owner_alias(&self, n: Node, src: &[u8]) -> Option<String> {
        if n.kind() != "impl_item" {
            return None;
        }
        n.child_by_field_name("trait")
            .map(|t| base_name(text(t, src)))
    }

    fn members(&self, n: Node, src: &[u8]) -> Option<Members> {
        match n.kind() {
            "impl_item" => Some(Members {
                required: Vec::new(),
                provided: Vec::new(),
                defines: body_fns(n, src, "function_item"),
            }),
            "trait_item" => Some(Members {
                required: body_fns(n, src, "function_signature_item"),
                provided: body_fns(n, src, "function_item"),
                defines: Vec::new(),
            }),
            _ => None,
        }
    }

    fn defines_all(&self) -> bool {
        true
    }

    fn classify(&self, root: Node, s: usize, e: usize) -> (Kind, bool) {
        let Some(node) = root.descendant_for_byte_range(s, e) else {
            return (Kind::Ref, false);
        };
        let mut cur = Some(node);
        while let Some(n) = cur {
            match n.kind() {
                "line_comment" | "block_comment" | "doc_comment" => {
                    return (Kind::Comment, false);
                }
                "string_literal" | "raw_string_literal" | "char_literal" | "string_content" => {
                    return (Kind::Str, false);
                }
                "use_declaration" | "extern_crate_declaration" => return (Kind::Use, false),
                _ => {}
            }
            cur = n.parent();
        }
        if let Some(p) = node.parent() {
            if DEF_KINDS.contains(&p.kind()) && via(p, "name", node) {
                return (Kind::Def, false);
            }
        }
        if macro_arg_call(node) {
            return (Kind::Call, false);
        }
        let mut c = node;
        while let Some(p) = c.parent() {
            let via = |field: &str| via(p, field, c);
            match p.kind() {
                "call_expression" => {
                    if via("function") {
                        return (Kind::Call, false);
                    }
                    break;
                }
                "macro_invocation" => {
                    if via("macro") {
                        return (Kind::Call, true);
                    }
                    break;
                }
                "field_expression" if via("field") => c = p,
                "scoped_identifier" if via("name") => c = p,
                "generic_function" if via("function") => c = p,
                _ => break,
            }
        }
        let mut cur = Some(node);
        while let Some(n) = cur {
            if n.kind() == "impl_item" {
                if let Some(b) = n.child_by_field_name("body") {
                    if e <= b.start_byte() {
                        return (Kind::Impl, false);
                    }
                }
                break;
            }
            cur = n.parent();
        }
        (Kind::Ref, false)
    }

    fn stops(&self, kind: &str) -> bool {
        matches!(kind, "function_item" | "closure_expression")
    }

    /// A closure counts only inside a function item.
    fn walk_counts(&self, top: Node) -> bool {
        if top.kind() != "closure_expression" {
            return true;
        }
        let mut p = top.parent();
        while let Some(n) = p {
            if n.kind() == "function_item" {
                return true;
            }
            p = n.parent();
        }
        false
    }

    fn conds(&self, n: Node, child: Node, out: &mut Vec<usize>) {
        let via = |field: &str| via(n, field, child);
        match n.kind() {
            "if_expression" if via("consequence") || via("alternative") => {
                out.push(keyword_line(n, "if"));
            }
            "else_clause" if child.is_named() => {
                out.push(keyword_line(n, "else"));
            }
            "match_arm" => {
                if let Some(m) = n
                    .parent()
                    .and_then(|b| b.parent())
                    .filter(|m| m.kind() == "match_expression")
                {
                    out.push(keyword_line(m, "match"));
                    out.push(row(n));
                }
            }
            k if is_loop(k) && via("body") => out.push(row(n)),
            _ => {}
        }
    }

    fn is_loop(&self, kind: &str) -> bool {
        is_loop(kind)
    }

    fn exit(&self, kind: &str) -> Option<&'static str> {
        match kind {
            "return_expression" => Some("returns"),
            "break_expression" => Some("breaks"),
            "continue_expression" => Some("continues"),
            _ => None,
        }
    }

    fn is_block(&self, kind: &str) -> bool {
        kind == "block"
    }
}

// ---------------------------------------------------------------- matches

/// What a site of `gx matches` is.
pub enum SiteKind {
    /// A `match` expression, its last line, its verdict rank and text, and
    /// the variants it names.
    Match {
        end_line: usize,
        rank: u8,
        verdict: String,
        names: Vec<String>,
    },
    /// A `matches!` invocation, with its text.
    Matches(String),
    /// An `if let` / `while let` pattern, with its text.
    IfLet(String),
}

/// One site that pattern-matches on an enum.
pub struct Site {
    pub line: usize,
    /// The first byte of the site, to find its enclosing symbol.
    pub byte: usize,
    pub kind: SiteKind,
}

/// Whether `n` lies inside an `impl` block whose type is the enum `name`
/// (`impl Enum`, `impl Trait for Enum`, generic arguments or not): the
/// innermost enclosing `impl` decides.
fn in_impl_of(n: Node, src: &[u8], name: &str) -> bool {
    let mut cur = n.parent();
    while let Some(p) = cur {
        if p.kind() == "impl_item" {
            return p
                .child_by_field_name("type")
                .map(|t| base_name(text(t, src)) == base_name(name))
                .unwrap_or(false);
        }
        cur = p.parent();
    }
    false
}

fn walk_nodes<'a>(n: Node<'a>, f: &mut dyn FnMut(Node<'a>)) {
    f(n);
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        walk_nodes(ch, f);
    }
}

/// The sites of the tree `root` that pattern-match on the enum `name`
/// (spec 0001 and spec 0002, section F), in tree order.
pub fn match_sites(root: Node, src: &[u8], name: &str) -> Vec<Site> {
    let variant = Regex::new(&format!(r"\b{}::(\w+)", regex::escape(name))).unwrap();
    let binding = Regex::new(r"^[a-z_][a-z0-9_]*$").unwrap();
    // Inside an impl of the enum, `Self::` reads as `<name>::` (spec 0002,
    // section F).
    let self_path = Regex::new(r"\bSelf::").unwrap();
    let as_enum = format!("{name}::");
    let mut sites = Vec::new();
    walk_nodes(root, &mut |n| {
        let read_self = |t: String| -> String {
            if t.contains("Self::") && in_impl_of(n, src, name) {
                self_path.replace_all(&t, as_enum.as_str()).into_owned()
            } else {
                t
            }
        };
        match n.kind() {
            "match_expression" => {
                let Some(body) = n.child_by_field_name("body") else {
                    return;
                };
                let mut variants: BTreeSet<String> = BTreeSet::new();
                let (mut top_wild, mut nested_wild) = (None, false);
                let mut c = body.walk();
                for arm in body.children(&mut c).filter(|a| a.kind() == "match_arm") {
                    let Some(pat) = arm.child_by_field_name("pattern") else {
                        continue;
                    };
                    let guarded = pat.child_by_field_name("condition").is_some();
                    let t = one_line(text(pat, src));
                    for cap in variant.captures_iter(&read_self(t.clone())) {
                        variants.insert(cap[1].to_string());
                    }
                    if !guarded && (t == "_" || binding.is_match(&t)) {
                        top_wild = Some(arm.start_position().row + 1);
                    } else if t.contains('_')
                        && Regex::new(r"(^|[^\w])_([^\w]|$)").unwrap().is_match(&t)
                    {
                        nested_wild = true;
                    }
                }
                if variants.is_empty() {
                    return;
                }
                let (rank, verdict) = match (top_wild, nested_wild) {
                    (Some(l), _) => (1, format!("SILENT  wildcard arm at line {l}")),
                    (None, true) => (
                        2,
                        "CHECK   no top-level wildcard, but a nested `_`".to_string(),
                    ),
                    (None, false) => (0, "BREAKS  no wildcard arm".to_string()),
                };
                sites.push(Site {
                    line: row(n),
                    byte: n.start_byte(),
                    kind: SiteKind::Match {
                        end_line: n.end_position().row + 1,
                        rank,
                        verdict,
                        names: variants.into_iter().collect(),
                    },
                });
            }
            "macro_invocation" => {
                let is_matches = n
                    .child_by_field_name("macro")
                    .map(|m| text(m, src) == "matches")
                    .unwrap_or(false);
                let t = one_line(text(n, src));
                if is_matches && variant.is_match(&read_self(t.clone())) {
                    sites.push(Site {
                        line: row(n),
                        byte: n.start_byte(),
                        kind: SiteKind::Matches(t),
                    });
                }
            }
            "let_condition" => {
                let t = n
                    .child_by_field_name("pattern")
                    .map(|p| one_line(text(p, src)))
                    .unwrap_or_default();
                if variant.is_match(&read_self(t.clone())) {
                    sites.push(Site {
                        line: row(n),
                        byte: n.start_byte(),
                        kind: SiteKind::IfLet(t),
                    });
                }
            }
            _ => {}
        }
    });
    sites
}
