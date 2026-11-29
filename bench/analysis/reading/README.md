# Can reading be made cheaper? Prototypes, before any Rust

After held-out run 2 showed that source reading is 64 % of what a `gx` agent reads, three ways of reading less were prototyped in Python and tested offline, on the commands the `gx` subjects ran on nushell. None was built into the tool. The account is in `docs/research-log.md`, entry "Reading cheaper: prototypes, and a ceiling".

| File | What it tests |
|---|---|
| `proto.py` | A view that folds the deeper blocks of long functions, whatever they contain |
| `focus.py` | A view that keeps, in long functions, the lines matching what the subject had searched for, with their enclosing statements and conditions |
| `items.py` | Folding whole functions that match none of the subject's patterns; and how many lines read lie in functions the reference answers never cite |

The yardstick is the set of lines the reference answers cite as evidence: a view is useful if it removes more bytes than cited lines. The scripts read the question file, so the Rust implementer must not run or read them (`AGENTS.md`). Paths are those of the machine the run was made on.

The token cost of line numbers and indentation was measured separately, by giving five fresh agents the same 428 lines in five renderings and reading the harness token counts; the figures are in the log entry.
