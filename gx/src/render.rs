//! Small text helpers shared by every command.

use tree_sitter::Node;

pub fn text<'a>(n: Node, src: &'a [u8]) -> &'a str {
    n.utf8_text(src).unwrap_or("")
}

pub fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

/// The text of a row of `search` or `callers` (spec 0004, section I): cut
/// at `width` characters, followed by ` …(+<n> chars)`; 0 is no limit.
pub fn cut(s: &str, width: usize) -> String {
    let n = s.chars().count();
    if width == 0 || n <= width {
        s.to_string()
    } else {
        let t: String = s.chars().take(width).collect();
        format!("{t} …(+{} chars)", n - width)
    }
}

/// The width of rows when `--width` is not given.
pub const WIDTH: usize = 240;

/// The `note:` lines of `notes` (spec 0005), one per note.
pub fn note_lines(notes: &[String]) -> String {
    notes.iter().map(|n| format!("note: {n}\n")).collect()
}

/// The same notes for standard error, with `gx: ` before each.
pub fn note_lines_stderr(notes: &[String]) -> String {
    notes.iter().map(|n| format!("gx: note: {n}\n")).collect()
}

/// The notes of the paths of `missing` (spec 0005, section B).
pub fn missing_notes(missing: &[String]) -> Vec<String> {
    missing
        .iter()
        .map(|p| format!("no such file or directory: {p}"))
        .collect()
}
