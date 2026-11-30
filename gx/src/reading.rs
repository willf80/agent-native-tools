//! How a search pattern is read (spec 0005, section A): as an extended
//! regular expression, as grep's basic syntax, or as a fixed string, and
//! the note that says which reading was used when it is not the obvious one.

use regex::{Regex, RegexBuilder};

/// One way of reading a pattern.
#[derive(Clone, Copy, PartialEq)]
enum Reading {
    Extended,
    Basic,
    Fixed,
}

/// The characters that are operators in extended syntax and plain
/// characters in basic syntax (and the other way round when escaped).
const SWAPPED: &[char] = &['|', '(', ')', '{', '}', '+', '?'];

/// The phrase of a note that says a pattern was read as grep's basic syntax.
const AS_BASIC: &str =
    "read as grep's basic syntax (\\| is \"or\"; ( ) { } | + ? are plain characters)";
const AS_FIXED: &str = "read as a fixed string";

/// Rewrites a pattern in grep's basic syntax to the syntax of the `regex`
/// crate, by the six rules of spec 0005, section A. `None` when the basic
/// reading is not valid by those rules (an unclosed bracket expression, a
/// `\` that ends the pattern).
pub fn basic_to_extended(p: &str) -> Option<String> {
    let c: Vec<char> = p.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    // Whether a `*` here is a plain character (rule 5): at the start of the
    // pattern, or directly after `\(` or `\|`.
    let mut star_plain = true;
    while i < c.len() {
        let ch = c[i];
        let at_start = std::mem::replace(&mut star_plain, false);
        match ch {
            '[' => {
                // Rule 1: a bracket expression, copied unchanged.
                let start = i;
                let mut j = i + 1;
                if c.get(j) == Some(&'^') {
                    j += 1;
                }
                if c.get(j) == Some(&']') {
                    j += 1;
                }
                let end = loop {
                    match c.get(j) {
                        None => return None,
                        Some(']') => break j,
                        Some('[') if matches!(c.get(j + 1), Some(':' | '=' | '.')) => {
                            let kind = c[j + 1];
                            // Passed over as a whole, up to its closing
                            // `:]`, `=]` or `.]`.
                            let close = (j + 2..c.len().saturating_sub(1))
                                .find(|&k| c[k] == kind && c[k + 1] == ']');
                            match close {
                                Some(k) => j = k + 2,
                                None => j += 1,
                            }
                        }
                        Some(_) => j += 1,
                    }
                };
                out.extend(&c[start..=end]);
                i = end + 1;
            }
            '\\' => match c.get(i + 1) {
                // Rule 3: a `\` that ends the pattern.
                None => return None,
                // Rule 2.
                Some(&n) if SWAPPED.contains(&n) => {
                    out.push(n);
                    star_plain = matches!(n, '(' | '|');
                    i += 2;
                }
                // Rule 3.
                Some(&n) => {
                    out.push('\\');
                    out.push(n);
                    i += 2;
                }
            },
            // Rule 4.
            _ if SWAPPED.contains(&ch) => {
                out.push('\\');
                out.push(ch);
                i += 1;
            }
            // Rule 5.
            '*' if at_start => {
                out.push_str("\\*");
                i += 1;
            }
            // Rule 6.
            _ => {
                out.push(ch);
                i += 1;
            }
        }
    }
    Some(out)
}

/// The regex of `reading` (a pattern already in the `regex` crate's
/// syntax), with `-w` and `-i` applied; `None` when it is not valid.
fn build(reading: &str, word: bool, ignore_case: bool) -> Option<Regex> {
    let plain = RegexBuilder::new(reading).multi_line(true).build().ok()?;
    if !word && !ignore_case {
        return Some(plain);
    }
    let mut pat = reading.to_string();
    if word {
        pat = format!(r"\b(?:{pat})\b");
    }
    if ignore_case {
        pat = format!("(?i){pat}");
    }
    RegexBuilder::new(&pat).multi_line(true).build().ok()
}

/// The reading of a pattern that was used, and the note that says so.
pub struct Choice {
    pub regex: Regex,
    /// The text of the note, without `note: ` before it.
    pub note: Option<String>,
}

