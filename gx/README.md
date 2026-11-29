# gx

Code search shaped for an AI agent instead of a human. Rust sources only.

## What gx does that grep does not

- Every line carries its line number, including when reading source (`show`).
- Every match is classified (`def`, `impl`, `call`, `ref`, `use`, `comment`, `string`) and attached to the symbol that contains it, with that symbol's line range.
- Test code is recognised (`#[cfg(test)]`, `#[test]`, `tests/`, `benches/` and `examples/` directories, and files declared by `#[cfg(test)] mod x;` anywhere in the same package, whatever paths were given) and listed after production code.
- Identical lines are collapsed (`423,431,439  call  ...`).
- Output respects a byte budget and says what was left out, instead of being cut mid-way.
- Comments and strings are counted but not listed by default.
- Code is addressed by name: `gx def Reader::map` and `gx show Reader::map` find the symbol in any file.
- `search --why` shows the conditions under which each hit runs: the enclosing `if` / `else` / `match` arm / loop lines (`cond`) and the earlier statements that can leave early (`guard`).
- `search`, `impls` and `matches` headers, and `def` / `show` names that match nothing, state how many files were searched (`· searched 4 files`), so that "nothing found" can be cited.
- Several commands run in one call, separated by `+`.

## Build

```
cargo build --release
```

Dependencies: `tree-sitter`, `tree-sitter-rust`, `ignore`, `regex`. A C compiler is required for tree-sitter.

## Commands

```
gx search <regex> [path...]     classified, grouped, budgeted search
    -e <regex>                  extra pattern (one section per pattern)
    -k def,call,...             keep only these kinds
    -i  -w  -F                  ignore case / whole word / fixed string
    --all                       also list comment and string matches
    --no-tests | --tests-only   leave out or isolate test code
    --why                       add cond and guard lines above each hit in a function
gx def <name>... [path...]      each definition: file:range, symbol path, signature
gx impls <Trait> [path...]      the trait's methods, then every impl with what it
                                overrides and what it inherits by default
gx matches <Enum> [path...]     match / if-let / matches! sites on an enum:
                                BREAKS, SILENT or CHECK if a variant is added
gx outline <file>...            symbols of a file with their line ranges
gx show <target>... [path...]   numbered source, targets in the order given
--budget <bytes>                output budget (default 6000; 12000 for show; def has none)
```

Patterns are matched in multi-line mode: `^` and `$` anchor to lines.

### Targets of `def` and `show`

Each argument is, in this order:

1. `file:120-160` or `file:120` (an existing file): a line range in that file.
2. `120-160` or `120`: a line range, `show` only, when exactly one argument is a file. So `gx show src/reader.rs 6-9` works as in version 0.
3. An existing file or directory: a path. Paths restrict where names are looked up; the default is `.`.
4. Anything else: a name. `map` matches every symbol named `map`; `Reader::map` only those inside a symbol named `Reader`. Earlier segments match enclosing symbols, outer to inner, not necessarily adjacent; an `impl` answers to its type and to its trait, so `Source::open` matches the trait's `open` and every impl's.

`show` shows up to 3 matches of a name, leaving out a match nested in another; with more it lists the candidates instead. A name that matches nothing says how many Rust files were searched.

```
$ gx def Reader::map open
def Reader::map — 1 definition
  src/reader.rs:6-9  impl Reader > fn map
      pub fn map(path: &str) -> Result<Reader, String>
def open — 2 definitions
  src/lib.rs:15-15  trait Source > fn open
      fn open(&self, path: &str) -> Option<Reader>
  src/lib.rs:27-38  impl Source for Disk > fn open
      fn open(&self, path: &str) -> Option<Reader>
```

### `search --why`

```
$ gx search "scan_" -k call --why
/scan_/ — 5 lines in 2 files [def 2, call 3] (in test/example code: 0) · searched 4 files
src/lib.rs
  fn run  [41-53]
       42  guard   let reader = match src.open(path) {  (returns)
       46  cond    if reader.is_empty() {
       48  cond    } else if matches!(mode, Mode::Fast) {
       49  call    reader.scan_fast()
       50  cond    } else {
       51  call    reader.scan_safe()
...
```

`cond` lines are the enclosing `if`, `else`, `match` (with the arm's first line) and `for` / `while` / `loop` up to the enclosing function or closure. `guard` lines are earlier statements of each enclosing block that contain a `return`, or a `break` / `continue` not inside their own loop (`?` does not count), tagged `(returns)`, `(breaks)` or `(continues)`. With `--why` identical lines are not collapsed.

### Batching

```
$ gx def Reader::map + show src/lib.rs:46-48 + search -w break --why
=== def Reader::map
...
=== show src/lib.rs:46-48
...
```

Each segment runs as its own invocation, under a `=== <arguments>` line. A failing segment prints `gx: <error>` in its place and the next one still runs; the exit code is the highest of the segments'.

## Example

On the test fixture (`tests/fixtures/mini`):

```
$ gx search scan_
/scan_/ — 5 lines in 2 files [def 2, call 3] (in test/example code: 0) · searched 4 files
src/reader.rs
  impl Reader > fn scan_fast  [15-22]
       15  def     pub fn scan_fast(&self) -> i32 {
  impl Reader > fn scan_safe  [24-26]
       24  def     pub fn scan_safe(&self) -> i32 {
       25  call    self.scan_fast()
src/lib.rs
  fn run  [41-53]
       49  call    reader.scan_fast()
       51  call    reader.scan_safe()
```

## Known limits

- The analysis is syntactic (tree-sitter), not semantic: gx does not resolve types. It cannot say which implementation of a trait is called at a given site; that takes rust-analyzer.
- `matches` does not see variants imported with `use Enum::*`.
- `impls` compares the last segment of the trait name: two traits with the same name are merged.
- Non-Rust files are searched as plain text (kind `text`).
- `def` and `show` match names; they do not know which `open` a call site reaches.
- `--why` reads syntax: a `return` hidden in a macro (`bail!`, `ensure!`) is not seen as a guard.

## Tests

```
cargo test             # golden tests: tests/golden/*.out against the fixture in tests/fixtures/mini
GX_BLESS=1 cargo test  # rewrite the golden files from the current build
```
