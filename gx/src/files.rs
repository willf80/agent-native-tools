//! Walking the file tree, reading files, and recognising test files.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

use crate::lang::{self, Language};
use crate::par;
use crate::symbols::{Parsed, language_loads, parse};

pub fn display(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix("./").unwrap_or(&s).to_string()
}

pub fn line_starts(src: &str) -> Vec<usize> {
    let mut v = vec![0];
    for (i, b) in src.bytes().enumerate() {
        if b == b'\n' {
            v.push(i + 1);
        }
    }
    v
}

pub fn line_of(starts: &[usize], byte: usize) -> usize {
    match starts.binary_search(&byte) {
        Ok(i) => i + 1,
        Err(i) => i,
    }
}

/// A glob of `--include` or `--exclude`: matched against the file's name
/// when it holds no `/`, else against its path relative to the working
/// directory (spec 0004, section C).
#[derive(Clone)]
struct Glob {
    re: Regex,
    path: bool,
}

/// The regex of a glob: `*` and `?` do not match `/`, `**` matches across
/// directories, `[...]` (or `[!...]`) is a set of characters, `{a,b}` is
/// one of several alternatives and `\` escapes the next character.
fn glob_regex(g: &str) -> Result<Regex, String> {
    let c: Vec<char> = g.chars().collect();
    let mut re = String::from("^");
    let mut braces = 0usize;
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '*' if c.get(i + 1) == Some(&'*') => {
                if c.get(i + 2) == Some(&'/') {
                    re.push_str("(?:.*/)?");
                    i += 1;
                } else {
                    re.push_str(".*");
                }
                i += 1;
            }
            '*' => re.push_str("[^/]*"),
            '?' => re.push_str("[^/]"),
            '[' => match c[i + 1..].iter().skip(1).position(|&x| x == ']') {
                Some(k) => {
                    let end = i + 2 + k;
                    let mut set: String = c[i + 1..end].iter().collect();
                    if let Some(rest) = set.strip_prefix('!') {
                        set = format!("^{rest}");
                    }
                    re.push('[');
                    re.push_str(&set.replace('\\', "\\\\").replace('[', "\\["));
                    re.push(']');
                    i = end;
                }
                None => re.push_str("\\["),
            },
            '{' => {
                braces += 1;
                re.push_str("(?:");
            }
            '}' if braces > 0 => {
                braces -= 1;
                re.push(')');
            }
            ',' if braces > 0 => re.push('|'),
            '\\' if i + 1 < c.len() => {
                i += 1;
                re.push_str(&regex::escape(&c[i].to_string()));
            }
            ch => re.push_str(&regex::escape(&ch.to_string())),
        }
        i += 1;
    }
    if braces > 0 {
        return Err(format!("bad glob: {g} (unclosed {{)"));
    }
    re.push('$');
    Regex::new(&re).map_err(|e| format!("bad glob: {g} ({e})"))
}

/// Which files are considered: those matching at least one `--include`
/// (when any is given) and no `--exclude`, outside the directories that
/// match an `--exclude-dir` (spec 0005, section E).
#[derive(Clone, Default)]
pub struct Filter {
    include: Vec<Glob>,
    exclude: Vec<Glob>,
    exclude_dir: Vec<Glob>,
}

/// The name of `p` and its path relative to the working directory, the two
/// things a glob is matched against.
fn name_and_rel(p: &Path) -> (String, String) {
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut rel = display(p);
    if p.is_absolute() {
        if let Ok(cwd) = std::env::current_dir() {
            if let Ok(r) = p.strip_prefix(&cwd) {
                rel = display(r);
            }
        }
    }
    (name, rel)
}

impl Filter {
    pub fn new(
        include: &[String],
        exclude: &[String],
        exclude_dir: &[String],
    ) -> Result<Filter, String> {
        let compile = |gs: &[String]| -> Result<Vec<Glob>, String> {
            gs.iter()
                .map(|g| {
                    let g = g.strip_prefix("./").unwrap_or(g);
                    Ok(Glob {
                        re: glob_regex(g)?,
                        path: g.contains('/'),
                    })
                })
                .collect()
        };
        Ok(Filter {
            include: compile(include)?,
            exclude: compile(exclude)?,
            exclude_dir: compile(exclude_dir)?,
        })
    }

    pub fn keep(&self, p: &Path) -> bool {
        if self.include.is_empty() && self.exclude.is_empty() {
            return true;
        }
        let (name, rel) = name_and_rel(p);
        let hit = |g: &Glob| g.re.is_match(if g.path { &rel } else { &name });
        (self.include.is_empty() || self.include.iter().any(hit)) && !self.exclude.iter().any(hit)
    }

    /// Whether the directory `p` is entered: no `--exclude-dir` glob
    /// matches it. A path without a name (`.`, `..`, `/`) is always
    /// entered.
    pub fn enter(&self, p: &Path) -> bool {
        if self.exclude_dir.is_empty() {
            return true;
        }
        let (name, rel) = name_and_rel(p);
        if name.is_empty() {
            return true;
        }
        !self
            .exclude_dir
            .iter()
            .any(|g| g.re.is_match(if g.path { &rel } else { &name }))
    }
}

