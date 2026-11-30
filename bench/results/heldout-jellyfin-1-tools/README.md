# Other tools on C#: jellyfin

The stage registered in the [three-terrain protocol](../../protocol-three-terrains.md) under "Other tools on the corpora of stage 1", pushed before the run (commit `e9e1d8a`). 2026-11-30.

- **Corpus and questions**: those of [stage 1](../heldout-jellyfin-1/README.md): jellyfin (commit `ce2884c`), the same twelve questions.
- **Conditions**: tilth 0.15.0 and Probe 0.6.0, each as a command through the logging wrapper, with its own help in the prompt. Claude Sonnet, one subject per question and tool, one calibration agent per tool. The grep and `gx` columns are those of stage 1, run earlier the same day; they were not run again.
- **Grading**: blind, by a separate agent on Claude Fable, on a pack of the 24 new answers under neutral labels.

## Result

**Against both tools, by the criteria registered before the run.** Each has grep's eleven exact answers; the cost that counts calls is 1.9 times higher with tilth (0.53x) and 2.1 times higher with Probe (0.47x).

| | grep | gx | tilth | probe |
|---|---|---|---|---|
| Exact answers, of 12 | 11 | 11 | 11 | 11 |
| Tool calls, all questions | 56 | 61 | 120 | 126 |
| Duration, all questions | 454 s | 416 s | 488 s | 772 s |
| Tokens attributable to search, all questions | 146,822 | 156,739 | 208,534 | 291,344 |
| All tokens divided by the exact answers | 94,964 | 95,866 | 102,285 | 112,110 |
| Search tokens, grep / tool, questions exact in both | 1 | 0.89x on 10 | 0.72x on 10 | 0.54x on 10 |
| Cost that counts calls, grep / tool, questions exact in both | 1 | 0.87x on 10 | 0.53x on 10 | 0.47x on 10 |

The ratios are grep divided by the tool: below 1, the tool costs more. From each tool's subjects its own calibration is subtracted, so the length of its help is not counted against it; from `gx`'s, the grep calibration, as stage 1 did. Table made by [`bench/tools/conditions.py`](../../tools/conditions.py).

## Per question

| Id | grep grade | grep search tokens | grep calls | gx grade | gx search tokens | gx calls | tilth grade | tilth search tokens | tilth calls | probe grade | probe search tokens | probe calls |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| L1 | exact | 6,883 | 4 | exact | 8,082 | 3 | exact | 8,298 | 5 | exact | 8,534 | 5 |
| L2 | exact | 15,330 | 9 | exact | 16,232 | 6 | partial | 19,429 | 14 | exact | 25,149 | 11 |
| L3 | exact | 4,931 | 2 | exact | 6,049 | 3 | exact | 8,407 | 5 | exact | 15,985 | 4 |
| I1 | partial | 5,313 | 3 | exact | 7,475 | 3 | exact | 13,831 | 8 | exact | 18,545 | 8 |
| I2 | exact | 7,814 | 3 | exact | 14,212 | 5 | exact | 18,226 | 4 | partial | 26,894 | 14 |
| I3 | exact | 20,998 | 4 | exact | 18,098 | 6 | exact | 34,906 | 10 | exact | 23,940 | 14 |
| T1 | exact | 18,338 | 6 | exact | 14,875 | 8 | exact | 15,928 | 9 | exact | 23,729 | 9 |
| T2 | exact | 14,434 | 6 | exact | 17,399 | 6 | exact | 16,139 | 14 | exact | 27,586 | 8 |
| T3 | exact | 19,821 | 5 | exact | 23,537 | 6 | exact | 22,286 | 13 | exact | 46,314 | 12 |
| A1 | exact | 6,483 | 3 | exact | 10,471 | 6 | exact | 14,492 | 10 | exact | 20,155 | 9 |
| A2 | exact | 10,091 | 4 | exact | 10,873 | 5 | exact | 13,760 | 12 | exact | 18,875 | 11 |
| A3 | exact | 16,386 | 7 | partial | 9,436 | 4 | exact | 22,832 | 16 | exact | 35,638 | 21 |

## What the logs show

- **Twice the calls.** The grep subjects sent 66 commands, 48 of them several joined in one call, 245,084 bytes. The tilth subjects sent 120 commands, 1 joined, 383,150 bytes; the Probe subjects 125 commands, 2 joined, 517,358 bytes. A grep subject typically writes a search and several reads in one call, separated by `;`, and `gx` has `+` for that in its help. The wrapper allowed `;` with the tools too, and their subjects almost never used it: the prompt, written by the research lead, says that only the tool's command is allowed, without pipe or redirection, and shows one command. See the limits.
- **More text returned.** Per question, tilth returned about 1.6 times the bytes of grep and Probe 2.1 to 2.4 times. Both show the code around a hit; much of it was not needed for the answer.
- **How tilth was used**: 42 reads of a range of lines (`--section`), 21 searches with `--expand`, 52 plain searches or whole-file reads, 5 `grok`. A third to a half of the commands read lines of a file whose place the subject already knew. The command made to answer in one step (`grok`: definition, body, callers) was used a dozen times in the two corpora.
- **How Probe was used**: 90 `search`, 33 `extract`, 2 `query`.
- **The two answers graded partial**: tilth on L2 gives the four key points and places the per-user setting in the wrong file; Probe on I2 gives the key points and says a value has to be fetched at a call site that already receives it. Each is one false statement beside a right answer.
- Two `probe query` commands ended with exit status 134, an abort of the program. One tilth command reached the 30,000-byte limit.

## Limits

- **The count of calls is partly made by the prompt.** It did not show that commands can be joined, and the cost that counts calls charges each call. The tokens attributable to search do not depend on the number of calls: by them alone tilth costs 1.4 to 1.5 times grep on the two corpora, and Probe 1.9 to 2.0 times. The verdict does not change; the size of the difference for tilth does.
- **Commands, not MCP servers.** Both tools are made to be called as MCP tools; tilth then avoids showing twice what a session has seen. This run measures what the tools return, called as `gx` is called, and not their integration.
- **Help not written for this use.** The subjects had what each tool prints for `--help`. The research lead wrote `gx`'s help for agents; nobody did so here.
- **The subjects know grep.** A model has seen grep and sed countless times and these tools hardly ever. A part of the difference is the cost of a first use.
- **One pass per question**, and two graders with the same instructions for stage 1 and for this stage. Differences of 10 % mean nothing; these are of 2 to 1.
- The grader's standard and the answers a stricter reading would move to partial are in the notes of `grades-blind.json`; the lenient reading was applied to both tools alike.

## Files

`usage.csv`, `grades-blind.json` and `grading-key.json`, `tilth/` and `probe/` (logs of every command and the answers).
