# Prior art, and what an agent loses with grep

Written on 2026-11-30, after seven specs. It should have been written before the first. The owner asked whether tools like `gx` exist; they do.

**How this was established.** From the tools' own pages, read on 2026-11-30. None was run: installing them in the research environment was refused by its permission system, and that was not worked around. So everything below about other tools is what their authors say, not what we measured.

## Tools made for the same need

| Tool | Approach | What its page says |
|---|---|---|
| [tilth](https://docs.rs/crate/tilth/0.4.9/source/README.md) | ripgrep's matching and tree-sitter, in Rust, as a command and as an MCP server | Reads a file in full when small and as an outline when large; finds definitions before usages; prints a definition with the functions it calls; finds callers; nine languages (Rust, TypeScript, JavaScript, Python, Go, Java, C, C++, Ruby) |
| [Probe](https://docs.rs/crate/probe-code/latest) | ripgrep and tree-sitter, in Rust, with ranking | A search returns whole functions or classes, not lines; results ranked and limited by tokens; a dozen languages, C# among them |
| Serena | Language servers (LSP), as an MCP server | Tools by symbol (`find_symbol`, `find_referencing_symbols`), with the precision of an IDE; more than thirty languages; needs a language server per language |
| codeix | An index built with tree-sitter, queried over MCP | Symbols, references and callers from the index |
| ast-grep | Patterns on the syntax tree | Structural search and replace |

**tilth is the closest to `gx`**, and it publishes a benchmark: navigation tasks on four repositories (Express, FastAPI, Gin, ripgrep), 195 runs, Claude Code's built-in tools against the same plus tilth. Its measure is the total cost divided by the number of correct answers. It reports 34 % less with Sonnet, 19 % less with Opus, 38 % less with Haiku, and for Haiku an accuracy going from 58 % to 87 %. It also reports a feature removed because agents overused it and answered worse (a map of the whole codebase).

## How that compares with what we measured

Our four comparisons found no gain in tokens (between 5 % more and 15 % fewer), fewer calls (14 to 30 %), and answers at least as complete. The two sets of results are not in contradiction, and are not comparable either:

- **The measure.** We compared tokens attributable to search on questions both conditions answered exactly. tilth divides the whole cost by the correct answers, so a tool that makes a weak model answer right more often gains a lot. Our closest figure is the cost that counts calls (1.10 to 1.29 times cheaper), and our Haiku run (11 exact answers against 9) points the same way as theirs.
- **The baseline.** Ours is grep, sed and cat through a shell. Theirs is Claude Code's own tools.
- **The repositories.** Theirs are small to medium, in four languages. Ours are Rust only, up to 1.9 million lines.
- **Who measured.** Each author measured their own tool, we included.

What we can take as established by neither: that any of these tools halves what an agent spends.

## What `gx` does not do and these tools do

1. **Answer with the code, not with where the code is.** tilth and Probe return the body of the definition found. `gx search` returns lines; the agent then asks for the body. In our runs agents made 307 `show` calls for 190 searches.
2. **Say what a function calls.** tilth prints, under a definition, the functions it calls with their place and signature, so a chain can be followed without a search per step. `gx` has callers and no callees.
3. **Read a file by its size.** tilth prints a small file whole and a large one as an outline. `gx show <file>` does something similar only past its budget.
4. **Remember what was already shown** in the session and not print it twice. This needs a process that lives across calls (an MCP server).
5. **Be a tool of the agent's harness** and not a shell command: no quoting to get wrong, calls in parallel, and, for tilth, edits anchored to line hashes.
6. **More languages.** Python, Go and Java are in tilth and Probe.

## What `gx` does that their pages do not claim

Not claimed is not the same as absent; this needs running them.

- Grep's own command lines are accepted as typed (350 of 350 from our runs), and a pattern or a path read otherwise than written is said so in a `note:` line.
- `callers` shows, around each call, the conditions it is under and the earlier exits.
- Counts that are complete: what is not listed is counted and named.
- A record of what was tried, negative results included.

## What an agent loses with grep: the research lead's own account, with our logs

The research lead is such an agent. What follows is what it sees in its own use and in the 730 logged commands of the runs.

1. **Reading costs more than searching.** Tokens spent follow the bytes read (2,637 + 0.44 per byte, r = 0.99). In the logs there are as many range reads as searches or more: 334 with `sed -n`, 319 with `gx show`.
2. **Line ranges are guesses.** 30 % of the range reads with sed, and 42 % with `gx`, are in a file already read for the same question; about one in ten is next to or overlapping an earlier range. The agent wanted a function and asked for lines.
3. **Every call is paid twice**: once in waiting, once because the whole conversation is sent again. A question answered in 5 calls and not 8 saves more than a shorter output does. This is why batching (`+`) and answers that anticipate the next question matter.
4. **An empty answer is ambiguous.** Nothing found, or wrong pattern, wrong path, wrong flag? grep does not say. Spec 0005 is about that.
5. **grep cannot tell a definition from a mention**, so the first search on a common name returns everything and the agent filters by reading.
6. **Following a chain** (who calls this, and who calls that) is one search and one read per step.

## What follows

- **Candidates for the next specs**, in the order the evidence suggests: a search that returns the definition's body when the name has few definitions (points 1 and 2); `show <file>:<line>` giving the whole enclosing function (point 2); callees under a definition (point 6); Python, Go and Java. Each to be tried on the logs before being built, as before.
- **The measure** of the next comparison should include the cost per exact answer, to be comparable with tilth's.
- **The other tools as conditions** of our comparison, if they can be installed where the runs happen. Our protocol (questions written blind, criteria fixed before the run, grading blind) is the part of this project that the others do not have.
