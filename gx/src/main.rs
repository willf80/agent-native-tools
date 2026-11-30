//! gx — a code search tool shaped for AI agents (Rust, TypeScript,
//! JavaScript and C# sources).
//!
//! Design goals, each one a thing plain grep/sed makes an agent pay for:
//!   1. Every line carries its line number (no counting from a `sed` range).
//!   2. Every match says what it is (def / impl / call / ref / use / comment /
//!      string) and which symbol it sits in, with that symbol's line range.
//!   3. Test code is recognised (`#[cfg(test)]`, `#[test]`, `tests/` dirs,
//!      and files declared by `#[cfg(test)] mod x;`) and reported apart.
//!   4. Output respects a byte budget and says what was left out, instead of
//!      being cut mid-way.
//!   5. Structural questions get one call: `callers`, `def`, `impls`,
//!      `matches`, `outline`, `show`, `search --why`; several commands batch
//!      with `+`.

mod classify;
mod commands;
mod files;
mod idents;
mod lang;
mod opts;
mod par;
mod query;
mod reading;
mod render;
mod symbols;

use std::process::ExitCode;

use std::io::Write as _;

use std::path::Path;

use commands::{callers, def, impls, list, matches, outline, search, show};
use opts::{is_command, parse_args};

const HELP: &str = "\
gx — search and read code, for AI agents

SEARCH (any text file)                            gx search <regex> [path...]
  <regex> is an extended one: | is \"or\", \\( is a parenthesis. One that is not
  valid, or finds nothing, is tried as grep's basic syntax (\\| is \"or\"), then
  as a fixed string; a \"note:\" line says so.
  -i  -w  -F  -e <regex>     as in grep; -n -r -E -H -I are accepted, do nothing
  -A <n>  -B <n>  -C <n>     lines of context after, before, around each hit
  --include <glob>  --exclude <glob>  --exclude-dir <glob>     (repeatable)
  --not <regex>     drop hits whose line matches (replaces `| grep -v`)
  -v                lines that do not match
  -l                only the files, with their number of hits
  --plain           grep's own output, path:line:text, for pipelines
  -                 as a path: search standard input
  -k <tags>  --all  --why  --brief  --no-tests  --tests-only

READ                                              gx show <file> | <file>:120-160 | <name>
  A first word that is a file, with or without :A-B, means show.
LIST FILES, with line counts                      gx files [path...]

