//! Walking the file tree, reading files, and recognising test files.

use std::cell::OnceCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use regex::Regex;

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

pub fn walk(paths: &[String]) -> Vec<PathBuf> {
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
        for f in walk(&roots).iter().filter(|f| is_rust(f)) {
            let Some(src) = read(f) else { continue };
            let mut caps = re.captures_iter(&src).peekable();
            if caps.peek().is_none() {
                continue;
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
                declared.insert(base.join(format!("{name}.rs")));
                declared.insert(base.join(name).join("mod.rs"));
            }
        }
        TestFiles { declared }
    }

    pub fn is_test(&self, f: &Path) -> bool {
        in_test_dir(f)
            || std::fs::canonicalize(f)
                .map(|c| self.declared.contains(&c))
                .unwrap_or(false)
    }
}

pub struct RustFile {
    /// The path for display (no leading `./`).
    pub path: String,
    /// The path as walked, usable as an argument to gx.
    pub arg: String,
    pub src: String,
    /// Whether the whole file is test code.
    pub file_test: bool,
    /// The parse, made the first time it is asked for (spec 0003,
    /// section B): a look-up by name parses only the files that can hold it.
    parsed: OnceCell<Parsed>,
}

impl RustFile {
    /// The file's syntax tree and symbols, parsed on first use.
    pub fn parsed(&self) -> &Parsed {
        self.parsed.get_or_init(|| {
            // With the language set (checked in `load_rust`) and neither a
            // timeout nor a cancellation flag, tree-sitter always returns a
            // tree.
            parse(&self.src, self.file_test).expect("tree-sitter returns a tree")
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

/// See [`RustFile::may_hold`].
pub fn may_hold(src: &str, name: &str) -> bool {
    name.split_whitespace().all(|piece| src.contains(piece))
}

/// Every Rust file under `paths` that can be read as text. Files are
/// parsed lazily, by [`RustFile::parsed`].
pub fn load_rust(paths: &[String]) -> Vec<RustFile> {
    if !language_loads() {
        // Every parse would fail, and a file that cannot be parsed is not
        // listed.
        return Vec::new();
    }
    let files = walk(paths);
    let test_files = TestFiles::for_paths(paths);
    let mut out = Vec::new();
    for f in files.iter().filter(|f| is_rust(f)) {
        let Some(src) = read(f) else { continue };
        let file_test = test_files.is_test(f);
        out.push(RustFile {
            path: display(f),
            arg: f.to_string_lossy().to_string(),
            src,
            file_test,
            parsed: OnceCell::new(),
        });
    }
    out
}
