# Held-out run on C#: jellyfin

Stage 1 of the [three-terrain protocol](../../protocol-three-terrains.md), registered and pushed before the run (commit `5e930db`). 2026-11-30.

- **Corpus**: jellyfin (commit `ce2884c`, 376,000 lines of C#).
- **Conditions**: grep, sed and the like through the wrapper, against `gx` as merged at spec 0007. Claude Sonnet, one subject per question and condition, one calibration agent per condition.
- **Questions**: [`bench/questions/heldout-jellyfin-1.json`](../../questions/heldout-jellyfin-1.json), twelve, by an author on Claude Fable.
- **Grading**: blind, by a separate agent on Claude Fable.

## Result

**Against `gx`, by the criteria registered before the run**: as many exact answers as grep (11 each), and a cost that counts calls higher than grep's (0.87x: grep is the cheaper one).

| | grep | gx |
|---|---|---|
| Exact answers, of 12 | 11 | 11 |
| Tokens attributable to search, on the 10 questions exact in both | 125,123 | 139,828 (0.89x) |
| Tool calls, all 12 questions | 56 | 61 |
| Duration, all 12 questions | 454 s | 416 s |
| Cost that counts calls, grep / gx, exact in both, cache read at 0.05 | | 0.87x |
| All tokens of the 12 subjects, divided by the exact answers | 94,964 | 95,866 |

No command was refused by the wrapper and none reached the 30,000-byte limit, in either condition.

## Per question

| Id | grep | gx | grep search tokens | gx search tokens | grep / gx |
|---|---|---|---|---|---|
| L1 | exact | exact | 6,883 | 8,082 | 0.85x |
| L2 | exact | exact | 15,330 | 16,232 | 0.94x |
| L3 | exact | exact | 4,931 | 6,049 | 0.82x |
| I1 | partial | exact | 5,313 | 7,475 | 0.71x |
| I2 | exact | exact | 7,814 | 14,212 | 0.55x |
| I3 | exact | exact | 20,998 | 18,098 | 1.16x |
| T1 | exact | exact | 18,338 | 14,875 | 1.23x |
| T2 | exact | exact | 14,434 | 17,399 | 0.83x |
| T3 | exact | exact | 19,821 | 23,537 | 0.84x |
| A1 | exact | exact | 6,483 | 10,471 | 0.62x |
| A2 | exact | exact | 10,091 | 10,873 | 0.93x |
| A3 | exact | partial | 16,386 | 9,436 | 1.74x |

## Notes

- `gx` subjects made more calls than grep subjects here (61 against 56), the first time in six runs.
- The two partial answers are on different questions (grep I1, `gx` A3), each for one key point not stated. The grader notes that a more lenient reading would make the grep one exact.
- Five `gx` subjects used `callers`, five `def`, one `impls`. All twelve batched commands with `+`.
- **Grep was not in difficulty.** Its subjects needed about five commands a question and answered 11 of 12 exactly. With answers this good on both sides there is little room for a tool to show better ones.
- **The question author was not fully blind.** The project's `CLAUDE.md` made it open `AGENTS.md` before it read the instruction not to; it reported it. It therefore knew that a tool named `gx` exists and what the roles are, not what the tool does. It says it did not use it.
- **One pass per question.** The variation between two passes of the same question was about 10 % in the earlier runs; differences of that size in the table mean nothing.
- **The grader's standard**: a key point is right when its central claim and main location are given. It lists the answers a stricter reading would move to partial; they are in both conditions.

## Files

`usage.csv` (tokens, tool uses and duration per subject), `grades-blind.json` and `grading-key.json`, `grep/` and `gx/` (logs of every command and the answers).
