# Held-out run on C# with a smaller model: Claude Haiku on jellyfin

The stage registered in the [three-terrain protocol](../../protocol-three-terrains.md) under "A smaller model on the corpora of stage 1", pushed before the run (commit `198ed5c`). 2026-11-30.

- **Design**: [stage 1 on jellyfin](../heldout-jellyfin-1/README.md) with only the subject model changed to Claude Haiku. Same corpus and commit, questions, prompts, wrapper and frozen `gx` binary (spec 0007).
- **Grading**: blind, by a separate agent on Claude Fable, on the 24 Haiku answers.
- **One deviation**, with its rule written and pushed before grading ([`DEVIATIONS.md`](DEVIATIONS.md), commit `5395abd`): the `gx` subject of T1 mistyped the command that records the answer, and nothing usable was recorded. By that rule the question counts as not exact for `gx` and is left out of the paired measures; the text the subject gave in its final message was graded blind all the same, and the result under that second reading is given beside the first.

## Result

**Against `gx`, by the criteria registered before the run**: it has 8 exact answers of 12 where grep has 10 (9 if the unrecorded answer is counted). Its cost that counts calls is 1.18 times lower than grep's, which would have met the 1.15 asked.

| | grep | gx | gx, unrecorded answer counted |
|---|---|---|---|
| Exact answers, of 12 | 10 | 8 | 9 |
| Tokens attributable to search, on the questions exact in both | 220,766 | 173,292 (1.27x, on 8) | 1.30x on 9 |
| Tool calls, all 12 subjects | 146 | 118 | |
| Duration, all 12 subjects | 665 s | 549 s | |
| Cost that counts calls, grep / gx, exact in both, cache read at 0.1 | | 1.18x | 1.24x |
| All tokens of the 12 subjects, divided by the exact answers | 120,431 | 142,904 | 127,026 |

No command was refused by the wrapper and none reached the 30,000-byte limit, in either condition.

## Per question

| Id | grep | gx | grep search tokens | gx search tokens | grep / gx | grep calls | gx calls |
|---|---|---|---|---|---|---|---|
| L1 | exact | exact | 13,736 | 9,051 | 1.52x | 7 | 6 |
| L2 | exact | exact | 37,521 | 27,690 | 1.36x | 20 | 21 |
| L3 | exact | exact | 7,759 | 17,259 | 0.45x | 6 | 9 |
| I1 | partial | partial | 10,274 | 8,456 | 1.21x | 6 | 4 |
| I2 | partial | partial | 22,406 | 20,229 | 1.11x | 11 | 11 |
| I3 | exact | exact | 40,340 | 25,610 | 1.58x | 10 | 8 |
| T1 | exact | not recorded (exact if counted) | 29,517 | 19,776 | 1.49x | 16 | 9 |
| T2 | exact | exact | 29,013 | 20,483 | 1.42x | 25 | 11 |
| T3 | exact | exact | 46,890 | 33,701 | 1.39x | 15 | 15 |
| A1 | exact | partial | 20,370 | 20,505 | 0.99x | 17 | 7 |
| A2 | exact | exact | 18,162 | 17,133 | 1.06x | 6 | 9 |
| A3 | exact | exact | 27,345 | 22,365 | 1.22x | 7 | 8 |

## Notes

- **Where `gx` loses its answers.** I1 and I2 are graded partial in both conditions, for the same omission and the same mistake. A1 is exact with grep and partial with `gx`: the `gx` answer does not mention two things of a similar name that the fourth key point lists; the grader counted as right another answer that mentions one of the two, so this mark is a near one. T1 is the unrecorded answer. Neither loss can be tied to the tool by the logs.
- **The opposite of angular.** There `gx` had two more exact answers and cost 5 % more; here it has two fewer and costs 18 % less. Twelve questions and one pass do not separate either from chance.
- **Haiku against Sonnet, same questions.** With grep: 10 exact answers against 11, 146 calls against 56, twice the search tokens.
- Eight `gx` subjects of twelve joined commands with `+`. One grep subject (T3) first mistyped the path of the recording command, which recorded nothing; it counts as one call.
- **One pass per question**, a grader that is a second run of stage 1's instructions and not the same run. The grader lists the answers a stricter reading would move to partial; they are in both conditions.

## Files

`usage.csv` (the unrecorded answer has the status `failed`), `DEVIATIONS.md`, `grades-blind.json` and `grading-key.json`, `summary.csv`, `grep/` and `gx/` (logs, answers, and `gx/unrecorded/T1.md`).
