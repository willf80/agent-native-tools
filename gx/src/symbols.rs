//! Symbols: the items of a Rust file, with their nesting and line ranges.

use tree_sitter::{Node, Parser, Tree};

use crate::render::{one_line, text};

pub const SYM_KINDS: &[&str] = &[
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

#[derive(Clone, Debug, Default)]
pub struct Sym {
    pub kind: &'static str,
    pub label: String,
    pub path: String,
    pub name: String,
    pub start_line: usize,
    pub end_line: usize,
    pub start_byte: usize,
    pub end_byte: usize,
    pub depth: usize,
    pub test: bool,
    pub trait_base: Option<String>,
    pub methods: Vec<String>,
    pub required: Vec<String>,
    /// Index of the enclosing symbol, if any.
    pub parent: Option<usize>,
    /// Byte where the item's `{`-delimited body starts, if it has one.
    pub body_start: Option<usize>,
}

pub fn has_test_attr(n: Node, src: &[u8]) -> bool {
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

pub fn base_name(t: &str) -> String {
    let s = t.split('<').next().unwrap_or(t).trim();
    s.rsplit("::").next().unwrap_or(s).trim().to_string()
}

pub fn body_fns(n: Node, src: &[u8], kind: &str) -> Vec<String> {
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

pub fn sym_label(n: Node, src: &[u8]) -> Option<(String, String)> {
    let f = |field: &str| n.child_by_field_name(field).map(|c| one_line(text(c, src)));
    Some(match n.kind() {
        "function_item" | "function_signature_item" => {
            let x = f("name")?;
            (format!("fn {x}"), x)
        }
        "impl_item" => {
            let ty = f("type")?;
            let tp = f("type_parameters").unwrap_or_default();
            match f("trait") {
                Some(tr) => (format!("impl{tp} {tr} for {ty}"), ty),
                None => (format!("impl{tp} {ty}"), ty),
            }
        }
        "struct_item" => {
            let x = f("name")?;
            (format!("struct {x}"), x)
        }
        "enum_item" => {
            let x = f("name")?;
            (format!("enum {x}"), x)
        }
        "union_item" => {
            let x = f("name")?;
            (format!("union {x}"), x)
        }
        "trait_item" => {
            let x = f("name")?;
            (format!("trait {x}"), x)
        }
        "mod_item" => {
            let x = f("name")?;
            (format!("mod {x}"), x)
        }
        "macro_definition" => {
            let x = f("name")?;
            (format!("macro {x}!"), x)
        }
        "const_item" => {
            let x = f("name")?;
            (format!("const {x}"), x)
        }
        "static_item" => {
            let x = f("name")?;
            (format!("static {x}"), x)
        }
        "type_item" => {
            let x = f("name")?;
            (format!("type {x}"), x)
        }
        _ => return None,
    })
}

pub fn collect(
    node: Node,
    src: &[u8],
    path: &str,
    depth: usize,
    test: bool,
    parent: Option<usize>,
    out: &mut Vec<Sym>,
) {
    let mut cur = node.walk();
    for ch in node.children(&mut cur) {
        if SYM_KINDS.contains(&ch.kind()) {
            if let Some((label, name)) = sym_label(ch, src) {
                let t = test || has_test_attr(ch, src);
                let p = if path.is_empty() {
                    label.clone()
                } else {
                    format!("{path} > {label}")
                };
                let mut s = Sym {
                    kind: SYM_KINDS
                        .iter()
                        .copied()
                        .find(|k| *k == ch.kind())
                        .unwrap_or(""),
                    label,
                    path: p.clone(),
                    name,
                    start_line: ch.start_position().row + 1,
                    end_line: ch.end_position().row + 1,
                    start_byte: ch.start_byte(),
                    end_byte: ch.end_byte(),
                    depth,
                    test: t,
                    parent,
                    body_start: ch
                        .child_by_field_name("body")
                        .filter(|b| src.get(b.start_byte()) == Some(&b'{'))
                        .map(|b| b.start_byte()),
                    ..Default::default()
                };
                if ch.kind() == "impl_item" {
                    s.trait_base = ch
                        .child_by_field_name("trait")
                        .map(|t| base_name(text(t, src)));
                    s.methods = body_fns(ch, src, "function_item");
                }
                if ch.kind() == "trait_item" {
                    s.methods = body_fns(ch, src, "function_item");
                    s.required = body_fns(ch, src, "function_signature_item");
                }
                out.push(s);
                let me = Some(out.len() - 1);
                collect(ch, src, &p, depth + 1, t, me, out);
                continue;
            }
        }
        collect(ch, src, path, depth, test, parent, out);
    }
}

pub struct Parsed {
    pub tree: Tree,
    pub syms: Vec<Sym>,
}

/// Whether the Rust grammar can be loaded into a parser.
pub fn language_loads() -> bool {
    Parser::new()
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .is_ok()
}

pub fn parse(src: &str, file_test: bool) -> Option<Parsed> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .ok()?;
    let tree = parser.parse(src, None)?;
    let mut syms = Vec::new();
    collect(
        tree.root_node(),
        src.as_bytes(),
        "",
        0,
        file_test,
        None,
        &mut syms,
    );
    Some(Parsed { tree, syms })
}

pub fn innermost(syms: &[Sym], byte: usize) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, s) in syms.iter().enumerate() {
        if s.start_byte <= byte && byte < s.end_byte {
            if best.map(|b| syms[b].depth <= s.depth).unwrap_or(true) {
                best = Some(i);
            }
        }
    }
    best
}

pub fn walk_nodes<'a>(n: Node<'a>, f: &mut dyn FnMut(Node<'a>)) {
    f(n);
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        walk_nodes(ch, f);
    }
}