/// Chooses how to read the search pattern `p` (spec 0005, section A).
/// `matches` says whether a regex matches at least one line of the
/// searched files; it is called only for the candidates that have to be
/// tried, in order. With `fixed` (`-F`), the pattern is a fixed string and
/// nothing is tried.
pub fn choose(
    p: &str,
    fixed: bool,
    word: bool,
    ignore_case: bool,
    mut matches: impl FnMut(&Regex) -> bool,
) -> Choice {
    let fixed_re = || {
        build(&regex::escape(p), word, ignore_case).expect("an escaped pattern is a valid regex")
    };
    if fixed {
        return Choice {
            regex: fixed_re(),
            note: None,
        };
    }
    let extended = build(p, word, ignore_case);
    let ext_valid = extended.is_some();
    let or_bar = p.contains("\\|");
    let mut candidates: Vec<(Reading, Regex)> = Vec::new();
    if let Some(re) = extended {
        candidates.push((Reading::Extended, re));
    }
    if (!ext_valid || or_bar)
        && let Some(re) = basic_to_extended(p).and_then(|b| build(&b, word, ignore_case))
    {
        candidates.push((Reading::Basic, re));
    }
    if !ext_valid || p.contains(['\\', '^', '$', '+', '(', ')', '[', ']', '{', '}']) {
        candidates.push((Reading::Fixed, fixed_re()));
    }
    let used = candidates.iter().position(|(_, re)| matches(re));
    let tried = |from: usize| -> String {
        let names: Vec<&str> = candidates[from..]
            .iter()
            .map(|(r, _)| match r {
                Reading::Basic => "as grep's basic syntax",
                _ => "as a fixed string",
            })
            .collect();
        names.join(" and ")
    };
    let note = match (ext_valid, used.map(|i| candidates[i].0)) {
        (true, Some(Reading::Extended)) => {
            or_bar.then(|| "\\| is a plain bar here; \"or\" is written |".to_string())
        }
        (true, Some(Reading::Basic)) => Some(format!(
            "nothing matches with \\| as a plain bar; {AS_BASIC}"
        )),
        (true, Some(Reading::Fixed)) => Some(format!(
            "nothing matches as a regular expression; {AS_FIXED}"
        )),
        (true, None) => (candidates.len() > 1).then(|| format!("also tried {}: nothing", tried(1))),
        (false, Some(Reading::Basic)) => {
            Some(format!("not a valid regular expression; {AS_BASIC}"))
        }
        (false, Some(_)) => Some(format!("not a valid regular expression; {AS_FIXED}")),
        (false, None) => Some(format!(
            "not a valid regular expression; tried {}: nothing",
            tried(0)
        )),
    };
    let (_, regex) = candidates.swap_remove(used.unwrap_or(0));
    Choice { regex, note }
}

