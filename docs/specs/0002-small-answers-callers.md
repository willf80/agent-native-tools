# 0002 — Small answers in full, `callers`, and help by question

- Status: implemented
- Author: research lead (claude-fable-5-2)
- Date: 2026-11-29

## Problem

Spec 0001 gave `gx` the means to answer structural questions, and agents did not use them. They kept the habit they have with grep: search, then read line ranges. Anything that needs an option the agent has never seen (`--why`, `--all`) or a command it has no reason to think of stays unused, and the agent pays for extra round trips or, worse, leaves a step out of its answer. This spec moves what was optional into the default where the result is small enough to afford it, adds the one command the tracing questions lacked, fixes two wrong answers the tool gives, and rewrites the help so that it starts from the question an agent has.

## Evidence

[`bench/results/heldout-helix-1/`](../../bench/results/heldout-helix-1/) and the log entry "Held-out run 1: the missing answers, and the direction after it".

- `--why` was used by none of twelve subjects, `def` and `show` by name by two. `search` was used by eleven, `+` batching by ten.
- Six `gx` answers were graded partial. What they lacked:
  - a comment that `search` had counted but not listed (`not listed: 1 comment`), so the answer could not say where it was;
  - in two answers, identifiers that share the searched name as a prefix and are a different thing; the subject had searched the exact name and never saw them;
  - in two answers, a function in the middle of a call chain, or the loop that calls a handler;
  - in one, the code that consumes a channel, which the subject said it had not read.
- One subject ran `gx show <file>` to read a whole file and got a usage error, which cost it a call.
- Found while preparing this spec, by running the tool: a call written inside a macro's arguments, such as `assert_eq!(tick(x), 2)`, is tagged `ref`, not `call`; and `gx matches <Enum>` does not see a `match` whose arms are written `Self::Variant`, so it can report "0 break" where a site would break.

Sections A, B, D and G are design bets informed by those observations; C, E and F correct behaviour that is wrong today.

Questions that informed this design, and may therefore not be used to evaluate it: the pilot set on ripgrep and all twelve questions of held-out set 1 on helix.

## Fixture

A second fixture, `gx/tests/fixtures/flow/`, with three files. Each ends with a single newline. Create them exactly; the acceptance tests check their SHA-256.

`Cargo.toml` (`92d699f63b162e16a7f8d00526b49ff76e78389bc61e3b75bf861e24576bd25e`):

```toml
[package]
name = "flow"
version = "0.0.0"
edition = "2021"
```

`src/lib.rs` (`fa25664b915bdc70dae009ee6dcb666975a56fed50f2c3f4dc95e8b9da710b5c`):

```rust
//! Flow fixture for gx tests: call chains, namesakes, small result sets.

pub mod store;

use store::{load, Backend, Store};

pub enum State {
    Idle,
    Busy,
}

impl State {
    pub fn is_busy(&self) -> bool {
        match self {
            Self::Idle => false,
            Self::Busy => true,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            State::Idle => "idle",
            _ => "other",
        }
    }
}

pub fn refresh(store: &mut Store, state: &State, force: bool) -> usize {
    if state.is_busy() {
        return 0;
    }
    if force {
        store.load_all()
    } else {
        // load is cheap when the cache is warm
        load(store, "main")
    }
}

pub fn tick(store: &mut Store, state: &State) -> usize {
    for _ in 0..2 {
        if refresh(store, state, false) > 0 {
            break;
        }
    }
    refresh(store, state, true)
}

pub fn sizes(store: &Store) -> Vec<usize> {
    store.keys.iter().map(parse).collect()
}

fn parse(key: &String) -> usize {
    key.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_loads() {
        let mut s = Store::open("x");
        assert_eq!(tick(&mut s, &State::Idle), 2);
    }
}
```

`src/store.rs` (`fdfcf14178e0ba020d35b6abe20e921afd8ee4cd46512a5496cd2e90fbc155be`):

