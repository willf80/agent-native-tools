//! Command-line options (spec 0004, sections A and B).
//!
//! This is the one place that knows which options each command takes. An
//! argument that begins with `-`, is not `-` alone, comes before any `--`
//! and is not an option of its command is an error.

use std::collections::BTreeSet;

use regex::Regex;

use crate::classify::Kind;
use crate::files::Filter;
use crate::reading::read_not;

#[derive(Clone)]
pub struct Opts {
    pub cmd: String,
    pub args: Vec<String>,
    pub patterns: Vec<String>,
    /// With `-e`: the number of arguments of `args` typed before the first
    /// `-e` (spec 0005, section C).
    pub before_first_e: Option<usize>,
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
    /// `-A <n>` (or `-C <n>`): lines of context after each hit.
    pub after: Option<usize>,
    /// `-B <n>` (or `-C <n>`): lines of context before each hit.
    pub before: Option<usize>,
    /// `--include` and `--exclude` (spec 0004, section C).
    pub filter: Filter,
    /// `--not <regex>`: hit lines matching one of these are dropped.
    pub not: Vec<Regex>,
    /// The notes of the `--not` patterns not read as typed (spec 0005,
    /// section A), without `note: `.
    pub not_notes: Vec<String>,
    /// `-v`: lines that do not match.
    pub invert: bool,
    /// `-l` / `-c`: only the files, with their number of hits.
    pub files_only: bool,
    /// `--plain`: grep's own output.
    pub plain: bool,
    /// `--width <n>`: where long row texts are cut; 0 for no limit.
    pub width: Option<usize>,
}

/// Whether an option is a flag or takes a value.
#[derive(Clone, Copy, PartialEq)]
enum Arity {
    Flag,
    Value,
}

/// Every option, by the name it is written with, and its arity.
const OPTIONS: &[(&str, Arity)] = &[
    ("-e", Arity::Value),
    ("-k", Arity::Value),
    ("--kind", Arity::Value),
    ("-i", Arity::Flag),
    ("-w", Arity::Flag),
    ("-F", Arity::Flag),
    ("-n", Arity::Flag),
    ("-r", Arity::Flag),
    ("-R", Arity::Flag),
    ("-E", Arity::Flag),
    ("-H", Arity::Flag),
    ("-I", Arity::Flag),
    ("-v", Arity::Flag),
    ("-l", Arity::Flag),
    ("-c", Arity::Flag),
    ("-A", Arity::Value),
    ("-B", Arity::Value),
    ("-C", Arity::Value),
    ("--all", Arity::Flag),
    ("--why", Arity::Flag),
    ("--brief", Arity::Flag),
    ("--no-tests", Arity::Flag),
    ("--tests-only", Arity::Flag),
    ("--budget", Arity::Value),
    ("--depth", Arity::Value),
    ("--include", Arity::Value),
    ("--exclude", Arity::Value),
    ("--exclude-dir", Arity::Value),
    ("--not", Arity::Value),
    ("--plain", Arity::Flag),
    ("--width", Arity::Value),
];

const SEARCH: &[&str] = &[
    "-e",
    "-k",
    "--kind",
    "-i",
    "-w",
    "-F",
    "-n",
    "-r",
    "-R",
    "-E",
    "-H",
    "-I",
    "-v",
    "-l",
    "-c",
    "-A",
    "-B",
    "-C",
    "--all",
    "--why",
    "--brief",
    "--no-tests",
    "--tests-only",
    "--budget",
    "--include",
    "--exclude",
    "--exclude-dir",
    "--not",
    "--plain",
    "--width",
];
const CALLERS: &[&str] = &[
    "--depth",
    "--no-tests",
    "--budget",
    "--width",
    "--include",
    "--exclude",
    "--exclude-dir",
];
const DEF: &[&str] = &["--include", "--exclude", "--exclude-dir"];
const WALKING: &[&str] = &["--budget", "--include", "--exclude", "--exclude-dir"];
const OUTLINE: &[&str] = &["--budget"];

/// The command words, each with its name in messages and its options.
const COMMANDS: &[(&str, &str, &[&str])] = &[
    ("search", "search", SEARCH),
    ("s", "search", SEARCH),
    ("callers", "callers", CALLERS),
    ("def", "def", DEF),
    ("impls", "impls", WALKING),
    ("matches", "matches", WALKING),
    ("outline", "outline", OUTLINE),
    ("show", "show", WALKING),
    ("files", "files", WALKING),
    ("help", "help", &[]),
    ("-h", "help", &[]),
    ("--help", "help", &[]),
];

/// Whether `word` names a command.
pub fn is_command(word: &str) -> bool {
    COMMANDS.iter().any(|(w, _, _)| *w == word)
}

fn arity(opt: &str) -> Option<Arity> {
    OPTIONS.iter().find(|(n, _)| *n == opt).map(|(_, a)| *a)
}

fn number(opt: &str, v: &str) -> Result<usize, String> {
    v.parse()
        .map_err(|_| format!("option {opt} needs a number, not {v}"))
}

