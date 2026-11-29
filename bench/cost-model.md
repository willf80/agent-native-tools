# A cost that counts calls (exploratory)

Status: exploratory. It was written after held-out run 2 and applied to runs that had already happened. No conclusion of this project rests on it yet. It will be pre-registered as a secondary measure for the next run.

## Why

The measure used so far, search-attributable tokens, is the size of an agent's final context minus the size it would have had without searching. It answers "how much did the agent have to read". It does not answer "what did the run cost", because an agent does not send its context once: each tool call is a new request that carries everything read so far.

With prompt caching, the part already sent is read back at a fraction of the input price. On the Claude API a cache read costs 0.1 times the base input price for most models and 0.05 times for Claude Sonnet 5.5 and Claude Opus 5.5; a cache write costs 1.25 times (pricing page consulted 2026-11-29). So a call is not free even when it returns nothing: it re-reads the whole context.

## The model

For one run, let F be the fixed context (the calibration run of its batch), T its final agent tokens, and n its number of model turns (harness tool uses plus one). In input-token equivalents:

```
cost = 1.25 x (T - F)                      everything new is written to the cache once
     + r x (n - 1) x (F + (T - F) / 2)     each later turn re-reads the context, taken at its mean size
     - r x 2 x F                           minus the same term for the calibration run (3 turns)
```

r is the cache-read multiplier of the subject's model. The premium on output tokens is ignored: the harness does not report them separately.

It is a model, with assumptions that are not checked: that caching is on and every turn hits the cache, that the context grows evenly, and that the harness's token count is what would be billed.

## Applied to the two held-out runs

Ratio grep / gx, over the questions graded exact in both conditions:

| Run | Model turns, grep / gx | r = 0 (the measure used so far) | r = 0.05 | r = 0.1 |
|---|---|---|---|---|
| helix, gx of spec 0001 | 77 / 71 | 1.15x | 1.15x | 1.14x |
| nushell, gx of spec 0002 | 117 / 93 | 1.18x | 1.29x | 1.33x |

Where the two conditions make about the same number of calls, nothing changes. Where `gx` makes fewer, as on nushell, it is rated higher.

## What it implies for the design, if it holds

With a context of about 80,000 tokens and r = 0.05, one call costs about 4,000 token-equivalents before it returns a byte, as much as reading some 9,000 bytes of source. A tool for agents should then spend bytes to save calls: answer the next likely question in the same reply. Five subjects of run 2 passed `--brief` to make `gx` print less; by this model that is the wrong trade.

The figure depends on the harness. An agent with a small fixed context pays much less per call, and for it reading is again what matters.

`bench/tools/analyze.py` prints this cost for r = 0.05 and r = 0.1 under the heading "exploratory".