```rust
pub struct Store {
    pub keys: Vec<String>,
}

pub trait Backend {
    fn open(path: &str) -> Self;
}

impl Backend for Store {
    fn open(path: &str) -> Self {
        log("open");
        Store {
            keys: vec![path.to_string()],
        }
    }
}

pub struct Null;

impl Backend for Null {
    fn open(_path: &str) -> Self {
        Null
    }
}

impl Store {
    pub fn load_all(&mut self) -> usize {
        let mut n = 0;
        for key in self.keys.clone() {
            n += load(self, &key);
        }
        n
    }
}

pub fn load(store: &mut Store, key: &str) -> usize {
    if key.is_empty() {
        log("load: empty key");
        return 0;
    }
    store.keys.push(key.to_string());
    1
}

fn log(_msg: &str) {}
```

Unless stated otherwise, every example below is run from `gx/tests/fixtures/flow/`.

## Interface

### A. A small result set is printed in full

In `gx search`, let N be the number of hit lines of a pattern, as given in its header (all kinds, test code included). When N is at most 10, that pattern's section is rendered as if `--all` and `--why` had been given. With `-e`, each pattern is judged on its own N.

- `--brief` turns this off: the section is rendered as it is today.
- `--all` and `--why` keep their meaning for any N, and win over `--brief`.
- `-k`, `--no-tests` and `--tests-only` are unaffected: they still decide what is listed. With `-k`, only the `--why` half of the rule has an effect.
- Everything spec 0001 says of `--why` output holds here too, including that identical lines are not collapsed.

Example: `gx search -w load` (N = 6; the second line is section B)

```
/load/ — 6 lines in 2 files [def 1, call 2, use 1, comment 1, string 1] (in test/example code: 0) · searched 3 files
similar identifiers not matched: load_all 2
src/store.rs
  impl Store > fn load_all  [27-33]
       29  cond    for key in self.keys.clone() {
       30  call    n += load(self, &key);
  fn load  [36-43]
       36  def     pub fn load(store: &mut Store, key: &str) -> usize {
       37  cond    if key.is_empty() {
       38  string  log("load: empty key");
src/lib.rs
  (top level)
        5  use     use store::{load, Backend, Store};
  fn refresh  [28-38]
       29  guard   if state.is_busy() {  (returns)
       32  cond    if force {
       34  cond    } else {
       35  comment // load is cheap when the cache is warm
       36  call    load(store, "main")
```

Example: `gx search -w load --brief`

```
/load/ — 6 lines in 2 files [def 1, call 2, use 1, comment 1, string 1] (in test/example code: 0) · searched 3 files
similar identifiers not matched: load_all 2
src/store.rs
  impl Store > fn load_all  [27-33]
       30  call    n += load(self, &key);
  fn load  [36-43]
       36  def     pub fn load(store: &mut Store, key: &str) -> usize {
src/lib.rs
  (top level)
        5  use     use store::{load, Backend, Store};
  fn refresh  [28-38]
       36  call    load(store, "main")
not listed: 1 comment, 1 string (--all, -k <kind> or drop --no-tests to list)
```

Example: `gx search store` (N = 12, so nothing changes)

```
/store/ — 12 lines in 2 files [def 1, ref 10, use 1] (in test/example code: 0) · searched 3 files
src/lib.rs
  mod store  [3-3]
        3  def     pub mod store;
  (top level)
        5  use     use store::{load, Backend, Store};
  fn refresh  [28-38]
       28  ref     pub fn refresh(store: &mut Store, state: &State, force: bool) -> usize {
       33  ref     store.load_all()
       36  ref     load(store, "main")
  fn tick  [40-47]
       40  ref     pub fn tick(store: &mut Store, state: &State) -> usize {
       42  ref     if refresh(store, state, false) > 0 {
       46  ref     refresh(store, state, true)
  fn sizes  [49-51]
       49  ref     pub fn sizes(store: &Store) -> Vec<usize> {
       50  ref     store.keys.iter().map(parse).collect()
src/store.rs
  fn load  [36-43]
       36  ref     pub fn load(store: &mut Store, key: &str) -> usize {
       41  ref     store.keys.push(key.to_string());
```

