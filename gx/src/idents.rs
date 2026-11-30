//! Which identifiers a search matched, and which similar ones it did not
//! (spec 0002, section B).

use std::collections::{BTreeMap, BTreeSet};

use crate::par;

/// At most this many words are printed on an identifiers line.
const MAX_WORDS: usize = 5;

/// A word is a maximal run of `A-Z`, `a-z`, `0-9` and `_`.
pub fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The word that the match `s..e` lies entirely inside, if any.
pub fn word_at(src: &str, s: usize, e: usize) -> Option<String> {
    let b = src.as_bytes();
    if s >= e || e > b.len() || !b[s..e].iter().all(|&c| is_word_byte(c)) {
        return None;
    }
    let mut a = s;
    while a > 0 && is_word_byte(b[a - 1]) {
        a -= 1;
    }
    let mut z = e;
    while z < b.len() && is_word_byte(b[z]) {
        z += 1;
    }
    Some(src[a..z].to_string())
}

/// For each word that starts or ends with `w` and is not `w`
/// (case-sensitive), the number of lines on which it appears in the texts
/// that `text` gives for `items` (`None`: not a text). The texts are read
/// on several threads, each dropped once counted (spec 0007, section B).
pub fn similar_words_with<T: Sync>(
    w: &str,
    items: &[T],
    text: impl Fn(&T) -> Option<String> + Sync,
) -> BTreeMap<String, usize> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    if w.is_empty() {
        return counts;
    }
    let per_item = par::map(items, |item| {
        text(item)
            .map(|src| similar_in(w, &src))
            .unwrap_or_default()
    });
    for one in per_item {
        for (word, n) in one {
            *counts.entry(word).or_default() += n;
        }
    }
    counts
}

/// [`similar_words_with`] for texts in memory.
pub fn similar_words<S: AsRef<str> + Sync>(w: &str, srcs: &[S]) -> BTreeMap<String, usize> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    if w.is_empty() {
        return counts;
    }
    for one in par::map(srcs, |src| similar_in(w, src.as_ref())) {
        for (word, n) in one {
            *counts.entry(word).or_default() += n;
        }
    }
    counts
}

/// [`similar_words`] in one text.
fn similar_in(w: &str, src: &str) -> BTreeMap<String, usize> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    if !src.contains(w) {
        return counts;
    }
    for line in src.lines().filter(|l| l.contains(w)) {
        let mut on_line: BTreeSet<&str> = BTreeSet::new();
        let b = line.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if !is_word_byte(b[i]) {
                i += 1;
                continue;
            }
            let start = i;
            while i < b.len() && is_word_byte(b[i]) {
                i += 1;
            }
            let word = &line[start..i];
            if word != w && (word.starts_with(w) || word.ends_with(w)) {
                on_line.insert(word);
            }
        }
        for word in on_line {
            *counts.entry(word.to_string()).or_default() += 1;
        }
    }
    counts
}

/// `<label>: <word> <count> · …`, in descending count then ascending byte
/// order, at most 5 words then ` · +<K> more`; empty when there is no word.
pub fn words_line(label: &str, counts: &BTreeMap<String, usize>) -> String {
    if counts.is_empty() {
        return String::new();
    }
    let mut v: Vec<(&String, &usize)> = counts.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let mut parts: Vec<String> = v
        .iter()
        .take(MAX_WORDS)
        .map(|(w, n)| format!("{w} {n}"))
        .collect();
    if v.len() > MAX_WORDS {
        parts.push(format!("+{} more", v.len() - MAX_WORDS));
    }
    format!("{label}: {}\n", parts.join(" · "))
}

/// The line of section B for hit lines that counted for `matched` (word to
/// number of lines); `similar` gives the similar words of a single word.
pub fn identifiers_line(
    matched: &BTreeMap<String, usize>,
    similar: impl FnOnce(&str) -> BTreeMap<String, usize>,
) -> String {
    match matched.len() {
        0 => String::new(),
        1 => {
            let w = matched.keys().next().expect("one word");
            words_line("similar identifiers not matched", &similar(w))
        }
        _ => words_line("matched identifiers", matched),
    }
}
