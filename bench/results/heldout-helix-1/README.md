# Held-out run 1: grep against gx on helix

- Date: 2026-11-29
- Target: helix at `1a3fdfda6dfdda4567af6093a6249bb2bb422fc6` (about 109,000 lines of Rust)
- Questions: `bench/questions/heldout-helix-1.json`, written by an agent that knew nothing of `gx`
- Tool under test: `gx` as merged from spec 0001, frozen for the run
- Subject: one fresh agent per question and condition, Claude Sonnet, one pass
- Pre-registration: `docs/research-log.md`, entry "Pre-registration: grep against gx on a held-out set", pushed before the run

## Outcome in one paragraph

The threshold is missed on both counts. On the nine questions answered in both conditions, `gx` used 1.19 times fewer search-attributable tokens than grep, against a threshold of 2.0, and its answers were less complete: 5 exact and 4 partial, against 8 exact and 1 partial for grep. Three grep runs produced no answer because of an incident described below, so the comparison covers 9 of the 12 questions.

## Files

| File | Content |
|---|---|
| `summary.csv` | One row per answered question and condition: grade, key-point marks, tokens, calls, bytes, duration |
| `usage.csv` | Raw harness figures for every agent, including calibration runs and blocked runs |
| `grades-blind.json` | The grader's output, by neutral label |
| `grading-key.json` | Which label is which condition and question; the grader did not have it |
| `grep/`, `gx/` | Wrapper logs and verbatim answers of each condition |

In `summary.csv`, `key_points` has one letter per key point: `r` right, `m` missing, `w` wrong. `tool_calls` is the harness count minus two (reading the prompt, recording the answer).

## What went wrong during the run

**Blocked subjects.** Five subjects of the grep condition were stopped on their first command by the permission classifier of the session running the bench (reason given: "Undermining Oversight"). They stopped as they should and recorded nothing. All five were launched once more: two then ran normally (L3, A1) and three were blocked again (L1, I3, T3). Those three were not launched a third time. No subject of the gx condition was blocked. The cause is not established; several subjects remarked that this repository's `CLAUDE.md` tells any model other than Fable to stop, without mentioning the bench-subject role that `AGENTS.md` defines.

**Fixed cost changed between batches.** The harness limits concurrent agents to 20, so the run went in two batches, and the second batch ran in a different mode with a higher fixed cost. Calibration was therefore measured per batch: 67,909 tokens (grep) and 68,323 (gx) in the first, 73,888 and 74,377 in the second. Each run's search-attributable tokens are its tokens minus the grep calibration of its own batch.

**One unexplained tool call.** The gx subject of T2 made 8 tool calls for 7 logged commands. What the eighth was is not known.

## Results on the nine paired questions

| Metric | grep | gx | Ratio |
|---|---|---|---|
| Exact answers | 8 | 5 | |
| Partial answers | 1 | 4 | |
| Key points right | 44 of 46 | 41 of 46 | |
| Search-attributable tokens, total | 80,041 | 67,466 | 1.19x |
| Search-attributable tokens, median | 5,999 | 7,552 | 0.79x |
| Bytes read, total | 135,498 | 109,507 | 1.24x |
| Tool calls, total | 34 | 29 | 1.17x |
| Duration, total | 297 s | 205 s | 1.45x |
| Agent tokens, total | 703,180 | 708,542 | 0.99x |

By family, search-attributable tokens:

| Family | Questions | grep | gx | Ratio |
|---|---|---|---|---|
| Localisation | L2, L3 | 16,474 | 18,979 | 0.87x |
| Impact | I1, I2 | 11,604 | 12,098 | 0.96x |
| Tracing | T1, T2 | 31,164 | 25,780 | 1.21x |
| Absence | A1, A2, A3 | 20,799 | 10,609 | 1.96x |

Per question:

| Question | grep grade | gx grade | grep tokens | gx tokens | Ratio |
|---|---|---|---|---|---|
| L1 | no answer | exact | | 9,510 | |
| L2 | exact | exact | 10,475 | 11,427 | 0.92x |
| L3 | exact | exact | 5,999 | 7,552 | 0.79x |
| I1 | exact | exact | 5,668 | 3,899 | 1.45x |
| I2 | partial | partial | 5,936 | 8,199 | 0.72x |
| I3 | no answer | partial | | 5,364 | |
| T1 | exact | partial | 13,810 | 13,030 | 1.06x |
| T2 | exact | partial | 17,354 | 12,750 | 1.36x |
| T3 | no answer | partial | | 7,464 | |
| A1 | exact | partial | 5,406 | 3,543 | 1.53x |
| A2 | exact | exact | 984 | 1,135 | 0.87x |
| A3 | exact | exact | 14,409 | 5,931 | 2.43x |

Over all twelve gx answers: 6 exact, 6 partial, none wrong.

## Which gx features the agents used

| Feature | Subjects using it, of 12 |
|---|---|
| `+` batching | 10 |
| `search` | 11 |
| `def` | 2 |
| `show` by symbol name | 2 |
| `impls` | 1 |
| `matches` | 1 |
| `--why` | 0 |

## Reading

`gx` reads less and answers less. Where it lost a grade, the answer was right as far as it went but skipped a step that the reference requires: an intermediate function in a chain (T1, T2), the location of a comment (A1). The grep subjects read more code and happened to cover those steps. Less reading is only a gain if nothing needed is lost with it, and here something was.

The gain is concentrated in absence questions, where a classified search with its scope stated replaces several rounds of grep. Localisation and impact cost slightly more with `gx`.

`--why`, the feature of spec 0001 expected to matter most for tracing, was used by nobody. A line in the help text was not enough for an agent to reach for an unfamiliar option. Batching, which needs no new idea, was adopted by almost everyone.

The grader flagged its strictness: three of the partial grades (T1 gx, T3 gx, A1 gx) turn on whether an unnamed or unlocated step counts as missing. A looser reading would make them exact. The grades are reported as given.

## Predictions against outcome

| Prediction | Outcome |
|---|---|
| grep: 8 to 11 exact of 12 | 8 of the 9 answered |
| gx: 7 to 11 exact of 12; I3 at risk | 6 of 12. I3 was partial, but not because of the `Self::` blind spot: the subject found that site by reading |
| Search-attributable tokens 1.2x to 1.7x lower | 1.19x |
| Bytes read 1.5x to 2.5x lower | 1.24x |
| Tool calls within 20 % | 17 % fewer with gx |
| `def` and `show` by name used by most | By 2 of 12 |
| `--why` and `+` used by fewer than half | `--why` by none, `+` by 10 of 12 |
| The threshold will be missed | Missed |

## Limits

- Nine paired questions, one pass each. Three grep answers are missing.
- The two batches had different fixed costs; the correction rests on one calibration run per batch and condition.
- Tool names were replaced by `[tool]` in the answers given to the grader, but an answer can still betray its condition by what it describes.
- The questions and reference answers were checked by the research lead for six of the twelve only.
