# Research log

Entries are in chronological order. Each one records what was done, what came out, and what it changed.

## 2026-11-29 — Framing

**Question.** AI agents inherited `grep`, `find` and `sed`. Are those tools suited to how an agent works, and could purpose-built tools multiply an agent's effectiveness?

**Starting position.** A 1000x gain is not credible: beyond a point the bottleneck is reasoning and verification, not the tool. A 2x to 10x gain in tokens, tool calls and reliability on some tasks looked plausible, for one reason: these tools were designed for a reader for whom reading is free and typing is costly, and an agent is the reverse.

**Expected sources of gain.**

- Meaning instead of lines: "who calls this method" from the syntax tree, not 200 textual matches to sort.
- Budgeted output: ranked, deduplicated results inside a token limit.
- Composed queries: one call returns the definition, the uses and the tests.
- A persistent index, so the repository is not rediscovered every session.

**Decision.** Measure before building. Three conditions to compare:

- A: `grep`, `find` and file reading.
- B: A plus semantic tools (rust-analyzer).
- C: B plus token-budgeted output.

The success threshold was fixed in advance: at least 2x fewer tokens at equal or better accuracy, otherwise the idea is dropped.

## 2026-11-29 — Pilot question set

**Target.** ripgrep 16.0.0 plus two commits, pinned at `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f`. About 58,500 lines of Rust in ten crate directories. Rust was chosen because traits, generics and macros make text search weaker in principle: the text does not say which implementation is called.

**Questions.** 12 pilot questions out of a planned 30, three per family:

- Localisation: find where a rule or decision is coded.
- Impact: list what a change breaks or forces to change.
- Tracing: follow a flow end to end across crates.
- Absence: prove that something does not exist or is not used.

Each has a reference answer with `file:line` evidence, re-read against the pinned commit, and a written prediction of why grep should struggle. One question (A2) is a control where grep is expected to do perfectly. See [`bench/questions/pilot-ripgrep.md`](../bench/questions/pilot-ripgrep.md).

**Known gaps.** The reference answers were written and checked by one author and not reviewed by a second person. I1 and I3 claim which code stops compiling; that was established by reading, not by compiling.

## 2026-11-29 — Baseline, condition A

**Setup.** Twelve fresh agents, one per question, none of which had seen the reference answers. Model: Claude Sonnet, chosen to limit cost. One pass per question. Their only access to the repository was [`bench/tools/bx`](../bench/tools/bx), a wrapper that allows a fixed list of read-only commands, truncates output at 30,000 bytes and logs every command with its output size. Prompts were in French; the template is in [`bench/prompts/`](../bench/prompts/).

**Compliance.** In every run the number of logged commands was at least the number of tool calls the agent made, so no agent reached the repository outside the wrapper. The clone was unmodified afterwards.

**Result.** 12 correct answers out of 12.

| Measure | Median | Range |
|---|---|---|
| Tool calls | 4 | 2 to 6 |
| Bytes read | 11,148 | 2,879 to 26,040 |
| Tokens per agent | 80,712 | 75,812 to 88,022 |
| Duration | 20.5 s | 11.5 to 34.5 s |

Totals over the 12 runs: 42 tool calls, 136,188 bytes read, 961,806 tokens, 233 s.

**Fixed versus variable cost.** Tokens fit bytes read almost linearly (r = 0.993, slope 0.51 token per byte, intercept about 74,350 tokens). The intercept is the agent's own prompt and tool definitions in this harness. Search-related tokens, taken as the total minus the intercept, ranged from 1,462 to 13,672, median 6,362, which is 7.9 % of the median total.

**What went wrong for grep.** At least three answers gave line numbers off by 2 to 15 lines (I3, T2, A3). In each case the agent had read the code with `sed -n a,bp`, which prints no line numbers.

**What went wrong for the bench.** The wrapper refused one legitimate command in I1 because it contained `2>/dev/null`. No output was truncated in any run.

**Reading of the result.** The hypothesis is not supported on this bench. All predicted traps failed. Accuracy has no headroom, and a perfect search tool could remove about 8 % of the tokens. The claim that grep would be clearly weaker on Rust did not hold at this scale. The bench is too easy; writing 18 more questions on ripgrep would teach nothing.

**Grading caveat.** Grading was done by the author of the reference answers, with those answers in view.

## 2026-11-29 — gx v0

**What was built.** A Rust command-line tool using tree-sitter, written from what had been missing during the session: numbered lines everywhere, matches classified and attached to their enclosing symbol, test code recognised and listed last, identical lines collapsed, a byte budget that reports what was left out, and one-call structural queries (`impls`, `matches`, `outline`, `show`). See [`gx/`](../gx/).

**Check.** On questions I1, I2, I3, A2 and A3 the output of one `gx` call agrees with the reference answers. `gx impls Matcher` also confirmed the reference line range for A3 (315-374) where the grep agent had reported 389.

**Volume.** Summed over those five questions, the grep agents read 42,680 bytes in 15 calls; the five `gx` outputs total 7,223 bytes in 5 calls, about 6x less.

**Why this is not a result yet.** The commands were chosen knowing the answers. `impls` and `matches` were designed after seeing I1, A3 and I3, so they fit those questions by construction. No agent has used `gx`. And since search was 8 % of the token cost in the baseline, a 6x cut in bytes read would move the total by a few percent.

**Limit by design.** `gx` reads syntax, not types. T3 (which `Matcher` implementation actually runs in `search_path`) is out of its reach; that needs rust-analyzer.

## 2026-11-29 — Division of work between models

**Decision (project owner).** From now on, plans, scientific and algorithmic research, analysis and every document are done by Claude Fable; the Rust source of the tools is written by Claude Opus 5.5. The rules are in [`AGENTS.md`](../AGENTS.md).

**Basis.** The owner judges Opus 5.5 the best suited to writing Rust. This project has no measurement for or against that; it is recorded as a decision. `gx` version 0 was written by Fable before the rule.

**What the split is expected to fix.** Two weaknesses already noted in this log come from one agent holding every role: `gx impls` and `gx matches` were designed after seeing the questions they were then tried on, and the baseline was graded by the author of the reference answers. With the split, the implementer builds from a spec and does not read the benchmark questions, and the rules add a held-out question set, archived raw answers and blind grading where possible.

**Costs to watch.** The spec becomes the bottleneck: an ambiguous spec produces the wrong tool. Each handoff starts an agent cold. And the rules are conventions, not a technical lock.

## 2026-11-29 — Pre-registration: gx run 1 on the pilot set

Written and committed before the run.

**What is run.** The same 12 pilot questions, the same model (Claude Sonnet), one fresh agent per question, one pass. The agent's only access to the repository is `gx` (version 0, initial commit), through the same wrapper with the allow-list set to `gx` alone. Prompt: [`bench/prompts/condition-gx.fr.txt`](../bench/prompts/condition-gx.fr.txt), which includes the output of `gx help`.

**This is a development set, not a test.** `gx` was designed after these questions were written. `impls` came from I1 and A3, `matches` from I3, and the classification and test detection in `search` from I2, A1 and A2. A gain measured here says the tool fits these questions. A claim that `gx` helps in general needs questions that played no part in its design.

**Metrics.**

- Correctness against the reference answers, same grades as the baseline.
- Bytes read: output delivered to the agent, summed from the wrapper log.
- Tool calls reported by the harness, minus the one call that records the answer.
- Search-attributable tokens: agent tokens minus 74,350, the fixed cost estimated on the baseline. The same constant is used for both conditions, so the longer gx prompt is charged to gx.
- Total agent tokens and duration, for the record.

**Why not total tokens.** Total tokens cannot halve on this bench. With 74,350 of a median 80,712 tokens fixed, a search that cost nothing would give 1.09x.