/// Reads the pattern of `--not`: extended if that is valid, else basic if
/// that is valid, else fixed; with the note that says so when the reading
/// is not the extended one (spec 0005, section A).
pub fn read_not(p: &str) -> (Regex, Option<String>) {
    if let Some(re) = build(p, false, false) {
        return (re, None);
    }
    let how = match basic_to_extended(p).and_then(|b| build(&b, false, false)) {
        Some(re) => (re, AS_BASIC),
        None => (
            build(&regex::escape(p), false, false).expect("an escaped pattern is a valid regex"),
            AS_FIXED,
        ),
    };
    (
        how.0,
        Some(format!(
            "--not {p}: not a valid regular expression; {}",
            how.1
        )),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrite_table() {
        for (basic, ext) in [
            (r"alpha\|beta", "alpha|beta"),
            ("open(", r"open\("),
            ("^impl Window {", r"^impl Window \{"),
            (r"\(a\|b\)c\{2\}", "(a|b)c{2}"),
            ("a+b?", r"a\+b\?"),
            ("[(|]x", "[(|]x"),
            ("*a", r"\*a"),
        ] {
            assert_eq!(basic_to_extended(basic).as_deref(), Some(ext), "{basic}");
        }
    }

    #[test]
    fn rewrite_more() {
        assert_eq!(basic_to_extended(r"\<word\>").as_deref(), Some(r"\<word\>"));
        assert_eq!(
            basic_to_extended(r"[[:space:]]x\|y").as_deref(),
            Some("[[:space:]]x|y")
        );
        assert_eq!(
            basic_to_extended(r"\(*a\|*b\)").as_deref(),
            Some(r"(\*a|\*b)")
        );
        assert_eq!(basic_to_extended("[]a]|").as_deref(), Some(r"[]a]\|"));
        assert_eq!(basic_to_extended("[^]a]").as_deref(), Some("[^]a]"));
        assert_eq!(basic_to_extended(r"a\\(*").as_deref(), Some(r"a\\\(*"));
        assert_eq!(basic_to_extended("[[:]x]").as_deref(), Some("[[:]x]"));
        assert_eq!(basic_to_extended(r"a\"), None);
        assert_eq!(basic_to_extended("[abc"), None);
        assert_eq!(basic_to_extended("[]"), None);
    }

    /// The lines of a small text, for the `matches` argument of `choose`.
    fn on(text: &'static str) -> impl FnMut(&Regex) -> bool {
        move |re: &Regex| text.lines().any(|l| re.is_match(l))
    }

    const LOG: &str = "open(path) failed\nopen path failed\na|b is a pipe\nalpha\nbeta\n";

    #[test]
    fn choice() {
        let c = choose(r"alpha\|beta", false, false, false, on(LOG));
        assert_eq!(c.regex.as_str(), "alpha|beta");
        assert!(
            c.note
                .unwrap()
                .starts_with("nothing matches with \\| as a plain bar;")
        );
        let c = choose(r"a\|b", false, false, false, on(LOG));
        assert_eq!(c.regex.as_str(), r"a\|b");
        assert_eq!(
            c.note.unwrap(),
            "\\| is a plain bar here; \"or\" is written |"
        );
        let c = choose("open(path)", false, false, false, on(LOG));
        assert_eq!(c.regex.as_str(), r"open\(path\)");
        assert_eq!(
            c.note.unwrap(),
            "nothing matches as a regular expression; read as a fixed string"
        );
        let c = choose("alpha", false, false, false, on(LOG));
        assert_eq!((c.regex.as_str(), c.note), ("alpha", None));
        let c = choose("gamma", false, false, false, on(LOG));
        assert_eq!((c.regex.as_str(), c.note), ("gamma", None));
        // Nothing found: the first candidate is used.
        let c = choose(r"gamma\|delta", false, false, false, on(LOG));
        assert_eq!(c.regex.as_str(), r"gamma\|delta");
        assert_eq!(
            c.note.unwrap(),
            "also tried as grep's basic syntax and as a fixed string: nothing"
        );
        let c = choose("gamma(", false, false, false, on(LOG));
        assert_eq!(c.regex.as_str(), r"gamma\(");
        assert_eq!(
            c.note.unwrap(),
            "not a valid regular expression; tried as grep's basic syntax and as a fixed string: nothing"
        );
        let c = choose("open(", false, false, false, on(LOG));
        assert_eq!(c.regex.as_str(), r"open\(");
        assert!(
            c.note
                .unwrap()
                .starts_with("not a valid regular expression; read as grep's basic syntax")
        );
    }

    #[test]
    fn choice_word_and_case() {
        let c = choose(r"ALPHA\|BETA", false, true, true, on(LOG));
        assert_eq!(c.regex.as_str(), r"(?i)\b(?:ALPHA|BETA)\b");
        assert!(c.regex.is_match("beta"));
        assert!(!c.regex.is_match("alphabet"));
    }

    #[test]
    fn valid_in_no_regular_reading() {
        let c = choose(r"(a\", false, false, false, on("x(a\\y\n"));
        assert_eq!(c.regex.as_str(), r"\(a\\");
        assert_eq!(
            c.note.unwrap(),
            "not a valid regular expression; read as a fixed string"
        );
        let c = choose(r"(a\", false, false, false, on("nothing\n"));
        assert_eq!(c.regex.as_str(), r"\(a\\");
        assert_eq!(
            c.note.unwrap(),
            "not a valid regular expression; tried as a fixed string: nothing"
        );
    }

    #[test]
    fn unclosed_bracket_and_trailing_backslash() {
        // Extended and basic are both invalid: only the fixed string is left.
        let c = choose("[abc", false, false, false, on("x[abc\n"));
        assert_eq!(c.regex.as_str(), r"\[abc");
        let c = choose(r"ab\", false, false, false, on("ab\\\n"));
        assert_eq!(c.regex.as_str(), r"ab\\");
    }

    #[test]
    fn fixed_option_tries_nothing() {
        let mut calls = 0;
        let c = choose("open(", true, false, false, |_| {
            calls += 1;
            false
        });
        assert_eq!((c.regex.as_str(), c.note, calls), (r"open\(", None, 0));
    }

    #[test]
    fn later_candidates_not_tried_after_a_match() {
        let mut calls = 0;
        let c = choose(r"a\|b", false, false, false, |_| {
            calls += 1;
            true
        });
        assert_eq!((c.regex.as_str(), calls), (r"a\|b", 1));
    }

    #[test]
    fn not_reading() {
        let (re, note) = read_not("path)");
        assert!(re.is_match("open(path) failed"));
        assert!(note.unwrap().starts_with(
            "--not path): not a valid regular expression; read as grep's basic syntax"
        ));
        let (_, note) = read_not("a|b");
        assert_eq!(note, None);
        let (re, note) = read_not(r"(a\");
        assert!(re.is_match(r"x(a\"));
        assert!(note.unwrap().ends_with("read as a fixed string"));
    }
}
