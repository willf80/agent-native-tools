# `gx` against grep with the prompt that joins calls, Claude Haiku on C#: jellyfin

Registered in the research log ("Pre-registration: `gx` against grep with the prompt that joins calls") and pushed before the run (commit `19816c8`). Raw run pushed before grading (commit `740ab97`). 2026-11-30.

- **Design**: the [joined-calls test](../heldout-jellyfin-1-haiku-join/README.md) again, as a registered comparison of the two conditions: Claude Haiku (`claude-haiku-5-5`), the same twelve questions, the v4 prompts ([grep](../../prompts/condition-grep-v4.fr.txt), [`gx`](../../prompts/condition-gx-v4.fr.txt)), one subject per question and condition, one pass.
- **Where**: the owner's machine (macOS, Claude Code), not the research environment of the earlier runs. Its fixed context is about 61,000 tokens where theirs was 75,000, and the grep condition has the BSD tools of macOS. Figures of this run are not to be set against those of earlier runs as if one thing had changed.
- **Tool**: `gx` at spec 0007, built on that machine (SHA-256 `e1899ef1…3ea0`).
- **Grading**: blind, by a separate agent on Claude Fable.

## Result

**Against `gx`, by the criteria registered before the run**, on answers: it has 9 exact answers of 12 where grep has 11. Its cost that counts calls is 1.22 times lower than grep's, which would have met the 1.15 asked.

| | grep | gx | grep / gx |
|---|---|---|---|
| exact, of 12 | 11 | 9 | |
| calls | 79 | 59 | 1.34x |
| commands | 84 | 57 | |
| tokens | 273,506 | 259,665 | 1.05x |
| duration | 685 | 569 | 1.20x |
| cost, 9 questions exact in both | 717,410 | 587,672 | 1.22x |

`exact`: answers graded exact. `calls`: harness tool uses minus two. `commands`: lines of the wrapper's logs. `tokens`: above the grep calibration, all twelve questions. `duration` in seconds, all twelve. `cost`: the cost that counts calls ([model](../../cost-model.md)), cache read at 0.1, on the questions exact in both conditions. From `analyze.py`; its per-question figures are in `summary.csv`.

Both corpora ([the other](../heldout-angular-1-haiku-join-2/README.md)):

| | grep | gx |
|---|---|---|
| exact, of 24 | 21 | 21 |
| calls | 156 | 136 |
| commands | 161 | 132 |

**The observation is not confirmed.** By the rule fixed before the run it would have been confirmed only if both corpora counted for `gx`; both count against, for opposite reasons, as in the [smaller-model stage](../heldout-angular-1-haiku/README.md). Over the 24 questions the exact answers are equal and `gx` makes 13 % fewer calls, which is what the lead predicted (10 to 20 %), along with the verdict.

## Notes

- **Fewer calls, fewer exact answers.** `gx` makes a quarter fewer calls here (59 against 79), as in the unregistered observation (69 against 87), and again has fewer exact answers (9 against 11 here, 9 against 10 then). The cost and the answers have now gone the same two ways on this corpus in three Haiku runs out of three.
- **Where `gx` loses its answers.** I2 is partial in both conditions for the same reversal. I1: the `gx` answer does not say that the callers are unaffected, the least central key point. T3: the `gx` answer leaves out the `data` folder and gives `/srv/jf/jellyfin.db` for `/srv/jf/data/jellyfin.db`; none of its commands opens the file that defines `DataPath`, which the grep subject read. Neither loss can be tied to the tool by the logs, but T3 is a read that was not made.
- **One grep subject (L2) put two wrapper commands in one call, six times**: 15 commands in 9 calls. The registered measure counts calls; counted by commands, grep's lead in work done per call would be smaller and `gx`'s advantage in calls larger.
- **The BSD tools cost grep nothing.** The rule registered for it was applied ([`count.py`](../../analysis/refused-options/count.py)): every command of the grep condition was run again and its errors searched for a complaint about an option. None. The second reading registered for that case is therefore the first: 1.22x in both readings. In the logs every grep command ended with status 0, but for one search that found nothing.
- **Not controlled.** One pass per question; with twelve questions, one exact answer is within what a second pass or a second grader reverses, and the grader lists the marks a stricter reading would move. The questions are those on which the observation was made. The subjects did not start as one batch (the machine runs 20 agents at once).
- Deviations noted before grading are in [`DEVIATIONS.md`](DEVIATIONS.md).

## Files

`usage.csv`, `DEVIATIONS.md`, `grades-blind.json` and `grading-key.json`, `summary.csv`, `refused-options.csv` (empty but for its header), `grep/` and `gx/` (logs of every command and the answers).
