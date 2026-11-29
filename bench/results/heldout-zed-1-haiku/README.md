# Held-out run 3 with a smaller model: Claude Haiku on zed

- Date: 2026-11-29
- Design: held-out run 3 (`../heldout-zed-1/`) with only the subject model changed to Claude Haiku. Same repository, questions, prompts, wrapper and frozen `gx` binary (spec 0003)
- Pre-registration: `docs/research-log.md`, entry "Pre-registration: the same comparison with a smaller model", pushed before the run (commit `02f9c18`)

## Outcome in one paragraph

A smaller model does not gain more tokens from `gx`: the ratio is 0.95x on the 9 questions graded exact in both conditions, the same as Sonnet's 0.96x. It does answer more completely with it: 11 exact answers of 12 with `gx`, 9 with grep, which meets the criterion registered in advance (at least 2 more), though one of the two rests on a mark the grader hesitated over. Haiku makes 14 % fewer calls with `gx` and takes the same time.

## Results

On the 9 questions graded exact in both conditions:

| Metric | grep | gx | Ratio |
|---|---|---|---|
| Search-attributable tokens, total | 202,672 | 212,519 | 0.95x |
| Tool calls, total | 124 | 99 | 1.25x |
| Duration, total | 499 s | 486 s | 1.03x |
| Cost that counts calls, cache read at 0.1 (secondary, registered) | 1,371,677 | 1,161,834 | 1.18x |

On all 12 questions:

| Metric | grep | gx | Ratio |
|---|---|---|---|
| Exact answers | 9 | 11 | |
| Partial answers | 3 | 1 | |
| Key points right | 58 of 62 | 61 of 62 | |
| Search-attributable tokens, total | 283,252 | 293,541 | 0.96x |
| Bytes read, total | 447,014 | 468,169 | 0.95x |
| Tool calls, total | 162 | 139 | 1.17x |
| Duration, total | 685 s | 677 s | 1.01x |

Per question:

| Question | grep grade | gx grade | grep tokens | gx tokens | Ratio | grep calls | gx calls |
|---|---|---|---|---|---|---|---|
| L1 | exact | exact | 28,722 | 33,308 | 0.86x | 20 | 20 |
| L2 | exact | exact | 32,799 | 32,887 | 1.00x | 17 | 15 |
| L3 | exact | exact | 27,664 | 33,037 | 0.84x | 18 | 9 |
| I1 | exact | exact | 8,745 | 11,498 | 0.76x | 6 | 7 |
| I2 | partial | partial | 23,990 | 31,242 | 0.77x | 12 | 15 |
| I3 | exact | exact | 13,467 | 12,391 | 1.09x | 6 | 9 |
| T1 | exact | exact | 40,864 | 41,069 | 1.00x | 30 | 17 |
| T2 | partial | exact | 32,286 | 29,980 | 1.08x | 16 | 17 |
| T3 | partial | exact | 24,304 | 19,800 | 1.23x | 10 | 8 |
| A1 | exact | exact | 11,618 | 10,811 | 1.07x | 7 | 6 |
| A2 | exact | exact | 23,574 | 19,520 | 1.21x | 8 | 7 |
| A3 | exact | exact | 15,219 | 17,998 | 0.85x | 12 | 9 |

## Haiku against Sonnet, same questions and tool

| | Sonnet, grep | Sonnet, gx | Haiku, grep | Haiku, gx |
|---|---|---|---|---|
| Exact answers of 12 | 11 | 12 | 9 | 11 |
| Search-attributable tokens | 150,411 | 159,161 | 283,252 | 293,541 |
| Tool calls | 75 | 62 | 162 | 139 |
| Duration | 414 s | 362 s | 685 s | 677 s |

Haiku reads about 1.9 times what Sonnet reads and makes about 2.2 times the calls, with either tool. The tool does not change that; the model does.

## Which gx features Haiku used

`search` and `show` 12 of 12, `+` batching 6, `callers` 4, `--depth` 4, `def` 3, `show` by symbol name 3, `impls` 2, `outline` and `show` of a whole file 1, `matches` 0, `--brief` 0. Sonnet batched in 11 runs of 12 and passed `--brief` in 9; Haiku batches half as often and never asks for less.

## Predictions against outcome

| Prediction | Outcome |
|---|---|
| grep: 5 to 9 exact | 9 |
| gx: 5 to 9 exact, within 2 of grep | Wrong on the range (11); within 2 |
| Primary ratio 0.9x to 1.2x | 0.95x |
| Tool calls 10 % to 30 % fewer with gx | 14 % fewer |
| At most 2 grep commands truncated, no gx command | None in either condition |
| At least 3 gx usage errors | Wrong: 1 (and 1 command refused by the wrapper in each condition) |
| `--brief` used by at least 4 | Wrong: 0 |
| Support for "a smaller model gains more": ratio above 1.2x, or at least 2 more exact answers | The second holds as graded: 11 against 9 |

## What did not go as planned

- **The grading instructions were not word for word those of run 3.** They state outright the standard that run 3's grader had applied and reported: a key point is right when its central claim and main location are given, and a statement corrected within the answer is graded on the correction.
- **The margin in exact answers is thin.** The three grep answers graded partial are T2 (two key points missing), I2 (one wrong: it lists as breaking a conversion that does not break; the `gx` answer to I2 makes the same error and is also partial) and T3 (one key point missing, on a hop the answer describes without naming its function; the grader said a more lenient reading would make it exact). With that reading the count is 10 against 11.
- **One subject left the protocol.** The grep subject of A3 called a scheduling tool of the harness by mistake, setting a one-off reminder that said "noop". It reported this itself; its attempt to cancel it was refused. The reminder fired once during the run and did nothing. The subject's tool-call count includes those calls.
- All 24 subjects answered; fixed costs were 74,758 and 74,580 tokens for grep, 75,165 and 75,253 for `gx`.

## Reading

On tokens, nothing changes with the model: 0.95x. The idea that a weaker model wastes more with grep, and so has more to gain, is not what happened. Haiku wastes more with both.

On completeness there is a signal, the first in favour of `gx` on a criterion registered beforehand, and it is weak: two answers of twelve, one of them arguable, one pass. Taken with the Sonnet run on the same questions (12 against 11), `gx` has answered at least as completely as grep in every comparison since its second version. That is consistent with structured output helping a model not to miss a step. It is not yet shown.

## Limits

One pass per question. One repository. The comparison with Sonnet is between two single passes, and two passes of one question differ by 10 % at the median on tokens.
