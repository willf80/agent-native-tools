//! TypeScript, and JavaScript read with the TypeScript grammars (spec 0006,
//! sections B to E).

use tree_sitter::Node;

use super::{Heritage, SymInfo, Syntax, ancestor, keyword_line, row, via};
use crate::classify::Kind;
use crate::render::{one_line, text};

pub struct TypeScript;

/// The values that make a variable or a field a function.
const FUNC_VALUE: &[&str] = &[
    "arrow_function",
    "function_expression",
    "generator_function",
];

/// What lies between a top-level `variable_declarator` and the program.
const WRAP: &[&str] = &[
    "lexical_declaration",
    "variable_declaration",
    "export_statement",
    "ambient_declaration",
];

/// The nodes whose `name` field is tagged `def`, besides variables at top
/// level.
const DEF_PARENTS: &[&str] = &[
    "class_declaration",
    "abstract_class_declaration",
    "interface_declaration",
    "enum_declaration",
    "type_alias_declaration",
    "internal_module",
    "module",
    "function_declaration",
    "generator_function_declaration",
    "function_signature",
    "method_definition",
    "method_signature",
    "abstract_method_signature",
    "public_field_definition",
    "property_signature",
    "enum_assignment",
];

const LOOPS: &[&str] = &[
    "for_statement",
    "for_in_statement",
    "while_statement",
    "do_statement",
];

const HERITAGE: Heritage = Heritage {
    ids: &["identifier", "type_identifier", "property_identifier"],
    composite: &[
        "generic_type",
        "nested_type_identifier",
        "member_expression",
        "call_expression",
    ],
    args: &["type_arguments", "arguments"],
    clauses: &["extends_clause", "implements_clause"],
};

fn name_of(n: Node, src: &[u8]) -> Option<String> {
    n.child_by_field_name("name")
        .map(|x| one_line(text(x, src)))
}

fn is_function_value(v: Option<Node>) -> bool {
    v.is_some_and(|v| FUNC_VALUE.contains(&v.kind()))
}

/// Whether a `variable_declarator` is at top level: going up through
/// [`WRAP`] nodes, the next node is the program, or the block of a
/// namespace.
fn top_level(n: Node) -> bool {
    let mut p = n.parent();
    while let Some(x) = p.filter(|x| WRAP.contains(&x.kind())) {
        p = x.parent();
    }
    match p {
        None => false,
        Some(p) if p.kind() == "program" => true,
        Some(p) => {
            p.kind() == "statement_block"
                && p.parent()
                    .is_some_and(|q| matches!(q.kind(), "internal_module" | "module"))
        }
    }
}

/// The node whose lines are the symbol's, before decorators: a variable
/// alone in its declaration takes the declaration, then an `export` or a
/// `declare` around it.
fn span(n: Node) -> Node {
    let mut s = n;
    if s.kind() == "variable_declarator" {
        match s.parent() {
            Some(p) => {
                let mut c = p.walk();
                let alone = p
                    .named_children(&mut c)
                    .filter(|x| x.kind() == "variable_declarator")
                    .count()
                    == 1;
                if alone {
                    s = p;
                }
            }
            None => return s,
        }
    }
    while let Some(p) = s
        .parent()
        .filter(|p| matches!(p.kind(), "export_statement" | "ambient_declaration"))
    {
        s = p;
    }
    s
}

/// The first child of `x` that is not a decorator or a comment.
fn first_not_decoration(x: Node) -> Option<Node> {
    let mut c = x.walk();
    let f = x
        .children(&mut c)
        .find(|ch| !matches!(ch.kind(), "decorator" | "comment"));
    f
}

fn fn_info(label: String, name: String) -> Option<SymInfo> {
    Some(SymInfo {
        label,
        name,
        is_fn: true,
        ctor: false,
    })
}

fn type_info(label: String, name: String) -> Option<SymInfo> {
    Some(SymInfo {
        label,
        name,
        is_fn: false,
        ctor: false,
    })
}

