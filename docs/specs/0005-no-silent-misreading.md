# 0005 — No silent misreading

- Status: implemented
- Author: research lead (claude-fable-5-2)
- Date: 2026-11-30

## Problem

`gx` sometimes reads what an agent typed otherwise than it was meant, and then answers as if nothing had happened: an empty answer, or a partial one that looks whole. An agent cannot tell such an answer from a true one. It will conclude that a name is not used, or that it has seen every use, and be wrong with a tool it was told to trust.

Spec 0004 covered the options agents give to grep. Measuring it showed what is left, and all of it is of this kind.

## Evidence

From [`bench/analysis/perimeter/`](../../bench/analysis/perimeter/), which the implementer may read (it reads no benchmark question).

**Patterns.** Each of the 350 distinct grep invocations of the grep condition was given unchanged to `gx search --plain`. The same lines came back in 46 % of cases; fewer in 42 %; a refusal in 12 %. The cause is the pattern syntax:

| Written in a pattern | To grep, without `-E` (329) | To grep, with `-E` (28) | To `gx search` (217) |
|---|---|---|---|
| backslash-bar meaning "or" | 187 | 0 | 2 |
| a bare bar meaning "or" | 0 | 23 | 109 |
| a bare `(` | 45, a parenthesis | 3, a group | 14, a group in 13 |
| `\(` | 1 | 1 | 18, a parenthesis |

Agents write grep's basic syntax to grep and extended syntax to `gx`. So extended syntax stays what `gx` reads first. But the habit leaks (2 patterns of 217 with `\|`, both answered `0 lines` with no warning; one bare `(` refused), and a tool that replaces grep will also be handed grep's command lines.

**Paths.** Every command ignores a path that does not exist: `gx search call_status nosuchdir` answers `0 lines in 0 files … searched 0 files` with exit status 0. In the runs, 6 searches of 189 fell into it from another side: `gx search "a|b" -e "c"`. With `-e`, the first argument is taken for a path; it does not exist; `gx` searched for `c` alone and said nothing.

**Batches.** In 8 parts of 561 the word `gx` was repeated after `+` (`gx show f.rs:1-9 + gx search x`) and taken for a name to show or define.

**Line count.** A pattern that matches the empty string reports one line too many in a file that ends with a newline (`gx search "" f --plain` prints 511 lines for a file of 510).

**Tried before built.** The rules of section A, applied from outside the tool by `dropin.py --proto`, bring the first figure from 46 % to 99.1 % (347 of 350); the three left are section E.

## Principle

When what was typed can be read in more than one way, `gx` reads it the way that gives an answer, and says in one line which way that was. It never returns an empty or a partial answer because of a reading the agent could not see. The line that says so begins with `note: `.

## Fixture

A new fixture, `gx/tests/fixtures/reading/`. Three files, each ending with one newline; the acceptance tests check their SHA-256.

`log.txt` (`d13b762b0a913052a99594d7c82ae370f1596b70ec2d7dd95d6f477f492ece29`):

```
open(path) failed
open path failed
retry { count: 3 }
a|b is a pipe
alpha
beta
impl Window {
total: 3
```

`shapes.rs` (`700d32fa6e8dd3a7cbdd5fb2bbe433bf21dab7aae4d1b2177626a0fa43eaa240`):

```
pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Square(pub f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}
```

`old/notes.txt` (`3eeb0cea8bf176427633a47a62ee8c813844d574d48554a0d715e12dcbbaeda6`):

```
omega
```

Every example below is run with `gx/tests/fixtures/reading/` as the working directory.

## Interface

### A. How a pattern is read

This section is about `gx search`. Each pattern (the one given as an argument, and each one given with `-e`) is a search of its own, as today, and is read on its own. With `-F` nothing of this section applies.

**Three readings.**

- *Extended*: the pattern as it is given to the `regex` crate today.
- *Basic*: grep's syntax when `-E` is not given. The pattern is rewritten by the rules below and the result is given to the `regex` crate.
- *Fixed*: the pattern as a fixed string, as with `-F`.

A reading is *valid* when the `regex` crate accepts it. The fixed reading is always valid.

**Rewriting a basic pattern.** Read the pattern from left to right:

