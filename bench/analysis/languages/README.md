# Structure for other languages, tried before built

Behind [spec 0006](../../../docs/specs/0006-languages.md). These scripts read no benchmark question, so the Rust implementer may read them.

| File | What it is |
|---|---|
| `proto.py` | A Python port of what `gx` does for Rust (symbols, tags, conditions and guards; the output of `outline`, `def`, `show <name>`, `search`, `callers`, `impls`), with everything that depends on the language in a table. Tables for Rust (enough for the fixtures), TypeScript and JavaScript, and C# |
| `scale.py <dir>...` | Reads every TypeScript, JavaScript and C# file under the directories with those tables |
| `compare.py <gx> outline\|tags\|names …` | Compares a `gx` binary with the prototype: the outline of every file, the header of searches drawn at random, and `def`, `callers`, `impls` on names drawn at random |

It needs the Python packages `tree-sitter` 0.27, `tree-sitter-rust` 0.24.2, `tree-sitter-typescript` 0.23.2 and `tree-sitter-c-sharp` 0.24.0, the versions of the Rust crates.

## What it was used for

**Checking the port.** With its Rust table, `proto.py` prints the same output as `gx` (build of spec 0005), byte for byte, for 36 of 39 commands on the fixtures `mini`, `flow` and `many`: `outline`, `def`, `show`, `search` (with the small-answer rule and the identifier lines) and `callers` (with its second level). The three that differ are left out of the port on purpose: calls inside macro arguments, `impls` for Rust, and the message for a name that is not found.

**Settling the tables on real code.** angular (`packages/`, commit `63fa515`) and jellyfin (commit `ce2884c`): 7,808 files read, 68,376 symbols, 3,669 test files, no failure, 14 s.

| Symbols | TypeScript | JavaScript | C# |
|---|---|---|---|
| classes | 12,677 | 3,461 | 2,015 |
| methods | 12,258 | 1,583 | 8,710 |
| functions | 8,391 | 2,087 | 35 (local) |
| properties | | | 5,837 |
| constructors | 2,444 | 105 | 1,089 |
| interfaces | 2,160 | | 212 |

**Writing the examples.** Every example of spec 0006 is this program's output on the fixture `gx/tests/fixtures/langs/`.

**Checking the implementation** (build of spec 0006, from the directory that holds both repositories):

| Command | Result |
|---|---|
| `compare.py <gx> outline angular/packages jellyfin` | 7,808 files identical, 0 differ |
| `compare.py <gx> tags 400 angular/packages jellyfin` | 400 headers identical, 0 differ |
| `compare.py <gx> names 60 angular/packages/router` | def 60, callers 60, impls 60 identical |
| `compare.py <gx> names 60 jellyfin/Jellyfin.Api` | def 60, callers 60, impls 60 identical |
| `compare.py <gx> names 40 angular/packages/core` | def 40, callers 40, impls 40 identical |

After the review the prototype was brought in line with three rulings (the last identifier of a qualified base type, long lists in `impls`, a subject that is not found), so it is no longer the exact program that printed the spec's examples; it still prints them.
