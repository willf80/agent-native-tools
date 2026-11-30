# Where the cost is, and what a tool can do about it

Status: analysis, 2026-11-30. Written after eight comparisons in which no tool did better than grep, at the owner's request to change the target: stop trying to print less, look at what a question costs. Everything here is computed from logs of runs already made; nothing new was run. Scripts: [`bench/analysis/one-call/`](../../bench/analysis/one-call/).

## The cost of a question is mostly its calls

The [cost model](../../bench/cost-model.md) splits what a subject spends above its fixed context into three parts: what it reads once (`read`), the fixed context read again at each call (`calls`), and what was read so far read again at each later turn (`growth`). Applied to the four runs on angular and jellyfin (`decompose.py`):

| Run | Tool | Calls per question | read | calls | growth |
|---|---|---|---|---|---|
| Sonnet, angular | grep | 5.5 | 39 % | 55 % | 6 % |
| Sonnet, angular | gx | 4.8 | 42 % | 52 % | 6 % |
| Sonnet, jellyfin | grep | 4.7 | 44 % | 50 % | 6 % |
| Sonnet, jellyfin | gx | 5.1 | 41 % | 52 % | 6 % |
| Haiku, angular | grep | 10.8 | 21 % | 69 % | 11 % |
| Haiku, angular | gx | 11.6 | 21 % | 67 % | 12 % |
| Haiku, jellyfin | grep | 12.2 | 22 % | 64 % | 14 % |
| Haiku, jellyfin | gx | 9.8 | 22 % | 67 % | 11 % |

Half of the cost with Sonnet and two thirds with Haiku is the price of calling at all: each call sends the 75,000 tokens of fixed context again, at the cache-read price. With Sonnet one call costs what 3,000 tokens of output cost.

And the part called `read` is not all tool output. The grep subjects on angular received 244,365 bytes and used 141,514 tokens above the fixed context. At 2.8 to 3.5 bytes per token (not measured here), the tools' output is half to two thirds of those tokens; the rest is what the model wrote: its commands, its reasoning, its answer. A tool controls a quarter of the cost at most by what it prints.

What each lever could give at best, same runs, the subject's other figures kept:

| | Sonnet | Haiku |
|---|---|---|
| Half the tokens read, same calls | 1.3x | 1.2x |
| One call per question, same tokens read | 1.75x to 1.95x | 3.2x to 3.4x |
| Both | 3.0x to 3.3x | 5.3x to 5.7x |

This is why eight runs moved nothing. `gx` was built to print less and better, and printing is the small lever. The factor of two the owner asked for exists only on the side of calls.

**A limit to keep in view.** These shares depend on the fixed context, and 75,000 tokens is this harness's. With a fixed context of 10,000 tokens a call would cost 400 tokens of output and reading would dominate again. In a working session the context is seldom small, since it holds the conversation and the files already read; the direction of the finding should hold there, the figures will not.

## What the calls are

If calls are the cost, what are they made of? For the `gx` subjects, whose commands can be told apart (`turns.py`): a call is a *look* if it holds a command that finds something (`search`, `def`, `callers`, `impls`), and a *read* if it holds only `show` commands, lines of a file whose place the subject already knew.

| Run | Calls | Looks | Pure reads |
|---|---|---|---|
| Sonnet, angular | 56 | 44 | 12 (21 %) |
| Sonnet, jellyfin | 60 | 45 | 15 (25 %) |
| Haiku, angular | 138 | 79 | 59 (43 %) |
| Haiku, jellyfin | 119 | 69 | 50 (42 %) |

