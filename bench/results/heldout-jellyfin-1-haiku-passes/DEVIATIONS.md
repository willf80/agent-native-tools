# Deviations, written before grading

Written on 2026-11-30 after the 78 subjects ran and before any answer was graded. It covers the three passes.

- **Model.** Every subject's transcript names `claude-haiku-5-5` as the model that answered.
- **Order of start.** The machine runs 20 agents at once. Pass 1 started with its calibrations and L1 to T3; its A questions, then pass 2, then pass 3 started as places came free, grep and `gx` of a question side by side or one notice apart. The passes overlap: pass 2 began while six subjects of pass 1 were running, pass 3 while pass 2 was. All 78 within about ten minutes. Each `usage.csv` gives batch 1 to its pass.
- **Two grep subjects ran one command outside the wrapper**: pass 2, I2 and pass 3, I1, each a bare `cat` or `sed` on relative paths, which found no file from where it ran and read nothing; both went back to the wrapper. Each counts as a tool use.
- **Pass 3, grep L3: two wrapper commands in one call**, once (5 commands in 4 calls). The registered measure counts calls; commands are given beside it.
- **Commands refused by the wrapper**, each in the log and counted as a call: pass 1 `gx` L2; pass 2 `gx` T2; pass 3 grep T2.
- **One Bash tool use that left no line in the wrapper's log** (a call rejected on its form before logging), each counted as a tool use: pass 3 `gx` L2 and pass 3 `gx` A2; their subjects report an argument or a `+` outside the quotes.
- Every answer was recorded once by the wrapper. Apart from the two bare commands above, no subject used a tool other than Bash, after the one read of its prompt file.
