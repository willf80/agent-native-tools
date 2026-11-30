# 0004 — The perimeter of grep

- Status: implemented
- Author: research lead (claude-fable-5-2)
- Date: 2026-11-30

## Problem

`gx` set out to replace grep for agents, and it does not yet do what agents do with grep. It was grown from questions about Rust code and measured on those. Outside Rust it can search text and print line ranges, and that is all. Inside its own search it lacks most of what the agents of our runs used grep for, and it fails in the worst way on the options it does not know: `gx search -rn pattern` searches for the text `-rn`, and `gx search pattern -l` answers `0 lines in 0 files`. An agent reads that as "nothing found".

The owner's instruction, after four comparisons: cover everything agents use these tools for, then measure, then optimise. This spec is the first part of the cover: what grep, `sed -n`, `head`, `cat` and `ls` were used for, on any text file. Structure for languages other than Rust is the next spec.

## Evidence

The grep condition of every run so far: 439 wrapper commands by Claude Sonnet and Claude Haiku subjects, on four repositories ([`bench/results/`](../../bench/results/)).

| What the agents typed | Times | In `gx` today |
|---|---|---|
| `sed -n 'A,Bp' file` | 441 | `gx show file:A-B` |
| `grep`, of which with `-n` | 428, 384 | `gx search`; `-n` is read as a pattern or a path |
| `grep -r` | 219 | the default; `-r` is misread |
| `… \| head` | 214 | the output budget |
| `grep --include=GLOB` | 74 | missing |
| `grep -A n` and `-B n` | 58 | missing |
| `… \| grep …` (a second grep as a filter) | 46 | missing |
| `grep -v` | 39 | missing |
| `grep -E` | 37 | the default; `-E` is misread |
| `cat file`, `nl` | 36 | `gx show file` |
| `grep -i` | 20 | present |
| `grep -l` | 18 | missing |
| `cut -c1-N` (to shorten long lines) | 5 | missing |
| `ls`, `wc -l` | 3 | missing |

Found by running the tool: unknown options are taken for patterns or paths without a word; `gx` panics with "Broken pipe" when its output is piped into `head`; `gx outline` on a file that is not Rust prints a bare header.

No benchmark question informed this spec; the logs of what subjects typed did.

## Fixture

A third fixture, `gx/tests/fixtures/text/`, with no Rust in it. Three files, each ending with one newline; the acceptance tests check their SHA-256.

`app.ts` (`bf50bee46b6f051e39781b9a05ad92da7a046f347a1c5f923f070c54df8b5fd0`):

```
export class UserService {
  getUser(id: number) {
    return this.http.get(id);
  }

  getUserLegacy(id: number) { return null; }
}
```

`conf/settings.json` (`24e4b733d802292c553d4c077106b08a94325d23744fa915c301e6a3d34c251a`):

```
{
  "token": "abc",
  "getUser": true
}
```

`notes.md` (`e959f5c5d071e9fcc7882500421b174d1ceb0c1755cd2574768a5b3411c3c5f8`):

```
# Notes

Call getUser before render.
TODO: remove getUserLegacy.

The token is read from settings.json.
```

Examples are run from `gx/tests/fixtures/text/` unless stated otherwise.

## Interface

### A. Options are checked

Every command accepts a fixed set of options. An argument that begins with `-`, is not `-` alone, comes before any `--`, and is not an option of that command is an error: `gx: unknown option <arg> for <command> (see gx help)` on standard error, nothing on standard output, exit status 2. The same holds for an option that needs a value and has none (`gx: option <opt> needs a value`). A bare `--` ends the options: what follows is a pattern, a name or a path even if it begins with `-`. In a `+` batch, an error in one segment is reported under that segment's `===` line as today and the other segments still run; the exit status is then 2.

Example: `gx search getUser --frobnicate` prints `gx: unknown option --frobnicate for search (see gx help)` on standard error and exits with 2.

### B. What an agent types out of habit

In `gx search`:

- `-n`, `-r`, `-R`, `-E` and `-H` are accepted and change nothing: they ask for what `gx` already does.
- Short options without a value may be written together: `-rniE` is `-r -n -i -E`. An option with a value may end such a group, with its value attached or as the next argument: `-rnA2`, `-A2`, `-A 2`.
- Long options take their value after `=` or as the next argument: `--include=*.ts`, `--include '*.ts'`.

Example: `gx search -rn getUser` prints exactly what `gx search getUser` prints:

```
/getUser/ — 5 lines in 3 files [text 5] (in test/example code: 0) · searched 3 files
matched identifiers: getUser 3 · getUserLegacy 2
app.ts
  (top level)
        2  text    getUser(id: number) {
        6  text    getUserLegacy(id: number) { return null; }
conf/settings.json
  (top level)
        3  text    "getUser": true
notes.md
  (top level)
        3  text    Call getUser before render.
        4  text    TODO: remove getUserLegacy.
```

