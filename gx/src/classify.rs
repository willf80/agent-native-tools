//! Classification of a match: def, impl, call, ref, use, comment, string, text.

use tree_sitter::Node;

use crate::lang::Language;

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

/// The kind of the match at bytes `s..e` of a file of `lang`.
pub fn classify(lang: &Language, root: Node, s: usize, e: usize) -> Kind {
    classify_detail(lang, root, s, e).0
}

/// The kind of the match at bytes `s..e`, and whether it is the name of the
/// macro in a macro invocation.
pub fn classify_detail(lang: &Language, root: Node, s: usize, e: usize) -> (Kind, bool) {
    lang.syntax.classify(root, s, e)
}
