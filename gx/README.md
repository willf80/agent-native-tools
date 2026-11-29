# gx

Code search shaped for an AI agent instead of a human. Rust sources only.

## What gx does that grep does not

- Every line carries its line number, including when reading source (`show`).
- Every match is classified (`def`, `impl`, `call`, `ref`, `use`, `comment`, `string`) and attached to the symbol that contains it, with that symbol's line range.
- Test code is recognised (`#[cfg(test)]`, `#[test]`, `tests/`, `benches/` and `examples/` directories, and files declared by `#[cfg(test)] mod x;` anywhere in the same package, whatever paths were given) and listed after production code.
- Identical lines are collapsed (`423,431,439  call  ...`).
- Output respects a byte budget and says what was left out, instead of being cut mid-way.
- Comments and strings are counted but not listed by default. A search with at most 10 hit lines is printed in full instead: comments and strings listed, with the `cond` and `guard` lines of `--why` (`--brief` turns this off).
- `search` says which identifiers it matched (`matched identifiers: load 6 · load_all 2`), or, when it matched a single one, which identifiers that start or end with it it did not match (`similar identifiers not matched: load_all 2`).
- `callers` answers "who calls this function, under what conditions, and who calls those callers" in one call.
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
    --brief                     never expand a small result (at most 10 hit lines)
gx callers <name> [path...]     call sites of a function with their cond and guard
                                lines, then who calls the callers
    --depth <1-4>               levels of callers (default 2)
    --no-tests                  count call sites in test code but do not list them,
                                saying at each level how many were left out
gx def <name>... [path...]      each definition: file:range, symbol path, signature
gx impls <Trait> [path...]      the trait's methods, then every impl with what it
                                overrides and what it inherits by default
gx matches <Enum> [path...]     match / if-let / matches! sites on an enum:
                                BREAKS, SILENT or CHECK if a variant is added
gx outline <file>...            symbols of a file with their line ranges
gx show <target>... [path...]   numbered source, targets in the order given
gx show <file>...               whole files (an outline if a file does not fit the budget);
                                with no name, a file can stand next to other targets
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

When `show` has no name to look up, each file argument that no bare range applies to is shown whole, at its place among the targets, as `<file>:1-<last line>` would be: `gx show src/store.rs src/lib.rs:7-10` prints what `gx show src/store.rs:1-45 src/lib.rs:7-10` prints. With a name, files only narrow where it is looked up. A file too long for what remains of the budget is not cut: its outline is printed instead, with how to show a part of it. A `file:range` whose file does not exist, or an argument that contains `/` or ends in `.rs` and names nothing that exists, prints `── <argument>: no such file`.

Each row of `show` is the line number, one space and the line as it is in the file; an empty line prints its number alone.

```
$ gx show src/store.rs:36-43              # in tests/fixtures/flow
── src/store.rs:36-43  lines 36-43
36 pub fn load(store: &mut Store, key: &str) -> usize {
37     if key.is_empty() {
38         log("load: empty key");
39         return 0;
40     }
41     store.keys.push(key.to_string());
42     1
43 }
```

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
matched identifiers: scan_fast 3 · scan_safe 2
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

### Small results, and the identifiers line

```
$ gx search -w load                       # in tests/fixtures/flow
/load/ — 6 lines in 2 files [def 1, call 2, use 1, comment 1, string 1] (in test/example code: 0) · searched 3 files
similar identifiers not matched: load_all 2
src/store.rs
  impl Store > fn load_all  [27-33]
       29  cond    for key in self.keys.clone() {
       30  call    n += load(self, &key);
...
```

When a pattern has at most 10 hit lines (all kinds, test code included), its section is printed as with `--all --why`. `-k`, `--no-tests` and `--tests-only` still decide what is listed; `--all` and `--why` win over `--brief`. The identifiers line is printed whatever the options: for each hit line, the word (a run of `A-Za-z0-9_`) holding the first match on the line counts; two or more words give `matched identifiers:`, a single word gives the words that start or end with it (case-sensitive) and were not matched, with the number of lines they appear on. At most 5 words are printed, then `+<K> more`.

### `callers`