ASK ABOUT CODE (Rust, TypeScript, JavaScript, C#)
  Who calls a function, and when?                 gx callers <name> [--depth 1-4]
  Where is a name defined, with what signature?   gx def <name>...
  Who implements this trait or interface, or extends this class?   gx impls <Type>
  What breaks if an enum gets a new variant?      gx matches <Enum>   (Rust only)
  What is in a file?                              gx outline <file>...

Several commands in one call: gx <cmd> ... + <cmd> ...
<name> is a function, a type, or Type::function (Type.function is read the same).
Paths after a command narrow it.

OUTPUT
  Lines are numbered and tagged: def impl call ref use comment string text,
  ctx (context), cond (enclosing if/else/match/loop), guard (earlier return,
  break or continue). Hits are grouped by file and enclosing symbol. A search
  with at most 10 hit lines is printed in full. Headers say how many files were
  searched; \"not listed\" and \"budget reached\" lines say what was left out.
  A \"note:\" line says that a pattern or a path was not read as typed.
  --budget <bytes>   default 6000; show: 12000; def and --plain: none
  Finding nothing is not an error: exit status is 0. Usage errors exit with 2.
";

/// Whether `word` is an existing file, or `<existing file>:<A>-<B>`
/// (spec 0006, section H).
fn is_file_word(word: &str) -> bool {
    if Path::new(word).is_file() {
        return true;
    }
    let Some((file, r)) = word.rsplit_once(':') else {
        return false;
    };
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    matches!(r.split_once('-'), Some((a, b)) if digits(a) && digits(b)) && Path::new(file).is_file()
}

/// A command whose first word is not a command and is a file, or a file
/// with a line range, is `show` (spec 0006, section H).
fn show_if_file(args: &mut Vec<String>) {
    if let Some(first) = args.first() {
        if !is_command(first) && is_file_word(first) {
            args.insert(0, "show".into());
        }
    }
}

/// What one command printed: standard output, standard error, and whether
/// it failed (spec 0005, section B: none of the paths named exists).
type Run = (String, String, bool);

/// Runs one command. In a batch, an unknown command is reported without the
/// help text.
fn run(args: Vec<String>, batch: bool) -> Result<Run, String> {
    let o = parse_args(args).map_err(|e| {
        if !batch && e.starts_with("unknown command") {
            format!("{e}\n\n{HELP}")
        } else {
            e
        }
    })?;
    let (out, failed) = match o.cmd.as_str() {
        "search" | "s" => {
            let r = search::cmd_search(&o)?;
            return Ok((r.out, r.err, r.failed));
        }
        "callers" => callers::cmd_callers(&o)?,
        "def" => (def::cmd_def(&o)?, false),
        "impls" => impls::cmd_impls(&o)?,
        "matches" => matches::cmd_matches(&o)?,
        "outline" => (outline::cmd_outline(&o)?, false),
        "show" => (show::cmd_show(&o)?, false),
        "files" => list::cmd_files(&o)?,
        "help" | "-h" | "--help" => (HELP.to_string(), false),
        other => unreachable!("parse_args accepts only commands, not {other}"),
    };
    Ok((out, String::new(), failed))
}

/// Writes `s` to standard output. When standard output is closed (`gx … |
/// head -1`), gx stops quietly with exit status 0 (spec 0004, section K).
fn emit(s: &str) {
    let mut w = std::io::stdout().lock();
    if let Err(e) = w.write_all(s.as_bytes()).and_then(|_| w.flush()) {
        if e.kind() == std::io::ErrorKind::BrokenPipe {
            std::process::exit(0);
        }
        eprintln!("gx: cannot write the output: {e}");
        std::process::exit(2);
    }
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if !args.iter().any(|a| a == "+") {
        show_if_file(&mut args);
        return match run(args, false) {
            Ok((s, err, failed)) => {
                emit(&s);
                eprint!("{err}");
                if failed {
                    ExitCode::from(2)
                } else {
                    ExitCode::SUCCESS
                }
            }
            Err(e) => {
                eprintln!("gx: {e}");
                ExitCode::from(2)
            }
        };
    }
    // A batch: segments separated by a standalone `+`, each run as its own
    // invocation; errors go to standard output and the next segment runs.
    // A segment whose first word is not a command runs with the command
    // word of the segment before it (spec 0003, section C). A segment
    // whose first word is `gx` and whose second word is a command is read
    // without its first word (spec 0005, section D). A segment whose first
    // word is a file, with or without a line range, is `show` (spec 0006,
    // section H), whatever the segment before.
    let mut code = 0u8;
    let mut prev: Option<String> = None;
    for seg in args.split(|a| a == "+") {
        let mut seg = seg.to_vec();
        if seg.len() >= 2 && seg[0] == "gx" && is_command(&seg[1]) {
            seg.remove(0);
        }
        show_if_file(&mut seg);
        if let (Some(first), Some(cmd)) = (seg.first(), &prev) {
            if !is_command(first) {
                seg.insert(0, cmd.clone());
            }
        }
        prev = seg.first().cloned();
        emit(&format!("=== {}\n", seg.join(" ")));
        match run(seg, true) {
            Ok((s, err, failed)) => {
                emit(&s);
                eprint!("{err}");
                if failed {
                    code = code.max(2);
                }
            }
            Err(e) => {
                emit(&format!("gx: {e}\n"));
                code = code.max(2);
            }
        }
    }
    ExitCode::from(code)
}
