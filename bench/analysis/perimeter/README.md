# Does gx cover what agents ask of grep?

Scripts behind [spec 0005](../../../docs/specs/0005-no-silent-misreading.md). They read the wrapper logs of the runs (the commands the subjects typed) and run those commands again in the benchmark repositories. They read no benchmark question, so the Rust implementer may read them.

| File | What it measures |
|---|---|
| `dropin.py <gx>` | Each grep invocation of the grep condition, given unchanged to `gx search --plain`: same lines or not. With `--proto`, the reading rules of spec 0005 applied from outside the tool |
| `dialect.py` | Which pattern syntax the subjects wrote, to grep and to `gx` |
| `gx_replay.py <dir>` | Each command of the gx condition run again: errors, patterns taken for paths, batch parts that repeat the word `gx` |
| `logs.py` | Shared: where the logs are, how a logged line is cut into commands |

The repositories are expected under `/home/claude/bench/src/` at the commits named in the results (helix `1a3fdfd`, nushell `85a3d9a`, zed `a36d485`).

## Results

**Given grep's own command lines, what does `gx` return?** 350 distinct invocations.

| Build | Same lines as grep | Fewer | Refused | More |
|---|---|---|---|---|
| spec 0004 | 156 (44.6 %) | 151 | 41 | 2 |
| spec 0004, with the reading rules of spec 0005 applied from outside (`--proto`) | 347 (99.1 %) | 0 | 1 | 2 |
| spec 0005 | 350 (100 %) | 0 | 0 | 0 |

A first version of the script did not expand wildcards in paths (`src/*.rs`), as the subjects' shell had done; it reported 46.0 % for the build of spec 0004. The table is the corrected one.

With the build of spec 0004, nearly all of the gap is one cause, the pattern syntax:

| Written in a pattern | To grep, without `-E` (329 patterns) | To grep, with `-E` (28) | To `gx search` (217) |
|---|---|---|---|
| backslash-bar meaning "or" | 187 | 0 | 2 |
| a bare bar meaning "or" | 0 | 23 | 109 |
| a bare `(` | 45, a parenthesis | 3, a group | 14, a group in 13 |
| `\(` | 1 | 1 | 18, a parenthesis |

The subjects write grep's basic syntax to grep and extended syntax to `gx`, without being told to. So the 44.6 % says what would happen if `gx` were put in grep's place unannounced, and little about an agent that calls `gx` by name: of 217 patterns written to `gx`, two used `\|` for "or" (both got an empty answer and no warning) and one used a bare `(` as a parenthesis (refused).

**What subjects who called `gx` by name ran into** (311 distinct commands, 561 parts, 189 searches):

| What | Times | What `gx` did |
|---|---|---|
| `search "x" -e "y" …`: a pattern, then more patterns with `-e` | 6 searches | Took the first pattern for a path that does not exist, searched for the others, said nothing |
| `… + gx search …`: the word `gx` repeated inside a batch | 8 parts | Took `gx` for a name to show or define |
| backslash-bar for "or" | 2 patterns | Empty answer, no warning |
| An option the command does not take (`matches X --no-tests`, `show … -k`) | 2 | Refused, by name (since spec 0004) |
| `outline file:A-B` | 1 | `cannot read` |
| A bare `(` | 1 | Refused as a bad regex |

And one thing nobody typed by mistake but which the replay showed: **a path that does not exist is ignored in silence** by every command. `gx search call_status nosuchdir` answers `0 lines in 0 files … searched 0 files`, exit status 0.

The figures of this second table are those of the build of spec 0004. With the build of spec 0005 the same 311 commands end in two error messages, both for an option the command does not take.