### B. Which identifiers were matched, and which were not

A word is a maximal run of the characters `A-Z`, `a-z`, `0-9` and `_` in the text of a file.

In `gx search`, for each hit line take the first match on the line. If that match lies entirely inside one word, the line counts for that word; otherwise the line counts for nothing. Lines of every kind count, listed or not.

- **Two or more distinct words.** Print, directly after the header line: `matched identifiers: ` followed by the words with their line counts, as `<word> <count>`, joined by ` · `, in descending count and then ascending byte order of the word. At most 5 words are printed; if there are more, append ` · +<K> more`, K being the number of words left out.
- **Exactly one distinct word W.** Look, in the files searched, for words that start with W or end with W and are not W (case-sensitive). If there is at least one, print directly after the header line: `similar identifiers not matched: ` followed by those words in the same format and order, with the same limit. A word's count here is the number of lines, in the files searched, on which it appears.
- **No word at all**, or one word with no similar word: no line.

The line is printed whatever the options, `--brief` included. Like the header line it is always printed, and its bytes are part of the output so far when the budget is tested.

Example: `gx search load` (N = 9, so section A applies too)

```
/load/ — 9 lines in 2 files [def 3, call 3, use 1, comment 1, string 1] (in test/example code: 1) · searched 3 files
matched identifiers: load 6 · load_all 2 · tick_loads 1
src/lib.rs
  (top level)
        5  use     use store::{load, Backend, Store};
  fn refresh  [28-38]
       29  guard   if state.is_busy() {  (returns)
       32  cond    if force {
       33  call    store.load_all()
       34  cond    } else {
       35  comment // load is cheap when the cache is warm
       36  call    load(store, "main")
src/store.rs
  impl Store > fn load_all  [27-33]
       27  def     pub fn load_all(&mut self) -> usize {
       29  cond    for key in self.keys.clone() {
       30  call    n += load(self, &key);
  fn load  [36-43]
       36  def     pub fn load(store: &mut Store, key: &str) -> usize {
       37  cond    if key.is_empty() {
       38  string  log("load: empty key");
src/lib.rs  (test code)
  mod tests > fn tick_loads  [62-65]
       62  def     fn tick_loads() {
```

`gx search store` above has one word, `store`, and no similar word (`Store` differs by case), hence no line.

### C. Calls inside macro arguments

The arguments of a macro invocation are not parsed as expressions. Inside the token tree of a `macro_invocation` (at any depth, but not inside a `macro_definition`), an identifier whose next sibling token is a parenthesised group `( … )` is classified `call`. Other identifiers there keep their present classification. The name of the macro itself (`assert_eq` in `assert_eq!(…)`) stays `call`, as today.

This is a guess from shape: it also tags tuple-struct patterns and constructors such as `Some(x)`, which outside macros are tagged `call` only in expression position.

Example: `gx search -w tick` (line 64 is tagged `ref` today)

```
/tick/ — 2 lines in 1 files [def 1, call 1] (in test/example code: 1) · searched 3 files
similar identifiers not matched: tick_loads 1
src/lib.rs
  fn tick  [40-47]
       40  def     pub fn tick(store: &mut Store, state: &State) -> usize {
src/lib.rs  (test code)
  mod tests > fn tick_loads  [62-65]
       64  call    assert_eq!(tick(&mut s, &State::Idle), 2);
```

### D. `gx callers <name> [path...]`

Who calls a function, under what conditions, and who calls those callers.

**Query.** One query, `name` or `Owner::name`, read as in `gx def`. Remaining arguments are paths that narrow the Rust files considered, for definitions and call sites alike. Options: `--depth <1-4>` (default 2), `--no-tests`, `--budget <bytes>` (default 6000). Any other depth is an error: `gx: --depth must be between 1 and 4`, exit 2.

