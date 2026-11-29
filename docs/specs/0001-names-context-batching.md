# 0001 — Look-up by name, structural context, batching, and a test harness

- Status: implemented (merged 2026-11-29)
- Author: research lead (claude-fable-5-2)
- Date: 2026-11-29

## Problem

`gx` version 0 improves on grep where it has a dedicated command and nowhere else. An agent that has to follow a flow still works the grep way: search for `fn a|fn b` to find definitions, then read line ranges one file at a time, then search again. It makes more calls than with grep and reads as much.

The tool also has no tests and lives in one file, so nobody can change it safely.

## Evidence

`docs/research-log.md`, entry "gx run 1: result", and the logs in `bench/results/gx-run-1/logs/`:

- The agents made 50 tool calls in total against 42 with grep. On one tracing question, 11 calls against 6.
- Tracing questions gained 1.07x; they are 41 % of the baseline's search cost.
- Many searches were alternations of `fn name` patterns whose only purpose was to locate definitions.
- `^` and `$` do not anchor to lines (found while preparing this spec).
- `show` was called repeatedly on different files in a row.
- `gx search` on a single file misses a `#[cfg(test)] mod x;` declared in another file and reports test code as production.

The design principles this spec serves are 1, 2, 3, 4, 5 and 9 in `docs/design/principles.md`.

Benchmark questions that informed this design: L2, T1, T2 and T3 of the pilot set. None of the features below may be evaluated on those questions.

## Fixture

All examples and acceptance tests use this fixture. Create it at `gx/tests/fixtures/mini/` with exactly these four files. Each file ends with a single newline. The SHA-256 of each file is given so that you can check it is byte-exact; line numbers in the expected outputs depend on it.

`Cargo.toml` (`9fa246483b7c319266925a0916be14511ce7a7e0d429e26fd561a8cc11e8d359`)

```toml
[package]
name = "mini"
version = "0.0.0"
edition = "2021"
```

`src/lib.rs` (`c742320772a783a9617ad2ec9fdd4310ea10b28ee9d08e3cde73709eeaa14cde`)

```rust
//! Mini fixture for gx tests.

mod reader;
#[cfg(test)]
mod helpers;

pub use reader::Reader;

pub enum Mode {
    Fast,
    Safe,
}

pub trait Source {
    fn open(&self, path: &str) -> Option<Reader>;

    fn name(&self) -> &str {
        "source"
    }
}

pub struct Disk {
    enabled: bool,
}

impl Source for Disk {
    fn open(&self, path: &str) -> Option<Reader> {
        if !self.enabled {
            return None;
        }
        if path.is_empty() {
            return None;
        }
        match Reader::map(path) {
            Ok(r) => Some(r),
            Err(_) => None,
        }
    }
}

pub fn run(src: &dyn Source, path: &str, mode: Mode) -> i32 {
    let reader = match src.open(path) {
        Some(r) => r,
        None => return 2,
    };
    if reader.is_empty() {
        1
    } else if matches!(mode, Mode::Fast) {
        reader.scan_fast()
    } else {
        reader.scan_safe()
    }
}
```

`src/reader.rs` (`7ae9eda760292fd6b947483cdf1ec22642f9590432c6d1c7c0af57115dfa6c81`)

```rust
pub struct Reader {
    data: Vec<u8>,
}

impl Reader {
    pub fn map(path: &str) -> Result<Reader, String> {
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        Ok(Reader { data })
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn scan_fast(&self) -> i32 {
        for b in &self.data {
            if *b == 0 {
                break;
            }
        }
        0
    }

    pub fn scan_safe(&self) -> i32 {
        self.scan_fast()
    }
}
```

`src/helpers.rs` (`4009fa8f2dfa0f7b73f6a3d68a36b4625d96f44d2eedd6e6ffdfe989a0475d5e`)

```rust
use crate::Reader;

pub fn sample() -> Reader {
    Reader::map("sample.txt").unwrap()
}
```

Every command below is run with the fixture directory as the working directory. Expected outputs are exact, including spacing; each ends with a newline.

## Interface

### A. Arguments: paths, ranges and symbol queries

For `def` and `show`, each positional argument is classified in this order:

1. `<file>:<a>-<b>` or `<file>:<a>`, where `<file>` names an existing file and `<a>`, `<b>` are line numbers: a range in that file.
2. `<a>-<b>` or `<a>` (digits only): a bare range. Valid only for `show`, and only when exactly one path argument is a file; it applies to that file.
3. An argument that names an existing file or directory: a path. Paths restrict where symbol queries look. With no path, the scope is `.`.
4. Anything else: a symbol query.

This keeps the version 0 form `gx show <file> <target>...` working unchanged.

