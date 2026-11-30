# Held-out run on text, documentation: the Kubernetes docs

Stage 2 of the [three-terrain protocol](../../protocol-three-terrains.md), registered and pushed before the run (commit `845f642`). 2026-11-30.

- **Corpus**: kubernetes/website at `1d3e64d`, `content/en/docs` (358,000 lines of Markdown in 1,800 files).
- **What `gx` has there**: Nothing but text: `gx` has no structure for Markdown.
- **Conditions**: grep, sed and the like through the wrapper, against `gx` as merged at spec 0007. Claude Sonnet, one subject per question and condition, one calibration agent per condition.
- **Questions**: [`bench/questions/heldout-k8sdocs-1.json`](../../questions/heldout-k8sdocs-1.json), twelve, by an author on Claude Fable.
- **Grading**: blind, by a separate agent on Claude Fable.

## Result

**Against `gx`, by the criteria registered before the run**: the same eleven exact answers as grep, and a cost that counts calls 1.19 times higher (0.84x).

| | grep | gx |
|---|---|---|
| Exact answers, of 12 | 11 | 11 |
| Tokens attributable to search, on the 11 questions exact in both | 73,097 | 81,153 (0.90x) |
| Tool calls, all 12 questions | 43 | 52 |
| Duration, all 12 questions | 286 s | 290 s |
| Cost that counts calls, grep / gx, exact in both, cache read at 0.05 |  | 0.84x |
| All tokens of the 12 subjects, divided by the exact answers | 88,888 | 89,730 |

## Per question

| Id | grep | gx | grep search tokens | gx search tokens | grep / gx | grep calls | gx calls |
|---|---|---|---|---|---|---|---|
| L1 | exact | exact | 9,426 | 5,545 | 1.70x | 4 | 3 |
| L2 | exact | exact | 3,295 | 4,488 | 0.73x | 2 | 2 |
| L3 | exact | exact | 4,417 | 6,422 | 0.69x | 3 | 3 |
| I1 | exact | exact | 4,036 | 5,632 | 0.72x | 3 | 2 |
| I2 | partial | partial | 6,976 | 8,181 | 0.85x | 4 | 4 |
| I3 | exact | exact | 3,123 | 3,306 | 0.94x | 2 | 1 |
| T1 | exact | exact | 4,701 | 5,096 | 0.92x | 3 | 3 |
| T2 | exact | exact | 12,798 | 7,267 | 1.76x | 4 | 8 |
| T3 | exact | exact | 7,295 | 8,610 | 0.85x | 3 | 5 |
| A1 | exact | exact | 6,577 | 8,642 | 0.76x | 4 | 9 |
| A2 | exact | exact | 5,780 | 7,163 | 0.81x | 4 | 5 |
| A3 | exact | exact | 11,649 | 18,982 | 0.61x | 7 | 7 |

## Notes

- **Both answers graded partial are on the same question** (I2, every line that names a feature gate, with a count). The grep answer gives the twelve lines and says they are in twelve files where they are in eleven; the `gx` answer has every key point right and miscounts the files of a look-alike it was not asked to count. The grader says it applied the strict reading to the second.
- **Grep is at ease on prose.** Three to four calls a question, half of what it needed on code. A question about text is often one search and one read; there is less to save.
- **`gx` made more calls here**, 52 against 43, for no more exact answers. The difference is on three questions (A1, T2, T3: 22 calls against 11), where the subject had to find a file by its name: several `files` and `search` commands, one guess per call, where grep's subjects joined `ls`, `grep` and `sed` in one.
- One grep command was refused by the wrapper (a backquote in the pattern).
- **The author's own searches.** The shell the author worked in runs another program under the name `grep` (ugrep, with its own defaults); the subjects' wrapper runs GNU grep. The author reports having checked every count with a separate script.
- **One pass per question.** Differences of 10 % mean nothing. The grader's standard, and the answers a stricter reading would move to partial, are in the notes of `grades-blind.json`.

## Files

`usage.csv`, `grades-blind.json` and `grading-key.json`, `summary.csv`, `grep/` and `gx/` (logs of every command and the answers).
