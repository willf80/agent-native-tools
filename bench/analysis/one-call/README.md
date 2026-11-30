# Where the cost of a question is

Scripts behind [`docs/design/one-call.md`](../../../docs/design/one-call.md). They read the usage files and logs of runs already made and run nothing.

- `decompose.py <r> <run_dir>...`: the cost that counts calls split into what is read once, the fixed context read again at each call, and what was read so far read again; then what one call per question, half the tokens, or both would give. `r` is the cache-read price of the subjects' model: 0.05 for Claude Sonnet, 0.1 for Claude Haiku.
- `compare_prompts.py <r> <before>:<after>...`: two runs of the same questions that differ by the prompt, condition by condition: exact answers, calls, joined commands, tokens, duration, cost.
- `turns.py <run_dir>...`: the calls of the `gx` subjects told apart into looks (a command that finds something) and pure reads (only `show`), with the sequence of each subject and the calls per family of question.

```
python3 bench/analysis/one-call/decompose.py 0.05 bench/results/heldout-angular-1 bench/results/heldout-jellyfin-1
python3 bench/analysis/one-call/decompose.py 0.1 bench/results/heldout-angular-1-haiku bench/results/heldout-jellyfin-1-haiku
python3 bench/analysis/one-call/turns.py bench/results/heldout-angular-1 bench/results/heldout-jellyfin-1 bench/results/heldout-angular-1-haiku bench/results/heldout-jellyfin-1-haiku
```
