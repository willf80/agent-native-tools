//! Classification of a match: def, impl, call, ref, use, comment, string, text.

use tree_sitter::Node;

pub const DEF_KINDS: &[&str] = &[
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

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind {
    Def,
    Impl,
    Call,
    Ref,
    Use,
    Comment,
    Str,
    Text,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Def => "def",
            Kind::Impl => "impl",
            Kind::Call => "call",
            Kind::Ref => "ref",
            Kind::Use => "use",
            Kind::Comment => "comment",
            Kind::Str => "string",
            Kind::Text => "text",
        }
    }
    pub fn parse(s: &str) -> Option<Kind> {
        Some(match s {
            "def" => Kind::Def,
            "impl" => Kind::Impl,
            "call" => Kind::Call,
            "ref" => Kind::Ref,
            "use" => Kind::Use,
            "comment" => Kind::Comment,
            "string" | "str" => Kind::Str,
            "text" => Kind::Text,
            _ => return None,
        })
    }
}

pub fn classify(root: Node, s: usize, e: usize) -> Kind {
    let Some(node) = root.descendant_for_byte_range(s, e) else {
        return Kind::Ref;
    };
    let mut cur = Some(node);
    while let Some(n) = cur {
        match n.kind() {
            "line_comment" | "block_comment" | "doc_comment" => return Kind::Comment,
            "string_literal" | "raw_string_literal" | "char_literal" | "string_content" => {
                return Kind::Str;
            }
            "use_declaration" | "extern_crate_declaration" => return Kind::Use,
            _ => {}
        }
        cur = n.parent();
    }
    if let Some(p) = node.parent() {
        if DEF_KINDS.contains(&p.kind()) && p.child_by_field_name("name") == Some(node) {
            return Kind::Def;
        }
    }
    let mut c = node;
    while let Some(p) = c.parent() {
        let via = |field: &str| p.child_by_field_name(field) == Some(c);
        match p.kind() {
            "call_expression" => {
                if via("function") {
                    return Kind::Call;
                }
                break;
            }
            "macro_invocation" => {
                if via("macro") {
                    return Kind::Call;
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
                    return Kind::Impl;
                }
            }
            break;
        }
        cur = n.parent();
    }
    Kind::Ref
}
