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
    classify_detail(root, s, e).0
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

/// The kind of the match at bytes `s..e`, and whether it is the name of the
/// macro in a macro invocation.
pub fn classify_detail(root: Node, s: usize, e: usize) -> (Kind, bool) {
    let Some(node) = root.descendant_for_byte_range(s, e) else {
        return (Kind::Ref, false);
    };
    let mut cur = Some(node);
    while let Some(n) = cur {
        match n.kind() {
            "line_comment" | "block_comment" | "doc_comment" => return (Kind::Comment, false),
            "string_literal" | "raw_string_literal" | "char_literal" | "string_content" => {
                return (Kind::Str, false);
            }
            "use_declaration" | "extern_crate_declaration" => return (Kind::Use, false),
            _ => {}
        }
        cur = n.parent();
    }
    if let Some(p) = node.parent() {
        if DEF_KINDS.contains(&p.kind()) && p.child_by_field_name("name") == Some(node) {
            return (Kind::Def, false);
        }
    }
    if macro_arg_call(node) {
        return (Kind::Call, false);
    }
    let mut c = node;
    while let Some(p) = c.parent() {
        let via = |field: &str| p.child_by_field_name(field) == Some(c);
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
