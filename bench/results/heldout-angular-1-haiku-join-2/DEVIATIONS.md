# Deviations, written before grading

Written on 2026-11-30 after the subjects ran and before any answer was graded.

- **Model.** Every subject's transcript names `claude-haiku-5-5` as the model that answered.
- **Not one batch.** The harness of this machine runs at most 20 agents at once. The two calibrations, the twelve grep subjects and six `gx` subjects (L1 to I3) started together; the six other `gx` subjects (T1 to A3) started one or two at a time as places came free, within about two minutes. The first subjects of the jellyfin run started while the last of this one were still running. `usage.csv` gives batch 1 to all, since `analyze.py` reads one calibration per batch.
- **grep, L1: one command refused by the wrapper** (it held a redirection to `/dev/null`). It is in the log and counts as a call.
- **`gx`, I3 and T3: one Bash tool use each that left no line in the wrapper's log.** The wrapper rejects a call whose form is wrong (exit 64) before it logs. Each counts as one tool use in the harness figure, which the registered measure of calls uses.
- Every answer was recorded once by the wrapper. No subject used a tool other than Bash, after the one read of its prompt file.
