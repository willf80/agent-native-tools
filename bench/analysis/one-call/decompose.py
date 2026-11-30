#!/usr/bin/env python3
"""Split the cost that counts calls (bench/cost-model.md) into its parts, per run and condition,
and bound what fewer calls or fewer bytes could save.

usage: decompose.py <r> <run_dir> [<run_dir> ...]

Per subject, with F the calibration of its condition, S its tokens above F and N its tool calls
(harness tool uses minus two):
  read    = 1.25 x S              what the commands returned and the model wrote, sent once
  calls   = r x N x F             the fixed context read again at each call
  growth  = r x (N + 2) x S / 2   what was read so far, read again at each later turn
The three add up to the cost of cost-model.md. Scenarios keep the subject's S and N except as said.
"""
import csv, sys

r = float(sys.argv[1])
def cost(S, N, F): return 1.25 * S, r * N * F, r * (N + 2) * S / 2
print("| Run | Condition | Subjects | Calls per question | Search tokens per question | read | calls | growth | Cost per question | one call | half the bytes | both | one call, 1,500 tokens |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for d in sys.argv[2:]:
    rows = list(csv.DictReader(open(d + "/usage.csv")))
    for c in ("grep", "gx"):
        F = [int(x["agent_tokens"]) for x in rows if x["condition"] == c and x["status"] == "calibration"][0]
        subj = [(int(x["agent_tokens"]) - F, int(x["harness_tool_uses"]) - 2) for x in rows if x["condition"] == c and x["id"] != "X0"]
        n = len(subj)
        parts = [sum(p) for p in zip(*(cost(S, N, F) for S, N in subj))]
        tot = sum(parts)
        def scen(f): return tot / sum(sum(cost(*f(S, N), F)) for S, N in subj)
        print(f"| {d.rstrip('/').split('/')[-1]} | {c} | {n} | {sum(N for _, N in subj) / n:.1f} | {sum(S for S, _ in subj) / n:,.0f} | "
              + " | ".join(f"{100 * p / tot:.0f} %" for p in parts)
              + f" | {tot / n:,.0f} | {scen(lambda S, N: (S, 1)):.2f}x | {scen(lambda S, N: (S / 2, N)):.2f}x | {scen(lambda S, N: (S / 2, 1)):.2f}x | {scen(lambda S, N: (1500, 1)):.1f}x |")
