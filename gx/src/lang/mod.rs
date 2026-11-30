//! The languages whose structure gx reads (spec 0006).
//!
//! One module per language holds everything that depends on its syntax:
//! which nodes are symbols, how an occurrence of a name is tagged, what is
//! test code, and what is a condition, a loop or an exit. The commands read
//! that description through [`Syntax`] and hold no node kind of their own.
//!
//! A new language is one module implementing [`Syntax`], and its extensions
//! added to [`EXTENSIONS`].

pub mod csharp;
pub mod rust;
pub mod typescript;

use std::path::Path;

use tree_sitter::Node;

use crate::classify::Kind;
use crate::render::{one_line, text};

/// What a language says of a node that is a symbol.
pub struct SymInfo {
    /// What `outline` prints.
    pub label: String,
    /// What `def` looks for.
    pub name: String,
    /// Whether `callers` follows it.
    pub is_fn: bool,
    /// A constructor or a destructor: left out of the methods `impls` lists.
    pub ctor: bool,
}

/// The names `impls` lists for a symbol, when the language computes them
/// itself (Rust); otherwise they come from the symbol's child functions.
pub struct Members {
    /// Functions with no body (a trait's required methods).
    pub required: Vec<String>,
    /// Functions with a body (a trait's provided methods).
    pub provided: Vec<String>,
    /// The functions an implementer defines.
    pub defines: Vec<String>,
}

/// Everything of a language that the commands need.
pub trait Syntax: Sync {
    // ------------------------------------------------------------ symbols

    /// The symbol that `n` is, if it is one.
    fn symbol(&self, n: Node, src: &[u8]) -> Option<SymInfo>;

    /// The first and the last node of the symbol `n`: its bytes and lines
    /// run from the start of the first to the end of the last.
    fn extent<'t>(&self, n: Node<'t>) -> (Node<'t>, Node<'t>) {
        (n, n)
    }

    /// The byte where the signature of the symbol `n` begins.
    fn sig_start(&self, n: Node) -> usize {
        n.start_byte()
    }

    /// The body of the symbol `n`, if it has a node for one; it counts as a
    /// body only when it begins with `{`.
    fn body<'t>(&self, n: Node<'t>) -> Option<Node<'t>> {
        n.child_by_field_name("body")
    }

    /// Whether the symbol `n` is marked as test code by itself (an
    /// attribute), so that it and everything in it is test code.
    fn test_attr(&self, n: Node, src: &[u8]) -> bool;

    /// Whether `outline` marks the symbol `n` `(test)` when it is not at top
    /// level (Rust: a `mod`).
    fn test_scope(&self, _n: Node) -> bool {
        false
    }

    /// Whether a file of this language is test code by its path, beyond the
    /// rule of every language (`tests`, `benches`, `examples`): `dirs` are
    /// the names of the directories of the path, `name` the file name.
    fn test_path(&self, _dirs: &[String], _name: &str) -> bool {
        false
    }

    // ------------------------------------------------------------ impls

    /// Whether the symbol `n` can be the subject of `impls`: a trait, an
    /// interface, a class, a struct or a record.
    fn subject(&self, n: Node) -> bool;

    /// The names the heritage of the symbol `n` lists, each by its last
    /// identifier.
    fn bases(&self, n: Node, src: &[u8]) -> Vec<String>;

    /// The names a query segment may use for the symbol `n` besides its own
    /// (Rust: the trait of an `impl`).
    fn owner_alias(&self, _n: Node, _src: &[u8]) -> Option<String> {
        None
    }

    /// The names `impls` lists for the symbol `n`, when the language
    /// computes them itself.
    fn members(&self, _n: Node, _src: &[u8]) -> Option<Members> {
        None
    }

    /// Whether an implementer's `defines:` lists all its functions, rather
    /// than those that are among the subject's names.
    fn defines_all(&self) -> bool {
        false
    }

    // ------------------------------------------------------------ tags

    /// The tag of the match at bytes `s..e`, and whether it is the name of
    /// a macro in a macro invocation (never followed by `callers`).
    fn classify(&self, root: Node, s: usize, e: usize) -> (Kind, bool);

    // ------------------------------------------------------------ flow

    /// Whether the walk from a hit towards its function stops at a node of
    /// this kind; nothing inside such a node is an exit of a statement that
    /// contains it.
    fn stops(&self, kind: &str) -> bool;

    /// Whether the node the walk stopped at gives rows at all (Rust: a
    /// closure only inside a function).
    fn walk_counts(&self, _top: Node) -> bool {
        true
    }

    /// The lines of the `cond` rows given by passing from `child` up to its
    /// parent `n`, in order.
    fn conds(&self, n: Node, child: Node, out: &mut Vec<usize>);

    /// A loop: `break` and `continue` inside it do not leave the statement.
    fn is_loop(&self, kind: &str) -> bool;

    /// A switch: `break` inside it does not leave the statement.
    fn is_switch(&self, _kind: &str) -> bool {
        false
    }

    /// The word of an exit node: `returns`, `throws`, `breaks`, `continues`.
    fn exit(&self, kind: &str) -> Option<&'static str>;

    /// A block, whose earlier statements may be guards.
    fn is_block(&self, kind: &str) -> bool;
}

/// A language: its word in messages, its grammar, its syntax.
pub struct Language {
    /// `Rust`, `TypeScript`, `JavaScript`, `C#`.
    pub word: &'static str,
    grammar: fn() -> tree_sitter::Language,
    pub syntax: &'static dyn Syntax,
}

impl Language {
    pub fn grammar(&self) -> tree_sitter::Language {
        (self.grammar)()
    }

