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

use commands::{callers, def, impls, matches, outline, search, show};
use opts::parse_args;

const HELP: &str = "\
gx — code search for AI agents (Rust sources)

ASK A QUESTION                                    COMMAND
  Who calls a function, and when?                 gx callers <name> [--depth 1-4]
  Where is a name defined, with what signature?   gx def <name>...
  What is the code of a symbol, a range, a file?  gx show <name> | <file>:120-160 | <file>
  Where does a text appear, and as what?          gx search <regex>
  Which types implement a trait?                  gx impls <Trait>
  What breaks if an enum gets a new variant?      gx matches <Enum>
  What is in a file?                              gx outline <file>...
  Several questions in one round trip             gx <cmd> ... + <cmd> ...

  <name> is a function, a type, or Type::function. Every command takes trailing
  paths to narrow where it looks. callers also shows who calls the callers.

READING THE OUTPUT
  Lines are numbered and tagged: def impl call ref use comment string text.
  cond = an enclosing if/else/match/loop line; guard = an earlier statement
  that can return, break or continue. Hits are grouped by file and enclosing
  symbol, test code last. A search with at most 10 hit lines is printed in
  full, with its cond and guard lines. Headers say how many files were
  searched; \"not listed\" and \"budget reached\" lines say what was left out.

OPTIONS
  search   -e <regex> (repeatable)   -i  -w  -F   -k <tags,comma-separated>
           --all   --why   --brief (never expand a small result)
           --no-tests   --tests-only
  --budget <bytes>   output budget (default 6000; show: 12000; def: none)
";

/// The words `run` accepts as the name of a command.
const COMMANDS: &[&str] = &[
    "search", "s", "callers", "def", "impls", "matches", "outline", "show", "help", "-h", "--help",
];

/// Runs one command. In a batch, an unknown command is reported without
/// the help text.
fn run(args: Vec<String>, batch: bool) -> Result<String, String> {
    let o = parse_args(args)?;
    match o.cmd.as_str() {
        "search" | "s" => search::cmd_search(&o),
        "callers" => callers::cmd_callers(&o),
        "def" => def::cmd_def(&o),
        "impls" => impls::cmd_impls(&o),
        "matches" => matches::cmd_matches(&o),
        "outline" => outline::cmd_outline(&o),
        "show" => show::cmd_show(&o),
        "help" | "-h" | "--help" => Ok(HELP.to_string()),
        other if batch => Err(format!("unknown command: {other}")),
        other => Err(format!("unknown command: {other}\n\n{HELP}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.iter().any(|a| a == "+") {
        return match run(args, false) {
            Ok(s) => {
                print!("{s}");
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
            if !COMMANDS.contains(&first.as_str()) {
                seg.insert(0, cmd.clone());
            }
        }
        prev = seg.first().cloned();
        println!("=== {}", seg.join(" "));
        match run(seg, true) {
            Ok(s) => print!("{s}"),
            Err(e) => {
                println!("gx: {e}");
                code = code.max(2);
            }
        }
    }
    ExitCode::from(code)
}
