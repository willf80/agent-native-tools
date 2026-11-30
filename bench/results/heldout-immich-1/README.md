# Held-out run on mixed languages: immich

Stage 2 of the [three-terrain protocol](../../protocol-three-terrains.md), registered and pushed before the run (commit `845f642`). 2026-11-30.

- **Corpus**: immich at `b4b0f78` (190,000 lines of TypeScript, 96,000 of Dart, 41,000 of Svelte, 11,000 of SQL, 11,000 of Markdown, plus YAML, JSON and Python).
- **What `gx` has there**: Structure for the TypeScript only; Svelte, Dart, SQL, YAML, Python and Markdown are text to `gx`. Nine of the twelve questions need files of two or more kinds.
- **Conditions**: grep, sed and the like through the wrapper, against `gx` as merged at spec 0007. Claude Sonnet, one subject per question and condition, one calibration agent per condition.
- **Questions**: [`bench/questions/heldout-immich-1.json`](../../questions/heldout-immich-1.json), twelve, by an author on Claude Fable.
- **Grading**: blind, by a separate agent on Claude Fable.

## Result

**Neither for nor against `gx`, by the criteria registered before the run**: one exact answer more than grep (12 against 11), and a cost that counts calls 1.04 times lower, where 1.15 was asked.

| | grep | gx |
|---|---|---|
| Exact answers, of 12 | 11 | 12 |
| Tokens attributable to search, on the 11 questions exact in both | 128,497 | 150,719 (0.85x) |
| Tool calls, all 12 questions | 96 | 84 |
| Duration, all 12 questions | 483 s | 446 s |
| Cost that counts calls, grep / gx, exact in both, cache read at 0.05 |  | 1.04x |
| All tokens of the 12 subjects, divided by the exact answers | 95,353 | 88,749 |

## Per question

| Id | grep | gx | grep search tokens | gx search tokens | grep / gx | grep calls | gx calls |
|---|---|---|---|---|---|---|---|
| L1 | exact | exact | 10,780 | 17,332 | 0.62x | 6 | 8 |
| L2 | exact | exact | 7,826 | 10,213 | 0.77x | 6 | 6 |
| L3 | exact | exact | 7,876 | 10,778 | 0.73x | 4 | 4 |
| I1 | exact | exact | 13,158 | 12,507 | 1.05x | 7 | 5 |
| I2 | exact | exact | 13,278 | 15,081 | 0.88x | 4 | 6 |
| I3 | exact | exact | 5,468 | 6,717 | 0.81x | 4 | 3 |
| T1 | exact | exact | 15,277 | 19,058 | 0.80x | 7 | 9 |
| T2 | partial | exact | 22,661 | 16,543 | 1.37x | 6 | 7 |
| T3 | exact | exact | 15,464 | 21,261 | 0.73x | 22 | 11 |
| A1 | exact | exact | 16,147 | 17,737 | 0.91x | 14 | 12 |
| A2 | exact | exact | 10,919 | 12,636 | 0.86x | 5 | 6 |
| A3 | exact | exact | 12,304 | 7,399 | 1.66x | 11 | 7 |

## Notes

- **The one answer graded partial** (grep, T2) has every key point right and names the wrong HTTP verb for one request. The grader hesitated; a literal reading of its instructions would give exact. The difference of one exact answer is this mark.
- **The structural commands were not used.** Every `gx` subject used `search` and `show` and none used `def`, `callers` or `impls`, on a repository whose server is TypeScript. On a question that crosses TypeScript, Svelte and Dart, a command that knows one of the three is not where a subject goes.
- **Fewer calls and more tokens with `gx`**, as on the Helm charts: 84 calls against 96, 17 % more tokens on the questions exact in both.
- **Three commands were refused by the wrapper**, one of grep and two of `gx`, all on a path that holds parentheses (`web/src/routes/(user)/…`, a SvelteKit convention). The wrapper refuses parentheses for both tools; the subjects went round by a search from the directory above. One grep command reached the 30,000-byte limit.
- Eleven `gx` subjects of twelve joined commands with `+`.
- **One pass per question.** Differences of 10 % mean nothing. The grader's standard, and the answers a stricter reading would move to partial, are in the notes of `grades-blind.json`.

## Files

`usage.csv`, `grades-blind.json` and `grading-key.json`, `summary.csv`, `grep/` and `gx/` (logs of every command and the answers).