A **symbol query** is one or more segments separated by `::`.

- The last segment must equal the symbol's base name. The base name of an `impl` block is the base name of its type. A base name is the text before any `<`, taken after the last `::`.
- Each earlier segment must equal the base name of an enclosing symbol, in outer-to-inner order, not necessarily adjacent. For an enclosing `impl`, both the type's base name and the trait's base name count.

So `open` matches both `fn open` items, `Disk::open` matches only the one in `impl Source for Disk`, and `Source::open` matches both (the trait's own and the impl's).

Matches are ordered by file path, then by line.

### B. `gx def <query>... [path...]`

For each query, in the order given: a header, then two lines per definition.

```
def <query> — <N> definition(s)
  <file>:<start>-<end>  <symbol path><test tag>
      <signature>
```

- `definition` is singular when N is 1, `definitions` otherwise.
- `<symbol path>` is the same ` > `-joined label `search` prints.
- `<test tag>` is `  (test)` when the symbol is test code, empty otherwise.
- `<signature>` is the item's source from its first byte up to the start of its body (the `{` of a function, struct, enum, trait or impl), with every run of whitespace collapsed to one space and trimmed, clipped to 200 characters. For an item with no body, it is the whole item with the trailing `;` removed.
- When N is 0 the header is `def <query> — 0 definitions · searched <F> Rust files` and nothing follows.

Example: `gx def Reader::map open Mode Disk sample nope`

```
def Reader::map — 1 definition
  src/reader.rs:6-9  impl Reader > fn map
      pub fn map(path: &str) -> Result<Reader, String>
def open — 2 definitions
  src/lib.rs:15-15  trait Source > fn open
      fn open(&self, path: &str) -> Option<Reader>
  src/lib.rs:27-38  impl Source for Disk > fn open
      fn open(&self, path: &str) -> Option<Reader>
def Mode — 1 definition
  src/lib.rs:9-12  enum Mode
      pub enum Mode
def Disk — 2 definitions
  src/lib.rs:22-24  struct Disk
      pub struct Disk
  src/lib.rs:26-39  impl Source for Disk
      impl Source for Disk
def sample — 1 definition
  src/helpers.rs:3-5  fn sample  (test)
      pub fn sample() -> Reader
def nope — 0 definitions · searched 3 Rust files
```

### C. `gx show <target>... [path...]`

Targets are ranges and symbol queries as classified in A, shown in the order given. Each chunk keeps the version 0 format: a header `── <file>:<a>-<b>  <label>`, then one line per source line, the line number right-aligned in 5 columns, two spaces, the source line. The label of a range is `lines <a>-<b>`; the label of a symbol is its symbol path.

A symbol query that matches several symbols:

- If one matched symbol lies inside another matched symbol of the same query, drop the inner one.
- With 1 to 3 matches left, show them all.
- With more than 3, show none and print a candidate list:

```
── <query>: <N> matches, not shown; narrow with Owner::name or a path
  <file>:<start>-<end>  <symbol path><test tag>
  ...
```

A query with no match prints `── <query>: no such symbol · searched <F> Rust files`.

Example: `gx show Reader::map src/lib.rs:46-48 nope`

```
── src/reader.rs:6-9  impl Reader > fn map
    6      pub fn map(path: &str) -> Result<Reader, String> {
    7          let data = std::fs::read(path).map_err(|e| e.to_string())?;
    8          Ok(Reader { data })
    9      }
── src/lib.rs:46-48  lines 46-48
   46      if reader.is_empty() {
   47          1
   48      } else if matches!(mode, Mode::Fast) {
── nope: no such symbol · searched 3 Rust files
```

Example: `gx show open`

```
── src/lib.rs:15-15  trait Source > fn open
   15      fn open(&self, path: &str) -> Option<Reader>;
── src/lib.rs:27-38  impl Source for Disk > fn open
   27      fn open(&self, path: &str) -> Option<Reader> {
   28          if !self.enabled {
   29              return None;
   30          }
   31          if path.is_empty() {
   32              return None;
   33          }
   34          match Reader::map(path) {
   35              Ok(r) => Some(r),
   36              Err(_) => None,
   37          }
   38      }
```

The version 0 forms `gx show src/reader.rs map` and `gx show src/reader.rs 6-9` must give the same output as before.

### D. `gx search ... --why`

With `--why`, each listed hit that lies inside a function is preceded by the lines that say under what conditions it runs. Two kinds of line are added, tagged `cond` and `guard` in the kind column.

**`cond` lines.** Walk up from the hit to the innermost enclosing function item and stop there (never cross a function or closure boundary). On the way:

