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
//!   5. Structural questions get one call: `def`, `impls`, `matches`,
//!      `outline`, `show`, `search --why`; several commands batch with `+`.

mod classify;
mod commands;
mod files;
mod opts;
mod query;
mod render;
mod symbols;

use std::process::ExitCode;

use commands::{def, impls, matches, outline, search, show};
use opts::parse_args;

const HELP: &str = "\
gx — code search for AI agents (Rust sources)

USAGE
  gx search <regex> [path...]     classified, grouped, budgeted search
      -e <regex>     extra pattern (repeatable; one section per pattern)
      -k <kinds>     keep only these kinds: def,impl,call,ref,use,comment,string,text
      -i  -w  -F     ignore case / whole word / fixed string
      --all          also list comment and string matches (counted only by default)
      --no-tests     count test code but do not list it
      --tests-only   list only test code
      --why          above each hit in a function: enclosing if/else/match/loop
                     lines (cond), earlier return/break/continue statements (guard)
  gx def <name>... [path...]      definitions, with signature; name = fn | Type::fn
  gx impls <Trait> [path...]      trait methods + every impl and what it overrides
  gx matches <Enum> [path...]     match / if-let / matches! sites on an enum, and
                                  whether adding a variant breaks them
  gx outline <file>...            symbols of a file with line ranges
  gx show <target>... [path...]   numbered source; target = file:120-160 | name |
                                  Type::name; `gx show <file> 120-160 name` works too
  gx <cmd> ... + <cmd> ...        several commands in one call, each under === <cmd>
  --budget <bytes>                output budget (default 6000; show: 12000; def: none)
";

/// Runs one command. In a batch, an unknown command is reported without
/// the help text.
fn run(args: Vec<String>, batch: bool) -> Result<String, String> {
    let o = parse_args(args)?;
    match o.cmd.as_str() {
        "search" | "s" => search::cmd_search(&o),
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
    let mut code = 0u8;
    for seg in args.split(|a| a == "+") {
        println!("=== {}", seg.join(" "));
        match run(seg.to_vec(), true) {
            Ok(s) => print!("{s}"),
            Err(e) => {
                println!("gx: {e}");
                code = code.max(2);
            }
        }
    }
    ExitCode::from(code)
}
