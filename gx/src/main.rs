//! gx — a code search tool shaped for AI agents (Rust sources, v0).
//!
//! Design goals, each one a thing plain grep/sed makes an agent pay for:
//!   1. Every line carries its line number (no counting from a `sed` range).
//!   2. Every match says what it is (def / impl / call / ref / use / comment /
//!      string) and which symbol it sits in, with that symbol's line range.
//!   3. Test code is recognised (`#[cfg(test)]`, `#[test]`, `tests/` dirs,
//!      and files declared by `#[cfg(test)] mod x;`) and reported apart.
//!   4. Output respects a byte budget and says what was left out, instead of
//!      being cut mid-way.
//!   5. Structural questions get one call: `impls`, `matches`, `outline`,
//!      `show`.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use regex::Regex;
use tree_sitter::{Node, Parser, Tree};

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

const HELP: &str = "\
gx — code search for AI agents (Rust sources)

USAGE
  gx search <regex> [path...]     classified, grouped, budgeted search
      -e <regex>     extra pattern (repeatable; one section per pattern)
      -k <kinds>     keep only these kinds: def,impl,call,ref,use,comment,string,text
      -i  -w  -F     ignore case / whole word / fixed string
      --all          also list comment and string matches (counted only by default)
      --no-tests     count test code but do not list it
      --tests-only   list only test code
  gx impls <Trait> [path...]      trait methods + every impl and what it overrides
  gx matches <Enum> [path...]     match / if-let / matches! sites on an enum, and
                                  whether adding a variant breaks them
  gx outline <file>...            symbols of a file with line ranges
  gx show <file> <target>...      numbered source; target = 120-160 | name | Type::name
  (all)  --budget <bytes>         output budget (default 6000; show: 12000)
";

// ---------------------------------------------------------------- utilities

fn text<'a>(n: Node, src: &'a [u8]) -> &'a str {
    n.utf8_text(src).unwrap_or("")
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

fn display(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix("./").unwrap_or(&s).to_string()
}

fn line_starts(src: &str) -> Vec<usize> {
    let mut v = vec![0];
    for (i, b) in src.bytes().enumerate() {
        if b == b'\n' {
            v.push(i + 1);
        }
    }
    v
}

fn line_of(starts: &[usize], byte: usize) -> usize {
    match starts.binary_search(&byte) {
        Ok(i) => i + 1,
        Err(i) => i,
    }
}

fn walk(paths: &[String]) -> Vec<PathBuf> {
    let mut b = ignore::WalkBuilder::new(&paths[0]);
    for p in &paths[1..] {
        b.add(p);
    }
    let mut v: Vec<PathBuf> = b
        .build()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .map(|e| e.into_path())
        .collect();
    v.sort();
    v
}

