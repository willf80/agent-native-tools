//! gx — a code search tool shaped for AI agents (Rust sources).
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
mod opts;
mod query;
mod render;
mod symbols;

use std::process::ExitCode;

use std::io::Write as _;

use commands::{callers, def, impls, list, matches, outline, search, show};
use opts::{is_command, parse_args};

const HELP: &str = "\
gx — search and read code, for AI agents

SEARCH (any text file)                            gx search <regex> [path...]
  -i  -w  -F  -e <regex>     as in grep; -n -r -E -H are accepted and do nothing
  -A <n>  -B <n>  -C <n>     lines of context after, before, around each hit
  --include <glob>  --exclude <glob>     which files to look in (repeatable)
  --not <regex>     drop hits whose line matches (replaces `| grep -v`)
  -v                lines that do not match
  -l                only the files, with their number of hits
  --plain           grep's own output, path:line:text, for pipelines
  -                 as a path: search standard input
  -k <tags>  --all  --why  --brief  --no-tests  --tests-only

READ                                              gx show <file> | <file>:120-160 | <name>
LIST FILES, with line counts                      gx files [path...]

ASK ABOUT RUST CODE
  Who calls a function, and when?                 gx callers <name> [--depth 1-4]
  Where is a name defined, with what signature?   gx def <name>...
  Which types implement a trait?                  gx impls <Trait>
  What breaks if an enum gets a new variant?      gx matches <Enum>
  What is in a file?                              gx outline <file>...

Several commands in one call: gx <cmd> ... + <cmd> ...
<name> is a function, a type, or Type::function. Paths after a command narrow it.

OUTPUT
  Lines are numbered and tagged: def impl call ref use comment string text,
  ctx (context), cond (enclosing if/else/match/loop), guard (earlier return,
  break or continue). Hits are grouped by file and enclosing symbol. A search
  with at most 10 hit lines is printed in full. Headers say how many files were
  searched; \"not listed\" and \"budget reached\" lines say what was left out.
  --budget <bytes>   default 6000; show: 12000; def and --plain: none
  Finding nothing is not an error: exit status is 0. Usage errors exit with 2.
";

/// Runs one command: its standard output and what goes to standard error.
/// In a batch, an unknown command is reported without the help text.
fn run(args: Vec<String>, batch: bool) -> Result<(String, String), String> {
    let o = parse_args(args).map_err(|e| {
        if !batch && e.starts_with("unknown command") {
            format!("{e}\n\n{HELP}")
        } else {
            e
        }
    })?;
    let out = match o.cmd.as_str() {
        "search" | "s" => return search::cmd_search(&o),
        "callers" => callers::cmd_callers(&o),
        "def" => def::cmd_def(&o),
        "impls" => impls::cmd_impls(&o),
        "matches" => matches::cmd_matches(&o),
        "outline" => outline::cmd_outline(&o),
        "show" => show::cmd_show(&o),
        "files" => list::cmd_files(&o),
        "help" | "-h" | "--help" => Ok(HELP.to_string()),
        other => unreachable!("parse_args accepts only commands, not {other}"),
    }?;
    Ok((out, String::new()))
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.iter().any(|a| a == "+") {
        return match run(args, false) {
            Ok((s, err)) => {
                emit(&s);
                eprint!("{err}");
                ExitCode::SUCCESS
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
    // word of the segment before it (spec 0003, section C).
    let mut code = 0u8;
    let mut prev: Option<String> = None;
    for seg in args.split(|a| a == "+") {
        let mut seg = seg.to_vec();
        if let (Some(first), Some(cmd)) = (seg.first(), &prev) {
            if !is_command(first) {
                seg.insert(0, cmd.clone());
            }
        }
        prev = seg.first().cloned();
        emit(&format!("=== {}\n", seg.join(" ")));
        match run(seg, true) {
            Ok((s, err)) => {
                emit(&s);
                eprint!("{err}");
            }
            Err(e) => {
                emit(&format!("gx: {e}\n"));
                code = code.max(2);
            }
        }
    }
    ExitCode::from(code)
}
