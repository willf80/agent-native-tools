# Held-out run on TypeScript with a smaller model: Claude Haiku on angular

The stage registered in the [three-terrain protocol](../../protocol-three-terrains.md) under "A smaller model on the corpora of stage 1", pushed before the run (commit `198ed5c`). 2026-11-30.

- **Design**: [stage 1 on angular](../heldout-angular-1/README.md) with only the subject model changed to Claude Haiku. Same corpus and commit, questions, prompts, wrapper and frozen `gx` binary (spec 0007).
- **Grading**: blind, by a separate agent on Claude Fable, on the 24 Haiku answers.

## Result

**Against `gx` by the letter of the criteria, on cost; for it on answers.** `gx` has 12 exact answers of 12 where grep has 10. Its cost that counts calls is 1.05 times higher than grep's (0.95x), and the criteria count any higher cost against. A difference of 5 % is within what a second pass could reverse; so is one of the two answers (see the notes).

| | grep | gx |
|---|---|---|
| Exact answers, of 12 | 10 | 12 |
| Tokens attributable to search, on the 10 questions exact in both | 191,526 | 225,808 (0.85x) |
| Tool calls, all 12 questions | 130 | 139 |
| Duration, all 12 questions | 565 s | 573 s |
| Cost that counts calls, grep / gx, exact in both, cache read at 0.1 | | 0.95x |
| All tokens of the 12 subjects, divided by the exact answers | 113,496 | 98,296 |

No command was refused by the wrapper and none reached the 30,000-byte limit, in either condition.

## Per question

| Id | grep | gx | grep search tokens | gx search tokens | grep / gx | grep calls | gx calls |
|---|---|---|---|---|---|---|---|
| L1 | partial | exact | 21,902 | 25,403 | 0.86x | 8 | 12 |
| L2 | exact | exact | 18,366 | 26,829 | 0.68x | 13 | 11 |
| L3 | exact | exact | 20,451 | 15,797 | 1.29x | 14 | 12 |
| I1 | partial | exact | 20,991 | 27,806 | 0.75x | 7 | 12 |
| I2 | exact | exact | 13,960 | 14,449 | 0.97x | 7 | 5 |
| I3 | exact | exact | 19,347 | 16,554 | 1.17x | 8 | 8 |
| T1 | exact | exact | 21,099 | 28,558 | 0.74x | 17 | 14 |
| T2 | exact | exact | 23,875 | 30,039 | 0.79x | 13 | 7 |
| T3 | exact | exact | 28,290 | 29,836 | 0.95x | 15 | 20 |
| A1 | exact | exact | 15,146 | 21,733 | 0.70x | 8 | 17 |
| A2 | exact | exact | 14,556 | 15,534 | 0.94x | 7 | 6 |
| A3 | exact | exact | 16,436 | 26,479 | 0.62x | 13 | 15 |

## Notes

- **The two grep answers graded partial.** I1 says that a single file stops compiling and lists among those that keep compiling the assignments the reference says break; with Sonnet it was the `gx` subject that made this mistake and the grep subject that did not. L1 has every key point right and names the wrong one of two files of the same name for one function; the grader hesitated and says a literal reading of its instructions would give exact.
- **Haiku against Sonnet, same questions.** With grep: 10 exact answers against 12, 130 calls against 66, 1.7 times the search tokens. With `gx`: 12 against 11, 139 calls against 57. The model changes the cost far more than the tool does.
- **`+` is hardly used.** Four `gx` subjects of twelve joined commands in one call; with Sonnet all twelve did. The grep subjects joined commands in a third of their calls.
- The `gx` subject of I2 noticed again that `gx impls` prints `inherits default:` for a class that only implements another, and did not follow it.
- One `gx` subject (I1) ran once a command at a path that does not exist, outside the wrapper; it did nothing and counts as one call.
- **One pass per question**, a grader that is a second run of stage 1's instructions and not the same run.

## Files

`usage.csv`, `grades-blind.json` and `grading-key.json`, `summary.csv`, `grep/` and `gx/` (logs of every command and the answers).
