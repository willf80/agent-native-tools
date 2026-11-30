# Held-out run on text, configuration: the Prometheus community Helm charts

Stage 2 of the [three-terrain protocol](../../protocol-three-terrains.md), registered and pushed before the run (commit `845f642`). 2026-11-30.

- **Corpus**: prometheus-community/helm-charts at `b765d34` (244,000 lines in 1,270 files, 44 charts: YAML values, Go templates, READMEs).
- **What `gx` has there**: Nothing but text: `gx` has no structure for YAML or for Go templates.
- **Conditions**: grep, sed and the like through the wrapper, against `gx` as merged at spec 0007. Claude Sonnet, one subject per question and condition, one calibration agent per condition.
- **Questions**: [`bench/questions/heldout-helmcharts-1.json`](../../questions/heldout-helmcharts-1.json), twelve, by an author on Claude Fable.
- **Grading**: blind, by a separate agent on Claude Fable.

## Result

**Against `gx`, by the criteria registered before the run**: one exact answer fewer than grep (11 against 12). Its cost that counts calls is 1.14 times lower, a little short of the 1.15 asked.

| | grep | gx |
|---|---|---|
| Exact answers, of 12 | 12 | 11 |
| Tokens attributable to search, on the 11 questions exact in both | 82,045 | 93,571 (0.88x) |
| Tool calls, all 12 questions | 63 | 48 |
| Duration, all 12 questions | 363 s | 322 s |
| Cost that counts calls, grep / gx, exact in both, cache read at 0.05 |  | 1.14x |
| All tokens of the 12 subjects, divided by the exact answers | 82,490 | 90,847 |

## Per question

| Id | grep | gx | grep search tokens | gx search tokens | grep / gx | grep calls | gx calls |
|---|---|---|---|---|---|---|---|
| L1 | exact | exact | 5,443 | 7,174 | 0.76x | 3 | 3 |
| L2 | exact | exact | 4,067 | 5,625 | 0.72x | 2 | 2 |
| L3 | exact | exact | 4,551 | 6,599 | 0.69x | 3 | 4 |
| I1 | exact | exact | 9,636 | 7,841 | 1.23x | 3 | 4 |
| I2 | exact | exact | 7,737 | 8,528 | 0.91x | 7 | 5 |
| I3 | exact | exact | 7,709 | 9,837 | 0.78x | 8 | 6 |
| T1 | exact | exact | 10,045 | 11,239 | 0.89x | 9 | 5 |
| T2 | exact | exact | 6,438 | 8,008 | 0.80x | 4 | 5 |
| T3 | exact | partial | 9,967 | 7,874 | 1.27x | 2 | 2 |
| A1 | exact | exact | 6,214 | 7,364 | 0.84x | 5 | 4 |
| A2 | exact | exact | 8,833 | 9,092 | 0.97x | 9 | 4 |
| A3 | exact | exact | 11,372 | 12,264 | 0.93x | 8 | 4 |

## Notes

- **The one answer graded partial** (`gx`, T3) has every key point right and says that a default list holds 29 entries where it holds 28; the answer itself lists 28 names. A slip of counting, which the grader says a more lenient reading would let pass. Nothing ties it to the tool.
- **Fewer calls and more tokens with `gx`**: 48 calls against 63, and 14 % more tokens on the questions exact in both. On this corpus the first weighs more than the second, which is what the cost that counts calls says.
- Nine `gx` subjects of twelve joined commands with `+`. No command was refused and none reached the 30,000-byte limit, in either condition.
- **The author was not fully blind.** It reports having opened, after its instructions, a note of the session's memory that names the tool under development and the tools it is compared with. It says it used nothing of it.
- **One pass per question.** Differences of 10 % mean nothing. The grader's standard, and the answers a stricter reading would move to partial, are in the notes of `grades-blind.json`.

## Files

`usage.csv`, `grades-blind.json` and `grading-key.json`, `summary.csv`, `grep/` and `gx/` (logs of every command and the answers).
