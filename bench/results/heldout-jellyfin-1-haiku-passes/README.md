# Three passes on jellyfin, Claude Haiku: does `gx` lose answers there?

Registered in the research log ("Pre-registration: three passes on jellyfin, does `gx` lose answers there?") and pushed before the run (commit `2177c99`). Raw run pushed before grading (commit `ee8b991`). 2026-11-30.

- **Design**: the jellyfin half of the [registered comparison](../heldout-jellyfin-1-haiku-join-2/README.md), three more times: Claude Haiku (`claude-haiku-5-5`), the same twelve questions, the v4 prompts, the same frozen `gx` (SHA-256 `e1899ef1…3ea0`), the owner's machine, grep with the BSD tools of macOS. 78 agents.
- **Which passes count**: these three. The three earlier runs, where the question came from, are shown beside and not added.
- **Grading**: blind, one pack per pass, three separate agents on Claude Fable.

## Result

**`gx` loses answers on this corpus, by the rule fixed before the run**: 25 exact answers of 36 where grep has 30, five fewer where the rule asked for three, and in no pass more than grep. It does not *make fewer calls* by the rule: 13 % fewer, where the rule asked for 15 %.

| | grep | gx | per pass, grep / gx |
|---|---|---|---|
| exact, of 36 | 30 | 25 | 10 / 9, 9 / 9, 11 / 7 |
| calls | 217 | 189 | 70 / 64, 68 / 61, 79 / 64 |
| commands | 216 | 186 | 70 / 63, 67 / 61, 79 / 62 |
| tokens | 789,871 | 788,447 | |
| duration | 2,019 | 1,750 | |
| cost, 20 question-passes exact in both | 1,647,919 | 1,483,570 | 1.11x |

`exact`: answers graded exact. `calls`: harness tool uses minus two. `commands`: lines of the wrapper's logs. `tokens`: above the grep calibration of the pass. `duration` in seconds. `cost`: the cost that counts calls ([model](../../cost-model.md)), cache read at 0.1. From [`add.py`](../../analysis/passes/add.py) over the `summary.csv` that `analyze.py` writes in each pass.

The earlier runs on this corpus with this model, one pass each, for comparison: 8 against 10, 9 against 10, 9 against 11 (`gx` against grep).

Passes exact, of three, per question:

| | L1 | L2 | L3 | I1 | I2 | I3 | T1 | T2 | T3 | A1 | A2 | A3 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| grep | 3 | 3 | 2 | 3 | 1 | 3 | 2 | 3 | 3 | 1 | 3 | 3 |
| gx | 3 | 3 | 1 | 1 | 1 | 3 | 2 | 3 | 2 | 2 | 2 | 2 |

## Against the prediction

The lead predicted 2 to 4 exact answers fewer for `gx` (it is 5), 20 to 30 % fewer calls (it is 13 %), and gave "loses answers" two chances in five. The loss is larger than predicted and the saving in calls smaller: on these three passes `gx` is not trading answers for calls so much as losing answers at nearly the same work, 788,447 tokens against 789,871.

## Where the answers are lost: a reading of logs by the lead, not blind

In ten question-passes grep is exact and `gx` is not; in five it is the other way. What the graders' notes say the ten lack:

- **A search or a read that was not made, five.** I1 twice: the answer does not say that the callers of the function are unaffected. T3 once: the `data` folder of the database path, in a file the subject never opened (the same miss as in the registered run before this one). A2 once: two of the six lists the reference names. T1 once: the answer stops where the refresh is queued.
- **A slip of reasoning or of wording on code that was read, five.** L3 twice (keeps N for N - 1), I2 once (which classes stop compiling first), A3 once ("five places" above a list of four), A1 once (the look-alikes not discussed).

The five grep losses: four of the second kind (L3, I2, A1 twice) and one of the first (T1). So the difference between the conditions is in the first kind, five against one. In seven of the ten the `gx` subject made fewer calls than the grep subject of the same pass, in one as many, in two more. That is what "stops too early" would look like, on ten cases, read by the one who wrote the tool's specs.

## Notes

- **Three of the ten rest on marks a grader hesitated over**, by the graders' own reports: A1 in pass 1 and A2 in pass 2, where the grep answer of the same question got the lenient reading and the `gx` answer did not, and A3 in pass 3, a strict reading of a headline. Read the other way the count would be 28 against 30 or 31; the rule (three fewer, no pass ahead) would be at its edge or not met. One of grep's five losses (A1, pass 2) is of the same kind.
- **angular does not show this.** In the registered run of the same day `gx` had 12 exact answers and grep 10 there. What is found here is about this corpus and these twelve questions.
- **The BSD tools cost grep nothing**, again: no command of the grep condition drew a complaint about an option when run again ([`count.py`](../../analysis/refused-options/count.py)).
- **Not controlled.** Twelve questions by one author. Three graders, each grading both conditions of its pass. The passes overlap in time (the machine runs 20 agents at once). A difference of five in 36 can still come by chance; how often is not known.
- Deviations noted before grading are in [`DEVIATIONS.md`](DEVIATIONS.md).

## Files

`DEVIATIONS.md`, and per pass (`pass-1` to `pass-3`): `usage.csv`, `grades-blind.json`, `grading-key.json`, `summary.csv`, `refused-options.csv`, `grep/` and `gx/` (logs of every command and the answers).