1. A bracket expression is copied unchanged. It begins at a `[`; a `^` directly after that `[`, and a `]` directly after that, belong to it; inside it, `[:` to `:]`, `[=` to `=]` and `[.` to `.]` are passed over as a whole; it ends at the next `]`. If it does not end, the basic reading is not valid.
2. `\` followed by one of `| ( ) { } + ?` becomes that character alone.
3. `\` followed by any other character is copied unchanged, both characters. A `\` that ends the pattern makes the basic reading not valid.
4. One of `| ( ) { } + ?` that rule 2 did not consume becomes `\` followed by that character.
5. A `*` that is the first character of the pattern, or that directly follows `\(` or `\|`, becomes `\*`.
6. Any other character is copied unchanged.

Basic pattern on the left, what it is rewritten to on the right:

```
alpha\|beta          alpha|beta
open(                open\(
^impl Window {       ^impl Window \{
\(a\|b\)c\{2\}      (a|b)c{2}
a+b?                 a\+b\?
[(|]x                [(|]x
*a                   \*a
```

**Which reading is used.** The candidates, in this order:

1. extended, if it is valid;
2. basic, if it is valid, and either the extended reading is not valid or the pattern contains `\|`;
3. fixed, if the extended reading is not valid or the pattern contains one of `\ ^ $ + ( ) [ ] { }`. (With only `. * ? |` the fixed string cannot be found where the regular expression is not.)

The reading used is the first candidate that matches at least one line of the searched files. If none does, the first candidate is used and the answer is empty. "Matches a line" is about the pattern alone: before `-v`, `--not`, `-k`, `--no-tests`, `--tests-only` and the budget. `-i` and `-w` apply to every reading. Later candidates are tried only when the earlier ones match nothing, so a search that finds something as written costs nothing more. Standard input is read once.

The header shows the pattern as it was typed, whatever the reading.

**Notes.** Printed directly after the header line of the search, before the `matched identifiers:` line if there is one. One line, chosen as follows.

When the extended reading is valid:

- extended is used and finds lines, and the pattern contains `\|`: `note: \| is a plain bar here; "or" is written |`
- extended is used and finds lines, and the pattern has no `\|`: no note
- basic is used (it finds lines): `note: nothing matches with \| as a plain bar; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)`
- fixed is used (it finds lines): `note: nothing matches as a regular expression; read as a fixed string`
- no candidate finds a line: `note: also tried <readings>: nothing`; no note if extended was the only candidate

When the extended reading is not valid:

- basic is used (it finds lines): `note: not a valid regular expression; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)`
- fixed is used (it finds lines): `note: not a valid regular expression; read as a fixed string`
- no candidate finds a line: `note: not a valid regular expression; tried <readings>: nothing`

`<readings>` names the candidates other than extended, in order: `as grep's basic syntax and as a fixed string`, `as grep's basic syntax`, or `as a fixed string`.

A pattern is therefore never a usage error: `gx: bad regex` no longer exists for `search`.

**`--not`.** Its pattern is read as extended if that is valid, else as basic if that is valid, else as fixed; there is no second try when it drops nothing. When the reading is not the extended one, a note follows the pattern's own note: `note: --not <pattern as typed>: not a valid regular expression; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)`, or the same with `read as a fixed string`.

**`--plain`.** Notes are not part of the output. Each is written to standard error, with `gx: ` before it.

Example: `gx search 'alpha\|beta'`

```
/alpha\|beta/ — 2 lines in 1 files [text 2] (in test/example code: 0) · searched 3 files
note: nothing matches with \| as a plain bar; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)
matched identifiers: alpha 1 · beta 1
log.txt
  (top level)
        5  text    alpha
        6  text    beta
```

Example: `gx search 'a\|b'`

```
/a\|b/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files
note: \| is a plain bar here; "or" is written |
log.txt
  (top level)
        4  text    a|b is a pipe
```

Example: `gx search 'open('`

```
/open(/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files
note: not a valid regular expression; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)
log.txt
  (top level)
        1  text    open(path) failed
```

Example: `gx search 'open(path)'`

```
/open(path)/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files
note: nothing matches as a regular expression; read as a fixed string
log.txt
  (top level)
        1  text    open(path) failed
```

Example: `gx search '^impl Window {'`

```
/^impl Window {/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files
note: not a valid regular expression; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)
log.txt
  (top level)
        7  text    impl Window {
```

Example: `gx search 'gamma\|delta'`

```
/gamma\|delta/ — 0 lines in 0 files [] (in test/example code: 0) · searched 3 files
note: also tried as grep's basic syntax and as a fixed string: nothing
```

Example: `gx search 'gamma('`

```
/gamma(/ — 0 lines in 0 files [] (in test/example code: 0) · searched 3 files
note: not a valid regular expression; tried as grep's basic syntax and as a fixed string: nothing
```

Example: `gx search gamma`

```
/gamma/ — 0 lines in 0 files [] (in test/example code: 0) · searched 3 files
```

Example: `gx search -e 'open(' -e total`

```
/open(/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files
note: not a valid regular expression; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)
log.txt
  (top level)
        1  text    open(path) failed
/total/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files
log.txt
  (top level)
        8  text    total: 3
```

Example: `gx search open --not 'path)'`

```
/open/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files · 1 lines dropped by --not
note: --not path): not a valid regular expression; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)
log.txt
  (top level)
        2  text    open path failed
```

Example: `gx search 'alpha\|beta' --plain` prints the two lines below on standard output, and on standard error `gx: note: nothing matches with \| as a plain bar; read as grep's basic syntax (\| is "or"; ( ) { } | + ? are plain characters)`.

```
log.txt:5:alpha
log.txt:6:beta
```

### B. A path that does not exist

For `search`, `files`, `callers`, `impls` and `matches`: each path named on the command line that does not exist gets a line `note: no such file or directory: <path as typed>`, in the order typed. The other paths are searched as before. The notes come directly after the header line (the line that says how many files were searched; for `files`, the first line), after the notes of section A, before anything else. If none of the named paths exists, the output is the same and the exit status is 2; in a `+` batch that part counts as an error for the exit status of the batch. With `--plain` the notes go to standard error with `gx: ` before them.

`def`, `show` and `outline` are unchanged: for `def` an argument that is not a path is a name, and the other two already say `no such file` or `cannot read`.

Example: `gx search alpha log.txt nosuch`

```
/alpha/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 1 files
note: no such file or directory: nosuch
log.txt
  (top level)
        5  text    alpha
```

Example: `gx files log.txt nosuch`

```
1 file, 8 lines
note: no such file or directory: nosuch
      8  log.txt
```

Example: `gx impls Shape nosuch shapes.rs`

```
trait Shape  shapes.rs:1-3
  required: area
  provided: (none)
1 impls of Shape (1 production, 0 test) · searched 1 Rust files
note: no such file or directory: nosuch
  shapes.rs:7-11  impl Shape for Square
      defines: area
```

Example: `gx search alpha nosuch` prints this and exits with 2.

```
/alpha/ — 0 lines in 0 files [] (in test/example code: 0) · searched 0 files
note: no such file or directory: nosuch
```

### C. A pattern, then `-e`

In `search`, when `-e` is given, an argument that is not an option, is typed before the first `-e`, and is not an existing file or directory is a pattern: it is searched as if it had been given with `-e` at that place. No note: nothing was misread. An argument typed after the first `-e` is a path, and section B applies to it.

Example: `gx search alpha -e total`

```
/alpha/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files
log.txt
  (top level)
        5  text    alpha
/total/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files
log.txt
  (top level)
        8  text    total: 3
```

### D. The word `gx` after `+`

In a `+` batch, a part whose first word is `gx` and whose second word is a command is read without its first word. The `===` line shows the part without it.

Example: `gx show shapes.rs:1-3 + gx def Square`

```
=== show shapes.rs:1-3
── shapes.rs:1-3  lines 1-3
1 pub trait Shape {
2     fn area(&self) -> f64;
3 }
=== def Square
def Square — 2 definitions
  shapes.rs:5-5  struct Square
      pub struct Square(pub f64)
  shapes.rs:7-11  impl Shape for Square
      impl Shape for Square
```

### E. Smaller things

- **The last line.** A file's lines are what its newlines end; a final newline does not begin one more line. This holds for every command and every pattern, the empty one included: no hit, context line or `-v` line is ever reported at a line number above the file's line count as `gx files` gives it.
- **`-I`** is accepted by `search` and does nothing.
- **`--exclude-dir <glob>`**, wherever `--exclude` is accepted: a directory whose name matches the glob is not entered. A glob that contains `/` is matched against the directory's path relative to the working directory. Same glob syntax as `--exclude`; repeatable; `--exclude-dir=<glob>` is accepted like the other long options.
- **`gx outline <file>:<A>-<B>`** prints only the items of which at least one line is in A to B, and says so on the first line. For a file that is not Rust the second line is the one of spec 0004.

Example: `gx search '' log.txt --plain`

```
log.txt:1:open(path) failed
log.txt:2:open path failed
log.txt:3:retry { count: 3 }
log.txt:4:a|b is a pipe
log.txt:5:alpha
log.txt:6:beta
log.txt:7:impl Window {
log.txt:8:total: 3
```

Example: `gx outline shapes.rs:4-8`

```
shapes.rs  (11 lines; items that touch lines 4-8)
      5-5     struct Square
      7-11    impl Shape for Square
      8-10      fn area
```

Example: `gx files --exclude-dir old`

```
2 files, 19 lines
      8  log.txt
     11  shapes.rs
```

### F. Help

The help text becomes exactly this. The limit checked by the test is raised to 2,300 bytes.

```
gx — search and read code, for AI agents

SEARCH (any text file)                            gx search <regex> [path...]
  <regex> is an extended one: | is "or", \( is a parenthesis. One that is not
  valid, or finds nothing, is tried as grep's basic syntax (\| is "or"), then
  as a fixed string; a "note:" line says so.
  -i  -w  -F  -e <regex>     as in grep; -n -r -E -H -I are accepted, do nothing
  -A <n>  -B <n>  -C <n>     lines of context after, before, around each hit
  --include <glob>  --exclude <glob>  --exclude-dir <glob>     (repeatable)
  --not <regex>     drop hits whose line matches (replaces `| grep -v`)
  -v                lines that do not match
  -l                only the files, with their number of hits
  --plain           grep's own output, path:line:text, for pipelines
  -                 as a path: search standard input
  -k <tags>  --all  --why  --brief  --no-tests  --tests-only

READ                                              gx show <file> | <file>:120-160 | <name>
LIST FILES, with line counts                      gx files [path...]

ASK ABOUT RUST CODE
  Who calls a function, and when?                 gx callers <name> [--depth 1-4]
  Where is a name defined, with what signature?   gx def <name>...
  Which types implement a trait?                  gx impls <Trait>
  What breaks if an enum gets a new variant?      gx matches <Enum>
  What is in a file?                              gx outline <file>...

Several commands in one call: gx <cmd> ... + <cmd> ...
<name> is a function, a type, or Type::function. Paths after a command narrow it.

OUTPUT
  Lines are numbered and tagged: def impl call ref use comment string text,
  ctx (context), cond (enclosing if/else/match/loop), guard (earlier return,
  break or continue). Hits are grouped by file and enclosing symbol. A search
  with at most 10 hit lines is printed in full. Headers say how many files were
  searched; "not listed" and "budget reached" lines say what was left out.
  A "note:" line says that a pattern or a path was not read as typed.
  --budget <bytes>   default 6000; show: 12000; def and --plain: none
  Finding nothing is not an error: exit status is 0. Usage errors exit with 2.
```

## Code organisation and tests

1. Work on branch `impl/0005-no-silent-misreading`.
2. The three readings and the choice between them are one function, with unit tests on the table of rewritten patterns above and on: `\<word\>`; `[[:space:]]x\|y`; a pattern that ends with `\`; an unclosed `[`; a pattern that is valid in no regular reading (`(a\`).
3. Every example above is a golden test on the `reading` fixture, named `spec5_<something>`, and its golden file must equal the text given here. The examples that involve standard error or the exit status are tests of their own.
4. No existing golden file may change except `help.out` and its copies. If one changes, stop and report it.
5. Add tests, with input you write, for: `-i` and `-w` with a pattern read as basic; `-v` with a pattern read as basic (`gx search -v 'alpha\|beta' log.txt` lists six lines); `-l` with a note; a pattern read as fixed on standard input; `--plain` with a missing path (standard error, exit status); a batch with one part whose paths are all missing; `callers` and `matches` with a missing path; `--exclude-dir` with a glob that contains `/`; `-v` and `-A 1` on a file with and without a final newline, at its last line; `outline` with a range on a file that is not Rust.
6. Update `gx/README.md`.

## Acceptance tests

- `cargo fmt --check`, `cargo build --release` and `cargo test` pass in `gx/` with no warning and nothing ignored.
- Every example above produces exactly the output shown.
- The three fixture files have the SHA-256 values given.
- `python3 bench/analysis/perimeter/dropin.py gx/target/release/gx` reports at least 345 of 350 invocations with the same lines (the research lead runs it; the repositories are not in this repository).
- No `gx search` command with a pattern, whatever the pattern, ends with `bad regex`.

## Out of scope

- A `grep` command of `gx` that would take grep's arguments and print grep's output whatever the options, for installing `gx` under grep's name. With this spec `gx search … --plain` gives grep's lines for 99 % of what agents typed; whether more is wanted is a question for after the measurements.
- `--no-tests` for `matches`, `impls` and `def` (asked once in the runs). The structure commands are respecified in the next spec.
- `def` of an enum variant (`def BufferEvent::FileHandleChanged` finds nothing). Next spec.
- Back-references (`\1`): not supported by the `regex` crate; such a pattern is read as a fixed string and the note says so.
- Structure for languages other than Rust: the next spec.

## Open questions

None. If an example in this spec contradicts a rule in this spec, or a rule of this spec contradicts another, stop and report it; do not pick one.

## Implementation notes

Implementer: claude-opus-5-5, branch `impl/0005-no-silent-misreading`.

No example of this spec contradicts a rule of it, and I found no two rules that contradict each other. Every example is a golden test (`spec5_*`) whose file was extracted from this spec's text by a script, not produced by the build; the three fixture files have the SHA-256 values given. Among the existing golden files only `help.out` and its copies `spec2_g_help.out` and `spec4_l_help.out` changed. One existing test that is not a golden file changed: `help_is_under_2200_bytes` is now `help_is_under_2300_bytes` (the help is 2,206 bytes). The three readings and the choice between them are `reading::choose`; the rewriting of a basic pattern is `reading::basic_to_extended`; the reading of `--not` is `reading::read_not`.

Points the spec does not settle, where I chose something. Each needs a ruling:

1. **Notes with several patterns (sections A and B).** Each `-e` pattern has its own section and header, so the `--not` notes and the missing-path notes are printed in every section, after that section's own pattern note. With `--plain` (one output for all patterns) each note is written once to standard error: the notes of the patterns in their order, then those of `--not`, then those of the missing paths, then the `budget reached` line if any.
2. **`--not` and `-F`, `-i`, `-w`.** "With `-F` nothing of this section applies" is read as being about the search patterns: the `--not` rule (extended, else basic, else fixed, with its note) applies with `-F` too, so that no `--not` pattern is ever an error. As before spec 0005, `-F`, `-i` and `-w` do not apply to `--not`.
3. **Validity under `-w` and `-i`.** A reading is valid when the `regex` crate accepts the reading alone; `-w` and `-i` are applied after. (`a)|(b` alone is not valid, although `\b(?:a)|(b)\b` would be.) Should the wrapped regex still fail to compile, the reading counts as not valid.
4. **`--exclude-dir` and the directories named on the command line.** A directory named on the command line is not entered either when a glob matches it (as GNU grep skips such a command-line directory), except a path without a name (`.`, `..`, `/`), which is always entered: `gx files reading --exclude-dir reading` lists 0 files. Such a path exists, so it gets no missing-path note.
5. **Bracket expressions (rule 1).** A `[:`, `[=` or `[.` inside a bracket expression that has no closing `:]`, `=]` or `.]` is not "passed over": its characters are read as ordinary characters of the expression (`[[:]x]` is copied as it is).
6. **Rule 5.** "Directly follows `\(` or `\|`" is read on the pattern as rule 2 consumes it: in `a\\(*` the `\\` is one escaped backslash, the `(` is a bare parenthesis, and the `*` stays `*`.
7. **Section C and `-`.** `-` typed before the first `-e` stays a path (standard input), not a pattern. "Exists" is `Path::exists`: it follows symbolic links, so a broken link is a pattern before the first `-e` and a missing path after it.
8. **Exit status of section B.** The exit status is 2 when at least one path is named and none exists; `-` is never counted as a missing path. The output is printed as usual.
9. **`outline <file>:<A>-<B>`.** The suffix is read as a range only when the whole argument is not a file, the part before the last `:` is a file, and A and B are digits. `A > B` touches no item (the first line is printed, no row). `<file>:<A>` with a single line is not a range (the spec names only `A-B`): it reads as a file name, `cannot read <arg>`, as before.

Limits I noticed:

- **Cost of the first candidate.** Deciding whether the extended reading "matches at least one line" is a pass of its own, which stops at the first file holding such a line; the search proper then reads the files again. So a search that finds something as written reads the files up to its first hit once more. Later candidates are tried only when the earlier ones match nothing, as the spec asks. I did not measure the cost against the build of spec 0004.
- **Patterns valid as extended stay extended.** `^*` is valid for the `regex` crate (it matches every line); grep's basic syntax reads it as a line starting with `*`. Rule 5 covers a `*` at the start of the pattern, not one after `^`.
- **Backslashes in brackets.** Bracket expressions are copied unchanged, as rule 1 says, but the `regex` crate reads `\` inside them as an escape where grep reads a plain `\`: `[\]` is valid for grep and not for either regular reading here (it ends as a fixed string).
- **Back-references.** `(a)\1` is valid in no regular reading and is read as a fixed string, with the note, as the out-of-scope section says.
- **The help still says "Finding nothing is not an error: exit status is 0"**, which holds; the exit status 2 when no named path exists is documented in `gx/README.md` only, since the help text is fixed by section F.

## Review by the research lead

Accepted and merged on 2026-11-30. `cargo fmt --check`, the release build and the 148 tests pass with no warning and nothing ignored. The twenty examples that are plain commands were reproduced byte for byte outside the implementer's tests; standard error, the exit status and a batch with a missing path were run by hand. The spec did not contradict itself.

**Rulings.** The nine points are accepted as implemented and become the specified behaviour.

**The acceptance measure.** Given unchanged the 350 grep invocations of the runs, this build returns grep's lines for all 350 (`bench/analysis/perimeter/dropin.py`). Run again on this build, the 311 commands the subjects had typed to `gx` end in two error messages, both naming an option the command does not take.

**A correction to the Evidence section.** The script that produced its figures gave paths such as `crates/x/src/*.rs` to both tools without expanding the wildcard, as the subjects' shell had done; both then found nothing and the case counted as "same lines". With the wildcards expanded, the build of spec 0004 returns grep's lines in 44.6 % of cases (156 of 350), not 46 %; it finds fewer in 43.1 % and refuses in 11.7 %. The prediction of the prototype is unchanged at 99.1 % (347). The flaw was found because this spec made a missing path visible: the new build reported `no such file or directory` where the old one said nothing.

**The limits the implementer noted.**

- The sentence of section A, "a search that finds something as written costs nothing more", is wrong as to the mechanism: deciding that the first reading matches is a pass of its own, which stops at the first file with a match. Measured on zed (1.9 million lines), three searches take the same time as before within 7 %.
- `^*`, and a backslash inside a bracket expression, are read otherwise than grep reads them. No subject typed either. Recorded as gaps.
- The exit status 2 for paths that all miss is not in the help text. It falls under its last line, "Usage errors exit with 2".

**Seen while measuring, not part of this spec.** A search with thousands of hits is slow in the default output: `gx search 'impl .* for'` on zed takes 7 s, against 0.2 s with `--plain`, because every file with a hit is parsed to classify the hits, whatever the budget lets through. It belongs to the optimisation step. And five batch parts of the runs were a bare `path:A-B` with no command; they could be read as `show`.
