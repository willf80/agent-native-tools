//! gx — a code search tool shaped for AI agents (Rust sources, v0).
//!
//! Design goals, each one a thing plain grep/sed makes an agent pay for:
//!   1. Every line carries its line number (no counting from a `sed` range).
//!   2. Every match says what it is (def / impl / call / ref / use / comment /
//!      string) and which symbol it sits in, with that symbol's line range.
//!   3. Test code is recognised (`#[cfg(test)]`, `#[test]`, `tests/` dirs,
//!      and files declared by `#[cfg(test)] mod x;`) and reported apart.
//!   4. Output respects a byte budget and says what was left out, instead of
//!      being cut mid-way.
//!   5. Structural questions get one call: `impls`, `matches`, `outline`,
//!      `show`.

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
  gx impls <Trait> [path...]      trait methods + every impl and what it overrides
  gx matches <Enum> [path...]     match / if-let / matches! sites on an enum, and
                                  whether adding a variant breaks them
  gx outline <file>...            symbols of a file with line ranges
  gx show <file> <target>...      numbered source; target = 120-160 | name | Type::name
  (all)  --budget <bytes>         output budget (default 6000; show: 12000)
";

fn main() -> ExitCode {
    let o = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("gx: {e}");
            return ExitCode::from(2);
        }
    };
    let res = match o.cmd.as_str() {
        "search" | "s" => search::cmd_search(&o),
        "def" => def::cmd_def(&o),
        "impls" => impls::cmd_impls(&o),
        "matches" => matches::cmd_matches(&o),
        "outline" => outline::cmd_outline(&o),
        "show" => show::cmd_show(&o),
        "help" | "-h" | "--help" => Ok(HELP.to_string()),
        other => Err(format!("unknown command: {other}\n\n{HELP}")),
    };
    match res {
        Ok(s) => {
            print!("{s}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("gx: {e}");
            ExitCode::from(2)
        }
    }
}
