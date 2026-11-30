# Held-out run on TypeScript: angular

Stage 1 of the [three-terrain protocol](../../protocol-three-terrains.md), registered and pushed before the run (commit `5e930db`). 2026-11-30.

- **Corpus**: angular, `packages/` (commit `63fa515`, 1.1 million lines of TypeScript).
- **Conditions**: grep, sed and the like through the wrapper, against `gx` as merged at spec 0007. Claude Sonnet, one subject per question and condition, one calibration agent per condition.
- **Questions**: [`bench/questions/heldout-angular-1.json`](../../questions/heldout-angular-1.json), twelve, by an author on Claude Fable.
- **Grading**: blind, by a separate agent on Claude Fable.

## Result

**Against `gx`, by the criteria registered before the run**: it has one exact answer fewer than grep (11 against 12). Its cost that counts calls is 1.02 times lower, far from the 1.15 asked.

| | grep | gx |
|---|---|---|
| Exact answers, of 12 | 12 | 11 |
| Tokens attributable to search, on the 11 questions exact in both | 127,075 | 136,896 (0.93x) |
| Tool calls, all 12 questions | 66 | 57 |
| Duration, all 12 questions | 438 s | 409 s |
| Cost that counts calls, grep / gx, exact in both, cache read at 0.05 | | 1.02x |
| All tokens of the 12 subjects, divided by the exact answers | 86,647 | 95,344 |

No command was refused by the wrapper and none reached the 30,000-byte limit, in either condition.

## Per question

| Id | grep | gx | grep search tokens | gx search tokens | grep / gx |
|---|---|---|---|---|---|
| L1 | exact | exact | 11,558 | 15,346 | 0.75x |
| L2 | exact | exact | 11,974 | 11,007 | 1.09x |
| L3 | exact | exact | 5,540 | 9,945 | 0.56x |
| I1 | exact | partial | 14,439 | 13,630 | 1.06x |
| I2 | exact | exact | 7,802 | 10,559 | 0.74x |
| I3 | exact | exact | 8,801 | 6,807 | 1.29x |
| T1 | exact | exact | 12,257 | 16,202 | 0.76x |
| T2 | exact | exact | 20,897 | 20,008 | 1.04x |
| T3 | exact | exact | 22,231 | 17,353 | 1.28x |
| A1 | exact | exact | 8,981 | 9,745 | 0.92x |
| A2 | exact | exact | 9,280 | 10,052 | 0.92x |
| A3 | exact | exact | 7,754 | 9,872 | 0.79x |

## Notes

- The one `gx` answer graded partial (I1) says that the uses of the enum in `compiler.ts` keep compiling; the reference and the grep answer say they break, through fields typed as a union of string literals in another file. The `gx` subject did not read that file. Nothing in the logs ties this to the tool.
- One `gx` subject (I2) wrote in its answer that the line `inherits default:` printed by `gx impls` was misleading: a TypeScript class that *implements* another class inherits no method body from it. It is right; spec 0006 treats `implements` and `extends` alike. A defect of the tool, found by a subject.
- `gx` subjects made 79 `show`, 49 `search`, 8 `impls`, 4 `callers`, 1 `def`, 1 `outline`. All twelve batched commands with `+`.
- **Grep was not in difficulty.** Its subjects needed about five commands a question and answered 12 of 12 exactly. With answers this good on both sides there is little room for a tool to show better ones.
- **The question author was not fully blind.** The project's `CLAUDE.md` made it open `AGENTS.md` before it read the instruction not to; it reported it. It therefore knew that a tool named `gx` exists and what the roles are, not what the tool does. It says it did not use it.
- **One pass per question.** The variation between two passes of the same question was about 10 % in the earlier runs; differences of that size in the table mean nothing.
- **The grader's standard**: a key point is right when its central claim and main location are given. It lists the answers a stricter reading would move to partial; they are in both conditions.

## Files

`usage.csv` (tokens, tool uses and duration per subject), `grades-blind.json` and `grading-key.json`, `grep/` and `gx/` (logs of every command and the answers).