/// The paths of `paths` that do not exist, in the order given (spec 0005,
/// section B). `-`, standard input, is not a path.
pub fn missing(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|p| *p != "-" && !Path::new(p).exists())
        .cloned()
        .collect()
}

/// The files under `paths` that the ignore rules and `filter` let through,
/// in path order.
pub fn walk(paths: &[String], filter: &Filter) -> Vec<PathBuf> {
    // A directory named on the command line is not entered either when an
    // `--exclude-dir` glob matches it.
    let roots: Vec<&String> = paths
        .iter()
        .filter(|p| !Path::new(p).is_dir() || filter.enter(Path::new(p)))
        .collect();
    let Some(first) = roots.first() else {
        return Vec::new();
    };
    let mut b = ignore::WalkBuilder::new(first);
    for p in &roots[1..] {
        b.add(p);
    }
    let f = filter.clone();
    b.filter_entry(move |e| {
        !e.file_type().map(|t| t.is_dir()).unwrap_or(false) || f.enter(e.path())
    });
    let mut v: Vec<PathBuf> = b
        .build()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .map(|e| e.into_path())
        .filter(|p| filter.keep(p))
        .collect();
    v.sort();
    v
}

pub fn read(p: &Path) -> Option<String> {
    let bytes = std::fs::read(p).ok()?;
    if bytes.contains(&0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

pub fn is_rust(p: &Path) -> bool {
    p.extension().map(|e| e == "rs").unwrap_or(false)
}

pub fn in_test_dir(p: &Path) -> bool {
    p.components().any(|c| {
        let s = c.as_os_str();
        s == "tests" || s == "benches" || s == "examples"
    })
}

/// Whether a file is test code by its path (spec 0006, section D): under
/// `tests`, `benches` or `examples`, or by the rule of its language, on
/// the directories of the path as gx prints it.
pub fn is_test_path(p: &Path) -> bool {
    if in_test_dir(p) {
        return true;
    }
    let Some(l) = lang::of_path(p) else {
        return false;
    };
    let shown = PathBuf::from(display(p));
    let dirs: Vec<String> = shown
        .parent()
        .map(|d| {
            d.components()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    let name = shown
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    l.syntax.test_path(&dirs, &name)
}

/// The directory of the package that contains `p`: the nearest directory,
/// from `p` upwards, holding a `Cargo.toml`; `.` if there is none.
fn package_root(p: &Path) -> PathBuf {
    let start = if p.is_dir() {
        p
    } else {
        match p.parent() {
            Some(d) if !d.as_os_str().is_empty() => d,
            _ => Path::new("."),
        }
    };
    if let Ok(abs) = std::fs::canonicalize(start) {
        for d in abs.ancestors() {
            if d.join("Cargo.toml").is_file() {
                return d.to_path_buf();
            }
        }
    }
    PathBuf::from(".")
}

/// Test files: files under `tests/`, `benches/` or `examples/`, and files
/// that are only compiled for tests because their module declaration is
/// `#[cfg(test)] mod name;` in another file. Declarations are looked for in
/// the whole package of each given path, so the answer does not depend on
/// which paths were given.
pub struct TestFiles {
    declared: HashSet<PathBuf>,
}

impl TestFiles {
    pub fn for_paths(paths: &[String]) -> TestFiles {
        let re =
            Regex::new(r"#\[cfg\(test\)\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;").unwrap();
        let mut roots: Vec<PathBuf> = Vec::new();
        for p in paths {
            let root = package_root(Path::new(p));
            let key = std::fs::canonicalize(&root).unwrap_or(root);
            if !roots.contains(&key) {
                roots.push(key);
            }
        }
        let roots: Vec<String> = roots
            .iter()
            .map(|r| r.to_string_lossy().to_string())
            .collect();
        let mut declared = HashSet::new();
        if roots.is_empty() {
            return TestFiles { declared };
        }
        let rust: Vec<PathBuf> = walk(&roots, &Filter::default())
            .into_iter()
            .filter(|f| is_rust(f))
            .collect();
        for paths in par::map(&rust, |f| declared_by(&re, f)) {
            declared.extend(paths);
        }
        TestFiles { declared }
    }

    pub fn is_test(&self, f: &Path) -> bool {
        is_test_path(f)
            || std::fs::canonicalize(f)
                .map(|c| self.declared.contains(&c))
                .unwrap_or(false)
    }
}

/// The files that the Rust file `f` declares with `#[cfg(test)] mod
/// name;`, by the two paths each declaration can name; `re` matches a
/// declaration.
fn declared_by(re: &Regex, f: &Path) -> Vec<PathBuf> {
    let mut declared = Vec::new();
    let Some(src) = read(f) else {
        return declared;
    };
    let mut caps = re.captures_iter(&src).peekable();
    if caps.peek().is_none() {
        return declared;
    }
    let dir = f.parent().unwrap_or(Path::new("."));
    let dir = std::fs::canonicalize(dir).unwrap_or(dir.to_path_buf());
    let stem = f
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let base = if matches!(stem.as_str(), "mod" | "lib" | "main") {
        dir
    } else {
        dir.join(&stem)
    };
    for c in caps {
        let name = &c[1];
        declared.push(base.join(format!("{name}.rs")));
        declared.push(base.join(name).join("mod.rs"));
    }
    declared
}

/// A file of a language gx reads the structure of.
pub struct CodeFile {
    /// The path for display (no leading `./`).
    pub path: String,
    /// The path as walked, usable as an argument to gx.
    pub arg: String,
    pub src: String,
    pub lang: &'static Language,
    /// Whether the whole file is test code.
    pub file_test: bool,
    /// The parse, made the first time it is asked for (spec 0003,
    /// section B): a look-up by name parses only the files that can hold it.
    parsed: OnceLock<Parsed>,
}

impl CodeFile {
    /// The file's syntax tree and symbols, parsed on first use.
    pub fn parsed(&self) -> &Parsed {
        self.parsed.get_or_init(|| {
            // With the language set (checked in `load`) and neither a
            // timeout nor a cancellation flag, tree-sitter always returns a
            // tree.
            parse(self.lang, &self.src, self.file_test).expect("tree-sitter returns a tree")
        })
    }

    /// Whether the file's text can hold a symbol, call site or pattern
    /// named `name`: every whitespace-separated piece of `name` occurs in
    /// it. Names are compared on text taken from the file (at most with its
    /// whitespace collapsed), so a file that fails this test holds no match.
    pub fn may_hold(&self, name: &str) -> bool {
        may_hold(&self.src, name)
    }
}

/// See [`CodeFile::may_hold`].
pub fn may_hold(src: &str, name: &str) -> bool {
    name.split_whitespace().all(|piece| src.contains(piece))
}

/// The word for `files` in messages (spec 0006, section A).
pub fn word(files: &[CodeFile]) -> &'static str {
    lang::word(files.iter().map(|f| f.lang))
}

/// Every file under `paths` that `filter` lets through, that `keep` keeps
/// by its language, and that can be read as text. Files are parsed lazily,
/// by [`CodeFile::parsed`]. A language whose grammar does not load has no
/// file listed: every parse would fail.
fn load(paths: &[String], filter: &Filter, keep: impl Fn(&Language) -> bool) -> Vec<CodeFile> {
    scan(paths, filter, keep, |f| f)
        .into_iter()
        .map(|(_, f)| f)
        .collect()
}

/// For every file that [`load`] would list, its language and what `each`
/// computes from it. Each file is read, parsed if `each` asks for it, and
/// dropped, with its text and its syntax tree, inside the parallel step
/// (spec 0007, sections B and C).
fn scan<R: Send>(
    paths: &[String],
    filter: &Filter,
    keep: impl Fn(&Language) -> bool,
    each: impl Fn(CodeFile) -> R + Sync,
) -> Vec<(&'static Language, R)> {
    let files = walk(paths, filter);
    let test_files = TestFiles::for_paths(paths);
    let mut loads: Vec<(*const Language, bool)> = Vec::new();
    let mut todo: Vec<(&PathBuf, &'static Language)> = Vec::new();
    for f in &files {
        let Some(l) = lang::of_path(f).filter(|l| keep(l)) else {
            continue;
        };
        let ok = match loads.iter().find(|(p, _)| std::ptr::eq(*p, l)) {
            Some(&(_, ok)) => ok,
            None => {
                let ok = language_loads(l);
                loads.push((l, ok));
                ok
            }
        };
        if ok {
            todo.push((f, l));
        }
    }
    par::map(&todo, |&(f, l)| {
        let src = read(f)?;
        let file = CodeFile {
            path: display(f),
            arg: f.to_string_lossy().to_string(),
            src,
            lang: l,
            file_test: test_files.is_test(f),
            parsed: OnceLock::new(),
        };
        Some((l, each(file)))
    })
    .into_iter()
    .flatten()
    .collect()
}

/// [`scan`] of every file of a language gx reads the structure of.
pub fn scan_code<R: Send>(
    paths: &[String],
    filter: &Filter,
    each: impl Fn(CodeFile) -> R + Sync,
) -> Vec<(&'static Language, R)> {
    scan(paths, filter, |_| true, each)
}

/// [`scan`] of every Rust file (for `matches`).
pub fn scan_rust<R: Send>(
    paths: &[String],
    filter: &Filter,
    each: impl Fn(CodeFile) -> R + Sync,
) -> Vec<(&'static Language, R)> {
    scan(paths, filter, |l| l.is_rust(), each)
}

/// The word for the files of a scan in messages (spec 0006, section A).
pub fn scan_word<R>(scanned: &[(&'static Language, R)]) -> &'static str {
    lang::word(scanned.iter().map(|(l, _)| *l))
}

/// Every file of a language gx reads the structure of, under `paths`.
pub fn load_code(paths: &[String], filter: &Filter) -> Vec<CodeFile> {
    load(paths, filter, |_| true)
}
