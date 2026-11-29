# Held-out run 3: grep against gx (spec 0003) on zed, 1.9 million lines

- Date: 2026-11-29
- Target: zed at `a36d4850f3c087bfef8a3552e2e15d72d97efdf4` (1,887,361 lines of Rust, 2,073 files)
- Questions: `bench/questions/heldout-zed-1.json`, written by an agent that knew nothing of `gx`
- Tool under test: `gx` as merged from spec 0003, frozen for the run
- Subject: one fresh agent per question and condition, Claude Sonnet; a second pass on four questions
- Pre-registration: `docs/research-log.md`, entry "Pre-registration: grep against gx (spec 0003) on a repository of 1.9 million lines", pushed before the run (commit `26c7210`)

## Outcome in one paragraph

The hypothesis of this run is not supported. On a repository 3.6 times the size of nushell, the token advantage of `gx` did not widen; it disappeared. On the 11 questions graded exact in both conditions, `gx` used 4 % more search-attributable tokens than grep (ratio 0.96x). Its answers were as good or better: 12 exact of 12, against 11 for grep. It made 17 % fewer tool calls and finished 13 % sooner. Grep did not struggle: no command of either condition reached the 30,000-byte limit.

## Files

| File | Content |
|---|---|
| `summary.csv` | One row per question and condition (first pass), written by `bench/tools/analyze.py` |
| `usage.csv` | Raw harness figures for every agent, calibration runs and second passes included |
| `grades-blind.json`, `grading-key.json` | The grader's output by neutral label, and the key it did not have |
| `grep/`, `gx/` | Wrapper logs and verbatim answers of the first pass |
| `grep-p2/`, `gx-p2/` | The same for the second pass on L1, I1, T1, A1 |

Every figure of the first pass can be recomputed with `python3 bench/tools/analyze.py bench/results/heldout-zed-1`.

## Results

On the 11 questions graded exact in both conditions (the primary measure):

| Metric | grep | gx | Ratio |
|---|---|---|---|
| Search-attributable tokens, total | 134,993 | 141,211 | 0.96x |
| Bytes read, total | 246,959 | 250,717 | 0.99x |
| Tool calls, total | 68 | 56 | 1.21x |
| Duration, total | 377 s | 328 s | 1.15x |
| Cost that counts calls, cache read at 0.05 (secondary, registered) | 450,365 | 410,870 | 1.10x |
| The same at 0.1 | 731,988 | 645,226 | 1.13x |

On all 12 questions:

| Metric | grep | gx | Ratio |
|---|---|---|---|
| Exact answers | 11 | 12 | |
| Key points right | 61 of 62 | 62 of 62 | |
| Search-attributable tokens, total | 150,411 | 159,161 | 0.95x |
| Bytes read, total | 280,041 | 288,233 | 0.97x |
| Tool calls, total | 75 | 62 | 1.21x |
| Wrapper commands, total | 86 | 60 | |
| Duration, total | 414 s | 362 s | 1.15x |
| Agent tokens, total | 1,039,923 | 1,048,673 | 0.99x |

By family, search-attributable tokens: localisation 0.90x, impact 1.11x, tracing 0.97x, absence 0.79x.

Per question:

| Question | grep grade | gx grade | grep tokens | gx tokens | Ratio | grep calls | gx calls |
|---|---|---|---|---|---|---|---|
| L1 | exact | exact | 11,238 | 9,120 | 1.23x | 8 | 4 |
| L2 | exact | exact | 13,175 | 17,830 | 0.74x | 7 | 7 |
| L3 | exact | exact | 15,961 | 17,747 | 0.90x | 8 | 5 |
| I1 | exact | exact | 4,572 | 8,642 | 0.53x | 8 | 4 |
| I2 | exact | exact | 20,730 | 13,847 | 1.50x | 6 | 5 |
| I3 | exact | exact | 8,091 | 7,581 | 1.07x | 3 | 3 |
| T1 | exact | exact | 21,866 | 20,852 | 1.05x | 11 | 8 |
| T2 | partial | exact | 15,418 | 17,950 | 0.86x | 7 | 6 |
| T3 | exact | exact | 15,806 | 15,702 | 1.01x | 6 | 5 |
| A1 | exact | exact | 8,444 | 13,668 | 0.62x | 4 | 8 |
| A2 | exact | exact | 10,983 | 9,812 | 1.12x | 3 | 4 |
| A3 | exact | exact | 4,127 | 6,410 | 0.64x | 4 | 3 |

## How much a run varies

Four questions were run twice in each condition. All sixteen answers were graded exact.

