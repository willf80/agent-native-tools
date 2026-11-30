# Other tools on TypeScript: angular

The stage registered in the [three-terrain protocol](../../protocol-three-terrains.md) under "Other tools on the corpora of stage 1", pushed before the run (commit `e9e1d8a`). 2026-11-30.

- **Corpus and questions**: those of [stage 1](../heldout-angular-1/README.md): angular, `packages/` (commit `63fa515`), the same twelve questions.
- **Conditions**: tilth 0.15.0 and Probe 0.6.0, each as a command through the logging wrapper, with its own help in the prompt. Claude Sonnet, one subject per question and tool, one calibration agent per tool. The grep and `gx` columns are those of stage 1, run earlier the same day; they were not run again.
- **Grading**: blind, by a separate agent on Claude Fable, on a pack of the 24 new answers under neutral labels.

## Result

**Against both tools, by the criteria registered before the run.** tilth has grep's twelve exact answers and its cost that counts calls is 2.2 times higher (0.46x). Probe has two exact answers fewer than grep and its cost is 2.0 times higher (0.51x).

| | grep | gx | tilth | probe |
|---|---|---|---|---|
| Exact answers, of 12 | 12 | 11 | 12 | 10 |
| Tool calls, all questions | 66 | 57 | 163 | 121 |
| Duration, all questions | 438 s | 409 s | 521 s | 769 s |
| Tokens attributable to search, all questions | 141,514 | 150,526 | 218,224 | 313,180 |
| All tokens divided by the exact answers | 86,647 | 95,344 | 94,615 | 125,497 |
| Search tokens, grep / tool, questions exact in both | 1 | 0.93x on 11 | 0.65x on 12 | 0.49x on 10 |
| Cost that counts calls, grep / tool, questions exact in both | 1 | 1.02x on 11 | 0.46x on 12 | 0.51x on 10 |

The ratios are grep divided by the tool: below 1, the tool costs more. From each tool's subjects its own calibration is subtracted, so the length of its help is not counted against it; from `gx`'s, the grep calibration, as stage 1 did. Table made by [`bench/tools/conditions.py`](../../tools/conditions.py).

## Per question

| Id | grep grade | grep search tokens | grep calls | gx grade | gx search tokens | gx calls | tilth grade | tilth search tokens | tilth calls | probe grade | probe search tokens | probe calls |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| L1 | exact | 11,558 | 4 | exact | 15,346 | 4 | exact | 16,665 | 16 | exact | 23,262 | 7 |
| L2 | exact | 11,974 | 6 | exact | 11,007 | 4 | exact | 14,530 | 16 | exact | 18,002 | 8 |
| L3 | exact | 5,540 | 4 | exact | 9,945 | 5 | exact | 13,647 | 12 | exact | 14,853 | 2 |
| I1 | exact | 14,439 | 8 | partial | 13,630 | 4 | exact | 30,865 | 15 | exact | 42,123 | 17 |
| I2 | exact | 7,802 | 5 | exact | 10,559 | 4 | exact | 25,814 | 12 | partial | 30,901 | 12 |
| I3 | exact | 8,801 | 4 | exact | 6,807 | 3 | exact | 11,427 | 11 | partial | 24,741 | 15 |
| T1 | exact | 12,257 | 5 | exact | 16,202 | 7 | exact | 18,321 | 16 | exact | 16,269 | 4 |
| T2 | exact | 20,897 | 7 | exact | 20,008 | 7 | exact | 21,677 | 12 | exact | 33,745 | 14 |
| T3 | exact | 22,231 | 9 | exact | 17,353 | 7 | exact | 19,866 | 17 | exact | 34,171 | 10 |
| A1 | exact | 8,981 | 5 | exact | 9,745 | 4 | exact | 14,825 | 16 | exact | 14,497 | 10 |
| A2 | exact | 9,280 | 4 | exact | 10,052 | 2 | exact | 18,615 | 10 | exact | 47,505 | 9 |
| A3 | exact | 7,754 | 5 | exact | 9,872 | 6 | exact | 11,972 | 10 | exact | 13,111 | 13 |

## What the logs show

- **Twice the calls.** The grep subjects sent 83 commands, 50 of them several joined in one call, 244,365 bytes. The tilth subjects sent 160 commands, none joined, 396,310 bytes; the Probe subjects 121 commands, 1 joined, 591,701 bytes. A grep subject typically writes a search and several reads in one call, separated by `;`, and `gx` has `+` for that in its help. The wrapper allowed `;` with the tools too, and their subjects almost never used it: the prompt, written by the research lead, says that only the tool's command is allowed, without pipe or redirection, and shows one command. See the limits.
- **More text returned.** Per question, tilth returned about 1.6 times the bytes of grep and Probe 2.1 to 2.4 times. Both show the code around a hit; much of it was not needed for the answer.
- **How tilth was used**: 79 reads of a range of lines (`--section`), 36 searches with `--expand`, 38 plain searches or whole-file reads, 7 `grok`. A third to a half of the commands read lines of a file whose place the subject already knew. The command made to answer in one step (`grok`: definition, body, callers) was used a dozen times in the two corpora.
- **How Probe was used**: 91 `search`, 28 `extract`, 2 `query`.
- **The two Probe answers graded partial** (I2, I3) each overlook one class among those that implement an interface, and say so in a count (three classes where there are four; two that break where there are three). Both questions ask who implements what; Probe has no command for it, and its subjects searched for the names as text.
- **One tilth command was refused** by the wrapper (the subject left out the word `tilth`). Three `probe query` commands in the two corpora ended with exit status 134, an abort of the program. One Probe command reached the 30,000-byte limit.

## Limits

- **The count of calls is partly made by the prompt.** It did not show that commands can be joined, and the cost that counts calls charges each call. The tokens attributable to search do not depend on the number of calls: by them alone tilth costs 1.4 to 1.5 times grep on the two corpora, and Probe 1.9 to 2.0 times. The verdict does not change; the size of the difference for tilth does.
- **Commands, not MCP servers.** Both tools are made to be called as MCP tools; tilth then avoids showing twice what a session has seen. This run measures what the tools return, called as `gx` is called, and not their integration.
- **Help not written for this use.** The subjects had what each tool prints for `--help`. The research lead wrote `gx`'s help for agents; nobody did so here.
- **The subjects know grep.** A model has seen grep and sed countless times and these tools hardly ever. A part of the difference is the cost of a first use.
- **One pass per question**, and two graders with the same instructions for stage 1 and for this stage. Differences of 10 % mean nothing; these are of 2 to 1.
- The grader's standard and the answers a stricter reading would move to partial are in the notes of `grades-blind.json`; the lenient reading was applied to both tools alike.

## Files

`usage.csv`, `grades-blind.json` and `grading-key.json`, `tilth/` and `probe/` (logs of every command and the answers).