- for each `if` expression whose consequence or alternative contains the hit (not its condition): the line on which its `if` keyword stands;
- for each `else` clause that contains the hit: the line on which its `else` keyword stands;
- for each `match` expression one of whose arms contains the hit (not its scrutinee): the line on which `match` stands, and the first line of that arm;
- for each `for`, `while` or `loop` whose body contains the hit: its first line.

**`guard` lines.** For each block on that same path, from the function body down to the block that directly contains the hit: every statement that is a direct child of the block, comes before the child that contains the hit, and can leave early. A statement can leave early when it contains

- a `return` expression, or
- a `break` or `continue` that is not inside a loop within that same statement,

in each case not counting anything inside a nested function item or closure. The `?` operator does not count. A guard prints the statement's first line followed by two spaces and `(returns)`, `(breaks)` or `(continues)`, according to the first such expression in source order.

**Layout.** Within a symbol group, hit lines, `cond` lines and `guard` lines are printed in ascending line order, each line once. A line that is a hit keeps its own kind. With `--why`, identical lines are not collapsed. Counts in the header are unchanged: they count hits only. Hits outside any function get no added lines.

Example: `gx search "Reader::map" --why`

```
/Reader::map/ — 2 lines in 2 files [call 2] (in test/example code: 1) · searched 4 files
src/lib.rs
  impl Source for Disk > fn open  [27-38]
       28  guard   if !self.enabled {  (returns)
       31  guard   if path.is_empty() {  (returns)
       34  call    match Reader::map(path) {
src/helpers.rs  (test/example file)
  fn sample  [3-5]
        4  call    Reader::map("sample.txt").unwrap()
```

Example: `gx search "scan_" -k call --why`

```
/scan_/ — 5 lines in 2 files [def 2, call 3] (in test/example code: 0) · searched 4 files
src/lib.rs
  fn run  [41-53]
       42  guard   let reader = match src.open(path) {  (returns)
       46  cond    if reader.is_empty() {
       48  cond    } else if matches!(mode, Mode::Fast) {
       49  call    reader.scan_fast()
       50  cond    } else {
       51  call    reader.scan_safe()
src/reader.rs
  impl Reader > fn scan_safe  [24-26]
       25  call    self.scan_fast()
not listed: 2 def (--all, -k <kind> or drop --no-tests to list)
```

Example: `gx search -w break --why`

```
/break/ — 1 lines in 1 files [ref 1] (in test/example code: 0) · searched 4 files
src/reader.rs
  impl Reader > fn scan_fast  [15-22]
       16  cond    for b in &self.data {
       17  cond    if *b == 0 {
       18  ref     break;
```