**Threshold for "2x on the development set".** Median search-attributable tokens at or below 3,181 (half of the baseline's 6,362), with correctness not below the baseline's 12 of 12.

**Predictions.**

| Metric | Baseline median | Predicted with gx |
|---|---|---|
| Correct answers | 12 of 12 | 11 or 12; T3 is the most at risk, since gx does not resolve types |
| Bytes read | 11,148 | 2,800 to 5,600 (2x to 4x less) |
| Tool calls | 4 | 2 to 3 |
| Search-attributable tokens | 6,362 | 2,500 to 4,200 (1.5x to 2.5x less) |
| Total tokens | 80,712 | 3 % to 6 % less |

**Differences from the baseline protocol.** The subject records its answer with `bench/tools/answer` and ends with a single word, so that answers are archived verbatim; the baseline subjects gave the answer as their final message and it was not archived. This adds one tool call, which is subtracted, and a few seconds of duration, which is not corrected. Grading is again done by the author of the reference answers, not blind.

## 2026-11-29 — gx run 1: result

Full tables: [`bench/results/gx-run-1/`](../bench/results/gx-run-1/).

**Result.** 12 of 12 correct. Median search-attributable tokens 3,044 against 6,362 for the baseline, 2.09x. The pre-registered threshold (3,181) is met.

**Why this is not yet "2x".** The median hides the spread. Summed over the twelve questions the gain is 1.37x. Two questions reach 2x on their own, I3 (5.35x) and A3 (2.13x), and both are questions a `gx` command was built from. Three cost more with `gx` than with grep: L1 (0.69x), T3 (0.86x), T1 (0.98x). The agents made 50 tool calls in total against 42. The threshold should have been set on the total as well as the median; that is a flaw in the pre-registration, not a reason to move the goalposts after the fact, so both figures are reported.

**Predictions against outcome.**

| Metric | Predicted | Observed |
|---|---|---|
| Correct answers | 11 or 12, T3 at risk | 12; T3 correct, by reading the code |
| Bytes read, median | 2,800 to 5,600 | 4,572 |
| Tool calls, median | 2 to 3 | 3 |
| Search-attributable tokens, median | 2,500 to 4,200 | 3,044 |
| Total tokens, median | 3 % to 6 % less | 4.1 % less |

Not predicted: more tool calls in total, and no gain at all on tracing.

**By family.** Impact 2.32x, absence 1.62x, localisation 1.33x, tracing 1.07x. Tracing is 41 % of the baseline's search cost and `gx` does nothing for it: following a flow is reading code, and the agents made many small `show` calls (T1: 11 calls and 28,230 bytes, against 6 calls and 26,040 bytes with grep).

**Other observations.**

- The three line-number errors of the baseline did not recur.
- Agents did not always pick the cheapest command. On I1 the agent used three calls and 5,067 bytes where one `gx impls Sink` (1,844 bytes) was enough.
- `gx search` on a single file misses the `#[cfg(test)] mod x;` declaration made in another file, so it reports test code as production. Seen during a smoke test, to be fixed through a spec.

**What follows.** The tool needs something for tracing before a second run is worth its cost, and any claim of 2x needs questions that had no part in the design.

## 2026-11-29 — A change of target: design for the reader, not for the number

**Decision (project owner).** `gx` is not to be a better grep judged on one ratio. It is to be the tool an agent would design for itself, built and improved by agents. The 2x gain stays as a floor. The owner also wants it tested at large scale and extended, in time, to data other than code.

**What changes.**

- Design starts from a written description of how an agent reads, in [`docs/design/principles.md`](design/principles.md): nine principles, each tied to something observed in the runs. Every spec names the principles it serves.
- Evaluation becomes a ladder. Golden tests, corpus robustness, accuracy against compiler ground truth and replay of recorded sessions need no model calls and can run on thousands to millions of inputs. Agent runs stay small, at about 80,000 tokens each, and are kept for held-out questions.
- "The perfect tool for every kind of data" is not something that can be reached or verified, and it is not claimed as a goal. The goal is a loop that keeps improving the tool and reports each turn honestly.

**First step.** [Spec 0001](specs/0001-names-context-batching.md): look-up and reading by symbol name, several files and several commands in one call, structural context (`--why`: the conditions and early exits that lead to a line), the scope searched on every header, and a test harness with the code split into modules. Two defects found on the way are fixed by the same spec: test files declared in another file, and `^`/`$` not anchoring to lines.

**The idea worth watching.** `--why` replaces context by distance (the lines around a match) with context by structure (the path of conditions to it). On the fixture it turns "under what conditions is this line reached" into three or four lines. Whether agents use it, and whether it helps on tracing, is unknown until it is measured on questions that did not inform it.

## 2026-11-29 — Spec 0001 implemented and accepted

**Who did what.** The spec was written by Claude Fable; the Rust was written by a Claude Opus 5.5 subagent on the branch `impl/0001-names-context-batching`, in seven commits, without reading the benchmark questions. This is the first change made under the rules of `AGENTS.md`.

**Acceptance.** Formatting, build and tests pass with no warning (26 golden tests). All 12 examples of the spec were reproduced byte for byte by a script independent of the implementer's tests. On the ripgrep sources, `search` without `--why` differs from version 0 only by the scope suffix on its header.

**What the handoff showed.** The implementer came back with 15 points where the spec left a choice, two of them real defects in the spec: it contradicted itself on closures, and it did not say what happens when one line is both a condition and a guard. The implementer picked a behaviour for each, did not pin it with a test, and reported all of them. The rulings are at the end of the spec. The cost: about 200,000 tokens and 14 minutes for the implementer.

**Not yet known.** Whether any of this helps an agent. `--why` and `def` came from the tracing and localisation questions of the pilot set, so those questions cannot judge them. The next measurement needs a held-out question set.

## 2026-11-29 — Pre-registration: grep against gx on a held-out set

Written and pushed before the run.

**Target.** helix, pinned at `1a3fdfda6dfdda4567af6093a6249bb2bb422fc6`: about 109,000 lines of Rust in 252 files and 15 crates, twice the size of ripgrep. `gx` had never been run on it before today.

**Questions.** [`bench/questions/heldout-helix-1.json`](../bench/questions/heldout-helix-1.json): 12 questions, three per family, each with a reference answer, evidence and a list of key points. They were written by a Claude Fable agent that was told nothing about `gx`, had no access to this repository and was forbidden to use the tool. The research lead checked that every evidence reference exists and re-derived six of the reference answers (I1, I2, I3, A1, A2, A3) from the code. Nothing in `gx` was designed from these questions.

**Tool under test.** `gx` as merged from spec 0001, at the commit that carries this entry. It is frozen for the run. Two weaknesses were seen while checking the references and are deliberately left unfixed: `gx matches` does not see patterns written with `Self::` (it finds two of the three sites of I3), and `gx def` has no output budget (`gx def new` returns 18 KB on this repository).

**Conditions.** Same model (Claude Sonnet), one fresh agent per question, one pass.

- grep: `grep`, `find`, `sed` and similar, through `bench/tools/bx`. Prompt: `bench/prompts/condition-grep-v2.fr.txt`.
- gx: `gx` only, through the same wrapper. Prompt: `bench/prompts/condition-gx-v2.fr.txt`, which includes the output of `gx help`.

Both conditions now follow the same protocol: the subject reads its prompt from a file, works through the wrapper, and records its answer with `bench/tools/answer`. The wrapper no longer refuses `2>/dev/null`.

**Fixed cost.** Measured, not fitted: one calibration agent per condition receives the same prompt with the question replaced by an instruction to record an answer at once without searching. Search-attributable tokens are agent tokens minus the calibration of the grep condition, for both conditions, so that the longer gx prompt is charged to gx.

**Grading.** By a separate agent that receives the 24 answers in shuffled order under neutral labels, with the key points, and is not told which condition produced which. An answer is `exact` when every key point is right, `partial` when at least half are, `wrong` otherwise.

**Threshold for "2x".** Search-attributable tokens summed over the 12 questions at least 2.0 times lower with gx than with grep, and at least as many `exact` answers with gx as with grep. The median is reported but does not decide.

**Predictions.**

| Metric | Prediction |
|---|---|
| Exact answers, grep | 8 to 11 of 12: the questions are harder than the pilot's |
| Exact answers, gx | 7 to 11 of 12; I3 at risk because of the `Self::` blind spot |
| Search-attributable tokens, total | 1.2x to 1.7x lower with gx: below the threshold |
| Bytes read, total | 1.5x to 2.5x lower with gx |
| Tool calls, total | Within 20 % of each other |
| Use of the new features | `def` and `show` by name by most gx agents; `--why` and `+` by fewer than half |

The research lead expects the threshold to be missed. Tracing is still mostly reading, and nothing in spec 0001 reduces reading itself.

**After the run** these questions stop being held out: whatever is learned from their logs will inform the next spec, and the next evaluation needs a new set.

## 2026-11-29 — Held-out run 1: result

Full tables: [`bench/results/heldout-helix-1/`](../bench/results/heldout-helix-1/).

**Result.** The threshold is missed on both criteria. On the nine questions answered in both conditions, `gx` used 1.19x fewer search-attributable tokens than grep (80,041 against 67,466; threshold 2.0x), and gave 5 exact and 4 partial answers where grep gave 8 exact and 1 partial. Graded blind.

**The comparison is incomplete.** Three grep runs (L1, I3, T3) have no answer: the permission classifier of the session running the bench blocked their first command, twice. They were not launched a third time. The run also had to be split in two batches with different fixed costs, each calibrated separately.

**What it says about gx.**

- It reads less and answers less. The grades it lost were lost on steps the answer skipped, not on errors.
- Its gain is in absence questions (1.96x). Tracing gained 1.21x; localisation and impact cost slightly more than with grep.
- `--why` was used by no subject, `def` and `show` by name by two of twelve. `+` batching was used by ten.
- Total agent tokens are unchanged (0.99x): the fixed cost dominates, as on the pilot.

**What it says about the method.**

- The prediction that the threshold would be missed held. The predictions about which features agents would adopt were wrong in both directions.
- A feature that exists is not a feature that is used. The subjects learn the tool from about 1,400 bytes of help text, once. Designing a capability and getting an agent to reach for it are two separate problems, and spec 0001 only addressed the first.
- Fewer bytes read is not a goal in itself. The measure that matters is cost at equal completeness, and the bench now shows the two can pull apart.

**Decisions left to the owner.** Whether to obtain the three missing grep answers, which needs the bench commands to be allowed in the session's permissions. And whether `CLAUDE.md` should name the bench-subject role, which `AGENTS.md` defines but the summary omits; some subjects read the summary as telling them to stop.

**These questions are no longer held out.** The next evaluation needs a new set.

## 2026-11-29 — Held-out run 1: the missing answers, and the direction after it

**Owner's decisions.** Obtain the three missing grep answers; correct `CLAUDE.md` so that it names the bench-subject role; and take the direction proposed below.

**Third batch.** After the correction (commit `2626403`), the three blocked subjects were launched again with a calibration run (73,850 tokens). L1 and T3 answered. I3 was blocked a third time on its first command and is left without a grep answer. The two new answers were graded blind by a second grader, with the gx answers to the same questions mixed in; on those the second grader agreed with the first.

**Result on eleven paired questions.** Search-attributable tokens: 95,579 for grep against 84,440 for `gx`, 1.13x (it was 1.19x on nine). Grades: grep 10 exact and 1 partial, `gx` 6 exact and 5 partial. Duration 370 s against 259 s. Total agent tokens equal to within 0.1 %. Both new grep answers were exact, and on both the `gx` subject had spent about as much or more, so the completed comparison is less favourable to `gx` than the partial one.

**Assessment.** With this model and repositories of this size, 2x on search-attributable tokens at equal completeness is not within reach by trimming output. The arithmetic: grep spends about 8,700 tokens per question on searching, so 2x means answering in about 4,300, and the `gx` subjects needed 7,700 while leaving steps out. The spend is in the number of hops an agent makes to follow a chain, and in re-reading, not in the size of each reply. The only family where `gx` approaches 2x is the one where a single command answers the whole question (absence). A gain of that size on tracing needs the same thing: one command that returns the chain.

What `gx` did deliver is speed, 1.43x less wall-clock time, which the pre-registration listed as secondary.

**Direction.** Stop adding commands that agents must discover. Three changes, to be written as spec 0002:

1. Defaults instead of options. Structural context (`--why`) is printed without being asked when the result set is small enough to afford it.
2. The tool says what to run next. One `next:` line at the end of a reply, naming the command that continues from this result, where there is an obvious one.
3. `gx callers <name>`: who calls this, by name, with the enclosing symbol and the condition under which the call happens. Then, as a separate spec, a call-path command for tracing.

**Change of measure.** The primary metric becomes search-attributable tokens over the questions graded exact in both conditions, reported with the number of such questions. An answer that skips a needed step no longer counts as a cheaper answer. This will be pre-registered with a new held-out set before the next run.

## 2026-11-29 — Spec 0002 implemented and accepted

[Spec 0002](specs/0002-small-answers-callers.md), written by the research lead and implemented by Claude Opus 5.5 (about 192,000 tokens, 12 minutes), merged after acceptance. What it changes is listed in the spec; the review and the rulings on the 13 points the implementer raised are at its end.

**One decision reversed while writing the spec.** The direction entry above announced a `next:` line at the end of replies. It is not in the spec. A hint on every reply costs bytes on every reply, and nothing measured says agents would follow it. The help text, which the agent reads once, now starts from the question ("Who calls a function, and when?") and names the command. Where a reply is a dead end or was cut, the tool does say what to run next.

**Three defects found by running the tool on a scratch fixture**, none of them seen by the bench: calls inside macro arguments tagged `ref`; `gx matches` blind to `Self::` patterns, so that it could report "0 break" for an enum whose own `impl` has an exhaustive match; and `gx show <file>` refusing to show a file. The first two are wrong answers, which matter more than missing features.

**Replay, on the development set.** The 38 commands that the `gx` subjects ran successfully on helix (39 logged, one had failed), run again with both builds: 146,371 bytes before, 150,264 after (+2.7 %). So an agent that changes nothing in its habits pays slightly more.

**What the new build prints for the points the answers had lost**, checked by hand on helix:

- T1, the function skipped in the middle of a chain: `gx callers get_diff_base` returns the three definitions and the four production call sites, the skipped one included, in 1,424 bytes and 0.57 s.
- A1, the comment that was counted and not listed: `gx search fully_trusted` now lists it with its line.
- I2 and I3, the namesakes never mentioned: the searches for `find_workspace` and `FileChange` now carry a line naming `find_workspace_in`, `FileChangeType`, `FileChanged`.
- T2 and one point of T3 (who consumes a channel, who dispatches an event) are not addressed; following a value is out of scope of this spec.

None of this is a measurement. These are the questions the design was drawn from, so they can only show that the tool does what it was built to do. Whether an agent uses it that way is the next run's question.

**Next.** A new held-out set on a third repository, larger than helix, with the measure announced above: search-attributable tokens over the questions graded exact in both conditions. To be pre-registered before any run.

## 2026-11-29 — Pre-registration: grep against gx (spec 0002) on a second held-out set

Written and pushed before any subject was launched.

**Target.** nushell, pinned at `85a3d9a9ed5c0abd81238cbe08a63d8794d5cb14`: about 524,000 lines of Rust in 2,015 files and 49 crates, close to five times helix. Before today `gx` had never been run on it; the research lead ran three commands on it to time the tool (see below).

**Questions.** [`bench/questions/heldout-nushell-1.json`](../bench/questions/heldout-nushell-1.json), SHA-256 `2c8b148e…d9746`: 12 questions, three per family, with reference answers, 62 key points and evidence. Written by a Claude Fable agent from the prompt in [`bench/prompts/question-author.en.txt`](../bench/prompts/question-author.en.txt): it was told nothing about `gx`, was forbidden to open this repository, and was told that a key point must be something the question, as worded, asks for. That last rule is new; in the first set some key points were side remarks, and two grades were lost on them.

The research lead checked that all 385 file references in the file exist and are in range, and re-derived six reference answers (I1, I2, I3, A1, A2, A3) with plain text search. The other six were not re-derived. The author flagged one step of T2 as resting on a single reading.

**Tool under test.** `gx` as merged from spec 0002, binary SHA-256 `069d812a…c3d6`, frozen for the run. Known and left as they are: `gx` has no index, so on this repository `search` takes about 0.3 s and `callers` about 2.7 s, against 0.02 s for a recursive grep; and the two gaps recorded in the review of spec 0002.

**Conditions.** As in the first held-out run: Claude Sonnet, one fresh agent per question and condition, one pass; the grep condition with `bench/prompts/condition-grep-v2.fr.txt`, the gx condition with `bench/prompts/condition-gx-v2.fr.txt` carrying the new help text. The gx prompt is 1,464 bytes longer.

**Batches.** Two batches of 14 agents, launched the same way, each with six questions in both conditions and one calibration agent per condition: batch 1 is L1, L2, I1, I2, T1, A1; batch 2 is L3, I3, T2, T3, A2, A3. A subject that is blocked by the session's permission classifier, or that fails to record an answer, is launched once more, in a later batch with its own calibration, and not again.

**Fixed cost.** As before: search-attributable tokens are agent tokens minus the grep calibration of the same batch, for both conditions.

**Grading.** Blind, by a separate Claude Fable agent, from a pack built by [`bench/tools/grading_pack.py`](../bench/tools/grading_pack.py): answers shuffled under neutral labels, tool names masked. `exact` when every key point is right, `partial` when at least half are, `wrong` otherwise.

**Analysis.** [`bench/tools/analyze.py`](../bench/tools/analyze.py), committed with this entry. Run on the first held-out run it gives back the published figures.

**Primary measure, changed as announced.** Search-attributable tokens summed over the questions graded `exact` in both conditions, grep divided by gx, reported with the number of such questions. By this measure the first held-out run, with the tool of spec 0001, gave 1.15x on 6 questions.

**Threshold for "2x".** That ratio at least 2.0, on at least 6 questions, with at least as many `exact` answers for gx as for grep among the questions answered in both conditions. With fewer than 6 questions in the set, the result is reported as inconclusive on cost, whatever the ratio.

**What spec 0002 is expected to change, and how it will be judged.** The spec was written to close the gap in completeness, not to cut tokens. Its test is therefore the number of exact answers: in the first run gx had 6 exact where grep had 10.

**Predictions.**

| Metric | Prediction |
|---|---|
| Exact answers, grep | 7 to 10 of 12 |
| Exact answers, gx | 7 to 10 of 12, within 2 of grep either way |
| Primary ratio | 1.0x to 1.4x: threshold missed |
| Ratio over all paired questions | 1.0x to 1.4x |
| Tool calls, total | 10 % to 30 % fewer with gx |
| Bytes read, total | between 0.9x and 1.3x |
| Duration, total | 1.1x to 1.4x shorter with gx, despite slower commands |
| Truncated output | at least one grep command reaches the 30,000-byte limit; no gx command does |
| `callers` | used by at least 4 of the 12 gx subjects |
| `show` by name | used by at least 4 |
| `+` batching | used by at least 9 |
| `--brief` | used by none |

The research lead expects the cost threshold to be missed again, and expects the gap in exact answers to close. If gx again has 3 or more exact answers fewer than grep, the direction of spec 0002 has failed.

**After the run** these questions stop being held out.

## 2026-11-29 — Held-out run 2: result

Full tables: [`bench/results/heldout-nushell-1/`](../bench/results/heldout-nushell-1/).

**Result.** On the 10 questions graded exact in both conditions, `gx` used 1.18x fewer search-attributable tokens than grep (156,848 against 133,351). The threshold of 2.0x is missed, as predicted. Exact answers: 11 of 12 for grep, 10 for `gx`. Tool calls 81 against 57, bytes read 355,596 against 285,152, duration 430 s against 461 s. All 24 subjects answered and none was blocked by the permission classifier, which had stopped five in the first run.

**Completeness.** The gap is 1 where it was 4. This run cannot attribute that to spec 0002: the question author also worked under a new rule (a key point must be asked for by the question), and the repository changed. The pre-registered failure condition, 3 or more exact answers fewer than grep, did not occur.

**Cost.** Unchanged: 1.15x on helix with the first version, 1.18x here. Three predictions were wrong. `gx` was 7 % slower in total, not faster: without an index it parses 2,015 files on every call. `show` by name was used by 2 subjects, not 4 or more. And 5 subjects passed `--brief`, which was predicted to be used by none: they asked for less than the new default gives.

**Why the ratio does not move.** Search-attributable tokens are a linear function of bytes read: 2,637 + 0.44 per byte, r = 0.994 over the 24 runs. Replaying the logged commands one by one shows where those bytes are. Grep subjects read about 150,000 bytes of search output and 169,000 bytes of source. `gx` subjects read 97,000 bytes of search output and 177,000 bytes of source. So `gx` has cut what searching returns by a third, and has not touched what reading costs, which is now 64 % of its total. Both conditions read about 14,500 bytes of source per question.

This corrects the assessment made after the first run, which placed the cost in the number of hops. The number of calls fell by 30 % here and tokens did not follow. The cost is in the lines of source an agent pulls into its context to be sure of its answer.

**What follows for the tool.** A third version has to make reading cheaper, since nothing else is large enough. Three candidates, none designed yet:

1. A view of a function that keeps its signature, its control flow and its calls, and folds the rest, with the folded ranges named so that they can be opened.
2. Reading focused on a name: the lines of a function that concern one identifier, with the conditions around them, instead of the whole body.
3. An index, so that the tool is not slower than grep. This is about time, not tokens.

A fourth, smaller: a `+` segment that starts with a target and no command should be read as `show`; one subject lost a call to that.

**What follows for the method.** With one pass per question, 1.15x and 1.18x cannot be told apart, and a change of 10 % would not be seen. Before the next comparison, the variance between passes has to be measured on a few questions.

**These questions are no longer held out.**

## 2026-11-29 — Reading cheaper: prototypes, and a ceiling

The owner agreed to a spec 0003 built on two ideas from the previous entry: a folded view of functions, and reading focused on a name. Before writing it, both were prototyped in Python and tested offline on the nushell run, now a development set. Neither passed. The spec was not written. Scripts: [`bench/analysis/reading/`](../bench/analysis/reading/).

**The yardstick.** The reference answers cite 1,840 lines of source as evidence. The `gx` subjects asked `show` for 3,321 distinct lines. 1,265 lines are in both: 38 % of the lines read are cited lines, and `show` covered 69 % of what is cited. A view is worth building if it removes a larger share of bytes than of cited lines.

| Prototype | Bytes removed | Cited lines hidden |
|---|---|---|
| Fold blocks nested two levels deep in functions over 30 lines | 26 % | 27 % |
| Keep the lines matching what the subject had searched for, with their statements and conditions | 32 % | 34 % |
| Fold whole functions that match none of the subject's patterns | 4.0 % of lines | 0.9 % |

The first two are no better than cutting at random: what they hide is cited as often as what they keep. The third is selective and small. For scale, 26.5 % of the lines read lie in functions that no reference answer cites; that is the most a perfect function-level selector could remove.

The yardstick is harsh on folding: a reference cites a whole function where the fact may sit in five of its lines. It cannot prove these views useless. It does show there is no evidence for building them, and an agent that has to reopen a fold pays for the folded view and for the full one.

**A ceiling.** Suppose a reader that asks only for cited lines and nothing else. It would read 55 % of the source the `gx` subjects read, and by the fit of the previous entry its search-attributable tokens would be about 1.5 times lower than grep's. On questions that ask where and how the code does something, with the evidence, about 1.5x is the bound for reading less, with a tool nobody knows how to build. 2x is not within reach on this kind of question by this measure. The agents already read fairly tightly: the median range they ask for is 26 lines.

**What line numbers and indentation cost.** Five fresh agents were each given the same 428 lines of source (four `show` ranges) in a different rendering; the difference in harness tokens is the cost of the rendering. With an empty file the agent used 72,863 tokens.

| Rendering | Bytes | Tokens for the content | Against today |
|---|---|---|---|
| As `gx show` prints today (number padded to 5, two spaces) | 18,357 | 6,513 | |
| Number, one space, code | 16,930 | 6,081 | 6.6 % fewer |
| The same, with one space per indentation level | 14,167 | 5,983 | 8.1 % fewer |
| No line numbers | 15,453 | 5,501 | 15.5 % fewer |

Line numbers cost 2.4 tokens a line, and the padded gutter one token a line more than it needs to. That is a lossless saving of 6.6 % on source reading. Indentation is almost free: removing 2,763 bytes of it saved 98 tokens. So bytes mislead where whitespace is concerned, and no change should be judged on bytes alone when it mostly removes spaces.

**What is left that is known to pay.**

1. The compact gutter: 6.6 % of the tokens of source reading, nothing lost. The rows of `search` and `callers` carry the same padding and probably the same waste; not measured.
2. An index. `gx` was 7 % slower than grep in total on nushell, because it parses 2,015 files on every call.
3. Small defects seen in the run: a `+` segment without a command, and the two gaps recorded in the review of spec 0002.

**What the measure leaves out.** Search-attributable tokens are close to the size of the final context. They do not count that each tool call sends the context again. Where the context is cached and re-read at a fraction of the price, cost grows with the number of calls, and `gx` makes 30 % fewer. A cost model that counts calls would rate `gx` higher than 1.18x; it has not been written down or pre-registered, so no figure is given here.

**Decision left to the owner.** Which way to go next: ship the improvements known to pay; change the measure to one that counts calls; move to a setting where grep is expected to fail (a much larger repository, or a smaller model); or add resolved, type-aware answers.

## 2026-11-29 — Spec 0003 implemented; a cost that counts calls

**The owner's choice.** Asked which way to go after the prototypes failed, the owner chose all four: ship what is known to pay, measure a cost that counts calls, move to a setting where grep should fail, and add resolved, type-aware answers. They are taken in that order.

**Spec 0003**, [`docs/specs/0003-compact-show-fast-names.md`](specs/0003-compact-show-fast-names.md), implemented by Claude Opus 5.5 (about 178,000 tokens) and merged after acceptance. Before writing it, the compact format was also measured on the rows of `search`: 8,106 tokens against 7,973, or 1.6 %. That is one token a row, as for `show`, on output where rows are a smaller part. `search` keeps its format.

Replaying the 55 commands of the nushell subjects with the build before and after:

| | Before | After |
|---|---|---|
| Outputs identical once `show` rows are converted | | 54 of 55; the other is the batch that used to fail |
| Bytes returned | 285,152 | 272,773 |
| Time spent in the tool | 68.6 s | 4.8 s |

The `gx` condition took 461 s in total in held-out run 2, grep 430 s. So 15 % of the `gx` subjects' time was the tool parsing files it had no use for. Taking 64 s off would put `gx` under grep; that is arithmetic on a replay, not a measurement.

The spec contradicted itself once more (a rule that no golden file may change except for one section, and another section that changes one). The implementer stopped on it, as the rules ask, and one test stayed ignored until the ruling.

**A cost that counts calls.** [`bench/cost-model.md`](../bench/cost-model.md). Each tool call re-sends the context; with caching it is re-read at 0.05 to 0.1 times the input price, depending on the model. A model of that cost, applied after the fact to both held-out runs, leaves helix where it was (1.15x) and moves nushell from 1.18x to 1.29x at the price of the model used. It is exploratory and rests on unchecked assumptions; it will be pre-registered as a secondary measure for the next run.

If it holds, it changes what the tool should optimise. With an 80,000-token context a call costs about as much as 9,000 bytes of source, before it returns anything. The first run's reading, that cost is in the hops, and the second run's, that it is in the bytes, are then both partly right: which one dominates depends on how large the agent's fixed context is.

**Next.** The run on a larger setting. `gx` could not have been tested fairly there before: at 2.5 s a look-up on 524,000 lines, it would have been unusable on several million.

## 2026-11-29 — Pre-registration: grep against gx (spec 0003) on a repository of 1.9 million lines

Written and pushed before any subject was launched.

**Question.** Does the gap between `gx` and grep widen where grep is expected to struggle: a repository where common names match in hundreds of places and output overflows?

**Target.** zed, pinned at `a36d4850f3c087bfef8a3552e2e15d72d97efdf4`: 1,887,361 lines of Rust in 2,073 files and 255 crates, 3.6 times nushell. Before today `gx` had not been run on it; the research lead ran six commands to time it.

**Questions.** [`bench/questions/heldout-zed-1.json`](../bench/questions/heldout-zed-1.json), SHA-256 `c4e7c8b4…d0b0`: 12 questions, 62 key points. Same author prompt as the second set, with one rule added: areas where the natural search terms return a great many matches are welcome. That rule leans the set towards the setting under test, on purpose. The research lead checked that the 298 file references exist and are in range, and re-derived three reference answers (I3, A1, A3) with plain text search. The author flagged its own doubts on I1, I2, L1, L2 and L3.

**Tool under test.** `gx` as merged from spec 0003, binary SHA-256 `9e9a3ef7…85be`, frozen. Known before the run: with no index, a look-up of a common name takes 2.5 to 2.9 s on this repository (`search`, `callers`, `def`, `show` of `open_buffer`), where a recursive grep takes 0.03 s. That grep returns 75,697 bytes, over the wrapper's limit of 30,000.

**Conditions, fixed cost, grading.** As in held-out run 2: Claude Sonnet, one fresh agent per question and condition, the same two prompt templates, blind grading by a separate agent. All agents are launched in the foreground, in blocks, each block with one calibration agent per condition.

**A second pass on four questions.** L1, I1, T1 and A1 are run twice in each condition, to get a first estimate of how much a run varies when nothing changes. The second passes are graded with the rest. They are not part of the primary measure, which uses the first pass only.

**Primary measure and threshold.** Unchanged: search-attributable tokens over the questions graded exact in both conditions, at least 6 of them, ratio at least 2.0, and at least as many exact answers for `gx`.

**Secondary measure, registered for the first time.** The cost that counts calls, as defined in [`bench/cost-model.md`](../bench/cost-model.md), at a cache-read price of 0.05 (the subject's model), and at 0.1 for reference.

**Predictions.**

| Metric | Prediction |
|---|---|
| Exact answers | 6 to 10 of 12 in each condition, within 2 of each other |
| Primary ratio | 1.1x to 1.5x: threshold missed |
| Cost that counts calls, at 0.05 | 1.2x to 1.7x |
| Tool calls, total | 20 % to 40 % fewer with gx |
| Truncated output | at least 4 grep commands reach the limit; no gx command does |
| Duration, total | 10 % to 40 % longer with gx |
| `callers` | used by at least 5 of the 12 gx subjects |
| `show` of a whole file | by at least 2 |
| `+` batching | by at least 10 |
| Between two passes of the same question and condition | search-attributable tokens differ by 10 % to 30 % (median of the 8 pairs) |

**What would count against the hypothesis.** A primary ratio no higher than nushell's 1.18x: size alone would then not widen the gap.

**After the run** these questions stop being held out.

## 2026-11-29 — Held-out run 3: result

Full tables: [`bench/results/heldout-zed-1/`](../bench/results/heldout-zed-1/).

**Result.** The hypothesis of the run is not supported. On zed, 1.9 million lines, `gx` used 4 % more search-attributable tokens than grep on the 11 questions graded exact in both conditions (134,993 against 141,211, ratio 0.96x). Exact answers: 11 of 12 for grep, 12 of 12 for `gx`. Tool calls 75 against 62. Duration 414 s against 362 s. The cost that counts calls, registered as secondary: 1.10x at the price of the model used.

**Grep did not fail.** No command of either condition reached the output limit. The grep subjects narrowed their patterns and piped broad searches through `head`. The premise that a larger repository floods the agent did not hold at this size with this model.

**Why gx lost its token advantage.** It returned more search output than grep here (about 127,000 bytes against 104,000), where on nushell it had returned a third less. On a large repository matches are scattered, one per file, and for such a match `gx` prints three lines where grep prints one. And `gx impls <Trait>` was used twice to answer "which implementations override this method", filling its 6,000-byte budget each time for a question grep answered in under 1,000 bytes.

**Variance, measured for the first time.** Two passes of the same question and condition differ by 10 % at the median and 14 % on average (8 pairs). The three runs give 1.15x, 1.18x and 0.96x on three repositories; with this noise, the honest summary is that `gx` is somewhere around 1.0x to 1.2x on tokens, and nowhere near 2x.

**Predictions.** Seven of ten were wrong. The research lead expected size to hurt grep on tokens, calls, truncation and time, and it hurt on none.

**Three runs, taken together.**

| | helix, 109,000 lines | nushell, 524,000 | zed, 1,887,000 |
|---|---|---|---|
| gx version | spec 0001 | spec 0002 | spec 0003 |
| Exact answers, grep / gx | 10 of 11 / 6 of 12 | 11 / 10 of 12 | 11 / 12 of 12 |
| Search tokens, questions exact in both | 1.15x on 6 | 1.18x on 10 | 0.96x on 11 |
| Tool calls, grep / gx | 44 / 38 | 81 / 57 | 75 / 62 |
| Duration, grep / gx | 370 s / 259 s | 430 s / 461 s | 414 s / 362 s |

The versions, the repositories and the question sets all differ from one column to the next, so the columns are three measurements, not a trend. What they have in common: no token gain of the size hoped for, in any of them; fewer calls with `gx`, in all of them; and answers that went from clearly less complete to as complete.

**What this says about the hypothesis.** "Tools made for humans cost an agent twice the tokens they should" is not what these runs show. A capable model uses grep economically. The measured advantages of a tool built for agents are of another kind: fewer round trips, answers that come with their conditions and their scope, and no worse on completeness. Whether those are worth having depends on what a round trip costs, which the cost model in `bench/cost-model.md` begins to address and these runs did not settle (1.29x on nushell, 1.10x here).

**For the tool.** Two things to fix are visible in this run: a dense one-line form for matches that are alone in their file, and a command that answers "who overrides this method" without listing every implementation in full. And nine subjects of twelve passed `--brief`: the default of spec 0002 gives more than they want.

**These questions are no longer held out.**

## 2026-11-29 — Pre-registration: the same comparison with a smaller model

Written and pushed before any subject was launched. The owner chose this before the semantic work: it is quick, and it says whether the tool has an audience.

**Question.** Does a smaller model, which may use grep less economically than Claude Sonnet does, gain more from `gx`?

**Design.** Held-out run 3 again, with one thing changed: the subjects are Claude Haiku (the `haiku` alias). Same repository (zed at `a36d4850`), same twelve questions, same two prompt files, same frozen binary (SHA-256 `9e9a3ef7…85be`), same wrapper, one pass. Nothing in `gx` has changed since those questions were written, so they have not informed the tool under test. Results go to `bench/results/heldout-zed-1-haiku/`.

**Launch.** Two blocks of 14 agents in the foreground, each with one calibration agent per condition: block 1 is L1 to L3 and I1 to I3, block 2 is T1 to T3 and A1 to A3. A subject that records no answer is launched once more.

**Grading.** Blind, by a fresh Claude Fable agent, with the instructions of run 3, on the 24 Haiku answers only.

**Measures.** Primary and threshold as before. Secondary: the cost that counts calls, at a cache-read price of 0.1 (the price that applies to this model).

**Comparison with Sonnet.** The Sonnet figures of run 3 are the reference: 0.96x on tokens, 11 and 12 exact answers, 75 and 62 calls. The two runs differ by the model only, but each is one pass, and two passes of one question differ by 10 % at the median.

**Predictions.** The research lead's predictions for run 3 were wrong in seven cases of ten, all from overestimating how much grep would suffer. These are made with that in mind.

| Metric | Prediction |
|---|---|
| Exact answers, grep | 5 to 9 of 12: fewer than Sonnet's 11 |
| Exact answers, gx | 5 to 9 of 12, within 2 of grep |
| Primary ratio | 0.9x to 1.2x |
| Tool calls | 10 % to 30 % fewer with gx |
| Truncated output | at most 2 grep commands; no gx command |
| Usage errors with gx (non-zero exit) | at least 3 across the 12 subjects: a smaller model will misuse an unfamiliar tool more often |
| `--brief` | used by at least 4 subjects |

**What would support the idea that a smaller model gains more:** a primary ratio above 1.2x on at least 6 questions, or at least 2 more exact answers with `gx` than with grep. **What would count against it:** a ratio at or below 1.0x and no gain in exact answers.

## 2026-11-29 — The smaller model: result

Full tables: [`bench/results/heldout-zed-1-haiku/`](../bench/results/heldout-zed-1-haiku/).

**Tokens.** No change with the model. On the 9 questions graded exact in both conditions, Claude Haiku used 202,672 search-attributable tokens with grep and 212,519 with `gx`: 0.95x, against 0.96x for Sonnet on the same questions. Haiku reads about 1.9 times what Sonnet reads and makes about 2.2 times the calls, whichever tool it has.

**Completeness.** 9 exact answers of 12 with grep, 11 with `gx`. That meets the criterion registered in advance for "a smaller model gains more" (at least 2 more exact answers). It is the first registered criterion in favour of `gx` to be met in this project. It is also thin: one of the two answers turns on a mark the grader hesitated over, and each condition is one pass.

**Calls and time.** 162 calls against 139, the same duration. The cost that counts calls, at the price of this model: 1.18x.

**Across the comparisons since spec 0002.** `gx` has had 10, 12 and 11 exact answers of 12; grep 11, 11 and 9. Never fewer calls for grep. Tokens between 0.95x and 1.18x.

**Incident.** One grep subject called a scheduling tool of the harness by mistake and set a one-off reminder reading "noop". Its own attempt to cancel was refused by the permission classifier. The research lead did not cancel it on the subject's behalf: an action refused to a sub-agent is not one to carry out for it. The reminder fired once and did nothing.

**Where this leaves the project.** Four comparisons on questions the tool was not built from, three repositories, two models. The claim the project started from, a 2x saving in tokens, is refuted for this kind of task. What holds up is smaller and different: fewer round trips, and answers at least as complete, perhaps more so for a weaker model. The owner has chosen the next step: answers that resolve types, so that "who calls this" and "who overrides this" are answered exactly and not by name.

## 2026-11-29 — Answers that resolve types: a design note, and what names can and cannot do

[`docs/design/semantic.md`](design/semantic.md). The owner asked for the semantic work after the smaller-model run. The note is a proposal; no spec is written from it yet.

**Measured, on the three repositories.** A little over half of all functions have a name defined only once (61 %, 55 %, 53 % on helix, nushell, zed). By call site, the share that syntax can attribute to one definition falls as the repository grows: 47 %, 39 % and 26 %, counting calls that name their owner. Of the method calls with a shared name, the types written in the source settle about a third, half by attribution and half by exclusion.

**Not measured.** What a compiler front end would cost. rust-analyzer could not be installed in this environment: the toolchain's download host is not reachable and the GitHub API for its repository is not enabled for the session. Building it from source has not been tried.

**Proposal.** Before any Rust: obtain a rust-analyzer index of two repositories; measure the precision and recall of today's `gx callers` against it; then run agents with exact answers served by a few lines of Python, as an oracle. Build only if the oracle shows a gain.

## 2026-11-30 — The owner calls the project back to its purpose

Shown the design note on type resolution, the owner said he no longer understood where the project was going, and asked the question that should have been asked earlier: the tool was meant to be a modern replacement for grep, better suited to agents; does it cover that ground yet, before anything is optimised?

It does not. `gx` is a tool for reading Rust code. On a TypeScript or C# file it searches text and prints line ranges and nothing more. And of what the agents of our own runs used grep for, it lacks most: context lines, file globs, inversion, file lists, use as a filter. Options it does not know are taken for patterns or paths, so `gx search pattern -l` answers "0 lines in 0 files". The research lead had spent a day measuring and tuning a prototype on the one language it knew, and had proposed the most expensive addition yet, without the base being there.

**The owner's decision.** Cover everything agents use these tools for; then measure; then optimise. The work on type resolution stops; the note stays as a record.

**What "everything" is, measured.** The 439 commands of the grep condition in all runs, tabulated in [spec 0004](specs/0004-grep-perimeter.md). The order of work: the perimeter of grep on any text file (spec 0004); then structure for languages other than Rust, starting with TypeScript and C#, the owner's daily languages; then a comparison on a repository that is not Rust.

**What the earlier runs still say.** That halving tokens is not the goal to chase; that fewer round trips and answers at least as complete are what a structured tool has shown; and that every idea is to be tested cheaply before it is built.

## 2026-11-30 — The perimeter of grep is built; measuring it finds what the spec missed

[Spec 0004](specs/0004-grep-perimeter.md) is implemented and merged: options are checked instead of being taken for patterns, grep's habits are accepted (`-rn`, `-A2`, `--include=*.ts`), context lines, `--not` and `-v`, `-l`, standard input, `--plain` for pipelines, long lines cut, `gx files`. 103 tests; the examples of the spec reproduced byte for byte outside the implementer's tests.

**Then the measure the owner asked for, before any optimisation.** The spec had been written from a count of the options agents gave to grep. The check is more direct: take every grep invocation of the grep condition (350 distinct ones on files), give the same arguments to `gx search --plain`, and compare the lines. Scripts and tables in [`bench/analysis/perimeter/`](../bench/analysis/perimeter/).

- Same lines: **46 %**. Fewer: 42 %. Refused: 12 %.
- One cause for nearly all of it. To grep, agents write basic regular expressions: `\|` for "or" in 187 patterns of 329, a bare `(` for a parenthesis in 45. `gx` reads extended syntax, where `\|` is a plain bar and `(` opens a group. The table of spec 0004 counted options and not what was inside the quotes.

**What that figure does not say.** The same count on the gx condition: of 217 patterns written to `gx search`, 109 use a bare `|` for "or" and two use `\|`. Nobody told the subjects which syntax `gx` reads; they write to it as to ripgrep. So an agent that calls `gx` by name is served by extended syntax 99 times in 100. The 46 % is the answer to another question: what if `gx` were installed in grep's place without the agent knowing.

**What agents who called `gx` did run into**, found by running their 311 commands again:

- A path that does not exist is ignored in silence, by every command: `gx search call_status nosuchdir` answers `0 lines in 0 files`, exit status 0. Nobody mistyped a path in the runs, but six searches hit the same hole from another side: `gx search "a|b" -e "c"`. With `-e`, the first argument is a path; it did not exist; `gx` searched for `c` alone and said nothing. The agent received a partial answer that looked whole.
- The two `\|` patterns got an empty answer with no warning. An empty answer is the one an agent trusts most easily and checks least.
- In 8 batch parts of 561 the word `gx` was repeated after `+` and taken for a name.
- A pattern that matches the empty string reports one line too many in a file that ends with a newline.

Three of these are the same defect: `gx` read something otherwise than it was meant, and answered as if nothing had happened. The tool's first claim is that its answers can be relied on, counts included, so this comes before any new feature.

**Tried before built.** The rules of spec 0005 for patterns (extended first; if that is not valid, or finds nothing, grep's basic syntax, then a fixed string; always say which reading was used) were applied from outside the tool with `dropin.py --proto`: 347 invocations of 350 then give grep's lines (99.1 %). The three left are an option and the empty-pattern defect, both in the spec.

**Next.** [Spec 0005](specs/0005-no-silent-misreading.md), then structure for TypeScript and C#, then a comparison on a repository that is not Rust.

## 2026-11-30 — Spec 0005 built: grep's command lines give grep's lines, and a correction

[Spec 0005](specs/0005-no-silent-misreading.md) is implemented and merged (148 tests). A pattern is read as an extended regular expression; if that is not valid or finds nothing, as grep's basic syntax, then as a fixed string, and a `note:` line says which reading was used. A path that does not exist is named. A pattern typed before `-e` is a pattern. The word `gx` after `+` is dropped.

| Given the 350 grep invocations of the runs, unchanged | Same lines as grep |
|---|---|
| Build of spec 0004 | 156 (44.6 %) |
| Prediction, rules applied from outside the tool | 347 (99.1 %) |
| Build of spec 0005 | 350 (100 %) |

**Correction.** The entry above gives 46 % for the first line. The script passed paths such as `src/*.rs` to both tools without expanding the wildcard; both found nothing, and the case counted as agreement. The corrected figure is 44.6 %. The new build exposed the flaw itself: where the old one answered `0 lines` for a path that does not exist, the new one said `no such file or directory`, and the measure showed twelve "refusals" that were the script's doing. The defect this spec removes had hidden a defect in the instrument that measured it.

**What agents who call `gx` by name now get.** Their 311 commands, run again: two error messages, both for an option a command does not take. The six searches that lost their first pattern now search for it; the two `\|` patterns are read as "or" and say so.

**Not the same thing as proof.** The 100 % is on the command lines the rules were designed from. It says the perimeter is covered for what these agents typed on these three repositories; new habits will show on the next run, which is on other languages and has not been looked at.

**Seen on the way.** With thousands of hits the default output is slow (7 s on zed for `impl .* for`, against 0.2 s with `--plain`): every file with a hit is parsed, whatever the budget prints. That is for the optimisation step, after structure for TypeScript and C# and a comparison on a repository that is not Rust.

## 2026-11-30 — Structure for TypeScript, JavaScript and C#

[Spec 0006](specs/0006-languages.md) is implemented and merged (185 tests). `gx` now reads the structure of four languages through one description each: what is a symbol, how a name is tagged, what is test code, what is a condition or an exit. `outline`, `def`, `show <name>`, `search`, `callers` and `impls` work on all of them; `matches` stays Rust only. A fifth language is one module to write.

**How the spec was written.** The method of the last two specs, pushed one step further: before any Rust, a Python port of `gx` with the language-dependent part in a table ([`bench/analysis/languages/proto.py`](../bench/analysis/languages/proto.py)).

1. The port was first checked against the real tool with a Rust table: same output, byte for byte, on 36 of 39 commands over the Rust fixtures. So its output format could be trusted.
2. The TypeScript and C# tables were then written and run on angular and jellyfin: 7,808 files, 68,376 symbols, no failure. That is where it showed, for instance, that the decorators of a method are siblings of the method in the syntax tree and not children, so that `show onClick` would have left out `@HostListener`.
3. The examples of the spec are that program's output. None was written by hand.

**How the implementation was checked.** Beyond the tests and the examples: the Rust implementation and the Python prototype were compared on real code. Outline of every file: 7,808 identical of 7,808. Headers of 400 searches drawn at random: 400. `def`, `callers` and `impls` on 480 names drawn at random: 480. And the 311 commands of the earlier runs give on Rust repositories what they gave before.

What this does and does not show: two programs written apart agree, so the tables are implemented as written. Both share the tables, so an error in the tables is in both. Whether the tables serve an agent is what a comparison with grep on such a repository will say.

**A flaky test, older than this spec.** One run of the test suite in six failed here, on a different test each time: the helper that feeds standard input panicked when `gx` exited before reading it. Found because the acceptance run failed once; fixed by the implementer.

**Gaps seen on real code.** TypeScript overloads are counted as several functions of one name. An interface made of properties shows no required member. `x.log()` is a call of every `log`, which is noisier in TypeScript than in Rust.

**Speed, measured on the way.** On zed, a search with hits in many files takes seconds where grep takes tens of milliseconds (`search TODO` 3.2 s, `callers new` 11.9 s), and parsing is where the time goes: the 169 files that hold `TODO` are 21.9 MB and take 2.3 s to parse. On angular and jellyfin the same kind of command takes 0.4 to 1.1 s. Next spec.

## 2026-11-30 — Speed: the same answers in half the time, and less memory

[Spec 0007](specs/0007-speed.md) is implemented and merged (191 tests). Its contract is one sentence: no output changes. Files are read, matched, parsed and classified on several threads, and put back in order before anything is printed.

| 24 commands on zed, nushell, helix, angular and jellyfin, 2 cores | Total |
|---|---|
| Build of spec 0006 | 63.7 s |
| Build of spec 0007 | 33.2 s |
| Build of spec 0007, one thread | 60.3 s |

Every output is identical between the builds, on these 24 commands and on the 311 commands of the earlier runs. The slowest answers on zed: `callers new` from 11.8 s to 7.0 s, `search TODO` from 3.2 s to 1.6 s. On angular and jellyfin every command of the list is now under 0.8 s, except `callers inject` on angular at 1.6 s.

**Why threads and nothing cleverer.** The time of a structured answer is the parsing of the files it draws on (2.3 s of the 3.2 s of `search TODO`), at about 10 MB a second, one file independent of the next. Threads divide that by the number of cores without touching what is printed, which can be checked byte for byte. What would divide it further, keeping parse results between two commands, brings state to keep right; it waits for a measure of what agents lose to waiting.

**Memory, which the spec had forgotten.** The first version held the text of every searched file. Asked to undo it, the implementer also freed each syntax tree as soon as its file had been used: `def` and `impls` on zed go from about 850 MB to about 95 MB. `callers` is unchanged, about 1 GB for an ordinary name and 2 GB for a very common one, because its second level needs every file again. That is the open gap.

**The test suite now runs every command with four thread counts** and compares the outputs, so a result that depends on the order in which threads finish would fail a test.

## 2026-11-30 — Prior art, looked at late

The owner asked whether tools like `gx` exist. No survey had been made before building; that was a fault of method. They exist: tilth, Probe, Serena, codeix, ast-grep ([prior art](prior-art.md)). tilth is the nearest and publishes a benchmark of its own. Their existence says the need is felt; it does not say it is met. A protocol on three terrains (code outside Rust, text that is not code, mixed languages) was written with criteria fixed in advance, and the owner chose to start with TypeScript and C#.

## 2026-11-30 — angular and jellyfin: against `gx`

Stage 1 of the protocol, registered before the run. On angular `gx` has 11 exact answers of 12 where grep has 12, at the same cost (1.02x). On jellyfin both have 11 and `gx` costs more (0.87x). Both count against `gx`. Grep's subjects needed about five commands a question. A `gx` subject found a defect: `gx impls` prints `inherits default:` for a TypeScript class that implements another class, which inherits nothing. Result pages: [angular](../bench/results/heldout-angular-1/README.md), [jellyfin](../bench/results/heldout-jellyfin-1/README.md).

## 2026-11-30 — tilth and Probe on the same questions: against both

Shown stage 1, the owner chose to run the other tools before the other terrains: if returning the code with the answer pays, it should show there. It does not show. tilth has grep's count of exact answers on both corpora and Probe two fewer on angular; by the tokens attributable to search tilth costs 1.4 to 1.5 times grep and Probe about twice, and both make twice the calls. The logs give reasons: the tools' subjects sent one command per call where grep's joined a search and several reads with `;`; the tools returned 1.6 to 2.4 times the bytes; a third to a half of tilth's commands were reads of a range of lines, and `grok`, its command for answering in one step, was used a dozen times in 280.

What this says and does not say. It does not say these tools are worse than grep in their intended use: they were run as commands and not as MCP servers, with help not written for this, by a model that has seen grep countless times. The prompt, ours, did not show that commands can be joined. It does say that on questions of this kind, with a capable model, grep and sed in a shell that joins commands are hard to beat, and that showing more code per hit is a cost before it is a gain. Three tools made for agents, `gx` among them, land at grep's level or up to twice its cost; none below. Result pages: [angular](../bench/results/heldout-angular-1-tools/README.md), [jellyfin](../bench/results/heldout-jellyfin-1-tools/README.md).

## 2026-11-30 — The smaller model on angular and jellyfin: the signal of zed is not found again

Registered before the run: stage 1 again with Claude Haiku as the subject. On angular `gx` has 12 exact answers and grep 10, at a cost 5 % higher; on jellyfin `gx` has 8 and grep 10, at a cost 18 % lower. By the criteria both count against `gx`, the first on cost alone. Over the 24 questions: 20 exact answers each. One `gx` subject mistyped the command that records its answer; the rule (the recorded answer counts, the other reading is given beside it) was written and pushed before grading, and with that answer `gx` has 21.

The two corpora go opposite ways on both measures, with twelve questions and one pass each. The plain reading is that the tool makes no difference that this design can see, with this model as with the larger one. What the model changes is large and steady: Haiku makes about twice the calls of Sonnet and reads 1.7 to 2 times as much, whichever tool it has. Result pages: [angular](../bench/results/heldout-angular-1-haiku/README.md), [jellyfin](../bench/results/heldout-jellyfin-1-haiku/README.md).

Where this leaves the project: eight comparisons of `gx` with grep on questions it was not built from, on five repositories, in three languages, with two models, and two other tools made for agents beside it. None shows a tool doing better than grep and sed by a margin that survives a second look. In this harness the tokens attributable to search are 14 to 25 % of what a subject uses in the four runs on angular and jellyfin; the rest is fixed. A tool that returned the perfect answer at once could not save more than that.

## 2026-11-30 — Where the cost is: the calls, not the bytes

The owner asked to change the target and to finish the protocol. Before designing anything, the logs of the four runs on angular and jellyfin were split by the cost model. Half of what a Sonnet subject spends above its fixed context, and two thirds for Haiku, is the fixed context read again at each call. Halving what is read gives 1.3x at best; one call per question gives 1.75x to 1.95x with Sonnet and over 3x with Haiku. `gx` was built to print less, which is the small lever; that is consistent with eight runs that moved nothing.

The calls themselves: four in five of Sonnet's hold a new search, so its calls are successive looks, each depending on the one before, and returning more text cannot remove them. Two in five of Haiku's are reads that could have been joined to a look. The number of calls goes with the model (about 5 for Sonnet, about 11 for Haiku) and not with the tool. Three ways to act on calls, their bounds, and an order of work are in [`docs/design/one-call.md`](design/one-call.md). The shares depend on this harness's fixed context of 75,000 tokens.

## 2026-11-30 — Text and mixed languages: the protocol is complete, and nothing counts for `gx`

Stage 2, registered before the questions were written: the Kubernetes docs, the Prometheus community Helm charts, immich. 78 Sonnet subjects, every answer recorded, three blind graders. Kubernetes docs: 11 exact answers each, `gx` 1.19 times dearer, against. Helm charts: 12 for grep and 11 for `gx`, against, with a cost 1.14 times lower. immich: 11 for grep and 12 for `gx`, cost 1.04 times lower, neither. Each difference of one exact answer is one mark that its grader hesitated over.

What the logs add. On prose grep needs three to four calls a question; there is little to save. Where `gx` made more calls than grep (the docs), it was to find files by name, one guess per call. Where it made fewer (charts, immich), it read more, and the two nearly cancel. On immich no subject used `def`, `callers` or `impls`: on questions that cross TypeScript, Svelte and Dart, structure for one language is not used.

The five corpora of the protocol are done, with a second model on two of them and two other tools on two of them. By criteria fixed in advance, none counts for `gx`. The hypothesis this project started from, that a search tool made for agents halves what search costs them, is refuted for this family of tools in this harness. The analysis of where the cost is ([one-call.md](design/one-call.md)) says what a next attempt would have to change: the number of calls.

## 2026-11-30 — Pre-registration: is the smaller model's number of calls habit?

**Question.** Two calls in five of a Haiku subject are reads that it could have joined to its next search, as Sonnet does. Is that habit, which a sentence corrects, or does the model need to read before it can search again?

**Design.** The smaller-model stage again (Claude Haiku on angular and jellyfin, the same 24 questions, the same frozen `gx`, wrapper and calibration), with one sentence added to rule 4 of both prompts: [`condition-grep-v4.fr.txt`](../bench/prompts/condition-grep-v4.fr.txt) and [`condition-gx-v4.fr.txt`](../bench/prompts/condition-gx-v4.fr.txt). The sentence tells the subject not to spend a call on a single read and to put its reads and its next search in the same call, with an example; it differs between the two conditions only by the separator and the example's commands. 52 agents. Results in `bench/results/heldout-angular-1-haiku-join/` and `heldout-jellyfin-1-haiku-join/`.

**Compared with.** The runs of the smaller-model stage, made earlier the same day with the v3 prompts. They are not run again.

**Measures.** Per condition, over the 24 questions: tool calls (primary); exact answers, graded blind with the same instructions; the cost that counts calls at a cache-read price of 0.1; for `gx`, the share of calls that are pure reads.

**What would count as what**, fixed now. For a condition, the calls *fall* if they are at least 20 % fewer over the 24 questions and the exact answers are not more than one fewer. If they fall, the reads were habit and an instruction is enough; nothing needs building for it. If they do not, the model does not join on request, and returning the reads with the search is left as the only way to remove those calls: a spec is then worth writing. If the calls fall and two or more exact answers are lost, joining costs answers and the question stays open.

**Not controlled.** The comparison is with runs made hours earlier, not with a control run at the same time. One pass per question; the earlier runs put the variation between passes near 10 % for tokens, and it is not known for calls. The rule for an answer that is not recorded is that of the smaller-model stage.

## 2026-11-30 — One sentence removes two calls in five

The test registered above ran: Claude Haiku, the 24 questions of angular and jellyfin, both tools, with one sentence more in the prompt telling the subject to put its reads and its next search in the same call.

| | grep, before and after | `gx`, before and after |
|---|---|---|
| Tool calls | 276, 172 (38 % fewer) | 257, 142 (45 % fewer) |
| Exact answers of 24 | 20, 20 | 20, 19 |
| Tokens above the fixed context | 537,752, 522,023 | 497,671, 501,256 |
| Duration | 1,230 s, 1,262 s | 1,122 s, 1,081 s |
| Cost that counts calls | 30 % lower | 34 % lower |

By the rule fixed before the run the calls fall in both conditions: the reads were habit. For `gx` the exact answers are at the edge of that rule (one fewer; two fewer if the answer its subject failed to record in the earlier run is counted).

Three things follow. The largest gain this project has measured, 1.4x to 1.5x on cost, comes from a sentence and not from a tool, and grep gets it too. A feature that returns the reads with the search is not worth building for this. And a note for whoever writes prompts or help for a small model: say how to join commands, with an example.

One observation that was not registered: with this prompt `gx` makes fewer calls than grep (142 against 172) and its cost on the questions exact in both is 1.16 and 1.25 times lower on the two corpora, the first time it passes 1.15 on both. Its exact answers are 10 against 10 and 9 against 10. That is a reason to register a run, not a result. Result pages: [angular](../bench/results/heldout-angular-1-haiku-join/README.md), [jellyfin](../bench/results/heldout-jellyfin-1-haiku-join/README.md).

## 2026-11-30 — Pre-registration: `gx` against grep with the prompt that joins calls

**Question.** In the joined-calls test, `gx` made fewer calls than grep and its cost that counts calls was 1.16 and 1.25 times lower on the two corpora. Nothing had been fixed in advance about that comparison. Does it hold in a run registered for it? The owner agreed to this run on 2026-11-30.

**Design.** The joined-calls test again, as a comparison of the two conditions: Claude Haiku (the `haiku` alias of the harness; the model id it reports is recorded), angular at `63fa515` and jellyfin at `ce2884c`, the same twelve questions per corpus, the v4 prompts ([grep](../bench/prompts/condition-grep-v4.fr.txt), [`gx`](../bench/prompts/condition-gx-v4.fr.txt)), one subject per question and condition, one calibration agent per corpus and condition, one pass. 52 agents. Run directories made by `bench/tools/new_run.py` with the parameters of [`RUNNING.md`](../bench/RUNNING.md). Results in `bench/results/heldout-angular-1-haiku-join-2/` and `heldout-jellyfin-1-haiku-join-2/`.

**Tool.** `gx` as merged at spec 0007 (source at `1eaf0b2`, unchanged since the questions were written), built on the machine of the run: SHA-256 `e1899ef1e794e1c106cadd7b5bd793bc6d4ab48f2f2426702f4217b358823ea0`, frozen for both corpora.

**What differs from every earlier run.** This one is made on the owner's machine (macOS, Claude Code) and not in the research environment.

- The harness is another one: its fixed context, which the calibration agents measure, is not the 75,000 tokens of the earlier runs, and the cost that counts calls depends on it. A hook of the machine sits in front of every Bash command; a check made before this entry showed that it passes the wrapper's output through unchanged.
- The grep condition has the tools of macOS, which are the BSD ones (`grep` 2.6.0-FreeBSD), where every earlier run had GNU's. Some options a model types by habit do not exist there (`grep -P` is refused). A call lost to that counts against grep, which is the direction of the hypothesis. The owner chose to run with what the machine has, as an agent finds it, and to measure the effect instead of installing GNU tools. The rule, fixed now: after the run, every command logged in the grep condition is run again on the corpus and its output searched for the tool's own complaint about an option (`invalid option`, `illegal option`, `unknown option`, `unrecognized option`, or a usage message). Each such command is a *refused-option call*. The criteria are read on the figures as measured, and that reading is the result. A second reading is given beside it, with those calls taken off the grep subjects' counts and the cost computed again, tokens unchanged. If the two readings give different verdicts for a corpus, that is said in the first sentence of its result. The second reading is rough: a subject that meets a refusal may search differently afterwards, and the count does not see it.
- The wrapper `bench/tools/bx` was changed for this machine, which has no `timeout` command: the 60-second limit is set with perl's `alarm` when `timeout` is absent. Nothing else in it changed.
- The check of the harness was two calibration agents (the `X0` prompt, no question, no command on a corpus) in a run directory that is not kept.

So the comparison registered here is between the two conditions of this run. Figures of this run are not to be set against those of the earlier runs as if one thing had changed.

**Measures.** Per corpus and condition, as in stage 1 of the [protocol](../bench/protocol-three-terrains.md): exact answers of 12, graded blind by a separate agent on Claude Fable with [`grader-v1.en.txt`](../bench/prompts/grader-v1.en.txt), one pack per corpus; tool calls; duration; the cost that counts calls at a cache-read price of 0.1, on the questions exact in both conditions; the tokens attributable to search on the same questions. Analysis by `analyze.py`, unchanged.

**What would count as what**, fixed now. Per corpus, the criteria of stage 1: *for* `gx` if it has at least as many exact answers as grep and a cost that counts calls at least 1.15 times lower; *against* if fewer exact answers or a higher cost; otherwise *neither*. For the run: the observation is **confirmed** if both corpora count for `gx`; **not confirmed** if either counts against; anything else is **undecided**, and is reported as such, not as half a confirmation. Reported beside this, without a threshold: calls and exact answers over the 24 questions.

**Prediction.** `gx` makes fewer calls than grep over the 24 questions, by 10 to 20 %. The observation is not confirmed or undecided: on angular the earlier ratio was at the threshold (1.16 for 1.15), on jellyfin `gx` had one exact answer fewer, and a second pass moves either. The lead puts the chance that both corpora count for `gx` at about one in five.

**Rules for what goes wrong**, those of the earlier stages. The recorded answer is the answer: a subject that records nothing usable counts as not exact, its question is left out of the paired measures, and what it gave in its final message is graded blind and reported as a second reading. A subject blocked by the permission system is reported and its question left out of the paired measures. Deviations are written and committed before grading.

**Not controlled.** One pass per question; with twelve questions a difference of one exact answer is within what a second pass or a second grader reverses. The questions are those on which the observation was made: this run says whether it survives a second pass on them, not whether it holds on other questions. The research lead wrote `gx`'s help and both prompts. Plugins of the machine may add text to a subject's context; the calibration agents carry the same.

## 2026-11-30 — `gx` against grep with the prompt that joins calls: not confirmed

The run registered above was made: 52 subjects on Claude Haiku (`claude-haiku-5-5`), on the owner's machine, graded blind by two separate agents on Claude Fable.

| | angular, grep | angular, `gx` | jellyfin, grep | jellyfin, `gx` |
|---|---|---|---|---|
| Exact answers of 12 | 10 | 12 | 11 | 9 |
| Tool calls | 77 | 77 | 79 | 59 |
| Cost that counts calls, grep / `gx`, questions exact in both | | 0.97x | | 1.22x |

By the criteria both corpora count against `gx`: on angular for a cost 3 % higher, with two more exact answers; on jellyfin for two fewer exact answers, with a cost 1.22 times lower. The observation is **not confirmed**. Over the 24 questions: 21 exact answers each, and 136 calls for `gx` against 156 for grep, 13 % fewer.

**Against the prediction.** The lead predicted 10 to 20 % fewer calls for `gx` and no confirmation; both hold. Nothing here goes against the prediction, which is also the least informative outcome: the run is a fourth on this pair of corpora where the tool changes nothing that this design can see.

**What moved and what did not, between two passes of the same questions.** On angular the unregistered pass had `gx` at 73 calls against 85 and 10 exact answers each; this one has 77 against 77 and 12 against 10. On jellyfin both passes agree: about a quarter fewer calls for `gx` and fewer exact answers (9 against 10, then 9 against 11), as in the smaller-model stage before them (8 against 10). Three Haiku runs out of three give that pair on jellyfin. With one pass each, that is a pattern to test and not a finding: on that corpus `gx` subjects may stop earlier, saving calls and missing a read. T3 of this run is such a case (the `data` folder of the database path, in a file the `gx` subject never opened).

**The BSD tools.** The rule registered for them found no call lost: of the 161 commands of the grep condition the wrapper refused two; none of the 159 that ran drew a complaint about an option when run again, and all but one ended with status 0. The owner's choice to run with what the machine has cost grep nothing here. Script: [`bench/analysis/refused-options/count.py`](../bench/analysis/refused-options/count.py).

**What the machine changed.** The fixed context is about 61,000 tokens instead of 75,000, and at most 20 agents run at once, so the subjects did not start as one batch. Running the benchmark from a clone took one fix: the wrapper called `timeout`, which macOS does not have. Deviations of each run were written and pushed before grading (commit `740ab97`). Result pages: [angular](../bench/results/heldout-angular-1-haiku-join-2/README.md), [jellyfin](../bench/results/heldout-jellyfin-1-haiku-join-2/README.md).

## 2026-11-30 — Pre-registration: three passes on jellyfin, does `gx` lose answers there?

**Question.** On jellyfin, with Claude Haiku, `gx` has had fewer calls and fewer exact answers than grep in three runs of three (8 against 10, 9 against 10, 9 against 11), each of one pass. Is that the tool, its subjects stopping before a read they needed, or what one pass per question gives by chance? The owner agreed to this run on 2026-11-30.

**Design.** The jellyfin half of the run above, three more times: Claude Haiku (the `haiku` alias; the model id of the transcripts is recorded), jellyfin at `ce2884c`, the same twelve questions, the v4 prompts, the same frozen `gx` (SHA-256 `e1899ef1…3ea0`), the same wrapper, the same machine and harness, grep with the BSD tools of macOS. Three passes, each of twelve subjects and one calibration per condition: 78 agents. Run directories `jellyfin-haiku-join-p1` to `-p3`; results in `bench/results/heldout-jellyfin-1-haiku-passes/pass-1` to `pass-3`. The machine runs 20 agents at once: the two conditions of a question start together, and the passes follow one another.

**Which passes count.** The three new ones only. The three earlier runs are where the question comes from; they are shown beside the result and are not added to it.

**Grading.** Blind, one pack per pass with the two conditions mixed, each by a separate agent on Claude Fable with [`grader-v1.en.txt`](../bench/prompts/grader-v1.en.txt). Three graders may not hold the same standard; each one grades both conditions of its pass, so that does not favour a condition.

**Measures.** Over the 36 question-passes of each condition: exact answers (primary); tool calls; the cost that counts calls at a cache-read price of 0.1 on the question-passes exact in both conditions. Per question: the number of passes, of three, in which each condition is exact. `analyze.py` per pass, unchanged, and a script that adds the passes.

**What would count as what**, fixed now.

- **`gx` loses answers on this corpus**: at least 3 fewer exact answers than grep over the 36, and in no pass more than grep.
- **It does not**: a difference of at most 1 over the 36, either way.
- **Undecided**: anything else, `gx` ahead by 2 or more included, which is reported as it is.
- Beside this, on calls: `gx` *makes fewer calls* if they are at least 15 % fewer over the 36.
- If `gx` loses answers, the reading "its subjects stop too early" needs more than the count. It is looked at per question-pass where grep is exact and `gx` is not: whether the `gx` subject made fewer calls than the grep subject of the same pass, and whether what its answer lacks is in a file it never opened. That part is a reading of logs by the lead, who wrote the tool's specs, and is labelled as such.

**Prediction.** `gx` makes 20 to 30 % fewer calls. Its exact answers are 2 to 4 fewer over the 36; the lead puts the chance of "loses answers" by the rule above at two in five, of "does not" at one in four. The losses fall on I1, I2 or T3 more than elsewhere.

**Rules for what goes wrong**, as before: the recorded answer is the answer; a subject that records nothing usable counts as not exact and its question-pass leaves the paired measures; a blocked subject is reported and left out; deviations are written and committed before grading. The rule of the run above for options the BSD tools refuse is applied again.

**Not controlled.** Twelve questions by one author: three passes say how stable the difference is on these questions, not whether it holds on others. A difference of 3 in 36 is small; the rule can be met by chance, and by how often is not known. The grep subject that put two wrapper commands in one call shows that calls and commands can part; both are reported.

## 2026-11-30 — Three passes on jellyfin: `gx` loses answers there

The run registered above was made: 78 subjects on Claude Haiku, three blind graders. Over the 36 question-passes `gx` has 25 exact answers and grep 30; per pass 9 against 10, 9 against 9, 7 against 11. By the rule fixed before the run (three fewer or more, no pass ahead) `gx` **loses answers on this corpus**. It makes 13 % fewer calls (189 against 217), under the 15 % the rule asked to say it makes fewer; its cost that counts calls is 1.11 times lower on the 20 question-passes exact in both.

**Against the prediction.** The lead expected a smaller loss (2 to 4) and a larger saving in calls (20 to 30 %). Both are off in the direction that is worse for `gx`: the tokens are the same in the two conditions (788,447 and 789,871), so the answers are not being lost for a cost that falls much.

**What is lost** (a reading of the graders' notes and the logs by the lead, not blind). Of the ten question-passes where grep is exact and `gx` is not, five lack something that a search or a read would have given (the callers of a function, twice; a path defined in a file never opened; four lists of six; the end of a chain), and five are slips on code that was read. Of grep's five losses the other way, one is of the first kind. The difference between the conditions is there: five against one. In seven of the ten the `gx` subject made fewer calls than its grep counterpart. This is consistent with `gx` subjects stopping before a check that grep subjects make; ten cases do not establish it.

**What weakens it.** Three of the ten rest on marks their grader hesitated over, two of them where the grep answer to the same question got the lenient reading. Read the other way the difference is two or three and the rule is at its edge. And angular shows the opposite on the same day (12 against 10 for `gx`): this is one corpus and twelve questions by one author.

**Where this leaves the tool.** Four runs on jellyfin with this model now agree in direction. The hypothesis worth testing next is narrow: that `gx`'s answers look complete sooner (a symbol's definition and its hits in one reply) and so its subjects skip a check, such as listing the callers, that grep's subjects stumble on while searching. Nothing is built or changed on that until the owner decides. Result page: [three passes](../bench/results/heldout-jellyfin-1-haiku-passes/README.md).

## 2026-11-30 — Pre-registration: a second C# repository, does `gx` lose answers there too?

**Question.** On jellyfin, over three passes, `gx` had 25 exact answers of 36 where grep had 30. Is that jellyfin and its twelve questions, or does it hold on another C# repository with questions written for it? The owner agreed to this run on 2026-11-30.

**Corpus**, chosen by the lead before any question exists: [bitwarden/server](https://github.com/bitwarden/server) at `fd1e5d70b23712950bd5602cbe18299bbb3849b2`. C#, a server application in a domain unlike jellyfin's: about 275,000 lines under `src` and `bitwarden_license`, 362,000 lines of tests, and 1.6 million lines of generated database migrations under `util`. It was picked for its language, its size and its difference of domain, without running either tool on a question. `gx` has not seen it: the binary is the one of the runs above (spec 0007, SHA-256 `e1899ef1…3ea0`), and answers on it in under a second. Added to `scripts/bench-setup.sh`.

**Questions.** Twelve, by an author on Claude Fable given [`question-author-v2.en.txt`](../bench/prompts/question-author-v2.en.txt), not told which tools are compared and kept away from this repository and from the earlier question sets. File `bench/questions/heldout-bitwarden-1.json`, committed before any subject starts. The lead checks that it is well formed and does not otherwise change it; a correction of a reference answer after the runs is reported as such.

**Design.** As the three passes on jellyfin: Claude Haiku, the v4 prompts, three passes of twelve subjects and one calibration per condition, 78 agents, the owner's machine, grep with the BSD tools of macOS. Run directories `bitwarden-haiku-join-p1` to `-p3`; results in `bench/results/heldout-bitwarden-1-haiku-passes/pass-1` to `pass-3`. Grading blind, one pack per pass, three separate agents on Claude Fable with `grader-v1.en.txt`.

**Measures.** Over the 36 question-passes of each condition: exact answers (primary); tool calls; the cost that counts calls at 0.1 on those exact in both; per question, the passes in which each condition is exact. And, from the graders' blind marks, the number of key points marked *missing* and the number marked *wrong* per condition.

**What would count as what**, fixed now, the same rule as on jellyfin.

- **`gx` loses answers on this corpus too**: at least 3 fewer exact answers than grep over the 36, and in no pass more than grep.
- **It does not**: a difference of at most 1 over the 36, either way.
- **Undecided**: anything else, `gx` ahead by 2 or more included.
- On calls: `gx` *makes fewer calls* if they are at least 15 % fewer over the 36.
- **Does it skip a check?** After jellyfin the lead read the lost answers as lacking a search more often with `gx`. The graders' blind marks of those three passes say it less clearly: 5 key points *missing* for `gx` against 3 for grep, and 5 *wrong* against 1. So the reading is put to a count fixed in advance: it is *supported* here if `gx` has at least 3 more key points marked missing than grep over the 36; otherwise it is not, whatever the lead reads in the logs.

**Prediction.** The loss does not come back at the size seen on jellyfin: the difference in exact answers is within 2 either way, and the lead puts "loses answers" at one chance in four. `gx` makes 10 to 20 % fewer calls. The count of missing key points does not support the reading.

**Rules for what goes wrong**, as before, the rule for options the BSD tools refuse included. One more: a question on which neither condition is exact in any pass is reported as a question the model could not answer, and stays in the counts.

**Not controlled.** One more corpus, twelve questions, one author: two repositories are not C#. The author reads the code with grep and sed, which may shape questions toward what text search answers well; that has been so for every question set of this project. The lead chose the corpus knowing the result on jellyfin.

## Open questions

- Why does the session's permission classifier block some bench subjects and not others on near-identical commands? One question (I3, grep) could not be measured because of it.
- At what repository size does grep start to fail: truncated output, wrong answers, many more calls?
- Does a smaller model benefit more from structured output than a larger one?
- On jellyfin, with Claude Haiku, `gx` loses exact answers to grep (25 against 30 over three passes). Is it that its subjects skip a check, and would the same show on another C# repository or with other questions?
- How much of the fixed cost is specific to this harness? With a lean agent prompt, search would be a larger share of the total.
