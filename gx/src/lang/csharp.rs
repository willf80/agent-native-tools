//! C# (spec 0006, sections B to E).

use tree_sitter::Node;

use super::{Heritage, SymInfo, Syntax, ancestor, field_text, keyword_line, row, via};
use crate::classify::Kind;
use crate::render::text;

pub struct CSharp;

/// The symbols labelled `<word> <name>`, with whether they are functions.
const NAMED: &[(&str, &str, bool)] = &[
    ("class_declaration", "class", false),
    ("struct_declaration", "struct", false),
    ("record_declaration", "record", false),
    ("interface_declaration", "interface", false),
    ("enum_declaration", "enum", false),
    ("delegate_declaration", "delegate", false),
    ("method_declaration", "method", true),
    ("local_function_statement", "function", true),
    ("property_declaration", "property", false),
    ("event_declaration", "event", false),
];

/// Every kind of the symbol table, for the `def` tag.
const SYMBOL_KINDS: &[&str] = &[
    "class_declaration",
    "struct_declaration",
    "record_declaration",
    "interface_declaration",
    "enum_declaration",
    "delegate_declaration",
    "method_declaration",
    "local_function_statement",
    "constructor_declaration",
    "destructor_declaration",
    "operator_declaration",
    "conversion_operator_declaration",
    "property_declaration",
    "event_declaration",
    "indexer_declaration",
];

const LOOPS: &[&str] = &[
    "for_statement",
    "foreach_statement",
    "while_statement",
    "do_statement",
];

/// The attributes that make a symbol test code.
const TEST_ATTRS: &[&str] = &[
    "Fact",
    "Theory",
    "Test",
    "TestMethod",
    "TestCase",
    "TestClass",
    "TestFixture",
];

const HERITAGE: Heritage = Heritage {
    ids: &["identifier"],
    composite: &[
        "generic_name",
        "qualified_name",
        "alias_qualified_name",
        "primary_constructor_base_type",
    ],
    args: &["type_argument_list", "argument_list"],
    clauses: &[],
};

fn info(label: String, name: String, is_fn: bool, ctor: bool) -> Option<SymInfo> {
    Some(SymInfo {
        label,
        name,
        is_fn,
        ctor,
    })
}

impl Syntax for CSharp {
    fn symbol(&self, n: Node, src: &[u8]) -> Option<SymInfo> {
        let k = n.kind();
        if let Some(&(_, word, is_fn)) = NAMED.iter().find(|(kind, _, _)| *kind == k) {
            let x = field_text(n, "name", src)?;
            return info(format!("{word} {x}"), x, is_fn, false);
        }
        match k {
            "constructor_declaration" => info(
                "constructor".into(),
                field_text(n, "name", src)?,
                true,
                true,
            ),
            "destructor_declaration" => {
                info("destructor".into(), field_text(n, "name", src)?, true, true)
            }
            "operator_declaration" => {
                let label = format!("operator {}", field_text(n, "operator", src)?);
                info(label.clone(), label, true, false)
            }
            "conversion_operator_declaration" => {
                let label = format!("operator {}", field_text(n, "type", src)?);
                info(label.clone(), label, true, false)
            }
            "indexer_declaration" => info("indexer".into(), "this".into(), false, false),
            _ => None,
        }
    }

    fn sig_start(&self, n: Node) -> usize {
        let mut c = n.walk();
        let first = n
            .children(&mut c)
            .find(|ch| !matches!(ch.kind(), "attribute_list" | "comment"));
        first.map(|c| c.start_byte()).unwrap_or(n.start_byte())
    }

    fn test_attr(&self, n: Node, src: &[u8]) -> bool {
        let mut c = n.walk();
        for list in n.children(&mut c).filter(|l| l.kind() == "attribute_list") {
            let mut d = list.walk();
            for a in list
                .named_children(&mut d)
                .filter(|a| a.kind() == "attribute")
            {
                let Some(name) = a.child_by_field_name("name") else {
                    continue;
                };
                let full = text(name, src);
                let last = full.rsplit('.').next().unwrap_or(full);
                let base = last.strip_suffix("Attribute").unwrap_or(last);
                if TEST_ATTRS.contains(&base) {
                    return true;
                }
            }
        }
        false
    }