- **Sonnet already joins its reads to its next look.** Four calls in five carry a new search. Its four to five calls per question are four to five successive looks, each made of what the one before revealed: a name found in a body, searched for next. Returning more text with a hit cannot remove those calls, because the next look depends on reading this one. That is what tilth's subjects showed: more code returned, no fewer steps.
- **Haiku does not join.** Two calls in five are pure reads, and only 4 to 8 of its 12 subjects per run used `+` at all. Here a search that returned the bodies it will be asked for next would remove calls.
- **The number of calls belongs to the model more than to the tool.** Sonnet makes 4.7 to 5.5 calls a question with grep and 4.8 to 5.1 with `gx`; Haiku about 11 with either. Tracing questions take the most with both (6 to 7 for Sonnet, 12 to 19 for Haiku).

## Three ways to act on calls

**1. Reads returned with the look.** When a search has few hits, print the body of the definitions hit, within the byte budget. Break-even: one call saved pays for 3,000 tokens of extra output with Sonnet, and for twice that with Haiku, whose calls cost twice as much. Ceiling if every pure read disappeared: about 20 % of Sonnet's calls (1.1x on cost), about 40 % of Haiku's (1.4x). This is the idea of tilth and Probe; with Sonnet it did not pay. It has not been tried with a smaller model, where the logs say the room is.

**2. Following done by the tool.** A tracing question is a chain: A calls B, B raises an event, C handles it. Each link is a look. A command that follows a chain itself (`callees` under a definition, a path between two names) would turn several looks into one. It needs what `gx` has only by name, not by type; the [note on semantic answers](semantic.md) says what that costs. It serves one family of question in four.

**3. The loop run somewhere cheap.** If the calls are the model's steps and a tool cannot remove them, they can be made where a call costs little: a search loop with a small fixed context, which hands back only its answer. By the same model, with the same model doing the search and a context of 5,000 to 20,000 tokens, the cost per question falls by 1.3x to 1.5x; with a smaller model inside it falls further in price and, by our own runs, loses answers (20 exact of 24 with Haiku against 23 with Sonnet). This is what the subagents of coding harnesses are for. It is not a replacement for grep and it cannot be measured in the research environment: the subagents here carry the same 75,000 tokens as their parent, and the environment cannot call a model on its own.

## What this says about the project

- No way of printing gives a factor of two. The bound is 1.3x, and the tool controls only part of it.
- With a capable model the calls are steps of reasoning. A tool removes one only by taking the step itself, which means following names (way 2) or thinking (way 3).
- With a smaller model a good part of the calls is habit: reads not joined to looks. There a tool, or two lines in its help, may do something (way 1).

## Proposed next steps, in order of what they cost

1. **A measure without code**: the same Haiku subjects with one more sentence in the prompt of both conditions, telling them to join their reads to their next search in one call. It says whether Haiku's pure reads are habit or need.
2. **What each outcome means.** If the calls fall, the reads were habit: a sentence does the work, for grep as for `gx`, and a feature is not needed for it. If they do not fall, the model does not join on request, and only the tool can: then a spec for `search` to return the bodies of the definitions hit when the hits are few, tried first on the logs, then run with Haiku and with Sonnet. (The first version of this note, and what the owner was told, had this the wrong way round: it said that calls that do not fall would close way 1. They would leave it as the only way.)
3. **Way 2**, `callees` and a path between two names, as a spec only if the tracing questions of the text and mixed terrains show the same six to seven calls.
4. **Way 3** left to the owner to judge: it changes what the project is. A prototype of the loop is a short script; running it needs a model key and a machine that can reach the model.

## Outcome of the first step

Run the same day ([angular](../../bench/results/heldout-angular-1-haiku-join/README.md), [jellyfin](../../bench/results/heldout-jellyfin-1-haiku-join/README.md)). The calls fall: 38 % fewer with grep and 45 % fewer with `gx` over the 24 questions, with the same tokens, the same time and, within the rule fixed in advance, the same answers. The cost that counts calls falls by 30 % and 34 %. Haiku's pure reads were habit; a sentence removes them, with either tool. Way 1 is therefore not worth building as a feature: what it would have bought is had for a sentence in the prompt, or in the help of the tool. This is the largest gain measured in this project, and no tool made it.