### C. Which files: `--include` and `--exclude`

Both take a glob and may be repeated. A glob without `/` is matched against the file's name; a glob with `/` against its path relative to the working directory. A file is considered if it matches at least one `--include` (when any is given) and no `--exclude`. They apply to every command that walks the tree: `search`, `files`, `def`, `callers`, `impls`, `matches`, and `show` with a symbol query. Counts such as `searched <F> files` count the files considered after these filters.

### D. Context: `-A`, `-B`, `-C`

`-A <n>` prints the n lines after each hit line, `-B <n>` the n lines before, `-C <n>` both. A context line is a row like any other, tagged `ctx`, printed in the group of the hit it belongs to, in line order, each line once; a line that is itself a hit keeps its own tag. Context does not leave the file but may leave the symbol. Header counts are unchanged: they count hits. A row whose text is empty ends after its tag, with no trailing space. Context combines with `--why`.

Example: `gx search getUser -C 1 --include '*.ts'`

```
/getUser/ — 2 lines in 1 files [text 2] (in test/example code: 0) · searched 1 files
matched identifiers: getUser 1 · getUserLegacy 1
app.ts
  (top level)
        1  ctx     export class UserService {
        2  text    getUser(id: number) {
        3  ctx     return this.http.get(id);
        5  ctx
        6  text    getUserLegacy(id: number) { return null; }
        7  ctx     }
```

### E. Dropping and inverting: `--not` and `-v`

`--not <regex>`, repeatable: a hit line that matches any of these is dropped before anything is counted. It does what `… | grep -v <regex>` does. When at least one line was dropped, the header ends with ` · <d> lines dropped by --not`.

Example: `gx search getUser --not Legacy`

```
/getUser/ — 3 lines in 3 files [text 3] (in test/example code: 0) · searched 3 files · 2 lines dropped by --not
similar identifiers not matched: getUserLegacy 2
app.ts
  (top level)
        2  text    getUser(id: number) {
conf/settings.json
  (top level)
        3  text    "getUser": true
notes.md
  (top level)
        3  text    Call getUser before render.
```

`-v` selects the lines that do not match the pattern, as in grep. Such lines are all tagged `text`; no `cond`, `guard`, identifier line or symbol grouping applies (every file has the single group `(top level)`); the header shows ` -v` after the pattern.

Example: `gx search -v 'get|token|^$' notes.md`

```
/get|token|^$/ -v — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 1 files
notes.md
  (top level)
        1  text    # Notes
```

### F. Only the files: `-l`

After the header (and the identifier line, if any), one line per file that has hits, in path order: the path, two spaces, the number of hit lines in parentheses. No groups, no rows. `-c` is accepted as a synonym. If the budget is reached: `budget reached, <n> files not shown`.

Example: `gx search getUser -l`

```
/getUser/ — 5 lines in 3 files [text 5] (in test/example code: 0) · searched 3 files
matched identifiers: getUser 3 · getUserLegacy 2
app.ts  (2)
conf/settings.json  (1)
notes.md  (2)
```

### G. Standard input: `-`

A path argument that is exactly `-` makes `search` read standard input as one text, shown under the name `(stdin)`. Nothing is classified: every hit is `text` in the group `(top level)`. Standard input is never read unless `-` is given. `-` cannot be combined with other paths (`gx: - cannot be combined with other paths`, exit 2).

Example: `printf 'a\nbb\na\n' | gx search a -`

```
/a/ — 2 lines in 1 files [text 2] (in test/example code: 0) · searched 1 files
(stdin)
  (top level)
        1  text    a
        3  text    a
```

### H. For pipelines: `--plain`

`--plain` prints what `grep -n` prints and nothing else: `<path>:<line>:<the whole line>` for a hit, `<path>-<line>-<the whole line>` for a context line, in path order then line order, with `--` between non-adjacent blocks only when context was asked for. No header, no identifier line, no groups, no tags, no width limit. There is no default budget; with `--budget`, output stops before the first line that would pass it and `gx: budget reached, <n> lines not shown` goes to standard error. `--include`, `--exclude`, `--not`, `-v`, `-i`, `-w`, `-F`, `-e`, `--no-tests` and `--tests-only` apply; `-k`, `--all`, `--why`, `--brief` and `-l` cannot be combined with it (usage error).

Example: `gx search token --plain`

```
conf/settings.json:2:  "token": "abc",
notes.md:6:The token is read from settings.json.
```

### I. Long lines

In the rows of `search` and `callers` (not `--plain`, not `show`), a line's text longer than 240 characters is cut at 240 and followed by ` …(+<n> chars)`, n being what was cut. `--width <n>` sets another limit; `--width 0` removes it.