Example: `gx search "^        0$" --why` (the tail expression after the loop; the `for` statement contains a `break`, but that `break` is inside the statement's own loop, so it is not a guard)

```
/^        0$/ — 1 lines in 1 files [ref 1] (in test/example code: 0) · searched 4 files
src/reader.rs
  impl Reader > fn scan_fast  [15-22]
       21  ref     0
```

### E. Batching with `+`

A command line may hold several commands separated by a standalone `+` argument. Each segment is run exactly as if it were its own invocation, with its own flags and its own default budget. Before each segment's output comes one line: `=== ` followed by that segment's arguments joined by single spaces. A segment that fails prints `gx: <error>` on standard output in place of its result and the next segment still runs. The exit code is the highest of the segments' exit codes.

A command line without `+` behaves exactly as today, with no `===` line.

Example: `gx def Reader::map + show src/lib.rs:46-48 + bogus + search -w break --why`

```
=== def Reader::map
def Reader::map — 1 definition
  src/reader.rs:6-9  impl Reader > fn map
      pub fn map(path: &str) -> Result<Reader, String>
=== show src/lib.rs:46-48
── src/lib.rs:46-48  lines 46-48
   46      if reader.is_empty() {
   47          1
   48      } else if matches!(mode, Mode::Fast) {
=== bogus
gx: unknown command: bogus
=== search -w break --why
/break/ — 1 lines in 1 files [ref 1] (in test/example code: 0) · searched 4 files
src/reader.rs
  impl Reader > fn scan_fast  [15-22]
       16  cond    for b in &self.data {
       17  cond    if *b == 0 {
       18  ref     break;
```

Exit code of that example: 2. In a batch, the error for an unknown command is the single line shown, without the help text.

### F. Scope on every header

- `search`: append ` · searched <F> files` to the header line, where F is the number of files read as text under the given paths (after ignore rules, skipping binary files). This applies with or without `--why`, including when there are no matches.
- `impls`: append ` · searched <F> Rust files` to the line `<N> impls of <Trait> (...)`.
- `matches`: append ` · searched <F> Rust files` to its first line.

Example: `gx search nothing_here`

```
/nothing_here/ — 0 lines in 0 files [] (in test/example code: 0) · searched 4 files
```

Example: `gx impls Source`

```
trait Source  src/lib.rs:14-20
  required: open
  provided: name
1 impls of Source (1 production, 0 test) · searched 3 Rust files
  src/lib.rs:26-39  impl Source for Disk
      defines: open
      inherits default: name
```

### G. Test files declared elsewhere

Whether a file is test code must not depend on which paths were given. When looking for `#[cfg(test)] mod x;` declarations, scan the Rust files of the whole package that contains each given path: walk up from the path to the nearest directory holding a `Cargo.toml`, or use `.` if there is none.

Example: `gx search sample src/helpers.rs`

```
/sample/ — 2 lines in 1 files [def 1, string 1] (in test/example code: 2) · searched 1 files
src/helpers.rs  (test/example file)
  fn sample  [3-5]
        3  def     pub fn sample() -> Reader {
not listed: 1 string (--all, -k <kind> or drop --no-tests to list)
```

### H. Line anchors

In version 0, `^` and `$` only match at the start and end of a whole file, so `gx search "^pub fn"` finds nothing. Patterns must be matched in multi-line mode: `^` matches at the start of every line and `$` at the end of every line. The header still echoes the pattern as typed.

Example: `gx search "^pub fn"`

```
/^pub fn/ — 2 lines in 2 files [ref 2] (in test/example code: 1) · searched 4 files
src/lib.rs
  fn run  [41-53]
       41  ref     pub fn run(src: &dyn Source, path: &str, mode: Mode) -> i32 {
src/helpers.rs  (test/example file)
  fn sample  [3-5]
        3  ref     pub fn sample() -> Reader {
```

### I. Help

`gx help` describes `def`, the new `show` forms, `--why` and `+`, in the same compact style as today. Keep it under 1,600 bytes.

## Code organisation and tests

1. Split `gx/src/main.rs` into modules, one per command plus shared ones for walking files, symbols and classification, and rendering. No behaviour change comes from the split itself.
2. Add integration tests under `gx/tests/` that run the built binary with the fixture as working directory and compare standard output, byte for byte, with golden files under `gx/tests/golden/`. Setting `GX_BLESS=1` rewrites the golden files.
3. Every example in this spec is a golden test, and its golden file must equal the text given here.
4. Add golden tests for the commands this spec does not change, so that their formats are pinned too: `outline src/lib.rs src/reader.rs`, `matches Mode`, `search "scan_"`, `search "Reader" --all`, `search "Reader" --no-tests`, `show src/reader.rs map`, `show src/reader.rs 6-9`. Generate those golden files from your build and list them in your report so the research lead can review them.
5. Add a test for the candidate list of section C (more than 3 matches), using source you write for that test.

## Acceptance tests

- `cargo fmt --check`, `cargo build --release` and `cargo test` pass in `gx/` with no warning.
- Every example above produces exactly the output shown, run from `gx/tests/fixtures/mini/`.
- The four fixture files have the SHA-256 values given.
- Outside what sections D to H change, version 0 output is unchanged: on any input, `search` without `--why` differs from version 0 only by the ` · searched <F> files` suffix on its header, by the test classification fixed in G, and by the line anchors fixed in H.

## Out of scope

- Resolving types or method receivers. `def` and `show` match names; they do not know which `open` a call site reaches.
- A `callers` or `callees` command, and a skeleton view of a function. They are planned as separate specs.
- Languages other than Rust.
- Changing wording such as `1 lines in 1 files`.
- A persistent index or any cache on disk.
- Any new dependency.

## Open questions

None. If an example in this spec contradicts a rule in this spec, stop and report it; do not pick one.

## Implementation notes

(appended by the implementer)

## Review by the research lead

Accepted and merged on 2026-11-29. Every example of this spec was reproduced byte for byte by a script that does not use the implementer's tests.

The implementer raised 15 points where the spec left a choice. Rulings:

- Points 1 to 10, 13, 14 and 15: accepted as implemented. They become the specified behaviour; the next spec that touches these areas restates them as rules.
- Point 11 (version 0 `show` targets no longer accepted: a label such as `"fn map"`, an owner given as a substring): accepted. Exact base names are the rule; the old forms were accidents of version 0.
- Point 12 (`outline` does not apply the package-wide test detection of section G): a gap in this spec, not in the implementation. To be closed by a later spec.

Two rulings change how the spec should have been written: it contradicted itself on closures (point 2), and it said nothing about one line being both a `cond` and a `guard` (point 1). Both are now recorded here.
