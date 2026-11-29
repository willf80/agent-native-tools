# Bench

The measurement setup: what is compared, how an agent's access to the repository is controlled and logged, and what was measured so far.

## Conditions

| Condition | Tools given to the agent | Status |
|---|---|---|
| A | `grep`, `find` and file reading | Run once (baseline) |
| B | A plus semantic tools (rust-analyzer) | Not run |
| C | B plus token-budgeted output | Not run |

A fourth condition, the classic tools replaced by [`gx`](../gx/), is the next planned run.

## Protocol

1. One fresh agent per question. The agent has never seen the reference answers.
2. The same model for every condition. The baseline used Claude Sonnet (the `sonnet` alias at the time of the run).
3. Reference answers are written before the runs.
4. Four measures per run: correctness, tokens, tool calls, duration.
5. Planned: 3 to 5 passes per question. The baseline has one.
6. The success threshold is fixed in advance: at least 2x fewer tokens at equal or better accuracy.

## The wrapper: `tools/bx`

In condition A the agent's only access to the repository is:

```
bx <QID> '<command>'
```

- The command runs at the root of the repository under test (`BX_REPO`).
- Only an allow-list of read-only commands is accepted: `grep`, `find`, `cat`, `sed -n`, `head`, `tail`, `wc`, `ls`, `sort`, `uniq`, `cut`, `awk`, `tr`, `nl`, `xargs` and a few more, combined with pipes. Redirections, command substitution and `sed -i` are refused. The check is in `tools/bx_check.py`.
- Output over 30,000 bytes is truncated, with a notice.
- Every call appends one tab-separated line to `<BX_LOGDIR>/<QID>.tsv`: timestamp, question id, exit code (or `REFUSED`), raw output bytes, delivered bytes, command.

```
export BX_REPO=/path/to/ripgrep
export BX_LOGDIR=/path/to/logs
bench/tools/bx L1 "grep -rn 'ExitCode' crates/core/main.rs"
```

The allow-list keeps the condition clean for a cooperative agent; it is not a sandbox. After a run, check that the repository under test is unmodified (`git status --porcelain`).

Known defect: the wrapper refuses any redirection, including the harmless `2>/dev/null`. This cost one agent one call in the baseline.

## The prompt

[`prompts/condition-a.fr.txt`](prompts/condition-a.fr.txt) is the template sent to each agent, in French, with `{QID}` and `{QUESTION}` substituted.

## Questions

[`questions/pilot-ripgrep.md`](questions/pilot-ripgrep.md): 12 pilot questions on ripgrep, with reference answers and evidence.

## Results

[`results/baseline-a/`](results/baseline-a/): per-question summary, grading notes and the raw wrapper logs.

## Reproducing the baseline

1. Clone ripgrep and check out `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f`.
2. Set `BX_REPO` and `BX_LOGDIR`.
3. For each question, start a fresh agent with the prompt template and no other tool than a shell.
4. Grade each answer against the reference; compute calls and bytes from the logs.

Token counts and durations in the baseline come from the agent harness that ran the subagents, not from the wrapper.
