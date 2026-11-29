//! Walking the file tree, reading files, and recognising test files.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use regex::Regex;

use crate::symbols::{Parsed, parse};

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

/// Files that are only compiled for tests because their module declaration
/// is `#[cfg(test)] mod name;` in another file.
pub fn cfg_test_files(files: &[PathBuf]) -> HashSet<PathBuf> {
    let re = Regex::new(r"#\[cfg\(test\)\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;").unwrap();
    let mut out = HashSet::new();
    for f in files.iter().filter(|f| is_rust(f)) {
        let Some(src) = read(f) else { continue };
        for c in re.captures_iter(&src) {
            let name = &c[1];
            let dir = f.parent().unwrap_or(Path::new("."));
            let stem = f
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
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

pub struct RustFile {
    pub path: String,
    pub src: String,
    pub parsed: Parsed,
}

pub fn load_rust(paths: &[String]) -> Vec<RustFile> {
    let files = walk(paths);
    let test_files = cfg_test_files(&files);
    let mut out = Vec::new();
    for f in files.iter().filter(|f| is_rust(f)) {
        let Some(src) = read(f) else { continue };
        let file_test = in_test_dir(f) || test_files.contains(f);
        if let Some(parsed) = parse(&src, file_test) {
            out.push(RustFile {
                path: display(f),
                src,
                parsed,
            });
        }
    }
    out
}