**Call site.** A line on which a whole-word occurrence of `name` (the part after the last `::` of the query) is classified `call`, section C included, and is not the name of a macro in a macro invocation. Receivers and paths are not resolved: `Owner` plays no part in finding call sites.

**Header.** `callers of <query> — <n> call site(s) in <f> file(s) (in test/example code: <t>) · searched <F> Rust files`, with `call site` and `file` in the singular when the number is 1, plural otherwise (0 included). F is the number of Rust files considered.

**Definitions.** Then one line per function (`function_item` or `function_signature_item`) that the query names, as `gx def` would find it: two spaces, `defined`, two spaces, `<file>:<first>-<last>`, two spaces, the symbol path. At most 5, then `  … and <K> more`. If the query names no function: `  no function named <query> is defined in the searched files`.

Let D be the number of functions in the files considered whose name is `name`, whatever their owner. If D is 2 or more, add: `  <D> functions are named <name>: receivers are not resolved, a call site may reach any of them`.

**Similar identifiers.** Then the `similar identifiers not matched:` line of section B, computed for the word `name`, if there is one.

**Level 1.** The call sites, grouped and laid out exactly as `gx search -w <name> -k call --why` lays out its groups (file line, symbol line, `cond`, `guard` and `call` rows), production code before test code, then by path, then by line. With `--no-tests`, call sites in test code are not listed, and after the groups comes `not listed: <n> call site(s) in test code (drop --no-tests to list)`.

**Other uses.** If some lines hold a whole-word occurrence of `name` classified `ref` and no occurrence classified `call`, print after level 1: `other uses of <name> that are not calls: <n> (gx search -w <name> -k ref)`. A function passed as a value is called by someone else; this line says the list above may not be the whole story.

**Further levels.** For each level L from 2 to the depth: take, in the order they were printed, the innermost enclosing function of every call site listed at level L−1 that lies in production code. Skip a function whose name has already been followed; the queried `name` counts as followed from the start. For each remaining function, named `g`:

- if exactly one function in the files considered is named `g`: find the call sites of `g` as above and print `level <L> — callers of <g> — <n> call site(s)`, or `level <L> — callers of <g> — no call site found`, followed by the groups in the level 1 layout without `cond` and `guard` rows;
- otherwise print `level <L> — <g> is not followed: <D> functions are named <g>`, and its call sites are not looked for.

Either way `g` now counts as followed, and a `level` line with its groups is called that function's section. Call sites in test code are listed at every level (unless `--no-tests`) but functions in test code are never followed. A level with no function prints nothing.

**Budget.** The header, the definition lines, the similar-identifiers line, the first group of level 1, and the `not listed` and `other uses` lines are always printed. Each further group of level 1 is appended if the output so far plus that group is at most the budget; at the first group that is not, it and the rest of level 1 are left out, the command prints `budget reached, <n> call site(s) not shown: <file> (<n>), …` in the format of `search`, then `  narrow with a path, --no-tests, or raise --budget`, and stops. Otherwise each function's section of a further level (its `level` line and its groups) is appended whole under the same test; at the first that does not fit, the command prints `budget reached, level <L> not shown for: ` followed by the names of the functions of that level not yet printed, in order, comma-separated, at most 5, then `, +<K> more`; then `  raise --budget, or run gx callers on one of them`; and stops.

Example: `gx callers load`

```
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

Example: `gx callers load --depth 3` (`refresh` reappears as the caller of `load_all`, already followed, so level 3 has `tick` only)

```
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
level 3 — callers of tick — 1 call site
src/lib.rs  (test code)
  mod tests > fn tick_loads  [62-65]
       64  call    assert_eq!(tick(&mut s, &State::Idle), 2);
```

Example: `gx callers load --budget 540` (level 1 is 500 bytes; the first section of level 2 is 182)

```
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
budget reached, level 2 not shown for: refresh, load_all
  raise --budget, or run gx callers on one of them
