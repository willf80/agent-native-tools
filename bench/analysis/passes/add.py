#!/usr/bin/env python3
"""Add the passes of a run made of several passes of the same questions.

usage: add.py <run_dir>      e.g. bench/results/heldout-jellyfin-1-haiku-passes

Each <run_dir>/pass-N is a result directory already analysed by bench/tools/analyze.py (it reads
their summary.csv and usage.csv). Prints, over all question-passes: exact answers, calls and
commands per condition and per pass; the cost that counts calls (bench/cost-model.md, cache read
at 0.1) on the question-passes exact in both conditions; per question, the passes in which each
condition is exact; and the question-passes where grep is exact and gx is not, with the calls of
both. Registered in the research log on 2026-11-30 ("three passes on jellyfin").
"""
import csv
import pathlib
import sys

CACHE_READ = 0.1
CONDITIONS = ("grep", "gx")

run = pathlib.Path(sys.argv[1])
rows = {}
for pass_dir in sorted(run.glob("pass-*")):
    usage = {(r["condition"], r["id"]): r for r in csv.DictReader(open(pass_dir / "usage.csv"))}
    fixed = int(usage[("grep", "X0")]["agent_tokens"])
    for r in csv.DictReader(open(pass_dir / "summary.csv")):
        search = int(r["agent_tokens"]) - fixed
        turns = int(r["tool_calls"]) + 3
        rows[(pass_dir.name, r["condition"], r["id"])] = dict(
            exact=r["grade"] == "exact",
            grade=r["grade"],
            calls=int(r["tool_calls"]),
            commands=int(r["bx_commands"]),
            search=search,
            duration=float(r["duration_s"]),
            cost=1.25 * search + CACHE_READ * (turns - 1) * (fixed + search / 2) - CACHE_READ * 2 * fixed,
        )
passes = sorted({p for p, _, _ in rows})
questions = sorted({q for _, _, q in rows}, key=lambda q: ("LITA".index(q[0]), q))


def total(condition, field, keys=None):
    return sum(v[field] for (p, c, q), v in rows.items() if c == condition and (keys is None or (p, q) in keys))


print(f"{len(passes)} passes, {len(questions)} questions, {len(passes) * len(questions)} question-passes per condition")
for field in ("exact", "calls", "commands", "search", "duration"):
    per_pass = "  ".join(
        f"{p}: {sum(rows[(p, 'grep', q)][field] for q in questions):.0f}/{sum(rows[(p, 'gx', q)][field] for q in questions):.0f}"
        for p in passes
    )
    print(f"{field:9} grep {total('grep', field):>9.0f}  gx {total('gx', field):>9.0f}   per pass grep/gx  {per_pass}")
both = {(p, q) for p in passes for q in questions if rows[(p, "grep", q)]["exact"] and rows[(p, "gx", q)]["exact"]}
a, b = total("grep", "cost", both), total("gx", "cost", both)
print(f"cost that counts calls, {len(both)} question-passes exact in both: grep {a:.0f}  gx {b:.0f}  x{a / b:.2f}")
print(f"calls: gx makes {100 * (1 - total('gx', 'calls') / total('grep', 'calls')):.0f} % fewer")

print("\nper question, passes exact of", len(passes), "(grep, gx):")
for q in questions:
    print(f"  {q}  {sum(rows[(p, 'grep', q)]['exact'] for p in passes)}  {sum(rows[(p, 'gx', q)]['exact'] for p in passes)}")

for first, second in (CONDITIONS, CONDITIONS[::-1]):
    print(f"\nquestion-passes where {first} is exact and {second} is not (calls {first}, {second}):")
    for p in passes:
        for q in questions:
            x, y = rows[(p, first, q)], rows[(p, second, q)]
            if x["exact"] and not y["exact"]:
                print(f"  {p} {q}  {second} {y['grade']}  calls {x['calls']}, {y['calls']}")

# Key-point marks of the blind graders, per condition (registered for the second C# repository).
import collections
import json

marks = collections.Counter()
for pass_dir in sorted(run.glob("pass-*")):
    key = json.load(open(pass_dir / "grading-key.json"))
    for graded in json.load(open(pass_dir / "grades-blind.json")):
        condition = key[graded["label"]]["condition"]
        marks.update((condition, mark) for mark in graded["key_points"])
        marks[(condition, "extra error")] += len(graded["extra_errors"])
print("\nkey points as the graders marked them (grep, gx):")
for mark in ("right", "missing", "wrong", "extra error"):
    print(f"  {mark:12} {marks[('grep', mark)]:>4} {marks[('gx', mark)]:>4}")
