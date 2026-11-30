# Proposed protocol: three terrains

- Status: **proposal, not registered.** Nothing here has been run. The owner validates or changes it; it is then registered and pushed before any run.
- Date: 2026-11-30

## Why

The four comparisons so far asked questions about Rust code. grep is used on any text. A tool that replaces it has to be compared where grep is used: code in other languages, text that is not code, and repositories that mix both.

## Terrains

| # | Terrain | Proposed corpus | Size | What `gx` has there |
|---|---|---|---|---|
| 1a | Code, TypeScript | angular, `packages/` (commit `63fa515`) | 1.1 million lines | structure (spec 0006) |
| 1b | Code, C# | jellyfin (commit `ce2884c`) | 376,000 lines | structure (spec 0006) |
| 2a | Text, documentation | kubernetes/website, `content/en/docs` | to be measured | text only |
| 2b | Text, configuration | prometheus-community/helm-charts | to be measured | text only |
| 3 | Mixed | immich (TypeScript, Svelte, Dart, SQL, YAML, Markdown) | to be measured | structure for part of it |

Open: a corpus of logs. The public ones reachable from the research environment are samples of 2,000 lines, too small to trouble grep. If the owner has or knows a large one, it replaces 2b or is added.

## Questions

Twelve per corpus, written by an author who has not seen `gx` or the logs of earlier runs (the prompt of [`bench/prompts/question-author.en.txt`](prompts/question-author.en.txt), adapted to the corpus), with reference answers and the evidence for them.

- Code (1a, 1b, 3): the four families used so far, three questions each: where is it (L), what does a change touch (I), follow a path (T), show it is absent (A).
- Text (2a, 2b): where is it stated or set (L); every place that sets or mentions it, with a count (I); follow a reference from one file to the next (T); show that nothing sets it (A).

## Conditions

1. **grep**: grep, sed, head, cat, ls through the logging wrapper, as before.
2. **gx**: the build of spec 0007, with its help text in the prompt, as before.
3. **Other tools** (tilth, Probe), each with its own help text: only if they can be installed where the subjects run. Not possible in the research environment today.

One subject per question and condition, Claude Sonnet, with a calibration agent per batch and condition, as before.

## Measures

For each corpus and condition: exact answers of 12 (graded blind); tool calls; duration; tokens attributable to search on the questions exact in both conditions (the primary measure since run 2); the cost that counts calls ([`cost-model.md`](cost-model.md)); and, new, the whole cost divided by the number of exact answers, which is the measure tilth publishes.

## What would count as what

Fixed before the runs, per terrain:

- **For `gx`**: at least as many exact answers as grep, and a cost that counts calls at least 1.15 times lower.
- **Against**: fewer exact answers, or a cost that counts calls higher than grep's.
- **Neither**: anything between.

No claim of a factor of two: four runs have refuted it for code, and nothing suggests it for text.

## Size, and a way to stage it

| Stage | Corpora | Subjects and calibrations |
|---|---|---|
| 1 | 1a and 1b (validated by the owner on 2026-11-30) | 52 |
| 2 | 2a, 2b and 3 | 78 |
| 3 | Each further tool on all five corpora | 65 per tool |

Each agent is roughly 100,000 to 150,000 tokens, so stage 1 is about 6 million tokens and stage 2 about 10 million.

## What the owner is asked to decide

1. The corpora of terrains 2 and 3, or others.
2. Whether stage 2 runs straight after stage 1 or waits for its result.
3. Whether the other tools are worth the installation it takes, and where.