    fn test_path(&self, dirs: &[String], _name: &str) -> bool {
        dirs.iter()
            .any(|d| d.eq_ignore_ascii_case("test") || d.ends_with("Tests") || d.ends_with(".Test"))
    }

    fn subject(&self, n: Node) -> bool {
        matches!(
            n.kind(),
            "interface_declaration"
                | "class_declaration"
                | "struct_declaration"
                | "record_declaration"
        )
    }

    fn bases(&self, n: Node, src: &[u8]) -> Vec<String> {
        let mut out = Vec::new();
        let mut c = n.walk();
        for ch in n.children(&mut c) {
            if ch.kind() == "base_list" {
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
        // 2. string, outside an interpolation
        if ancestor(
            node,
            &[
                "string_literal",
                "verbatim_string_literal",
                "raw_string_literal",
                "character_literal",
                "interpolated_string_expression",
            ],
            &["interpolation"],
        ) {
            return tag(Kind::Str);
        }
        // 3. use
        if ancestor(node, &["using_directive", "extern_alias_directive"], &[]) {
            return tag(Kind::Use);
        }
        // 4. def
        if let Some(p) = node.parent() {
            if via(p, "name", node) {
                if SYMBOL_KINDS.contains(&p.kind()) || p.kind() == "enum_member_declaration" {
                    return tag(Kind::Def);
                }
                let field = p.parent().and_then(|d| d.parent()).is_some_and(|g| {
                    matches!(g.kind(), "field_declaration" | "event_field_declaration")
                });
                if p.kind() == "variable_declarator" && field {
                    return tag(Kind::Def);
                }
            }
        }
        // 5. call
        let mut c = node;
        while let Some(p) = c.parent() {
            match p.kind() {
                "invocation_expression" => {
                    if via(p, "function", c) {
                        return tag(Kind::Call);
                    }
                    break;
                }
                "object_creation_expression" => {
                    if via(p, "type", c) {
                        return tag(Kind::Call);
                    }
                    break;
                }
                "member_access_expression" | "member_binding_expression" | "qualified_name"
                    if via(p, "name", c) =>
                {
                    c = p
                }
                "generic_name" if p.child(0) == Some(c) => c = p,
                "conditional_access_expression"
                    if p.child(p.child_count().saturating_sub(1)) == Some(c) =>
                {
                    c = p
                }
                _ => break,
            }
        }
        // 6. impl
        if ancestor(node, &["base_list"], &["block", "declaration_list"]) {
            return tag(Kind::Impl);
        }
        tag(Kind::Ref)
    }

    fn stops(&self, kind: &str) -> bool {
        matches!(
            kind,
            "method_declaration"
                | "constructor_declaration"
                | "destructor_declaration"
                | "operator_declaration"
                | "conversion_operator_declaration"
                | "local_function_statement"
                | "lambda_expression"
                | "anonymous_method_expression"
                | "accessor_declaration"
        )
    }

    fn conds(&self, n: Node, child: Node, out: &mut Vec<usize>) {
        match n.kind() {
            "if_statement" if via(n, "consequence", child) => out.push(keyword_line(n, "if")),
            "if_statement" if via(n, "alternative", child) => {
                out.push(keyword_line(n, "if"));
                out.push(keyword_line(n, "else"));
            }
            "switch_section" => {
                if let Some(sw) = n
                    .parent()
                    .and_then(|b| b.parent())
                    .filter(|s| s.kind() == "switch_statement")
                {
                    out.push(keyword_line(sw, "switch"));
                    out.push(row(n));
                }
            }
            "switch_expression_arm" => {
                if let Some(sw) = n.parent().filter(|s| s.kind() == "switch_expression") {
                    out.push(row(sw));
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
        kind == "block"
    }
}
