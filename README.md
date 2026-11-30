# agent-native-tools

Are the classic Unix search tools (`grep`, `find`, `sed`) a good fit for AI coding agents, or would tools designed for agents do measurably better? This repository documents an attempt to answer that with measurements instead of intuition.

**Status (2026-11-30):** the hypothesis is not supported. On three repositories, from 109,000 to 1.9 million lines, with questions the tool was not built from, `gx` uses between 4 % more and 15 % fewer search-related tokens than grep, where the target was half. A capable model uses grep economically, including on a large repository. What `gx` does deliver, in every run, is fewer tool calls, and since its second version, answers at least as complete as grep's. With a smaller model it answered 11 questions of 12 exactly where grep answered 9 on one repository; run again on two others, that signal was not found (20 exact answers of 24 with each tool). Results are reported here as they came out. On TypeScript and C#, on 2026-11-30, `gx` did not do better than grep either, by criteria fixed before the run; and two existing tools made for agents, tilth and Probe, used between 1.4 and 2 times grep's search-related tokens on the same questions, for answers no better. On documentation, configuration and a repository of mixed languages the result is the same: 34 exact answers of 36 with each tool. The logs say why: most of what a question costs is the number of calls, which goes with the model and not with the tool.

Since 2026-11-30 the work has gone back to the base: cover everything agents use grep for, on any text file, before tuning anything (section 12). That is done for grep's own ground (section 12) and for three more languages (section 13); the comparison with grep on a repository that is not Rust is next.

## Hypothesis

Tools made for humans assume that reading is cheap and typing is expensive. For an agent the costs are reversed: every line read consumes context, and every call is a round trip. A search tool that returns classified, structured, budgeted results should let an agent answer the same questions with 2x to 10x fewer tokens and tool calls, at equal or better accuracy.

## What we have found so far

### 1. On a mid-sized repository, plain grep is already enough