    pub fn is_rust(&self) -> bool {
        std::ptr::eq(self, &RUST)
    }
}

fn rust_grammar() -> tree_sitter::Language {
    tree_sitter_rust::LANGUAGE.into()
}
fn ts_grammar() -> tree_sitter::Language {
    tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
}
fn tsx_grammar() -> tree_sitter::Language {
    tree_sitter_typescript::LANGUAGE_TSX.into()
}
fn cs_grammar() -> tree_sitter::Language {
    tree_sitter_c_sharp::LANGUAGE.into()
}

pub static RUST: Language = Language {
    word: "Rust",
    grammar: rust_grammar,
    syntax: &rust::Rust,
};
static TYPESCRIPT: Language = Language {
    word: "TypeScript",
    grammar: ts_grammar,
    syntax: &typescript::TypeScript,
};
static TSX: Language = Language {
    word: "TypeScript",
    grammar: tsx_grammar,
    syntax: &typescript::TypeScript,
};
static JAVASCRIPT: Language = Language {
    word: "JavaScript",
    grammar: ts_grammar,
    syntax: &typescript::TypeScript,
};
static JSX: Language = Language {
    word: "JavaScript",
    grammar: tsx_grammar,
    syntax: &typescript::TypeScript,
};
static CSHARP: Language = Language {
    word: "C#",
    grammar: cs_grammar,
    syntax: &csharp::CSharp,
};

/// Every extension whose files gx reads the structure of (spec 0006,
/// section A).
const EXTENSIONS: &[(&str, &Language)] = &[
    ("rs", &RUST),
    ("ts", &TYPESCRIPT),
    ("mts", &TYPESCRIPT),
    ("cts", &TYPESCRIPT),
    ("tsx", &TSX),
    ("js", &JAVASCRIPT),
    ("mjs", &JAVASCRIPT),
    ("cjs", &JAVASCRIPT),
    ("jsx", &JSX),
    ("cs", &CSHARP),
];

/// The language of the file `p`, by its extension.
pub fn of_path(p: &Path) -> Option<&'static Language> {
    let ext = p.extension()?.to_str()?;
    EXTENSIONS.iter().find(|(e, _)| *e == ext).map(|(_, l)| *l)
}

/// The word for files in messages (spec 0006, section A): their language
/// when they are all of one, `code` when they are of several, `Rust` when
/// there are none.
pub fn word<'a>(langs: impl Iterator<Item = &'a Language>) -> &'static str {
    let mut first: Option<&'static str> = None;
    for l in langs {
        match first {
            None => first = Some(l.word),
            Some(w) if w != l.word => return "code",
            Some(_) => {}
        }
    }
    first.unwrap_or("Rust")
}

// ---------------------------------------------------------------- helpers

/// The 1-based line a node begins on.
pub fn row(n: Node) -> usize {
    n.start_position().row + 1
}

/// The line of the first child token of kind `kw`, else the node's own.
pub fn keyword_line(n: Node, kw: &str) -> usize {
    let mut c = n.walk();
    let line = n
        .children(&mut c)
        .find(|ch| ch.kind() == kw)
        .map(row)
        .unwrap_or_else(|| row(n));
    line
}

/// The text of the field `f` of `n`, whitespace collapsed.
pub fn field_text(n: Node, f: &str, src: &[u8]) -> Option<String> {
    n.child_by_field_name(f).map(|c| one_line(text(c, src)))
}

/// Whether the field `f` of `p` is `c`.
pub fn via(p: Node, f: &str, c: Node) -> bool {
    p.child_by_field_name(f) == Some(c)
}

/// Whether some ancestor of `node` (or `node` itself) is of a kind in
/// `kinds`, with no node of a kind in `stop` between (`stop` is checked
/// first at each node, from `node` upwards).
pub fn ancestor(node: Node, kinds: &[&str], stop: &[&str]) -> bool {
    let mut cur = Some(node);
    while let Some(n) = cur {
        if stop.contains(&n.kind()) {
            return false;
        }
        if kinds.contains(&n.kind()) {
            return true;
        }
        cur = n.parent();
    }
    false
}

/// The names in a heritage list: for each listed type, its last
/// identifier, type arguments and arguments left out. `ids` are the kinds
/// of an identifier, `composite` those of a type made of parts, `args`
/// those of type arguments and arguments, `clauses` those of nodes whose
/// children are listed types.
pub struct Heritage<'a> {
    pub ids: &'a [&'a str],
    pub composite: &'a [&'a str],
    pub args: &'a [&'a str],
    pub clauses: &'a [&'a str],
}

impl Heritage<'_> {
    fn last_name(&self, n: Node, src: &[u8]) -> Option<String> {
        if self.ids.contains(&n.kind()) {
            return Some(text(n, src).to_string());
        }
        if !self.composite.contains(&n.kind()) {
            return None;
        }
        for f in ["name", "property", "type", "function"] {
            if let Some(x) = n.child_by_field_name(f) {
                return self.last_name(x, src);
            }
        }
        let mut c = n.walk();
        let last = n
            .named_children(&mut c)
            .filter(|ch| !self.args.contains(&ch.kind()))
            .last();
        last.and_then(|x| self.last_name(x, src))
    }

    /// The names listed by the heritage node `h`, appended to `out`.
    pub fn names(&self, h: Node, src: &[u8], out: &mut Vec<String>) {
        let mut c = h.walk();
        for ch in h.named_children(&mut c) {
            if self.clauses.contains(&ch.kind()) {
                self.names(ch, src, out);
            } else if self.args.contains(&ch.kind()) {
                continue;
            } else if let Some(x) = self.last_name(ch, src) {
                out.push(x);
            }
        }
    }
}
