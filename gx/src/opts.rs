//! Command-line options.

use std::collections::BTreeSet;

use regex::{Regex, RegexBuilder};

use crate::classify::Kind;

#[derive(Clone)]
pub struct Opts {
    pub cmd: String,
    pub args: Vec<String>,
    pub patterns: Vec<String>,
    pub kinds: Option<BTreeSet<Kind>>,
    pub ignore_case: bool,
    pub word: bool,
    pub fixed: bool,
    pub all: bool,
    pub no_tests: bool,
    pub tests_only: bool,
    pub budget: Option<usize>,
    pub why: bool,
    /// `--brief`: never expand a small result set (spec 0002, section A).
    pub brief: bool,
    /// `--depth`, for `callers`: 1 to 4.
    pub depth: Option<usize>,
}

/// Parses one command's arguments (without the program name).
pub fn parse_args(args: Vec<String>) -> Result<Opts, String> {
    let mut it = args.into_iter();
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
        why: false,
        brief: false,
        depth: None,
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
            "--why" => o.why = true,
            "--brief" => o.brief = true,
            "--depth" => {
                const BAD: &str = "--depth must be between 1 and 4";
                let v = it.next().ok_or(BAD)?;
                let d: usize = v.parse().map_err(|_| BAD)?;
                if !(1..=4).contains(&d) {
                    return Err(BAD.into());
                }
                o.depth = Some(d);
            }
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

pub fn build_regex(p: &str, o: &Opts) -> Result<Regex, String> {
    let mut pat = if o.fixed {
        regex::escape(p)
    } else {
        p.to_string()
    };
    if o.word {
        pat = format!(r"\b(?:{pat})\b");
    }
    if o.ignore_case {
        pat = format!("(?i){pat}");
    }
    // Multi-line mode: `^` and `$` match at every line start and end.
    RegexBuilder::new(&pat)
        .multi_line(true)
        .build()
        .map_err(|e| format!("bad regex: {e}"))
}
