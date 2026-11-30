//! Symbols: the items of a file, with their nesting and line ranges, as its
//! language describes them (spec 0006, section B).

use tree_sitter::{Node, Parser, Tree};

use crate::lang::{Language, Syntax};

#[derive(Clone, Debug, Default)]
pub struct Sym {
    pub label: String,
    pub path: String,
    pub name: String,
    pub start_line: usize,
    pub end_line: usize,
    pub start_byte: usize,
    pub end_byte: usize,
    /// Where the signature printed by `def` begins.
    pub sig_start: usize,
    pub depth: usize,
    pub test: bool,
    /// Whether `outline` marks it `(test)` below top level.
    pub test_scope: bool,
    /// Whether `callers` follows it.
    pub is_fn: bool,
    /// A constructor or a destructor.
    pub ctor: bool,
    /// Whether it can be the subject of `impls`.
    pub subject: bool,
    /// Another name a query segment may use for it (Rust: an impl's trait).
    pub alias: Option<String>,
    /// The names its heritage lists.
    pub bases: Vec<String>,
    /// For a subject of `impls`: its functions without and with a body.
    pub required: Vec<String>,
    pub provided: Vec<String>,
    /// For an implementer: its functions.
    pub defines: Vec<String>,
    /// Index of the enclosing symbol, if any.
    pub parent: Option<usize>,
    /// Byte where the item's `{`-delimited body starts, if it has one.
    pub body_start: Option<usize>,
}

pub fn base_name(t: &str) -> String {
    let s = t.split('<').next().unwrap_or(t).trim();
    s.rsplit("::").next().unwrap_or(s).trim().to_string()
}

/// The collected symbols, and for each whether its language gave its
/// members itself.
struct Collect<'a> {
    syn: &'a dyn Syntax,
    src: &'a [u8],
    out: Vec<Sym>,
    members_given: Vec<bool>,
}

impl Collect<'_> {
    fn walk(&mut self, node: Node, path: &str, depth: usize, test: bool, parent: Option<usize>) {
        let mut cur = node.walk();
        for ch in node.children(&mut cur) {
            let Some(info) = self.syn.symbol(ch, self.src) else {
                self.walk(ch, path, depth, test, parent);
                continue;
            };
            let t = test || self.syn.test_attr(ch, self.src);
            let p = if path.is_empty() {
                info.label.clone()
            } else {
                format!("{path} > {}", info.label)
            };
            let (first, last) = self.syn.extent(ch);
            let members = self.syn.members(ch, self.src);
            let mut s = Sym {
                label: info.label,
                path: p.clone(),
                name: info.name,
                start_line: first.start_position().row + 1,
                end_line: last.end_position().row + 1,
                start_byte: first.start_byte(),
                end_byte: last.end_byte(),
                sig_start: self.syn.sig_start(ch),
                depth,
                test: t,
                test_scope: self.syn.test_scope(ch),
                is_fn: info.is_fn,
                ctor: info.ctor,
                subject: self.syn.subject(ch),
                alias: self.syn.owner_alias(ch, self.src),
                bases: self.syn.bases(ch, self.src),
                parent,
                body_start: self
                    .syn
                    .body(ch)
                    .filter(|b| self.src.get(b.start_byte()) == Some(&b'{'))
                    .map(|b| b.start_byte()),
                ..Default::default()
            };
            self.members_given.push(members.is_some());
            if let Some(m) = members {
                s.required = m.required;
                s.provided = m.provided;
                s.defines = m.defines;
            }
            self.out.push(s);
            let me = Some(self.out.len() - 1);
            self.walk(ch, &p, depth + 1, t, me);
        }
    }

    /// The members of the symbols whose language did not give them: the
    /// names of their child functions, constructors and destructors left
    /// out, each once, in file order (spec 0006, section F).
    fn members(&mut self) {
        for i in 0..self.out.len() {
            if self.members_given[i] || !(self.out[i].subject || !self.out[i].bases.is_empty()) {
                continue;
            }
            let (mut required, mut provided, mut defines) = (Vec::new(), Vec::new(), Vec::new());
            for c in self
                .out
                .iter()
                .filter(|c| c.parent == Some(i) && c.is_fn && !c.ctor)
            {
                let list: &mut Vec<String> = if c.body_start.is_some() {
                    &mut provided
                } else {
                    &mut required
                };
                if !list.contains(&c.name) {
                    list.push(c.name.clone());
                }
                if !defines.contains(&c.name) {
                    defines.push(c.name.clone());
                }
            }
            let s = &mut self.out[i];
            s.required = required;
            s.provided = provided;
            s.defines = defines;
        }
    }
}

pub struct Parsed {
    pub tree: Tree,
    pub syms: Vec<Sym>,
}

/// Whether the grammar of `lang` can be loaded into a parser.
pub fn language_loads(lang: &Language) -> bool {
    Parser::new().set_language(&lang.grammar()).is_ok()
}

pub fn parse(lang: &Language, src: &str, file_test: bool) -> Option<Parsed> {
    let mut parser = Parser::new();
    parser.set_language(&lang.grammar()).ok()?;
    let tree = parser.parse(src, None)?;
    let mut c = Collect {
        syn: lang.syntax,
        src: src.as_bytes(),
        out: Vec::new(),
        members_given: Vec::new(),
    };
    c.walk(tree.root_node(), "", 0, file_test, None);
    c.members();
    let syms = c.out;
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
