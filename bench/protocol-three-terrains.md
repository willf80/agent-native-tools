# Proposed protocol: three terrains

- Status: **validated by the owner on 2026-11-30, as proposed. Stage 1 is registered below, before any run.** Stages 2 and 3 are registered in their turn before they run.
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

The owner's answers, 2026-11-30: the corpora are accepted as proposed; the stages run in the order given; installing the other tools is authorised.

## Stage 1, registered on 2026-11-30 before any run

- **Corpora.** angular at `63fa515ec74cb3690c2c48587d627c0c3120d0f0`, questions about `packages/` (1.1 million lines of TypeScript); jellyfin at `ce2884c0efbe3e973d757504a418900fc83671b5` (376,000 lines of C#). Result directories `bench/results/heldout-angular-1/` and `bench/results/heldout-jellyfin-1/`.
- **Tool.** `gx` as merged at spec 0007 (commit `ffb26d9`), binary SHA-256 `df3f7bdd0c35a2374912659fa2f877272ee8acec949e8fb9972517f1aa83c07c`, frozen for both runs. Its help text goes into the prompt as it is.
- **Prompts.** [`condition-grep-v3.fr.txt`](prompts/condition-grep-v3.fr.txt) and [`condition-gx-v3.fr.txt`](prompts/condition-gx-v3.fr.txt): the v2 texts with the language of the project and the example made parameters, and the list of forbidden tools no longer naming Rust's. Calibration prompt unchanged.
- **Questions.** Twelve per corpus, by an author on Claude Fable who is given [`question-author-v2.en.txt`](prompts/question-author-v2.en.txt) (the earlier prompt with the words that were about Rust made general) and is not told which tools are compared. The research lead checks that each file is well formed and does not otherwise change it; any correction of a reference answer after the runs is reported as such.
- **Subjects.** Claude Sonnet, one per question and condition, each started with the same sentence as before. One calibration agent per corpus and condition, in the same batch as its twelve subjects.
- **Grading.** Blind, from the pack of `grading_pack.py` (answers under neutral labels, conditions hidden), by an agent on Claude Fable that sees neither the logs nor the key. Earlier runs were graded by the research lead itself; this time it is a separate agent, so that the one who wrote the tool's specs does not grade.
- **Analysis.** `analyze.py`, unchanged, plus the whole cost divided by the number of exact answers, computed from the same usage file with the prices of [`cost-model.md`](cost-model.md).
- **Criteria**, per corpus, as above: for `gx` if it has at least as many exact answers as grep and a cost that counts calls at least 1.15 times lower; against if fewer exact answers or a higher cost; otherwise neither. The primary measure of the earlier runs (tokens attributable to search on the questions exact in both) is reported next to them.
- **What is not controlled.** One pass per question; the earlier runs put the variation between passes at about 10 %. A subject blocked by the harness's permission system is reported and its question left out of the paired measures.

## Stage 1 result, and a change of order

Stage 1 ran on 2026-11-30: both corpora count against `gx` by the criteria above ([angular](results/heldout-angular-1/README.md), [jellyfin](results/heldout-jellyfin-1/README.md)). Shown the result, the owner chose to run the other tools next, on the same two corpora, before the text and mixed terrains.

## Other tools on the corpora of stage 1, registered on 2026-11-30 before any run

- **Why.** `gx` did not do better than grep. tilth and Probe return the code searched for and not its place; if that pays, it should show on the same questions.
- **Tools.** tilth 0.15.0 (`cargo install tilth`, binary SHA-256 `b4d3c96104e3c30ebf4a08b2ffdbcce433e028d6974f5b657db285621741dc6f`) and Probe 0.6.0 (`cargo install probe-code`, binary SHA-256 `9c8f9befda3bef247acb7738f7a7060932b3eb2c86178c13adfc2b68aed9e9f5`), as installed on 2026-11-30 with the owner's authorisation. Each is run as a command, through the same logging wrapper as `gx`, with only that command allowed. A shim leaves out what does not search or read: `install`, `--mcp`, `--edit` and `--completions` for tilth, `benchmark` for Probe.
- **A limit to state now.** Both tools are made to be used as MCP servers, and tilth then avoids showing twice what a session has already seen. Here they are commands, as `gx` is. This measures the tools' answers, not their integration.
- **Prompt.** [`condition-tool-v1.fr.txt`](prompts/condition-tool-v1.fr.txt): the `gx` prompt v3 with the tool's name, an example and the tool's own help in place of those of `gx`. The help given is what the tool prints: `tilth --help` and `tilth grok --help`; `probe --help`, `probe search --help`, `probe extract --help` and `probe query --help`. The calibration agent of each condition receives the same help, so its cost is not counted against the tool.
- **Corpora, questions, subjects.** As stage 1: the same twelve questions per corpus, Claude Sonnet, one subject per question and tool, one calibration agent per corpus and tool. Result directories `bench/results/heldout-angular-1-tools/` and `bench/results/heldout-jellyfin-1-tools/`.
- **Grading.** Blind, by an agent on Claude Fable with the instructions of stage 1, on a pack that holds only the new answers, the two tools mixed under neutral labels.
- **Comparison.** Each tool against the grep condition of stage 1, with the measures and the criteria of stage 1. The grep and `gx` subjects are not run again; they ran earlier the same day in the same environment.
- **What is not controlled**, besides stage 1's list: the graders are two runs of the same instructions and may not apply exactly the same standard; the research lead wrote `gx`'s help and did not write the others', which are longer and were not made for this use.

## Result of the other tools

Run on 2026-11-30. Both corpora count against tilth and against Probe by the criteria above: no more exact answers than grep (Probe two fewer on angular), and a cost that counts calls about twice grep's ([angular](results/heldout-angular-1-tools/README.md), [jellyfin](results/heldout-jellyfin-1-tools/README.md)). The prompt did not show that commands can be joined in one call, which grep's subjects do by habit; by the tokens attributable to search alone, which do not depend on calls, tilth costs 1.4 to 1.5 times grep and Probe 1.9 to 2.0 times. The text and mixed terrains remain to be registered and run.

## A smaller model on the corpora of stage 1, registered on 2026-11-30 before any run

- **Why.** With Claude Sonnet, grep was not in difficulty on these questions, and neither `gx`, tilth nor Probe did better. The one result in favour of `gx` so far came with a smaller model, on zed: 11 exact answers of 12 against 9 for grep ([run](results/heldout-zed-1-haiku/README.md)). Shown the tools' result, the owner chose to run this before the text and mixed terrains. The question: does the tool help where the model struggles?
- **Design.** Stage 1 again with one thing changed: the subjects are Claude Haiku (the `haiku` alias). Same corpora and commits, same twelve questions per corpus, same two prompt files, same wrapper, same frozen `gx` binary (SHA-256 `df3f7bdd…c07c`), one calibration agent per corpus and condition, one pass. tilth and Probe are not run again.
- **The questions have not informed the tool.** `gx` has not changed since they were written. The defect a subject of stage 1 found in `gx impls` is still in the binary.
- **Grading.** Blind, by a separate agent on Claude Fable with the instructions of stage 1, on the Haiku answers only, one pack per corpus.
- **Analysis.** `analyze.py`, unchanged. The cost that counts calls is read at a cache-read price of 0.1, the one of this model.
- **Criteria**, per corpus, those of stage 1: for `gx` if it has at least as many exact answers as grep and a cost that counts calls at least 1.15 times lower; against if fewer exact answers or a higher cost; otherwise neither. Reported beside them, without a threshold: the exact answers over the 24 questions, and the tokens attributable to search on the questions exact in both.
- **What is not controlled.** One pass per question. With 12 questions per corpus, a difference of one exact answer is within what a second pass or a second grader could reverse; the earlier run asked for two.
- **Result directories.** `bench/results/heldout-angular-1-haiku/` and `bench/results/heldout-jellyfin-1-haiku/`.

## Result of the smaller model

Run on 2026-11-30. Both corpora count against `gx` by the criteria, for opposite reasons. On [angular](results/heldout-angular-1-haiku/README.md) it has 12 exact answers where grep has 10 and costs 5 % more, and the criteria count any higher cost against. On [jellyfin](results/heldout-jellyfin-1-haiku/README.md) it costs 18 % less and has 8 exact answers where grep has 10; one of its subjects did not record its answer, and the rule for that was written before grading. Over the 24 questions grep has 20 exact answers and `gx` 20, or 21 with the unrecorded one. The result on zed, two more exact answers with the smaller model, is not found again. The text and mixed terrains remain to be registered and run.

## Stage 2, registered on 2026-11-30 before any run

Shown the result of the smaller model, the owner asked for the text and mixed terrains to be run as planned.

- **Corpora.** 2a: kubernetes/website at `1d3e64d31f7f2fa48cfef7be690bc5d0bfd7e44f`, `content/en/docs` only (358,000 lines of Markdown in 1,800 files). 2b: prometheus-community/helm-charts at `b765d34c5afb32f79ab8bba5e846b76c76f8a380` (244,000 lines in 1,270 files, 44 charts). 3: immich at `b4b0f78a5955200a0cbb0c210abed17579f74695` (190,000 lines of TypeScript, 96,000 of Dart, 41,000 of Svelte, 11,000 of SQL, 11,000 of Markdown, plus YAML and JSON). Result directories `bench/results/heldout-k8sdocs-1/`, `heldout-helmcharts-1/` and `heldout-immich-1/`.
- **What `gx` has there.** Structure for the TypeScript of immich only. Markdown, YAML, Go templates, Svelte, Dart and SQL are text to it: lines, files, the byte budget, the readings of a pattern of spec 0005.
- **Tool.** `gx` of spec 0007, the binary of stage 1 (SHA-256 `df3f7bdd…c07c`). The defect in `gx impls` found in stage 1 is still in it.
- **Prompts.** Subjects: [`condition-grep-v3.fr.txt`](prompts/condition-grep-v3.fr.txt) and [`condition-gx-v3.fr.txt`](prompts/condition-gx-v3.fr.txt), unchanged, with the name of the corpus and of its kind of text as parameters. Authors: for 2a and 2b, [`question-author-text-v1.en.txt`](prompts/question-author-text-v1.en.txt), the v2 text with the four families restated for text as this protocol lists them (where it is stated or set; every place that sets or mentions it, with a count; a reference followed from file to file; nothing sets it); for 3, the v2 text with the request that at least six questions need files of two or more kinds. Authors are on Claude Fable, are not told which tools are compared, and are told at the start not to open this repository, its `AGENTS.md` included.
- **Subjects.** Claude Sonnet, one per question and condition, one calibration agent per corpus and condition: 78 agents.
- **Grading.** Blind, one agent on Claude Fable per corpus, with the instructions of stage 1.
- **Analysis and criteria.** `analyze.py`, unchanged; cache read at 0.05; the criteria of this protocol, per corpus.
- **Rule for an answer that is not recorded**, from the smaller-model stage: the recorded answer is the answer; a subject that records nothing usable counts as not exact and its question is left out of the paired measures; what it wrote in its final message is graded blind and reported as a second reading.
- **What is not controlled.** One pass per question. The research lead checks that each question file is well formed and does not otherwise change it. The immich repository holds an `AGENTS.md` of its own; subjects reach the corpus only through the wrapper and are not asked to read it.

## Result of stage 2

Run on 2026-11-30, 78 subjects, every answer recorded.

| Corpus | Exact answers, grep / `gx` | Cost that counts calls, grep divided by `gx` | By the criteria |
|---|---|---|---|
| [Kubernetes docs](results/heldout-k8sdocs-1/README.md) | 11 / 11 | 0.84x | against |
| [Helm charts](results/heldout-helmcharts-1/README.md) | 12 / 11 | 1.14x | against |
| [immich](results/heldout-immich-1/README.md) | 11 / 12 | 1.04x | neither |

Over the 36 questions, 34 exact answers with each tool. The protocol is complete: five corpora, none of which counts for `gx`.

