# Design principles for gx

`gx` started as grep with better output. That is the wrong target. This document states what the tool is for and the principles every spec is checked against. It is written by the research lead and changes when evidence changes it.

## The reader is different

grep was built for a person at a terminal. Its design choices follow from that reader, and they are good choices for that reader. An agent is a different reader, in ways that can be stated concretely.

| A person at a terminal | An agent |
|---|---|
| Skims: the eye skips what does not matter, at no cost | Reads every byte of every output, and pays for each |
| Typing is slow, so commands are short and repeated | Typing is free, so a long, precise, compound command costs nothing |
| A round trip is instant | A round trip is a full model call |
| Keeps the file open in an editor beside the terminal | Has no standing view; anything not in an output is unknown |
| Notices by eye that output was cut off | Cannot tell a complete answer from a truncated one unless told |
| Thinks "find this text" | Thinks "where is this decided", "who calls this", "what breaks if I change this" |
| Counts lines by looking | Miscounts lines when they are not numbered |

Each line of that table has been observed in this project's runs, not assumed. The last one produced wrong line numbers in three of twelve baseline answers.

## Principles

**1. Answer questions, not patterns.** Commands are named for what the agent wants to know (`def`, `impls`, `matches`, later `callers`), not for the text operation underneath. A regex search remains, as the fallback, not the centre.

**2. One round trip for a compound question.** Anything an agent would ask in three calls it can ask in one: several queries, several files, several symbols. The agent can afford to write the long command; it cannot afford the extra calls.

**3. Address code by name, not by position.** `Reader::map` is stable and the agent already knows it. `reader.rs 6-9` has to be discovered first and copied without error. Line ranges stay available; they stop being the main way in.

**4. Give structural context, not neighbouring lines.** The three lines above a match are rarely what matters. What matters is the path that leads to it: the enclosing conditions and the early exits before it. Context is chosen by syntax, not by distance.

**5. Say how complete the answer is.** Every output states what was searched, what was left out and how to get it. An answer of "nothing found" names its scope, so that an absence can be cited as evidence.

**6. Spend a budget, in order of evidence value.** Definitions before uses, production before tests, code before comments. When the budget runs out, the output stops at a boundary and says what remains.

**7. Say when you are guessing.** `gx` reads syntax. Where a result depends on something only a type checker knows, the output says so instead of looking certain.

**8. Be dense, stable and citable.** Every line that shows code carries its line number. Paths are printed once. The same input always gives the same output, byte for byte, so outputs can be compared, cached and tested.

**9. Be built to be improved by agents.** The tool is written and maintained by agents, so it is organised for them: one module per command, every output format pinned by golden tests on a small fixture, every change driven by a spec with exact expected output. A change that alters an output format shows up as a failing test, never as a surprise.

## What gx is not

- Not a type checker. Questions that need resolved types belong to a semantic condition (rust-analyzer), measured separately.
- Not an editor. It reads; it does not change files.
- Not tuned to a benchmark. A command exists because it serves a kind of question, and is evaluated on questions that played no part in its design.

## How we will know it is better

A ladder, from cheap and broad to expensive and narrow. Each rung filters what goes to the next.

| Rung | What it checks | Scale | Cost |
|---|---|---|---|
| 0. Golden tests | Each command's output on a fixture, byte for byte | Dozens of cases | Seconds |
| 1. Corpus robustness | No crash, bounded time, bounded output, on real code | Thousands of repositories, millions of files | Compute only, no model calls |
| 2. Ground-truth accuracy | Structural answers (`impls`, `def`, later `callers`) against what the compiler or rust-analyzer says, on questions generated automatically | Thousands of questions | Compute only |
| 3. Replay | Recorded agent sessions replayed command by command: how many bytes and calls would the new version have needed for the same information | Hundreds of sessions | Compute only |
| 4. Agent runs | Fresh agents on held-out questions, grep against gx | Tens of questions, several passes | About 80,000 tokens per run |
| 5. Use | The tool used for real work, its logs feeding the next spec | Continuous | None extra |

Rungs 1 to 3 need no model calls and are where "thousands to millions" is affordable; they can run on any machine, a Colab notebook included. Rung 4 is the only one that measures what an agent actually does, and at about 80,000 tokens per run it stays small and has to be spent on questions the cheaper rungs cannot answer.

"The perfect tool for every kind of data" is not a state we can reach or verify. What we can do is keep this loop turning and report each turn honestly. The order of ground to cover: Rust code first, then other languages through their tree-sitter grammars, then data that is not code (logs, JSON, tables, prose), which will likely need its own commands rather than the same ones stretched.

## Current standing against the principles

| Principle | gx version 0 | Next |
|---|---|---|
| 1. Questions | `impls`, `matches`; no way to look up a definition by name | `def` (spec 0001) |
| 2. One round trip | `show` takes one file; no batching | Multi-file `show`, `+` batching (spec 0001) |
| 3. By name | `show` needs the file first | Symbol addressing (spec 0001) |
| 4. Structural context | None | `--why` (spec 0001) |
| 5. Completeness | Says what the budget cut; does not state the scope searched | Scope on every header (spec 0001) |
| 6. Budget | Done for `search`; coarser elsewhere | |
| 7. Guessing | One fixed note on `matches` | |
| 8. Dense, stable | Done | |
| 9. Improvable | One 1,000-line file, no tests | Modules and golden tests (spec 0001) |
