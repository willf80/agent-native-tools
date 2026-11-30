#!/usr/bin/env python3
"""Compare any number of conditions on one corpus, each against grep.

usage: conditions.py <run_dir> [<run_dir> ...]

Each run directory holds usage.csv, grades-blind.json and grading-key.json as analyze.py expects.
The conditions of all the directories are put side by side; they must be about the same questions.
Search-attributable tokens = agent tokens minus the calibration of the same condition and batch,
except for gx, from which the grep calibration is subtracted as analyze.py does (stage 1 counted the
cost of gx's help against gx; the later protocol does not count a tool's help against it).
Tool calls = harness tool uses minus two. The cost that counts calls is that of bench/cost-model.md.
"""
import csv, json, pathlib, signal, sys

signal.signal(signal.SIGPIPE, signal.SIG_DFL)

R = 0.05  # cache-read multiplier of the subjects' model (Claude Sonnet)
data = {}  # condition -> question -> dict
cal = {}
for d in map(pathlib.Path, sys.argv[1:]):
    rows = list(csv.DictReader(open(d / "usage.csv")))
    cal.update({(r["condition"], r["batch"]): int(r["agent_tokens"]) for r in rows if r["status"] == "calibration"})
    key = json.load(open(d / "grading-key.json"))
    grades = {g["label"]: g for g in json.load(open(d / "grades-blind.json"))}
    G = {(m["condition"], m["id"]): grades[lab]["grade"] for lab, m in key.items()}
    for r in rows:
        if r["status"] != "answered":
            continue
        c, q = r["condition"], r["id"]
        fixed = cal[("grep" if c == "gx" else c, r["batch"])]
        t = int(r["agent_tokens"])
        calls = int(r["harness_tool_uses"]) - 2
        search = t - fixed
        cost = 1.25 * search + R * (calls + 2) * (fixed + search / 2) - R * 2 * fixed
        data.setdefault(c, {})[q] = dict(tokens=t, search=search, calls=calls, dur=float(r["duration_s"]), grade=G[(c, q)], cost=cost)

conds = ["grep"] + [c for c in data if c != "grep"]
print("| | " + " | ".join(conds) + " |")
print("|---|" + "---|" * len(conds))
def row(label, f):
    print(f"| {label} | " + " | ".join(f(c) for c in conds) + " |")
row("Exact answers, of 12", lambda c: str(sum(v["grade"] == "exact" for v in data[c].values())))
row("Tool calls, all questions", lambda c: str(sum(v["calls"] for v in data[c].values())))
row("Duration, all questions", lambda c: f'{sum(v["dur"] for v in data[c].values()):.0f} s')
row("Tokens attributable to search, all questions", lambda c: f'{sum(v["search"] for v in data[c].values()):,}')
row("All tokens divided by the exact answers", lambda c: f'{sum(v["tokens"] for v in data[c].values()) // max(1, sum(v["grade"] == "exact" for v in data[c].values())):,}')
def paired(c, k):
    qs = [q for q in data["grep"] if q in data[c] and data["grep"][q]["grade"] == "exact" and data[c][q]["grade"] == "exact"]
    a = sum(data["grep"][q][k] for q in qs); b = sum(data[c][q][k] for q in qs)
    return f"{a / b:.2f}x on {len(qs)}" if c != "grep" else "1"
row("Search tokens, grep / tool, questions exact in both", lambda c: paired(c, "search"))
row("Cost that counts calls, grep / tool, questions exact in both", lambda c: paired(c, "cost"))
print()
print("| Id | " + " | ".join(f"{c} grade | {c} search tokens | {c} calls" for c in conds) + " |")
print("|---|" + "---|---|---|" * len(conds))
for q in data["grep"]:
    print(f"| {q} | " + " | ".join(f'{data[c][q]["grade"]} | {data[c][q]["search"]:,} | {data[c][q]["calls"]}' for c in conds) + " |")
