# `gx` against grep with the prompt that joins calls, Claude Haiku on TypeScript: angular

Registered in the research log ("Pre-registration: `gx` against grep with the prompt that joins calls") and pushed before the run (commit `19816c8`). Raw run pushed before grading (commit `740ab97`). 2026-11-30.

- **Design**: the [joined-calls test](../heldout-angular-1-haiku-join/README.md) again, as a registered comparison of the two conditions: Claude Haiku (`claude-haiku-5-5`), the same twelve questions, the v4 prompts ([grep](../../prompts/condition-grep-v4.fr.txt), [`gx`](../../prompts/condition-gx-v4.fr.txt)), one subject per question and condition, one pass.
- **Where**: the owner's machine (macOS, Claude Code), not the research environment of the earlier runs. Its fixed context is about 61,000 tokens where theirs was 75,000, and the grep condition has the BSD tools of macOS. Figures of this run are not to be set against those of earlier runs as if one thing had changed.
- **Tool**: `gx` at spec 0007, built on that machine (SHA-256 `e1899ef1…3ea0`).
- **Grading**: blind, by a separate agent on Claude Fable.

## Result

**Against `gx`, by the criteria registered before the run**, on cost: it has 12 exact answers of 12 where grep has 10, and its cost that counts calls is 3 % higher than grep's (0.97x), where the criteria count any higher cost against and ask for 1.15 times lower to count for.

| | grep | gx | grep / gx |
|---|---|---|---|
| exact, of 12 | 10 | 12 | |
| calls | 77 | 77 | 1.00x |
| commands | 77 | 75 | |
| tokens | 235,969 | 288,036 | 0.82x |
| duration | 663 | 660 | 1.00x |
| cost, 10 questions exact in both | 771,204 | 791,072 | 0.97x |

`exact`: answers graded exact. `calls`: harness tool uses minus two. `commands`: lines of the wrapper's logs. `tokens`: above the grep calibration, all twelve questions. `duration` in seconds, all twelve. `cost`: the cost that counts calls ([model](../../cost-model.md)), cache read at 0.1, on the questions exact in both conditions. From `analyze.py`; its per-question figures are in `summary.csv`.

Both corpora ([the other](../heldout-jellyfin-1-haiku-join-2/README.md)):

| | grep | gx |
|---|---|---|
| exact, of 24 | 21 | 21 |
| calls | 156 | 136 |
| commands | 161 | 132 |

**The observation is not confirmed.** By the rule fixed before the run it would have been confirmed only if both corpora counted for `gx`; both count against, for opposite reasons, as in the [smaller-model stage](../heldout-angular-1-haiku/README.md). Over the 24 questions the exact answers are equal and `gx` makes 13 % fewer calls, which is what the lead predicted (10 to 20 %), along with the verdict.

## Notes

- **Same calls, more read.** The two conditions make 77 calls each; the `gx` subjects received 449,884 bytes where grep's received 349,921. In the unregistered observation `gx` made fewer calls on this corpus (73 against 85) and its cost was 1.16 times lower; neither is found again.
- **The two answers grep loses are I1 and I2**, both partial. On I2 the grep answer says no other implementation exists and misses two classes that the `gx` answer lists; the `gx` subject of that question notes that `gx impls` printed `inherits default:` wrongly for a class that implements another (the known defect) and went by the source. One question, one pass: this is an observation.
- **The BSD tools cost grep nothing.** The rule registered for it was applied ([`count.py`](../../analysis/refused-options/count.py)): every command of the grep condition was run again and its errors searched for a complaint about an option. None. The second reading registered for that case is therefore the first: 0.97x in both readings. In the logs every grep command ended with status 0.
- **Not controlled.** One pass per question; with twelve questions, one exact answer is within what a second pass or a second grader reverses, and the grader lists the marks a stricter reading would move. The questions are those on which the observation was made. The subjects did not start as one batch (the machine runs 20 agents at once).
- Deviations noted before grading are in [`DEVIATIONS.md`](DEVIATIONS.md).

## Files

`usage.csv`, `DEVIATIONS.md`, `grades-blind.json` and `grading-key.json`, `summary.csv`, `refused-options.csv` (empty but for its header), `grep/` and `gx/` (logs of every command and the answers).
