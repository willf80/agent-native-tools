#!/usr/bin/env python3
"""Compare two runs of the same questions that differ by the prompt, condition by condition.

usage: compare_prompts.py <r> <before_dir>:<after_dir> [<before_dir>:<after_dir> ...]

Per condition: exact answers, tool calls (harness tool uses minus two), wrapper commands and how many
of them join several commands, tokens above the condition's own calibration, duration, and the cost
of bench/cost-model.md with the condition's own calibration as fixed context. A subject whose status
is not "answered" is counted in calls, tokens, duration and cost, and not in exact answers.
With several pairs, a last block gives the sums.
"""
import csv, json, pathlib, re, sys

r = float(sys.argv[1])
def stats(d):
    rows = list(csv.DictReader(open(d + "/usage.csv"))); out = {}
    key = json.load(open(d + "/grading-key.json")); g = {x["label"]: x["grade"] for x in json.load(open(d + "/grades-blind.json"))}
    status = {(x["condition"], x["id"]): x["status"] for x in rows}
    for c in ("grep", "gx"):
        rs = [x for x in rows if x["condition"] == c and x["id"] != "X0"]
        F = [int(x["agent_tokens"]) for x in rows if x["condition"] == c and x["id"] == "X0"][0]
        cmds = joined = 0
        for f in pathlib.Path(d, c, "logs").glob("*.tsv"):
            if f.stem == "X0": continue
            for line in f.read_text().splitlines():
                p = line.split("\t", 5)
                if len(p) == 6: cmds += 1; joined += bool(re.search(r";| \+ ", p[5]))
        S = [(int(x["agent_tokens"]) - F, int(x["harness_tool_uses"]) - 2) for x in rs]
        out[c] = dict(exact=sum(1 for l, m in key.items() if m["condition"] == c and g[l] == "exact" and status[(c, m["id"])] == "answered"),
                      calls=sum(n for _, n in S), commands=cmds, joined=joined, tokens=sum(s for s, _ in S),
                      duration=round(sum(float(x["duration_s"]) for x in rs)),
                      cost=round(sum(1.25 * s + r * n * F + r * (n + 2) * s / 2 for s, n in S)))
    return out
def show(title, a, b):
    print(f"\n{title}\n\n| | grep before | grep after | change | gx before | gx after | change |\n|---|---|---|---|---|---|---|")
    for k in ("exact", "calls", "commands", "joined", "tokens", "duration", "cost"):
        cells = []
        for c in ("grep", "gx"):
            x, y = a[c][k], b[c][k]
            cells += [f"{x:,}", f"{y:,}", f"{y - x:+d}" if k == "exact" else f"{100 * (y - x) / x:+.0f} %"]
        print(f"| {k} | " + " | ".join(cells) + " |")
tot_a = {c: {} for c in ("grep", "gx")}; tot_b = {c: {} for c in ("grep", "gx")}
for pair in sys.argv[2:]:
    da, db = pair.split(":"); a, b = stats(da), stats(db)
    show(pathlib.Path(da).name + " -> " + pathlib.Path(db).name, a, b)
    for c in a:
        for k in a[c]:
            tot_a[c][k] = tot_a[c].get(k, 0) + a[c][k]; tot_b[c][k] = tot_b[c].get(k, 0) + b[c][k]
if len(sys.argv) > 3: show("all pairs", tot_a, tot_b)
