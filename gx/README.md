# gx

Code search shaped for an AI agent instead of a human. `search`, `show` and `files` work on any text file; the structural commands (`callers`, `def`, `impls`, `outline`) and the tags of `search` read Rust, TypeScript, JavaScript and C# (see [Languages](#languages)); `matches` reads Rust only.

## What gx does that grep does not

- Every line carries its line number, including when reading source (`show`).
- Every match is classified (`def`, `impl`, `call`, `ref`, `use`, `comment`, `string`) and attached to the symbol that contains it, with that symbol's line range.
- Test code is recognised (`#[cfg(test)]`, `#[test]`, `tests/`, `benches/` and `examples/` directories, and files declared by `#[cfg(test)] mod x;` anywhere in the same package, whatever paths were given; for the other languages, see [Languages](#languages)) and listed after production code.
- Identical lines are collapsed (`423,431,439  call  ...`).
- Output respects a byte budget and says what was left out, instead of being cut mid-way.
- Comments and strings are counted but not listed by default. A search with at most 10 hit lines is printed in full instead: comments and strings listed, with the `cond` and `guard` lines of `--why` (`--brief` turns this off).
- `search` says which identifiers it matched (`matched identifiers: load 6 · load_all 2`), or, when it matched a single one, which identifiers that start or end with it it did not match (`similar identifiers not matched: load_all 2`).
- `callers` answers "who calls this function, under what conditions, and who calls those callers" in one call.
- Code is addressed by name: `gx def Reader::map` and `gx show Reader::map` find the symbol in any file; `Reader.map` is read the same.
- `search --why` shows the conditions under which each hit runs: the enclosing `if` / `else` / `match` arm / `switch` case / loop / `catch` lines (`cond`) and the earlier statements that can leave early (`guard`).
- `search`, `impls` and `matches` headers, and `def` / `show` names that match nothing, state how many files were searched (`· searched 4 files`), so that "nothing found" can be cited.
- Several commands run in one call, separated by `+`.
- What was typed is never misread in silence: a pattern that is not valid, or finds nothing, is tried as grep's basic syntax and as a fixed string, and a path that does not exist is named, each in a `note:` line.

## Build

```
cargo build --release
```

Dependencies: `tree-sitter`, `tree-sitter-rust`, `tree-sitter-typescript`, `tree-sitter-c-sharp`, `ignore`, `regex`. A C compiler is required for tree-sitter.

## Commands

```
gx search <regex> [path...]     classified, grouped, budgeted search
    -e <regex>                  extra pattern (one section per pattern); with -e, an
                                argument before the first -e that is not an existing
                                file or directory is a pattern too
    -k def,call,...             keep only these kinds
    -i  -w  -F                  ignore case / whole word / fixed string
    -n  -r  -R  -E  -H  -I      accepted and do nothing: gx already does what they ask
    -A <n>  -B <n>  -C <n>      lines of context after / before / around each hit (tag ctx)
    --include <glob>            only files matching one of these globs (repeatable)
    --exclude <glob>            no file matching one of these globs (repeatable)
    --exclude-dir <glob>        do not enter a directory matching one of these globs (repeatable)
    --not <regex>               drop hit lines that match (repeatable); replaces `| grep -v`
    -v                          the lines that do not match
    -l  (or -c)                 only the files, with their number of hit lines
    --plain                     grep's own output: path:line:text, for pipelines
    -                           as the only path: search standard input, shown as (stdin)
    --width <n>                 cut row texts at n characters (default 240; 0: no limit)
    --all                       also list comment and string matches
    --no-tests | --tests-only   leave out or isolate test code
    --why                       add cond and guard lines above each hit in a function
    --brief                     never expand a small result (at most 10 hit lines)
gx files [path...]              the files search would consider, with their line counts
gx callers <name> [path...]     call sites of a function with their cond and guard
                                lines, then who calls the callers
    --depth <1-4>               levels of callers (default 2)
    --no-tests                  count call sites in test code but do not list them,
                                saying at each level how many were left out
    --width <n>                 as for search
gx def <name>... [path...]      each definition: file:range, symbol path, signature
gx impls <Type> [path...]       the trait's, interface's or class's methods, then every
                                impl, implementer or subclass with what it overrides and
                                what it inherits by default
gx matches <Enum> [path...]     match / if-let / matches! sites on an enum:
                                BREAKS, SILENT or CHECK if a variant is added
gx outline <file>...            symbols of a Rust, TypeScript, JavaScript or C# file
                                with their line ranges
gx outline <file>:<A>-<B>       only the symbols of which at least one line is in A to B
gx show <target>... [path...]   numbered source, targets in the order given
gx show <file>...               whole files (an outline if a file does not fit the budget);
                                with no name, a file can stand next to other targets
gx <file> | gx <file>:<A>-<B>   the same as gx show <file> / gx show <file>:<A>-<B>
--budget <bytes>                output budget (default 6000; 12000 for show; def and
                                --plain have none)
--include / --exclude /         also for files, callers, def, impls, matches, and show
  --exclude-dir                 with a name
```

### Options

Each command takes a fixed set of options. Any other argument that begins with `-` (other than `-` alone, and other than arguments after a bare `--`) is an error: `gx: unknown option <arg> for <command> (see gx help)` on standard error, exit status 2. So is an option that needs a value and has none (`gx: option <opt> needs a value`). A bare `--` ends the options: what follows is a pattern, a name or a path even if it begins with `-`.

Short options without a value can be grouped (`-rniE`); an option with a value can end the group, its value attached or as the next argument (`-rnA2`, `-A2`, `-A 2`). Long options take their value after `=` or as the next argument (`--include=*.ts`, `--include '*.ts'`). `-A` and `-B` win over `-C`.

| Command | Options |
|---|---|
| `search` | all of those listed above for it, and `--budget` |
| `callers` | `--depth --no-tests --width --budget --include --exclude --exclude-dir` |
| `def` | `--include --exclude --exclude-dir` |
| `impls`, `matches`, `show`, `files` | `--budget --include --exclude --exclude-dir` |
| `outline` | `--budget` |
| `help` | none |

Exit status: 0 whenever the command ran, whether or not it found anything; 2 for a usage error, and for `search`, `files`, `callers`, `impls` and `matches` when none of the paths named exists (in a `+` batch, such a segment counts as an error for the exit status, its output is printed as usual). When standard output is closed early (`gx search x | head -1`), gx stops quietly with status 0.

Files are read, matched and parsed on several threads: `GX_THREADS=<n>` sets how many, else as many as the system reports available; at most 16 either way. `GX_THREADS=1` starts no thread; a value that is not a whole number above 0, written in digits, is ignored. The output is the same for every number of threads.

### Which files

A glob without `/` is matched against the file's name, a glob with `/` against its path relative to the working directory. `*` and `?` do not match `/`; `**` matches across directories; `[...]`, `[!...]` and `{a,b}` are supported. A file is considered if it matches at least one `--include` (when any is given) and no `--exclude`, on top of the ignore rules (`.gitignore`, hidden files). A directory whose name (or, for a glob with `/`, whose path relative to the working directory) matches an `--exclude-dir` glob is not entered; this holds for a directory named on the command line too, except `.` and `..`. The `searched <F> files` of a header counts the files left after these filters.

A path named on the command line of `search`, `files`, `callers`, `impls` or `matches` that does not exist gets a line `note: no such file or directory: <path>` right after the header line (the first line, for `files`), in the order typed; the other paths are searched as usual. With `--plain` the note goes to standard error, as `gx: note: …`.

### How a pattern is read

A pattern is first read as an extended regular expression (the `regex` crate's syntax: `|` is "or", `\(` is a parenthesis). Each pattern, the first one and each `-e`, is read on its own, in this order of candidates:

1. extended, if it is valid;
2. grep's basic syntax, if it is valid, and the extended reading is not valid or the pattern contains `\|`. `\|`, `\(`, `\)`, `\{`, `\}`, `\+` and `\?` are operators, and `|`, `(`, `)`, `{`, `}`, `+` and `?` plain characters; a `*` at the start, or right after `\(` or `\|`, is a plain `*`; bracket expressions are copied unchanged;
3. a fixed string, if the extended reading is not valid or the pattern contains one of `\ ^ $ + ( ) [ ] { }`.

The first candidate that matches at least one line of the searched files is used (before `-v`, `--not`, `-k`, `--no-tests`, `--tests-only` and the budget); if none does, the first one is used and the answer is empty. A `note:` line right after the header says which reading was used when it is not the first, which were tried when none matched, or that `\|` was read as a plain bar. The header shows the pattern as typed. A pattern is never a usage error. With `-F` the pattern is a fixed string and nothing is tried.

```
$ gx search 'alpha\|beta'                     # in tests/fixtures/reading
/alpha\|beta/ — 2 lines in 1 files [text 2] (in test/example code: 0) · searched 3 files
note: nothing matches with \| as a plain bar; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)
matched identifiers: alpha 1 · beta 1
log.txt
  (top level)
        5  text    alpha
        6  text    beta
```

The pattern of `--not` is read as extended if that is valid, else as basic if that is valid, else as a fixed string, and a note says so when it is not read as extended. With `--plain`, notes go to standard error, each as `gx: note: …`.

### Context, `--not`, `-v`, `-l`, `--plain`

```
$ gx search getUser -C 1 --include '*.ts'          # in tests/fixtures/text
/getUser/ — 2 lines in 1 files [def 2] (in test/example code: 0) · searched 1 files
matched identifiers: getUser 1 · getUserLegacy 1
app.ts
  class UserService > method getUser  [2-4]
        1  ctx     export class UserService {
        2  def     getUser(id: number) {
        3  ctx     return this.http.get(id);
  class UserService > method getUserLegacy  [6-6]
        5  ctx
        6  def     getUserLegacy(id: number) { return null; }
        7  ctx     }
```

- Context lines are rows tagged `ctx`, in the group of the hit they belong to, in line order, each line once; a line listed as a hit keeps its own tag, and `cond` and `guard` lines win over `ctx`. With context, rows are not collapsed. Context does not leave the file but may leave the symbol. Header counts count hits only.
- `--not <regex>` drops hit lines that match it before anything is counted; the header then ends with `· <d> lines dropped by --not`.
- A file's lines are what its newlines end: a final newline does not begin one more line, for any pattern, the empty one included.
- `-v` lists the lines that match no pattern, all tagged `text` in the group `(top level)`, with no `cond`, `guard` or identifiers line; the header shows ` -v` after the pattern.
- `-l` prints, after the header and identifiers line, one line per file with hits: `path  (<hit lines>)`.
- `--plain` prints `path:line:text` for a hit and `path-line-text` for a context line, with `--` between blocks that are not adjacent when context was asked for; no header, no tags, no width limit, no default budget (with `--budget`, the count of lines not shown goes to standard error). It cannot be combined with `-k`, `--all`, `--why`, `--brief` or `-l`. With several `-e` patterns, a line is printed if any of them matches.

### Long lines

In the rows of `search` and `callers`, a line longer than 240 characters is cut at 240 and followed by ` …(+<n> chars)`. `--width <n>` sets another limit, `--width 0` removes it.

### `gx files`

```
$ gx files                                          # in tests/fixtures/text
3 files, 17 lines
      7  app.ts
      4  conf/settings.json
      6  notes.md
```

A file that is not text is listed with `-` for its line count.

### `gx outline <file>:<A>-<B>`

```
$ gx outline shapes.rs:4-8                          # in tests/fixtures/reading
shapes.rs  (11 lines; items that touch lines 4-8)
      5-5     struct Square
      7-11    impl Shape for Square
      8-10      fn area
```

Patterns are matched in multi-line mode: `^` and `$` anchor to lines.

### Targets of `def` and `show`

Each argument is, in this order:

1. `file:120-160` or `file:120` (an existing file): a line range in that file.
2. `120-160` or `120`: a line range, `show` only, when exactly one argument is a file. So `gx show src/reader.rs 6-9` works as in version 0.
3. An existing file or directory: a path. Paths restrict where names are looked up; the default is `.`.
4. Anything else: a name. `map` matches every symbol named `map`; `Reader::map` only those inside a symbol named `Reader`. `Reader.map` is the same query: segments are separated by `::` or `.`. Earlier segments match enclosing symbols, outer to inner, not necessarily adjacent; an `impl` answers to its type and to its trait, so `Source::open` matches the trait's `open` and every impl's.

`show` shows up to 3 matches of a name, leaving out a match nested in another; with more it lists the candidates instead. A name that matches nothing says how many files were searched, and of which language (`· searched 4 C# files`; `code` when they are of several languages).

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

`cond` lines are the enclosing `if`, `else`, `match` (with the arm's first line) and `for` / `while` / `loop` up to the enclosing function or closure. `guard` lines are earlier statements of each enclosing block that contain a `return`, or a `break` / `continue` not inside their own loop (`?` does not count), tagged `(returns)`, `(breaks)` or `(continues)`. With `--why` identical lines are not collapsed. For TypeScript, JavaScript and C#, see [Languages](#languages).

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

A call site is a line holding a whole-word occurrence of the name (the part after the last `::` or `.`) tagged `call`, other than a macro name. Receivers are not resolved: when several functions share the name, the header says so, and a caller whose name is shared is not followed (`level 2 — open is not followed: 3 functions are named open`). Each further level lists who calls the production functions found at the level before, each name once; functions in test code are not followed. Lines where the name is only used as a value are counted (`other uses of <name> that are not calls`). Output stops at the first level-1 group or further-level section that does not fit the budget, and says what was not shown. With `--no-tests`, a level that leaves out call sites in test code ends with `not listed: <n> call site(s) in test code (drop --no-tests to list)`.

### Batching

```
$ gx def Reader::map + show src/lib.rs:46-48 + search -w break --why
=== def Reader::map
...
=== show src/lib.rs:46-48
...
```

Each segment runs as its own invocation, under a `=== <arguments>` line. A segment that starts with `gx` followed by a command is read without the `gx` (`gx show f.rs:1-9 + gx def Square`). A segment whose first word is not a command and is an existing file, or `<existing file>:<A>-<B>`, is `show`, whatever the segment before, as is a command whose first word is such a file (`gx src/lib.rs:7-10`). Another segment whose first word is not a command runs with the command word of the segment before it (not its options), and the `===` line shows it: `gx def load + show src/store.rs:36-37 + load_all` runs `show load_all`. Otherwise the first segment must name its command, and a later segment must too to look up a name that is also a command (`show`, `def`, …). A failing segment prints `gx: <error>` in its place and the next one still runs; the exit code is the highest of the segments'.

## Languages

| Language | Extensions | Grammar |
|---|---|---|
| Rust | `.rs` | `tree-sitter-rust` |
| TypeScript | `.ts` `.mts` `.cts`, `.tsx` | `tree-sitter-typescript` (TypeScript, TSX) |
| JavaScript | `.js` `.mjs` `.cjs`, `.jsx` | the TypeScript grammars |
| C# | `.cs` | `tree-sitter-c-sharp` |

`def`, `show <name>`, `callers` and `impls` look in the files of all of them; `outline` and `search` read each file by its language. A file with syntax errors is still read, as the grammar gives it. Messages say which files were read: `searched 4 C# files`, `searched 6 code files` when they are of several languages.

**Symbols.** TypeScript and JavaScript: classes, interfaces, enums, type aliases, namespaces (`class X`, `interface X`, `enum X`, `type X`, `namespace X`), functions (`function f`), methods (`method m`, `get m`, `set m`, `constructor`, which has the name of its class), class fields whose value is a function (`method m`), and top-level variables (`function f` when the value is a function, else `const x` / `let x` / `var x`). A symbol begins at its first decorator or at its `export` keyword; a variable alone in its declaration takes the declaration's lines. C#: classes, structs, records, interfaces, enums, delegates, methods, local functions, constructors, destructors, operators, properties, events and indexers, attributes included; namespaces are not symbols. The signature of `def` starts after decorators and attributes.

```
$ gx outline dotnet/Shapes/Circle.cs                # in tests/fixtures/langs
dotnet/Shapes/Circle.cs  (31 lines)
      5-9     enum Kind
     11-26    class Circle
     15-18      constructor
     20-20      property Diameter
     22-25      method Area
     28-31    record Square
     30-30      method Area
```

**Tags.** As for Rust: `comment`, `string` (not inside a template substitution or an interpolation), `use` (`import`, `export … from`, `using`), `def` (the name of a symbol, of an enum member, of a field or an interface property), `call` (the function of a call, the class of `new`, a decorator `@X()`), `impl` (a type in `extends` / `implements` / a C# base list), `ref` for anything else, local variables and parameters included. A C# attribute is a `ref`; `require(...)` is a `ref`.

**Test code.** For every language, a file under `tests`, `benches` or `examples`. TypeScript and JavaScript: a file named `*.spec.*` or `*.test.*`, or under `test`, `__tests__` or `e2e`. C#: a file under a directory named `test` (any case) or ending with `Tests` or `.Test`, and a symbol with an attribute `Fact`, `Theory`, `Test`, `TestMethod`, `TestCase`, `TestClass` or `TestFixture` (namespace and `Attribute` suffix dropped), with everything in it.

**Conditions and guards.** `cond` rows: `if` and `else` (with the line of the `if`), each `case` of a `switch` (with the line of `switch`), each arm of a C# `switch` expression, `for` / `for … of` / `foreach` / `while` / `do` loops and `catch` blocks. `guard` rows: earlier statements of a block that contain a `return`, a `throw`, a `break` outside any loop and `switch`, or a `continue` outside any loop. The walk stops at the nearest function, method, arrow function, lambda or accessor, and its rows are kept whether or not a named function encloses it.

**`callers`** follows the functions above; `gx callers Circle` lists the `new Circle(…)` sites and names the constructor. **`impls <Name>`** lists each interface, class, struct or record named `<Name>` (`required:` its methods without a body, `provided:` those with one, constructors left out), then each type whose heritage names it, with `defines:` (its methods that are among the subject's) and `inherits default:`.

```
$ gx impls IShape dotnet                            # in tests/fixtures/langs
interface IShape  dotnet/Shapes/IShape.cs:3-11
  required: Area
  provided: Describe
2 impls of IShape (2 production, 0 test) · searched 4 C# files
  dotnet/Shapes/Circle.cs:11-26  class Circle
      defines: Area
      inherits default: Describe
  dotnet/Shapes/Circle.cs:28-31  record Square
      defines: Area
      inherits default: Describe
```

Not read for these languages: `matches`; enum members, fields and interface properties as symbols (they are tagged `def` by `search`, not found by `def`); `describe` / `it` blocks as symbols; Angular templates; `module.exports.f = function`.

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
- `impls` compares the last segment of the trait name: two traits with the same name are merged. For the other languages a listed type is compared by its last identifier (`ns.Base<T>` is `Base`), and only what a declaration lists counts: a class that extends an implementer is not listed.
- Files of other languages are searched as plain text (kind `text`); `outline` on them says `no outline: structure is read from Rust, TypeScript, JavaScript and C# files only`.
- `-v` puts all of a file's lines in one group, and the first group of a search is always printed whole: `-v` on one long file prints all of its non-matching lines whatever the budget.
- `def` and `show` match names; they do not know which `open` a call site reaches.
- Back-references (`\1`) are not supported by the `regex` crate: such a pattern is read as a fixed string, and the note says so.
- `--why` reads syntax: a `return` hidden in a macro (`bail!`, `ensure!`) is not seen as a guard.

## Tests

```
cargo test             # golden tests: tests/golden/*.out against the fixtures in tests/fixtures/
GX_BLESS=1 cargo test  # rewrite the golden files from the current build
```
