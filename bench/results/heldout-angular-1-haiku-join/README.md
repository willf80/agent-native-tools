# One sentence about joining calls, Claude Haiku on TypeScript: angular

Registered in the research log ("Pre-registration: is the smaller model's number of calls habit?") and pushed before the run (commit `eea065e`). 2026-11-30.

- **Design**: the [smaller-model stage](../heldout-angular-1-haiku/README.md) again, with one sentence added to rule 4 of both prompts ([grep](../../prompts/condition-grep-v4.fr.txt), [`gx`](../../prompts/condition-gx-v4.fr.txt)): do not spend a call on a single read; put the reads and the next search in the same call. Same corpus, questions, model, wrapper and frozen `gx`.
- **Compared with**: that stage, run earlier the same day with the v3 prompts ("before" below).
- **Grading**: blind, by a separate agent on Claude Fable.

## Result

**The calls fall, in both conditions.** Over the two corpora, 38 % fewer calls with grep and 45 % fewer with `gx`, for the same tokens and the same time. By the rule fixed before the run, the smaller model's reads were habit, and a sentence is enough to remove them.

This corpus:

| | grep before | grep after | change | gx before | gx after | change |
|---|---|---|---|---|---|---|
| exact | 10 | 10 | +0 | 12 | 10 | -2 |
| calls | 130 | 85 | -35 % | 139 | 73 | -47 % |
| commands | 129 | 85 | -34 % | 138 | 68 | -51 % |
| joined | 42 | 70 | +67 % | 23 | 64 | +178 % |
| tokens | 234,419 | 252,248 | +8 % | 267,077 | 267,560 | +0 % |
| duration | 565 | 614 | +9 % | 573 | 571 | -0 % |
| cost | 1,423,544 | 1,076,744 | -24 % | 1,580,321 | 1,004,127 | -36 % |

Both corpora ([the other](../heldout-jellyfin-1-haiku-join/README.md)):

| | grep before | grep after | change | gx before | gx after | change |
|---|---|---|---|---|---|---|
| exact | 20 | 20 | +0 | 20 | 19 | -1 |
| calls | 276 | 172 | -38 % | 257 | 142 | -45 % |
| commands | 281 | 172 | -39 % | 257 | 134 | -48 % |
| joined | 70 | 144 | +106 % | 51 | 113 | +122 % |
| tokens | 537,752 | 522,023 | -3 % | 497,671 | 501,256 | +1 % |
| duration | 1,230 | 1,262 | +3 % | 1,122 | 1,081 | -4 % |
| cost | 3,136,839 | 2,202,934 | -30 % | 2,915,204 | 1,917,522 | -34 % |

`exact`: answers graded exact, of 12 per corpus and condition. `calls`: harness tool uses minus two. `commands`: lines of the wrapper's logs; `joined`: those that hold several commands. `tokens`: above the condition's own calibration. `duration` in seconds. `cost`: the cost that counts calls, cache read at 0.1. Table made by [`compare_prompts.py`](../../analysis/one-call/compare_prompts.py).

## Notes

- **Both conditions pass the rule fixed before the run**: at least 20 % fewer calls over the 24 questions, and not more than one exact answer fewer. For grep the exact answers do not move (20 and 20). For `gx` they go from 20 to 19, which the rule allows; counted with the answer its subject failed to record in the earlier run, they go from 21 to 19, which the rule would not allow. A loss of answers with `gx` is not shown and not excluded.
- **Tokens and duration do not move.** The subjects read as much and take as long; they do it in fewer calls. The whole gain is in the fixed context not read again: 30 % of the cost with grep and 34 % with `gx`, which is 1.42x and 1.52x.
- **The pure reads are gone.** With `gx`, calls that hold only `show` commands were 43 % and 42 % of the calls on the two corpora; they are 15 % and 17 %, Sonnet's level. All twelve `gx` subjects of each corpus used `+`; four and eight did before.
- **An observation that was not registered.** With this prompt `gx` makes 142 calls where grep makes 172, and on the questions exact in both its cost that counts calls is 1.16 times lower on angular and 1.25 times lower on jellyfin. By the criteria of stage 1 that would count for `gx` on angular (10 exact answers each) and against it on jellyfin (9 against 10). Nothing was fixed in advance about this comparison; it is a reason for a registered run, not a result.
- **Not a control run.** The comparison is with runs made hours earlier with the v3 prompts. One pass per question. The graders are separate runs of the same instructions; each lists the answers a stricter or a more lenient reading would move.
- Deviations noted before grading are in [`DEVIATIONS.md`](DEVIATIONS.md).

## Files

`usage.csv`, `DEVIATIONS.md`, `grades-blind.json` and `grading-key.json`, `summary.csv`, `grep/` and `gx/` (logs of every command and the answers).