### J. `gx files [path...]`

Lists the files under the given paths (default: the working directory) that `search` would consider: ignore rules, `--include`, `--exclude`. First line: `<F> files, <L> lines` with `file` and `line` in the singular for 1. Then one line per file in path order: the line count right-aligned to 7 columns, two spaces, the path. A file that is not text is listed with `-` in place of its count and does not add to L. Default budget 6000; when reached: `budget reached, <n> files not shown: narrow with a path or --include, or raise --budget`.

Example: `gx files`

```
3 files, 17 lines
      7  app.ts
      4  conf/settings.json
      6  notes.md
```

Example: `gx files --include '*.ts'`

```
1 file, 7 lines
      7  app.ts
```

### K. Three dead ends

- **Broken pipe.** When standard output is closed before `gx` has finished writing (`gx search x | head -1`), `gx` stops quietly: no panic, no message, exit status 0.
- **Outline of a file that is not Rust.** After its first line, `gx outline` prints `  no outline: structure is read from Rust files only`.
- **Exit status.** Unchanged, and now stated in the help: 0 whenever the command ran, whether or not it found anything; 2 for a usage error.

Example: `gx outline app.ts`

```
app.ts  (7 lines)
  no outline: structure is read from Rust files only
```

### L. Help

The help text becomes exactly this. The limit checked by the test of spec 0001 is raised to 2,200 bytes.

```
gx — search and read code, for AI agents

SEARCH (any text file)                            gx search <regex> [path...]
  -i  -w  -F  -e <regex>     as in grep; -n -r -E -H are accepted and do nothing
  -A <n>  -B <n>  -C <n>     lines of context after, before, around each hit
  --include <glob>  --exclude <glob>     which files to look in (repeatable)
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
  --budget <bytes>   default 6000; show: 12000; def and --plain: none
  Finding nothing is not an error: exit status is 0. Usage errors exit with 2.
```

## Code organisation and tests

1. Work on branch `impl/0004-grep-perimeter`.
2. Option parsing is one place that knows, for each command, which options it takes. Sections A and B are properties of that place, not of each command.
3. Every example above is a golden test on the `text` fixture, named `spec4_<something>`, and its golden file must equal the text given here. The examples of sections A, G and K that involve standard error, standard input or a pipe are tests of their own.
4. Sections A to K must not change the output of any existing golden test except `help.out` and its copies. If one changes, stop and report it.
5. Add tests, with input you write, for: a group of short options (`-rniE`); `-A2` and `-A 2`; `--include` with a path glob (`conf/*.json`); `--exclude`; `-B` at the first line of a file; overlapping contexts printed once; `--not` given twice; `--plain` with `-C 1` (the `--` separator); `--plain --budget`; a line of 300 characters cut at 240; `--width 0`; `-` combined with a path; `--` before a pattern that begins with `-`; an unknown option inside a `+` batch.
6. Update `gx/README.md`.

## Acceptance tests

- `cargo fmt --check`, `cargo build --release` and `cargo test` pass in `gx/` with no warning and nothing ignored.
- Every example above produces exactly the output shown.
- The three fixture files have the SHA-256 values given.
- `gx search getUser | head -1` prints one line and nothing on standard error.
- For each of `-v`, `-c`, `-l`, `-o`, `-A 2`, `-C 1`, `--include=*.ts`, the command `gx search get <option>` either does what this spec says or fails with the message of section A; none prints `0 lines in 0 files`.

## Out of scope

- Structure (definitions, outline, callers) for languages other than Rust: the next spec.
- `-o`, `-P`, `-z`, `-q`, colour, and the other options of grep that no subject used. They are errors under section A, which is the point: an agent is told, not misled.
- A denser form for hits that are alone in their file, and a direct answer to "who overrides this method". Both are optimisations and wait for measurement.
- An index.

## Open questions

None. If an example in this spec contradicts a rule in this spec, or a rule of this spec contradicts another, stop and report it; do not pick one.

## Implementation notes

Written by the Rust implementer (claude-opus-5-5) on branch `impl/0004-grep-perimeter`.

No example of this spec contradicts a rule of it, and I found no two rules that contradict each other. Every example is a golden test whose file was extracted from this spec's text, not produced by the build. Among the existing golden files only `help.out` and its copy `spec2_g_help.out` changed. Two existing tests that are not golden files had to change because of section L: `help_is_under_1600_bytes` is now `help_is_under_2200_bytes`, and `spec3_c_first_segment_needs_a_command` checked the first words of the old help text (`gx — code search`); it now checks `gx — search and read code`.

Points the spec does not settle, where I chose something. Each needs a ruling:

1. **Which options each command takes (section A).** The spec says each command has a fixed set but does not list the sets. I gave each command the options it uses: `search`: everything in section B to I plus `-e -k --kind -i -w -F --all --why --brief --no-tests --tests-only --budget`; `callers`: `--depth --no-tests --width --budget --include --exclude`; `def`: `--include --exclude`; `impls`, `matches`, `show`, `files`: `--budget --include --exclude`; `outline`: `--budget`; `help`: none. Before, every option was accepted by every command and ignored where unused. So `def x --budget 100`, `callers x -i` and `impls T --no-tests` are now errors.
2. **Context and the other row tags (section D).** A `cond` or `guard` line wins over `ctx`. A hit line that is not listed (a comment or string hidden by default, test code under `--no-tests`, a kind left out by `-k`) is printed as `ctx` when it falls in a context window. A context line near hits of two groups of the same file is printed once, in the first group printed. When context is asked for (`-A` or `-B` above 0), identical rows are not collapsed, so that rows stay in line order.
3. **`-l` and filters (section F).** The count is that of all the file's hit lines, as in the header; `-k`, `--no-tests` and `--tests-only` do not change it. Context options are accepted with `-l` and do nothing.
4. **`-v` on Rust files (section E).** Since no symbol grouping applies, a line counts as test code only when its whole file is test code.
5. **`--not` and `-i`, `-w`, `-F`.** The `--not` regex is used as given, without them, as a second `| grep -v` would be.
6. **`--plain` (section H).** With several `-e` patterns, a line is printed when one of them matches; with `-v`, when none does (what grep does). `--` is also printed between blocks of different files, as grep does; context counts as asked for when `-A`, `-B` or `-C` is given, even with 0. The count in `budget reached, <n> lines not shown` leaves out `--` lines, and a `--` that fits is printed even if the line after it does not. `--width` is accepted with `--plain` and does nothing. The error for a forbidden combination is `gx: --plain cannot be combined with <opt>` (with `-l` named for `-c` too).
7. **`-A`/`-B` with `-C`.** `-A` and `-B` win over `-C`, whatever their order.
8. **Glob syntax (section C).** `*` and `?` do not match `/`, `**` matches across directories, `[...]`, `[!...]` and `{a,b}` are supported, a leading `./` is ignored. Globs are translated to regexes with the `regex` crate, without the `ignore` overrides, so that a glob with `/` is matched against the path relative to the working directory whatever paths are given. `--include` and `--exclude` also apply to files named on the command line.
9. **Rows with empty text (section D).** The rule "a row whose text is empty ends after its tag" is applied to every row of `search` and `callers`, not only `ctx` rows. No existing golden file has such a row.
10. **Width (section I).** `cond` and `guard` rows are cut like the others (at 240, where they were cut at 150 before). Before, row texts were cut at 150 characters with a final `…`; no existing golden file had a line that long.
11. **Write errors other than a broken pipe** print `gx: cannot write the output: <error>` and exit with 2 (before, they panicked).
12. **Standard input** that is not UTF-8 is read with invalid bytes replaced.

One limit I noticed and did not change: the first group of a search is always printed whole (the rule of the earlier specs), and with `-v` a file is one group, so `-v` on one long file prints all of its non-matching lines whatever the budget.

## Review by the research lead

Accepted and merged on 2026-11-30. `cargo fmt --check`, the release build and the 103 tests pass with no warning and nothing ignored. The examples were reproduced byte for byte outside the implementer's tests. The spec did not contradict itself this time.

Rulings on the twelve points the implementer raised: all accepted as implemented, and they become the specified behaviour. Two are worth restating.

- Point 1: each command now refuses the options it has no use for (`gx def x --budget 100` is an error). That is section A applied; the earlier leniency was the defect.
- The limit noted at the end of the report (with `-v`, a whole file is one group and the first group is always printed whole, whatever the budget) is recorded as a gap.

**What this spec missed, found by measuring it.** Every grep invocation the subjects of the runs had typed on files, 350 distinct ones, was run again with grep and with `gx search` given the same arguments ([`bench/analysis/perimeter/`](../../bench/analysis/perimeter/)). The same lines came back in 46 % of cases. In 42 % `gx` found fewer and in 12 % it refused the pattern: to grep, agents write basic regular expressions, where `\|` is "or" and a bare `(` is a parenthesis, and `gx` reads patterns as extended ones. The usage table of this spec counted options and never looked at the patterns. The same analysis showed that agents calling `gx` by name write extended patterns, and what they do run into: a path that does not exist is ignored without a word. [Spec 0005](0005-no-silent-misreading.md) addresses both.

Correction, same day: the figures above came from a script that did not expand wildcards in paths. Corrected, they are 44.6 %, 43.1 % and 11.7 %. See the review of spec 0005.
