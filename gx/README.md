# gx

Code search shaped for an AI agent instead of a human. Version 0, Rust sources only.

## What gx does that grep does not

- Every line carries its line number, including when reading source (`show`).
- Every match is classified (`def`, `impl`, `call`, `ref`, `use`, `comment`, `string`) and attached to the symbol that contains it, with that symbol's line range.
- Test code is recognised (`#[cfg(test)]`, `#[test]`, `tests/`, `benches/` and `examples/` directories, and files declared by `#[cfg(test)] mod x;`) and listed after production code.
- Identical lines are collapsed (`423,431,439  call  ...`).
- Output respects a byte budget and says what was left out, instead of being cut mid-way.
- Comments and strings are counted but not listed by default.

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
gx impls <Trait> [path...]      the trait's methods, then every impl with what it
                                overrides and what it inherits by default
gx matches <Enum> [path...]     match / if-let / matches! sites on an enum:
                                BREAKS, SILENT or CHECK if a variant is added
gx outline <file>...            symbols of a file with their line ranges
gx show <file> <target>...      numbered source; target = 120-160 | name | Type::name
--budget <bytes>                output budget (default 6000; 12000 for show)
```

## Example

```
$ gx search search_path
/search_path/ — 15 lines in 3 files [def 3, call 10, comment 2] (in test/example code: 1)
crates/core/search.rs
  impl<W: WriteColor> SearchWorker<W> > fn search  [245-269]
      267  call    self.search_path(path)
  ...
  fn search_path  [414-446]
      414  def     fn search_path<M: Matcher, W: WriteColor>(
    423,431,439  call    searcher.search_path(&matcher, path, &mut sink)?;
crates/searcher/src/searcher/mod.rs
  impl Searcher > fn search_path  [658-672]
      658  def     pub fn search_path<P, M, S>(
crates/grep/examples/simplegrep.rs  (test/example file)
  fn search  [32-69]
       58  call    let result = searcher.search_path(
not listed: 2 comment (--all, -k <kind> or drop --no-tests to list)
```

## Known limits

- The analysis is syntactic (tree-sitter), not semantic: gx does not resolve types. It cannot say which implementation of a trait is called at a given site; that takes rust-analyzer.
- `matches` does not see variants imported with `use Enum::*`.
- `impls` compares the last segment of the trait name: two traits with the same name are merged.
- Non-Rust files are searched as plain text (kind `text`).
- No automated tests yet. It has been exercised by hand on the ripgrep sources.
