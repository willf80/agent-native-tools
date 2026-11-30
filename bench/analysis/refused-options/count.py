#!/usr/bin/env python3
"""Count the calls a grep condition lost to an option its tools refuse, and read the run again without them.

usage: count.py <result_dir> <corpus_path>

Registered in the research log on 2026-11-30 ("gx against grep with the prompt that joins calls").
Every command logged in <result_dir>/grep/logs is run again at the root of the corpus, as the wrapper
ran it, and its standard error is searched for the tool's own complaint about an option. Each such
command is a refused-option call. It writes <result_dir>/refused-options.csv and, when the run is
graded, prints the cost that counts calls (bench/cost-model.md, cache read at 0.1) on the questions
exact in both conditions, as measured and with those calls taken off the grep subjects, tokens unchanged.

Only standard error is searched: the standard output of a search holds source text, where the same
words occur. A command that sends its errors to /dev/null shows nothing here, as it showed nothing
to its subject.
"""
import csv
import json
import pathlib
import re
import subprocess
import sys

LIMIT_S = 60
CACHE_READ = 0.1
COMPLAINT = re.compile(r"invalid option|illegal option|unknown option|unrecognized option|^usage:", re.I | re.M)

run, corpus = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
refused = {}
rows = []
for log in sorted((run / "grep" / "logs").glob("*.tsv")):
    if log.stem.startswith("X"):
        continue
    for line in log.read_text().splitlines():
        status, command = line.split("\t")[2], line.split("\t")[5]
        if status == "REFUSED":
            continue
        try:
            err = subprocess.run(["bash", "-c", command], cwd=corpus, capture_output=True, timeout=LIMIT_S).stderr
        except subprocess.TimeoutExpired:
            continue
        found = COMPLAINT.search(err.decode(errors="replace"))
        if found:
            refused[log.stem] = refused.get(log.stem, 0) + 1
            rows.append([log.stem, found.group(0).lower(), command])
with open(run / "refused-options.csv", "w", newline="") as f:
    csv.writer(f).writerows([["id", "complaint", "command"]] + rows)
print(f"refused-option calls: {sum(refused.values())} in {len(refused)} subjects", refused)

if not (run / "grades-blind.json").exists():
    sys.exit()
usage = {(r["condition"], r["id"]): r for r in csv.DictReader(open(run / "usage.csv"))}
key = json.load(open(run / "grading-key.json"))
grades = {g["label"]: g["grade"] for g in json.load(open(run / "grades-blind.json"))}
grade = {(m["condition"], m["id"]): grades[label] for label, m in key.items()}
fixed = int(usage[("grep", "X0")]["agent_tokens"])


def cost(condition, qid, calls_off=0):
    """The cost of bench/tools/analyze.py, with calls_off calls removed."""
    search = int(usage[(condition, qid)]["agent_tokens"]) - fixed
    turns = int(usage[(condition, qid)]["harness_tool_uses"]) + 1 - calls_off
    return 1.25 * search + CACHE_READ * (turns - 1) * (fixed + search / 2) - CACHE_READ * 2 * fixed


both = sorted(q for c, q in grade if c == "grep" and grade[("grep", q)] == grade.get(("gx", q)) == "exact")
gx = sum(cost("gx", q) for q in both)
measured = sum(cost("grep", q) for q in both)
adjusted = sum(cost("grep", q, refused.get(q, 0)) for q in both)
print(f"exact in both: {len(both)} questions")
print(f"cost that counts calls, grep / gx: as measured x{measured / gx:.2f}; refused-option calls taken off x{adjusted / gx:.2f}")