impl Syntax for TypeScript {
    fn symbol(&self, n: Node, src: &[u8]) -> Option<SymInfo> {
        let k = n.kind();
        match k {
            "class_declaration" | "abstract_class_declaration" => {
                let x = name_of(n, src)?;
                type_info(format!("class {x}"), x)
            }
            "interface_declaration" => {
                let x = name_of(n, src)?;
                type_info(format!("interface {x}"), x)
            }
            "enum_declaration" => {
                let x = name_of(n, src)?;
                type_info(format!("enum {x}"), x)
            }
            "type_alias_declaration" => {
                let x = name_of(n, src)?;
                type_info(format!("type {x}"), x)
            }
            "internal_module" | "module" => {
                let x = name_of(n, src)?;
                type_info(format!("namespace {x}"), x)
            }
            "function_declaration" | "generator_function_declaration" | "function_signature" => {
                let x = name_of(n, src)?;
                fn_info(format!("function {x}"), x)
            }
            "method_definition" | "method_signature" | "abstract_method_signature" => {
                let x = name_of(n, src)?;
                if x == "constructor" {
                    let class = n
                        .parent()
                        .and_then(|b| b.parent())
                        .and_then(|c| name_of(c, src))
                        .unwrap_or(x);
                    return Some(SymInfo {
                        label: "constructor".into(),
                        name: class,
                        is_fn: true,
                        ctor: true,
                    });
                }
                let mut c = n.walk();
                let acc = n
                    .children(&mut c)
                    .find(|ch| !ch.is_named() && matches!(ch.kind(), "get" | "set"))
                    .map(|ch| ch.kind());
                match acc {
                    Some(a) => fn_info(format!("{a} {x}"), x),
                    None => fn_info(format!("method {x}"), x),
                }
            }
            "public_field_definition" => {
                let x = name_of(n, src)?;
                if is_function_value(n.child_by_field_name("value")) {
                    fn_info(format!("method {x}"), x)
                } else {
                    None
                }
            }
            "variable_declarator" => {
                let id = n.child_by_field_name("name")?;
                if id.kind() != "identifier" || !top_level(n) {
                    return None;
                }
                let x = text(id, src).to_string();
                if is_function_value(n.child_by_field_name("value")) {
                    return fn_info(format!("function {x}"), x);
                }
                let kw = n
                    .parent()
                    .and_then(|p| p.child(0))
                    .map(|c| c.kind())
                    .unwrap_or("const");
                type_info(format!("{kw} {x}"), x)
            }
            _ => None,
        }
    }