fn read(p: &Path) -> Option<String> {
    let bytes = std::fs::read(p).ok()?;
    if bytes.contains(&0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

fn is_rust(p: &Path) -> bool {
    p.extension().map(|e| e == "rs").unwrap_or(false)
}

fn in_test_dir(p: &Path) -> bool {
    p.components().any(|c| {
        let s = c.as_os_str();
        s == "tests" || s == "benches" || s == "examples"
    })
}

/// Files that are only compiled for tests because their module declaration
/// is `#[cfg(test)] mod name;` in another file.
fn cfg_test_files(files: &[PathBuf]) -> HashSet<PathBuf> {
    let re = Regex::new(r"#\[cfg\(test\)\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;").unwrap();
    let mut out = HashSet::new();
    for f in files.iter().filter(|f| is_rust(f)) {
        let Some(src) = read(f) else { continue };
        for c in re.captures_iter(&src) {
            let name = &c[1];
            let dir = f.parent().unwrap_or(Path::new("."));
            let stem = f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let base = if matches!(stem.as_str(), "mod" | "lib" | "main") {
                dir.to_path_buf()
            } else {
                dir.join(&stem)
            };
            out.insert(base.join(format!("{name}.rs")));
            out.insert(base.join(name).join("mod.rs"));
        }
    }
    out
}

// ------------------------------------------------------------------ symbols

#[derive(Clone, Debug, Default)]
struct Sym {
    kind: &'static str,
    label: String,
    path: String,
    name: String,
    start_line: usize,
    end_line: usize,
    start_byte: usize,
    end_byte: usize,
    depth: usize,
    test: bool,
    trait_base: Option<String>,
    methods: Vec<String>,
    required: Vec<String>,
}

fn has_test_attr(n: Node, src: &[u8]) -> bool {
    let mut p = n.prev_sibling();
    while let Some(s) = p {
        match s.kind() {
            "attribute_item" => {
                let t: String = text(s, src).chars().filter(|c| !c.is_whitespace()).collect();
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

fn base_name(t: &str) -> String {
    let s = t.split('<').next().unwrap_or(t).trim();
    s.rsplit("::").next().unwrap_or(s).trim().to_string()
}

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

fn sym_label(n: Node, src: &[u8]) -> Option<(String, String)> {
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
        "struct_item" => { let x = f("name")?; (format!("struct {x}"), x) }
        "enum_item" => { let x = f("name")?; (format!("enum {x}"), x) }
        "union_item" => { let x = f("name")?; (format!("union {x}"), x) }
        "trait_item" => { let x = f("name")?; (format!("trait {x}"), x) }
        "mod_item" => { let x = f("name")?; (format!("mod {x}"), x) }
        "macro_definition" => { let x = f("name")?; (format!("macro {x}!"), x) }
        "const_item" => { let x = f("name")?; (format!("const {x}"), x) }
        "static_item" => { let x = f("name")?; (format!("static {x}"), x) }
        "type_item" => { let x = f("name")?; (format!("type {x}"), x) }
        _ => return None,
    })
}

fn collect(node: Node, src: &[u8], path: &str, depth: usize, test: bool, out: &mut Vec<Sym>) {
    let mut cur = node.walk();
    for ch in node.children(&mut cur) {
        if SYM_KINDS.contains(&ch.kind()) {
            if let Some((label, name)) = sym_label(ch, src) {
                let t = test || has_test_attr(ch, src);
                let p = if path.is_empty() { label.clone() } else { format!("{path} > {label}") };
                let mut s = Sym {
                    kind: SYM_KINDS.iter().copied().find(|k| *k == ch.kind()).unwrap_or(""),
                    label,
                    path: p.clone(),
                    name,
                    start_line: ch.start_position().row + 1,
                    end_line: ch.end_position().row + 1,
                    start_byte: ch.start_byte(),
                    end_byte: ch.end_byte(),
                    depth,
                    test: t,
                    ..Default::default()
                };
                if ch.kind() == "impl_item" {
                    s.trait_base = ch.child_by_field_name("trait").map(|t| base_name(text(t, src)));
                    s.methods = body_fns(ch, src, "function_item");
                }
                if ch.kind() == "trait_item" {
                    s.methods = body_fns(ch, src, "function_item");
                    s.required = body_fns(ch, src, "function_signature_item");
                }
                out.push(s);
                collect(ch, src, &p, depth + 1, t, out);
                continue;
            }
        }
        collect(ch, src, path, depth, test, out);
    }
}

struct Parsed {
    tree: Tree,
    syms: Vec<Sym>,
}

fn parse(src: &str, file_test: bool) -> Option<Parsed> {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).ok()?;
    let tree = parser.parse(src, None)?;
    let mut syms = Vec::new();
    collect(tree.root_node(), src.as_bytes(), "", 0, file_test, &mut syms);
    Some(Parsed { tree, syms })
}

fn innermost(syms: &[Sym], byte: usize) -> Option<usize> {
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

// ----------------------------------------------------------- classification

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
enum Kind {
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
    fn name(self) -> &'static str {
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
    fn parse(s: &str) -> Option<Kind> {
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

fn classify(root: Node, s: usize, e: usize) -> Kind {
    let Some(node) = root.descendant_for_byte_range(s, e) else { return Kind::Ref };
    let mut cur = Some(node);
    while let Some(n) = cur {
        match n.kind() {
            "line_comment" | "block_comment" | "doc_comment" => return Kind::Comment,
            "string_literal" | "raw_string_literal" | "char_literal" | "string_content" => {
                return Kind::Str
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

// ------------------------------------------------------------------ options

struct Opts {
    cmd: String,
    args: Vec<String>,
    patterns: Vec<String>,
    kinds: Option<BTreeSet<Kind>>,
    ignore_case: bool,
    word: bool,
    fixed: bool,
    all: bool,
    no_tests: bool,
    tests_only: bool,
    budget: Option<usize>,
}

fn parse_args() -> Result<Opts, String> {
    let mut it = std::env::args().skip(1);
    let cmd = it.next().unwrap_or_else(|| "help".into());
    let mut o = Opts {
        cmd,
        args: vec![],
        patterns: vec![],
        kinds: None,
        ignore_case: false,
        word: false,
        fixed: false,
        all: false,
        no_tests: false,
        tests_only: false,
        budget: None,
    };
    while let Some(a) = it.next() {
        match a.as_str() {
            "-e" => o.patterns.push(it.next().ok_or("-e needs a pattern")?),
            "-k" | "--kind" => {
                let v = it.next().ok_or("-k needs a list of kinds")?;
                let mut set = BTreeSet::new();
                for k in v.split(',') {
                    set.insert(Kind::parse(k.trim()).ok_or(format!("unknown kind: {k}"))?);
                }
                o.kinds = Some(set);
            }
            "-i" => o.ignore_case = true,
            "-w" => o.word = true,
            "-F" => o.fixed = true,
            "--all" => o.all = true,
            "--no-tests" => o.no_tests = true,
            "--tests-only" => o.tests_only = true,
            "--budget" => {
                let v = it.next().ok_or("--budget needs a number")?;
                o.budget = Some(v.parse().map_err(|_| format!("bad budget: {v}"))?);
            }
            _ => o.args.push(a),
        }
    }
    Ok(o)
}

fn build_regex(p: &str, o: &Opts) -> Result<Regex, String> {
    let mut pat = if o.fixed { regex::escape(p) } else { p.to_string() };
    if o.word {
        pat = format!(r"\b(?:{pat})\b");
    }
    if o.ignore_case {
        pat = format!("(?i){pat}");
    }
    Regex::new(&pat).map_err(|e| format!("bad regex: {e}"))
}

// ------------------------------------------------------------------- search

struct Hit {
    line: usize,
    kind: Kind,
    sym: Option<usize>,
    test: bool,
    text: String,
}

struct FileHits {
    path: String,
    hits: Vec<Hit>,
    syms: Vec<Sym>,
    file_test: bool,
}

fn search_one(re: &Regex, files: &[PathBuf], test_files: &HashSet<PathBuf>) -> Vec<FileHits> {
    let mut out = Vec::new();
    for f in files {
        let Some(src) = read(f) else { continue };
        if !re.is_match(&src) {
            continue;
        }
        let starts = line_starts(&src);
        let lines: Vec<&str> = src.lines().collect();
        let file_test = in_test_dir(f) || test_files.contains(f);
        let parsed = if is_rust(f) { parse(&src, file_test) } else { None };
        let mut per_line: BTreeMap<usize, (Kind, usize)> = BTreeMap::new();
        for m in re.find_iter(&src) {
            let line = line_of(&starts, m.start());
            let kind = match &parsed {
                Some(p) => classify(p.tree.root_node(), m.start(), m.end().max(m.start() + 1)),
                None => Kind::Text,
            };
            let e = per_line.entry(line).or_insert((kind, m.start()));
            if kind < e.0 {
                *e = (kind, m.start());
            }
        }
        let syms = parsed.map(|p| p.syms).unwrap_or_default();
        let hits = per_line
            .into_iter()
            .map(|(line, (kind, byte))| {
                let sym = innermost(&syms, byte);
                Hit {
                    line,
                    kind,
                    sym,
                    test: sym.map(|i| syms[i].test).unwrap_or(file_test),
                    text: clip(lines.get(line - 1).unwrap_or(&"").trim(), 150),
                }
            })
            .collect();
        out.push(FileHits { path: display(f), hits, syms, file_test });
    }
    out
}

fn render_search(pattern: &str, found: &[FileHits], o: &Opts, budget: usize) -> String {
    let shown_kind = |k: Kind| match &o.kinds {
        Some(set) => set.contains(&k),
        None => o.all || !matches!(k, Kind::Comment | Kind::Str),
    };
    let shown = |h: &Hit| {
        shown_kind(h.kind) && !(o.no_tests && h.test) && !(o.tests_only && !h.test)
    };

    let mut by_kind: BTreeMap<Kind, usize> = BTreeMap::new();
    let (mut total, mut tests) = (0, 0);
    for fh in found {
        for h in &fh.hits {
            total += 1;
            *by_kind.entry(h.kind).or_default() += 1;
            if h.test {
                tests += 1;
            }
        }
    }
    let kinds: Vec<String> = by_kind.iter().map(|(k, n)| format!("{} {n}", k.name())).collect();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "/{pattern}/ — {total} lines in {} files [{}] (in test/example code: {tests})",
        found.len(),
        kinds.join(", ")
    );

    // One group per (file, enclosing symbol). Production code first, files
    // holding a definition first, tests and examples last.
    struct Group<'a> {
        fh: &'a FileHits,
        sym: Option<usize>,
        hits: Vec<&'a Hit>,
        test: bool,
        no_def: bool,
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut hidden: BTreeMap<&'static str, usize> = BTreeMap::new();
    for fh in found {
        for h in fh.hits.iter().filter(|h| !shown(h)) {
            let key = if !shown_kind(h.kind) { h.kind.name() } else { "test" };
            *hidden.entry(key).or_default() += 1;
        }
        let no_def = !fh.hits.iter().any(|h| shown(h) && h.kind == Kind::Def);
        let mut last: Option<usize> = None;
        for h in fh.hits.iter().filter(|h| shown(h)) {
            match last {
                Some(i) if groups[i].sym == h.sym && groups[i].test == h.test => groups[i].hits.push(h),
                _ => {
                    groups.push(Group { fh, sym: h.sym, hits: vec![h], test: h.test, no_def });
                    last = Some(groups.len() - 1);
                }
            }
        }
    }
    groups.sort_by(|a, b| {
        (a.test, a.no_def, &a.fh.path, a.hits[0].line).cmp(&(b.test, b.no_def, &b.fh.path, b.hits[0].line))
    });

    let mut omitted: BTreeMap<String, usize> = BTreeMap::new();
    let mut full = false;
    let mut last_file: Option<(&str, bool)> = None;
    for g in &groups {
        if full {
            *omitted.entry(g.fh.path.clone()).or_default() += g.hits.len();
            continue;
        }
        let mut block = String::new();
        if last_file != Some((g.fh.path.as_str(), g.test)) {
            let tag = if g.fh.file_test {
                "  (test/example file)"
            } else if g.test {
                "  (test code)"
            } else {
                ""
            };
            let _ = writeln!(block, "{}{tag}", g.fh.path);
        }
        match g.sym {
            Some(i) => {
                let s = &g.fh.syms[i];
                let _ = writeln!(block, "  {}  [{}-{}]", clip(&s.path, 110), s.start_line, s.end_line);
            }
            None => {
                let _ = writeln!(block, "  (top level)");
            }
        }
        // Collapse identical lines of the same kind.
        let mut seen: Vec<(Kind, &str, Vec<usize>)> = Vec::new();
        for h in &g.hits {
            match seen.iter_mut().find(|(k, t, _)| *k == h.kind && *t == h.text) {
                Some((_, _, ls)) => ls.push(h.line),
                None => seen.push((h.kind, &h.text, vec![h.line])),
            }
        }
        for (k, t, ls) in seen {
            let nums: Vec<String> = ls.iter().map(|l| l.to_string()).collect();
            let _ = writeln!(block, "    {:>5}  {:<7} {}", nums.join(","), k.name(), t);
        }
        if out.len() + block.len() > budget && last_file.is_some() {
            full = true;
            *omitted.entry(g.fh.path.clone()).or_default() += g.hits.len();
        } else {
            out.push_str(&block);
            last_file = Some((g.fh.path.as_str(), g.test));
        }
    }
    if !hidden.is_empty() {
        let v: Vec<String> = hidden.iter().map(|(k, n)| format!("{n} {k}")).collect();
        let _ = writeln!(out, "not listed: {} (--all, -k <kind> or drop --no-tests to list)", v.join(", "));
    }
    if !omitted.is_empty() {
        let n: usize = omitted.values().sum();
        let v: Vec<String> = omitted.iter().take(12).map(|(p, n)| format!("{p} ({n})")).collect();
        let more = if omitted.len() > 12 { format!(", +{} files", omitted.len() - 12) } else { String::new() };
        let _ = writeln!(
            out,
            "budget reached, {n} lines not shown: {}{more}\n  narrow with a path, -k <kind>, --no-tests, or raise --budget",
            v.join(", ")
        );
    }
    out
}

fn cmd_search(o: &Opts) -> Result<String, String> {
    let mut patterns = o.patterns.clone();
    let mut paths = o.args.clone();
    if patterns.is_empty() {
        if paths.is_empty() {
            return Err("search needs a pattern".into());
        }
        patterns.push(paths.remove(0));
    }
    if paths.is_empty() {
        paths.push(".".into());
    }
    let files = walk(&paths);
    let test_files = cfg_test_files(&files);
    let budget = o.budget.unwrap_or(6000) / patterns.len();
    let mut out = String::new();
    for p in &patterns {
        let re = build_regex(p, o)?;
        let found = search_one(&re, &files, &test_files);
        out.push_str(&render_search(p, &found, o, budget));
    }
    Ok(out)
}

// -------------------------------------------------------- whole-tree passes

struct RustFile {
    path: String,
    src: String,
    parsed: Parsed,
}

fn load_rust(paths: &[String]) -> Vec<RustFile> {
    let files = walk(paths);
    let test_files = cfg_test_files(&files);
    let mut out = Vec::new();
    for f in files.iter().filter(|f| is_rust(f)) {
        let Some(src) = read(f) else { continue };
        let file_test = in_test_dir(f) || test_files.contains(f);
        if let Some(parsed) = parse(&src, file_test) {
            out.push(RustFile { path: display(f), src, parsed });
        }
    }
    out
}

fn cmd_impls(o: &Opts) -> Result<String, String> {
    let name = o.args.first().ok_or("impls needs a trait name")?.clone();
    let mut paths: Vec<String> = o.args[1..].to_vec();
    if paths.is_empty() {
        paths.push(".".into());
    }
    let budget = o.budget.unwrap_or(6000);
    let files = load_rust(&paths);
    let mut out = String::new();
    let mut provided: Vec<String> = Vec::new();
    let mut required: Vec<String> = Vec::new();
    for f in &files {
        for s in f.parsed.syms.iter().filter(|s| s.kind == "trait_item" && s.name == name) {
            let _ = writeln!(out, "trait {name}  {}:{}-{}", f.path, s.start_line, s.end_line);
            let _ = writeln!(out, "  required: {}", if s.required.is_empty() { "(none)".into() } else { s.required.join(", ") });
            let _ = writeln!(out, "  provided: {}", if s.methods.is_empty() { "(none)".into() } else { s.methods.join(", ") });
            provided = s.methods.clone();
            required = s.required.clone();
        }
    }
    let mut rows: Vec<(bool, String)> = Vec::new();
    for f in &files {
        for s in f.parsed.syms.iter().filter(|s| s.kind == "impl_item" && s.trait_base.as_deref() == Some(&name)) {
            let inherits: Vec<&str> =
                provided.iter().filter(|m| !s.methods.contains(m)).map(|m| m.as_str()).collect();
            let all = provided.len() + required.len();
            let long_def = s.methods.len() > 12 && s.methods.len() >= inherits.len();
            let long_inh = inherits.len() > 12 && inherits.len() > s.methods.len();
            let defines = if s.methods.is_empty() {
                "(none)".to_string()
            } else if long_def {
                format!("{} methods{}", s.methods.len(), if all > 0 && s.methods.len() >= all { " (all of the trait)" } else { "" })
            } else {
                s.methods.join(", ")
            };
            let mut row = format!(
                "  {}:{}-{}  {}{}\n      defines: {defines}",
                f.path,
                s.start_line,
                s.end_line,
                clip(&s.label, 120),
                if s.test { "  (test)" } else { "" },
            );
            if !provided.is_empty() {
                let inh = if inherits.is_empty() {
                    "(none)".to_string()
                } else if long_inh {
                    format!("{} provided methods (every one not listed in defines)", inherits.len())
                } else {
                    inherits.join(", ")
                };
                let _ = write!(row, "\n      inherits default: {inh}");
            }
            row.push('\n');
            rows.push((s.test, row));
        }
    }
    let tests = rows.iter().filter(|(t, _)| *t).count();
    let _ = writeln!(out, "{} impls of {name} ({} production, {tests} test)", rows.len(), rows.len() - tests);
    rows.sort_by_key(|(t, _)| *t);
    let mut left = 0;
    for (_, row) in &rows {
        if out.len() + row.len() > budget {
            left += 1;
        } else {
            out.push_str(row);
        }
    }
    if left > 0 {
        let _ = writeln!(out, "budget reached, {left} impls not shown: narrow with a path or raise --budget");
    }
    Ok(out)
}

fn walk_nodes<'a>(n: Node<'a>, f: &mut dyn FnMut(Node<'a>)) {
    f(n);
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        walk_nodes(ch, f);
    }
}

fn cmd_matches(o: &Opts) -> Result<String, String> {
    let name = o.args.first().ok_or("matches needs an enum name")?.clone();
    let mut paths: Vec<String> = o.args[1..].to_vec();
    if paths.is_empty() {
        paths.push(".".into());
    }
    let budget = o.budget.unwrap_or(6000);
    let variant = Regex::new(&format!(r"\b{}::(\w+)", regex::escape(&name))).unwrap();
    let binding = Regex::new(r"^[a-z_][a-z0-9_]*$").unwrap();
    let files = load_rust(&paths);
    // verdict, path, line, row
    let mut rows: Vec<(u8, String, usize, String)> = Vec::new();
    for f in &files {
        let src = f.src.as_bytes();
        walk_nodes(f.parsed.tree.root_node(), &mut |n| {
            let where_ = |n: Node| {
                let sym = innermost(&f.parsed.syms, n.start_byte());
                let label = sym.map(|i| clip(&f.parsed.syms[i].path, 80)).unwrap_or_else(|| "(top level)".into());
                let test = sym.map(|i| f.parsed.syms[i].test).unwrap_or(false);
                format!("{label}{}", if test { "  (test)" } else { "" })
            };
            match n.kind() {
                "match_expression" => {
                    let Some(body) = n.child_by_field_name("body") else { return };
                    let mut variants: BTreeSet<String> = BTreeSet::new();
                    let (mut top_wild, mut nested_wild) = (None, false);
                    let mut c = body.walk();
                    for arm in body.children(&mut c).filter(|a| a.kind() == "match_arm") {
                        let Some(pat) = arm.child_by_field_name("pattern") else { continue };
                        let guarded = pat.child_by_field_name("condition").is_some();
                        let t = one_line(text(pat, src));
                        for cap in variant.captures_iter(&t) {
                            variants.insert(cap[1].to_string());
                        }
                        if !guarded && (t == "_" || binding.is_match(&t)) {
                            top_wild = Some(arm.start_position().row + 1);
                        } else if t.contains('_') && Regex::new(r"(^|[^\w])_([^\w]|$)").unwrap().is_match(&t) {
                            nested_wild = true;
                        }
                    }
                    if variants.is_empty() {
                        return;
                    }
                    let (rank, verdict) = match (top_wild, nested_wild) {
                        (Some(l), _) => (1, format!("SILENT  wildcard arm at line {l}")),
                        (None, true) => (2, "CHECK   no top-level wildcard, but a nested `_`".to_string()),
                        (None, false) => (0, "BREAKS  no wildcard arm".to_string()),
                    };
                    let line = n.start_position().row + 1;
                    let v: Vec<&str> = variants.iter().map(|s| s.as_str()).collect();
                    rows.push((
                        rank,
                        f.path.clone(),
                        line,
                        format!(
                            "  {}:{}-{}  match  {verdict}\n      in {}\n      names: {}\n",
                            f.path,
                            line,
                            n.end_position().row + 1,
                            where_(n),
                            v.join(", ")
                        ),
                    ));
                }
                "macro_invocation" => {
                    let is_matches = n.child_by_field_name("macro").map(|m| text(m, src) == "matches").unwrap_or(false);
                    let t = one_line(text(n, src));
                    if is_matches && variant.is_match(&t) {
                        let line = n.start_position().row + 1;
                        rows.push((1, f.path.clone(), line, format!(
                            "  {}:{}  matches!  SILENT  {}\n      in {}\n",
                            f.path, line, clip(&t, 90), where_(n)
                        )));
                    }
                }
                "let_condition" => {
                    let t = n.child_by_field_name("pattern").map(|p| one_line(text(p, src))).unwrap_or_default();
                    if variant.is_match(&t) {
                        let line = n.start_position().row + 1;
                        rows.push((1, f.path.clone(), line, format!(
                            "  {}:{}  if-let  SILENT  {}\n      in {}\n",
                            f.path, line, clip(&t, 90), where_(n)
                        )));
                    }
                }
                _ => {}
            }
        });
    }
    rows.sort_by(|a, b| (a.0, &a.1, a.2).cmp(&(b.0, &b.1, b.2)));
    let count = |r: u8| rows.iter().filter(|x| x.0 == r).count();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "sites that pattern-match on {name}:: — if a variant is added: {} break, {} stay silent, {} to check",
        count(0),
        count(1),
        count(2)
    );
    let mut left = 0;
    for (_, _, _, row) in &rows {
        if out.len() + row.len() > budget {
            left += 1;
        } else {
            out.push_str(row);
        }
    }
    if left > 0 {
        let _ = writeln!(out, "budget reached, {left} sites not shown: narrow with a path or raise --budget");
    }
    let _ = writeln!(out, "note: syntactic check; variants brought in by `use {name}::*` are not seen");
    Ok(out)
}

fn cmd_outline(o: &Opts) -> Result<String, String> {
    if o.args.is_empty() {
        return Err("outline needs a file".into());
    }
    let budget = o.budget.unwrap_or(6000);
    let mut out = String::new();
    for a in &o.args {
        let p = Path::new(a);
        let src = read(p).ok_or(format!("cannot read {a}"))?;
        let parsed = parse(&src, in_test_dir(p)).ok_or(format!("cannot parse {a}"))?;
        let _ = writeln!(out, "{}  ({} lines)", display(p), src.lines().count());
        let mut left = 0;
        for s in &parsed.syms {
            let row = format!(
                "  {:>5}-{:<5} {}{}{}\n",
                s.start_line,
                s.end_line,
                "  ".repeat(s.depth),
                clip(&s.label, 110),
                if s.test && (s.depth == 0 || s.kind == "mod_item") { "  (test)" } else { "" }
            );
            if out.len() + row.len() > budget {
                left += 1;
            } else {
                out.push_str(&row);
            }
        }
        if left > 0 {
            let _ = writeln!(out, "budget reached, {left} symbols not shown: raise --budget");
        }
    }
    Ok(out)
}

fn cmd_show(o: &Opts) -> Result<String, String> {
    let file = o.args.first().ok_or("show needs a file")?;
    if o.args.len() < 2 {
        return Err("show needs at least one target (120-160, name, or Type::name)".into());
    }
    let budget = o.budget.unwrap_or(12000);
    let p = Path::new(file);
    let src = read(p).ok_or(format!("cannot read {file}"))?;
    let lines: Vec<&str> = src.lines().collect();
    let parsed = if is_rust(p) { parse(&src, in_test_dir(p)) } else { None };
    let range = Regex::new(r"^(\d+)(?:-(\d+))?$").unwrap();
    let mut chunks: Vec<(usize, usize, String)> = Vec::new();
    for t in &o.args[1..] {
        if let Some(c) = range.captures(t) {
            let a: usize = c[1].parse().unwrap_or(1);
            let b: usize = c.get(2).map(|m| m.as_str().parse().unwrap_or(a)).unwrap_or(a);
            chunks.push((a.max(1), b.min(lines.len()), format!("lines {a}-{b}")));
            continue;
        }
        let Some(parsed) = &parsed else { return Err(format!("{file}: symbol targets need a Rust file")) };
        let (owner, name) = match t.rsplit_once("::") {
            Some((a, b)) => (Some(a), b),
            None => (None, t.as_str()),
        };
        let mut n = 0;
        for s in &parsed.syms {
            let hit = (s.name == name || s.label == *t)
                && owner.map(|ow| s.path.contains(ow)).unwrap_or(true);
            if hit {
                chunks.push((s.start_line, s.end_line, s.path.clone()));
                n += 1;
            }
        }
        if n == 0 {
            chunks.push((0, 0, format!("{t}: no such symbol (try `gx outline {file}`)")));
        }
    }
    let mut out = String::new();
    for (a, b, label) in chunks {
        if a == 0 {
            let _ = writeln!(out, "── {label}");
            continue;
        }
        let _ = writeln!(out, "── {}:{a}-{b}  {}", display(p), clip(&label, 110));
        for ln in a..=b {
            let row = format!("{ln:>5}  {}\n", lines.get(ln - 1).unwrap_or(&""));
            if out.len() + row.len() > budget {
                let _ = writeln!(out, "budget reached at line {ln}: continue with `gx show {file} {ln}-{b}`");
                return Ok(out);
            }
            out.push_str(&row);
        }
    }
    Ok(out)
}

fn main() -> ExitCode {
    let o = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("gx: {e}");
            return ExitCode::from(2);
        }
    };
    let res = match o.cmd.as_str() {
        "search" | "s" => cmd_search(&o),
        "impls" => cmd_impls(&o),
        "matches" => cmd_matches(&o),
        "outline" => cmd_outline(&o),
        "show" => cmd_show(&o),
        "help" | "-h" | "--help" => Ok(HELP.to_string()),
        other => Err(format!("unknown command: {other}\n\n{HELP}")),
    };
    match res {
        Ok(s) => {
            print!("{s}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("gx: {e}");
            ExitCode::from(2)
        }
    }
}