We wrote 12 questions about [ripgrep](https://github.com/BurntSushi/ripgrep) (about 58,500 lines of Rust, commit `3e85c6c`), in four families: locating a rule, impact of a change, tracing a flow, and proving an absence. Twelve fresh agents, one per question, were given only `grep`, `find`, `sed` and similar tools through a logging wrapper.

| Measure (median per question) | Value |
|---|---|
| Correct answers | 12 of 12 |
| Tool calls | 4 |
| Bytes read from the repository | 11,148 |
| Duration | 20.5 s |
| Tokens per agent | 80,712 |
| of which attributable to searching (estimate) | 6,362 (7.9 %) |

Every "grep trap" we had predicted failed to trap the agent. No command output reached the 30,000-byte truncation limit.

### 2. In this harness, most of the token cost is fixed

A linear fit of tokens against bytes read (r = 0.993 over the 12 runs) gives an intercept of about 74,350 tokens: the agent's own prompt and tool definitions, paid before any search happens. Searching added between 1,462 and 13,672 tokens. A perfect search tool could therefore save about 8 % of the total at the median, not half of it.

### 3. One concrete weakness of the classic tools

At least 3 of the 12 answers cited line numbers that were off by 2 to 15 lines. All three came after reading a range with `sed -n`, which prints no line numbers, so the agent counted lines itself.

### 4. A prototype: `gx`

[`gx`](gx/) is a first version of the search tool we would want as an agent: every line numbered, every match classified (definition, call, reference, import, comment, string) and attached to its enclosing symbol, test code separated from production code, output held to a byte budget, and structural questions answered in one call (`gx impls <Trait>`, `gx matches <Enum>`).

Since then `gx` has stopped being "grep with better output". It is designed from a written account of how an agent reads ([`docs/design/principles.md`](docs/design/principles.md)), and its first spec added look-up by symbol name, several files and commands in one call, and structural context: `gx search <pattern> --why` prints the conditions and early exits that lead to each match. Section 6 measures those additions. A second spec followed from that measurement; see section 7.

On five of the pilot questions, the output of a single `gx` call compared with what the grep agent had read:

| Question | grep agent (bytes, calls) | gx (bytes, calls) |
|---|---|---|
| I1 | 12,214 / 4 | 1,844 / 1 |
| I2 | 4,677 / 2 | 1,274 / 1 |
| I3 | 16,222 / 3 | 1,420 / 1 |
| A2 | 4,022 / 2 | 804 / 1 |
| A3 | 5,545 / 4 | 1,881 / 1 |

That table is an illustration: the commands were chosen by someone who already knew the answers.

### 5. First measurement of `gx` with agents

The same 12 questions, the same model, with `gx` as the agent's only access to the repository. Metrics, threshold and predictions were committed before the run. "Search-attributable tokens" are agent tokens minus the fixed cost of 74,350.

| Metric | grep baseline | gx | Ratio |
|---|---|---|---|
| Correct answers | 12 of 12 | 12 of 12 | |
| Search-attributable tokens, median | 6,362 | 3,044 | 2.09x |
| Search-attributable tokens, total | 69,606 | 50,978 | 1.37x |
| Bytes read, median | 11,148 | 4,572 | 2.44x |
| Tool calls, total | 42 | 50 | 0.84x (more calls) |
| Agent tokens, median | 80,712 | 77,394 | 1.04x |

The pre-registered threshold, a 2x cut in the median, is met narrowly. We do not count it as a 2x gain: the total moved by 1.37x, only two questions reach 2x on their own and both are ones a `gx` command was designed from, three questions cost more with `gx`, and tracing questions did not improve at all (1.07x). These 12 questions are a development set; `gx` was built after reading them. Details in [`bench/results/gx-run-1/`](bench/results/gx-run-1/).

### 6. First measurement on questions the tool was not built from

A second repository (helix, about 109,000 lines), 12 questions written by an agent that knew nothing of `gx`, the tool frozen after its first spec, answers graded blind. Threshold and predictions were pushed before the run.

| On the 11 questions answered in both conditions | grep | gx |
|---|---|---|
| Exact answers | 10 | 6 |
| Partial answers | 1 | 5 |
| Search-attributable tokens, total | 95,579 | 84,440 (1.13x fewer) |
| Tool calls, total | 44 | 38 |
| Duration, total | 370 s | 259 s |
| Agent tokens, total | 866,418 | 867,313 |

The 2x threshold is missed, and `gx` gave less complete answers: it reads less, and what it skipped was sometimes needed. Its gain is real only on absence questions (1.96x). The feature expected to matter most for tracing, `--why`, was used by none of the twelve agents. The one clear advantage is time: the `gx` agents finished in 30 % less time. One grep run produced no answer because the session's permission classifier blocked it three times, so the comparison is on 11 questions, not 12. Details in [`bench/results/heldout-helix-1/`](bench/results/heldout-helix-1/).

### 7. A second version, built from what the agents did

In that run the agents used `gx` the way they use grep: search, then read line ranges. Options and commands they had never seen stayed unused, and four of the six answers that lost a grade lacked something the tool could have put in front of them. The [second spec](docs/specs/0002-small-answers-callers.md) therefore changes defaults instead of adding options:

- a search with at most 10 hit lines is printed in full: comment and string hits listed, conditions and early exits shown;
- a search says which identifiers it matched, or which similar identifiers an exact name left out;
- `gx callers <name>` lists call sites with their conditions, then who calls those callers, and says when a name is shared by several functions instead of guessing;
- a call written inside a macro's arguments is tagged as a call, and `gx matches` sees `Self::` patterns; both were wrong before;
- the help text starts from the question an agent has, not from the list of commands.

Replaying the 38 commands the agents had run successfully on helix, the new build returns 2.7 % more bytes. That is the price of the new defaults when the agent changes nothing in how it works. The helix questions informed this design, so they cannot measure it. Section 8 does, on another repository.

### 8. Second measurement on held-out questions

nushell (about 524,000 lines, five times helix), 12 new questions written by an agent that knew nothing of `gx`, the second version frozen, answers graded blind, everything pre-registered. The measure of cost is now taken only over questions that both conditions answered exactly, so that an incomplete answer cannot pass for a cheap one.

| | grep | gx |
|---|---|---|
| Exact answers, of 12 | 11 | 10 |
| Search-attributable tokens, on the 10 questions exact in both | 156,848 | 133,351 (1.18x fewer) |
| Tool calls, total | 81 | 57 |
| Bytes read, total | 355,596 | 285,152 |
| Duration, total | 430 s | 461 s |

The 2x threshold is missed again. The answers are now as complete as grep's to within one, where the first run had a gap of four; the question set and the repository changed too, so that cannot be credited to the tool alone. `gx callers`, which did not exist before, was used by 5 of the 12 agents from the help text alone.

The ratio is where it was (1.15x on helix by the same measure), and this run shows why. An agent's search cost is proportional to the bytes it reads (r = 0.994). `gx` cut the output of searching by a third. It did not change the reading of source code, about 14,500 bytes per question in both conditions, which is now 64 % of what a `gx` agent reads. `gx show` returns the same lines `sed -n` does. `gx` was also 7 % slower: it has no index and parses every file on each call. Details in [`bench/results/heldout-nushell-1/`](bench/results/heldout-nushell-1/).

### 9. After that run: what reading costs, and a third version

Two ways of making an agent read less source were prototyped before being built, a folded view of functions and reading focused on a name, and tested against the lines the reference answers cite. Both removed bytes and cited lines in the same proportion (26 % for 27 %, 32 % for 34 %), which is no better than cutting at random. They were not built. A reader that asked only for the cited lines would still need about two thirds of the tokens grep needs: on questions of this kind, 2x fewer tokens is out of reach by reading less. The agents already read fairly tightly; the median range they ask for is 26 lines.

What measurement did support went into the [third spec](docs/specs/0003-compact-show-fast-names.md):

- Line numbers cost 2.4 tokens a line, and the padded gutter of `gx show` one token a line more than needed. Printing `<number> <code>` saves 6.6 % of the tokens of source reading and loses nothing. Indentation, by contrast, is almost free in tokens, so byte counts mislead where whitespace is concerned.
- Commands that look a name up no longer parse files that do not contain it. On nushell, replaying the commands of the last run takes 4.8 s instead of 68.6 s.

Both were in the tool for the run of section 10.

A second way of counting cost is written down in [`bench/cost-model.md`](bench/cost-model.md). Each tool call re-sends the agent's context, so cost grows with the number of calls, and `gx` makes fewer. Applied after the fact, that model rates `gx` at 1.29x on nushell where the measure used so far gives 1.18x. It is exploratory.

### 10. Third measurement: a repository of 1.9 million lines

The question was whether the gap widens where grep should struggle. zed (1,887,361 lines), 12 new questions, the third version frozen, everything pre-registered, and a second pass on four questions to see how much a run varies.

| | grep | gx |
|---|---|---|
| Exact answers, of 12 | 11 | 12 |
| Search-attributable tokens, on the 11 questions exact in both | 134,993 | 141,211 (4 % more) |
| Tool calls, total | 75 | 62 |
| Duration, total | 414 s | 362 s |

The gap did not widen; it closed. Grep did not struggle: the agents narrowed their patterns and cut their own output, and no command hit the output limit. On a large repository matches are scattered one per file, and there `gx` prints three lines for a match where grep prints one. Seven of the ten predictions registered before the run were wrong.

Two passes of the same question differ by 10 % at the median. With that noise, the three runs (1.15x, 1.18x, 0.96x) say that `gx` is around 1.0x to 1.2x on tokens. Details in [`bench/results/heldout-zed-1/`](bench/results/heldout-zed-1/).

### 11. The same comparison with a smaller model

Run 10 again with Claude Haiku as the subject, and nothing else changed.

| | grep | gx |
|---|---|---|
| Exact answers, of 12 | 9 | 11 |
| Search-attributable tokens, on the 9 questions exact in both | 202,672 | 212,519 (5 % more) |
| Tool calls, total | 162 | 139 |
| Duration, total | 685 s | 677 s |

On tokens the smaller model gains nothing more than the larger one. It reads nearly twice as much as Sonnet with either tool. On completeness it does better with `gx`, by the margin registered in advance as support for the idea, though one of the two answers rests on an arguable mark. Details in [`bench/results/heldout-zed-1-haiku/`](bench/results/heldout-zed-1-haiku/).

### 12. Back to the purpose: does it cover what agents ask of grep?

After four comparisons the owner asked whether the tool did what it set out to do, replace grep for agents, before being tuned. It did not: built from questions about Rust code, it lacked most of what the subjects of our own runs had used grep for. Two specs closed that, each measured by giving `gx` the 350 distinct grep command lines of the runs, unchanged.

| Build | Returns grep's lines |
|---|---|
| Before | not measurable: `-n` and `-r`, given in most invocations, were taken for a pattern or a path |
| [Spec 0004](docs/specs/0004-grep-perimeter.md): grep's options, context, inversion, file lists, standard input, plain output | 156 of 350 (44.6 %) |
| [Spec 0005](docs/specs/0005-no-silent-misreading.md): patterns in grep's basic syntax, paths that do not exist | 350 of 350 |

The gap after spec 0004 was the pattern syntax. To grep, agents write `a\|b`; to `gx`, without being told, they write `a|b`. So the figure mattered less for agents who know `gx` than what the same analysis showed about them: `gx` ignored a path that did not exist, and in six searches of 189 it dropped a pattern and answered with the rest. The rule that came out of it: whatever is typed gets an answer, and a line beginning with `note:` says so when it was read otherwise than written. Details in [`bench/analysis/perimeter/`](bench/analysis/perimeter/).

### 13. Other languages

`gx` read the structure of Rust only. [Spec 0006](docs/specs/0006-languages.md) gives it TypeScript, JavaScript and C#, through one description per language that every command reads, so that a further language is a table to write.

The spec was written from a Python port of `gx`, first checked against the real tool on Rust, then run on two repositories, angular and jellyfin. The Rust implementation was then compared with it on the same code:

| Compared | Identical |
|---|---|
| Outline of every TypeScript, JavaScript and C# file | 7,808 of 7,808 |
| Tags of searches drawn at random | 400 of 400 |
| Answers of `def`, `callers` and `impls` on names drawn at random | 480 of 480 |

That shows the implementation does what the spec says. Whether it helps an agent on such code has not been measured yet. Details in [`bench/analysis/languages/`](bench/analysis/languages/).

### 14. Speed

A structured answer parses every file it draws on. On a large repository that was seconds for a common name. [Spec 0007](docs/specs/0007-speed.md) does that work on several threads without changing a byte of any output: 24 commands on five repositories go from 63.7 s to 33.2 s on 2 cores, and `def` and `impls` on the largest repository use about 95 MB of memory where they used 850 MB. `callers` still holds about 1 GB there. Details in [`bench/analysis/speed/`](bench/analysis/speed/).

### 15. Outside Rust: angular and jellyfin

The first comparison on code that is not Rust, with criteria written and pushed before the run ([protocol](bench/protocol-three-terrains.md)): for `gx` if it has at least grep's exact answers and a cost at least 1.15 times lower, against if it has fewer exact answers or a higher cost. Twelve questions per repository, Claude Sonnet, blind grading.

| | angular (TypeScript) | jellyfin (C#) |
|---|---|---|
| Exact answers of 12, grep / `gx` | 12 / 11 | 11 / 11 |
| Tool calls, grep / `gx` | 66 / 57 | 56 / 61 |
| Cost that counts calls, grep divided by `gx` | 1.02x | 0.87x |

Both count against `gx`: one exact answer fewer on angular, a higher cost on jellyfin. Grep was not in difficulty: about five commands a question and nearly every answer exact. Details: [angular](bench/results/heldout-angular-1/README.md), [jellyfin](bench/results/heldout-jellyfin-1/README.md).

### 16. Other tools made for agents

Asked whether such tools exist, we had not looked. They do ([prior art](docs/prior-art.md)); the nearest are tilth and Probe, which return the code searched for and not only its place. We ran both on the same two repositories and questions, as commands, with their own help.

| | grep | `gx` | tilth | Probe |
|---|---|---|---|---|
| Exact answers of 24 | 23 | 22 | 23 | 21 |
| Tool calls | 122 | 118 | 283 | 247 |
| Tokens attributable to search | 288,336 | 307,265 | 426,758 | 604,524 |
| Duration | 892 s | 825 s | 1,009 s | 1,541 s |

Neither does better than grep here: answers no better, 1.4 to 1.5 times the search tokens for tilth and about twice for Probe. Their subjects sent one command per call where grep's joined several, and received more text than they needed. Two limits matter: both tools are made to be used as MCP servers and were run as commands, and a model knows grep far better than it knows them. Details: [angular](bench/results/heldout-angular-1-tools/README.md), [jellyfin](bench/results/heldout-jellyfin-1-tools/README.md).

### 17. The smaller model again

The one result in favour of `gx` had come with Claude Haiku on zed (section 11). The 24 questions of section 15 were run again with Haiku, nothing else changed, to see whether the tool helps where the model struggles.

| | angular (TypeScript) | jellyfin (C#) |
|---|---|---|
| Exact answers of 12, grep / `gx` | 10 / 12 | 10 / 8 |
| Tool calls, grep / `gx` | 130 / 139 | 146 / 118 |
| Cost that counts calls, grep divided by `gx` | 0.95x | 1.18x |

It does not: better answers and a higher cost on one repository, the reverse on the other, and over the 24 questions 20 exact answers each (21 for `gx` if an answer its subject failed to record is counted). The result on zed is not found again. What does change with the model is the cost: Haiku makes twice the calls of Sonnet and reads 1.7 to 2 times as much, with either tool. Details: [angular](bench/results/heldout-angular-1-haiku/README.md), [jellyfin](bench/results/heldout-jellyfin-1-haiku/README.md).

### 18. Text that is not code, and mixed languages

The last two terrains of the protocol, where `gx` has nothing but text to work with (Markdown, YAML, Go templates) or structure for one language among several. Twelve questions per repository, Claude Sonnet, blind grading.

| | Kubernetes docs | Helm charts | immich (mixed) |
|---|---|---|---|
| Exact answers of 12, grep / `gx` | 11 / 11 | 12 / 11 | 11 / 12 |
| Tool calls, grep / `gx` | 43 / 52 | 63 / 48 | 96 / 84 |
| Cost that counts calls, grep divided by `gx` | 0.84x | 1.14x | 1.04x |

Against `gx` on the first two, neither for nor against on the third; 34 exact answers of 36 with each tool. On prose grep needs three to four calls a question, half of what it needs on code. On immich no `gx` subject used a structural command. Details: [Kubernetes docs](bench/results/heldout-k8sdocs-1/README.md), [Helm charts](bench/results/heldout-helmcharts-1/README.md), [immich](bench/results/heldout-immich-1/README.md).

### 19. Where the cost is

With the protocol complete and no terrain in favour of `gx`, the logs were read for what a question costs rather than for what a tool prints ([note](docs/design/one-call.md)). Half of what a Sonnet subject spends above its fixed context, and two thirds for Haiku, is that context read again at each call. Printing half as much gives 1.3x at best; one call per question would give 1.75x to 1.95x with Sonnet. The number of calls goes with the model, about five a question for Sonnet and eleven for Haiku on code, whichever tool it has. `gx` was built for the small lever.

### 20. One sentence

If the calls are the cost, how much of a smaller model's calls is habit? Claude Haiku was run again on the 24 questions of section 17 with one sentence more in the prompt, telling it to put its reads and its next search in the same call. Criteria fixed before the run.

| | grep | `gx` |
|---|---|---|
| Tool calls, before and after | 276, 172 | 257, 142 |
| Exact answers of 24, before and after | 20, 20 | 20, 19 |
| Cost that counts calls | 30 % lower | 34 % lower |

Two calls in five disappear, for the same tokens, the same time and, within the rule fixed in advance, the same answers. It is the largest gain measured in this project, and it comes from a sentence that serves grep as well as `gx`. Details: [angular](bench/results/heldout-angular-1-haiku-join/README.md), [jellyfin](bench/results/heldout-jellyfin-1-haiku-join/README.md).

### 21. `gx` against grep, with that sentence

In the run of section 20 `gx` made fewer calls than grep, and its cost passed the threshold on both corpora for the first time. Nothing had been fixed in advance about that comparison, so it was registered and run again: the same 24 questions, Claude Haiku, both prompts with the sentence, this time on the owner's machine (macOS).

| | grep | `gx` |
|---|---|---|
| Exact answers, angular and jellyfin | 10 and 11 | 12 and 9 |
| Tool calls | 77 and 79 | 77 and 59 |
| Cost that counts calls, grep / `gx` | | 0.97x and 1.22x |

Not confirmed: by the criteria both corpora count against `gx`, angular on cost and jellyfin on answers. Over the 24 questions the exact answers are 21 each and `gx` makes 13 % fewer calls. The grep of macOS, which lacks some options of GNU's, cost grep no call: a rule registered for that case found none. Details: [angular](bench/results/heldout-angular-1-haiku-join-2/README.md), [jellyfin](bench/results/heldout-jellyfin-1-haiku-join-2/README.md).

### 22. Three passes on jellyfin

In every run on jellyfin with Claude Haiku, `gx` had made fewer calls than grep and had fewer exact answers, one pass each time. Chance, or the tool? The twelve questions were run three more times, with a rule fixed in advance: `gx` loses answers if it has at least three fewer over the 36 and is ahead in no pass.

| | grep | `gx` |
|---|---|---|
| Exact answers of 36 | 30 | 25 |
| Per pass | 10, 9, 11 | 9, 9, 7 |
| Tool calls | 217 | 189 |

By that rule `gx` loses answers on this corpus, for 13 % fewer calls and the same tokens. Half of the ten answers it loses lack something one more search would have given, against one of grep's five; three of the ten rest on marks a grader hesitated over. angular shows the opposite the same day. Details: [three passes](bench/results/heldout-jellyfin-1-haiku-passes/README.md).

## What this does and does not show

- It does not show that agent-native tools are useless, nor that they work. Accuracy is at the ceiling on this benchmark, search is a small share of the cost, and the only measured gain is on questions the tool was designed from.
- Each run is one pass per question, so variance is unknown.
- Answers were graded by the same model that wrote the reference answers, knowing them (not blind). The reference answers were verified by reading the source at the pinned commit, and have not yet been reviewed by a second person. Two of them (I1, I3) make claims about what stops compiling and were not checked by compiling.
- The raw text of the 12 baseline answers was not archived; only the wrapper logs and the grading notes are in this repository. Answers of later runs are archived verbatim.
- The wrapper wrongly refused one command (a `2>/dev/null` redirection) during question I1, costing that agent one call.

## Next steps

The owner's order of work since 2026-11-30: cover what agents use these tools for, then measure, then optimise.

1. Cover grep's ground on any text file. Done: [spec 0004](docs/specs/0004-grep-perimeter.md) and [spec 0005](docs/specs/0005-no-silent-misreading.md).
2. Structure for languages other than Rust. Done for TypeScript, JavaScript and C#: [spec 0006](docs/specs/0006-languages.md).
3. A comparison with grep on repositories that are not Rust. Done on TypeScript and C#, with two other tools beside `gx` and with a smaller model (sections 15 to 17). Text that is not code and a repository of mixed languages are done too (section 18); the [protocol](bench/protocol-three-terrains.md) is complete.
4. Then optimise. Started with speed ([spec 0007](docs/specs/0007-speed.md)); the memory of `callers` is next. After the comparison: a denser output where matches are scattered, a direct answer to "who overrides this method", and the question of answers that resolve types, which is set aside until then ([design note](docs/design/semantic.md)).

## Repository layout

| Path | Content |
|---|---|
| [`gx/`](gx/) | The tool (written in Rust, with tree-sitter); reads Rust, TypeScript, JavaScript and C# |
| [`bench/`](bench/) | Protocol, the logging wrapper, the agent prompt, the questions and the results |
| [`docs/research-log.md`](docs/research-log.md) | Dated log of what was tried and what came out |
| [`docs/design/principles.md`](docs/design/principles.md) | What `gx` is for: how an agent reads, the design principles, and how progress is measured |
| [`docs/specs/`](docs/specs/) | Specs handed from the research lead to the Rust implementer |
| [`scripts/tour.sh`](scripts/tour.sh) | Builds `gx` and shows its answers on a project of yours |
| [`scripts/bench-setup.sh`](scripts/bench-setup.sh), [`bench/RUNNING.md`](bench/RUNNING.md) | Fetch the corpora and run the benchmark from a clone |
| [`docs/handover.md`](docs/handover.md) | Where the project stands and what is open |
| [`AGENTS.md`](AGENTS.md) | Rules for the AI agents working here: who does what, and research integrity |

## Who made this

Research by Falone Kouadio Willy, carried out with Claude (Anthropic's AI models). Everything in the initial commit, `gx` included, was written by Claude Fable. Since 2026-11-29 the work is split: Claude Fable does the research and the documents, Claude Opus 5.5 writes the Rust code. See [`AGENTS.md`](AGENTS.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