```
$ gx callers load                         # in tests/fixtures/flow
callers of load — 2 call sites in 2 files (in test/example code: 0) · searched 2 Rust files
  defined  src/store.rs:36-43  fn load
similar identifiers not matched: load_all 2
src/lib.rs
  fn refresh  [28-38]
       29  guard   if state.is_busy() {  (returns)
       32  cond    if force {
       34  cond    } else {
       36  call    load(store, "main")
src/store.rs
  impl Store > fn load_all  [27-33]
       29  cond    for key in self.keys.clone() {
       30  call    n += load(self, &key);
level 2 — callers of refresh — 2 call sites
src/lib.rs
  fn tick  [40-47]
       42  call    if refresh(store, state, false) > 0 {
       46  call    refresh(store, state, true)
level 2 — callers of load_all — 1 call site
src/lib.rs
  fn refresh  [28-38]
       33  call    store.load_all()
```

A call site is a line holding a whole-word occurrence of the name (the part after the last `::`) tagged `call`, other than a macro name. Receivers are not resolved: when several functions share the name, the header says so, and a caller whose name is shared is not followed (`level 2 — open is not followed: 3 functions are named open`). Each further level lists who calls the production functions found at the level before, each name once; functions in test code are not followed. Lines where the name is only used as a value are counted (`other uses of <name> that are not calls`). Output stops at the first level-1 group or further-level section that does not fit the budget, and says what was not shown. With `--no-tests`, a level that leaves out call sites in test code ends with `not listed: <n> call site(s) in test code (drop --no-tests to list)`.

### Batching

```
$ gx def Reader::map + show src/lib.rs:46-48 + search -w break --why
=== def Reader::map
...
=== show src/lib.rs:46-48
...
```

Each segment runs as its own invocation, under a `=== <arguments>` line. A segment whose first word is not a command runs with the command word of the segment before it (not its options), and the `===` line shows it: `gx show src/store.rs:36-37 + src/lib.rs:7-10` runs `show` twice. The first segment must name its command, and a later segment must too to look up a name that is also a command (`show`, `def`, …). A failing segment prints `gx: <error>` in its place and the next one still runs; the exit code is the highest of the segments'.

## Example

On the test fixture (`tests/fixtures/mini`):

```
$ gx search scan_
/scan_/ — 5 lines in 2 files [def 2, call 3] (in test/example code: 0) · searched 4 files
matched identifiers: scan_fast 3 · scan_safe 2
src/reader.rs
  impl Reader > fn scan_fast  [15-22]
       15  def     pub fn scan_fast(&self) -> i32 {
  impl Reader > fn scan_safe  [24-26]
       24  def     pub fn scan_safe(&self) -> i32 {
       25  call    self.scan_fast()
src/lib.rs
  fn run  [41-53]
       42  guard   let reader = match src.open(path) {  (returns)
       46  cond    if reader.is_empty() {
       48  cond    } else if matches!(mode, Mode::Fast) {
       49  call    reader.scan_fast()
       50  cond    } else {
       51  call    reader.scan_safe()
```

## Known limits

- The analysis is syntactic (tree-sitter), not semantic: gx does not resolve types. It cannot say which implementation of a trait is called at a given site; that takes rust-analyzer.
- `matches` does not see variants imported with `use Enum::*`. Inside an `impl` of the enum, `Self::Variant` is read as `Enum::Variant`.
- The arguments of a macro are not parsed: inside them, an identifier followed by `( … )` is tagged `call`, which also tags tuple-struct patterns and constructors such as `Some(x)`.
- `callers` matches names: it cannot tell which of several functions with the same name a call reaches, and does not see a function passed as a value being called elsewhere.
- `impls` compares the last segment of the trait name: two traits with the same name are merged.
- Non-Rust files are searched as plain text (kind `text`).
- `def` and `show` match names; they do not know which `open` a call site reaches.
- `--why` reads syntax: a `return` hidden in a macro (`bail!`, `ensure!`) is not seen as a guard.

## Tests

```
cargo test             # golden tests: tests/golden/*.out against the fixtures in tests/fixtures/
GX_BLESS=1 cargo test  # rewrite the golden files from the current build
```