| Condition | Question | Pass 1 | Pass 2 | Difference |
|---|---|---|---|---|
| grep | L1 | 11,238 | 8,900 | 23 % |
| grep | I1 | 4,572 | 4,402 | 4 % |
| grep | T1 | 21,866 | 20,296 | 7 % |
| grep | A1 | 8,444 | 7,853 | 7 % |
| gx | L1 | 9,120 | 10,115 | 10 % |
| gx | I1 | 8,642 | 7,815 | 10 % |
| gx | T1 | 20,852 | 29,156 | 33 % |
| gx | A1 | 13,668 | 16,270 | 17 % |

The median difference between two passes is 10 %, the mean 14 %, on search-attributable tokens. Over a dozen questions that leaves a ratio uncertain by several points: 0.96x here is not clearly below 1, and the 1.15x and 1.18x of the earlier runs were not clearly apart. It does not make 0.96x compatible with 1.5x.

## Where the bytes went

Replaying each logged command on its own:

| | grep | gx |
|---|---|---|
| Output of searches | about 104,000 bytes | 127,437 bytes (`search` 105,345, `impls` 12,000, `callers` 6,045, others 4,047) |
| Source code read | about 164,000 bytes | 154,955 bytes (`show`, 72 commands) |

On nushell `gx` had returned a third less search output than grep. Here it returns more. Two reasons can be read in the logs.

- The grep subjects kept their output small themselves: narrow patterns, and `| head -40` on anything broad. One line per match, `file:line:text`, is hard to beat when matches are scattered one per file, which is what a large repository gives. `gx` prints a file line, a symbol line and a row for such a match.
- Two questions asked which implementations of a trait override one method. The `gx` subjects ran `gx impls <Trait>`, which lists every implementation with all its methods and filled its 6,000-byte budget each time. The grep subjects searched for `fn <method>` and got under 1,000 bytes.

## Which gx features the agents used

| Feature | Subjects using it, of 12 |
|---|---|
| `search` | 12 |
| `+` batching | 11 |
| `show` | 10 |
| `--brief` | 9 |
| `callers` | 4 |
| `def` | 3 |
| `impls` | 2 |
| `--depth` | 2 |
| `matches`, `outline`, `show` of a whole file | 1 each |
| `show` by symbol name, `--why` | 0 |

Nine subjects of twelve passed `--brief`. In run 2 five did. The agents keep asking for less than the default of spec 0002 gives.

## Predictions against outcome

| Prediction | Outcome |
|---|---|
| 6 to 10 exact in each condition, within 2 of each other | 11 and 12: above the range, within 1 |
| Primary ratio 1.1x to 1.5x | Wrong: 0.96x |
| Cost that counts calls, at 0.05: 1.2x to 1.7x | Wrong: 1.10x |
| Tool calls 20 % to 40 % fewer with gx | Wrong: 17 % fewer |
| At least 4 grep commands truncated | Wrong: none |
| Duration 10 % to 40 % longer with gx | Wrong: 13 % shorter |
| `callers` by at least 5 | Wrong: 4 |
| `show` of a whole file by at least 2 | Wrong: 1 |
| `+` batching by at least 10 | 11 |
| Between two passes, 10 % to 30 % | 10 % (median) |
| What would count against the hypothesis: a primary ratio no higher than 1.18x | It is 0.96x |

Seven predictions of ten were wrong. The five about cost and time all erred in the same direction: they assumed that size would hurt grep.

## What did not go as planned

- All agents were launched in the foreground as registered. Fixed costs were stable: 74,133, 74,119 and 74,051 tokens for grep, 74,647, 74,667 and 74,693 for `gx`.
- The grader said which standard it applied where it hesitated: a key point is right when its central claim and main location are stated. With a stricter reading, two grep answers (T1, A1) and one to three `gx` answers (T1, and possibly A1 and A2) would be partial. Two answers that open with a wrong statement and then correct it (grep L3, gx I3) were graded on the correction. None of this changes the conclusion.

## Reading

Size alone does not make grep fail, at least not at 1.9 million lines with this model. The agent adapts: it narrows its pattern and cuts its own output. The premise of this project's hypothesis, that classic tools flood an agent with text it must then read, held on the small pilot, weakly on nushell, and not here.

What `gx` kept is completeness and fewer round trips. On tokens it lost what it had, because on a large repository its output per match is heavier than grep's and one of its commands answers a wider question than the one asked.

Its speed was the surprise. A `gx` command on a common name takes 2.5 to 2.9 s on this repository, a hundred times grep, and the `gx` condition still finished 13 % sooner, because it made fewer calls and a model turn costs more than 2.5 s.

## Limits

- One pass per question for the comparison; the second pass covers four questions.
- Three of the twelve reference answers were re-derived by the research lead.
- One repository of this size, one model.
- The split of bytes comes from replaying commands one at a time and, for grep, attributes each segment of a pipeline to its first command; it covers 267,861 of the 280,041 bytes logged.
