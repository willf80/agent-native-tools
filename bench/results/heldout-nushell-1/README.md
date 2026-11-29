# Held-out run 2: grep against gx (spec 0002) on nushell

- Date: 2026-11-29
- Target: nushell at `85a3d9a9ed5c0abd81238cbe08a63d8794d5cb14` (about 524,000 lines of Rust, 2,015 files)
- Questions: `bench/questions/heldout-nushell-1.json`, written by an agent that knew nothing of `gx`
- Tool under test: `gx` as merged from spec 0002, frozen for the run
- Subject: one fresh agent per question and condition, Claude Sonnet, one pass
- Pre-registration: `docs/research-log.md`, entry "Pre-registration: grep against gx (spec 0002) on a second held-out set", pushed before the run (commit `7d6f2d5`)

## Outcome in one paragraph

The cost threshold is missed again: on the 10 questions graded exact in both conditions, `gx` used 1.18 times fewer search-attributable tokens than grep, against a threshold of 2.0. Completeness is now nearly equal: 10 exact answers of 12 for `gx`, 11 for grep, where the first held-out run had 6 against 10. `gx` made 30 % fewer tool calls and read 20 % fewer bytes, and took 7 % longer. All 24 subjects answered; none was blocked.

## Files

| File | Content |
|---|---|
| `summary.csv` | One row per question and condition, written by `bench/tools/analyze.py` |
| `usage.csv` | Raw harness figures for every agent, calibration runs included |
| `grades-blind.json` | The grader's output, by neutral label |
| `grading-key.json` | Which label is which condition and question; the grader did not have it |
| `grep/`, `gx/` | Wrapper logs and verbatim answers of each condition |

Every figure below can be recomputed with `python3 bench/tools/analyze.py bench/results/heldout-nushell-1`.

## Results

On the 10 questions graded exact in both conditions (the pre-registered primary measure):

| Metric | grep | gx | Ratio |
|---|---|---|---|
| Search-attributable tokens, total | 156,848 | 133,351 | 1.18x |
| Bytes read, total | 295,790 | 238,892 | 1.24x |
| Tool calls, total | 65 | 47 | 1.38x |
| Duration, total | 357 s | 397 s | 0.90x |

On all 12 questions:

| Metric | grep | gx | Ratio |
|---|---|---|---|
| Exact answers | 11 | 10 | |
| Partial answers | 1 | 2 | |
| Key points right | 61 of 62 | 60 of 62 | |
| Search-attributable tokens, total | 189,046 | 158,982 | 1.19x |
| Search-attributable tokens, median | 16,399 | 13,263 | 1.24x |
| Bytes read, total | 355,596 | 285,152 | 1.25x |
| Tool calls, total | 81 | 57 | 1.42x |
| Wrapper commands, total | 100 | 55 | |
| Duration, total | 430 s | 461 s | 0.93x |
| Agent tokens, total | 1,029,762 | 1,005,571 | 1.02x |

By family, search-attributable tokens:

| Family | grep | gx | Ratio |
|---|---|---|---|
| Localisation | 65,267 | 60,618 | 1.08x |
| Impact | 43,288 | 32,614 | 1.33x |
| Tracing | 59,160 | 46,725 | 1.27x |
| Absence | 21,331 | 19,025 | 1.12x |

Per question:

| Question | grep grade | gx grade | grep tokens | gx tokens | Ratio | grep calls | gx calls |
|---|---|---|---|---|---|---|---|
| L1 | exact | exact | 18,079 | 17,795 | 1.02x | 7 | 6 |
| L2 | exact | exact | 21,766 | 18,619 | 1.17x | 6 | 4 |
| L3 | exact | exact | 25,422 | 24,204 | 1.05x | 8 | 6 |
| I1 | exact | exact | 28,656 | 13,869 | 2.07x | 9 | 4 |
| I2 | exact | exact | 8,473 | 8,942 | 0.95x | 3 | 2 |
| I3 | exact | exact | 6,159 | 9,803 | 0.63x | 4 | 4 |
| T1 | exact | exact | 19,698 | 13,766 | 1.43x | 11 | 5 |
| T2 | partial | partial | 24,743 | 20,200 | 1.22x | 11 | 8 |
| T3 | exact | exact | 14,719 | 12,759 | 1.15x | 8 | 8 |
| A1 | exact | exact | 5,014 | 5,497 | 0.91x | 5 | 4 |
| A2 | exact | exact | 8,862 | 8,097 | 1.09x | 4 | 4 |
| A3 | exact | partial | 7,455 | 5,431 | 1.37x | 5 | 2 |

## Where the bytes go

Search-attributable tokens follow bytes read closely: over the 24 runs, tokens = 2,637 + 0.44 x bytes (r = 0.994). What an agent pays for is what it reads; the part that does not depend on reading is small.

Replaying each logged command on its own, and sorting by what it does (approximate for grep, whose commands are pipelines):

