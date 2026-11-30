#!/usr/bin/env python3
"""Build a blind grading pack from the archived answers of a run.

usage: grading_pack.py <run_dir> <questions.json> <pack_out.json> <key_out.json> <seed>

Every answer found under <run_dir>/<condition>/answers/<QID>.md (calibration ids, X*, excluded)
gets a neutral label R01, R02, ... in an order shuffled with <seed>. The pack holds, for each
label, the question, the reference answer, the key points and the answer with tool names
replaced by [tool]. The key, which says which label is which condition and question, is
written to a separate file that the grader must not be given.
"""
import json
import pathlib
import random
import re
import sys

run, questions, pack_out, key_out, seed = sys.argv[1:6]
run = pathlib.Path(run)
qs = {q["id"]: q for q in json.load(open(questions))}

TOOLS = r"gx|tilth|probe|grep|egrep|rg|sed|awk|find|cat|head|tail|wc|xargs|nl|sort|uniq|cut|ls"
SUB = r"search|callers|def|show|impls|matches|outline"
mask_sub = re.compile(rf"\bgx\s+(?:{SUB})\b")
mask_tool = re.compile(rf"(?<![\w./-])(?:{TOOLS})(?![\w./-])")


def mask(text):
    return mask_tool.sub("[tool]", mask_sub.sub("[tool]", text))


items = []
for cond in sorted(p.name for p in run.iterdir() if (p / "answers").is_dir()):
    for f in sorted((run / cond / "answers").glob("*.md")):
        if f.stem.startswith("X"):
            continue
        items.append((cond, f.stem, f.read_text()))
random.Random(int(seed)).shuffle(items)

pack, key = [], {}
for i, (cond, qid, text) in enumerate(items, 1):
    label = f"R{i:02d}"
    q = qs[qid]
    pack.append(
        {
            "label": label,
            "question": q["question_en"],
            "reference_answer": q["reference_answer"],
            "key_points": q["key_points"],
            "answer_fr": mask(text),
        }
    )
    key[label] = {"condition": cond, "id": qid}
json.dump(pack, open(pack_out, "w"), ensure_ascii=False, indent=1)
json.dump(key, open(key_out, "w"), indent=1)
print(len(pack), "answers packed")