/// Parses one command's arguments (without the program name). The first
/// word must be a command (see [`is_command`]); with no word, `help`.
pub fn parse_args(args: Vec<String>) -> Result<Opts, String> {
    let mut it = args.into_iter();
    let cmd = it.next().unwrap_or_else(|| "help".into());
    let (name, allowed) = COMMANDS
        .iter()
        .find(|(w, _, _)| *w == cmd)
        .map(|(_, n, a)| (*n, *a))
        .ok_or_else(|| format!("unknown command: {cmd}"))?;
    let unknown = |a: &str| format!("unknown option {a} for {name} (see gx help)");
    let takes = |opt: &str| allowed.contains(&opt);

    // Each option with its value, in the order given.
    let mut given: Vec<(String, Option<String>)> = Vec::new();
    let mut args: Vec<String> = Vec::new();
    let mut before_first_e: Option<usize> = None;
    let mut rest = false;
    while let Some(a) = it.next() {
        if rest || a == "-" || !a.starts_with('-') {
            args.push(a);
            continue;
        }
        if a == "--" {
            rest = true;
            continue;
        }
        if a.starts_with("--") {
            let (opt, inline) = match a.split_once('=') {
                Some((o, v)) => (o.to_string(), Some(v.to_string())),
                None => (a.clone(), None),
            };
            if !takes(&opt) {
                return Err(unknown(&a));
            }
            match arity(&opt) {
                Some(Arity::Flag) if inline.is_none() => given.push((opt, None)),
                Some(Arity::Value) => {
                    let v = match inline {
                        Some(v) => v,
                        None => it
                            .next()
                            .ok_or_else(|| format!("option {opt} needs a value"))?,
                    };
                    given.push((opt, Some(v)));
                }
                _ => return Err(unknown(&a)),
            }
            continue;
        }
        // Short options, possibly grouped: `-rniE`, `-rnA2`, `-A 2`.
        let letters: Vec<char> = a[1..].chars().collect();
        let mut group: Vec<(String, Option<String>)> = Vec::new();
        let mut i = 0;
        while i < letters.len() {
            let opt = format!("-{}", letters[i]);
            if !takes(&opt) {
                return Err(unknown(&a));
            }
            match arity(&opt) {
                Some(Arity::Flag) => group.push((opt, None)),
                Some(Arity::Value) => {
                    let attached: String = letters[i + 1..].iter().collect();
                    let v = if attached.is_empty() {
                        it.next()
                            .ok_or_else(|| format!("option {opt} needs a value"))?
                    } else {
                        attached
                    };
                    if opt == "-e" && before_first_e.is_none() {
                        before_first_e = Some(args.len());
                    }
                    group.push((opt, Some(v)));
                    break;
                }
                None => return Err(unknown(&a)),
            }
            i += 1;
        }
        given.extend(group);
    }

    let mut o = Opts {
        cmd,
        args,
        patterns: vec![],
        before_first_e,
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
        after: None,
        before: None,
        filter: Filter::default(),
        not: vec![],
        not_notes: vec![],
        invert: false,
        files_only: false,
        plain: false,
        width: None,
    };
    let (mut a_opt, mut b_opt, mut c_opt) = (None, None, None);
    let (mut include, mut exclude, mut exclude_dir) = (Vec::new(), Vec::new(), Vec::new());
    for (opt, v) in given {
        let v = v.unwrap_or_default();
        match opt.as_str() {
            "-e" => o.patterns.push(v),
            "-k" | "--kind" => {
                let mut set = BTreeSet::new();
                for k in v.split(',') {
                    set.insert(Kind::parse(k.trim()).ok_or(format!("unknown kind: {k}"))?);
                }
                o.kinds = Some(set);
            }
            "-i" => o.ignore_case = true,
            "-w" => o.word = true,
            "-F" => o.fixed = true,
            // What gx already does (spec 0004, section B).
            "-n" | "-r" | "-R" | "-E" | "-H" | "-I" => {}
            "-v" => o.invert = true,
            "-l" | "-c" => o.files_only = true,
            "-A" => a_opt = Some(number(&opt, &v)?),
            "-B" => b_opt = Some(number(&opt, &v)?),
            "-C" => c_opt = Some(number(&opt, &v)?),
            "--all" => o.all = true,
            "--why" => o.why = true,
            "--brief" => o.brief = true,
            "--depth" => {
                const BAD: &str = "--depth must be between 1 and 4";
                let d: usize = v.parse().map_err(|_| BAD)?;
                if !(1..=4).contains(&d) {
                    return Err(BAD.into());
                }
                o.depth = Some(d);
            }
            "--no-tests" => o.no_tests = true,
            "--tests-only" => o.tests_only = true,
            "--budget" => o.budget = Some(v.parse().map_err(|_| format!("bad budget: {v}"))?),
            "--include" => include.push(v),
            "--exclude" => exclude.push(v),
            "--exclude-dir" => exclude_dir.push(v),
            "--not" => {
                let (re, note) = read_not(&v);
                o.not.push(re);
                o.not_notes.extend(note);
            }
            "--plain" => o.plain = true,
            "--width" => o.width = Some(number(&opt, &v)?),
            _ => unreachable!("every option of the table is handled"),
        }
    }
    // `-A` and `-B` win over `-C`, whatever their order.
    o.after = a_opt.or(c_opt);
    o.before = b_opt.or(c_opt);
    o.filter = Filter::new(&include, &exclude, &exclude_dir)?;
    if o.plain {
        for (set, opt) in [
            (o.kinds.is_some(), "-k"),
            (o.all, "--all"),
            (o.why, "--why"),
            (o.brief, "--brief"),
            (o.files_only, "-l"),
        ] {
            if set {
                return Err(format!("--plain cannot be combined with {opt}"));
            }
        }
    }
    Ok(o)
}