    fn extent<'t>(&self, n: Node<'t>) -> (Node<'t>, Node<'t>) {
        let last = span(n);
        let mut first = last;
        while let Some(p) = first.prev_sibling().filter(|p| p.kind() == "decorator") {
            first = p;
        }
        (first, last)
    }

    fn sig_start(&self, n: Node) -> usize {
        let s = span(n);
        let mut c = first_not_decoration(s);
        if c == Some(n) {
            c = first_not_decoration(n);
        }
        c.map(|c| c.start_byte()).unwrap_or(s.start_byte())
    }

    fn body<'t>(&self, n: Node<'t>) -> Option<Node<'t>> {
        if let Some(b) = n.child_by_field_name("body") {
            return Some(b);
        }
        if matches!(n.kind(), "variable_declarator" | "public_field_definition") {
            let v = n.child_by_field_name("value")?;
            if FUNC_VALUE.contains(&v.kind()) {
                return v.child_by_field_name("body");
            }
        }
        None
    }

    fn test_attr(&self, _n: Node, _src: &[u8]) -> bool {
        false
    }

    fn test_path(&self, dirs: &[String], name: &str) -> bool {
        // `.spec.` or `.test.` before the last extension.
        let marked = name
            .rsplit_once('.')
            .is_some_and(|(stem, _)| stem.ends_with(".spec") || stem.ends_with(".test"));
        marked
            || dirs
                .iter()
                .any(|d| matches!(d.as_str(), "test" | "__tests__" | "e2e"))
    }

    fn subject(&self, n: Node) -> bool {
        matches!(
            n.kind(),
            "interface_declaration" | "class_declaration" | "abstract_class_declaration"
        )
    }

    fn bases(&self, n: Node, src: &[u8]) -> Vec<String> {
        let mut out = Vec::new();
        let mut c = n.walk();
        for ch in n.children(&mut c) {
            if matches!(ch.kind(), "class_heritage" | "extends_type_clause") {
                HERITAGE.names(ch, src, &mut out);
            }
        }
        out
    }

    fn classify(&self, root: Node, s: usize, e: usize) -> (Kind, bool) {
        let Some(node) = root.descendant_for_byte_range(s, e) else {
            return (Kind::Ref, false);
        };
        let tag = |k: Kind| (k, false);
        // 1. comment
        if ancestor(node, &["comment"], &[]) {
            return tag(Kind::Comment);
        }
        // 2. string, outside a template substitution
        if ancestor(
            node,
            &["string", "template_string", "regex"],
            &["template_substitution"],
        ) {
            return tag(Kind::Str);
        }
        // 3. use
        let mut cur = Some(node);
        while let Some(n) = cur {
            if n.kind() == "import_statement"
                || (n.kind() == "export_statement" && n.child_by_field_name("source").is_some())
            {
                return tag(Kind::Use);
            }
            cur = n.parent();
        }
        // 4. def
        if let Some(p) = node.parent() {
            if via(p, "name", node) {
                if DEF_PARENTS.contains(&p.kind()) {
                    return tag(Kind::Def);
                }
                if p.kind() == "variable_declarator" && top_level(p) {
                    return tag(Kind::Def);
                }
            }
            if p.kind() == "enum_body" {
                return tag(Kind::Def);
            }
        }
        // 5. call
        let mut c = node;
        while let Some(p) = c.parent() {
            match p.kind() {
                "call_expression" => {
                    if via(p, "function", c) {
                        return tag(Kind::Call);
                    }
                    break;
                }
                "new_expression" => {
                    if via(p, "constructor", c) {
                        return tag(Kind::Call);
                    }
                    break;
                }
                "member_expression" if via(p, "property", c) => c = p,
                "non_null_expression" => c = p,
                _ => break,
            }
        }
        // 6. impl
        if ancestor(
            node,
            &["class_heritage", "extends_type_clause"],
            &[
                "statement_block",
                "class_body",
                "interface_body",
                "object_type",
            ],
        ) {
            return tag(Kind::Impl);
        }
        tag(Kind::Ref)
    }

    fn stops(&self, kind: &str) -> bool {
        matches!(
            kind,
            "function_declaration"
                | "generator_function_declaration"
                | "method_definition"
                | "arrow_function"
                | "function_expression"
                | "generator_function"
        )
    }

    fn conds(&self, n: Node, child: Node, out: &mut Vec<usize>) {
        match n.kind() {
            "if_statement" if via(n, "consequence", child) => out.push(keyword_line(n, "if")),
            "else_clause" if child.is_named() => {
                if let Some(i) = n.parent() {
                    out.push(keyword_line(i, "if"));
                }
                out.push(keyword_line(n, "else"));
            }
            "switch_case" | "switch_default" => {
                if let Some(sw) = n
                    .parent()
                    .and_then(|b| b.parent())
                    .filter(|s| s.kind() == "switch_statement")
                {
                    out.push(keyword_line(sw, "switch"));
                    out.push(row(n));
                }
            }
            k if LOOPS.contains(&k) && via(n, "body", child) => out.push(row(n)),
            "catch_clause" if via(n, "body", child) => out.push(row(n)),
            _ => {}
        }
    }

    fn is_loop(&self, kind: &str) -> bool {
        LOOPS.contains(&kind)
    }

    fn is_switch(&self, kind: &str) -> bool {
        kind == "switch_statement"
    }

    fn exit(&self, kind: &str) -> Option<&'static str> {
        match kind {
            "return_statement" => Some("returns"),
            "throw_statement" => Some("throws"),
            "break_statement" => Some("breaks"),
            "continue_statement" => Some("continues"),
            _ => None,
        }
    }

    fn is_block(&self, kind: &str) -> bool {
        kind == "statement_block"
    }
}