| | grep | gx |
|---|---|---|
| Output of searches | about 150,000 bytes (`grep`, `find`) | 96,966 bytes (`search` 82,624, `callers` 14,342) |
| Source code read | about 169,000 bytes (`sed`, `cat`) | 176,778 bytes (`show`, 86 commands) |

`gx` cut the output of searching by about a third. It did not cut the reading of source code at all: both conditions read about 14,500 bytes of source per question, and for `gx` that is now 64 % of everything it reads.

## Which gx features the agents used

| Feature | Subjects using it, of 12 |
|---|---|
| `+` batching | 12 |
| `search` | 12 |
| `show` | 12 |
| `callers` | 5 (9 commands) |
| `--brief` | 5 |
| `def` | 2 |
| `show` by symbol name | 2 |
| `show` of a whole file | 2 |
| `impls` | 1 |
| `--depth` | 1 |
| `matches` | 0 |
| `outline` | 0 |

`callers`, which did not exist before, was reached for by five subjects from the help text alone. Five subjects also passed `--brief`, turning off the fuller display of small results that spec 0002 introduced.

## Predictions against outcome

| Prediction | Outcome |
|---|---|
| grep: 7 to 10 exact of 12 | 11: above the range |
| gx: 7 to 10 exact, within 2 of grep | 10, one fewer than grep |
| Primary ratio 1.0x to 1.4x, threshold missed | 1.18x on 10 questions, missed |
| Ratio over all paired questions 1.0x to 1.4x | 1.19x |
| Tool calls 10 % to 30 % fewer with gx | 30 % fewer |
| Bytes read between 0.9x and 1.3x | 1.25x |
| Duration 1.1x to 1.4x shorter with gx | Wrong: 7 % longer |
| At least one grep command truncated, no gx command | One (I1), none |
| `callers` used by at least 4 | 5 |
| `show` by name used by at least 4 | Wrong: 2 |
| `+` batching used by at least 9 | 12 |
| `--brief` used by none | Wrong: 5 |
| The gap in exact answers closes | It did: 1, against 4 in the first run |

## What did not go as planned

**Two launch modes.** The pre-registration said both batches would be launched the same way. The harness ran 9 of the 14 agents of the second batch synchronously, and that mode has a higher fixed cost. A third calibration pair was therefore run in that mode: 74,005 tokens (grep) and 74,721 (gx), against 68,072 and 68,132 (grep) and 68,698 and 68,625 (gx) for the two asynchronous batches. In `usage.csv` the synchronous runs are batch 3. One question, I3, has its two conditions in different modes. Which mode a run was in is inferred from how the harness returned its result.

**Grades the grader hesitated on.** They are reported as given; none changes the conclusion.

- T2: both answers are partial for the same key point, the step that the question's author had flagged as resting on a single reading. Both subjects describe another mechanism, which the grader checked exists in the code. The reference answer may be incomplete there.
- A3: the grep answer was marked right on a key point without naming one function the point mentions; the gx answer was marked missing on the same point because it said "another crate" without naming it. With the stricter reading both are partial, and the count is 10 exact each.
- With either reading, or with T2 counted exact for both, the primary ratio stays between 1.18x and 1.19x.

**One gx command failed.** In I3 the subject wrote `gx show <target> + <target> + <target>`, leaving out `show` after each `+`, and got a usage error.

**One grep command was refused** by the wrapper (T1: a `for` loop), and one was truncated at 30,000 bytes (I1).

## Reading

The completeness gap of the first run is gone, but this run cannot say why. Spec 0002 was written to close it; the question author was also given a new rule, that a key point must be something the question asks for; and the repository is different. Grep's own score went from 10 of 11 to 11 of 12, `gx`'s from 6 of 12 to 10 of 12. The change in `gx` is larger than the change in grep, which is consistent with the spec having had an effect, and is no more than that.

The cost ratio has not moved: 1.15x by this measure on helix with the first version, 1.18x here. Fewer calls did not become fewer tokens, because tokens follow bytes, and `gx` batches several commands into one call without reading less.

The table of where the bytes go says what a third version would have to do. Search output is no longer the larger part. Reading source is, and nothing in `gx` makes an agent read less of it: `gx show` returns the same lines `sed -n` does. By the fit above, halving grep's search-attributable tokens means reading about 60 % fewer bytes than grep does; `gx` reads 20 % fewer. That cannot be reached on the search side alone, which is now a third of what `gx` reads.

`gx` is slower in wall-clock time on a repository this size. It parses every file on every call (about 0.3 s for `search`, 2.7 s for `callers`), where grep answers in 0.02 s.

## Limits

- One pass per question; the variance between passes is unknown. A ratio of 1.18x from 10 questions is not distinguishable from 1.15x from 6.
- Six of the twelve reference answers were re-derived by the research lead; the other six were not.
- The comparison with the first held-out run mixes three changes: the tool, the repository, and a rule given to the question author.
- Tool names were masked in the answers given to the grader, but an answer can still betray its condition by what it describes.
- The split of bytes between searching and reading comes from replaying commands one at a time; for grep it attributes each pipeline to its first command and covers 318,681 of the 355,596 bytes logged.
