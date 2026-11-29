#!/usr/bin/env python3
"""Compute the metrics of a two-condition run (grep against gx) and write summary.csv.

usage: analyze.py <run_dir>

Inputs, all under <run_dir>:
  usage.csv            condition,id,batch,agent_tokens,harness_tool_uses,duration_s,status
                       status is answered, calibration, blocked or failed
  grades-blind.json    the grader's output, by neutral label
  grading-key.json     label -> {condition, id}
  <condition>/logs/<QID>.tsv   wrapper logs

Search-attributable tokens of a run = its agent tokens minus the agent tokens of the grep
calibration of the same batch, for both conditions. Tool calls = harness tool uses minus two
(reading the prompt, recording the answer).
"""
import csv
import json
import pathlib
import statistics
import sys

run = pathlib.Path(sys.argv[1])
rows = list(csv.DictReader(open(run / "usage.csv")))
cal = {(r["condition"], r["batch"]): int(r["agent_tokens"]) for r in rows if r["status"] == "calibration"}
key = json.load(open(run / "grading-key.json"))
grades = {g["label"]: g for g in json.load(open(run / "grades-blind.json"))}
G = {(m["condition"], m["id"]): grades[lab] for lab, m in key.items()}

data = {}
for r in rows:
    if r["status"] != "answered":
        continue
    c, q = r["condition"], r["id"]
    log = [line.split("\t") for line in (run / c / "logs" / f"{q}.tsv").read_text().splitlines()]
    g = G[(c, q)]
    data[(c, q)] = dict(
        grade=g["grade"],
        kp="".join(k[0] for k in g["key_points"]),
        search=int(r["agent_tokens"]) - cal[("grep", r["batch"])],
        tokens=int(r["agent_tokens"]),
        batch=r["batch"],
        calls=int(r["harness_tool_uses"]) - 2,
        cmds=len(log),
        bytes=sum(int(x[4]) for x in log),
        dur=float(r["duration_s"]),
        refused=sum(1 for x in log if x[2] == "REFUSED"),
        trunc=sum(1 for x in log if x[2] != "REFUSED" and int(x[3]) > int(x[4])),
        commands=[x[5] for x in log],
    )

ids = sorted({q for _, q in data}, key=lambda q: ("LITA".index(q[0]), q))
cols = ["grade", "kp", "search", "tokens", "batch", "calls", "cmds", "bytes", "dur", "refused", "trunc"]
with open(run / "summary.csv", "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["id", "condition", "grade", "key_points", "search_tokens", "agent_tokens", "batch",
                "tool_calls", "bx_commands", "bytes_read", "duration_s", "refused", "truncated"])
    for q in ids:
        for c in ("grep", "gx"):
            if (c, q) in data:
                w.writerow([q, c] + [data[(c, q)][k] for k in cols])


def tot(c, k, qs):
    return sum(data[(c, q)][k] for q in qs)


def table(title, qs):
    print(f"\n{title}: {len(qs)} questions {qs}")
    if not qs:
        return
    for k in ("search", "bytes", "calls", "dur", "tokens"):
        a, b = tot("grep", k, qs), tot("gx", k, qs)
        ma = statistics.median(data[("grep", q)][k] for q in qs)
        mb = statistics.median(data[("gx", q)][k] for q in qs)
        print(f"  {k:7} grep {a:>10.1f}  gx {b:>10.1f}  x{a / b:.2f}   median grep {ma}  gx {mb}")


print("calibration (condition, batch):", cal)
for c in ("grep", "gx"):
    qs = [q for q in ids if (c, q) in data]
    gr = [data[(c, q)]["grade"] for q in qs]
    right = sum(data[(c, q)]["kp"].count("r") for q in qs)
    allk = sum(len(data[(c, q)]["kp"]) for q in qs)
    print(f"{c}: answered {len(qs)}", {g: gr.count(g) for g in ("exact", "partial", "wrong")}, f"key points right {right}/{allk}")

paired = [q for q in ids if ("grep", q) in data and ("gx", q) in data]
both = [q for q in paired if data[("grep", q)]["grade"] == data[("gx", q)]["grade"] == "exact"]
table("PRIMARY - questions graded exact in both conditions", both)
table("all paired questions", paired)
for fam, name in zip("LITA", ("localisation", "impact", "tracing", "absence")):
    qs = [q for q in paired if q[0] == fam]
    if qs:
        a, b = tot("grep", "search", qs), tot("gx", "search", qs)
        print(f"  {name:13} {qs}  grep {a}  gx {b}  x{a / b:.2f}")
print("\nper question (grep grade, gx grade, grep search tokens, gx search tokens, ratio):")
for q in paired:
    a, b = data[("grep", q)], data[("gx", q)]
    print(f"  {q}  {a['grade']:8} {b['grade']:8} {a['search']:>7} {b['search']:>7}  x{a['search'] / b['search']:.2f}")



def call_cost(c, q, r):
    """Exploratory: see bench/cost-model.md. Input-token equivalents, calibration run subtracted."""
    d = data[(c, q)]
    fixed = d["tokens"] - d["search"]
    turns = d["calls"] + 3
    return 1.25 * d["search"] + r * (turns - 1) * (fixed + d["search"] / 2) - r * 2 * fixed


print("\nexploratory - cost that counts calls (bench/cost-model.md), grep / gx:")
for r_ in (0.05, 0.1):
    for name, qs in (("exact in both", both), ("all paired", paired)):
        if qs:
            a = sum(call_cost("grep", q, r_) for q in qs)
            b = sum(call_cost("gx", q, r_) for q in qs)
            print(f"  cache read x{r_:<4} {name:13} grep {a:>10.0f}  gx {b:>10.0f}  x{a / b:.2f}")

SUBS = ("search", "callers", "def", "show", "impls", "matches", "outline")
use = {s: 0 for s in SUBS}
use.update({"+ batching": 0, "--why": 0, "--brief": 0, "--depth": 0, "show by name": 0, "show whole file": 0})
gxq = [q for q in ids if ("gx", q) in data]
for q in gxq:
    seen = set()
    for cmd in data[("gx", q)]["commands"]:
        parts = cmd.split(" + ")
        if len(parts) > 1:
            seen.add("+ batching")
        for i, p in enumerate(parts):
            w_ = p.split()
            if i == 0 and w_ and w_[0] == "gx":
                w_ = w_[1:]
            if not w_:
                continue
            if w_[0] in SUBS:
                seen.add(w_[0])
            for flag in ("--why", "--brief", "--depth"):
                if flag in w_:
                    seen.add(flag)
            if w_[0] == "show":
                args = [a for a in w_[1:] if not a.startswith("--") and not a.isdigit()]
                if any(":" not in a and "/" not in a and not a.endswith(".rs") and "-" not in a for a in args):
                    seen.add("show by name")
                if args and all(("/" in a or a.endswith(".rs")) and ":" not in a for a in args):
                    seen.add("show whole file")
    for s in seen:
        use[s] += 1
print(f"\ngx features, number of subjects using each (of {len(gxq)}):", use)