```

Example: `gx callers log`

```
callers of log — 2 call sites in 1 file (in test/example code: 0) · searched 2 Rust files
  defined  src/store.rs:45-45  fn log
src/store.rs
  impl Backend for Store > fn open  [10-15]
       11  call    log("open");
  fn load  [36-43]
       37  cond    if key.is_empty() {
       38  call    log("load: empty key");
level 2 — open is not followed: 3 functions are named open
level 2 — callers of load — 2 call sites
src/lib.rs
  fn refresh  [28-38]
       36  call    load(store, "main")
src/store.rs
  impl Store > fn load_all  [27-33]
       30  call    n += load(self, &key);
```

Example: `gx callers open`

```
callers of open — 1 call site in 1 file (in test/example code: 1) · searched 2 Rust files
  defined  src/store.rs:6-6  trait Backend > fn open
  defined  src/store.rs:10-15  impl Backend for Store > fn open
  defined  src/store.rs:21-23  impl Backend for Null > fn open
  3 functions are named open: receivers are not resolved, a call site may reach any of them
src/lib.rs  (test code)
  mod tests > fn tick_loads  [62-65]
       63  call    let mut s = Store::open("x");
```

Example: `gx callers open --no-tests`

```
callers of open — 1 call site in 1 file (in test/example code: 1) · searched 2 Rust files
  defined  src/store.rs:6-6  trait Backend > fn open
  defined  src/store.rs:10-15  impl Backend for Store > fn open
  defined  src/store.rs:21-23  impl Backend for Null > fn open
  3 functions are named open: receivers are not resolved, a call site may reach any of them
not listed: 1 call site in test code (drop --no-tests to list)
```

Example: `gx callers parse`

```
callers of parse — 0 call sites in 0 files (in test/example code: 0) · searched 2 Rust files
  defined  src/lib.rs:53-55  fn parse
other uses of parse that are not calls: 1 (gx search -w parse -k ref)
```

Example: `gx callers Store::load_all`

```
callers of Store::load_all — 1 call site in 1 file (in test/example code: 0) · searched 2 Rust files
  defined  src/store.rs:27-33  impl Store > fn load_all
src/lib.rs
  fn refresh  [28-38]
       29  guard   if state.is_busy() {  (returns)
       32  cond    if force {
       33  call    store.load_all()
level 2 — callers of refresh — 2 call sites
src/lib.rs
  fn tick  [40-47]
       42  call    if refresh(store, state, false) > 0 {
       46  call    refresh(store, state, true)
```

Example: `gx callers nothing`

```
callers of nothing — 0 call sites in 0 files (in test/example code: 0) · searched 2 Rust files
  no function named nothing is defined in the searched files
```

Example: `gx callers collect` (a function defined outside the files searched; `sizes` is called by nobody)

```
callers of collect — 1 call site in 1 file (in test/example code: 0) · searched 2 Rust files
  no function named collect is defined in the searched files
src/lib.rs
  fn sizes  [49-51]
       50  call    store.keys.iter().map(parse).collect()
level 2 — callers of sizes — no call site found
```

`callers` can be used in a `+` batch like any other command.

### E. `gx show` with a whole file, and with a missing file

**Whole file.** When, by the rules of spec 0001 section A, a `show` command has no target and one or more of its arguments are existing files, each of those files becomes a target, in argument order. Today this is a usage error (exit 2). A directory given without any target remains that error.

A whole-file target is rendered exactly as the target `<file>:1-<last line>` if that block fits in what remains of the budget. If it does not, the file is not cut: the command prints `── <file>: <n> lines, too long for the budget; outline instead`, then the lines `gx outline <file>` prints after its first, then `  show a part: gx show <file>:<from>-<to>  or  gx show <name> <file>` (the last line is literal apart from the file name). This form is printed whatever is left of the budget.

Example: `gx show src/store.rs` prints exactly what `gx show src/store.rs:1-45` prints today, first line `── src/store.rs:1-45  lines 1-45`, exit 0.

Example: `gx show src/store.rs --budget 400`

```
── src/store.rs: 45 lines, too long for the budget; outline instead
      1-3     struct Store
      5-7     trait Backend
      6-6       fn open
      9-16    impl Backend for Store
     10-15      fn open
     18-18    struct Null
     20-24    impl Backend for Null
     21-23      fn open
     26-34    impl Store
     27-33      fn load_all
     36-43    fn load
     45-45    fn log
  show a part: gx show src/store.rs:<from>-<to>  or  gx show <name> src/store.rs
```

**Missing file.** A `file:range` target whose file does not exist prints `── <target as typed>: no such file` where it now prints `no such symbol · searched …`. The same line is printed for an argument that contains `/` or ends in `.rs`, has no range, and names no existing file or directory. Exit status is unchanged (0).

Example: `gx show src/nope.rs:1-3`

```
── src/nope.rs:1-3: no such file
```

Example: `gx show src/nope.rs`

```
── src/nope.rs: no such file
```

### F. `gx matches` and `Self::`

Inside an `impl` block whose type is the enum, `impl Enum { … }` or `impl <Trait> for Enum { … }`, with or without generic arguments, a pattern path that begins with `Self::` is read as beginning with `Enum::`. This holds for `match` arms, `if let` and `while let` patterns, and `matches!`.

Example: `gx matches State` (today: `0 break, 1 stay silent`, the first site is missing)

```
sites that pattern-match on State:: — if a variant is added: 1 break, 1 stay silent, 0 to check · searched 2 Rust files
  src/lib.rs:14-17  match  BREAKS  no wildcard arm
      in impl State > fn is_busy
      names: Busy, Idle
  src/lib.rs:21-24  match  SILENT  wildcard arm at line 23
      in impl State > fn label
      names: Idle
note: syntactic check; variants brought in by `use State::*` are not seen
```

### G. Help

The help text, wherever `gx` prints it today, becomes exactly this. It stays under 1,600 bytes, and the test of spec 0001 that checks this limit stays:

```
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
  searched; "not listed" and "budget reached" lines say what was left out.

OPTIONS
  search   -e <regex> (repeatable)   -i  -w  -F   -k <tags,comma-separated>
           --all   --why   --brief (never expand a small result)
           --no-tests   --tests-only
  --budget <bytes>   output budget (default 6000; show: 12000; def: none)
```

## Code organisation and tests

1. Work on branch `impl/0002-small-answers-callers`.
2. `callers` gets its own module under `gx/src/commands/`. It reuses the grouping, `--why` and budget code of `search`; if that needs code to move into a shared module, move it without changing behaviour.
3. Every example in this spec is a golden test on the `flow` fixture, named `spec2_<something>`, and its golden file must equal the text given here. The `gx show src/store.rs` example is tested by comparing with the output of `gx show src/store.rs:1-45`.
4. Sections A, B, C and G change the output of existing golden tests on the `mini` fixture. Regenerate those golden files, and list in your report every golden file that changed with its diff, so that the research lead can review each one. No golden file may change for a reason other than sections A, B, C and G.
5. The examples printed in spec 0001 are superseded where this spec changes them. Do not edit spec 0001.

## Acceptance tests

- `cargo fmt --check`, `cargo build --release` and `cargo test` pass in `gx/` with no warning.
- Every example above produces exactly the output shown, run from `gx/tests/fixtures/flow/`.
- The three fixture files have the SHA-256 values given.
- `gx callers load --depth 5` exits with status 2 and the message given in section D.
- `gx search load -k call` (N = 9, a `-k` filter) lists only `call` rows and their `cond` and `guard` rows.
- On any input, `gx search … --brief` differs from the output of the current build only by the line of section B and by classifications changed by section C.

## Out of scope

- Resolving receivers or types. `callers` matches names, says so when a name is shared, and does not follow a shared name.
- Callees, and call paths between two named functions.
- Following a value through fields, channels or events: who reads what another function wrote.
- A `next:` hint at the end of ordinary replies. Considered and left out: it would cost bytes on every reply, and the help text now does that job once. The tool only says what to run next where a reply is a dead end (section E) or was cut (budget lines).
- A budget for `gx def`, package-wide test detection in `outline`, an index, languages other than Rust, any new dependency.

## Open questions

None. If an example in this spec contradicts a rule in this spec, stop and report it; do not pick one.

## Implementation notes

Implemented on branch `impl/0002-small-answers-callers` by claude-opus-5-5.

Every example of the spec is a golden test on `gx/tests/fixtures/flow/` (`spec2_*`), whose golden file equals the spec text byte for byte. No example was found to contradict a rule. The fixture SHA-256 values are checked by a test (`spec2_fixture_files`, SHA-256 written in the test file, no dependency).

Golden files on `mini` that changed: `help.out` (G), `search_scan.out` (A and B), `spec_d_why_scan_calls.out` (B), `spec_g_search_sample_helpers.out` (A). No change from section C showed on `mini`.

Points the spec leaves open, with the choice made in the code (to be confirmed or corrected by the research lead):

1. `callers`, level 1 cut by the budget: the order is the printed groups, then `not listed`, then `other uses`, then the `budget reached` lines (these lines are "always printed" and the command "stops" after the budget line).
2. `callers --no-tests` at levels 2 and more: the `<n> call site(s)` of a level line counts test call sites too (as the header does), they are not listed, and no `not listed` line is printed at those levels.
3. `other uses of <name>` counts lines in test code too, with or without `--no-tests`.
4. For `callers`, the "files searched" of the similar-identifiers line are the Rust files considered.
5. Section B: an empty match counts for no word.
6. Section E: the outline lines are those of `gx outline <file>` with its default budget (6000 bytes); `<file>` in both added lines is the display path (leading `./` removed).
7. Section E, by the rules of spec 0001 section A: in `gx show src/store.rs src/nope.rs`, `src/nope.rs` is a target, so `src/store.rs` is a path and is not shown whole; only `── src/nope.rs: no such file` is printed.
8. Section E: a `dir:range` whose part before `:` is an existing directory still prints `no such symbol`.
9. `--depth` is validated whatever the command.
10. A call site that has no enclosing function (top level) is listed and not followed.
11. Acceptance test on `--brief`: because the section B line counts towards the budget, on outputs cut by the budget the `budget reached` line can move by one group as well.
12. `callers` with no name, or with a name ending in `::`, is a usage error: `callers needs a function name (name or Owner::name)`, exit 2.
13. Section F: `matches!` and `if-let` rows print the pattern as written (`Self::…`).

## Review by the research lead

Accepted and merged on 2026-11-29. `cargo fmt --check`, the release build and the 53 tests pass with no warning. The 19 examples of this spec were reproduced byte for byte by a script that does not use the implementer's tests, and the three fixture files match their SHA-256. The four golden files that changed on `mini` were read one by one: each changes only for section A, B or G.

Rulings on the 13 points:

- Points 1, 3, 4, 5, 6, 8, 9, 10, 12 and 13: accepted as implemented. They become the specified behaviour.
- Point 2 (`callers --no-tests` at level 2 and beyond counts test call sites without listing them and without saying so): accepted for now, and recorded as a gap. A count that exceeds what is listed, with no line to explain it, goes against the rule that the tool says what it left out. To be closed by the next spec that touches `callers`.
- Point 7 (`gx show src/store.rs src/nope.rs` prints only the missing-file line; the first file is read as a path and silently not shown): this follows from spec 0001 section A and is not the implementer's doing, but it is the same kind of silence. Recorded as a gap.
- Point 11: the acceptance test on `--brief` was worded too strongly. Since the section B line counts towards the budget, an output that the budget cuts can lose one more group. That is the behaviour section B specifies; the acceptance test should have said so.

No example contradicted a rule this time.
