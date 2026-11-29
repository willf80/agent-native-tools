# Baseline, condition A (grep, find, file reading)

- Date: 2026-11-29
- Target: ripgrep at `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f`
- Subject: one fresh general-purpose agent per question, Claude Sonnet, one pass
- Access: only through `bench/tools/bx`

## Files

| File | Content |
|---|---|
| `summary.csv` | One row per question: grade, tool calls, wrapper commands, bytes read, tokens, duration, grading note |
| `logs/<QID>.tsv` | Raw wrapper log: timestamp, question id, exit code or `REFUSED`, raw bytes, delivered bytes, command |

## Columns of `summary.csv`

- `grade`: `exact`, `partial` or `wrong`, against the reference answer.
- `tool_calls`: round trips made by the agent, as reported by the harness.
- `bx_commands`: lines in the wrapper log. It can exceed `tool_calls` when the agent chains several `bx` invocations in one call.
- `bytes_read`: bytes of command output delivered to the agent, summed from the log.
- `agent_tokens`: total tokens for the subagent, as reported by the harness.
- `duration_s`: wall time of the subagent, as reported by the harness.

## Result

12 of 12 graded `exact`. Medians: 4 tool calls, 11,148 bytes read, 80,712 tokens, 20.5 s.

A linear fit of `agent_tokens` on `bytes_read` gives slope 0.511, intercept 74,350, r = 0.993. The intercept is read as the fixed per-agent cost in this harness.

## Limits

- One pass per question.
- Graded by the author of the reference answers, with the answers in view.
- "Exact" means every key point of the reference was present and correct. Minor slips are recorded in the note and did not change the grade: three answers have line numbers off by 2 to 15 lines, and one (L2) mislabels a flag before correcting it.
- The raw text of the agents' answers was not archived.
