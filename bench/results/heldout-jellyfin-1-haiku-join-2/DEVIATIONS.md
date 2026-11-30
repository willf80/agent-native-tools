# Deviations, written before grading

Written on 2026-11-30 after the subjects ran and before any answer was graded.

- **Model.** Every subject's transcript names `claude-haiku-5-5` as the model that answered.
- **Not one batch.** The harness of this machine runs at most 20 agents at once, and this run started while the last subjects of the angular run were finishing. Subjects started in waves as places came free, grep and `gx` side by side for the same questions: the calibrations and L1 to L3, then I1 to I3, then T1 to T3, then A1, A2 and A3 one question at a time (grep A3 a little before `gx` A3). All within about four minutes. `usage.csv` gives batch 1 to all.
- **grep, L2: fifteen wrapper commands in nine calls.** The subject put two invocations of the wrapper in one Bash call, six times. The prompt does not forbid it. The registered measure of calls is the harness figure and is kept as it is; the number of wrapper commands is given beside it, as in the earlier runs.
- **grep, A3: one command outside the wrapper.** The subject ran a bare `grep` once, which the shell rejected before it read anything (an unquoted `*.cs`); it then went back to the wrapper. It also ran `true` through the wrapper once. Both count as tool uses.
- **Commands refused by the wrapper**, each in the log and counted as a call: grep I2 (a `for` loop); `gx` T2 and `gx` A3 (a command that did not start with `gx`).
- **`gx`, L1 and A1: one Bash tool use each that left no line in the wrapper's log** (a call rejected on its form before logging; the L1 subject reports a `+` placed outside the quotes). Each counts as one tool use.
- Every answer was recorded once by the wrapper. Apart from the bare `grep` above, no subject used a tool other than Bash, after the one read of its prompt file.
