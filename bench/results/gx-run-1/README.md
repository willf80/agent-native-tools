# gx run 1 on the pilot set (development set)

- Date: 2026-11-29
- Target: ripgrep at `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f`
- Subject: one fresh general-purpose agent per question, Claude Sonnet, one pass
- Access: only `gx` (version 0, initial commit of this repository), through `bench/tools/bx` with `BX_ALLOWED=gx`
- Prompt: `bench/prompts/condition-gx.fr.txt`
- Pre-registration: `docs/research-log.md`, entry "Pre-registration: gx run 1 on the pilot set", committed before the run

This is a development set. `gx` was designed after these questions were written, and three of its commands came directly from them.

## Files

| File | Content |
|---|---|
| `summary.csv` | One row per question, same columns as the baseline |
| `logs/<QID>.tsv` | Raw wrapper log |
| `answers/<QID>.md` | The subject's answer, verbatim, as recorded by `bench/tools/answer` |

`tool_calls` is the harness count minus one, the call that records the answer.

## Result against the baseline

Search-attributable tokens are agent tokens minus 74,350, the fixed cost estimated on the baseline.

| Metric | Baseline | gx | Ratio |
|---|---|---|---|
| Correct answers | 12 of 12 | 12 of 12 | |
| Search-attributable tokens, median | 6,362 | 3,044 | 2.09x |
| Search-attributable tokens, total | 69,606 | 50,978 | 1.37x |
| Bytes read, median | 11,148 | 4,572 | 2.44x |
| Bytes read, total | 136,188 | 84,877 | 1.60x |
| Tool calls, median | 4 | 3 | 1.33x |
| Tool calls, total | 42 | 50 | 0.84x (more calls) |
| Agent tokens, median | 80,712 | 77,394 | 1.04x |
| Duration, median | 20.5 s | 16.3 s | 1.25x |

By family, total search-attributable tokens:

| Family | Baseline | gx | Ratio |
|---|---|---|---|
| Localisation | 16,967 | 12,777 | 1.33x |
| Impact | 17,757 | 7,640 | 2.32x |
| Tracing | 28,437 | 26,593 | 1.07x |
| Absence | 6,445 | 3,968 | 1.62x |

Per question, search-attributable tokens:

| Question | Baseline | gx | Ratio | Tool calls |
|---|---|---|---|---|
| L1 | 1,462 | 2,130 | 0.69x | 2 to 2 |
| L2 | 7,469 | 6,231 | 1.20x | 4 to 7 |
| L3 | 8,036 | 4,416 | 1.82x | 4 to 5 |
| I1 | 7,064 | 3,876 | 1.82x | 4 to 3 |
| I2 | 2,395 | 2,212 | 1.08x | 2 to 3 |
| I3 | 8,298 | 1,552 | 5.35x | 3 to 1 |
| T1 | 13,672 | 14,005 | 0.98x | 6 to 11 |
| T2 | 9,105 | 6,014 | 1.51x | 4 to 4 |
| T3 | 5,660 | 6,574 | 0.86x | 5 to 8 |
| A1 | 1,674 | 1,260 | 1.33x | 2 to 2 |
| A2 | 1,983 | 1,398 | 1.42x | 2 to 2 |
| A3 | 2,788 | 1,310 | 2.13x | 4 to 2 |

## Reading

The pre-registered threshold (median search-attributable tokens at or below 3,181, correctness not below 12 of 12) is met: 3,044.

It is met narrowly and the median flatters the result. Over all twelve questions the gain is 1.37x. Only two questions reach 2x on their own (I3 and A3), and both are questions a `gx` command was designed from. Three questions cost more with `gx` than with grep (L1, T1, T3), and the agents made more tool calls in total, 50 against 42.

Where `gx` helps: structural questions with a dedicated command. Where it does not: tracing. Following a flow is mostly reading code, and `gx` offers nothing for that beyond numbered lines; the agents made many small `show` calls.

One qualitative difference: the three line-number errors seen in the baseline (I3, T2, A3) did not recur. Line references in the other answers were not all re-checked.

## Limits

- One pass per question on each side; with medians this close to the threshold, a second pass could land on either side.
- Small values are sensitive to the fixed-cost estimate. The gx prompt is longer than the baseline prompt, and that difference is charged to gx.
- The answer protocol differs from the baseline (see the pre-registration).
- Graded by the author of the reference answers, with the answers in view.
